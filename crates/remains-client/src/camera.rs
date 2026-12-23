use remains_sim::Point;

#[derive(Default)]
pub struct Camera {
    previous: Point,
    focus: Point,
    pub scale: f32,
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

    pub fn view(&self, alpha: f64, width: u32, height: u32) -> [f32; 4] {
        let size = [width as f32, height as f32];
        let scale = self.scale;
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
