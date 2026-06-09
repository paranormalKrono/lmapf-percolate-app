use std::f32::consts::PI;

use nalgebra::{Point2, Vector2};
use optimization_engine::panoc::PANOCCache;
use parry2d::{
    bounding_volume::Aabb,
    math::Isometry,
    query::PointQuery,
    shape::{ConvexPolygon, Shape},
};
use rand::{Rng, RngCore, SeedableRng, rng};
use rand_chacha::ChaCha20Rng;

use crate::types::{
    Agent, AgentMemory, AgentMpc, AgentState, MpcCostConfig, SimulationConfig, SimulationState,
    StaticObstacle, WarehouseMap,
};

use anyhow::Result;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum SimulationError {
    #[error("couldn't place agents during generation")]
    GenerationAgent,
}

impl Default for SimulationState {
    fn default() -> Self {
        let static_obstacles = [
            // Shelf 1
            (
                Isometry::identity(),
                ConvexPolygon::from_convex_hull(&[
                    Point2::new(5.0, 5.0),
                    Point2::new(7.0, 5.0),
                    Point2::new(7.0, 15.0),
                    Point2::new(5.0, 15.0),
                ])
                .unwrap(),
            ),
            // Shelf 2
            (
                Isometry::identity(),
                ConvexPolygon::from_convex_hull(&[
                    Point2::new(13.0, 5.0),
                    Point2::new(15.0, 5.0),
                    Point2::new(15.0, 15.0),
                    Point2::new(13.0, 15.0),
                ])
                .unwrap(),
            ),
        ]
        .iter()
        .map(|(is, cp)| -> StaticObstacle { StaticObstacle::new(*is, cp.clone()) })
        .collect();

        Self {
            step: 0,
            rn: ChaCha20Rng::seed_from_u64(rng().next_u64()),
            agents: Vec::new(),
            warehouse: WarehouseMap::new(10_f32, 10_f32, static_obstacles),
        }
    }
}

impl SimulationState {
    pub fn generate_new(config: SimulationConfig) -> Result<Self> {
        let mut rn = ChaCha20Rng::seed_from_u64(config.seed);

        // 1. Generate static obstacles (shelves)
        let mut static_obstacles = Self::generate_shelves(&config, &mut rn);
        static_obstacles.extend_from_slice(&Self::place_boundaries(&config));

        // 2. Build warehouse map with visibility graph
        let warehouse_map = WarehouseMap::new(
            config.warehouse_width,
            config.warehouse_height,
            static_obstacles,
        );

        // 3. Place agents without collisions
        let agents = Self::place_agents(&config, &warehouse_map, &mut rn)?;

        let ss = Self {
            step: 0,
            rn,
            agents,
            warehouse: warehouse_map,
        };

        Ok(ss)
    }

    fn place_boundaries(config: &SimulationConfig) -> Vec<StaticObstacle> {
        let size = (config.warehouse_width, config.warehouse_height);
        let vertices = vec![
            Point2::new(0.0, 0.0),
            Point2::new(1.0, 1.0),
            Point2::new(size.1 - 1.0, 1.0),
            Point2::new(size.1, 0.0),
        ];

        let shape = ConvexPolygon::from_convex_polyline(vertices).expect("Valid rectangle");
        let pose = Isometry::new(Vector2::new(0.0, 0.0), 0.0);
        let aabb = shape.compute_aabb(&pose);

        vec![StaticObstacle { pose, shape, aabb }]
    }

    fn generate_shelves(config: &SimulationConfig, rng: &mut ChaCha20Rng) -> Vec<StaticObstacle> {
        let mut shelves: Vec<StaticObstacle> = Vec::with_capacity(config.shelf_count as usize);
        let min_spacing = config.min_safe_distance * 2.0 + config.agent_radius; // Minimum distance between shelves

        for _ in 0..config.shelf_count {
            let mut attempts = 0;
            let max_attempts = 200;

            while attempts < max_attempts {
                attempts += 1;

                // Generate random position within warehouse boundaries
                let x = rng.random_range(
                    config.shelf_width / 2.0 + min_spacing
                        ..=config.warehouse_width - config.shelf_width / 2.0 - min_spacing,
                );
                let y = rng.random_range(
                    config.shelf_height / 2.0 + min_spacing
                        ..=config.warehouse_height - config.shelf_height / 2.0 - min_spacing,
                );

                let angle = rng.random_range(-PI..PI);

                // Create rectangular shelf
                let half_w = config.shelf_width / 2.0;
                let half_h = config.shelf_height / 2.0;
                let vertices = vec![
                    Point2::new(-half_w, -half_h),
                    Point2::new(half_w, -half_h),
                    Point2::new(half_w, half_h),
                    Point2::new(-half_w, half_h),
                ];
                let shape = ConvexPolygon::from_convex_polyline(vertices).expect("Valid rectangle");
                let pose = Isometry::new(Vector2::new(x, y), angle);
                let aabb = shape.compute_aabb(&pose);

                let candidate = StaticObstacle { pose, shape, aabb };

                // Check collisions with existing shelves
                let mut collision = false;
                for existing in &shelves {
                    if Self::aabb_collides(&candidate.aabb, &existing.aabb, min_spacing) {
                        collision = true;
                        break;
                    }
                }

                if !collision {
                    shelves.push(candidate);
                    break;
                }

                if attempts == max_attempts {
                    eprintln!(
                        "Warning: Failed to place shelf after {} attempts",
                        max_attempts
                    );
                }
            }
        }

        shelves
    }

    fn aabb_collides(a: &Aabb, b: &Aabb, min_distance: f32) -> bool {
        // Check if AABBs overlap when expanded by min_distance
        let a_min = a.mins - Vector2::repeat(min_distance);
        let a_max = a.maxs + Vector2::repeat(min_distance);

        !(a_max.x < b.mins.x || a_min.x > b.maxs.x || a_max.y < b.mins.y || a_min.y > b.maxs.y)
    }

    fn place_agents(
        config: &SimulationConfig,
        warehouse: &WarehouseMap,
        rng: &mut ChaCha20Rng,
    ) -> Result<Vec<Agent>, SimulationError> {
        let mut agents: Vec<Agent> = Vec::with_capacity(config.agent_count as usize);
        let safe_distance = config.agent_radius + config.min_safe_distance;
        let safe_range_x = safe_distance..(config.warehouse_width - safe_distance);
        let safe_range_y = safe_distance..(config.warehouse_height - safe_distance);

        for id in 0..config.agent_count {
            let mut attempts = 0;
            let max_attempts = 500;

            while attempts < max_attempts {
                attempts += 1;

                // Generate random position within warehouse
                let x = rng.random_range(safe_range_x.clone());
                let y = rng.random_range(safe_range_y.clone());
                let position = Point2::new(x, y);

                // Check collision with static obstacles
                let mut collides = false;
                for obstacle in &warehouse.static_obstacles {
                    let dist = obstacle
                        .shape
                        .distance_to_point(&obstacle.pose, &position, false);
                    if dist < config.agent_radius {
                        collides = true;
                        break;
                    }
                }

                if collides {
                    continue;
                }

                // Check collision with other agents
                for other in &agents {
                    let dist = (other.state.position - position).norm();
                    if dist < safe_distance {
                        collides = true;
                        break;
                    }
                }

                if collides {
                    continue;
                }

                // Create agent
                let agent = Agent {
                    id,
                    state: AgentState {
                        position,
                        orientation: rng.random_range(-PI..PI),
                    },
                    mpc: Box::new(AgentMpc {
                        agent_radius: config.agent_radius,
                        min_safe_distance: config.min_safe_distance,

                        dt: config.mpc_dt,
                        mpc_horizon: config.mpc_horizon,
                        tolerance: config.mpc_tolerance,
                        lbfgs_memory_size: config.mpc_lbfgs_memory_size,
                        cache: PANOCCache::new(
                            config.mpc_horizon * 2,
                            config.mpc_tolerance,
                            config.mpc_lbfgs_memory_size,
                        ),
                        mpc_cost_cfg: MpcCostConfig::from(config.clone()),
                        u: vec![0_f64; config.mpc_horizon * 2],
                        status: None,
                    }),
                    memory: Box::new(AgentMemory {
                        obstacles_times_rpositions: Vec::new(),
                        time_to_remove: config.agent_memory_period,
                    }),
                    sensor_range: config.sensor_range,
                    goal: None,
                    ref_path: None,
                    path_denial: config.mpc_path_denial,
                    max_velocity: config.max_velocity,
                    max_angular_velocity: config.max_angular_velocity,
                };

                agents.push(agent);
                break;
            }

            if attempts == max_attempts {
                return Err(SimulationError::GenerationAgent);
            }
        }

        Ok(agents)
    }
}
