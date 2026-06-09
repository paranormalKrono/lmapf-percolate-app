use crate::{
    ui_colors::get_agent_exclusive_color,
    ui_renderer::{ui_agents::UIAgents, ui_paths::UIPaths, ui_warehouse::UIWarehouse},
    ui_types::{Message, UICamera, UIMpcAgentVisualizer},
};
use iced::{
    Rectangle, Renderer, Theme, mouse,
    widget::{self},
    window,
};

impl widget::canvas::Program<Message> for UIMpcAgentVisualizer {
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

        let state = &self.simulation_state;

        let warehouse = &state.warehouse;
        if let Some(id) = self.selected_agent {
            let selected_agent = &state.agents[id];
            let sensor_range = selected_agent.sensor_range;
            let (scale, tr) = UICamera::get_transform_area(
                (warehouse.width, warehouse.height),
                (self.canvas_size.0, self.canvas_size.1),
                selected_agent.get_position(),
                sensor_range * 2.0,
            );

            frame.translate([tr.0, tr.1].into());
            frame.scale(scale);

            UIWarehouse::draw(true, true, false, &state.warehouse, &mut frame);
            UIPaths::draw_exclusive(selected_agent, &mut frame, renderer, _theme);
            UIAgents::draw_agent(get_agent_exclusive_color(), selected_agent, &mut frame);
            UIAgents::draw_controls(selected_agent, &mut frame);
            UIAgents::draw_semitransparent_with_exclusive(
                &state.agents,
                id as u32,
                &mut frame,
                renderer,
                _theme,
            );
        } else {
            let scale = UICamera::get_scale(
                (warehouse.width, warehouse.height),
                (self.canvas_size.0, self.canvas_size.1),
            );
            frame.scale(scale);
            UIWarehouse::draw(true, true, false, &state.warehouse, &mut frame);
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
            return Some(widget::Action::publish(
                Message::SimulationDataCanvasResized(new_size),
            ));
        }
        None
    }
}
