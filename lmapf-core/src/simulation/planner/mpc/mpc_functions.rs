#![allow(non_snake_case)]

use std::f32::consts::PI;

use nalgebra::{Vector2, Vector3};

use crate::types::MpcCostConfig;

pub fn cost_function(cfg: &MpcCostConfig, control_speed_steering: &[f64]) -> f64 {
    let c = cost_function_components(cfg, control_speed_steering);
    (c.0 + c.1) as f64
}

/// Returns (J, H, G, D) where
/// J - distance to goal penalty
/// H - Deadlock penalty
/// G - obstacles penalty after move
/// D - agents penalty on the first step
pub fn cost_function_components(cfg: &MpcCostConfig, control_speed_steering: &[f64]) -> (f32, f32) {
    let MpcCostConfig {
        last_position_m,
        prev_pos_m,
        control_m,
        deadlock_m,
        deadlock_alpha,
        deadlock_c,
        eps,
        dt,
        x,
        x_goal,
        ..
    } = cfg;

    let mut pos = x.position;
    let mut ori = x.orientation;
    let dist = x_goal.position - pos;

    let ori_normalization = |ori: f32| {
        if ori < -PI {
            ori + 2.0 * PI
        } else if ori > PI {
            ori - 2.0 * PI
        } else {
            ori
        }
    };
    let mut ek = Vector3::new(dist.x, dist.y, x_goal.orientation - ori);
    ek[2] = ori_normalization(ek[2]);

    let mut H: f32 = 0.0;

    // 1. Distance to goal penalty
    let J1: f32 = (0..control_speed_steering.len())
        .step_by(2)
        .map(|k| {
            let speed = control_speed_steering[k] as f32;
            let steering = control_speed_steering[k + 1] as f32;
            let input = Vector2::new(speed, steering);

            let posxc = ori.cos() * speed * dt;
            let posyc = ori.sin() * speed * dt;
            let oric = steering * dt;

            let move_vector = Vector3::new(posxc, posyc, oric);

            // 0 step
            // {Deadlock penalty}
            let gammae = 1.0 / (1.0 + (-deadlock_alpha * (ek.norm() - deadlock_c)).exp());
            H += gammae / (speed.powi(2) + eps);

            pos.x += posxc;
            pos.y += posyc;
            ori += oric;

            // 1 step

            let res =
                (ek.transpose() * prev_pos_m * ek + input.transpose() * control_m * input).sum();
            ek -= move_vector;
            ek[2] = ori_normalization(ek[2]);

            res
        })
        .sum();

    // Nh step
    let gammae = 1.0 / (1.0 + (-deadlock_alpha * (ek.norm() - deadlock_c)).exp());
    H += gammae / ((control_speed_steering[control_speed_steering.len() - 2] as f32).powi(2) + eps);
    let J2 = (ek.transpose() * last_position_m * ek).sum();

    let J = J1 + J2;

    H *= deadlock_m;

    (J, H)
}

pub fn gradient_central_difference(cfg: &MpcCostConfig, control: &[f64], grad: &mut [f64]) {
    let n = control.len();

    // let base_cost = cost_function(
    //     cfg,
    //     local_obstacles,
    //     local_agents,
    //     static_obstacles,
    //     control,
    // ) as f64;

    let mut perturbed = vec![0_f64; control.len()];
    perturbed.copy_from_slice(control);

    let mut m;
    for i in 0..n {
        m = perturbed[i];
        perturbed[i] += cfg.h;
        let cost_forward = cost_function(cfg, &perturbed);

        perturbed[i] -= 2.0 * cfg.h;
        let cost_backward = cost_function(cfg, &perturbed);
        perturbed[i] = m;

        grad[i] = (cost_forward - cost_backward) / (2.0 * cfg.h);
    }
}

// pub fn cost_function_gradient(
//     cfg: &MpcCostConfig,
//     control_speed_steering: &[f64],
//     grad: &mut [f64],
// ) {
//     let MpcCostConfig {
//         safe_distance,
//         last_position_m,
//         prev_pos_m,
//         control_m,
//         deadlock_m,
//         deadlock_alpha,
//         deadlock_c,
//         eps,
//         dt,
//         x,
//         x_goal,
//         ..
//     } = cfg;
//
//     let mut pos = x.position;
//     let mut ori = x.orientation;
//     let dist = x_goal.position - pos;
//     let mut ek = Vector3::new(dist.x, dist.y, x_goal.orientation - ori);
//
//     // {Agents penalty}
//     let s0 = control_speed_steering[0] as f32;
//
//     // grad from p1 is
//     let m1s = (ori.cos() * dt, ori.sin() * dt);
//     let m1o = (-ori.sin() * s0 * dt, ori.cos() * s0 * dt);
//
//     // D
//     // let mut d_ds = 0.0;
//     // let mut d_do = 0.0;
//     // local_agents.iter().for_each(|(t, am)| {
//     //     // Use only currently seen agents
//     //     if *t <= 1 {
//     //         let r = (am.relative_position.0 - m1s.0, am.relative_position.1 - m1s.1);
//     //         let dist = (r.0.powi(2) + r.1.powi(2)).sqrt();
//     //         // 1.0 / (dist + eps).powi(2)
// //
//     //         // grad r is
//     //         let rds = (m1s.0, m1s.1);
//     //         let rdo = (m1o.0, m1o.1);
// //
//     //         let dist_ds = 0.5 / (r.0.powi(2) + r.1.powi(2)).powf(0.5)
//     //             * (2.0 * r.0 * rds.0 + 2.0 * r.1 * rds.1);
//     //         let dist_do = 0.5 / (r.0.powi(2) + r.1.powi(2)).powf(0.5)
//     //             * (2.0 * r.0 * rdo.0 + 2.0 * r.1 * rdo.1);
// //
//     //         let d = (safe_distance - 2.0 - dist).exp();
//     //         d_ds += d * dist_ds; // -2.0 / (dist + eps).powi(3) * (dist + eps) * dist_ds;
//     //         d_do += d * dist_do; // -2.0 / (dist + eps).powi(3) * (dist + eps) * dist_do;
//     //     }
//     // });
//
//     // grad[0] = (agents_m * d_ds) as f64;
//     // grad[1] = (agents_m * d_do) as f64;
//
//     (0..control_speed_steering.len()).step_by(2).for_each(|k| {
//         let speed = control_speed_steering[k] as f32;
//         let steering = control_speed_steering[k + 1] as f32;
//         let input = Vector2::new(speed, steering);
//
//         let steer_dt = steering * dt;
//         let steering_dt_do = *dt;
//
//         let new_ori = (ori + steer_dt);
//         let new_ori_sin = new_ori.sin();
//         let new_ori_cos = new_ori.cos();
//
//         let posxc = new_ori_cos * speed * dt;
//         let posyc = new_ori_sin * speed * dt;
//
//         let posxc_ds = new_ori_sin * dt;
//         let posyc_ds = new_ori_cos * dt;
//
//         let posxc_do = -new_ori_sin * dt * speed * dt;
//         let posyc_do = new_ori_cos * dt * speed * dt;
//
//         pos.x += posxc;
//         pos.y += posyc;
//         ori = new_ori;
//
//         let move_vector = Vector3::new(posxc, posyc, steer_dt);
//         let move_vector_do = Vector3::new(posxc_do, posyc_do, steering_dt_do);
//         let move_vector_ds = Vector3::new(posxc_ds, posyc_ds, 0.0);
//
//         let ektonh_ds = (posxc_ds, posyc_ds); // e speed derivative
//         let ektonh_do = steering_dt_do; // e rotation derivative
//
//         // {H - Deadlock penalty}
//         let gamt = (-deadlock_alpha * (ek.norm() - deadlock_c)).exp();
//         let gammae = 1.0 / (1.0 + gamt);
//         let gammae_d = -1.0 / (1.0 + gamt).powi(2) * gamt * -deadlock_alpha / ek.norm();
//         let gammae_do = gammae_d * ek_do; // TO DO: calculate ekdo
//         let gammae_ds = gammae_d * ek_ds;
//
//         // H += gammae / (speed.powi(2) + eps);
//         // grad from h is
//         let h_ds = (gammae_ds * (speed.powi(2) + eps) - gammae * (2.0 * speed))
//             / (speed.powi(2) + eps).powi(2);
//         let h_do = gammae_do / (speed.powi(2) + eps);
//
//         // {G - Obstacles penalty after move}
//         // Local obstacles are sorted
//         // let g_ds = 0.0;
//         // let g_do = 0.0;
//         // local_obstacles.iter().for_each(|&(_, id)| {
//         //     let so = &static_obstacles[id];
//         //     let proj = so.shape.project_point(&so.pose, &pos, true);
// //
//         //     let po = proj.point;
//         //     let r = (po.0 - pos.0, po.1 - pos.1);
//         //     let rds = (posxc_ds, posyc_ds);
//         //     let rdo = (posxc_do, posyc_do);
// //
//         //     let dist_ds = 0.5 / (r.0.powi(2) + r.1.powi(2)).powf(0.5)
//         //         * (2.0 * r.0 * rds.0 + 2.0 * r.1 * rds.1);
//         //     let dist_do = 0.5 / (r.0.powi(2) + r.1.powi(2)).powf(0.5)
//         //         * (2.0 * r.0 * rdo.0 + 2.0 * r.1 * rdo.1);
// //
//         //     let dist = (r.0.powi(2) + r.1.powi(2)).sqrt();
//         //     let d = (safe_distance - 2.0 - dist).exp();
//         //     d_ds += d * dist_ds; // -2.0 / (dist + eps).powi(3) * (dist + eps) * dist_ds;
//         //     d_do += d * dist_do; // -2.0 / (dist + eps).powi(3) * (dist + eps) * dist_do;
//         // });
//
//         ek -= move_vector;
//
//         // Simplified case when matrices are diagonal,
//         // because it would be too damn hard otherwise
//         // (ek.transpose() * prev_pos_m * ek + input.transpose() * control_m * input)[0];
//
//         let j_ds = 2 * ek * ektonh_ds.0 * prev_pos_m[0] + input;
//         let j_do = 2 * ek * ektonh_do * prev_pos_m[1] + ;
//
//         grad[k] = j_ds + (deadlock_m * h_ds) as f64 + (g_ds * obstacles_m) as f64;
//         grad[k + 1] = (deadlock_m * h_do) as f64 + (g_do * obstacles_m) as f64;
//     });
//     let J2 = (ek.transpose() * last_position_m * ek)[0];
//
//     // from ek
//     grad.iter_mut()
//         .step_by(2)
//         .rev()
//         .enumerate()
//         .rev()
//         .for_each(|(k, g)| {
//             *g *= k as f64;
//         })
//
//     // G *= w;
// }
