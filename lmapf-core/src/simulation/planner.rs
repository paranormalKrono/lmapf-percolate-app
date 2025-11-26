use super::types::{Agent, grid::Grid};

pub struct Planner {
    // CBS data
}

impl Default for Planner {
    fn default() -> Self {
        Self {}
    }
}

impl Planner {
    pub fn step(&mut self, grid: &Grid, agents: &mut Vec<Agent>) {
        for agent in agents {
            let (x, y) = agent.position;
            let (tx, ty) = agent.target;

            let new_x = 0_usize;
            let new_y = 0_usize;

            agent.position = (new_x, new_y);
        }
    }
}
