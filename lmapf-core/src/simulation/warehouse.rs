use nalgebra::{Point2, distance};
use parry2d::shape::Segment;
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};

use crate::types::{StaticObstacle, VisibilityGraph, WarehouseMap};

impl WarehouseMap {
    pub fn new(width: f32, height: f32, obstacles: Vec<StaticObstacle>) -> Self {
        let visibility_graph = Self::build_visibility_graph(&obstacles);
        Self {
            static_obstacles: obstacles,
            visibility_graph,
            width,
            height,
        }
    }

    pub fn build_visibility_graph(obstacles: &[StaticObstacle]) -> VisibilityGraph {
        let mut nodes = Vec::new();

        // 1. Extract all obstacle vertices
        obstacles.iter().for_each(|obstacle| {
            let pose = obstacle.pose;
            for vertex in obstacle.shape.points() {
                nodes.push(pose.transform_point(vertex));
            }
        });

        nodes = Self::deduplicate_nodes(nodes, 1e-3);

        // 2. Initialize adjacency list
        let mut adjacency: Vec<Vec<(usize, f32)>> = vec![Vec::new(); nodes.len()];

        // 3. Connect visible node pairs
        for i in 0..nodes.len() {
            for j in (i + 1)..nodes.len() {
                if Self::is_visible(&nodes[i], &nodes[j], obstacles) {
                    let dist = distance(&nodes[i], &nodes[j]);
                    adjacency[i].push((j, dist));
                    adjacency[j].push((i, dist));
                }
            }
        }

        VisibilityGraph { nodes, adjacency }
    }

    // Deduplication prevents degenerate edges from floating-point errors
    fn deduplicate_nodes(mut nodes: Vec<Point2<f32>>, epsilon: f32) -> Vec<Point2<f32>> {
        nodes.sort_by(|a, b| a.x.partial_cmp(&b.x).unwrap());
        let mut unique = Vec::new();

        for node in nodes {
            if unique.iter().all(|u| distance(u, &node) > epsilon) {
                unique.push(node);
            }
        }
        unique
    }

    pub fn is_visible(a: &Point2<f32>, b: &Point2<f32>, obstacles: &[StaticObstacle]) -> bool {
        let dist = distance(a, b);
        let segment = Segment::new(*a, *b);
        let dir = (segment.b - segment.a) / dist;
        let segment_with_offset = Segment::new(a + dir, b - dir);

        let r = obstacles.par_iter().try_for_each(|obstacle| {
            if parry2d::query::intersection_test(
                &parry2d::math::Isometry::identity(),
                &segment_with_offset,
                &obstacle.pose,
                &obstacle.shape,
            )
            .unwrap_or(true)
            {
                return Err(""); // Collision detected
            }
            Ok(())
        });
        if r.is_err() {
            return false;
        }
        true
    }
}
