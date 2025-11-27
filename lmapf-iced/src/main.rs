use anyhow::Result;
use iced::{
    Alignment, Background, Border, Color, Element, Font, Length, Padding, Theme,
    alignment::{Horizontal, Vertical},
    font,
    widget::{
        Canvas, button, button::Style as ButtonStyle, checkbox, checkbox::Style as CheckboxStyle,
        column, container, container::Style as ContainerStyle, row, text, text_input, toggler,
    },
};
use lmapf_core::simulation::{
    Simulation, SimulationCfg,
    types::grid::{Density, GridConfig, GridType},
};
use rand::{Rng, rng};
use thiserror::Error;

mod ui_renderer;

use ui_renderer::UIRenderer;

struct LmapfApp {
    simulation: Simulation,
    is_running: bool,
    config: SimulationAppConfig,
    ui_state: UiState,
}

#[derive(Debug, Clone)]
struct SimulationAppConfig {
    agents_count: usize,
    simulation_cfg: SimulationCfg,
    grid_cfg: GridConfig,
}

#[derive(Debug, Clone, Default)]
struct UiState {
    selected_agent: Option<usize>,
    show_all_paths: bool,
    show_selected_only: bool,
    show_visibility_fields: bool,
    config_inputs: ConfigInputs,
    error_message: String,
}

#[derive(Debug, Clone, Default)]
struct ConfigInputs {
    agents_count: String,
    seed: String,
    obstacles_density: String,
    grid_width: String,
    grid_height: String,
}

#[derive(Debug, Clone)]
enum Message {
    Tick,
    TogglePlay,
    Reset,
    ApplyConfig,

    // UI interactions
    AgentSelected(usize),
    ToggleAllPaths(bool),
    ToggleSelectedOnly(bool),
    ToggleVisibilityFields(bool),

    // Input changes
    GridWidthChanged(String),
    GridHeightChanged(String),
    AgentsCountChanged(String),
    SeedChanged(String),
    ObstaclesDensityChanged(String),
}

impl Default for LmapfApp {
    fn default() -> Self {
        let mut rn = rng();
        let seed: u64 = rn.random();
        let simulation_cfg = SimulationCfg { seed };
        let grid_cfg = GridConfig {
            width: 20,
            height: 20,
            obstacles_density: Density(0.5_f32),
            grid_type: GridType::Randomised,
        };
        let config = SimulationAppConfig {
            agents_count: 5,
            simulation_cfg,
            grid_cfg,
        };
        let simulation = Simulation::default();
        Self {
            simulation,
            is_running: false,
            config: config.clone(),
            ui_state: UiState {
                config_inputs: ConfigInputs {
                    agents_count: config.agents_count.to_string(),
                    seed: config.simulation_cfg.seed.to_string(),
                    obstacles_density: config.grid_cfg.obstacles_density.0.to_string(),
                    grid_width: config.grid_cfg.width.to_string(),
                    grid_height: config.grid_cfg.height.to_string(),
                },
                ..Default::default()
            },
        }
    }
}

impl LmapfApp {
    fn view(&self) -> Element<'_, Message> {
        let main_content = column![
            Canvas::new(UIRenderer {
                state: self.simulation.state().clone(),
                ui_state: self.ui_state.clone(),
            })
            .width(Length::Fill)
            .height(Length::Fill),
            self.bottom_menu()
        ]
        .spacing(10)
        .padding(10)
        .align_x(Horizontal::Center)
        .width(Length::Fill)
        .height(Length::Fill);

        container(main_content)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .into()
    }

    fn bottom_menu(&self) -> Element<'_, Message> {
        // 1. Левая панель: информация о симуляции и выбранном агенте
        let left_panel = container(
            column![
                text(format!("Шаг: {}", self.simulation.state().step)).size(16),
                if let Some(agent_id) = self.ui_state.selected_agent {
                    column![
                        text(format!("Агент: {}", agent_id)).size(16),
                        text("Характеристики:").size(14),
                        text(format!(
                            "Позиция: {:?}",
                            self.simulation.agent_position(agent_id)
                        ))
                        .size(14),
                        text(format!(
                            "Цель: {:?}",
                            self.simulation.agent_target(agent_id)
                        ))
                        .size(14),
                    ]
                    .spacing(4)
                } else {
                    column![text("Выберите агента").size(14)]
                }
            ]
            .spacing(8)
            .padding(10),
        )
        .width(Length::Fixed(220.0))
        .style(|theme: &Theme| {
            let palette = theme.extended_palette();
            ContainerStyle {
                background: Some(Background::Color(Color::from_rgb8(12, 14, 12))),
                border: Border {
                    radius: iced::border::Radius::from(10.0),
                    width: 1.0,
                    color: palette.primary.weak.color,
                },
                ..Default::default()
            }
        });

        // 2. Центральная панель: параметры конфигурации
        let center_panel = container(
            column![
                text("Параметры симуляции").size(18),
                row![
                    text("Размер сетки:").width(Length::Fixed(140.0)),
                    text_input("Ширина", &self.ui_state.config_inputs.grid_width)
                        .on_input(Message::GridWidthChanged)
                        .width(Length::Fixed(60.0)),
                    text("×").width(Length::Fixed(20.0)).size(16),
                    text_input("Высота", &self.ui_state.config_inputs.grid_height)
                        .on_input(Message::GridHeightChanged)
                        .width(Length::Fixed(60.0)),
                ]
                .spacing(8)
                .align_y(Vertical::Center),
                row![
                    text("Агенты:").width(Length::Fixed(100.0)),
                    text_input("2", &self.ui_state.config_inputs.agents_count)
                        .on_input(Message::AgentsCountChanged)
                        .width(Length::Fixed(80.0))
                ]
                .spacing(10),
                row![
                    text("Seed:").width(Length::Fixed(100.0)),
                    text_input("42", &self.ui_state.config_inputs.seed)
                        .on_input(Message::SeedChanged)
                        .width(Length::Fixed(80.0))
                ]
                .spacing(10),
                row![
                    text("Плотность препятствий:").width(Length::Fixed(180.0)),
                    text_input("0.2", &self.ui_state.config_inputs.obstacles_density)
                        .on_input(Message::ObstaclesDensityChanged)
                        .width(Length::Fixed(80.0))
                ]
                .spacing(10),
                button("Применить настройки")
                    .on_press(Message::ApplyConfig)
                    .padding(8)
                    .style(|theme: &Theme, status| {
                        let palette = theme.extended_palette();
                        match status {
                            button::Status::Active => ButtonStyle {
                                background: Some(Background::Color(palette.primary.strong.color)),
                                border: Border {
                                    radius: iced::border::Radius::from(5.0),
                                    ..Default::default()
                                },
                                text_color: palette.primary.strong.text,
                                ..ButtonStyle::default()
                            },
                            button::Status::Hovered => ButtonStyle {
                                background: Some(Background::Color(palette.primary.base.color)),
                                ..ButtonStyle::default()
                            },
                            _ => ButtonStyle::default(),
                        }
                    }),
                if !self.ui_state.error_message.is_empty() {
                    text(&self.ui_state.error_message).size(14)
                } else {
                    text("")
                }
            ]
            .spacing(12)
            .padding(15),
        )
        .width(Length::Fill)
        .style(|theme: &Theme| {
            let palette = theme.extended_palette();
            ContainerStyle {
                background: Some(Background::Color(Color::from_rgb8(12, 14, 12))),
                border: Border {
                    radius: iced::border::Radius::from(10.0),
                    width: 1.0,
                    color: palette.primary.weak.color,
                },
                ..Default::default()
            }
        });

        // 3. Правая панель: управление и отображение
        let right_panel = container(
            column![
                // Управление симуляцией
                row![
                    button("Запустить")
                        .on_press(Message::TogglePlay)
                        .padding(8)
                        .style({
                            let is_running = self.is_running;
                            move |theme: &Theme, status| {
                                let palette = theme.extended_palette();
                                let base_style = if is_running {
                                    ButtonStyle {
                                        background: Some(Background::Color(
                                            palette.success.base.color,
                                        )),
                                        text_color: palette.success.base.text,
                                        ..ButtonStyle::default()
                                    }
                                } else {
                                    ButtonStyle {
                                        background: Some(Background::Color(
                                            palette.primary.base.color,
                                        )),
                                        text_color: palette.primary.base.text,
                                        ..ButtonStyle::default()
                                    }
                                };

                                match status {
                                    button::Status::Hovered => ButtonStyle {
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
                    button("Сбросить")
                        .on_press(Message::Reset)
                        .padding(8)
                        .style(|theme: &Theme, status| {
                            let palette = theme.extended_palette();
                            match status {
                                button::Status::Active | button::Status::Hovered => ButtonStyle {
                                    background: Some(Background::Color(
                                        palette.danger.strong.color,
                                    )),
                                    text_color: palette.danger.strong.text,
                                    border: Border {
                                        radius: iced::border::Radius::from(5.0),
                                        ..Default::default()
                                    },
                                    ..ButtonStyle::default()
                                },
                                _ => ButtonStyle {
                                    background: Some(Background::Color(palette.danger.base.color)),
                                    text_color: palette.danger.base.text,
                                    ..ButtonStyle::default()
                                },
                            }
                        })
                ]
                .spacing(10),
                // Настройки отображения
                text("Отображение:").size(16).width(Length::Fill),
                checkbox("Все траектории", self.ui_state.show_all_paths)
                    .on_toggle(Message::ToggleAllPaths),
                checkbox("Только выбранный агент", self.ui_state.show_selected_only)
                    .on_toggle(Message::ToggleSelectedOnly),
                checkbox("Поля видимости", self.ui_state.show_visibility_fields)
                    .on_toggle(Message::ToggleVisibilityFields),
                // Статистика
                text(format!("Всего агентов: {}", self.simulation.agent_count())).size(14),
                text(format!("Препятствий: {}", self.simulation.obstacle_count())).size(14)
            ]
            .spacing(15)
            .padding(15),
        )
        .width(Length::Fixed(280.0))
        .style(|theme: &Theme| {
            let palette = theme.extended_palette();
            ContainerStyle {
                background: Some(Background::Color(Color::from_rgb8(12, 14, 12))),
                border: Border {
                    radius: iced::border::Radius::from(10.0),
                    width: 1.0,
                    color: palette.success.weak.color,
                },
                ..Default::default()
            }
        });

        // Компоновка трёх панелей
        row![left_panel, center_panel, right_panel]
            .spacing(15)
            .padding(Padding::new(5.0))
            .align_y(Vertical::Bottom)
            .width(Length::Fill)
            .into()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Tick if self.is_running => {
                self.simulation.step();
            }
            Message::TogglePlay => {
                self.is_running = !self.is_running;
            }
            Message::Reset => {
                let data = self.config.clone();
                let res =
                    self.simulation
                        .reset(data.agents_count, &data.simulation_cfg, &data.grid_cfg);

                match res {
                    Ok(st) => self.ui_state.error_message = st,
                    Err(er) => self.ui_state.error_message = er.backtrace().to_string(),
                }
            }
            Message::ApplyConfig => {
                self.apply_config_changes();
            }
            Message::AgentSelected(agent_id) => {
                self.ui_state.selected_agent = Some(agent_id);
            }
            Message::ToggleAllPaths(value) => {
                self.ui_state.show_all_paths = value;
            }
            Message::ToggleSelectedOnly(value) => {
                self.ui_state.show_selected_only = value;
            }
            Message::ToggleVisibilityFields(value) => {
                self.ui_state.show_visibility_fields = value;
            }
            // Обработка ввода
            Message::GridWidthChanged(value) => {
                self.ui_state.config_inputs.grid_width = value;
            }
            Message::GridHeightChanged(value) => {
                self.ui_state.config_inputs.grid_height = value;
            }

            Message::AgentsCountChanged(value) => {
                self.ui_state.config_inputs.agents_count = value;
            }
            Message::SeedChanged(value) => {
                self.ui_state.config_inputs.seed = value;
            }
            Message::ObstaclesDensityChanged(value) => {
                self.ui_state.config_inputs.obstacles_density = value;
            }
            _ => {}
        }
    }

    fn apply_config_changes(&mut self) {
        // Валидация и применение настроек
        let mut valid = true;
        let mut error = String::new();

        let (width, height) = if let (Ok(w), Ok(h)) = (
            self.ui_state.config_inputs.grid_width.parse::<usize>(),
            self.ui_state.config_inputs.grid_height.parse::<usize>(),
        ) {
            if w == 0 || h == 0 {
                error = "Размеры сетки должны быть > 0".to_string();
                valid = false;
                (w, h)
            } else if w > 200 || h > 200 {
                error = "Максимальный размер сетки: 200x200".to_string();
                valid = false;
                (w, h)
            } else {
                (w, h)
            }
        } else {
            error = "Неверные размеры сетки".to_string();
            valid = false;
            (self.config.grid_cfg.width, self.config.grid_cfg.height)
        };

        // Валидация agents_count
        if let Ok(count) = self.ui_state.config_inputs.agents_count.parse::<usize>() {
            if count == 0 {
                error = "Количество агентов должно быть > 0".to_string();
                valid = false;
            } else {
                self.config.agents_count = count;
            }
        } else {
            error = "Неверное количество агентов".to_string();
            valid = false;
        }

        // Валидация seed
        if let Ok(seed) = self.ui_state.config_inputs.seed.parse::<u64>() {
            self.config.simulation_cfg.seed = seed;
        } else {
            error = "Неверный seed".to_string();
            valid = false;
        }

        // Валидация плотности препятствий
        if let Ok(density) = self.ui_state.config_inputs.obstacles_density.parse::<f32>() {
            if density < 0.0 || density > 1.0 {
                error = "Плотность должна быть в [0, 1]".to_string();
                valid = false;
            } else {
                self.config.grid_cfg.obstacles_density = Density(density);
            }
        } else {
            error = "Неверная плотность препятствий".to_string();
            valid = false;
        }

        if valid {
            let area = width * height;
            if self.config.agents_count > area {
                error = format!(
                    "Недостаточно места для {} агентов в сетке {}x{}",
                    self.config.agents_count, width, height
                );
                valid = false;
            }
        }

        if valid {
            self.config.grid_cfg.width = width;
            self.config.grid_cfg.height = height;

            // Перезапуск симуляции с новыми параметрами
            let res = Simulation::new(
                self.config.agents_count,
                &self.config.simulation_cfg,
                &self.config.grid_cfg,
            );

            match res {
                Ok(s) => {
                    self.simulation = s;
                    self.ui_state.error_message.clear();
                }
                Err(er) => self.ui_state.error_message = er.backtrace().to_string(),
            }

            self.is_running = false;
        } else {
            self.ui_state.error_message = error;
        }
    }
}

pub fn main() -> iced::Result {
    let noto_regular = Font {
        family: font::Family::Name("Noto Sans"),
        weight: font::Weight::Normal,
        stretch: font::Stretch::Normal,
        style: font::Style::Normal,
    };

    iced::application(
        "Multiagents decentralised path finder",
        LmapfApp::update,
        LmapfApp::view,
    )
    .font(include_bytes!("../res/fonts/NotoSans-Regular.ttf").as_slice())
    .font(include_bytes!("../res/fonts/NotoSans-Medium.ttf").as_slice())
    .font(include_bytes!("../res/fonts/NotoSans-Bold.ttf").as_slice())
    .font(include_bytes!("../res/fonts/noto-sans-symbols-symbols-500-normal.ttf").as_slice())
    .default_font(noto_regular)
    .run()
}
