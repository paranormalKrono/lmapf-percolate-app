use std::fmt::Display;

use nalgebra::Vector2;
use optimization_engine::{Optimizer, Problem, SolverError, panoc::PANOCOptimizer};

use crate::types::{Agent, AgentState, WarehouseMap};

pub mod mpc_constraints;
pub mod mpc_functions;

use mpc_constraints::*;
use mpc_functions::*;

#[derive(Debug)]
pub enum MpcError {
    SolverError(optimization_engine::SolverError),
}

impl Display for MpcError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let str = match self {
            MpcError::SolverError(v) => match v {
                SolverError::Cost => "Cost",
                SolverError::NotFiniteComputation => "NotFiniteComputation",
            },
        };
        f.write_fmt(format_args!("{} ", str))
    }
}

impl From<SolverError> for MpcError {
    fn from(value: SolverError) -> Self {
        MpcError::SolverError(value)
    }
}

/// Computes optimal control inputs using Model Predictive Control
pub fn compute_control(
    agent: &mut Agent,
    warehouse: &WarehouseMap,
) -> anyhow::Result<(), MpcError> {
    let mpc = &mut *agent.mpc;

    // 1. Check goal existence
    let goal;
    if let Some(g) = agent.goal {
        goal = g;
    } else {
        mpc.u[0] = 0_f64;
        mpc.u[1] = 0_f64;
        return Ok(());
    }

    // 2. Reference trajectory (node from A* or path to goal)
    let point_to_follow = if let Some(path) = &agent.ref_path {
        let points = &path.points;
        if points.len() > 1 { points[1] } else { goal }
    } else {
        goal
    };

    // 3. Create problem
    let u_len = mpc.mpc_horizon * 2;
    let mut u = vec![0.0; u_len];

    let mpc_cfg = &mut mpc.mpc_cost_cfg;

    let state = agent.state;
    let pos = state.position;
    let bounds = AgentMPCConstraint {
        u_min: (0.0, -agent.max_angular_velocity as f64),
        u_max: (agent.max_velocity as f64, agent.max_angular_velocity as f64),
        pos: Vector2::new(pos.x as f64, pos.y as f64),
        rot: state.orientation as f64,
        obstacles_times_rpositions: agent.memory.obstacles_times_rpositions.clone(),
        static_obstacles: warehouse.static_obstacles.clone(),
        safe_distance: mpc_cfg.safe_distance as f64,
        dt: mpc_cfg.dt as f64,
    };

    mpc_cfg.x = agent.state;
    mpc_cfg.x_goal = AgentState {
        position: point_to_follow,
        orientation: 0_f32,
    };
    mpc_cfg.dt = mpc.dt;

    let max_iterations = mpc_cfg.max_iterations;

    let f = |u: &[f64], c: &mut f64| -> Result<(), SolverError> {
        *c = cost_function(mpc_cfg, u);
        Ok(())
    };

    let df = |u: &[f64], grad: &mut [f64]| -> Result<(), SolverError> {
        gradient_central_difference(mpc_cfg, u, grad);
        Ok(())
    };

    let problem = Problem::new(&bounds, df, f);
    let mut panoc = PANOCOptimizer::new(problem, &mut mpc.cache).with_max_iter(max_iterations);

    // 4. Solve and return
    let status = panoc.solve(&mut u)?;
    mpc.u = u;
    mpc.status = Some(status);
    mpc.cache.reset();
    Ok(())
}
