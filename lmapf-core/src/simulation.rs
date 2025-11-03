pub mod planner;
pub mod types;

use planner::Planner;
use types::{Agent, Grid, SimulationState};

pub struct Simulation {
    state: SimulationState,
    planner: Planner, // ... внутренние структуры для планирования
}

impl Simulation {
    pub fn new(grid: Grid, agents: Vec<Agent>) -> Self {
        Self {
            state: SimulationState {
                step: 0,
                agents,
                grid,
            },
            planner: Planner,
        }
    }
    pub fn step(&mut self) {
        let ss = &mut self.state;
        self.planner.step(&ss.grid, &mut ss.agents);
        ss.step += 1;
    }
    pub fn state(&self) -> &SimulationState {
        &self.state
    }
    pub fn reset(&mut self) {}
}
