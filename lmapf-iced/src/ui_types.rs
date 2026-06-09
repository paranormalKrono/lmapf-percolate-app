use iced::window;
use iced_plot::{PlotUiMessage, PlotWidget};
use lmapf_core::types::{Simulation, SimulationConfig, SimulationState, StaticObstacle};
use rand::{Rng, rng};

pub struct LmapfApp {
    pub is_agent_window_opened: bool,

    pub main_window_id: Option<window::Id>,
    pub agent_window_id: Option<window::Id>,

    pub main_data: MainData,
    pub analysis_data: AnalysisData,
}

impl Default for LmapfApp {
    fn default() -> Self {
        let mut rn = rng();
        let seed: u64 = rn.random();
        let simulation_config = SimulationConfig {
            seed,
            ..Default::default()
        };
        let ui_simulation_config = simulation_config.clone().into();
        let mut camera_state = CameraState::new((
            simulation_config.warehouse_width,
            simulation_config.warehouse_height,
        ));
        camera_state.apply_normal_scale();
        let simulation = Simulation::new(simulation_config.clone()).unwrap_or_default();
        let ui_simulation_input = UISimulationInput {
            selected_agent: None,
            tick_time: "1.0".into(),
            show_all_paths: true,
            show_selected: true,
            show_visibility_graph: true,
        };
        Self {
            is_agent_window_opened: false,
            main_window_id: None,
            agent_window_id: None,

            main_data: MainData {
                is_running: false,
                tick_time: 0.3,
                additional_tick_time: 0.0,
                mouse_pos: (0_f32, 0_f32),
                error_message: String::from(""),
                simulation_config,
                simulation,
                ui_simulation_input,
                ui_simulation_config_input: UISimulationConfigInput {
                    input: ui_simulation_config,
                },
                ui_camera: UICamera {
                    input: CameraInput {
                        dragging: false,
                        entered_canvas: false,
                    },
                    state: camera_state,
                },
            },
            analysis_data: AnalysisData {
                canvas_size: (600.0, 800.0),
                mpc_plot: UIMpcAgentsPlot::default(),
            },
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct MainData {
    pub additional_tick_time: f32,
    pub is_running: bool,
    pub error_message: String,
    pub tick_time: f32,
    pub mouse_pos: (f32, f32),

    pub simulation: Simulation,
    pub simulation_config: SimulationConfig,

    pub ui_simulation_input: UISimulationInput,

    pub ui_simulation_config_input: UISimulationConfigInput,
    pub ui_camera: UICamera,
}

#[derive(Default)]
pub struct AnalysisData {
    pub canvas_size: (f32, f32),
    pub mpc_plot: UIMpcAgentsPlot,
}

#[derive(Debug, Clone, Default)]
pub struct UISimulationInput {
    pub selected_agent: Option<usize>,
    pub tick_time: String,
    pub show_all_paths: bool,
    pub show_selected: bool,
    pub show_visibility_graph: bool,
}

#[derive(Debug, Default)]
pub struct UIMpcAgentVisualizer {
    pub simulation_state: SimulationState,
    pub selected_agent: Option<usize>,
    pub canvas_size: (f32, f32),
}

#[derive(Default)]
pub struct UIMpcAgentsPlot {
    pub static_obstacles: Vec<StaticObstacle>,
    pub plot: PlotWidget,
}

#[derive(Clone)]
pub struct UICanvasRenderer {
    pub simulation_state: SimulationState,
    pub ui_simulation_input: UISimulationInput,
    pub camera_state: CameraState,
}

#[derive(Debug, Clone, Default)]
pub struct UICamera {
    pub input: CameraInput,
    pub state: CameraState,
}

#[derive(Debug, Clone, Default)]
pub struct UISimulationConfigInput {
    pub input: UISimulationConfig,
}

#[derive(Debug, Clone, Default)]
pub struct CameraState {
    pub map_size: (f32, f32),
    pub canvas_size: (f32, f32),
    pub drag_delta: (f32, f32),
    pub translation: (f32, f32),
    pub scale: f32,
    pub mouse_pos: (f32, f32),
    pub zoom_strength: f32,
    pub drag_strength: f32,
}

#[derive(Debug, Clone, Default)]
pub struct CameraInput {
    pub dragging: bool,
    pub entered_canvas: bool,
}

#[derive(Debug, Clone, Default)]
pub struct UISimulationConfig {
    pub random_seed: bool,

    /// Simulation config values
    // Environment values
    pub seed: String,
    pub warehouse_width: String,
    pub warehouse_height: String,
    pub agent_count: u32,
    pub shelf_count: u32,
    pub shelf_width: String,
    pub shelf_height: String,

    // Agent state
    pub agent_radius: String,
    pub sensor_range: String,
    pub agent_memory_period: u32,

    // Boundaries
    pub max_velocity: String,
    pub max_angular_velocity: String,
    pub min_safe_distance: String,

    // Mpc
    pub mpc_dt: String,
    pub mpc_horizon: u32,
    pub mpc_tolerance: String,
    pub mpc_lbfgs_memory_size: u32,
    pub mpc_obstacles_m: String,
    pub mpc_deadlock_m: String,
    pub mpc_deadlock_alpha: String,
    pub mpc_deadlock_c: String,
    pub mpc_agents_m: String,
    pub mpc_h: String,
    pub mpc_max_iterations: u32,
}

impl From<SimulationConfig> for UISimulationConfig {
    fn from(value: SimulationConfig) -> Self {
        UISimulationConfig {
            random_seed: true,
            seed: value.seed.to_string(),
            warehouse_width: value.warehouse_width.to_string(),
            warehouse_height: value.warehouse_height.to_string(),
            agent_count: value.agent_count,
            shelf_count: value.shelf_count,
            shelf_width: value.shelf_width.to_string(),
            shelf_height: value.shelf_height.to_string(),

            agent_radius: value.agent_radius.to_string(),
            sensor_range: value.sensor_range.to_string(),
            agent_memory_period: value.agent_memory_period,

            max_velocity: value.max_velocity.to_string(),
            max_angular_velocity: value.max_angular_velocity.to_string(),
            min_safe_distance: value.min_safe_distance.to_string(),

            mpc_dt: value.mpc_dt.to_string(),
            mpc_horizon: value.mpc_horizon as u32,
            mpc_tolerance: value.mpc_tolerance.to_string(),
            mpc_lbfgs_memory_size: value.mpc_lbfgs_memory_size as u32,
            mpc_obstacles_m: value.mpc_obstacles_m.to_string(),
            mpc_deadlock_m: value.mpc_deadlock_m.to_string(),
            mpc_deadlock_alpha: value.mpc_deadlock_alpha.to_string(),
            mpc_deadlock_c: value.mpc_deadlock_c.to_string(),
            mpc_agents_m: value.mpc_agents_m.to_string(),
            mpc_h: value.mpc_h.to_string(),
            mpc_max_iterations: value.mpc_max_iterations as u32,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    CloseWindow(window::Id),
    OpenAgentWindow,
    OpenedMainWindow(window::Id),
    OpenedAnalysisWindow(window::Id),
    Tick,
    TogglePlay,
    OneIteration,
    Reset,
    ApplyConfig,

    ToggleAllPaths(bool),
    ToggleSelectedOnly(bool),
    ToggleVisibilityGraph(bool),

    TickInput(String),
    ToggleRandomSeed(bool),

    SimulationCanvasResized((f32, f32)),
    SimulationDataCanvasResized((f32, f32)),

    /// Plots
    UpdatePlot(PlotUiMessage, u32),

    /// Camera
    Enter,
    Exit,
    Zoom(f32),
    DragStart,
    DragEnd,
    MouseMove((f32, f32)),
    MouseLeftClick,

    /// Simulation config values
    // Environment values
    SeedChanged(String),
    WarehouseWidthChanged(String),
    WarehouseHeightChanged(String),
    AgentCountChanged(u32),
    ShelfCountChanged(u32),
    ShelfWidthChanged(String),
    ShelfHeightChanged(String),

    // Agent state
    AgentRadiusChanged(String),
    SensorRangeChanged(String),
    MemoryPeriodChanged(u32),

    // Boundaries
    MaxVelocityChanged(String),
    MaxAngularVelocityChanged(String),
    MinSafeDistanceChanged(String),

    // Mpc
    MpcDtChanged(String),
    MpcHorizonChanged(u32),
    MpcToleranceChanged(String),
    MpcLbfgsMemorySizeChanged(u32),

    MpcObstaclesChanged(String),
    MpcDeadlockMChanged(String),
    MpcDeadlockAlphaChanged(String),
    MpcDeadlockCChanged(String),
    MpcAgentsMChanged(String),
    MpcHChanged(String),
    MpcMaxIterationsChanged(u32),
}
