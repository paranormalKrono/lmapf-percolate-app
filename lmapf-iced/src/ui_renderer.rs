use iced::{
    Rectangle, Renderer, Theme, mouse,
    widget::{self},
};
use lmapf_core::simulation::types::simulation_state::SimulationState;

use ui_agents::UIAgent;
use ui_grid::UIGrid;

use super::UiState;

mod ui_agents;
mod ui_grid;

pub struct UIRenderer {
    pub state: SimulationState,
    pub ui_state: UiState,
}

impl<Message> widget::canvas::Program<Message> for UIRenderer {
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

        let grid_width = self.state.grid.width;
        let grid_height = self.state.grid.height;

        let cell_width = bounds.width / grid_width as f32;
        let cell_height = bounds.height / grid_height as f32;

        UIGrid::draw(
            &self.state.grid,
            (cell_width, cell_height),
            &mut frame,
            renderer,
            _theme,
            bounds,
            _cursor,
        );

        let agents = &self.state.agents;
        UIAgent::draw(
            agents,
            (cell_width, cell_height),
            &mut frame,
            renderer,
            _theme,
            bounds,
        );

        vec![frame.into_geometry()]
    }
}
