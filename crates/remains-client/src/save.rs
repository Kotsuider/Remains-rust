//! Atomic versioned save/load snapshot for room state, entities, triggers, and inventory.
use crate::combat::{ENEMY_H, ENEMY_W, Enemy};
use crate::session::GameSession;
use remains_import::{HEIGHT, TriggerKind, WIDTH};
use remains_sim::{Point, World};
use std::{
    env, fs,
    path::{Path, PathBuf},
};

const HEADER: &str = "REMAINS_SAVE 1";

pub fn default_save_path() -> PathBuf {
    let base = env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("RemainsRust")
        .join("saves")
        .join("quicksave.rsav")
}

fn encode_front(front: Option<char>) -> String {
    match front {
        Some(c) => (c as u32).to_string(),
        None => "-".into(),
    }
}

fn decode_front(raw: &str) -> Result<Option<char>, String> {
    if raw == "-" {
        return Ok(None);
    }
    let code: u32 = raw
        .parse()
        .map_err(|_| format!("invalid front code {raw:?}"))?;
    char::from_u32(code)
        .map(Some)
        .ok_or_else(|| format!("invalid front char {code}"))
}

impl GameSession {
    pub fn save_default(&self) -> Result<PathBuf, String> {
        let path = default_save_path();
        self.save_to_path(&path)?;
        Ok(path)
    }

    pub fn load_default(&mut self) -> Result<PathBuf, String> {
        let path = default_save_path();
        self.load_from_path(&path)?;
        Ok(path)
    }

    pub fn save_to_path(&self, path: &Path) -> Result<(), String> {
        let mut out = String::new();
        out.push_str(HEADER);
        out.push('\n');
        let p = self.world.sample(1.0);
        out.push_str(&format!("room {} {}\n", self.room.0, self.room.1));
        out.push_str(&format!("player {} {} {}\n", p.x, p.y, self.world.height()));
        out.push_str(&format!("kills {}\n", self.combat.kills));

        let mut taken: Vec<_> = self.inventory.taken.iter().copied().collect();
        taken.sort();
        for ((rx, ry), idx) in taken {
            out.push_str(&format!("taken {rx} {ry} {idx}\n"));
        }

        let mut triggered: Vec<_> = self.interact.triggered.iter().copied().collect();
        triggered.sort();
        for ((rx, ry), idx) in triggered {
            out.push_str(&format!("triggered {rx} {ry} {idx}\n"));
        }

        let mut rooms: Vec<_> = self.land.keys().copied().collect();
        rooms.sort();
        for coord in rooms {
            for (idx, t) in self.land[&coord].grid.1.triggers.iter().enumerate() {
                if t.kind == TriggerKind::Door {
                    out.push_str(&format!(
                        "door {} {} {} {} {}\n",
                        coord.0,
                        coord.1,
                        idx,
                        u8::from(t.open),
                        u8::from(t.locked)
                    ));
                }
            }
        }

        let mut tiles: Vec<_> = self.modified_tiles.iter().copied().collect();
        tiles.sort();
        for (coord, idx) in tiles {
            if let Some(r) = self.land.get(&coord)
                && idx < WIDTH * HEIGHT
            {
                let t = r.grid.0[idx];
                out.push_str(&format!(
                    "tile {} {} {} {} {} {} {} {} {}\n",
                    coord.0,
                    coord.1,
                    idx,
                    t.phis,
                    t.hp,
                    t.quarter,
                    t.slope,
                    u8::from(t.shelf),
                    encode_front(t.front)
                ));
            }
        }

        for e in &self.combat.enemies {
            out.push_str(&format!(
                "enemy {} {} {} {} {} {} {} {} {} {} {}\n",
                e.room.0,
                e.room.1,
                e.id,
                e.x,
                e.y,
                e.hp,
                e.max_hp,
                e.patrol_min,
                e.patrol_max,
                e.dir,
                u8::from(e.dead)
            ));
        }

        let snap = self
            .logic
            .snapshot_inventory()
            .map_err(|e| format!("inventory snapshot: {e:?}"))?;
        for (id, count) in snap.items {
            out.push_str(&format!("item {id} {count}\n"));
        }
        for (id, hold, dmg) in snap.weapons {
            out.push_str(&format!("weapon {id} {hold} {dmg}\n"));
        }
        if let Some(eq) = snap.equipped {
            out.push_str(&format!("equipped {eq}\n"));
        }

        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("create save dir: {e}"))?;
        }
        let tmp = path.with_extension("rsav.tmp");
        fs::write(&tmp, out).map_err(|e| format!("write save tmp: {e}"))?;
        fs::rename(&tmp, path).map_err(|e| format!("commit save file: {e}"))?;
        Ok(())
    }

    pub fn load_from_path(&mut self, path: &Path) -> Result<(), String> {
        let raw = fs::read_to_string(path).map_err(|e| format!("read save: {e}"))?;
        let mut lines = raw.lines();
        let Some(first) = lines.next() else {
            return Err("empty save file".into());
        };
        if first.trim() != HEADER {
            return Err(format!("unsupported save header: {first:?}"));
        }

        let mut room = self.room;
        let mut player_pos = self.world.sample(1.0);
        let mut kills = 0u32;
        let mut taken = Vec::new();
        let mut triggered = Vec::new();
        let mut doors = Vec::new();
        let mut tiles = Vec::new();
        let mut enemies = Vec::new();
        let mut items = Vec::new();
        let mut weapons = Vec::new();
        let mut equipped = None;

        for line in lines {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let parts: Vec<&str> = line.split_whitespace().collect();
            let parse_i32 = |s: &str| s.parse::<i32>().map_err(|_| format!("bad int {s:?}"));
            let parse_usize = |s: &str| s.parse::<usize>().map_err(|_| format!("bad usize {s:?}"));
            let parse_u32 = |s: &str| s.parse::<u32>().map_err(|_| format!("bad u32 {s:?}"));
            let parse_u8 = |s: &str| s.parse::<u8>().map_err(|_| format!("bad u8 {s:?}"));
            let parse_f64 = |s: &str| s.parse::<f64>().map_err(|_| format!("bad f64 {s:?}"));

            match parts.as_slice() {
                ["room", rx, ry] => room = (parse_i32(rx)?, parse_i32(ry)?),
                ["player", x, y, _h] => {
                    player_pos = Point {
                        x: parse_f64(x)?,
                        y: parse_f64(y)?,
                    };
                }
                ["kills", n] => kills = parse_u32(n)?,
                ["taken", rx, ry, idx] => {
                    taken.push(((parse_i32(rx)?, parse_i32(ry)?), parse_usize(idx)?));
                }
                ["triggered", rx, ry, idx] => {
                    triggered.push(((parse_i32(rx)?, parse_i32(ry)?), parse_usize(idx)?));
                }
                ["door", rx, ry, idx, open, locked] => {
                    doors.push((
                        (parse_i32(rx)?, parse_i32(ry)?),
                        parse_usize(idx)?,
                        parse_u8(open)? != 0,
                        parse_u8(locked)? != 0,
                    ));
                }
                ["tile", rx, ry, idx, phis, hp, q, slope, shelf, front] => {
                    tiles.push((
                        (parse_i32(rx)?, parse_i32(ry)?),
                        parse_usize(idx)?,
                        parse_u8(phis)?,
                        parse_u32(hp)?,
                        parse_u8(q)?,
                        slope
                            .parse::<i8>()
                            .map_err(|_| format!("bad slope {slope:?}"))?,
                        parse_u8(shelf)? != 0,
                        decode_front(front)?,
                    ));
                }
                ["enemy", rx, ry, id, x, y, hp, max_hp, pmin, pmax, dir, dead] => {
                    enemies.push((
                        (parse_i32(rx)?, parse_i32(ry)?),
                        (*id).to_owned(),
                        parse_f64(x)?,
                        parse_f64(y)?,
                        parse_f64(hp)?,
                        parse_f64(max_hp)?,
                        parse_f64(pmin)?,
                        parse_f64(pmax)?,
                        parse_f64(dir)?,
                        parse_u8(dead)? != 0,
                    ));
                }
                ["item", id, count] => items.push(((*id).to_owned(), parse_u32(count)?)),
                ["weapon", id, hold, dmg] => {
                    weapons.push(((*id).to_owned(), parse_f64(hold)?, parse_f64(dmg)?));
                }
                ["equipped", id] => equipped = Some((*id).to_owned()),
                _ => return Err(format!("unknown save entry: {line:?}")),
            }
        }

        if !self.land.contains_key(&room) {
            return Err(format!("saved room {room:?} is not loaded"));
        }

        self.room = room;
        let feel = self.world.feel();
        self.world = World::with_stats(player_pos, self.world.stats());
        self.world.set_feel(feel);
        self.camera.enter(player_pos);

        self.inventory.taken = taken.into_iter().collect();
        self.interact.triggered = triggered.into_iter().collect();
        self.combat.bullets.clear();
        self.combat.fx.clear();
        self.combat.kills = kills;
        self.combat.cooldown = 0;

        for (coord, idx, open, locked) in doors {
            if let Some(r) = self.land.get_mut(&coord)
                && let Some(t) = r.grid.1.triggers.get_mut(idx)
            {
                t.open = open;
                t.locked = locked;
            }
        }
        self.modified_tiles.clear();
        for (coord, idx, phis, hp, q, slope, shelf, front) in tiles {
            if let Some(r) = self.land.get_mut(&coord)
                && idx < WIDTH * HEIGHT
            {
                let tile = &mut r.grid.0[idx];
                tile.phis = phis;
                tile.hp = hp;
                tile.quarter = q;
                tile.slope = slope;
                tile.shelf = shelf;
                tile.front = front;
                if phis == 0 {
                    tile.sprites = [0, 0];
                }
                self.modified_tiles.insert((coord, idx));
            }
        }
        self.sync_doors(room);

        self.combat.enemies.clear();
        let rt = &self.logic.rt;
        for (er, id, x, y, hp, max_hp, patrol_min, patrol_max, dir, dead) in enemies {
            let unit = rt.instance("Unit");
            for (k, v) in [
                ("id", id.as_str().into()),
                ("hp", hp.into()),
                ("maxhp", max_hp.into()),
                ("X", x.into()),
                ("Y", y.into()),
                ("scX", ENEMY_W.into()),
                ("scY", ENEMY_H.into()),
                ("fraction", 1.into()),
                ("sost", if dead { 4 } else { 0 }.into()),
                ("vulner", rt.array(vec![1.into(); 16])),
                ("resists", rt.array(vec![0.into(); 16])),
                ("effects", rt.array(vec![])),
            ] {
                let _ = rt.set(unit.clone(), k, v);
            }
            let display_name = rt
                .call(rt.class("Res"), "txt", vec!["u".into(), id.as_str().into()])
                .map(|v| rt.text(v))
                .ok()
                .filter(|s| !s.is_empty() && s != "undefined" && s != "null")
                .unwrap_or_else(|| id.clone());
            self.combat.enemies.push(Enemy {
                id,
                display_name,
                room: er,
                x,
                y,
                hp,
                max_hp,
                patrol_min,
                patrol_max,
                dir,
                hit_flash: 0,
                dead,
                anim_row: if dead { 4 } else { 0 },
                anim_frame: if dead { 19.0 } else { 0.0 },
                rt_unit: Some(unit),
            });
        }

        self.logic
            .restore_inventory(&items, &weapons, equipped.as_deref(), &self.materials)
            .map_err(|e| format!("restore inventory: {e:?}"))?;
        let _ = self.refresh_panel_current();
        self.room_dirty = true;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use remains_import::{Grid, Land, Magazine, Materials, Room, RoomTrigger};

    #[test]
    fn round_trip_save_and_load_restores_world_combat_and_inventory() {
        let mut grid = Grid::default();
        for x in 0..WIDTH {
            grid.0[15 * WIDTH + x].phis = 1;
        }
        let d_idx = 14 * WIDTH + 12;
        grid.0[d_idx].phis = 1;
        grid.0[d_idx].hp = 20;
        grid.1.triggers.push(RoomTrigger {
            kind: TriggerKind::Area,
            id: "area".into(),
            uid: "trCont".into(),
            mess: "trCont".into(),
            x: 360.0,
            y: 520.0,
            w: 120.0,
            h: 100.0,
            down: false,
            locked: false,
            open: false,
        });
        grid.1.triggers.push(RoomTrigger {
            kind: TriggerKind::Door,
            id: "door1".into(),
            uid: String::new(),
            mess: String::new(),
            x: 400.0,
            y: 520.0,
            w: 40.0,
            h: 80.0,
            down: false,
            locked: false,
            open: false,
        });

        let mut data = Materials::default();
        data.magazines.insert(
            "r32".into(),
            Magazine {
                ammo: "p32".into(),
                capacity: 5,
                hp: 100.0,
                skill: 0,
                level: 1,
                kind: 0,
            },
        );
        data.ammo_mass.insert("p32".into(), 0.2);

        let land = Land::from([(
            (0, 0),
            Room {
                name: "r".into(),
                grid,
            },
        )]);
        let world = World::at(Point { x: 420.0, y: 590.0 });
        let mut s = GameSession::new(world, (0, 0), land, data).unwrap();
        s.logic.equip_test_weapon("r32", 5).unwrap();
        s.spawn_raider((0, 0), 420.0, 590.0).unwrap();

        // Trigger area, open door, shoot raider once, damage tile.
        s.tick_triggers();
        assert_eq!(s.interact.triggered.len(), 1);
        assert!(s.interact_key().unwrap());
        assert_eq!(s.land[&(0, 0)].grid.0[13 * WIDTH + 10].phis, 0);
        s.inventory.taken.insert(((0, 0), 0));

        let ex = s.combat.enemies[0].x;
        let ey = s.combat.enemies[0].y;
        s.combat.aim_world = Some(Point {
            x: ex,
            y: ey - 35.0,
        });
        assert!(s.fire().unwrap());
        for _ in 0..15 {
            s.tick_combat();
        }
        assert_eq!(s.combat.enemies[0].hp, 36.0);

        s.modified_tiles.insert(((0, 0), d_idx));
        s.land.get_mut(&(0, 0)).unwrap().grid.0[d_idx].hp = 0;
        s.land.get_mut(&(0, 0)).unwrap().grid.0[d_idx].phis = 0;

        let path = env::temp_dir().join(format!(
            "remains_rust_save_test_{}.rsav",
            std::process::id()
        ));
        s.save_to_path(&path).unwrap();

        // Reset session completely to prove load restores everything.
        s.reset((0, 0), Point { x: 100.0, y: 100.0 }).unwrap();
        s.land.get_mut(&(0, 0)).unwrap().grid.0[d_idx].hp = 20;
        s.land.get_mut(&(0, 0)).unwrap().grid.0[d_idx].phis = 1;
        s.land.get_mut(&(0, 0)).unwrap().grid.1.triggers[1].open = false;
        s.sync_doors((0, 0));

        s.load_from_path(&path).unwrap();
        let _ = fs::remove_file(&path);

        assert_eq!(s.world.sample(1.0).x, 420.0);
        assert_eq!(s.world.sample(1.0).y, 590.0);
        assert!(s.inventory.taken.contains(&((0, 0), 0)));
        assert_eq!(s.interact.triggered.len(), 1);
        assert_eq!(s.land[&(0, 0)].grid.0[d_idx].phis, 0);
        assert_eq!(s.land[&(0, 0)].grid.0[d_idx].hp, 0);
        assert!(s.land[&(0, 0)].grid.1.triggers[1].open);
        assert_eq!(s.combat.enemies.len(), 1);
        assert_eq!(s.combat.enemies[0].hp, 36.0);
        let gun = s
            .logic
            .rt
            .get(s.logic.player.clone(), "currentWeapon")
            .unwrap();
        assert_eq!(s.logic.rt.num(s.logic.rt.get(gun, "hold").unwrap()), 4.0);
        assert!(s.take_room_dirty());
    }

    #[test]
    fn rejects_invalid_save_header() {
        let path =
            env::temp_dir().join(format!("remains_rust_bad_save_{}.rsav", std::process::id()));
        fs::write(&path, "NOT_A_SAVE 99\n").unwrap();
        let land = Land::from([(
            (0, 0),
            Room {
                name: "r".into(),
                grid: Grid::default(),
            },
        )]);
        let mut s = GameSession::new(World::default(), (0, 0), land, Materials::default()).unwrap();
        assert!(s.load_from_path(&path).is_err());
        let _ = fs::remove_file(&path);
    }
}
