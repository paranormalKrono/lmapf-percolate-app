use iced::{
    Color, Element, Length, Point, Rectangle, Renderer, Size, Theme, mouse,
    widget::{
        Canvas,
        canvas::{self, Stroke},
    },
};
use lmapf_core::simulation::{
    Simulation,
    types::{Agent, Grid, SimulationState},
};

struct LmapfApp {
    simulation: Simulation,
    is_running: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Tick,
    TogglePlay,
    Reset,
}

impl Default for LmapfApp {
    fn default() -> Self {
        let grid = Grid {
            width: 20,
            height: 20,
            obstacles: vec![(5, 5), (10, 10)],
        };
        let agents = vec![
            Agent {
                id: 1,
                position: (1, 1),
                target: (18, 18),
            },
            Agent {
                id: 2,
                position: (18, 1),
                target: (1, 18),
            },
        ];
        let simulation = Simulation::new(grid, agents);
        Self {
            simulation,
            is_running: false,
        }
    }
}

impl LmapfApp {
    fn update(&mut self, message: Message) {
        match message {
            Message::Tick if self.is_running => {
                self.simulation.step();
            }
            Message::TogglePlay => {
                self.is_running = !self.is_running;
            }
            Message::Reset => {
                self.simulation.reset();
                self.is_running = false;
            }
            _ => {}
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let grid = Canvas::new(GridRenderer {
            state: self.simulation.state().clone(),
        })
        .width(Length::Fill)
        .height(Length::Fill);

        iced::widget::column![
            grid,
            iced::widget::button("⏯️ Toggle").on_press(Message::TogglePlay),
            iced::widget::button("↺ Reset").on_press(Message::Reset),
        ]
        .into()
    }
}

struct GridRenderer {
    state: SimulationState,
}

impl<Message> canvas::Program<Message> for GridRenderer {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());

        let cell_width = bounds.width / self.state.grid.width as f32;
        let cell_height = bounds.height / self.state.grid.height as f32;

        for x in 0..self.state.grid.width {
            for y in 0..self.state.grid.height {
                let p = Point::new(x as f32 * cell_width, y as f32 * cell_height);
                let s = Size::new(cell_height, cell_width);
                let rect = canvas::Path::rectangle(p, s);

                let color = if self.state.grid.obstacles.contains(&(x, y)) {
                    Color::from_rgb8(50, 50, 50)
                } else {
                    Color::WHITE
                };

                frame.fill(&rect, color);
                let stroke = Stroke::default().with_color(Color::BLACK);
                frame.stroke(&rect, stroke);
            }
        }

        let agents = &self.state.agents;
        for agent in agents {
            let cx = (agent.position.0 as f32 + 0.5) * cell_width;
            let cy = (agent.position.1 as f32 + 0.5) * cell_height;
            let radius = (cell_width.min(cell_height) * 0.4).min(10.0);
            let p = Point::new(cx, cy);
            let circle = canvas::Path::circle(p, radius);
            frame.fill(&circle, Color::from_rgb8(70, 130, 180));
        }

        vec![frame.into_geometry()]
    }
}

pub fn main() -> iced::Result {
    iced::run(
        "Multiagents decentralised path finder",
        LmapfApp::update,
        LmapfApp::view,
    )
}
