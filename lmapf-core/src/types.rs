use nalgebra::{Matrix2, Matrix3, Point2};
use optimization_engine::core::SolverStatus;
use optimization_engine::panoc::PANOCCache;
use parry2d::bounding_volume::Aabb;
use parry2d::math::Isometry;
use parry2d::shape::{ConvexPolygon, Shape};
use rand_chacha::ChaCha20Rng;

#[derive(Debug, Clone, Default)]
pub struct Simulation {
    pub state: SimulationState,
    pub planner: Planner,
    // curves
}

#[derive(Debug, Clone)]
pub struct SimulationState {
    pub step: u64,
    pub rn: ChaCha20Rng,
    pub agents: Vec<Agent>,
    pub warehouse: WarehouseMap,
}

#[derive(Debug, Clone, Default)]
pub struct Planner {
    pub goals_completed: u32,
}

#[derive(Debug, Clone)]
pub struct SimulationConfig {
    // Environment values
    pub seed: u64,
    pub warehouse_width: f32,
    pub warehouse_height: f32,
    pub agent_count: u32,
    pub shelf_count: u32,
    pub shelf_width: f32,
    pub shelf_height: f32,

    // Agent state
    pub agent_radius: f32,
    pub sensor_range: f32,

    // Boundaries
    pub agent_memory_period: u32,
    pub max_velocity: f32,
    pub max_angular_velocity: f32,
    pub min_safe_distance: f32,

    // MPC
    pub mpc_path_denial: f32,
    pub mpc_horizon: usize,
    pub mpc_dt: f32,
    pub mpc_tolerance: f64,
    pub mpc_lbfgs_memory_size: usize,

    pub mpc_last_position_m: Matrix3<f32>,
    pub mpc_prev_pos_m: Matrix3<f32>,
    pub mpc_control_m: Matrix2<f32>,

    pub mpc_obstacles_m: f32,
    pub mpc_deadlock_m: f32,
    pub mpc_deadlock_alpha: f32,
    pub mpc_deadlock_c: f32,
    pub mpc_agents_m: f32,
    pub mpc_eps: f32,
    pub mpc_h: f64,
    pub mpc_max_iterations: usize,
}

impl Default for SimulationConfig {
    fn default() -> Self {
        Self {
            seed: 0,
            warehouse_width: 25_f32,
            warehouse_height: 25_f32,
            shelf_count: 3,
            shelf_width: 1_f32,
            shelf_height: 5_f32,
            agent_count: 3,
            agent_radius: 1.0,
            max_velocity: 0.5,
            max_angular_velocity: 0.2,
            sensor_range: 4.0,
            min_safe_distance: 0.2,
            agent_memory_period: 3,
            mpc_path_denial: 0.1,
            mpc_dt: 0.2,
            mpc_horizon: 8,
            mpc_tolerance: 100.0,
            mpc_lbfgs_memory_size: 10,
            mpc_last_position_m: Matrix3::new(1e5, 0.0, 0.0, 0.0, 1e5, 0.0, 0.0, 0.0, 1e-1),
            mpc_prev_pos_m: Matrix3::new(50e1, 0.0, 0.0, 0.0, 50e1, 0.0, 0.0, 0.0, 1e-1),
            mpc_control_m: Matrix2::new(5e-1, 0.0, 0.0, 5e-2),
            mpc_obstacles_m: 1e5,
            mpc_deadlock_m: 1e3,
            mpc_deadlock_alpha: 20.0,
            mpc_deadlock_c: 2.0,
            mpc_eps: 1e-12,
            mpc_agents_m: 1e1,
            mpc_h: 0.1,
            mpc_max_iterations: 30,
        }
    }
}

#[derive(Clone, Debug)]
pub struct StaticObstacle {
    pub pose: Isometry<f32>,
    pub shape: ConvexPolygon,
    pub aabb: Aabb,
}

impl StaticObstacle {
    pub fn get_position(&self) -> (f32, f32) {
        (self.pose.translation.x, self.pose.translation.y)
    }
}

#[derive(Clone, Debug)]
pub struct WarehouseMap {
    pub static_obstacles: Vec<StaticObstacle>,
    pub visibility_graph: VisibilityGraph,
    pub width: f32,
    pub height: f32,
}

#[derive(Clone, Debug)]
pub struct VisibilityGraph {
    pub nodes: Vec<Point2<f32>>, // All obstacle vertices + start/goal (dynamically added)
    pub adjacency: Vec<Vec<(usize, f32)>>, // (neighbor_index, edge_weight)
}

#[derive(Debug, Clone)]
pub struct ReferencePath {
    /// 0 is the start
    pub points: Vec<Point2<f32>>,
}

impl ReferencePath {
    pub fn get_points(&self) -> Vec<(f32, f32)> {
        self.points.iter().map(|p| (p.x, p.y)).collect()
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct AgentState {
    pub position: Point2<f32>,
    pub orientation: f32, // theta in radians
}

#[derive(Debug, Clone)]
pub struct AgentMemory {
    pub obstacles_times_rpositions: Vec<(u32, (f32, f32))>,
    pub time_to_remove: u32,
}

#[derive(Debug)]
pub struct AgentMpc {
    pub min_safe_distance: f32,
    pub agent_radius: f32,

    pub dt: f32,
    pub mpc_horizon: usize,
    pub tolerance: f64,
    pub lbfgs_memory_size: usize,
    pub cache: PANOCCache,

    pub mpc_cost_cfg: MpcCostConfig,

    pub u: Vec<f64>,
    pub status: Option<SolverStatus>,
}

impl Clone for AgentMpc {
    fn clone(&self) -> Self {
        Self {
            dt: self.dt,
            mpc_horizon: self.mpc_horizon,
            min_safe_distance: self.min_safe_distance,
            agent_radius: self.agent_radius,
            tolerance: self.tolerance,
            lbfgs_memory_size: self.lbfgs_memory_size,
            cache: PANOCCache::new(self.mpc_horizon * 2, self.tolerance, self.lbfgs_memory_size),
            mpc_cost_cfg: self.mpc_cost_cfg.clone(),
            u: self.u.clone(),
            status: self.status,
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct MpcCostConfig {
    pub last_position_m: Matrix3<f32>,
    pub prev_pos_m: Matrix3<f32>,
    pub control_m: Matrix2<f32>,
    pub deadlock_m: f32,
    pub deadlock_alpha: f32,
    pub deadlock_c: f32,
    pub eps: f32,
    pub agents_m: f32,
    pub dt: f32,
    pub safe_distance: f32,
    pub x: AgentState,
    pub x_goal: AgentState,
    pub h: f64,
    pub max_iterations: usize,
}

impl From<SimulationConfig> for MpcCostConfig {
    fn from(value: SimulationConfig) -> Self {
        MpcCostConfig {
            last_position_m: value.mpc_last_position_m,
            prev_pos_m: value.mpc_prev_pos_m,
            control_m: value.mpc_control_m,
            deadlock_m: value.mpc_deadlock_m,
            deadlock_alpha: value.mpc_deadlock_alpha,
            deadlock_c: value.mpc_deadlock_c,
            eps: value.mpc_eps,
            agents_m: value.mpc_agents_m,
            dt: value.mpc_dt,
            safe_distance: f32::default(),
            x: AgentState::default(),
            x_goal: AgentState::default(),
            h: value.mpc_h,
            max_iterations: value.mpc_max_iterations,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Agent {
    pub id: u32,
    pub state: AgentState,
    pub mpc: Box<AgentMpc>,
    pub memory: Box<AgentMemory>,
    pub sensor_range: f32, // range to find obstacles and see other agents

    pub goal: Option<Point2<f32>>,
    pub ref_path: Option<ReferencePath>,
    pub path_denial: f32,

    pub max_velocity: f32,
    pub max_angular_velocity: f32,
}

impl StaticObstacle {
    pub fn new(pose: Isometry<f32>, shape: ConvexPolygon) -> Self {
        let aabb = shape.compute_aabb(&pose);
        StaticObstacle { pose, shape, aabb }
    }
}
