use crate::ui_colors::{get_agent_color, get_agent_transparent_color};

use iced::{
    Color, Renderer, Theme,
    widget::{self, canvas::Frame},
};
use lmapf_core::types::{Agent, AgentMpc, AgentState};

pub struct UIAgents;

impl UIAgents {
    pub fn draw_controls(agent: &Agent, frame: &mut Frame) {
        let AgentMpc {
            min_safe_distance,
            u,
            dt,
            agent_radius,
            ..
        } = &*agent.mpc;

        let AgentState { orientation, .. } = &agent.state;

        let (x, y) = agent.get_position();
        let mut p = iced::Point::new(x, y);
        let mut ori = *orientation;
        (0..u.len()).step_by(2).for_each(|k| {
            let speed = u[k] as f32;
            let steer = u[k + 1] as f32;
            ori += dt * steer;
            let ds = dt * speed;
            let (dx, dy) = (ds * ori.cos(), ds * ori.sin());
            p.x += dx;
            p.y += dy;
            let circle = widget::canvas::Path::circle(p, *agent_radius);
            let circle_safe = widget::canvas::Path::circle(p, agent_radius + min_safe_distance);
            frame.fill(
                &circle_safe,
                Color::from_rgba8(200, 200, 200, 0.1 / (k as f32 + 1.0)),
            );
            frame.fill(
                &circle,
                Color::from_rgba8(200, 200, 200, 0.4 / (k as f32 + 1.0)),
            );
        })
    }

    pub fn draw(agents: &[Agent], frame: &mut Frame, _renderer: &Renderer, _theme: &Theme) {
        for agent in agents {
            UIAgents::draw_agent(get_agent_color(agent.id), agent, frame);
        }
    }

    pub fn draw_semitransparent_with_exclusive(
        agents: &[Agent],
        exclusive_id: u32,
        frame: &mut Frame,
        _renderer: &Renderer,
        _theme: &Theme,
    ) {
        for agent in agents.iter().filter(|&a| a.id != exclusive_id) {
            UIAgents::draw_agent(get_agent_transparent_color(agent.id), agent, frame);
        }
    }

    pub fn draw_agent(color: Color, agent: &Agent, frame: &mut Frame) {
        let (x, y) = agent.get_position();
        let p = iced::Point::new(x, y);
        let circle = widget::canvas::Path::circle(p, agent.mpc.agent_radius);
        frame.fill(&circle, color);
    }
}
