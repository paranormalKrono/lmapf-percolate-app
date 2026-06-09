pub mod agent;
pub mod planner;
pub mod simulation_state;
pub mod warehouse;

use anyhow::Result;
use nalgebra::Point2;

use crate::types::{AgentState, Planner, Simulation, SimulationConfig, SimulationState};

impl Simulation {
    pub fn new(cfg: SimulationConfig) -> Result<Self> {
        let mut state = SimulationState::generate_new(cfg)?;
        Planner::give_goals(&mut state);
        let planner = Planner::default();
        Ok(Self { state, planner })
    }
    pub fn step(&mut self) -> Result<()> {
        let ss = &mut self.state;
        self.planner.step(ss)?;
        ss.step += 1;
        Ok(())
    }
    pub fn reset(&mut self, cfg: SimulationConfig) -> Result<String> {
        let mut state = SimulationState::generate_new(cfg)?;
        let planner = Planner::default();
        Planner::give_goals(&mut state);

        self.state = state;
        self.planner = planner;
        Ok("Restart complete".into())
    }

    pub fn obstacle_count(&self) -> usize {
        self.state.warehouse.static_obstacles.len()
    }

    pub fn agent_count(&self) -> usize {
        self.state.agents.len()
    }

    pub fn agent_position(&self, id: usize) -> AgentState {
        self.state.agents[id].state
    }

    pub fn agent_target(&self, id: usize) -> Option<Point2<f32>> {
        self.state.agents[id].goal
    }
}
