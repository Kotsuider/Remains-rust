use remains_sim::Point;

#[derive(Default)]
pub struct Camera {
    previous: Point,
    focus: Point,
    zoom: u8,
}

impl Camera {
    // @as3 partial fe.inter.Camera.setLoc | Recenter at spawn and room transitions. The opening land uses fixed dimensions.
    pub fn enter(&mut self, at: Point) {
        self.focus = at;
        self.previous = at;
    }

    // @as3 partial fe.inter.Camera.calc | Player tracking, small upward motion damping and vertical offset. Aim and shake pending.
    pub fn tick(&mut self, at: Point) {
        self.previous = self.focus;
        let rise = self.focus.y - at.y;
        self.focus = at;
        if rise > 5. && rise < 50. {
            self.focus.y += rise * 0.75;
        }
    }

    // @as3 partial fe.inter.Camera.setZoom | Native view, cover and fit using the logical stage. No menu persistence.
    pub fn cycle(&mut self) {
        self.zoom = (self.zoom + 1) % 3;
    }

    pub fn view(&self, alpha: f64, width: u32, height: u32) -> [f32; 4] {
        let size = [width as f32, height as f32];
        let fit = (size[0] / 1920.).min(size[1] / 1000.);
        let cover = (size[0] / 1920.).max(size[1] / 1000.);
        let scale = match self.zoom {
            1 => cover,
            2 => fit,
            _ => (size[0] / 1280.).min(size[1] / 800.).max(cover),
        };
        let offset = |prev: f64, pos: f64, pixels: f32, limit: f32, bias: f32| {
            let focus = (prev + (pos - prev) * alpha) as f32;
            let span = pixels / scale;
            if span >= limit {
                (limit - span) * 0.5
            } else {
                (focus - span * 0.5 - bias).clamp(0., limit - span)
            }
        };
        [
            offset(self.previous.x, self.focus.x, size[0], 1920., 0.),
            offset(self.previous.y, self.focus.y, size[1], 1000., 100.),
            scale,
            0.,
        ]
    }
}
