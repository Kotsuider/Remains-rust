use super::*;
use crate::{CELL, HEIGHT, WIDTH};

impl Rooms {
    // @as3 ported fe.rooms.Rooms.Rooms | Register the 29 named banks using local resource keys.
    pub fn new() -> Self {
        let mut r = Self::default();
        let mut index = BTreeMap::new();
        macro_rules! register {
            ($bank:expr, $($field:ident),+) => {$(index.insert(stringify!($field).to_owned(),$bank.$field.clone());)+};
        }
        register!(r, rooms_begin, rooms_surf, rooms_garages, rooms_way);
        register!(r.l_camp, rooms_rbl, rooms_covert, rooms_src);
        register!(
            r.l_serial,
            rooms_nio,
            rooms_raiders,
            rooms_core,
            rooms_mtn,
            rooms_minst
        );
        register!(
            r.l_serial2,
            rooms_workshop,
            rooms_hql,
            rooms_post,
            rooms_comm,
            rooms_art,
            rooms_pis,
            rooms_thunder,
            rooms_grave
        );
        for (id, bank) in [
            ("plant", &r.l_plant.rooms),
            ("sewer", &r.l_sewer.rooms),
            ("stable", &r.l_stable.rooms),
            ("mane", &r.l_mane.rooms),
            ("canter", &r.l_canter.rooms),
            ("mbase", &r.l_mbase.rooms),
            ("encl", &r.l_encl.rooms),
            ("pi", &r.l_pi.rooms),
            ("prob", &r.l_prob.rooms),
        ] {
            index.insert(format!("rooms_{id}"), bank.clone());
        }
        r.rooms = Value::Object(index);
        r
    }
}

impl Tile {
    // @as3 ported fe.loc.Tile.inForm | Apply the foreground, background, both sprites, geometry and durability.
    pub fn apply_form(&mut self, form: Option<&Form>) {
        let Some(f) = form else { return };
        if let Some(front) = f.front.as_ref().filter(|s| !s.is_empty()) {
            if f.tip == 2 {
                self.back = Some(front.clone());
            } else {
                self.front = Some(front.clone());
                self.fRear |= f.rear;
            }
        }
        if f.tip != 2 && f.back.as_ref().is_some_and(|s| !s.is_empty()) {
            self.zad = f.back.clone();
        }
        if f.vid > 0 {
            if self.vid == 0 {
                self.vid = f.vid;
                self.vRear |= f.rear;
            } else {
                self.vid2 = f.vid;
                self.v2Rear |= f.rear;
            }
        }
        macro_rules! apply {($($key:ident),+)=>{$(if f.$key!=0{self.$key=f.$key;})+}}
        apply!(mat, hp, thre, lurk, phis, diagon, stair);
        self.indestruct |= f.indestruct;
        self.shelf |= f.shelf;
        if self.phis > 0 {
            self.opac = 1.;
        }
    }

    // @as3 ported fe.loc.Tile.getMaxY | Flat and sloped tiles with clamped edges.
    pub fn surface_y(&self, x: f64) -> f64 {
        if self.diagon == 0 {
            return self.phY1;
        }
        let fraction = ((x - self.phX1) / (self.phX2 - self.phX1)).clamp(0., 1.);
        let t = if self.diagon > 0 {
            fraction
        } else {
            1. - fraction
        };
        self.phY2 - (self.phY2 - self.phY1) * t
    }

    // @as3 ported fe.loc.Tile.hole | Report whether clearing the cell removed solid geometry.
    pub fn hole(&mut self) -> bool {
        std::mem::take(&mut self.phis) > 0
    }

    // @as3 ported fe.loc.Tile.udar | Threshold equality permits damage. Destruction is handled by the caller.
    pub fn damage(&mut self, amount: i32) -> bool {
        if self.indestruct || amount < self.thre {
            return false;
        }
        self.hp = self.hp.wrapping_sub(amount);
        true
    }

    // @as3 ported fe.loc.Tile.setZForm | Quarter-height cut with the original opacity change.
    pub fn set_quarter(&mut self, quarter: i32) {
        self.zForm = quarter.clamp(0, 3);
        self.phY1 = (f64::from(self.Y) + f64::from(self.zForm) * 0.25) * CELL;
        if self.zForm > 0 {
            self.opac = 0.;
        }
    }

    // @as3 ported fe.loc.Tile.mainFrame | Border cell using the selected base material.
    pub fn main_frame(&mut self, form: &Form) {
        self.phis = 1;
        self.vid = 0;
        self.vid2 = 0;
        self.diagon = 0;
        self.stair = 0;
        self.mat = form.mat;
        self.front = form.id.clone();
        self.back = form.back.clone();
        self.indestruct = true;
        self.hp = 10000;
        self.opac = 1.;
    }

    // @as3 ported fe.loc.Tile.updVisi | Visibility increases by a tenth and drops immediately to lower targets.
    pub fn update_visibility(&mut self) -> f64 {
        self.visi += 0.1;
        if self.visi > self.t_visi {
            self.visi = self.t_visi;
        }
        self.visi
    }
}

#[derive(Clone, Debug, Default)]
pub struct MapBitmap {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u32>,
}

impl Land {
    // @as3 ported fe.loc.Land.prepareRooms | Retain source order including duplicate template names.
    pub fn prepare_rooms(&mut self, templates: impl IntoIterator<Item = Node>) {
        self.allRoom = templates.into_iter().map(Room::new).collect();
    }

    // @as3 ported fe.loc.Land.createMap | One transparent pixel per cell across the exclusive land bounds.
    pub fn create_map(&mut self) -> Result<(), &'static str> {
        let width = usize::try_from(self.maxLocX.saturating_sub(self.minLocX))
            .ok()
            .and_then(|n| n.checked_mul(WIDTH))
            .ok_or("invalid map width")?;
        let height = usize::try_from(self.maxLocY.saturating_sub(self.minLocY))
            .ok()
            .and_then(|n| n.checked_mul(HEIGHT))
            .ok_or("invalid map height")?;
        let len = width.checked_mul(height).ok_or("map too large")?;
        let mut pixels = Vec::new();
        pixels
            .try_reserve_exact(len)
            .map_err(|_| "map allocation failed")?;
        pixels.resize(len, 0);
        self.map = MapBitmap {
            width,
            height,
            pixels,
        };
        Ok(())
    }

    // @as3 ported fe.loc.Land.drawMap | Layer zero in X/Y order. Room painting is supplied by Location.
    pub fn draw_map(
        &mut self,
        all: bool,
        player: &Obj,
        mut draw: impl FnMut(&Location, &mut MapBitmap),
    ) -> &MapBitmap {
        self.map.pixels.fill(0);
        for (&(x, y, z), loc) in &self.locs {
            if z == 0
                && (self.minLocX..self.maxLocX).contains(&x)
                && (self.minLocY..self.maxLocY).contains(&y)
                && (all || loc.visited)
            {
                draw(loc, &mut self.map);
            }
        }
        self.ggX = f64::from(self.locX - self.minLocX) * WIDTH as f64 * CELL + player.base.X;
        self.ggY = f64::from(self.locY - self.minLocY) * HEIGHT as f64 * CELL + player.base.Y
            - player.scY / 2.;
        &self.map
    }

    fn locations(&self) -> impl Iterator<Item = &Location> {
        self.locs.iter().filter_map(|(&(x, y, z), loc)| {
            ((self.minLocX..self.maxLocX).contains(&x)
                && (self.minLocY..self.maxLocY).contains(&y)
                && (self.minLocZ..self.maxLocZ).contains(&z))
            .then_some(loc)
        })
    }

    // @as3 ported fe.loc.Land.getAll | Sum each occupied room in X/Y/Z order.
    pub fn total(&self, count: impl FnMut(&Location) -> i32) -> i32 {
        self.locations().map(count).fold(0, i32::wrapping_add)
    }

    // @as3 ported fe.loc.Land.saveObjs | Delegate to each location except on random lands.
    pub fn save_objects(&self, save: impl FnMut(&Location)) {
        if !self.rnd {
            self.locations().for_each(save);
        }
    }
}
