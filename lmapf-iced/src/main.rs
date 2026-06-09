use std::collections::LinkedList;

use iced::{
    Element, Font, Subscription, Task, font, time,
    widget::space,
    window::{self, Settings},
};

use crate::ui_types::{LmapfApp, Message};

mod ui_colors;
mod ui_data_analysis;
mod ui_data_main;
mod ui_logger;
mod ui_renderer;
mod ui_simulation_config_input;
mod ui_types;

pub fn main() -> iced::Result {
    let noto_regular = Font {
        family: font::Family::Name("Noto Sans"),
        weight: font::Weight::Normal,
        stretch: font::Stretch::Normal,
        style: font::Style::Normal,
    };

    iced::daemon(LmapfApp::boot, LmapfApp::update, LmapfApp::view)
        .subscription(LmapfApp::subscription)
        .antialiasing(true)
        // .decorations(true)
        .title("LMAPF environment")
        .font(include_bytes!("../res/fonts/NotoSans-Regular.ttf").as_slice())
        .font(include_bytes!("../res/fonts/NotoSans-Medium.ttf").as_slice())
        .font(include_bytes!("../res/fonts/NotoSans-Bold.ttf").as_slice())
        .font(include_bytes!("../res/fonts/noto-sans-symbols-symbols-500-normal.ttf").as_slice())
        .default_font(noto_regular)
        .run()
}

impl LmapfApp {
    fn boot() -> (Self, Task<Message>) {
        let (_, open_task) = window::open(Settings::default());
        let app = LmapfApp::default();

        (app, open_task.map(Message::OpenedMainWindow))
    }

    fn subscription(&self) -> Subscription<Message> {
        let mut subs = LinkedList::new();

        let mw = &self.main_data;
        if mw.is_running {
            let tt = mw.tick_time;
            let add = mw.additional_tick_time;

            let elapse = tt.max(add);

            if tt > 0.0 {
                subs.push_front(
                    time::every(std::time::Duration::from_secs_f32(elapse))
                        .map(|_| -> Message { Message::Tick }),
                );
            }
        }

        subs.push_front(window::close_events().map(Message::CloseWindow));
        Subscription::batch(subs)
    }

    fn view(&self, window_id: window::Id) -> Element<'_, Message> {
        if self.main_window_id.is_some() && window_id == self.main_window_id.unwrap() {
            return self.view_main().into();
        } else if self.agent_window_id.is_some() && window_id == self.agent_window_id.unwrap() {
            return self.view_analysis();
        }

        space().into()
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        let mut l = LinkedList::new();
        l.push_front(self.update_main(message.clone()));
        l.push_front(self.update_analysis(message.clone()));

        match message {
            Message::CloseWindow(value) => {
                if self.agent_window_id.is_some() && value == self.agent_window_id.unwrap() {
                    self.is_agent_window_opened = false;
                }
            }
            Message::OpenAgentWindow => {
                if !self.is_agent_window_opened {
                    self.is_agent_window_opened = true;
                    let (_, open_task) = window::open(Settings::default());
                    l.push_front(open_task.map(Message::OpenedAnalysisWindow));
                }
            }
            Message::OpenedMainWindow(value) => {
                self.main_window_id = Some(value);
            }
            Message::OpenedAnalysisWindow(value) => {
                self.agent_window_id = Some(value);
            }
            Message::MouseLeftClick => {
                let camera_state = &self.main_data.ui_camera.state;
                let mp = camera_state.apply_reverse_transform(self.main_data.mouse_pos);
                for agent in &self.main_data.simulation.state.agents {
                    let pos = agent.state.position;
                    let xdist = mp.0 - pos.x;
                    let ydist = mp.1 - pos.y;
                    if (xdist.powi(2) + ydist.powi(2)).sqrt() < agent.mpc.agent_radius {
                        let selected = Some(agent.id as usize);
                        self.main_data.ui_simulation_input.selected_agent = selected;
                        break;
                    }
                }
            }
            _ => {}
        }

        Task::batch(l)
    }
}
