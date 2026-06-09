use crate::{
    Message,
    ui_types::{CameraState, UICamera},
};

impl UICamera {
    pub fn update(&mut self, message: Message) {
        let Self { state, input } = self;

        match message {
            Message::Zoom(delta) => {
                state.zoom_at(delta);
            }
            Message::DragStart => {
                input.dragging = true;
            }
            Message::DragEnd => {
                input.dragging = false;
            }
            Message::Enter => {
                input.entered_canvas = true;
            }
            Message::Exit => {
                input.entered_canvas = false;
                input.dragging = false;
            }
            _ => {}
        }

        if input.dragging {
            state.drag();
        }
    }

    pub fn get_scale((width, height): (f32, f32), (canvas_x, canvas_y): (f32, f32)) -> f32 {
        (canvas_x / width).min(canvas_y / height)
    }

    pub fn get_transform_area(
        (width, height): (f32, f32),
        (canvas_x, canvas_y): (f32, f32),
        (center_x, center_y): (f32, f32),
        vision_radius: f32,
    ) -> (f32, (f32, f32)) {
        let canvas_to_map = (canvas_x / width).max(canvas_y / height);

        let map_to_area;
        let vision_x;
        let vision_y;
        if width > height {
            let m = width / height;
            vision_x = vision_radius * m;
            vision_y = vision_radius;
            map_to_area = width / vision_radius;
        } else {
            let m = height / width;
            vision_x = vision_radius;
            vision_y = vision_radius * m;
            map_to_area = height / vision_radius;
        };

        let global_scale = canvas_to_map * map_to_area;

        let translation_map_x = -center_x + vision_x / 2.0;
        let translation_map_y = -center_y + vision_y / 2.0;

        let translation = (
            translation_map_x * global_scale,
            translation_map_y * global_scale,
        );

        // log!(
        //     "Scale is {}, center is ({},{}), translation is ({}, {})",
        //     global_scale,
        //     center_x,
        //     center_y,
        //     translation.0,
        //     translation.1
        // );

        (global_scale, (translation.0, translation.1))
    }
}

impl CameraState {
    pub fn new(map_size: (f32, f32)) -> Self {
        let (map_w, map_h) = map_size;
        Self {
            map_size: (map_w, map_h),
            canvas_size: (600.0, 800.0),
            drag_delta: (0.0, 0.0),
            translation: (0.0, 0.0),
            scale: 10.0,
            mouse_pos: (0.0, 0.0),
            zoom_strength: 0.05,
            drag_strength: 0.8,
        }
    }

    // Works fine
    pub fn apply_reverse_transform(&self, mp: (f32, f32)) -> (f32, f32) {
        let zoom = self.scale;
        let translation = self.get_translation();

        (mp.0 / zoom - translation.0, mp.1 / zoom - translation.1)
    }

    pub fn apply_normal_scale(&mut self) {
        let zoom = UICamera::get_scale(self.map_size, self.canvas_size);
        self.scale = zoom;
    }

    pub fn get_scale(&self) -> f32 {
        self.scale
    }

    pub fn get_translation(&self) -> (f32, f32) {
        (self.translation.0, self.translation.1)
    }

    /// Zoom while keeping mouse position fixed in world space
    pub fn zoom_at(&mut self, delta: f32) {
        let scale = self.scale;
        let (mouse_x, mouse_y) = self.mouse_pos;
        let (canvas_w, canvas_h) = self.canvas_size;

        // Zoom
        let zoom_amount = delta * self.zoom_strength;
        let zoom_factor = 1.0 + zoom_amount;
        let new_scale = (scale * zoom_factor).clamp(0.1, 30.0);
        self.scale = new_scale;
        let zs = new_scale / scale;

        // Scale the center
        self.translation.0 *= zs;
        self.translation.1 *= zs;

        // let (mouse_xn, mouse_yn) = (mouse_x / canvas_w, mouse_y / canvas_h);
        // self.offset_from_topleft.0 += (mouse_xn - 0.5) * new_zoom;
        // self.offset_from_topleft.1 -= (mouse_yn - 0.5) * new_zoom;
    }

    /// Handle drag movement
    pub fn drag(&mut self) {
        let (dx, dy) = self.drag_delta;

        self.translation.0 += dx * self.drag_strength / self.scale;
        self.translation.1 += dy * self.drag_strength / self.scale;
    }

    /// Clamp camera to warehouse boundaries
    pub fn clamp_to_map(&mut self, map_size: (f32, f32)) {
        let (map_w, map_h) = map_size;
        let (canvas_w, canvas_h) = self.canvas_size;

        let (upper_boundary_w, upper_boundary_h) =
            (canvas_w - map_w * self.scale, canvas_h - map_h * self.scale);

        if upper_boundary_w > 0.0 {
            self.translation.0 = self.translation.0.clamp(-map_w / 2.0, upper_boundary_w);
        }
        if upper_boundary_h > 0.0 {
            self.translation.1 = self.translation.1.clamp(-map_h / 2.0, upper_boundary_h);
        }
    }
}
