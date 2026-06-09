use nalgebra::Vector2;
use optimization_engine::constraints::Constraint;

use crate::types::StaticObstacle;

pub struct AgentMPCConstraint {
    pub u_min: (f64, f64),
    pub u_max: (f64, f64),
    pub pos: Vector2<f64>,
    pub rot: f64,
    pub obstacles_times_rpositions: Vec<(u32, (f32,f32))>,
    pub static_obstacles: Vec<StaticObstacle>,
    pub safe_distance: f64,
    pub dt: f64,
}

impl Constraint for AgentMPCConstraint {
    fn project(&self, u: &mut [f64]) {
        let AgentMPCConstraint {
            u_min,
            u_max,
            pos,
            rot,
            obstacles_times_rpositions: obstacles_times_ids,
            static_obstacles,
            safe_distance,
            dt,
        } = self;

        let cur_pos = pos.clone();
        let cur_rot = rot.clone();

        for k in (0..u.len()).step_by(2) {
            u[k] = u[k].clamp(u_min.0, u_max.0);
            u[k + 1] = u[k + 1].clamp(u_min.1, u_max.1);

            // Simulating movement
            let m = u[k];
            let r = u[k + 1];

            let mv = Vector2::new(cur_rot.cos() * m * dt, cur_rot.sin() * m * dt);

            // Bound by obstacles
            for obsti in obstacles_times_ids {
                let obs = static_obstacles[obsti.1];

                obs.shape.
            }

            cur_rot += r * dt;
            cur_pos += mv;
        }

        // {Agents penalty}
        let sp0 = control_speed_steering[0] as f32;
        // let steer0 = control_speed_steering[1] as f32;
        let mp1 = (ori.cos() * sp0 * dt, ori.sin() * sp0 * dt);
        local_agents
            .par_iter()
            .map(|(t, am)| {
                if *t <= 1 {
                    let r = (
                        am.relative_position.0 - mp1.0,
                        am.relative_position.1 - mp1.1,
                    );
                    let dist = (r.0.powi(2) + r.1.powi(2)).sqrt();

                    if dist < *safe_distance {
                        (safe_distance - dist).exp()
                    } else {
                        1.0
                    }
                } else {
                    0.0
                }
            })
            .sum::<f32>();
    }

    fn is_convex(&self) -> bool {
        true
    }
}
