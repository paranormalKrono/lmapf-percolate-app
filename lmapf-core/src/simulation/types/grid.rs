use rand_chacha::ChaCha20Rng;
use thiserror::Error;

use anyhow::{Result, bail};

use super::CellsRandomiser;

#[derive(Debug, Clone)]
pub enum GridType {
    Randomised,
}

#[derive(Debug, Clone)]
pub struct Density(pub f32);

#[derive(Debug, Clone)]
pub struct GridConfig {
    pub width: usize,
    pub height: usize,
    pub obstacles_density: Density,
    pub grid_type: GridType,
}

#[derive(Debug, Clone)]
pub struct Grid {
    pub width: usize,
    pub height: usize,
    pub obstacles: Vec<(usize, usize)>,
}

#[derive(Error, Debug)]
enum GridError {
    #[error("Invalid range: the range of the grid density in the config is out of [0,1]")]
    InvalidRange,
}

impl Default for Grid {
    fn default() -> Self {
        Self {
            width: 10,
            height: 10,
            obstacles: Vec::new(),
        }
    }
}

impl Grid {
    pub fn is_obstacle(&self, xytup: &(usize, usize)) -> bool {
        let res = self.obstacles.binary_search(xytup);
        res.is_ok()
    }

    pub fn create_grid(
        cells_to_exclude: Vec<(usize, usize)>,
        rn: &mut ChaCha20Rng,
        cfg: &GridConfig,
    ) -> Result<Self> {
        let area = cfg.width * cfg.height;

        let density = cfg.obstacles_density.0;
        if !(0_f32..=1_f32).contains(&density) {
            bail!(GridError::InvalidRange)
        }

        let mut obstacles_count = (area as f32 * density) as usize;

        if area - obstacles_count < cells_to_exclude.len() {
            obstacles_count = area - cells_to_exclude.len();
        }

        let mut obstacles;
        match cfg.grid_type {
            GridType::Randomised => {
                obstacles = CellsRandomiser::get_random_cells_exclude(
                    obstacles_count,
                    cfg.height,
                    cfg.width,
                    cells_to_exclude,
                    rn,
                )

                // remove agent cells
            }
        }

        obstacles.sort(); // For performance: binary search

        Ok(Grid {
            width: cfg.width,
            height: cfg.height,
            obstacles,
        })
    }
}
