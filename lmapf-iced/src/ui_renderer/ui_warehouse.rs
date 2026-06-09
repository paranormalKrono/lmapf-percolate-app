use iced::widget::canvas::{Frame, Path, Stroke};
use iced::{Color, Point as IcedPoint};
use lmapf_core::types::{StaticObstacle, WarehouseMap};

pub struct UIWarehouse;

impl UIWarehouse {
    pub fn draw(
        draw_grid: bool,
        draw_obstacles: bool,
        show_visibility_graph: bool,
        warehouse: &WarehouseMap,
        frame: &mut Frame,
    ) {
        let (width, height) = (warehouse.width, warehouse.height);

        // 1. Draw background
        let background = Path::rectangle(
            iced::Point::new(0_f32, 0_f32),
            iced::Size::new(width, height),
        );
        frame.fill(&background, Color::from_rgb8(5, 5, 5));

        // 2. Draw grid lines (subtle)
        if draw_grid {
            UIWarehouse::draw_background_grid((width, height), frame);
        }

        // 3. Draw static obstacles
        if draw_obstacles {
            for obstacle in &warehouse.static_obstacles {
                UIWarehouse::draw_obstacle(frame, obstacle);
            }
        }

        // 4. Draw visibility graph
        if show_visibility_graph {
            UIWarehouse::draw_visibility_graph(frame, warehouse);
        }
    }

    fn draw_background_grid((width, height): (f32, f32), frame: &mut Frame) {
        let grid_spacing = 1.0; // 1 meter grid
        let grid_spacing_x = grid_spacing;
        let grid_spacing_y = grid_spacing;
        let vertical_lines_count = (width / grid_spacing) as usize;
        let horizontal_lines_count = (height / grid_spacing) as usize;

        let stroke = Stroke::default()
            .with_color(Color::from_rgba8(100, 100, 100, 0.5)) // Light gray
            .with_width(1.0);

        for i in 0..=vertical_lines_count {
            let x_pos = i as f32 * grid_spacing_x;
            let line = Path::line(IcedPoint::new(x_pos, 0_f32), IcedPoint::new(x_pos, height));
            frame.stroke(&line, stroke);
        }

        for i in 0..=horizontal_lines_count {
            let y_pos = i as f32 * grid_spacing_y;
            let line = Path::line(IcedPoint::new(0_f32, y_pos), IcedPoint::new(width, y_pos));
            frame.stroke(&line, stroke);
        }
    }

    fn draw_obstacle(frame: &mut Frame, obstacle: &StaticObstacle) {
        // Transform vertices to world coordinates
        let pose = &obstacle.pose;
        let vertices: Vec<IcedPoint> = obstacle
            .shape
            .points()
            .iter()
            .map(|v| {
                let vt = pose.transform_point(v);
                IcedPoint::new(vt.x, vt.y)
            })
            .collect();

        if vertices.len() < 3 {
            return;
        }

        // Create polygon path
        let path = Path::new(|path_builder| {
            path_builder.move_to(vertices[0]);
            for &vertex in &vertices[1..] {
                path_builder.line_to(vertex);
            }
            path_builder.close();
        });

        // Draw obstacle with hardcoded colors
        frame.fill(&path, Color::from_rgb8(70, 70, 100)); // Dark blue fill

        let stroke = Stroke::default().with_color(Color::BLACK).with_width(1.5);
        frame.stroke(&path, stroke);
    }

    fn draw_visibility_graph(frame: &mut Frame, warehouse: &WarehouseMap) {
        // Draw nodes
        for node in &warehouse.visibility_graph.nodes {
            let circle = Path::circle(IcedPoint::new(node.x, node.y), 1.0);
            frame.fill(&circle, Color::from_rgba8(255, 100, 100, 0.5));
        }

        // Draw edges
        let edge_stroke = Stroke::default()
            .with_color(Color::from_rgba8(155, 50, 155, 0.5))
            .with_width(2.0);

        for (i, neighbors) in warehouse.visibility_graph.adjacency.iter().enumerate() {
            if i >= warehouse.visibility_graph.nodes.len() {
                continue;
            }

            let start = warehouse.visibility_graph.nodes[i];
            for &(j, _) in neighbors {
                if j >= warehouse.visibility_graph.nodes.len() {
                    continue;
                }

                let end = warehouse.visibility_graph.nodes[j];
                let line = Path::line(
                    IcedPoint::new(start.x, start.y),
                    IcedPoint::new(end.x, end.y),
                );
                frame.stroke(&line, edge_stroke);
            }
        }
    }
}
