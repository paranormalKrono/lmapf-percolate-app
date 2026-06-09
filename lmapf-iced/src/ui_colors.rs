use iced::Color;

pub fn get_agent_color(agent_id: u32) -> Color {
    match agent_id {
        0 => Color::from_rgb8(230, 60, 60),  // Red
        1 => Color::from_rgb8(60, 180, 80),  // Green
        2 => Color::from_rgb8(80, 120, 220), // Blue
        3 => Color::from_rgb8(200, 150, 50), // Orange
        _ => Color::from_rgb8(150, 70, 200), // Purple
    }
}

pub fn get_agent_transparent_color(agent_id: u32) -> Color {
    match agent_id {
        0 => Color::from_rgba8(230, 60, 60, 0.2),
        1 => Color::from_rgba8(60, 180, 80, 0.2),
        2 => Color::from_rgba8(80, 120, 220, 0.2),
        3 => Color::from_rgba8(200, 150, 50, 0.2),
        _ => Color::from_rgba8(150, 70, 200, 0.2),
    }
}

pub fn get_agent_exclusive_color() -> Color {
    Color::from_rgb8(160, 37, 235)
}

// With border and arrow
pub fn get_goal_colors(agent_id: u32) -> (Color, Color, Color) {
    match agent_id {
        0 => (
            Color::from_rgb8(255, 150, 150),
            Color::from_rgb8(200, 40, 40),
            Color::from_rgb8(100, 20, 20),
        ),
        1 => (
            Color::from_rgb8(150, 230, 160),
            Color::from_rgb8(40, 140, 60),
            Color::from_rgb8(20, 70, 30),
        ),
        2 => (
            Color::from_rgb8(160, 190, 255),
            Color::from_rgb8(40, 80, 200),
            Color::from_rgb8(20, 35, 10),
        ),
        3 => (
            Color::from_rgb8(255, 210, 130),
            Color::from_rgb8(180, 120, 30),
            Color::from_rgb8(90, 60, 15),
        ),
        _ => (
            Color::from_rgb8(220, 170, 255),
            Color::from_rgb8(120, 40, 180),
            Color::from_rgb8(60, 20, 90),
        ),
    }
}
