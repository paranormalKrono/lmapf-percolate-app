use std::str::FromStr;

use anyhow::Result;
use iced::{
    Alignment, Background, Border, Color, Element,
    Length::{self, FillPortion},
    Theme,
    alignment::Vertical,
    widget::{
        Renderer, Row, Text, button, checkbox, column, container, row, scrollable, slider, text,
        text_input,
    },
};
use lmapf_core::types::SimulationConfig;
use rand::{RngCore, rng};

use crate::{Message, ui_types::UISimulationConfigInput};

impl UISimulationConfigInput {
    pub fn view(&self) -> Element<'_, Message> {
        self.create_config_panel()
    }

    fn create_config_panel(&self) -> Element<'_, Message> {
        let Self { input } = self;

        pub fn slider_row_int<'a>(
            label: &'a str,
            value: u32,
            min: u32,
            max: u32,
            step: u32,
            on_change: impl Fn(u32) -> Message + 'a,
        ) -> Row<'a, Message, Theme, Renderer> {
            row![
                text(label).width(Length::FillPortion(7)),
                slider(min..=max, value, on_change)
                    .step(step)
                    .width(Length::FillPortion(5)),
                text(format!("{}", value)).width(Length::FillPortion(1))
            ]
            .spacing(8)
            .align_y(Vertical::Center)
            .width(FillPortion(12))
        }

        // Helper function for measures
        fn m(s: &'_ str) -> Text<'_, Theme, Renderer> {
            text(s)
                .size(14)
                .style(|_theme: &Theme| text::Style {
                    color: Some(Color::from_rgb8(180, 180, 180)),
                })
                .width(Length::FillPortion(2))
                .align_x(Alignment::Center)
                .align_y(Alignment::Center)
        }

        // Environment section with text inputs
        let environment_section = container(
            column![
                text("Окружение")
                    .size(22)
                    .align_x(Alignment::Center)
                    .align_y(Alignment::Center),
                row![
                    text("Размер:").width(Length::FillPortion(7)),
                    text_input("", &input.warehouse_width)
                        .on_input(Message::WarehouseWidthChanged)
                        .width(Length::FillPortion(2)),
                    text(" x ")
                        .size(12)
                        .width(Length::FillPortion(1))
                        .align_x(Alignment::Center)
                        .align_y(Alignment::Center),
                    text_input("", &input.warehouse_height)
                        .on_input(Message::WarehouseHeightChanged)
                        .width(Length::FillPortion(2))
                ]
                .push(m("м")),
                row![slider_row_int(
                    "Количество агентов:",
                    input.agent_count,
                    1,
                    100,
                    1,
                    Message::AgentCountChanged,
                )],
                row![slider_row_int(
                    "Количество полок:",
                    input.shelf_count,
                    1,
                    100,
                    1,
                    Message::ShelfCountChanged,
                )],
                row![
                    text("Ширина полок:").width(Length::FillPortion(7)),
                    text_input("", &input.shelf_width)
                        .on_input(Message::ShelfWidthChanged)
                        .width(Length::FillPortion(4)),
                ]
                .push(m("м")),
                row![
                    text("Длина полок:").width(Length::FillPortion(7)),
                    text_input("", &input.shelf_height)
                        .on_input(Message::ShelfHeightChanged)
                        .width(Length::FillPortion(4)),
                ]
                .push(m("м")),
            ]
            .spacing(8)
            .padding(8),
        )
        .style(|theme: &Theme| {
            let palette = theme.extended_palette();
            container::Style {
                background: Some(Background::Color(Color::from_rgb8(20, 22, 20))),
                border: Border {
                    radius: iced::border::Radius::from(8.0),
                    width: 1.0,
                    color: palette.primary.weak.color,
                },
                ..Default::default()
            }
        });

        let agent_section = container(
            column![
                text("Агенты")
                    .size(22)
                    .align_x(Alignment::Center)
                    .align_y(Alignment::Center),
                row![
                    text("Радиус агента:").width(Length::FillPortion(7)),
                    text_input("", &input.agent_radius)
                        .on_input(Message::AgentRadiusChanged)
                        .width(Length::FillPortion(4)),
                ]
                .push(m("м")),
                row![
                    text("Радиус видимости агента:").width(Length::FillPortion(7)),
                    text_input("", &input.sensor_range)
                        .on_input(Message::SensorRangeChanged)
                        .width(Length::FillPortion(4)),
                ]
                .push(m("м")),
                row![slider_row_int(
                    "Период памяти:",
                    input.agent_memory_period,
                    1,
                    100,
                    1,
                    Message::MemoryPeriodChanged,
                )],
            ]
            .spacing(8)
            .padding(8),
        )
        .style(|theme: &Theme| {
            let palette = theme.extended_palette();
            container::Style {
                background: Some(Background::Color(Color::from_rgb8(20, 22, 20))),
                border: Border {
                    radius: iced::border::Radius::from(8.0),
                    width: 1.0,
                    color: palette.primary.weak.color,
                },
                ..Default::default()
            }
        });

        // Boundaries
        let boundaries_section = container(
            column![
                text("Ограничения")
                    .size(22)
                    .align_x(Alignment::Center)
                    .align_y(Alignment::Center),
                row![
                    text("Максимальная скорость:").width(Length::FillPortion(7)),
                    text_input("", &input.max_velocity)
                        .on_input(Message::MaxVelocityChanged)
                        .width(Length::FillPortion(4)),
                ]
                .push(m("м/с")),
                row![
                    text("Максимальная скорость вращения:").width(Length::FillPortion(7)),
                    text_input("", &input.max_angular_velocity)
                        .on_input(Message::MaxAngularVelocityChanged)
                        .width(Length::FillPortion(4)),
                ]
                .push(m("м")),
                row![
                    text("Минимальная безопасная дистанция:").width(Length::FillPortion(7)),
                    text_input("", &input.min_safe_distance)
                        .on_input(Message::MinSafeDistanceChanged)
                        .width(Length::FillPortion(4)),
                ]
                .push(m("м")),
            ]
            .spacing(8)
            .padding(8),
        )
        .style(|theme: &Theme| {
            let palette = theme.extended_palette();
            container::Style {
                background: Some(Background::Color(Color::from_rgb8(20, 22, 20))),
                border: Border {
                    radius: iced::border::Radius::from(8.0),
                    width: 1.0,
                    color: palette.primary.weak.color,
                },
                ..Default::default()
            }
        });

        let mpc_section = container(
            column![
                text("MPC")
                    .size(14)
                    .style(|theme: &Theme| {
                        let palette = theme.extended_palette();
                        text::Style {
                            color: Some(palette.primary.strong.text),
                        }
                    })
                    .align_x(Alignment::Center)
                    .align_y(Alignment::Center),
                row![
                    text("Шаг dt:").width(Length::FillPortion(7)),
                    text_input("", &input.mpc_dt)
                        .on_input(Message::MpcDtChanged)
                        .width(Length::FillPortion(4)),
                ]
                .push(m("с")),
                row![slider_row_int(
                    "Используемые шаги алгоритма mpc:",
                    input.mpc_horizon,
                    1,
                    100,
                    1,
                    Message::MpcHorizonChanged,
                )],
                row![
                    text("Погрешность решателя:").width(Length::FillPortion(7)),
                    text_input("", &input.mpc_tolerance)
                        .on_input(Message::MpcToleranceChanged)
                        .width(Length::FillPortion(4)),
                ],
                row![slider_row_int(
                    "Память решателя lbfgs:",
                    input.mpc_lbfgs_memory_size,
                    1,
                    100,
                    1,
                    Message::MpcLbfgsMemorySizeChanged,
                )],
                row![
                    text("Множитель препятствий:").width(Length::FillPortion(7)),
                    text_input("", &input.mpc_obstacles_m)
                        .on_input(Message::MpcObstaclesChanged)
                        .width(Length::FillPortion(4)),
                ],
                row![
                    text("Множитель остановки:").width(Length::FillPortion(7)),
                    text_input("", &input.mpc_deadlock_m)
                        .on_input(Message::MpcDeadlockMChanged)
                        .width(Length::FillPortion(4)),
                ],
                row![
                    text("Множитель остановки C:").width(Length::FillPortion(7)),
                    text_input("", &input.mpc_deadlock_c)
                        .on_input(Message::MpcDeadlockCChanged)
                        .width(Length::FillPortion(4)),
                ],
                row![
                    text("Множитель остановки Alpha:").width(Length::FillPortion(7)),
                    text_input("", &input.mpc_deadlock_alpha)
                        .on_input(Message::MpcDeadlockAlphaChanged)
                        .width(Length::FillPortion(4)),
                ],
                row![
                    text("Множитель агентов:").width(Length::FillPortion(7)),
                    text_input("", &input.mpc_agents_m)
                        .on_input(Message::MpcAgentsMChanged)
                        .width(Length::FillPortion(4)),
                ],
                row![
                    text("Шаг градиента:").width(Length::FillPortion(7)),
                    text_input("", &input.mpc_h)
                        .on_input(Message::MpcHChanged)
                        .width(Length::FillPortion(4)),
                ],
                row![slider_row_int(
                    "Максимальное количество итераций решателя:",
                    input.mpc_max_iterations,
                    1,
                    100,
                    1,
                    Message::MpcMaxIterationsChanged,
                )],
            ]
            .spacing(8)
            .padding(8),
        )
        .style(|theme: &Theme| {
            let palette = theme.extended_palette();
            container::Style {
                background: Some(Background::Color(Color::from_rgb8(20, 22, 20))),
                border: Border {
                    radius: iced::border::Radius::from(8.0),
                    width: 1.0,
                    color: palette.primary.weak.color,
                },
                ..Default::default()
            }
        });

        // System section with seed randomization
        let system_section = container(
            column![
                text("Система")
                    .size(14)
                    .style(|theme: &Theme| {
                        let palette = theme.extended_palette();
                        text::Style {
                            color: Some(palette.primary.strong.text),
                        }
                    })
                    .align_x(Alignment::Center)
                    .align_y(Alignment::Center),
                row![
                    row![
                        text(" Случайный seed").size(12),
                        checkbox(input.random_seed)
                            .on_toggle(Message::ToggleRandomSeed)
                            .spacing(5),
                    ],
                    text_input("Seed", &input.seed)
                        .on_input(Message::SeedChanged)
                        .width(Length::FillPortion(4)),
                ]
                .spacing(10),
            ]
            .spacing(8)
            .padding(8),
        )
        .style(|theme: &Theme| {
            let palette = theme.extended_palette();
            container::Style {
                background: Some(Background::Color(Color::from_rgb8(20, 22, 20))),
                border: Border {
                    radius: iced::border::Radius::from(8.0),
                    width: 1.0,
                    color: palette.primary.weak.color,
                },
                ..Default::default()
            }
        });

        let apply_button = button("Применить настройки")
            .on_press(Message::ApplyConfig)
            .padding(10)
            .width(Length::Fill)
            .style(|theme: &Theme, status| {
                let palette = theme.extended_palette();
                match status {
                    button::Status::Active => button::Style {
                        background: Some(Background::Color(palette.primary.strong.color)),
                        border: Border {
                            radius: iced::border::Radius::from(8.0),
                            ..Default::default()
                        },
                        text_color: palette.primary.strong.text,
                        ..button::Style::default()
                    },
                    button::Status::Hovered => button::Style {
                        background: Some(Background::Color(palette.primary.base.color)),
                        ..button::Style::default()
                    },
                    _ => button::Style::default(),
                }
            });

        container(
            scrollable(
                column![
                    text("Параметры симуляции").size(20).style(|theme: &Theme| {
                        let palette = theme.extended_palette();
                        text::Style {
                            color: Some(palette.primary.strong.text),
                        }
                    }),
                    environment_section,
                    agent_section,
                    boundaries_section,
                    mpc_section,
                    system_section,
                    apply_button,
                ]
                .spacing(6)
                .padding(4),
            )
            .height(Length::Fill)
            .direction(scrollable::Direction::Vertical(
                scrollable::Scrollbar::new().width(8).scroller_width(8),
            )),
        )
        .padding(10)
        .width(Length::FillPortion(3))
        .height(Length::Fill)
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
        })
        .into()
    }

    /// Обработка сообщений только обновляет сырые значения
    pub fn update(&mut self, message: Message) {
        let Self { input } = self;

        match message {
            // Environment
            Message::SeedChanged(value) => {
                input.seed = value;
            }
            Message::ToggleRandomSeed(enabled) => {
                input.random_seed = enabled;
            }
            Message::WarehouseWidthChanged(value) => {
                input.warehouse_width = value;
            }
            Message::WarehouseHeightChanged(value) => {
                input.warehouse_height = value;
            }
            Message::AgentCountChanged(value) => {
                input.agent_count = value;
            }
            Message::ShelfCountChanged(value) => {
                input.shelf_count = value;
            }
            Message::ShelfWidthChanged(value) => {
                input.shelf_width = value;
            }
            Message::ShelfHeightChanged(value) => {
                input.shelf_height = value;
            }

            // Agent
            Message::AgentRadiusChanged(value) => {
                input.agent_radius = value;
            }
            Message::SensorRangeChanged(value) => {
                input.sensor_range = value;
            }
            Message::MemoryPeriodChanged(value) => {
                input.agent_memory_period = value;
            }

            // Agent boundaries
            Message::MaxVelocityChanged(value) => {
                input.max_velocity = value;
            }
            Message::MaxAngularVelocityChanged(value) => {
                input.max_angular_velocity = value;
            }
            Message::MinSafeDistanceChanged(value) => {
                input.min_safe_distance = value;
            }

            // Mpc
            Message::MpcDtChanged(value) => {
                input.mpc_dt = value;
            }
            Message::MpcHorizonChanged(value) => {
                input.mpc_horizon = value;
            }
            Message::MpcToleranceChanged(value) => {
                input.mpc_tolerance = value;
            }
            Message::MpcLbfgsMemorySizeChanged(value) => {
                input.mpc_lbfgs_memory_size = value;
            }
            Message::MpcObstaclesChanged(value) => {
                input.mpc_obstacles_m = value;
            }
            Message::MpcDeadlockMChanged(value) => {
                input.mpc_deadlock_m = value;
            }
            Message::MpcDeadlockAlphaChanged(value) => {
                input.mpc_deadlock_alpha = value;
            }
            Message::MpcDeadlockCChanged(value) => {
                input.mpc_deadlock_c = value;
            }
            Message::MpcAgentsMChanged(value) => {
                input.mpc_agents_m = value;
            }
            Message::MpcHChanged(value) => {
                input.mpc_h = value;
            }
            Message::MpcMaxIterationsChanged(value) => {
                input.mpc_max_iterations = value;
            }
            _ => {}
        }
    }

    fn parse_config<T>(value: &str, valid: &mut bool, err: &mut String, text: &str) -> T
    where
        T: FromStr,
        <T as std::str::FromStr>::Err: std::fmt::Display,
        T: Default,
    {
        match value.parse::<T>() {
            Ok(m) => m,
            Err(e) => {
                *valid = false;
                err.push_str(&format!("\n{}\n{}", text, &e.to_string()));
                T::default()
            }
        }
    }

    pub fn get_validated_config(&mut self) -> Result<SimulationConfig, String> {
        let Self { input } = self;

        let mut valid = true;
        let mut error = String::new();

        let pu64 = UISimulationConfigInput::parse_config;
        let pf32 = UISimulationConfigInput::parse_config;
        let pf64 = UISimulationConfigInput::parse_config;

        // 1. Environment variables
        let mut seed = 0_u64;
        if !input.random_seed {
            seed = pu64(&input.seed, &mut valid, &mut error, "Неверный сид");
        }

        let (width, height) = match (
            input.warehouse_width.parse::<f32>(),
            input.warehouse_height.parse::<f32>(),
        ) {
            (Ok(w), Ok(h)) if w >= 5.0 && h >= 5.0 && w <= 200.0 && h <= 200.0 => (w, h),
            (Err(e1), Err(e2)) => {
                error.push_str(&format!(
                    "\nНеверная ширина\n{}\nНеверная высота\n{}",
                    &e1.to_string(),
                    &e2.to_string()
                ));
                valid = false;
                (1_f32, 1_f32)
            }
            (Err(e1), _) => {
                error.push_str(&format!("\nНеверная ширина\n{}", &e1.to_string()));
                valid = false;
                (1_f32, 1_f32)
            }
            (_, Err(e2)) => {
                error.push_str(&format!("\nНеверная высота\n{}", &e2.to_string()));
                valid = false;
                (1_f32, 1_f32)
            }
            _ => {
                error.push_str("Размеры склада должны быть в диапазоне [5.0, 200.0]");
                (1_f32, 1_f32)
            }
        };

        let shelf_width = pf32(
            &input.shelf_width,
            &mut valid,
            &mut error,
            "Неверная ширина полок",
        );
        let shelf_height = pf32(
            &input.shelf_height,
            &mut valid,
            &mut error,
            "Неверная высота полок",
        );
        let agent_radius = pf32(
            &input.agent_radius,
            &mut valid,
            &mut error,
            "Неверный радиус агентов",
        );
        let sensor_range = pf32(
            &input.sensor_range,
            &mut valid,
            &mut error,
            "Неверный радиус сенсора агента",
        );
        let max_velocity = pf32(
            &input.max_velocity,
            &mut valid,
            &mut error,
            "Неверная максимальная скорость агента",
        );
        let max_angular_velocity = pf32(
            &input.max_angular_velocity,
            &mut valid,
            &mut error,
            "Неверная максимальная скорость вращения агента",
        );
        let min_safe_distance = pf32(
            &input.min_safe_distance,
            &mut valid,
            &mut error,
            "Неверная безопасная дистанция агента",
        );

        let mpc_dt = pf32(
            &input.mpc_dt,
            &mut valid,
            &mut error,
            "Неверный шаг времени dt",
        );
        let mpc_tolerance = pf64(
            &input.mpc_tolerance,
            &mut valid,
            &mut error,
            "Неверный mpc_tolerance",
        );

        let mpc_obstacles_m = pf32(
            &input.mpc_obstacles_m,
            &mut valid,
            &mut error,
            "Неверный множитель Множитель препятствий",
        );
        let mpc_deadlock_m = pf32(
            &input.mpc_deadlock_m,
            &mut valid,
            &mut error,
            "Неверный множитель Множитель остановки",
        );
        let mpc_deadlock_alpha = pf32(
            &input.mpc_deadlock_alpha,
            &mut valid,
            &mut error,
            "Неверный множитель остановки C",
        );
        let mpc_deadlock_c = pf32(
            &input.mpc_deadlock_c,
            &mut valid,
            &mut error,
            "Неверный множитель остановки Alpha",
        );
        let mpc_agents_m = pf32(
            &input.mpc_agents_m,
            &mut valid,
            &mut error,
            "Неверный множитель Множитель агентов",
        );

        let mpc_h = pf64(
            &input.mpc_h,
            &mut valid,
            &mut error,
            "Неверный шаг градиента",
        );

        // Validate spatial constraints
        if valid {
            let required_area = input.agent_count as f32
                * (min_safe_distance + agent_radius)
                * (min_safe_distance + agent_radius);
            let warehouse_area = width * height;

            if required_area > warehouse_area * 0.7 {
                error.push_str(&format!(
                    "\nСлишком много агентов: {} агентов требуют {:.1}м² при площади склада {:.1}м²\n",
                    input.agent_count, required_area, warehouse_area
                ));
                valid = false
            }
        }

        if valid {
            // Create new config with validated values
            if input.random_seed {
                seed = rng().next_u64();
                input.seed = seed.to_string();
            }

            Ok(SimulationConfig {
                seed,
                warehouse_width: width,
                warehouse_height: height,
                shelf_count: input.shelf_count,
                shelf_width,
                shelf_height,
                agent_count: input.agent_count,
                agent_radius,
                max_velocity,
                max_angular_velocity,
                sensor_range,
                mpc_dt,
                mpc_horizon: input.mpc_horizon as usize,
                mpc_tolerance,
                mpc_lbfgs_memory_size: input.mpc_lbfgs_memory_size as usize,
                min_safe_distance,
                agent_memory_period: input.agent_memory_period,

                mpc_obstacles_m,
                mpc_deadlock_m,
                mpc_deadlock_alpha,
                mpc_deadlock_c,
                mpc_agents_m,
                mpc_h,
                mpc_max_iterations: input.mpc_max_iterations as usize,
                ..Default::default()
            })
        } else {
            Err(error)
        }
    }
}
