//! One simulation and one AS3-compatible object graph per scenario.
use crate::{camera::Camera, inventory::Inventory};
use remains_import::{Coord, Land, Materials};
use remains_logic::{Result, Runtime, V};
use remains_sim::{HZ, Input, World, objects::Objects};
use std::collections::HashMap;

pub struct GameSession {
    pub world: World,
    pub room: Coord,
    pub land: Land,
    pub objects: HashMap<Coord, Objects>,
    pub camera: Camera,
    viewport: (u32, u32),
    pub materials: Materials,
    pub inventory: Inventory,
    pub logic: Logic,
}

// Handles are valid only inside this runtime. Location identity survives round trips.
pub struct Logic {
    pub rt: Runtime,
    pub player: V,
    pub invent: V,
    pub gui: V,
    cam: V,
    epoch: f64,
    world: V,
    land: V,
    locations: HashMap<Coord, V>,
}

impl Logic {
    fn new(hp: f64) -> Result<Self> {
        let c = Runtime::default();
        let world = c.instance("World");
        c.set(c.class("World"), "w", world.clone())?;
        let root = |key: &str, class: &str| c.set(world.clone(), key, c.instance(class));
        let player = root("gg", "UnitPlayer")?;
        let invent = root("invent", "Invent")?;
        let gui = root("gui", "GUI")?;
        let land = root("land", "Land")?;
        let pers = root("pers", "Pers")?;
        let cam = root("cam", "Camera")?;
        root("game", "Game")?;
        c.set(cam.clone(), "w", world.clone())?;
        c.set(cam.clone(), "maxsx", 1920.into())?;
        c.set(cam.clone(), "maxsy", 1000.into())?;
        c.set(cam.clone(), "isZoom", 0.into())?;
        root("visual", "Sprite")?;
        root("vscene", "MovieClip")?;
        let sats = root("sats", "Sats")?;
        c.set(sats.clone(), "vis", c.instance("MovieClip"))?;
        c.set(player.clone(), "sats", sats)?;
        let graphics = root("grafon", "Grafon")?;
        for key in ["ramL", "ramR", "ramT", "ramB"] {
            c.set(graphics.clone(), key, c.instance("MovieClip"))?;
        }
        for object in [&land, &gui, &pers, &invent] {
            c.set(object.clone(), "gg", player.clone())?;
        }
        c.set(pers.clone(), "skills", c.array(vec![]))?;
        for (field, v) in [
            ("player", true.into()),
            ("id", "littlepip".into()),
            ("invent", invent.clone()),
            ("pers", pers),
            ("hp", hp.into()),
            ("maxhp", hp.into()),
            ("childObjs", c.array(vec![])),
            ("currentWeapon", V::Null),
        ] {
            c.set(player.clone(), field, v)?;
        }
        for key in ["items", "weapons"] {
            c.set(invent.clone(), key, c.array(vec![]))?;
        }
        c.set(invent.clone(), "mass", c.array(vec![0.into(); 4]))?;
        for key in ["info", "holder", "weapon", "ammo"] {
            c.set(gui.clone(), key, c.instance("TextField"))?;
        }
        let vis = c.instance("MovieClip");
        c.set(vis.clone(), "textWeapon", c.instance("MovieClip"))?;
        c.set(gui.clone(), "vis", vis)?;
        Ok(Self {
            cam,
            epoch: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as f64,
            rt: c,
            player,
            invent,
            gui,
            world,
            land,
            locations: HashMap::new(),
        })
    }

    fn enter(&mut self, room: Coord, name: &str) -> Result<()> {
        let c = &self.rt;
        let loc = self
            .locations
            .entry(room)
            .or_insert_with(|| c.instance("Location"))
            .clone();
        for (key, value) in [
            ("id", name.into()),
            ("land", self.land.clone()),
            ("gg", self.player.clone()),
            ("landX", room.0.into()),
            ("landY", room.1.into()),
        ] {
            c.set(loc.clone(), key, value)?;
        }
        c.set(self.land.clone(), "locX", room.0.into())?;
        c.set(self.land.clone(), "locY", room.1.into())?;
        for obj in [&self.world, &self.land, &self.player] {
            c.set(obj.clone(), "loc", loc.clone())?;
        }
        Ok(())
    }

    fn sync_motion(&self, world: &World) -> Result<()> {
        let p = world.sample(1.);
        self.rt
            .elapsed_ms
            .set(world.ticks as f64 * 1000. / HZ as f64);
        self.rt
            .unix_ms
            .set(self.epoch + self.rt.elapsed_ms.get().floor());
        for (key, v) in [
            ("X", p.x),
            ("Y", p.y),
            ("scX", world.stats().width),
            ("scY", world.height()),
        ] {
            self.rt.set(self.player.clone(), key, v.into())?;
        }
        Ok(())
    }
}

impl GameSession {
    pub fn new(world: World, room: Coord, mut land: Land, materials: Materials) -> Result<Self> {
        let objects = land
            .iter_mut()
            .map(|(&key, r)| (key, Objects::spawn(&mut r.grid)))
            .collect();
        let mut logic = Logic::new(world.stats().hp)?;
        logic.enter(room, &land[&room].name)?;
        logic.sync_motion(&world)?;
        let mut session = Self {
            viewport: (1280, 800),
            world,
            room,
            land,
            materials,
            objects,
            logic,
            camera: Camera::default(),
            inventory: Inventory::default(),
        };
        session.camera.enter(session.world.sample(1.));
        session.zoom(0)?;
        Ok(session)
    }

    pub fn resize(&mut self, width: u32, height: u32) -> Result<()> {
        if width > 0 && height > 0 && self.viewport != (width, height) {
            self.viewport = (width, height);
            self.zoom(-1000)?;
        }
        Ok(())
    }

    pub fn cycle_zoom(&mut self) -> Result<()> {
        self.zoom(1000)
    }

    fn zoom(&mut self, request: i32) -> Result<()> {
        let (w, h) = (self.viewport.0 as f64, self.viewport.1 as f64);
        // Keep the logical stage independent of window DPI. Camera.setZoom
        // controls the world layer; only the final pixel conversion lives here.
        let pixels = (w / 1280.).min(h / 800.).max(w / 1920.).max(h / 1000.);
        let c = &self.logic.rt;
        let cam = &self.logic.cam;
        c.set(cam.clone(), "screenX", (w / pixels).into())?;
        c.set(cam.clone(), "screenY", (h / pixels).into())?;
        c.call(cam.clone(), "setZoom", vec![request.into()])?;
        self.camera.scale = (pixels * c.num(c.get(cam.clone(), "scaleV")?)) as f32;
        Ok(())
    }

    pub fn reset(&mut self, room: Coord, start: remains_sim::Point) -> Result<()> {
        let feel = self.world.feel();
        self.world = World::with_stats(start, self.world.stats());
        self.world.set_feel(feel);
        self.room = room;
        let mode = self
            .logic
            .rt
            .num(self.logic.rt.get(self.logic.cam.clone(), "isZoom")?) as i32;
        self.logic = Logic::new(self.world.stats().hp)?;
        self.zoom(mode)?;
        self.camera.enter(start);
        self.logic.enter(room, &self.land[&room].name)?;
        self.inventory = Inventory::default();
        for (&coord, r) in &mut self.land {
            r.grid.2.clear();
            self.objects.insert(coord, Objects::spawn(&mut r.grid));
        }
        self.logic.sync_motion(&self.world)
    }

    pub fn tick(&mut self, input: Input) -> Result<bool> {
        let from = self.room;
        let changed = self.world.tick_land(&self.land, &mut self.room, input);
        self.world.step_objects(
            &mut self.land.get_mut(&from).unwrap().grid,
            self.objects.get_mut(&from).unwrap(),
        );
        if changed {
            self.camera.enter(self.world.sample(1.));
            self.logic.enter(self.room, &self.land[&self.room].name)?;
        } else {
            self.camera.tick(self.world.sample(1.));
        }
        self.logic.sync_motion(&self.world)?;
        Ok(changed)
    }
}
