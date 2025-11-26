use rand::{RngCore, SeedableRng, rng};
use rand_chacha::ChaCha20Rng;

use crate::simulation::types::{CellsRandomiser, grid::GridConfig};
use anyhow::Result;

use super::{Agent, grid::Grid};

#[derive(Debug, Clone)]
pub struct SimulationState {
    pub step: u64,
    pub agents: Vec<Agent>,
    pub grid: Grid,
    pub rn: ChaCha20Rng,
}

impl Default for SimulationState {
    fn default() -> Self {
        Self {
            step: 0,
            rn: ChaCha20Rng::seed_from_u64(rng().next_u64()),
            agents: Vec::new(),
            grid: Grid {
                width: 10,
                height: 10,
                obstacles: Vec::new(),
            },
        }
    }
}

impl SimulationState {
    pub fn generate_new(agents_count: usize, gcfg: &GridConfig, seed: u64) -> Result<Self> {
        let mut rn = ChaCha20Rng::seed_from_u64(seed);

        let agents_cells =
            CellsRandomiser::get_random_cells(agents_count, gcfg.height, gcfg.width, &mut rn);

        let agents = agents_cells
            .iter()
            .map(move |&cell| -> Agent {
                Agent {
                    position: cell,
                    target: (0, 0),
                }
            })
            .collect();

        let grid = Grid::create_grid(agents_cells, &mut rn, gcfg)?;

        Ok(SimulationState {
            step: 0,
            agents,
            grid,
            rn,
        })
    }
}
