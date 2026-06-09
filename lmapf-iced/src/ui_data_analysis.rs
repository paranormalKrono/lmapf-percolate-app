use crate::ui_types::{LmapfApp, Message, UIMpcAgentVisualizer};
use iced::{
    Alignment, Background, Border, Color, Element,
    Length::{self},
    Task, Theme,
    widget::{self, Container, column, container, row, scrollable, space, text},
};

impl LmapfApp {
    pub fn view_analysis(&self) -> Element<'_, Message> {
        let simulation = &self.main_data.simulation;
        let input = &self.main_data.ui_simulation_input;
        let selected_agent = self.main_data.ui_simulation_input.selected_agent;
        let state = &self.main_data.simulation.state;

        let agent_data = if let Some(a) = selected_agent {
            let mpc = &*state.agents[a].mpc;
            let t = if let Some(status) = mpc.status {
                format!("u: {:?}, \nSolver status: {:?}", mpc.u, status)
            } else {
                format!("u: {:?}", mpc.u)
            };
            scrollable(column![text(t)].spacing(6).padding(8))
                .height(Length::Fill)
                .direction(scrollable::Direction::Vertical(
                    scrollable::Scrollbar::new().width(8).scroller_width(8),
                ))
        } else {
            scrollable(space())
        };

        let agent_information = container(
            column![if let Some(agent_id) = input.selected_agent {
                column![
                    text(format!("Агент: {}", agent_id)).size(16),
                    text("Характеристики:").size(14),
                    text(format!(
                        "Позиция: {:?}",
                        simulation.agent_position(agent_id)
                    ))
                    .size(14),
                    text(format!("Цель: {:?}", simulation.agent_target(agent_id))).size(14),
                    agent_data,
                ]
                .spacing(4)
            } else {
                column![text("Выберите агента").size(14)]
            },]
            .spacing(8)
            .padding(10),
        )
        .style(|theme: &Theme| {
            let palette = theme.extended_palette();
            container::Style {
                background: Some(Background::Color(Color::from_rgb8(12, 14, 12))),
                border: Border {
                    radius: iced::border::Radius::from(10.0),
                    width: 1.0,
                    color: palette.primary.weak.color,
                },
                ..Default::default()
            }
        });

        let simulation = column![
            widget::canvas(UIMpcAgentVisualizer {
                selected_agent,
                simulation_state: state.clone(),
                canvas_size: self.analysis_data.canvas_size,
            })
            .width(Length::Fill)
            .height(Length::Fill),
            agent_information
        ]
        .width(Length::FillPortion(2))
        .height(Length::Fill);

        let mpc_plot = column![self.analysis_data.mpc_plot.view()]
            .align_x(Alignment::Center)
            .height(Length::Fill);

        let content = row![simulation, mpc_plot].spacing(20);

        Container::new(content)
            //.style(style::Container)
            .padding(5)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .into()
    }

    pub fn update_analysis(&mut self, message: Message) -> Task<Message> {
        self.analysis_data.mpc_plot.update(message.clone());

        match message {
            Message::SimulationDataCanvasResized(value) => {
                self.analysis_data.canvas_size = value;
            }
            Message::Tick => {
                if self.main_data.is_running {
                    let state = &self.main_data.simulation.state;

                    self.analysis_data
                        .mpc_plot
                        .update_values(&state.warehouse.static_obstacles, &state.agents);
                }
            }
            Message::ApplyConfig => {
                let plot = &mut self.analysis_data.mpc_plot;
                let ss = &self.main_data.simulation.state;
                plot.static_obstacles = ss.warehouse.static_obstacles.clone();
                plot.remove_series();
                plot.create_series(ss.agents.len());
            }
            _ => {}
        }
        Task::none()
    }
}
