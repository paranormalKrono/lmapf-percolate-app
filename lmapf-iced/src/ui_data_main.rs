use iced::{
    Alignment, Background, Border, Color, Element, Length, Padding, Task, Theme,
    alignment::{Horizontal, Vertical},
    mouse::ScrollDelta,
    widget::{self, Column, MouseArea, button, checkbox, column, container, row, text, text_input},
};
use lmapf_core::types::Simulation;

use crate::ui_types::{LmapfApp, MainData, Message, UICanvasRenderer};

impl MainData {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Tick => {
                if self.is_running {
                    let simulation = &mut self.simulation;
                    if let Err(e) = simulation.step() {
                        self.error_message = format!("Ошибка шага: {}", e);
                        self.is_running = false;
                    }
                    let agents = &simulation.state.agents;
                    let mut add_time = 0.0;
                    for a in agents {
                        if let Some(s) = a.mpc.status {
                            add_time += s.solve_time().as_secs_f32();
                        }
                    }
                    self.additional_tick_time = add_time;
                }
            }
            Message::OneIteration => {
                let simulation = &mut self.simulation;
                match simulation.step() {
                    Ok(_) => self.error_message.clear(),
                    Err(e) => self.error_message = format!("Ошибка шага: {}", e),
                }
            }
            Message::Reset => {
                let simulation = &mut self.simulation;
                let simulation_config = &self.simulation_config;
                match simulation.reset(simulation_config.clone()) {
                    Ok(_) => {
                        let selected_agent = &mut self.ui_simulation_input.selected_agent;
                        if let Some(agent_id) = selected_agent
                            && simulation.agent_count() < *agent_id
                        {
                            *selected_agent = None
                        }
                        self.error_message.clear()
                    }
                    Err(e) => self.error_message = format!("Ошибка перезапуска: {}", e),
                }
            }
            Message::ApplyConfig => {
                match self.ui_simulation_config_input.get_validated_config() {
                    Ok(simulation_config) =>
                    // Rebuild simulation
                    {
                        match Simulation::new(simulation_config.clone()) {
                            Ok(simulation) => {
                                self.ui_camera.state.map_size = (
                                    simulation_config.warehouse_width,
                                    simulation_config.warehouse_height,
                                );

                                self.simulation = simulation;
                                self.simulation_config = simulation_config;
                                self.is_running = false;
                                self.error_message.clear();
                            }
                            Err(e) => {
                                self.error_message =
                                    format!("Ошибка инициализации симуляции: {}", e);
                            }
                        }
                    }
                    // Print error message
                    Err(e) => self.error_message = e,
                }
                self.ui_simulation_input.selected_agent = None
            }

            Message::SimulationCanvasResized(value) => {
                self.ui_camera.state.canvas_size = value;
                self.ui_camera.state.apply_normal_scale();
            }

            Message::TogglePlay => {
                self.is_running = !self.is_running;
            }
            _ => {}
        }
    }
}

impl LmapfApp {
    pub fn view_main(&self) -> Column<'_, Message> {
        let simulation = &self.main_data.simulation;

        let warehouse_canvas = widget::canvas(UICanvasRenderer {
            simulation_state: simulation.state.clone(),
            ui_simulation_input: self.main_data.ui_simulation_input.clone(),
            camera_state: self.main_data.ui_camera.state.clone(),
        })
        .width(Length::Fill)
        .height(Length::Fill);

        let simulation_mouse = MouseArea::new(warehouse_canvas)
            .on_scroll(|delta| match delta {
                ScrollDelta::Lines { y, .. } => Message::Zoom(y),
                ScrollDelta::Pixels { y, .. } => Message::Zoom(y),
            })
            .on_move(|p| Message::MouseMove((p.x, p.y)))
            .on_enter(Message::Enter)
            .on_exit(Message::Exit)
            .on_middle_press(Message::DragStart)
            .on_middle_release(Message::DragEnd)
            .on_press(Message::MouseLeftClick);

        let simulation = column![simulation_mouse];

        let main_content = column![simulation, self.bottom_menu()]
            .spacing(10)
            .padding(10)
            .align_x(Horizontal::Center)
            .width(Length::FillPortion(4))
            .height(Length::Fill);

        column!(row![
            main_content,
            self.main_data.ui_simulation_config_input.view()
        ])
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Center)
    }

    pub fn update_main(&mut self, message: Message) -> Task<Message> {
        self.main_data.ui_camera.update(message.clone());
        self.main_data
            .ui_simulation_config_input
            .update(message.clone());
        self.main_data.update(message.clone());
        match message {
            Message::TickInput(value) => {
                let simulation_input = &mut self.main_data.ui_simulation_input;
                simulation_input.tick_time = value.clone();
                if let Ok(value) = value.parse::<f32>() {
                    self.main_data.tick_time = value;
                }
            }
            // Other
            Message::MouseMove(value) => {
                let state = &mut self.main_data.ui_camera.state;
                let prev_pos = self.main_data.mouse_pos;
                state.drag_delta = (value.0 - prev_pos.0, value.1 - prev_pos.1);
                state.mouse_pos = value;
                self.main_data.mouse_pos = value;
            }
            Message::ToggleAllPaths(value) => {
                let simulation_input = &mut self.main_data.ui_simulation_input;
                simulation_input.show_all_paths = value;
            }
            Message::ToggleSelectedOnly(value) => {
                let simulation_input = &mut self.main_data.ui_simulation_input;
                simulation_input.show_selected = value;
            }
            Message::ToggleVisibilityGraph(value) => {
                let simulation_input = &mut self.main_data.ui_simulation_input;
                simulation_input.show_visibility_graph = value;
            }
            _ => {}
        }

        Task::none()
    }

    fn bottom_menu(&self) -> Element<'_, Message> {
        let simulation = &self.main_data.simulation;
        let ss = &simulation.state;
        let input = &self.main_data.ui_simulation_input;

        // Управление и отображение
        let control_panel = container(
            column![
                // Управление симуляцией
                row![
                    button("Запустить")
                        .on_press(Message::TogglePlay)
                        .padding(8)
                        .style({
                            let is_running = self.main_data.is_running;
                            move |theme: &Theme, status| {
                                let palette = theme.extended_palette();
                                let base_style = if is_running {
                                    button::Style {
                                        background: Some(Background::Color(
                                            palette.success.base.color,
                                        )),
                                        text_color: palette.success.base.text,
                                        ..button::Style::default()
                                    }
                                } else {
                                    button::Style {
                                        background: Some(Background::Color(
                                            palette.primary.base.color,
                                        )),
                                        text_color: palette.primary.base.text,
                                        ..button::Style::default()
                                    }
                                };

                                match status {
                                    button::Status::Hovered => button::Style {
                                        background: Some(Background::Color(if is_running {
                                            palette.success.strong.color
                                        } else {
                                            palette.primary.strong.color
                                        })),
                                        ..base_style
                                    },
                                    _ => base_style,
                                }
                            }
                        }),
                    button("Сделать шаг")
                        .on_press(Message::OneIteration)
                        .padding(8),
                    button("Сбросить")
                        .on_press(Message::Reset)
                        .padding(8)
                        .style(|theme: &Theme, status| {
                            let palette = theme.extended_palette();
                            match status {
                                button::Status::Active | button::Status::Hovered => button::Style {
                                    background: Some(Background::Color(
                                        palette.danger.strong.color,
                                    )),
                                    text_color: palette.danger.strong.text,
                                    border: Border {
                                        radius: iced::border::Radius::from(5.0),
                                        ..Default::default()
                                    },
                                    ..button::Style::default()
                                },
                                _ => button::Style {
                                    background: Some(Background::Color(palette.danger.base.color)),
                                    text_color: palette.danger.base.text,
                                    ..button::Style::default()
                                },
                            }
                        }),
                    button("Меню агента")
                        .on_press(Message::OpenAgentWindow)
                        .padding(8),
                ]
                .spacing(5)
                .width(Length::Fill)
                .align_y(Alignment::Center),
                row![
                    text("Шаг времени: ").size(16),
                    text_input("", &input.tick_time).on_input(Message::TickInput)
                ],
                text(format!("Шаг: {}", ss.step)).size(16),
                // Статистика
                text(format!(
                    "Выполненные цели: {}",
                    simulation.planner.goals_completed
                ))
                .size(16),
                text(format!("Всего агентов: {}", simulation.agent_count())).size(14),
                text(format!("Препятствий: {}", simulation.obstacle_count())).size(14),
                // Настройки отображения
                text("Отображение:").size(16).width(Length::Fill),
                row![
                    checkbox(input.show_all_paths)
                        .on_toggle(Message::ToggleAllPaths)
                        .spacing(5),
                    text(" Все траектории").size(14),
                ],
                row![
                    checkbox(input.show_selected)
                        .on_toggle(Message::ToggleSelectedOnly)
                        .spacing(5),
                    text(" Показывать характеристики выбранного агента").size(14),
                ],
                row![
                    checkbox(input.show_visibility_graph)
                        .on_toggle(Message::ToggleVisibilityGraph)
                        .spacing(5),
                    text(" Поля видимости").size(14),
                ],
                // Error
                if !self.main_data.error_message.is_empty() {
                    container(row![
                        text(self.main_data.error_message.clone()).size(14).style(
                            |_theme: &Theme| text::Style {
                                color: Some(Color::from_rgb8(220, 60, 60)),
                            }
                        ),
                    ])
                    .padding(8)
                    .style(|theme: &Theme| {
                        let palette = theme.extended_palette();
                        container::Style {
                            background: Some(Background::Color(Color::from_rgb8(40, 20, 20))),
                            border: Border {
                                radius: iced::border::Radius::from(6.0),
                                width: 1.0,
                                color: palette.danger.strong.color,
                            },
                            ..Default::default()
                        }
                    })
                } else {
                    container("")
                },
            ]
            .spacing(15)
            .padding(15),
        )
        .style(|theme: &Theme| {
            let palette = theme.extended_palette();
            container::Style {
                background: Some(Background::Color(Color::from_rgb8(12, 14, 12))),
                border: Border {
                    radius: iced::border::Radius::from(10.0),
                    width: 1.0,
                    color: palette.success.weak.color,
                },
                ..Default::default()
            }
        });

        row![control_panel.width(Length::FillPortion(2))]
            .spacing(5)
            .padding(Padding::new(4.0))
            .align_y(Vertical::Bottom)
            .width(Length::Fill)
            .into()
    }
}
