//! Room doors, area triggers (`trCont`, `trTele`, ...), and signs bound to `Res.txt`.
use crate::session::GameSession;
use remains_import::{Coord, HEIGHT, RoomTrigger, TriggerKind, WIDTH};
use remains_logic::Result;
use std::collections::{HashMap, HashSet};

const CELL: f64 = 40.0;

#[derive(Default)]
pub struct InteractState {
    pub triggered: HashSet<(Coord, usize)>,
    pub active_hint: Option<String>,
    pub active_message: Option<String>,
    pub status_ticks: u16,
    saved_door_phis: HashMap<(Coord, usize), u8>,
}

impl InteractState {
    pub fn clear(&mut self) {
        self.triggered.clear();
        self.active_hint = None;
        self.active_message = None;
        self.status_ticks = 0;
        self.saved_door_phis.clear();
    }

    pub fn set_status(&mut self, hint: impl Into<String>, message: Option<String>) {
        self.active_hint = Some(hint.into());
        self.active_message = message;
        self.status_ticks = 180;
    }
}

fn trigger_cells(t: &RoomTrigger) -> impl Iterator<Item = usize> {
    let x0 = (t.x / CELL).floor().max(0.0) as usize;
    let y0 = (t.y / CELL).floor().max(0.0) as usize;
    let x1 = ((t.x + t.w - 1.0) / CELL).floor().max(0.0) as usize;
    let y1 = ((t.y + t.h - 1.0) / CELL).floor().max(0.0) as usize;
    let mut indices = Vec::new();
    for y in y0..=y1.min(HEIGHT - 1) {
        for x in x0..=x1.min(WIDTH - 1) {
            indices.push(y * WIDTH + x);
        }
    }
    indices.into_iter()
}

fn sanitize_ascii_tag(raw: &str) -> String {
    raw.bytes()
        .filter(|b| b.is_ascii_alphanumeric() || *b == b'-' || *b == b'_')
        .map(|b| (b as char).to_ascii_uppercase())
        .take(18)
        .collect()
}

impl GameSession {
    fn resolve_trigger_text(&self, uid: &str, mess: &str) -> Option<String> {
        let rt = &self.logic.rt;
        for (cat, key) in [("f", mess), ("f", uid), ("m", mess), ("m", uid)] {
            if key.is_empty() {
                continue;
            }
            if let Ok(v) = rt.call(rt.class("Res"), "txt", vec![cat.into(), key.into()]) {
                let text = rt.text(v);
                if !text.is_empty()
                    && !text.starts_with('*')
                    && text != "undefined"
                    && text != "null"
                    && text != key
                {
                    return Some(text.lines().next().unwrap_or(&text).trim().to_owned());
                }
            }
        }
        None
    }

    /// Apply current open/closed door states to room collision tiles.
    pub fn sync_doors(&mut self, room: Coord) {
        let Some(r) = self.land.get_mut(&room) else {
            return;
        };
        let doors: Vec<(RoomTrigger, Vec<usize>)> = r
            .grid
            .1
            .triggers
            .iter()
            .filter(|t| t.kind == TriggerKind::Door)
            .map(|t| (t.clone(), trigger_cells(t).collect()))
            .collect();
        for (door, cells) in doors {
            for idx in cells {
                let key = (room, idx);
                let orig = *self
                    .interact
                    .saved_door_phis
                    .entry(key)
                    .or_insert(r.grid.0[idx].phis);
                r.grid.0[idx].phis = if door.open { 0 } else { orig.max(1) };
            }
        }
    }

    pub fn nearby_door(&self) -> Option<(usize, bool, bool)> {
        let p = self.world.sample(1.0);
        let py = p.y - self.world.height() * 0.5;
        let triggers = &self.land.get(&self.room)?.grid.1.triggers;
        triggers
            .iter()
            .enumerate()
            .filter(|(_, t)| t.kind == TriggerKind::Door)
            .filter_map(|(i, t)| {
                let cx = t.x + t.w * 0.5;
                let cy = t.y + t.h * 0.5;
                let dx = (p.x - cx).abs();
                let dy = (py - cy).abs();
                (dx <= t.w * 0.5 + 52.0 && dy <= t.h * 0.5 + 32.0).then_some((
                    i,
                    t.open,
                    t.locked,
                    dx * dx + dy * dy,
                ))
            })
            .min_by(|a, b| a.3.total_cmp(&b.3))
            .map(|(i, open, locked, _)| (i, open, locked))
    }

    pub fn nearby_sign(&self) -> Option<usize> {
        let p = self.world.sample(1.0);
        let py = p.y - self.world.height() * 0.5;
        let triggers = &self.land.get(&self.room)?.grid.1.triggers;
        triggers
            .iter()
            .enumerate()
            .filter(|(_, t)| t.kind == TriggerKind::Sign)
            .filter_map(|(i, t)| {
                let cx = t.x + t.w * 0.5;
                let cy = t.y + t.h * 0.5;
                let dx = (p.x - cx).abs();
                let dy = (py - cy).abs();
                (dx <= t.w * 0.5 + 48.0 && dy <= t.h * 0.5 + 36.0).then_some((i, dx * dx + dy * dy))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    pub fn door_at_world(&self, wx: f64, wy: f64) -> Option<(usize, bool, bool)> {
        let p = self.world.sample(1.0);
        let py = p.y - self.world.height() * 0.5;
        let triggers = &self.land.get(&self.room)?.grid.1.triggers;
        triggers
            .iter()
            .enumerate()
            .filter(|(_, t)| t.kind == TriggerKind::Door)
            .filter_map(|(i, t)| {
                if wx < t.x - 10.0
                    || wx > t.x + t.w + 10.0
                    || wy < t.y - 10.0
                    || wy > t.y + t.h + 10.0
                {
                    return None;
                }
                let cx = t.x + t.w * 0.5;
                let cy = t.y + t.h * 0.5;
                let dx = p.x - cx;
                let dy = py - cy;
                (dx * dx + dy * dy <= 150.0 * 150.0).then_some((i, t.open, t.locked))
            })
            .next()
    }

    pub fn sign_at_world(&self, wx: f64, wy: f64) -> Option<usize> {
        let p = self.world.sample(1.0);
        let py = p.y - self.world.height() * 0.5;
        let triggers = &self.land.get(&self.room)?.grid.1.triggers;
        triggers
            .iter()
            .enumerate()
            .filter(|(_, t)| t.kind == TriggerKind::Sign)
            .filter_map(|(i, t)| {
                if wx < t.x - 12.0
                    || wx > t.x + t.w + 12.0
                    || wy < t.y - 12.0
                    || wy > t.y + t.h + 12.0
                {
                    return None;
                }
                let cx = t.x + t.w * 0.5;
                let cy = t.y + t.h * 0.5;
                let dx = p.x - cx;
                let dy = py - cy;
                (dx * dx + dy * dy <= 150.0 * 150.0).then_some(i)
            })
            .next()
    }

    /// Hover tooltip for original mouse-based interaction (`celObj`).
    pub fn hover_prompt(&self, wx: f64, wy: f64) -> Option<String> {
        if self.container_at_world(wx, wy).is_some() {
            return Some("[ЛКМ / E] Открыть ящик".into());
        }
        if let Some((_, open, locked)) = self.door_at_world(wx, wy) {
            return Some(if locked {
                "Дверь заперта".into()
            } else if open {
                "[ЛКМ / E] Закрыть дверь".into()
            } else {
                "[ЛКМ / E] Открыть дверь".into()
            });
        }
        if self.sign_at_world(wx, wy).is_some() {
            return Some("[ЛКМ / E] Осмотреть".into());
        }
        None
    }

    fn toggle_door(&mut self, idx: usize, was_open: bool, locked: bool) {
        if locked {
            self.interact
                .set_status("LOCKED DOOR", Some("Дверь заперта".into()));
            return;
        }
        let room = self.room;
        if let Some(r) = self.land.get_mut(&room) {
            r.grid.1.triggers[idx].open = !was_open;
        }
        self.sync_doors(room);
        self.room_dirty = true;
        if was_open {
            self.interact
                .set_status("DOOR CLOSED", Some("Дверь закрыта".into()));
        } else {
            self.interact
                .set_status("DOOR OPENED", Some("Дверь открыта".into()));
        }
    }

    fn read_sign(&mut self, idx: usize) {
        let (uid, mess) = {
            let t = &self.land[&self.room].grid.1.triggers[idx];
            (t.uid.clone(), t.mess.clone())
        };
        let text = self.resolve_trigger_text(&uid, &mess);
        let tag = sanitize_ascii_tag(if !mess.is_empty() { &mess } else { &uid });
        let hint = if tag.is_empty() {
            "SIGN".into()
        } else {
            format!("SIGN {tag}")
        };
        self.interact
            .set_status(hint, text.or_else(|| Some(format!("{uid} {mess}"))));
    }

    /// Click-to-interact with a container, door, or sign under the cursor (`celObj`).
    pub fn interact_at_world(&mut self, wx: f64, wy: f64) -> Result<bool> {
        if let Some(i) = self.container_at_world(wx, wy) {
            return self.open_container(i);
        }
        if let Some((idx, was_open, locked)) = self.door_at_world(wx, wy) {
            self.toggle_door(idx, was_open, locked);
            return Ok(true);
        }
        if let Some(idx) = self.sign_at_world(wx, wy) {
            self.read_sign(idx);
            return Ok(true);
        }
        Ok(false)
    }

    /// Handle `E` interaction with the nearest door, container, or sign.
    pub fn interact_key(&mut self) -> Result<bool> {
        if let Some((idx, was_open, locked)) = self.nearby_door() {
            self.toggle_door(idx, was_open, locked);
            return Ok(true);
        }
        if let Some(i) = self.nearby() {
            return self.open_container(i);
        }
        if let Some(idx) = self.nearby_sign() {
            self.read_sign(idx);
            return Ok(true);
        }
        Ok(false)
    }

    pub fn tick_triggers(&mut self) {
        if self.interact.status_ticks > 0 {
            self.interact.status_ticks -= 1;
            if self.interact.status_ticks == 0 {
                self.interact.active_hint = None;
                self.interact.active_message = None;
            }
        }
        let p = self.world.sample(1.0);
        let h = self.world.height();
        let px0 = p.x - 18.0;
        let px1 = p.x + 18.0;
        let py0 = p.y - h;
        let py1 = p.y;
        let room = self.room;
        let Some(r) = self.land.get(&room) else {
            return;
        };
        let mut fired = Vec::new();
        for (idx, t) in r.grid.1.triggers.iter().enumerate() {
            if t.kind != TriggerKind::Area {
                continue;
            }
            if self.interact.triggered.contains(&(room, idx)) {
                continue;
            }
            let overlaps = px1 >= t.x && px0 <= t.x + t.w && py1 >= t.y && py0 <= t.y + t.h;
            if overlaps {
                fired.push((idx, t.uid.clone(), t.mess.clone()));
            }
        }
        for (idx, uid, mess) in fired {
            self.interact.triggered.insert((room, idx));
            let text = self.resolve_trigger_text(&uid, &mess);
            let key_label = if !mess.is_empty() { &mess } else { &uid };
            let tag = sanitize_ascii_tag(key_label);
            let hint = if tag.is_empty() {
                "TRIGGER".into()
            } else {
                format!("AREA {tag}")
            };
            eprintln!(
                "[trigger] room={room:?} uid={uid} mess={mess} text={:?}",
                text
            );
            self.interact.set_status(
                hint,
                text.or_else(|| (!key_label.is_empty()).then(|| format!("Зона: {key_label}"))),
            );
        }
    }

    pub fn interact_hint(&self) -> Option<String> {
        if let Some((_, open, locked)) = self.nearby_door() {
            return Some(if locked {
                "LOCKED DOOR".into()
            } else if open {
                "E  CLOSE DOOR".into()
            } else {
                "E  OPEN DOOR".into()
            });
        }
        if self.nearby_sign().is_some() {
            return Some("E  SIGN".into());
        }
        self.interact.active_hint.clone()
    }

    pub fn interact_message(&self) -> Option<&str> {
        self.interact.active_message.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use remains_import::{Grid, Land, Materials, Room};
    use remains_sim::{Point, World};

    #[test]
    fn areas_and_doors_interact_and_lock() {
        let mut grid = Grid::default();
        grid.1.triggers.push(RoomTrigger {
            kind: TriggerKind::Area,
            id: "area".into(),
            uid: "trCont".into(),
            mess: "trCont".into(),
            x: 160.0,
            y: 400.0,
            w: 120.0,
            h: 80.0,
            down: false,
            locked: false,
            open: false,
        });
        grid.1.triggers.push(RoomTrigger {
            kind: TriggerKind::Door,
            id: "door1".into(),
            uid: String::new(),
            mess: String::new(),
            x: 200.0,
            y: 400.0,
            w: 40.0,
            h: 80.0,
            down: false,
            locked: false,
            open: false,
        });
        grid.1.triggers.push(RoomTrigger {
            kind: TriggerKind::Door,
            id: "door2".into(),
            uid: String::new(),
            mess: String::new(),
            x: 600.0,
            y: 400.0,
            w: 40.0,
            h: 80.0,
            down: false,
            locked: true,
            open: false,
        });
        let land = Land::from([(
            (0, 0),
            Room {
                name: "r".into(),
                grid,
            },
        )]);
        let world = World::at(Point { x: 220.0, y: 470.0 });
        let mut s = GameSession::new(world, (0, 0), land, Materials::default()).unwrap();

        // Closed door blocks both cells.
        assert_eq!(s.land[&(0, 0)].grid.0[10 * WIDTH + 5].phis, 1);
        assert_eq!(s.land[&(0, 0)].grid.0[11 * WIDTH + 5].phis, 1);

        // Area trigger fires once.
        s.tick_triggers();
        assert_eq!(s.interact.triggered.len(), 1);
        assert!(s.interact_message().is_some());

        // E opens the unlocked door and marks the room dirty.
        assert!(s.interact_key().unwrap());
        assert!(s.take_room_dirty());
        assert_eq!(s.land[&(0, 0)].grid.0[10 * WIDTH + 5].phis, 0);
        assert_eq!(s.land[&(0, 0)].grid.0[11 * WIDTH + 5].phis, 0);

        // E closes it again.
        assert!(s.interact_key().unwrap());
        assert!(s.take_room_dirty());
        assert_eq!(s.land[&(0, 0)].grid.0[10 * WIDTH + 5].phis, 1);

        // Locked door stays closed.
        s.world = World::at(Point { x: 620.0, y: 470.0 });
        assert!(s.interact_key().unwrap());
        assert!(!s.take_room_dirty());
        assert_eq!(s.land[&(0, 0)].grid.0[10 * WIDTH + 15].phis, 1);
    }
}
