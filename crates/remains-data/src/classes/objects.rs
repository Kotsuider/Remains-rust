use super::*;

impl Pt {
    // @as3 ported fe.Pt.addVisual | Reparent the sprite at the front of its layer in an active location.
    pub fn add_visual(&self, scene: &mut Scene, layers: &[u64], active: bool) {
        if !active || matches!(self.loc, Value::Null | Value::Undefined) {
            return;
        }
        let Value::Handle(id) = self.vis else { return };
        let Some(&parent) = layers.get(self.sloy as usize) else {
            return;
        };
        self.remove_visual(scene);
        scene.clips[parent as usize].children.push(id);
    }
    // @as3 ported fe.Pt.remVisual | Detach only the current visual.
    pub fn remove_visual(&self, scene: &mut Scene) {
        if let Value::Handle(id) = self.vis {
            for clip in &mut scene.clips {
                clip.children.retain(|&child| child != id);
            }
        }
    }

    // @as3 ported fe.Pt.step | Empty base hook.
    pub fn step(&mut self) {}
    // @as3 ported fe.Pt.setNull | Empty base hook.
    pub fn set_null(&mut self, _force: bool) {}
}

impl Obj {
    // @as3 ported fe.Obj.Obj | Initialize the inherited point and object defaults.
    pub fn new() -> Self {
        Self::default()
    }

    // @as3 ported fe.Obj.areaTest | Exact edge contact does not intersect.
    pub fn overlaps(&self, other: Option<&Self>) -> bool {
        other.is_some_and(|o| {
            !(o.X1 >= self.X2 || o.X2 <= self.X1 || o.Y1 >= self.Y2 || o.Y2 <= self.Y1)
        })
    }

    // @as3 ported fe.Obj.bindMove | Recompute bounds from the bottom center.
    pub fn bind_move(&mut self, x: f64, y: f64) {
        self.base.X = x;
        self.base.Y = y;
        self.X1 = x - self.scX / 2.;
        self.X2 = x + self.scX / 2.;
        self.Y1 = y - self.scY;
        self.Y2 = y;
    }

    // @as3 ported fe.Obj.command | Focus the camera on this point for the show command.
    pub fn command(&self, command: &str, camera: &mut Camera) {
        if command == "show" {
            camera.showOn = true;
            camera.showX = self.base.X;
            camera.showY = self.base.Y;
        }
    }

    // @as3 ported fe.Obj.copy | Copy placement and direction without transferring identity or graphics.
    pub fn copy_placement(&self, dest: &mut Self) {
        dest.base.X = self.base.X;
        dest.base.Y = self.base.Y;
        dest.scX = self.scX;
        dest.scY = self.scY;
        dest.X1 = self.X1;
        dest.X2 = self.X2;
        dest.Y1 = self.Y1;
        dest.Y2 = self.Y2;
        dest.storona = self.storona;
    }

    // @as3 ported fe.Obj.getRasst2 | Player target uses three quarters of its height.
    pub fn distance_squared(&mut self, other: Option<&Self>, player: &Self) -> f64 {
        let target = other.unwrap_or(player);
        let fraction = if std::ptr::eq(player, target) {
            0.75
        } else {
            0.5
        };
        let dx = target.base.X - self.base.X;
        let dy = target.base.Y - target.scY * fraction - self.base.Y + self.scY / 2.;
        self.rasst2 = dx * dx + dy * dy;
        if self.rasst2.is_nan() {
            self.rasst2 = -1.;
        }
        self.rasst2
    }

    // @as3 ported fe.Obj.norma | Limit a vector without scaling short vectors up.
    pub fn cap_length(vector: &mut [f64; 2], limit: f64) {
        let [x, y] = *vector;
        let sq = x * x + y * y;
        if sq > limit * limit {
            let ratio = limit / sq.sqrt();
            *vector = [x * ratio, y * ratio];
        }
    }

    // @as3 ported fe.Obj.checkStay | Empty base hook.
    pub fn check_stay(&mut self) {}
    // @as3 ported fe.Obj.die | Empty base hook.
    pub fn die(&mut self, _reason: i32) {}
    // @as3 ported fe.Obj.locout | Empty base hook.
    pub fn leave_location(&mut self) {}
    // @as3 ported fe.Obj.setVisState | Empty base hook.
    pub fn set_visual_state(&mut self, _state: &str) {}
    // @as3 ported fe.Obj.save | Base objects have no persistent state.
    pub fn save(&self) -> Value {
        Value::Null
    }
    // @as3 ported fe.Obj.udarBullet | Base objects do not receive bullet damage.
    pub fn bullet_hit(&mut self, _bullet: &Bullet, _mode: i32) -> i32 {
        -1
    }
}

#[derive(Default)]
pub struct ArmorView<'a> {
    pub pip_active: bool,
    pub menu_armor: bool,
    pub world_state: i32,
    pub pip_id: &'a str,
    pub work_id: &'a str,
    pub alicorn: bool,
}

impl Clip {
    // @as3 ported fe.Obj.setArmor | Choose preview, work, alicorn or normal armor and fall back to frame one.
    pub fn set_armor(
        &mut self,
        view: Option<ArmorView<'_>>,
        appearance: &AppearStatics,
        labels: &BTreeMap<String, i32>,
    ) {
        let id = match view {
            None => "",
            Some(v) if v.pip_active || v.menu_armor && v.world_state == 0 => v.pip_id,
            Some(v) if !v.work_id.is_empty() => v.work_id,
            Some(v) if v.alicorn => "ali",
            _ => appearance.ggArmorId.as_deref().unwrap_or_default(),
        };
        self.frame = if id.is_empty() {
            1
        } else {
            labels.get(id).copied().unwrap_or(1)
        };
    }

    // @as3 ported fe.Obj.setColor | Visibility and color transform for each appearance layer.
    pub fn set_color(&mut self, a: &AppearStatics, layer: i32) {
        if a.transp {
            self.visible = false;
            return;
        }
        self.tint = Some(
            match layer {
                0 => &a.trFur,
                1 => &a.trHair,
                2 => {
                    self.visible = a.visHair1;
                    if !self.visible {
                        return;
                    }
                    &a.trHair1
                }
                3 => &a.trEye,
                4 => &a.trMagic,
                _ => return,
            }
            .clone(),
        );
    }
    // @as3 ported fe.Obj.setEye | Select the configured eye frame.
    pub fn set_eye(&mut self, a: &AppearStatics) {
        self.frame = a.fEye;
    }
    // @as3 ported fe.Obj.setHair | Select the configured hair frame.
    pub fn set_hair(&mut self, a: &AppearStatics) {
        self.frame = a.fHair;
    }
    // @as3 ported fe.Obj.setMorda | Select the player's expression or the neutral frame.
    pub fn set_face(&mut self, frame: Option<i32>) {
        self.frame = frame.unwrap_or(1);
    }
    // @as3 ported fe.Obj.setVisible | An active PipBuck overrides normal mane visibility.
    pub fn set_mane_visible(&mut self, a: &AppearStatics, active_pip_hide: Option<i32>) {
        self.visible = active_pip_hide.unwrap_or(a.hideMane) == 0;
    }
}

impl Area {
    // @as3 ported fe.loc.Area.setSize | Areas are anchored at the lower left corner.
    pub fn set_size(&mut self, left: f64, top: f64, right: f64, bottom: f64) {
        let obj = &mut self.base;
        obj.base.X = left;
        obj.base.Y = bottom;
        obj.X1 = left;
        obj.X2 = right;
        obj.Y1 = top;
        obj.Y2 = bottom;
        obj.scX = right - left;
        obj.scY = bottom - top;
    }
    // @as3 ported fe.loc.Area.save | Persist only the enabled flag.
    pub fn save(&self) -> Value {
        Value::Object([("enabled".into(), Value::Bool(self.enabled))].into())
    }
}

impl Bonus {
    // @as3 ported fe.loc.Bonus.setSize | Pickup bounds are centered around the point.
    pub fn set_size(&mut self) {
        let obj = &mut self.base;
        obj.scX = crate::CELL;
        obj.scY = crate::CELL;
        obj.X1 = obj.base.X - obj.scX / 2.;
        obj.X2 = obj.base.X + obj.scX / 2.;
        obj.Y1 = obj.base.Y - obj.scY / 2.;
        obj.Y2 = obj.base.Y + obj.scY / 2.;
    }
    // @as3 ported fe.loc.Bonus.save | Persist the pickup state.
    pub fn save(&self) -> Value {
        Value::Object([("sost".into(), Value::Number(self.sost.into()))].into())
    }
}
