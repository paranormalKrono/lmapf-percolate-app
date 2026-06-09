use nalgebra::{Point2, distance};
use parry2d::query::PointQuery;
use rand::Rng;
use rand_chacha::ChaCha20Rng;
use rayon::iter::{IntoParallelRefMutIterator, ParallelIterator};
use thiserror::Error;

use crate::{
    simulation::{
        agent::agents_observe,
        planner::{astar::find_reference_path, mpc::MpcError},
    },
    types::{Agent, WarehouseMap},
};

use crate::types::{Planner, SimulationState};

pub mod astar;
pub mod mpc;

#[derive(Error, Debug)]
pub enum PlannerError {
    #[error("mpc solver error: {0}")]
    MpcError(MpcError),
}

impl From<MpcError> for PlannerError {
    fn from(value: MpcError) -> Self {
        PlannerError::MpcError(value)
    }
}

impl Planner {
    pub fn step(&mut self, ss: &mut SimulationState) -> anyhow::Result<(), PlannerError> {
        // 1. Observe environment
        agents_observe(&ss.warehouse, &mut ss.agents);

        // 2. Replan if needed
        ss.agents.par_iter_mut().for_each(|agent| {
            if (agent.ref_path.is_none() || !agent.is_path_valid(&ss.warehouse))
                && let Some(goal) = agent.goal
            {
                agent.ref_path = find_reference_path(&ss.warehouse, agent.state.position, goal);
            }
        });

        // 3. Compute controls (MPC)
        ss.agents.par_iter_mut().try_for_each(|a| {
            mpc::compute_control(a, &ss.warehouse)?;
            Ok::<(), PlannerError>(())
        })?;

        // 4. Apply controls
        ss.agents.par_iter_mut().for_each(|a| a.apply_control());

        // 5. Check goal (Can't be parallel bcs of rng)
        for agent in &mut ss.agents {
            if let Some(goal) = agent.goal {
                let distance_to_goal = distance(&agent.state.position, &goal);
                if distance_to_goal < 0.4 {
                    self.goal_completed();
                    Self::give_new_goal(&mut ss.rn, &ss.warehouse, agent);
                }
            } else {
                Self::give_new_goal(&mut ss.rn, &ss.warehouse, agent);
            }
        }

        Ok(())
    }

    fn goal_completed(&mut self) {
        self.goals_completed += 1;
    }

    fn give_new_goal(rn: &mut ChaCha20Rng, warehouse: &WarehouseMap, agent: &mut Agent) {
        if let Some(new_goal) = Self::create_new_goal(rn, warehouse, agent.mpc.min_safe_distance) {
            agent.goal = Some(new_goal);
        } else {
            agent.goal = None;
        }
        agent.ref_path = None;
    }

    pub fn give_goals(ss: &mut SimulationState) {
        ss.agents.iter_mut().for_each(|agent| {
            Self::give_new_goal(&mut ss.rn, &ss.warehouse, agent);
        });
    }

    pub fn create_new_goal(
        rng: &mut ChaCha20Rng,
        warehouse: &WarehouseMap,
        safe_distance: f32,
    ) -> Option<Point2<f32>> {
        let safe_range_x = safe_distance..(warehouse.width - safe_distance);
        let safe_range_y = safe_distance..(warehouse.height - safe_distance);

        let mut i = 0;
        while i < 200 {
            i += 1;
            let gx = rng.random_range(safe_range_x.clone());
            let gy = rng.random_range(safe_range_y.clone());
            let goal_pos = Point2::new(gx, gy);

            // Quick obstacle check for goal
            let mut valid = true;
            for obstacle in &warehouse.static_obstacles {
                let dist = obstacle
                    .shape
                    .distance_to_point(&obstacle.pose, &goal_pos, false);
                if dist < safe_distance {
                    valid = false;
                    break;
                }
            }
            if valid {
                return Some(goal_pos);
            }
        }
        None
    }
}
