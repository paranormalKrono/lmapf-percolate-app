use iced::widget::canvas::{Frame, Path, Stroke};
use iced::{Point as IcedPoint, Renderer};
use lmapf_core::types::{Agent, ReferencePath};

use crate::ui_colors::{get_agent_color, get_goal_colors};

#[derive(Debug, Clone)]
struct UIPoint {
    x: f32,
    y: f32,
}

impl From<(f32, f32)> for UIPoint {
    fn from((x, y): (f32, f32)) -> Self {
        Self { x, y }
    }
}

pub struct UIPaths;

impl UIPaths {
    pub fn draw(agents: &[Agent], frame: &mut Frame, _renderer: &Renderer, _theme: &iced::Theme) {
        for agent in agents {
            if let Some(ref_path) = &agent.ref_path {
                UIPaths::draw_reference_path(frame, agent, ref_path);
            }
            UIPaths::draw_goal_marker(frame, agent);
        }
    }

    pub fn draw_exclusive(
        agent: &Agent,
        frame: &mut Frame,
        _renderer: &Renderer,
        _theme: &iced::Theme,
    ) {
        if let Some(ref_path) = &agent.ref_path {
            UIPaths::draw_reference_path(frame, agent, ref_path);
        }
        UIPaths::draw_goal_marker(frame, agent);
    }

    fn draw_reference_path(frame: &mut Frame, agent: &Agent, path: &ReferencePath) {
        let points = path.get_points();
        if points.len() < 2 {
            return;
        }

        let path = Path::new(|path_builder| {
            let first: UIPoint = points[0].into();
            path_builder.move_to(IcedPoint::new(first.x, first.y));

            for point_tuple in &points[1..] {
                let point: UIPoint = (*point_tuple).into();
                path_builder.line_to(IcedPoint::new(point.x, point.y));
            }
        });

        // Color coding by agent ID
        let color = get_agent_color(agent.id);
        let stroke = Stroke::default()
            .with_color(color)
            .with_width(2.5)
            .with_line_cap(iced::widget::canvas::LineCap::Round)
            .with_line_join(iced::widget::canvas::LineJoin::Round);

        frame.stroke(&path, stroke);
    }

    fn draw_goal_marker(frame: &mut Frame, agent: &Agent) {
        let goal = agent.get_goal();
        if goal.is_none() {
            return;
        }
        let (goal_x, goal_y) = goal.unwrap();

        let radius = agent.mpc.agent_radius;

        let goal_circle = Path::circle(IcedPoint::new(goal_x, goal_y), radius);

        let (fill_color, border_color, ..) = get_goal_colors(agent.id);

        frame.fill(&goal_circle, fill_color);

        let border_stroke = Stroke::default().with_color(border_color).with_width(1.5);
        frame.stroke(&goal_circle, border_stroke);

        UIPaths::draw_goal_direction(frame, agent, goal_x, goal_y, radius + 1.0);
    }

    fn draw_goal_direction(
        frame: &mut Frame,
        agent: &Agent,
        goal_x: f32,
        goal_y: f32,
        offset: f32,
    ) {
        let (pos_x, pos_y) = agent.get_position();
        let dx = goal_x - pos_x;
        let dy = goal_y - pos_y;
        let distance = (dx * dx + dy * dy).sqrt();

        if distance < 0.1 {
            return;
        }

        let dir_x = dx / distance;
        let dir_y = dy / distance;
        let arrow_start_x = goal_x - dir_x * offset;
        let arrow_start_y = goal_y - dir_y * offset;
        let arrow_end_x = arrow_start_x + dir_x * 3.0;
        let arrow_end_y = arrow_start_y + dir_y * 3.0;

        // Create arrow path
        let path = Path::new(|arrow| {
            arrow.move_to(IcedPoint::new(arrow_start_x, arrow_start_y));
            arrow.line_to(IcedPoint::new(arrow_end_x, arrow_end_y));

            // Add arrowhead (triangle)
            let perp_x = -dir_y * 1.5;
            let perp_y = dir_x * 1.5;

            let arrowhead1_x = arrow_end_x + perp_x;
            let arrowhead1_y = arrow_end_y + perp_y;
            arrow.line_to(IcedPoint::new(arrowhead1_x, arrowhead1_y));
            arrow.line_to(IcedPoint::new(arrow_end_x, arrow_end_y));

            let arrowhead2_x = arrow_end_x - perp_x;
            let arrowhead2_y = arrow_end_y - perp_y;
            arrow.line_to(IcedPoint::new(arrowhead2_x, arrowhead2_y));
            arrow.close();
        });

        let color = get_goal_colors(agent.id).2;
        frame.fill(&path, color);
    }
}
