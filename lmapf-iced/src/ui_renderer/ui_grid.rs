use iced::{
    Color, Point, Rectangle, Renderer, Size, Theme, mouse,
    widget::{self, canvas::Frame},
};
use lmapf_core::simulation::types::grid::Grid;

pub struct UIGrid;

impl UIGrid {
    pub fn draw(
        grid: &Grid,
        (cell_width, cell_height): (f32, f32),
        frame: &mut Frame,
        _renderer: &Renderer,
        _theme: &Theme,
        _bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) {
        for x in 0..grid.width {
            for y in 0..grid.height {
                let p = Point::new(x as f32 * cell_width, y as f32 * cell_height);
                let s = Size::new(cell_width, cell_height);
                let rect = widget::canvas::Path::rectangle(p, s);

                let color = if grid.is_obstacle(&(x, y)) {
                    Color::from_rgb8(50, 50, 120)
                } else {
                    Color::from_rgb8(0, 0, 0)
                };

                frame.fill(&rect, color);
                let stroke = widget::canvas::Stroke::default().with_color(Color::BLACK);
                frame.stroke(&rect, stroke);
            }
        }
    }
}
