use std::f32::consts::PI;

use nalgebra::{Point2, Vector2};
use parry2d::{bounding_volume::Aabb, query::PointQuery};
use rayon::iter::{
    IndexedParallelIterator, IntoParallelRefIterator, IntoParallelRefMutIterator, ParallelIterator,
};

use crate::types::{Agent, AgentState, StaticObstacle, WarehouseMap};

pub fn agents_observe(warehouse: &WarehouseMap, agents: &mut [Agent]) {
    agents.par_iter_mut().for_each(|a| {
        let pos = a.state.position;
        let mem = &mut a.memory;
        let memp = &mut mem.obstacles_times_rpositions;

        // Updating removing time
        let mut to_remove = Vec::<usize>::new();
        let time_to_remove = mem.time_to_remove;
        memp.iter_mut().enumerate().for_each(|(i, data)| {
            let t = data.0 + 1;
            if t >= time_to_remove {
                to_remove.push(i);
            } else {
                data.0 = t;
            }
        });

        // Removing lasted
        to_remove.iter().for_each(|i| {
            memp.swap_remove(*i);
        });

        // Adding new
        warehouse.static_obstacles.iter().for_each(|obs| {
            if a.is_obstacle_visible(obs) {
                // Project agent position on the obstacle and save into memory
                let proj = obs.shape.project_point(&obs.pose, &pos, true);

                let p = proj.point;
                a.memory
                    .obstacles_times_rpositions
                    .push((0_u32, (p.x, p.y)));
            }
        })
    });

    // // 2. Apply obstacle updates to each agent's memory
    // agents
    //     .par_iter_mut()
    //     .zip(visible_obstacle_ids_per_agent)
    //     .for_each(|(agent, visible_obstacle_ids)| {
    //         let lasting_time = agent.memory.time_to_remove;
    //         let mut new_entries = Vec::new();
    //
    //         // Update existing entries and collect new ones
    //         for &id in &visible_obstacle_ids {
    //             match agent
    //                 .memory
    //                 .obstacles_times_rpositions
    //                 .binary_search_by_key(&id, |&(_, existing_id)| existing_id)
    //             {
    //                 Ok(index) => {
    //                     // Update timestamp for existing obstacle
    //                     agent.memory.obstacles_times_rpositions[index].0 = lasting_time;
    //                 }
    //                 Err(_) => {
    //                     // Prepare new entry (timestamp, id)
    //                     new_entries.push((lasting_time, id));
    //                 }
    //             }
    //         }
    //
    //         // Merge new entries if any exist
    //         if !new_entries.is_empty() {
    //             let seen = &agent.memory.obstacles_times_rpositions;
    //             let mut merged = Vec::with_capacity(seen.len() + new_entries.len());
    //             let mut i = 0;
    //             let mut j = 0;
    //
    //             // Merge two sorted lists (seen and new_entries) by ID
    //             while i < seen.len() && j < new_entries.len() {
    //                 let current_id = seen[i].1;
    //                 let new_id = new_entries[j].1;
    //
    //                 if current_id < new_id {
    //                     merged.push(seen[i]);
    //                     i += 1;
    //                 } else {
    //                     // Ensure no duplicates (new_id must be < current_id)
    //                     debug_assert!(
    //                         new_id < current_id,
    //                         "Merge invariant violated: {} >= {}",
    //                         new_id,
    //                         current_id
    //                     );
    //                     merged.push(new_entries[j]);
    //                     j += 1;
    //                 }
    //             }
    //
    //             // Append remaining elements from either list
    //             if i < seen.len() {
    //                 merged.extend_from_slice(&seen[i..]);
    //             }
    //             if j < new_entries.len() {
    //                 merged.extend_from_slice(&new_entries[j..]);
    //             }
    //
    //             agent.memory.obstacles_times_rpositions = merged;
    //         }
    //     });
    //
    // // 3. Update agents vision
    // let new_memory_agents: Vec<Vec<_>> = agents
    //     .par_iter()
    //     .map(|a1| {
    //         let a1s = a1.state;
    //         let pos1 = a1s.position;
    //         let sr_sq = a1.sensor_range.powi(2);
    //
    //         agents
    //             .iter()
    //             .filter(|a2| {
    //                 let pos2 = a2.state.position;
    //                 a2.id != a1.id
    //                     && (pos2 - pos1).norm_squared() <= sr_sq
    //                     && WarehouseMap::is_visible(&pos1, &pos2, &warehouse.static_obstacles)
    //             })
    //             .map(|a2| {
    //                 let pos2 = a2.state.position;
    //                 let rp = (pos2.x - pos1.x, pos2.y - pos1.y);
    //                 (0, rp)
    //             })
    //             .collect()
    //     })
    //     .collect();
    //
    // // 4. Apply agents updates to each agent's memory
    // agents
    //     .par_iter_mut()
    //     .zip(new_memory_agents)
    //     .for_each(|(agent, updates)| {
    //         agent.memory.agents_times_rpositions.extend(updates);
    //     });
    //
    // // 5. Remove forgotten obstacles and agents
    // agents.par_iter_mut().for_each(|a| {
    //     let m = &mut a.memory;
    //     let ap = &mut m.agents_times_rpositions;
    //     let mut j = 0;
    //     while j < ap.len() {
    //         let mut apj = ap[j];
    //         let mut lasting_time = apj.0;
    //         lasting_time += 1;
    //         if lasting_time >= m.time_to_remove {
    //             // Can't use swapback here, because order prevails
    //             ap.remove(j);
    //         } else {
    //             apj.0 = lasting_time;
    //             ap[j] = apj;
    //             j += 1;
    //         }
    //     }
    //
    //     let so = &mut m.obstacles_times_rpositions;
    //     let mut j = 0;
    //     while j < so.len() {
    //         let mut lasting_time = so[j].0;
    //         lasting_time -= 1;
    //         if lasting_time < 1 {
    //             so.remove(j);
    //         } else {
    //             so[j].0 = lasting_time;
    //             j += 1;
    //         }
    //     }
    // });
}

impl Agent {
    /// Applies control input to update agent state with physics constraints
    pub fn apply_control(&mut self) {
        let u = &self.mpc.u;
        let dt = self.mpc.dt;
        let (velocity, steering_rate) = (u[0] as f32, u[1] as f32);
        let AgentState {
            mut orientation,
            mut position,
        } = self.state;

        // 1. Apply rotation
        orientation += steering_rate * dt;

        // 2. Normalize orientation to (-PI, PI)
        if orientation < -PI {
            orientation += 2.0 * PI;
        }
        if orientation > PI {
            orientation -= 2.0 * PI;
        }

        // 3. Update position
        let direction = Vector2::new(orientation.cos(), orientation.sin());
        position += direction * velocity * dt;

        self.state = AgentState {
            position,
            orientation,
        }
    }

    /// Checks if obstacle is within sensor range using proper distance query
    fn is_obstacle_visible(&self, obstacle: &StaticObstacle) -> bool {
        // 1. Quick AABB check (cheap)
        let agent_aabb = Aabb::new(
            self.state.position - Vector2::repeat(self.sensor_range),
            self.state.position + Vector2::repeat(self.sensor_range),
        );

        if agent_aabb.intersection(&obstacle.aabb).is_none() {
            return false;
        }

        // 2. Exact distance check
        let dist = obstacle.shape.distance_to_point(
            &obstacle.pose,       // Pose in world coordinates
            &self.state.position, // Agent position
            false,                // No initial feature hint
        );

        dist <= self.sensor_range
    }

    pub fn is_path_valid(&self, warehouse: &WarehouseMap) -> bool {
        if let Some(ref_path) = &self.ref_path {
            let sample_interval = 0.5;
            let mut current_dist = 0.0;

            for window in ref_path.points.windows(2) {
                let start = window[0];
                let end = window[1];
                let segment_len = (end - start).norm();

                if self.is_point_in_obstacle(warehouse, &start) {
                    return false;
                }

                while current_dist < segment_len {
                    let t = current_dist / segment_len;
                    let point = start.lerp(&end, t);

                    if self.is_point_in_obstacle(warehouse, &point) {
                        return false;
                    }

                    current_dist += sample_interval;
                }
                current_dist -= segment_len; // Carry over to next segment
            }
        }
        true
    }

    /// Helper for path validation - checks single point against all obstacles
    fn is_point_in_obstacle(&self, warehouse: &WarehouseMap, point: &Point2<f32>) -> bool {
        let r = warehouse
            .static_obstacles
            .par_iter()
            .try_for_each(|obstacle| {
                // 1. Quick AABB check
                if !obstacle.aabb.contains_local_point(point) {
                    return Ok(());
                }

                // 2. Exact containment check with proper pose
                if obstacle.shape.contains_point(
                    &obstacle.pose, // Obstacle's world pose
                    point,          // Point to check
                ) {
                    return Err(());
                }
                Ok(())
            });
        if r.is_err() {
            return true;
        }
        false
    }

    pub fn get_goal(&self) -> Option<(f32, f32)> {
        self.goal.map(|goal| (goal.x, goal.y))
    }

    pub fn get_position(&self) -> (f32, f32) {
        (self.state.position.x, self.state.position.y)
    }

    pub fn get_orientation(&self) -> f32 {
        self.state.orientation
    }
}
