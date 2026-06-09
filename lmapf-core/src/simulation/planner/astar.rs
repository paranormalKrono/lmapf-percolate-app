use crate::types::{ReferencePath, WarehouseMap};
use nalgebra::{Point2, distance};

use std::{
    cmp::{Ordering, Reverse},
    collections::BinaryHeap,
};

pub fn find_reference_path(
    warehouse: &WarehouseMap,
    start: Point2<f32>,
    goal: Point2<f32>,
) -> Option<ReferencePath> {
    let graph = &warehouse.visibility_graph;
    let mut nodes = graph.nodes.clone();

    // 1. Add start/goal as temporary nodes
    let start_idx = nodes.len();
    nodes.push(start);

    let goal_idx = nodes.len();
    nodes.push(goal);

    // 2. Connect to visible existing nodes
    let mut adjacency = graph.adjacency.clone();
    adjacency.resize(nodes.len(), Vec::new());

    // Connect start to visible nodes
    for i in 0..graph.nodes.len() {
        if WarehouseMap::is_visible(&start, &nodes[i], &warehouse.static_obstacles) {
            let dist = distance(&start, &nodes[i]);
            adjacency[start_idx].push((i, dist));
            adjacency[i].push((start_idx, dist));
        }
    }

    // Connect goal to visible nodes (including start)
    for i in 0..=start_idx {
        if WarehouseMap::is_visible(&goal, &nodes[i], &warehouse.static_obstacles) {
            let dist = distance(&goal, &nodes[i]);
            adjacency[goal_idx].push((i, dist));
            adjacency[i].push((goal_idx, dist));
        }
    }

    // 3. Run A* on extended graph
    if let Some(path_indices) = a_star(&adjacency, start_idx, goal_idx, &nodes, goal) {
        // Convert indices to world coordinates
        let path_points: Vec<Point2<f32>> = path_indices.iter().map(|&i| nodes[i]).collect();

        return Some(ReferencePath {
            points: path_points,
        });
    }
    None
}

// Wrapper for f32 to implement Ord (safe for pathfinding where NaNs shouldn't occur)
#[derive(Copy, Clone, PartialEq)]
struct FloatOrd(f32);

impl Eq for FloatOrd {}

impl PartialOrd for FloatOrd {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.0.partial_cmp(&other.0)
    }
}

impl Ord for FloatOrd {
    fn cmp(&self, other: &Self) -> Ordering {
        self.partial_cmp(other)
            .expect("NaN encountered in pathfinding scores")
    }
}

fn reconstruct_path(came_from: &[Option<usize>], current: usize) -> Vec<usize> {
    let mut path = Vec::new();
    let mut current = current;

    // Backtrack from goal to start
    while let Some(prev) = came_from[current] {
        path.push(current);
        current = prev;
    }

    // Add the start node
    path.push(current);

    // Reverse to get start-to-goal order
    path.reverse();
    path
}

/// Returns None or path points
pub fn a_star(
    adjacency: &[Vec<(usize, f32)>],
    start_idx: usize,
    goal_idx: usize,
    nodes: &[Point2<f32>],
    goal: Point2<f32>,
) -> Option<Vec<usize>> {
    let n = adjacency.len();
    let mut g_scores = vec![f32::INFINITY; n];
    let mut f_scores = vec![f32::INFINITY; n];
    let mut came_from = vec![None; n];
    let mut open_set = BinaryHeap::new();

    // Initialize start node
    g_scores[start_idx] = 0.0;
    let heuristic = distance(&nodes[start_idx], &goal);
    f_scores[start_idx] = g_scores[start_idx] + heuristic;
    open_set.push((Reverse(FloatOrd(f_scores[start_idx])), start_idx));

    while let Some((Reverse(FloatOrd(_)), current)) = open_set.pop() {
        if current == goal_idx {
            return Some(reconstruct_path(&came_from, current));
        }

        for &(neighbor, weight) in &adjacency[current] {
            let tentative_g = g_scores[current] + weight;

            // If we found a better path to neighbor
            if tentative_g < g_scores[neighbor] {
                came_from[neighbor] = Some(current);
                g_scores[neighbor] = tentative_g;

                // Calculate f_score = g_score + heuristic
                let heuristic = distance(&nodes[neighbor], &goal);
                f_scores[neighbor] = tentative_g + heuristic;

                open_set.push((Reverse(FloatOrd(f_scores[neighbor])), neighbor));
            }
        }
    }

    None // No path found
}
