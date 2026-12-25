//! Container availability and presentation. Invent, Item and Weapon own the live counts.
use crate::session::{GameSession, Logic};
use remains_import::{Coord, Materials};
use remains_logic::{Flow, Result, V};
use std::collections::HashSet;
use winit::keyboard::KeyCode;

#[derive(Default)]
pub struct Inventory {
    pub(crate) taken: HashSet<(Coord, usize)>,
    open: bool,
    page: usize,
    // Rendered text only. Never read back into gameplay.
    lines: Vec<String>,
}

pub const PAGE: usize = 8;

pub(crate) struct InventorySnapshot {
    pub items: Vec<(String, u32)>,
    pub weapons: Vec<(String, f64, f64)>,
    pub equipped: Option<String>,
}

impl Logic {
    pub(crate) fn snapshot_inventory(&self) -> Result<InventorySnapshot> {
        let c = &self.rt;
        let items_obj = c.get(self.invent.clone(), "items")?;
        let mut items = Vec::new();
        for id in c.keys(items_obj.clone())? {
            let n = c.num(c.get(c.get(items_obj.clone(), &id)?, "kol")?) as u32;
            if n > 0 {
                items.push((id, n));
            }
        }
        items.sort();

        let weapons_obj = c.get(self.invent.clone(), "weapons")?;
        let mut weapons = Vec::new();
        for id in c.keys(weapons_obj.clone())? {
            let w = c.get(weapons_obj.clone(), &id)?;
            if c.truth(w.clone()) {
                let hold = c.num(c.get(w.clone(), "hold")?);
                let dmg = c.num(c.get(w, "damage")?);
                weapons.push((id, hold, if dmg.is_finite() { dmg } else { 0.0 }));
            }
        }
        weapons.sort_by(|a, b| a.0.cmp(&b.0));

        let equipped = c
            .get(self.player.clone(), "currentWeapon")
            .ok()
            .filter(|w| c.truth(w.clone()))
            .and_then(|w| c.get(w, "id").ok())
            .map(|id| c.text(id));
        Ok(InventorySnapshot {
            items,
            weapons,
            equipped,
        })
    }

    pub(crate) fn restore_inventory(
        &self,
        items: &[(String, u32)],
        weapons: &[(String, f64, f64)],
        equipped: Option<&str>,
        data: &Materials,
    ) -> Result<()> {
        let c = &self.rt;
        c.set(self.invent.clone(), "items", c.array(vec![]))?;
        c.set(self.invent.clone(), "weapons", c.array(vec![]))?;
        c.set(self.invent.clone(), "mass", c.array(vec![0.into(); 4]))?;
        c.set(self.player.clone(), "currentWeapon", V::Null)?;
        for (id, count) in items {
            self.receive(id, *count, data)?;
        }
        for (id, hold, dmg) in weapons {
            let wmap = c.get(self.invent.clone(), "weapons")?;
            let mut gun = c.get(wmap.clone(), id)?;
            if !c.truth(gun.clone()) {
                gun = c.instance("Weapon");
                let (ammo, cap, hp, skill, level, kind) = data
                    .magazines
                    .get(id)
                    .map(|s| (s.ammo.as_str(), s.capacity, s.hp, s.skill, s.level, s.kind))
                    .unwrap_or(("p32", 5, 100.0, 0, 1, 0));
                for (k, v) in [
                    ("id", id.as_str().into()),
                    ("owner", self.player.clone()),
                    ("nazv", id.as_str().into()),
                    ("ammo", ammo.into()),
                    ("ammoTarg", ammo.into()),
                    ("holder", cap.into()),
                    ("hold", (*hold).into()),
                    ("hp", hp.into()),
                    ("maxhp", hp.into()),
                    ("skill", skill.into()),
                    ("lvl", level.into()),
                    ("tip", kind.into()),
                    ("rashod", 1.into()),
                    ("sndReload", "".into()),
                    ("damage", (*dmg).into()),
                ] {
                    c.set(gun.clone(), k, v)?;
                }
                c.set(wmap, id, gun.clone())?;
            } else {
                c.set(gun.clone(), "hold", (*hold).into())?;
                if *dmg > 0.0 {
                    c.set(gun.clone(), "damage", (*dmg).into())?;
                }
            }
        }
        if let Some(id) = equipped {
            let wmap = c.get(self.invent.clone(), "weapons")?;
            let gun = c.get(wmap, id)?;
            if c.truth(gun.clone()) {
                self.equip(gun)?;
            }
        }
        let _ = c.call(self.gui.clone(), "setWeapon", vec![]);
        Ok(())
    }

    #[cfg(test)]
    pub fn equip_test_weapon(&self, id: &str, loaded: u32) -> Result<()> {
        let c = &self.rt;
        let gun = c.instance("Weapon");
        for (k, v) in [
            ("id", id.into()),
            ("owner", self.player.clone()),
            ("ammo", "p32".into()),
            ("ammoTarg", "p32".into()),
            ("holder", 5.into()),
            ("hold", loaded.into()),
            ("hp", 100.into()),
            ("maxhp", 100.into()),
            ("damage", 14.into()),
        ] {
            c.set(gun.clone(), k, v)?;
        }
        c.set(self.player.clone(), "currentWeapon", gun.clone())?;
        let weapons = c.get(self.invent.clone(), "weapons")?;
        c.set(weapons, id, gun)?;
        Ok(())
    }

    fn item(&self, id: &str, data: &Materials) -> Result<V> {
        let c = &self.rt;
        let items = c.get(self.invent.clone(), "items")?;
        let old = c.get(items.clone(), id)?;
        if c.truth(old.clone()) {
            return Ok(old);
        }
        let item = c.instance("Item");
        for (k, v) in [
            ("id", id.into()),
            ("nazv", id.into()),
            ("kol", 0.into()),
            (
                "mass",
                data.ammo_mass.get(id).copied().unwrap_or_default().into(),
            ),
        ] {
            c.set(item.clone(), k, v)?;
        }
        c.set(items, id, item)
    }

    fn equip(&self, gun: V) -> Result<()> {
        let c = &self.rt;
        c.set(self.player.clone(), "currentWeapon", gun.clone())?;
        c.set(c.get(self.player.clone(), "childObjs")?, "0", gun)?;
        Ok(())
    }

    pub(crate) fn equip_by_id(&self, id: &str) -> Result<bool> {
        let c = &self.rt;
        let wmap = c.get(self.invent.clone(), "weapons")?;
        let gun = c.get(wmap, id)?;
        if !c.truth(gun.clone()) {
            return Ok(false);
        }
        self.equip(gun)?;
        let _ = c.call(self.gui.clone(), "setWeapon", vec![]);
        Ok(true)
    }

    pub(crate) fn localize_name(&self, cat: &str, id: &str) -> String {
        let c = &self.rt;
        c.call(c.class("Res"), "txt", vec![cat.into(), id.into()])
            .map(|v| c.text(v))
            .ok()
            .filter(|s| !s.is_empty() && s != "undefined" && s != "null" && !s.starts_with('*'))
            .unwrap_or_else(|| id.to_owned())
    }

    pub(crate) fn weapon_reserve(&self, id: &str) -> u32 {
        let c = &self.rt;
        let Ok(wmap) = c.get(self.invent.clone(), "weapons") else {
            return 0;
        };
        let Ok(gun) = c.get(wmap, id) else {
            return 0;
        };
        let Ok(ammo_id) = c.get(gun, "ammo").map(|v| c.text(v)) else {
            return 0;
        };
        let Ok(items) = c.get(self.invent.clone(), "items") else {
            return 0;
        };
        let Ok(item) = c.get(items, &ammo_id) else {
            return 0;
        };
        if !c.truth(item.clone()) {
            return 0;
        }
        c.get(item, "kol").map(|v| c.num(v) as u32).unwrap_or(0)
    }

    fn receive(&self, id: &str, count: u32, data: &Materials) -> Result<()> {
        let c = &self.rt;
        let entry = self.item(id, data)?;
        let mass = c.num(c.get(entry.clone(), "mass")?);
        let old = c.num(c.get(entry, "kol")?);
        if old + f64::from(count) > f64::from(i32::MAX) {
            return Err(Flow::Error(format!("Invalid stack {id}")));
        }
        c.call(
            self.invent.clone(),
            "plusItem",
            vec![id.into(), count.into()],
        )?;
        if mass != 0. {
            let weights = c.get(self.invent.clone(), "mass")?;
            let total = c.num(c.get(weights.clone(), "2")?);
            c.set(weights, "2", (total + mass * f64::from(count)).into())?;
        }
        if let Some(spec) = data.magazines.get(id)
            && data.ammo_mass.contains_key(&spec.ammo)
        {
            self.item(&spec.ammo, data)?;
            let weapons = c.get(self.invent.clone(), "weapons")?;
            let mut gun = c.get(weapons.clone(), id)?;
            if !c.truth(gun.clone()) {
                gun = c.instance("Weapon");
                for (field, v) in [
                    ("id", id.into()),
                    ("owner", self.player.clone()),
                    ("nazv", id.into()),
                    ("ammo", spec.ammo.clone().into()),
                    ("ammoTarg", spec.ammo.clone().into()),
                    ("holder", spec.capacity.into()),
                    ("hold", 0.into()),
                    ("hp", spec.hp.into()),
                    ("maxhp", spec.hp.into()),
                    ("skill", spec.skill.into()),
                    ("lvl", spec.level.into()),
                    ("tip", spec.kind.into()),
                    ("rashod", 1.into()),
                    ("sndReload", "".into()),
                ] {
                    c.set(gun.clone(), field, v)?;
                }
                c.set(weapons, id, gun.clone())?;
            }
            self.equip(gun)?;
        }
        Ok(())
    }

    fn current(&self) -> Result<V> {
        self.rt.get(self.player.clone(), "currentWeapon")
    }

    fn cycle(&self) -> Result<()> {
        let c = &self.rt;
        let guns = c.get(self.invent.clone(), "weapons")?;
        let mut ids = c.keys(guns.clone())?;
        if ids.is_empty() {
            return Ok(());
        }
        ids.sort();
        let current = self.current()?;
        let next = if c.truth(current.clone()) {
            let id = c.text(c.get(current, "id")?);
            ids.partition_point(|key| key <= &id) % ids.len()
        } else {
            0
        };
        self.equip(c.get(guns, &ids[next])?)
    }

    fn transfer(&self, method: &str) -> Result<()> {
        let c = &self.rt;
        let gun = self.current()?;
        if !c.truth(gun.clone()) {
            return Ok(());
        }
        let ammo = c.text(c.get(gun.clone(), "ammo")?);
        let rounds = c.get(c.get(self.invent.clone(), "items")?, &ammo)?;
        let weights = c.get(self.invent.clone(), "mass")?;
        let snapshot = || -> Result<_> {
            Ok((
                c.num(c.get(gun.clone(), "hold")?),
                c.num(c.get(rounds.clone(), "kol")?),
                c.num(c.get(weights.clone(), "2")?),
            ))
        };
        let (loaded, reserve, total) = snapshot()?;
        c.call(gun.clone(), method, vec![])?;
        let (hold, left, weight) = snapshot()?;
        let mass = c.num(c.get(rounds, "mass")?);
        if hold > c.num(c.get(gun, "holder")?)
            || hold != f64::from(hold as u32)
            || left != f64::from(left as u32)
            || hold + left != loaded + reserve
            || !weight.is_finite()
            || (weight - total - (left - reserve) * mass).abs() > 1e-6
        {
            return Err(Flow::Error(format!("Invalid ammo transfer for {ammo}")));
        }
        Ok(())
    }

    fn readout(&self) -> Result<Option<(String, String)>> {
        let c = &self.rt;
        let gun = self.current()?;
        if !c.truth(gun.clone()) {
            return Ok(None);
        }
        c.call(self.gui.clone(), "setWeapon", vec![])?;
        let field = |key: &str, prop: &str| -> Result<String> {
            Ok(c.text(c.get(c.get(self.gui.clone(), key)?, prop)?))
        };
        let html = field("holder", "htmlText")?;
        let holder = html
            .split_once('>')
            .and_then(|(_, s)| s.strip_suffix("</span>"))
            .ok_or_else(|| Flow::Error(format!("Invalid GUI holder {html}")))?;
        let ammo = field("ammo", "text")?;
        let id = c.text(c.get(gun.clone(), "id")?);
        let state = match c.num(c.call(gun, "status", vec![])?) as u32 {
            0 => "READY",
            2 => "RELOAD",
            4 => "EMPTY",
            _ => "BUSY",
        };
        Ok(Some((
            id.clone(),
            format!("{id}  {ammo}  {holder}  {state}"),
        )))
    }
}

impl GameSession {
    pub fn nearby(&self) -> Option<usize> {
        let at = self.world.sample(1.);
        let grid = &self.land[&self.room].grid;
        self.objects[&self.room]
            .bodies
            .iter()
            .enumerate()
            .filter_map(|(i, b)| {
                if grid.1.boxes[i].contents.is_empty()
                    || self.inventory.taken.contains(&(self.room, i))
                {
                    return None;
                }
                let dx = (at.x - b.pos.x).abs();
                let dy = (at.y - self.world.height() * 0.5 - (b.pos.y - b.spec.height * 0.5)).abs();
                (dx <= 55. + b.spec.width * 0.5 && dy <= 45. + b.spec.height * 0.5)
                    .then_some((i, dx * dx + dy * dy))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    pub fn container_at_world(&self, wx: f64, wy: f64) -> Option<usize> {
        let at = self.world.sample(1.);
        let py = at.y - self.world.height() * 0.5;
        let grid = &self.land.get(&self.room)?.grid;
        self.objects
            .get(&self.room)?
            .bodies
            .iter()
            .enumerate()
            .filter_map(|(i, b)| {
                if grid.1.boxes[i].contents.is_empty()
                    || self.inventory.taken.contains(&(self.room, i))
                {
                    return None;
                }
                let hw = b.spec.width * 0.5 + 10.0;
                let top = b.pos.y - b.spec.height - 10.0;
                let bot = b.pos.y + 8.0;
                if (wx - b.pos.x).abs() > hw || wy < top || wy > bot {
                    return None;
                }
                let dx = at.x - b.pos.x;
                let dy = py - (b.pos.y - b.spec.height * 0.5);
                let dist2 = dx * dx + dy * dy;
                (dist2 <= 150.0 * 150.0).then_some((i, dist2))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    pub fn open_container(&mut self, i: usize) -> Result<bool> {
        if i >= self.land[&self.room].grid.1.boxes.len()
            || self.inventory.taken.contains(&(self.room, i))
        {
            return Ok(false);
        }
        let contents = self.land[&self.room].grid.1.boxes[i].contents.clone();
        if contents.is_empty() {
            return Ok(false);
        }
        let mut taken_parts = Vec::new();
        for (id, count) in &contents {
            self.logic.receive(id, *count, &self.materials)?;
            let name = self.logic.localize_name("i", id);
            taken_parts.push(format!("{name} ×{count}"));
        }
        self.inventory.taken.insert((self.room, i));
        self.interact
            .set_status("LOOTED", Some(format!("Взято: {}", taken_parts.join(", "))));
        self.refresh_panel(KeyCode::Tab)?;
        Ok(true)
    }

    pub fn cycle_weapon_dir(&mut self, step: isize) -> Result<bool> {
        let c = &self.logic.rt;
        let guns = c.get(self.logic.invent.clone(), "weapons")?;
        let mut ids = c.keys(guns.clone())?;
        if ids.is_empty() {
            return Ok(false);
        }
        ids.sort();
        let current = self.logic.current()?;
        let cur_idx = if c.truth(current.clone()) {
            let id = c.text(c.get(current, "id")?);
            ids.iter().position(|k| k == &id).unwrap_or(0)
        } else {
            0
        };
        let len = ids.len() as isize;
        let next = (cur_idx as isize + step).rem_euclid(len) as usize;
        self.logic.equip(c.get(guns, &ids[next])?)?;
        self.refresh_panel(KeyCode::Tab)?;
        Ok(true)
    }

    pub fn equip_weapon_slot(&mut self, slot: usize) -> Result<bool> {
        let c = &self.logic.rt;
        let guns = c.get(self.logic.invent.clone(), "weapons")?;
        let mut ids = c.keys(guns.clone())?;
        ids.sort();
        let Some(id) = ids.get(slot) else {
            return Ok(false);
        };
        self.logic.equip(c.get(guns, id)?)?;
        self.refresh_panel(KeyCode::Tab)?;
        Ok(true)
    }

    pub fn action(&mut self, key: KeyCode) -> Result<()> {
        use KeyCode::*;
        match key {
            KeyF => {
                let Some(i) = self.nearby() else {
                    return Ok(());
                };
                for (id, count) in &self.land[&self.room].grid.1.boxes[i].contents {
                    self.logic.receive(id, *count, &self.materials)?;
                }
                self.inventory.taken.insert((self.room, i));
            }
            KeyQ => self.logic.cycle()?,
            KeyL => self.logic.transfer("reloadWeapon")?,
            KeyU => self.logic.transfer("unloadWeapon")?,
            Tab => {
                self.inventory.open = !self.inventory.open;
                self.inventory.page = 0;
            }
            PageUp | PageDown if self.inventory.open => (),
            _ => return Ok(()),
        }
        self.refresh_panel(key)
    }

    pub fn refresh_panel_current(&mut self) -> Result<()> {
        self.refresh_panel(KeyCode::Tab)
    }

    fn refresh_panel(&mut self, key: KeyCode) -> Result<()> {
        let weapon = self.logic.readout()?;
        let inv = &mut self.inventory;
        inv.lines.clear();
        inv.lines.push(
            weapon
                .as_ref()
                .map_or_else(|| "TAB  INVENTORY".into(), |(_, s)| s.clone()),
        );
        if !inv.open {
            return Ok(());
        }
        let c = &self.logic.rt;
        let items = c.get(self.logic.invent.clone(), "items")?;
        let mut entries = Vec::new();
        for id in c.keys(items.clone())? {
            let n = c.num(c.get(c.get(items.clone(), &id)?, "kol")?) as u32;
            if n > 0 {
                entries.push((id, n));
            }
        }
        entries.sort();
        let pages = entries.len().div_ceil(PAGE).max(1);
        inv.page = match key {
            KeyCode::PageUp => (inv.page + pages - 1) % pages,
            KeyCode::PageDown => (inv.page + 1) % pages,
            _ => inv.page.min(pages - 1),
        };
        inv.lines.push(format!(
            "INVENTORY   {}/{}   PGUP PGDN",
            inv.page + 1,
            pages
        ));
        if entries.is_empty() {
            inv.lines.push("  EMPTY".into());
        }
        for (id, n) in entries.into_iter().skip(inv.page * PAGE).take(PAGE) {
            let marker = if weapon.as_ref().is_some_and(|(active, _)| *active == id) {
                "+"
            } else {
                " "
            };
            inv.lines.push(format!("{marker} {id:<17} X {n}"));
        }
        Ok(())
    }

    pub fn panel(&self) -> Vec<String> {
        let help = if self.inventory.open
            && self.logic.rt.truth(self.logic.current().unwrap_or(V::Null))
        {
            "Q SWITCH   L LOAD   U UNLOAD"
        } else {
            ""
        };
        let mut lines = vec![self.nearby().map_or_else(
            || self.interact_hint().unwrap_or_else(|| help.into()),
            |i| {
                format!(
                    "F  TAKE / {}",
                    self.land[&self.room].grid.1.boxes[i].spec.id
                )
            },
        )];
        if self.inventory.lines.is_empty() {
            lines.push("TAB  INVENTORY".into())
        } else {
            lines.extend_from_slice(&self.inventory.lines)
        }
        lines
    }

    pub fn smoke_ok(&self, unloaded: bool) -> bool {
        let expected = if unloaded {
            "r32  p32  0/5 (10)  RELOAD"
        } else {
            "r32  p32  5/5 (5)  READY"
        };
        self.inventory.taken.len() == 2
            && self.inventory.open
            && self.inventory.lines.first().is_some_and(|s| s == expected)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use KeyCode::*;
    use remains_import::{Grid, Land, Magazine, Room};
    use remains_sim::{Input, World};

    fn fixture() -> GameSession {
        let mut data = Materials::default();
        for (id, ammo) in [("a", "round"), ("b", "round"), ("c", "cell")] {
            data.magazines.insert(
                id.into(),
                Magazine {
                    ammo: ammo.into(),
                    capacity: 5,
                    hp: 100.,
                    kind: 2,
                    skill: 2,
                    ..Default::default()
                },
            );
        }
        data.ammo_mass.insert("round".into(), 1.5);
        data.ammo_mass.insert("cell".into(), 2.);
        let land = Land::from([(
            (0, 0),
            Room {
                name: "test".into(),
                grid: Grid::default(),
            },
        )]);
        GameSession::new(World::default(), (0, 0), land, data).unwrap()
    }
    fn read(s: &GameSession, object: &V, key: &str) -> V {
        s.logic.rt.get(object.clone(), key).unwrap()
    }
    fn add(s: &GameSession, id: &str, n: u32) {
        s.logic.receive(id, n, &s.materials).unwrap();
    }
    fn current(s: &GameSession) -> V {
        s.logic.current().unwrap()
    }

    #[test]
    fn camera_zoom_survives_resize_and_restart() {
        let mut s = fixture();
        assert_eq!(s.camera.scale, 1.);
        s.cycle_zoom().unwrap();
        assert_eq!(s.camera.scale, 0.8);
        s.resize(640, 400).unwrap();
        assert_eq!(s.camera.scale, 0.4);
        s.reset((0, 0), Default::default()).unwrap();
        assert_eq!(s.camera.scale, 0.4);
        s.cycle_zoom().unwrap();
        assert_eq!(s.camera.scale, 1. / 3.);
        s.cycle_zoom().unwrap();
        assert_eq!(s.camera.scale, 0.5);
    }

    #[test]
    fn partial_reload_and_empty_reserve() {
        let mut s = fixture();
        add(&s, "a", 1);
        let gun = current(&s);
        s.action(KeyL).unwrap();
        assert!(s.panel()[1].ends_with("EMPTY"));
        add(&s, "cell", 4);
        add(&s, "round", 3);
        s.action(KeyL).unwrap();
        let mass = read(&s, &s.logic.invent, "mass");
        assert_eq!(read(&s, &mass, "2"), 8.into());
        assert_eq!(read(&s, &gun, "hold"), 3.into());
        add(&s, "round", 7);
        s.action(KeyL).unwrap();
        assert_eq!(read(&s, &gun, "hold"), 5.into());
        assert_eq!(read(&s, &mass, "2"), 15.5.into());
        for _ in 0..2 {
            s.action(KeyU).unwrap();
        }
        assert_eq!(read(&s, &mass, "2"), 23.into());
        assert_eq!(read(&s, &gun, "hold"), 0.into());
        assert_eq!(current(&s), gun);
        assert!(s.panel()[1].ends_with("0/5 (10)  RELOAD"));
    }
    #[test]
    fn switch_preserves_load_and_pages_wrap() {
        let mut s = fixture();
        add(&s, "b", 1);
        add(&s, "a", 1);
        add(&s, "round", 10);
        let gun = current(&s);
        for key in [KeyL, KeyQ, KeyU, KeyQ] {
            s.action(key).unwrap();
        }
        assert_eq!(current(&s), gun);
        assert_eq!(read(&s, &gun, "hold"), 5.into());
        assert_eq!(read(&s, &read(&s, &s.logic.player, "childObjs"), "0"), gun);
        for n in 0..PAGE {
            add(&s, &format!("item{n}"), 1);
        }
        for key in [Tab, PageUp] {
            s.action(key).unwrap();
        }
        assert_eq!(s.inventory.page, 1);
        s.action(PageDown).unwrap();
        assert_eq!(s.inventory.page, 0);
        let lines = s.panel();
        assert_eq!(lines.len(), PAGE + 3);
        assert_eq!(crate::hud::panel_data(&lines)[0] as usize, lines.len());
    }
    fn installed(room: Coord, index: usize) -> GameSession {
        let root = std::path::PathBuf::from(std::env::var_os("REMAINS_GAME").unwrap());
        let (land, data) = remains_import::load_land(&root).unwrap();
        GameSession::new(
            World::with_stats(crate::SCENARIOS[index].start, data.player_stats),
            room,
            land,
            data,
        )
        .unwrap()
    }
    #[test]
    #[ignore = "requires REMAINS_GAME"]
    fn installed_armory() {
        let mut s = installed((4, 0), 9);
        for key in [KeyF, KeyF, KeyF, KeyL, Tab] {
            s.action(key).unwrap();
        }
        assert!(s.smoke_ok(false), "{:?}", s.panel());
        assert_eq!(s.nearby(), None);
        s.action(KeyU).unwrap();
        assert!(s.smoke_ok(true));
        assert_eq!(
            s.land[&(3, 0)]
                .grid
                .1
                .boxes
                .iter()
                .filter(|b| b.spec.id == "chest" && !b.contents.is_empty())
                .count(),
            1
        );
        s.reset((4, 0), crate::SCENARIOS[9].start).unwrap();
        assert!(s.nearby().is_some());
        assert_eq!(current(&s), V::Null);
        assert!(
            s.logic
                .rt
                .keys(read(&s, &s.logic.invent, "items"))
                .unwrap()
                .is_empty()
        );
    }
    #[test]
    #[ignore = "requires REMAINS_GAME"]
    fn installed_round_trip_shares_world_and_inventory() {
        let mut s = installed((1, 0), 0);
        add(&s, "r32", 1);
        add(&s, "p32", 10);
        let w = read(&s, &s.logic.rt.class("World"), "w");
        let player = read(&s, &w, "gg");
        let start = read(&s, &w, "loc");
        let gun = current(&s);
        s.action(KeyL).unwrap();
        for (horizontal, target) in [(-1, (0, 0)), (1, (1, 0))] {
            assert!((0..90).any(|_| {
                s.tick(Input {
                    horizontal,
                    ..Default::default()
                })
                .unwrap()
            }));
            assert_eq!(s.room, target);
            let here = read(&s, &w, "loc");
            assert_eq!(here == start, target == (1, 0));
            assert_eq!(read(&s, &player, "loc"), here);
            assert_eq!(read(&s, &here, "gg"), player);
            assert_eq!(read(&s, &player, "X"), s.world.sample(1.).x.into());
            assert_eq!(read(&s, &player, "invent"), read(&s, &w, "invent"));
            assert_eq!(read(&s, &s.logic.gui, "gg"), player);
            assert_eq!(read(&s, &gun, "owner"), player);
            assert_eq!(current(&s), gun);
            assert_eq!(read(&s, &gun, "hold"), 5.into());
        }
        s.action(KeyU).unwrap();
        assert_eq!(read(&s, &gun, "hold"), 0.into());
        assert!(s.panel()[1].contains("0/5 (10)"));
    }
}
