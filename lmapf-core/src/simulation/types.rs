#[derive(Debug, Clone)]
pub struct Agent {
    pub id: u32,
    pub position: (usize, usize),
    pub target: (usize, usize),
}

#[derive(Debug, Clone)]
pub struct Grid {
    pub width: usize,
    pub height: usize,
    pub obstacles: Vec<(usize, usize)>,
}

#[derive(Debug, Clone)]
pub struct SimulationState {
    pub step: u64,
    pub agents: Vec<Agent>,
    pub grid: Grid,
}
