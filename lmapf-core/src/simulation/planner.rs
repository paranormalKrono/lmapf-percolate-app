use super::types::{Agent, Grid};

pub struct Planner;

impl Planner {
    pub fn step(&mut self, grid: &Grid, agents: &mut Vec<Agent>) {
        for agent in agents {
            let (x, y) = agent.position;
            let (tx, ty) = agent.target;

            let new_x = if x < tx {
                x + 1
            } else if x > tx {
                x - 1
            } else {
                x
            };
            let new_y = if y < ty {
                y + 1
            } else if y > ty {
                y - 1
            } else {
                y
            };

            agent.position = (new_x, new_y);
        }
    }
}
