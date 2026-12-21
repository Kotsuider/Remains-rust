use super::*;

impl BlitAnim {
    // @as3 ported fe.serv.BlitAnim.restart | Clear stop and restore the first frame.
    pub fn restart(&mut self) {
        self.st = false;
        self.f = self.firstf.into();
    }

    // @as3 ported fe.serv.BlitAnim.setStab | Manual frame selection uses an absolute fraction.
    pub fn set_stab(&mut self, fraction: f64) {
        self.f = fraction.clamp(0., 0.999) * f64::from(self.maxf);
    }

    // @as3 ported fe.serv.BlitAnim.step | Preserve fractional overshoot until the next tick.
    pub fn step(&mut self) {
        if self.stab {
            return;
        }
        if self.f < f64::from(self.firstf) + f64::from(self.maxf) - 1. {
            self.f += self.df;
        } else if self.replay {
            self.f = self.retf.into();
        } else {
            self.st = true;
        }
    }
}

impl Camera {
    // @as3 ported fe.inter.Camera.setKoord | Transform both coordinates using the view zoom and offsets.
    pub fn screen_position(&self, x: f64, y: f64) -> [f64; 2] {
        let scale = self.scaleV.numeric();
        [
            x * scale + f64::from(self.vx),
            y * scale + f64::from(self.vy),
        ]
    }
}

impl TextLoader {
    // @as3 ported fe.TextLoader.funProgress | Publish the same fraction to the loader and the world.
    pub fn progress(&mut self, world: &mut World, loaded: u64, total: u64) {
        self.progressLoad = loaded as f64 / total as f64;
        world.textProgressLoad = self.progressLoad;
    }
}

impl LandLoader {
    // @as3 ported fe.loc.LandLoader.ioErrorHandler | Append a single line without discarding earlier messages.
    pub fn io_error(&self, world: &mut World) {
        let file = self.roomsFile.as_deref().unwrap_or("null");
        world
            .load_log
            .get_or_insert_with(String::new)
            .push_str(&format!("IOerror {file}\n"));
    }
}
