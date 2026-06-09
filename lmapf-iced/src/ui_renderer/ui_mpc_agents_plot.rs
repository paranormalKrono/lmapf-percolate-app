use iced::Element;
use iced_plot::{AxisLink, MarkerStyle, PlotWidgetBuilder, Series};
use lmapf_core::{
    simulation::planner::mpc::mpc_functions::cost_function_components,
    types::{Agent, StaticObstacle},
};

use crate::ui_types::{Message, UIMpcAgentsPlot};

impl UIMpcAgentsPlot {
    pub fn view(&self) -> Element<'_, Message> {
        self.plot.view().map(|msg| Message::UpdatePlot(msg, 1))
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::UpdatePlot(msg, _) => self.plot.update(msg),
            Message::OpenedAnalysisWindow(_) => {
                self.create_plot();
            }
            _ => {}
        }
    }

    pub fn create_plot(&mut self) {
        let plot = PlotWidgetBuilder::new()
            .with_tooltips(true)
            .with_x_axis_link(AxisLink::new()) // Link the x-axis
            .with_x_tick_formatter(|_| String::new()) // Remove tick labels
            .with_y_tick_formatter(|_| String::new())
            .build()
            .unwrap();
        self.plot = plot;
    }

    pub fn remove_series(&mut self) {
        self.plot.remove_series("distance to goal penalty");
        self.plot.remove_series("deadlock penalty");
        self.plot.remove_series("obstacles penalty after move");
        self.plot.remove_series("agents penalty on the first step");
    }

    pub fn create_series(&mut self, agents_count: usize) {
        let d: Vec<[f64; 2]> = (0..agents_count).map(|k| [k as f64, 0_f64]).collect();

        let series1 = Series::markers_only(d.clone(), MarkerStyle::circle(6.0))
            .line_solid()
            .with_label("distance to goal penalty")
            .with_color([0.9, 0.3, 0.3]);

        let series2 = Series::markers_only(d.clone(), MarkerStyle::ring(6.0))
            .line_solid()
            .with_label("deadlock penalty")
            .with_color([0.3, 0.9, 0.3]);

        let series3 = Series::markers_only(d.clone(), MarkerStyle::star(6.0))
            .line_solid()
            .with_label("obstacles penalty after move")
            .with_color([0.3, 0.3, 0.9]);

        let series4 = Series::markers_only(d, MarkerStyle::triangle(6.0))
            .line_solid()
            .with_label("agents penalty on the first step")
            .with_color([0.1, 0.1, 0.1]);

        let _ = self.plot.add_series(series1);
        let _ = self.plot.add_series(series2);
        let _ = self.plot.add_series(series3);
        let _ = self.plot.add_series(series4);
    }

    pub fn update_values(&mut self, static_obstacles: &[StaticObstacle], agents: &[Agent]) {
        let plot = &mut self.plot;

        // Update data
        let agents_components: Vec<(f32, f32, f32, f32)> = agents
            .iter()
            .map(|a| {
                let mem = &*a.memory;
                let mpc = &*a.mpc;
                cost_function_components(
                    &mpc.mpc_cost_cfg,
                    &a.memory.obstacles_times_rpositions,
                    &mem.recent_agents,
                    static_obstacles,
                    &mpc.u,
                )
            })
            .collect();

        let data1: Vec<[f64; 2]> = (0..agents.len())
            .map(|k| {
                let x = k as f64;
                [x, agents_components[k].0 as f64]
            })
            .collect();
        let data2: Vec<[f64; 2]> = (0..agents.len())
            .map(|k| {
                let x = k as f64;
                [x, agents_components[k].1 as f64]
            })
            .collect();
        let data3: Vec<[f64; 2]> = (0..agents.len())
            .map(|k| {
                let x = k as f64;
                [x, agents_components[k].2 as f64]
            })
            .collect();
        let data4: Vec<[f64; 2]> = (0..agents.len())
            .map(|k| {
                let x = k as f64;
                [x, agents_components[k].3 as f64]
            })
            .collect();

        plot.set_series_positions("distance to goal penalty", &data1);
        plot.set_series_positions("deadlock penalty", &data2);
        plot.set_series_positions("obstacles penalty after move", &data3);
        plot.set_series_positions("agents penalty on the first step", &data4);
    }
}
