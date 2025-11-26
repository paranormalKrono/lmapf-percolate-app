use iced::{
    Color, Point, Rectangle, Renderer, Theme,
    widget::{self, canvas::Frame},
};
use lmapf_core::simulation::types::Agent;

pub struct UIAgent;

impl UIAgent {
    pub fn draw(
        agents: &Vec<Agent>,
        (cell_width, cell_height): (f32, f32),
        frame: &mut Frame,
        _renderer: &Renderer,
        _theme: &Theme,
        _bounds: Rectangle,
    ) {
        for agent in agents {
            let (x, y) = agent.position;
            let cx = (x as f32 + 0.5) * cell_width;
            let cy = (y as f32 + 0.5) * cell_height;
            let radius = (cell_width.min(cell_height) * 0.4).min(10.0);
            let p = Point::new(cx, cy);
            let circle = widget::canvas::Path::circle(p, radius);
            frame.fill(&circle, Color::from_rgb8(70, 130, 180));
        }
    }
}
