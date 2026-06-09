use iced::{Rectangle, Renderer, Theme, mouse, widget, window};

use crate::{
    ui_renderer::{ui_agents::UIAgents, ui_paths::UIPaths, ui_warehouse::UIWarehouse},
    ui_types::{Message, UICanvasRenderer},
};

impl widget::canvas::Program<Message> for UICanvasRenderer {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<widget::canvas::Geometry> {
        let mut frame = widget::canvas::Frame::new(renderer, bounds.size());

        let simulation_state = &self.simulation_state;
        let ui_simulation_input = &self.ui_simulation_input;
        let camera_state = self.camera_state.clone();

        let tr = camera_state.get_translation();
        // frame.translate([tr.0, tr.1].into());
        frame.scale(camera_state.get_scale());

        UIWarehouse::draw(
            true,
            true,
            ui_simulation_input.show_visibility_graph,
            &simulation_state.warehouse,
            &mut frame,
        );

        let agents = &simulation_state.agents;
        UIAgents::draw(agents, &mut frame, renderer, _theme);

        if let Some(id) = ui_simulation_input.selected_agent {
            if ui_simulation_input.show_all_paths {
                UIPaths::draw(agents, &mut frame, renderer, _theme);
            } else if ui_simulation_input.show_selected {
                UIPaths::draw_exclusive(&agents[id], &mut frame, renderer, _theme);
            }
        } else if ui_simulation_input.show_all_paths {
            UIPaths::draw(agents, &mut frame, renderer, _theme);
        }
        vec![frame.into_geometry()]
    }

    fn update(
        &self,
        _state: &mut Self::State,
        event: &iced::Event,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Option<widget::Action<Message>> {
        if let iced::Event::Window(event) = event
            && let window::Event::Resized(_) = event
        {
            let new_size = (bounds.width, bounds.height);
            return Some(widget::Action::publish(Message::SimulationCanvasResized(
                new_size,
            )));
        }
        None
    }
}
