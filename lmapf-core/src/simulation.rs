pub mod planner;
pub mod types;

use anyhow::Result;

use planner::Planner;
use types::{grid::GridConfig, simulation_state::SimulationState};

#[derive(Debug, Clone)]
pub struct SimulationCfg {
    pub seed: u64,
}

pub struct Simulation {
    state: SimulationState,
    planner: Planner,
    // curves
}

impl Default for Simulation {
    fn default() -> Self {
        Self {
            state: Default::default(),
            planner: Default::default(),
        }
    }
}

impl Simulation {
    pub fn new(agents_count: usize, cfg: &SimulationCfg, grid_cfg: &GridConfig) -> Result<Self> {
        let state = SimulationState::generate_new(agents_count, grid_cfg, cfg.seed)?;
        Ok(Self {
            state,
            planner: Planner::default(),
        })
    }
    pub fn step(&mut self) {
        let ss = &mut self.state;
        self.planner.step(&ss.grid, &mut ss.agents);
        ss.step += 1;
    }
    pub fn state(&self) -> &SimulationState {
        &self.state
    }
    pub fn reset(
        &mut self,
        agents_count: usize,
        cfg: &SimulationCfg,
        gcfg: &GridConfig,
    ) -> Result<String> {
        self.state = SimulationState::generate_new(agents_count, gcfg, cfg.seed)?;
        self.planner = Planner::default();
        Ok("Restart complete".into())
    }

    pub fn obstacle_count(&self) -> usize {
        self.state.grid.obstacles.len()
    }

    pub fn agent_count(&self) -> usize {
        self.state.agents.len()
    }

    pub fn agent_position(&self, id: usize) -> (usize, usize) {
        self.state.agents[id].position
    }

    pub fn agent_target(&self, id: usize) -> (usize, usize) {
        self.state.agents[id].target
    }
}
