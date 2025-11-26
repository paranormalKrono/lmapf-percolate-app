use std::collections::HashSet;

use rand::seq::SliceRandom;
use rand_chacha::ChaCha20Rng;

#[derive(Debug, Clone)]
pub struct Agent {
    pub position: (usize, usize),
    pub target: (usize, usize),
}

pub mod grid;
pub mod simulation_state;

struct CellsRandomiser;

impl CellsRandomiser {
    pub fn get_random_cells(
        count: usize,
        height: usize,
        width: usize,
        rn: &mut ChaCha20Rng,
    ) -> Vec<(usize, usize)> {
        let mut cells: Vec<(usize, usize)> = (0..width)
            .flat_map(|x| (0..height).map(move |y| (x, y)))
            .collect();

        cells.shuffle(rn);
        cells.truncate(count);
        cells
    }

    pub fn get_random_cells_exclude(
        count: usize,
        height: usize,
        width: usize,
        ex: Vec<(usize, usize)>,
        rn: &mut ChaCha20Rng,
    ) -> Vec<(usize, usize)> {
        let excluded: HashSet<_> = ex.into_iter().collect();

        let mut available: Vec<(usize, usize)> = (0..width)
            .flat_map(|x| (0..height).map(move |y| (x, y)))
            .filter(|&cell| !excluded.contains(&cell))
            .collect();

        let actual_count = count.min(available.len());

        available.shuffle(rn);
        available.truncate(actual_count);
        available
    }
}
