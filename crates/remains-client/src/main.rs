#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod animation;
mod camera;
mod combat;
mod font;
mod graphics;
mod hud;
mod interact;
mod inventory;
mod save;
mod session;
mod ui;

use graphics::Graphics;
use remains_sim::{Clock, Feel, HZ, Input, Point, World};
use std::{
    collections::HashSet,
    env,
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::{KeyEvent, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{Window, WindowId},
};

#[derive(Default)]
struct Controls {
    held: HashSet<KeyCode>,
    pressed: HashSet<KeyCode>,
    tap_window: [u8; 3],
    last_horizontal: i8,
    dash_latched: bool,
    double_down: bool,
}

impl Controls {
    fn key(&mut self, key: KeyCode, down: bool) {
        let tap = match key {
            KeyCode::KeyA | KeyCode::ArrowLeft => Some(0),
            KeyCode::KeyD | KeyCode::ArrowRight => Some(1),
            KeyCode::KeyS | KeyCode::ArrowDown => Some(2),
            _ => None,
        };
        if down {
            if self.held.insert(key) {
                self.pressed.insert(key);
                match tap {
                    Some(i @ (0 | 1)) => {
                        self.last_horizontal = if i == 0 { -1 } else { 1 };
                        let shift = self.held.contains(&KeyCode::ShiftLeft)
                            || self.held.contains(&KeyCode::ShiftRight);
                        if shift && self.tap_window[i] > 0 {
                            self.dash_latched = true;
                        }
                    }
                    Some(2) => self.double_down |= self.tap_window[2] > 0,
                    _ => {}
                }
            }
        } else if self.held.remove(&key)
            && let Some(i) = tap
        {
            self.tap_window[i] = 5;
        }
    }
    fn consume(&mut self) -> Input {
        use KeyCode::*;
        let pressed = |k| self.held.contains(&k) || self.pressed.contains(&k);
        let active = |a, b| i8::from(pressed(a) || pressed(b));
        let run = active(ShiftLeft, ShiftRight) != 0;
        let left = active(KeyA, ArrowLeft) != 0;
        let right = active(KeyD, ArrowRight) != 0;
        let horizontal = match (left, right) {
            (true, true) => self.last_horizontal,
            (true, false) => -1,
            (false, true) => 1,
            (false, false) => 0,
        };
        let dash_latched = std::mem::take(&mut self.dash_latched);
        let double_down = std::mem::take(&mut self.double_down);
        let input = Input {
            horizontal,
            dash: self.pressed.contains(&KeyX) || dash_latched,
            run,
            up: !pressed(KeyZ) && (active(KeyW, ArrowUp) != 0) && active(KeyS, ArrowDown) == 0,
            jump: pressed(Space) || pressed(KeyZ),
            down: active(KeyS, ArrowDown) != 0,
            double_down,
            reset: self.pressed.contains(&Backspace),
        };
        self.tap_window = self.tap_window.map(|n| n.saturating_sub(1));
        self.pressed.clear();
        input
    }
}

struct Scenario {
    name: &'static str,
    label: &'static str,
    start: Point,
}

const SCENARIOS: [Scenario; 10] = [
    Scenario {
        name: remains_import::ROOM,
        label: "F1 / TUTORIAL",
        start: Point { x: 220., y: 300. },
    },
    Scenario {
        name: "room_2_1",
        label: "F2 / SLOPES",
        start: Point { x: 980., y: 470. },
    },
    Scenario {
        name: "room_4_1",
        label: "F3 / WATER",
        start: Point { x: 460., y: 410. },
    },
    Scenario {
        name: remains_import::ROOM,
        label: "F4 / LADDER",
        start: Point { x: 1420., y: 630. },
    },
    Scenario {
        name: "room_2_1",
        label: "F7 / CRAWL / E + D",
        start: Point { x: 610., y: 750. },
    },
    Scenario {
        name: "room_4_1",
        label: "F8 / SHORE / SPACE + D",
        start: Point { x: 660., y: 540. },
    },
    Scenario {
        name: "room_4_1",
        label: "F9 / LIFT",
        start: Point { x: 460., y: 370. },
    },
    Scenario {
        name: "room_0_0",
        label: "F10 / FLIGHT / Z",
        start: Point { x: 220., y: 585. },
    },
    Scenario {
        name: "room_4_1",
        label: "F11 / FLOATING BOX",
        start: Point { x: 640., y: 370. },
    },
    Scenario {
        name: "room_4_0",
        label: "G / ARMORY",
        start: Point { x: 1745., y: 610. },
    },
];

// A diagnostic platform above the pool, independent of room art.
fn lift(tick: u64) -> remains_sim::Shelf {
    let phase = std::f64::consts::TAU * tick.saturating_sub(8) as f64 / 120.;
    let x = 460. + 130. * phase.sin();
    remains_sim::Shelf {
        left: x - 60.,
        right: x + 60.,
        top: 380. + 20. * (1. - phase.cos()),
    }
}

struct App {
    session: session::GameSession,
    lights: std::collections::HashMap<remains_import::Coord, remains_sim::lighting::LightMap>,
    textures: remains_import::Textures,
    origins: [remains_import::Coord; SCENARIOS.len()],
    scenario: usize,
    display: Option<(Arc<Window>, Graphics)>,
    pose: animation::Pose,
    player: remains_import::player::Player,
    player_magic: Option<remains_import::player::Player>,
    weapon_bank: Option<remains_import::player::sprites::WeaponBank>,
    weapon_cache:
        std::collections::HashMap<String, Option<remains_import::player::sprites::SpriteImage>>,
    active_weapon_tex: Option<String>,
    weapon_sprite: Option<remains_import::player::sprites::SpriteImage>,
    raider_sprite: Option<remains_import::player::sprites::SpriteImage>,
    clock: Clock,
    controls: Controls,
    last: Instant,
    stats: Instant,
    frames: u64,
    paused: bool,
    focused: bool,
    minimized: bool,
    smoke: bool,
    cursor: Option<(f64, f64)>,
    mouse_fire_held: bool,
    ui: ui::UiState,
    ui_skins: Option<remains_import::player::ui_skins::UiSkins>,
    swf_font: Option<remains_import::player::font::SwfFont>,
    ui_dirty: bool,
    last_ui_tick: u64,
    error: Option<String>,
}

impl App {
    fn show_room(&mut self) {
        let grid = &self.session.land[&self.session.room].grid;
        let eye = self.session.world.eye_pos();
        let light = self
            .lights
            .entry(self.session.room)
            .or_insert_with(|| remains_sim::lighting::LightMap::new(grid.1.black));
        light.reveal_instant(grid, eye.x, eye.y);
        if let Some((window, gpu)) = &self.display {
            let (x, y) = self.session.room;
            let label = format!("{}   ROOM {x}-{y}", SCENARIOS[self.scenario].label);
            gpu.set_room(grid, &label, &self.textures);
            gpu.update_fog(light.pixels());
            light.take_dirty();
            window.request_redraw();
        }
    }

    fn select(&mut self, events: &ActiveEventLoop, index: usize) {
        if let Err(e) = self
            .session
            .reset(self.origins[index], SCENARIOS[index].start)
        {
            self.error = Some(format!("Session reset: {e:?}"));
            events.exit();
            return;
        }
        let grid = &self.session.land[&self.session.room].grid;
        self.lights.clear();
        self.lights.insert(
            self.session.room,
            remains_sim::lighting::LightMap::new(grid.1.black),
        );
        self.scenario = index;
        self.session.world.pers_mut().able_fly = index == 7;
        if index == 6 {
            self.session
                .land
                .get_mut(&self.session.room)
                .unwrap()
                .grid
                .2
                .push(lift(0));
        }
        if index == 9
            && let Err(e) = self.session.spawn_raider(
                self.session.room,
                SCENARIOS[index].start.x,
                SCENARIOS[index].start.y,
            )
        {
            eprintln!("Warning: raider spawn failed: {e:?}");
        }
        self.pose = Default::default();
        self.clock = Clock::default();
        self.reset_time();
        self.show_room();
    }

    fn interact(&mut self, events: &ActiveEventLoop, key: KeyCode) {
        if let Err(e) = self.session.action(key) {
            self.fail(events, format!("Inventory {key:?}: {e:?}"));
        }
    }

    fn running(&self) -> bool {
        self.smoke || (!self.paused && !self.ui.is_modal() && self.focused && !self.minimized)
    }

    fn handle_ui_action(&mut self, events: &ActiveEventLoop, action: ui::UiAction) {
        self.ui_dirty = true;
        match action {
            ui::UiAction::Resume | ui::UiAction::CloseOverlay => {
                self.ui.mode = ui::UiMode::Hud;
                self.paused = false;
                self.reset_time();
            }
            ui::UiAction::OpenTab(tab) => {
                self.ui.mode = ui::UiMode::PipBuck(tab);
                self.reset_time();
            }
            ui::UiAction::OpenArmory => {
                self.ui.mode = ui::UiMode::Hud;
                self.paused = false;
                self.select(events, 9);
            }
            ui::UiAction::Save => match self.session.save_default() {
                Ok(path) => {
                    eprintln!("[save] saved to {}", path.display());
                    self.session
                        .interact
                        .set_status("SAVED", Some("Сохранено".into()));
                }
                Err(e) => {
                    eprintln!("[save] error: {e}");
                    self.session
                        .interact
                        .set_status("SAVE ERR", Some(format!("Ошибка сохранения: {e}")));
                }
            },
            ui::UiAction::Load => match self.session.load_default() {
                Ok(path) => {
                    eprintln!("[save] loaded from {}", path.display());
                    self.session
                        .interact
                        .set_status("LOADED", Some("Загружено".into()));
                    if self.session.take_room_dirty() {
                        self.show_room();
                    }
                }
                Err(e) => {
                    eprintln!("[save] error: {e}");
                    self.session
                        .interact
                        .set_status("LOAD ERR", Some(format!("Ошибка загрузки: {e}")));
                }
            },
            ui::UiAction::EquipWeapon(id) => {
                if let Err(e) = self.session.logic.equip_by_id(&id) {
                    eprintln!("Warning: equip {id} failed: {e:?}");
                } else {
                    let _ = self.session.refresh_panel_current();
                }
            }
            ui::UiAction::Reload => {
                self.interact(events, KeyCode::KeyL);
            }
            ui::UiAction::ToggleTextured => {
                if let Some((_, gpu)) = &mut self.display {
                    gpu.textured = !gpu.textured;
                }
            }
            ui::UiAction::ToggleRtx => {
                if let Some((_, gpu)) = &mut self.display {
                    gpu.rtx = !gpu.rtx;
                }
            }
            ui::UiAction::ToggleFeel => {
                let next = if self.session.world.feel() == Feel::RESPONSIVE {
                    Feel::CLASSIC
                } else {
                    Feel::RESPONSIVE
                };
                self.session.world.set_feel(next);
            }
            ui::UiAction::Zoom(delta) => {
                self.session.camera.scale = (self.session.camera.scale + delta).clamp(0.5, 2.5);
            }
            ui::UiAction::ResetRoom => {
                self.ui.mode = ui::UiMode::Hud;
                self.paused = false;
                self.select(events, self.scenario);
            }
            ui::UiAction::Quit => events.exit(),
        }
        if let Some((w, _)) = &self.display {
            w.request_redraw();
        }
    }

    fn refresh_ui(&mut self) {
        let Some((_window, gpu)) = &self.display else {
            return;
        };
        let rt = &self.session.logic.rt;
        let hp = rt
            .get(self.session.logic.player.clone(), "hp")
            .map(|v| rt.num(v) as f32)
            .unwrap_or(100.0);
        let max_hp = rt
            .get(self.session.logic.player.clone(), "maxhp")
            .map(|v| rt.num(v) as f32)
            .unwrap_or(100.0)
            .max(1.0);
        let equipped_id = self.session.equipped_weapon_id();

        let snap = self.session.logic.snapshot_inventory().ok();
        let weapons: Vec<ui::UiWeaponRow> = snap
            .as_ref()
            .map(|s| {
                s.weapons
                    .iter()
                    .map(|(id, hold, dmg)| {
                        let holder = self
                            .session
                            .materials
                            .magazines
                            .get(id)
                            .map(|m| m.capacity)
                            .unwrap_or(5);
                        ui::UiWeaponRow {
                            id: id.clone(),
                            name: self.session.logic.localize_name("w", id),
                            hold: hold.max(0.0) as u32,
                            holder,
                            damage: dmg.max(0.0) as u32,
                            equipped: s.equipped.as_deref() == Some(id.as_str()),
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();
        let items: Vec<ui::UiItemRow> = snap
            .as_ref()
            .map(|s| {
                s.items
                    .iter()
                    .map(|(id, count)| ui::UiItemRow {
                        name: self.session.logic.localize_name("i", id),
                        count: *count,
                    })
                    .collect()
            })
            .unwrap_or_default();

        let weapon_name = equipped_id
            .as_deref()
            .map(|id| self.session.logic.localize_name("w", id));
        let weapon_ammo = equipped_id.as_deref().and_then(|id| {
            let w = weapons.iter().find(|r| r.id == id)?;
            let reserve = self.session.logic.weapon_reserve(id);
            Some((w.hold, w.holder, reserve))
        });

        let mut rooms: Vec<ui::UiRoomNode> = self
            .session
            .land
            .keys()
            .map(|&coord| ui::UiRoomNode {
                coord,
                is_current: coord == self.session.room,
                enemies_alive: self
                    .session
                    .combat
                    .enemies
                    .iter()
                    .filter(|e| e.room == coord && !e.dead)
                    .count(),
            })
            .collect();
        rooms.sort_by_key(|r| (r.coord.1, r.coord.0));

        let triggers: Vec<(remains_import::TriggerKind, bool)> = self.session.land
            [&self.session.room]
            .grid
            .1
            .triggers
            .iter()
            .map(|t| (t.kind, false))
            .collect();

        let enemies_alive = self
            .session
            .combat
            .enemies
            .iter()
            .filter(|e| e.room == self.session.room && !e.dead)
            .count();
        let player_pt = self.session.world.sample(1.0);
        let hint = self.session.interact_hint();
        let status = self.session.interact_message();
        let hover_hint = self
            .session
            .combat
            .aim_world
            .and_then(|aim| self.session.hover_prompt(aim.x, aim.y));
        let hint_ru = hover_hint.as_deref().or_else(|| {
            hint.as_deref().map(|h| match h {
                "E OPEN DOOR" => "[ЛКМ / E] Открыть дверь",
                "E CLOSE DOOR" => "[ЛКМ / E] Закрыть дверь",
                "E READ SIGN" => "[ЛКМ / E] Осмотреть",
                other => other,
            })
        });
        let win_size = _window.inner_size();
        let [vx, vy, cam_scale, _] = self
            .session
            .camera
            .view(1.0, win_size.width, win_size.height);
        let to_ui = |wx: f64, wy: f64| -> (i32, i32) {
            let sx = (wx as f32 - vx) * cam_scale;
            let sy = (wy as f32 - vy) * cam_scale;
            let ux = sx * ui::UI_W as f32 / win_size.width.max(1) as f32;
            let uy = sy * ui::UI_H as f32 / win_size.height.max(1) as f32;
            (ux.round() as i32, uy.round() as i32)
        };
        let selector: Option<ui::UiSelector> = (|| {
            let aim = self.session.combat.aim_world;
            if let Some(i) = aim
                .and_then(|a| self.session.container_at_world(a.x, a.y))
                .or_else(|| self.session.nearby())
            {
                let b = &self.session.objects.get(&self.session.room)?.bodies[i];
                let (ux, uy) = to_ui(b.pos.x, b.pos.y - b.spec.height * 0.5);
                return Some(ui::UiSelector {
                    screen_x: ux,
                    screen_y: uy,
                    title: "Шкафчик".into(),
                    prompt: "[E] - открыть".into(),
                });
            }
            if let Some((i, open, locked)) = aim
                .and_then(|a| self.session.door_at_world(a.x, a.y))
                .or_else(|| self.session.nearby_door())
            {
                let t = &self.session.land[&self.session.room].grid.1.triggers[i];
                let (ux, uy) = to_ui(t.x + t.w * 0.5, t.y + t.h * 0.5);
                return Some(ui::UiSelector {
                    screen_x: ux,
                    screen_y: uy,
                    title: "Дверь".into(),
                    prompt: if locked {
                        "заперто".into()
                    } else if open {
                        "[E] - закрыть".into()
                    } else {
                        "[E] - открыть".into()
                    },
                });
            }
            if let Some(i) = aim
                .and_then(|a| self.session.sign_at_world(a.x, a.y))
                .or_else(|| self.session.nearby_sign())
            {
                let t = &self.session.land[&self.session.room].grid.1.triggers[i];
                let (ux, uy) = to_ui(t.x + t.w * 0.5, t.y + t.h * 0.5);
                return Some(ui::UiSelector {
                    screen_x: ux,
                    screen_y: uy,
                    title: "Объект".into(),
                    prompt: "[E] - осмотреть".into(),
                });
            }
            None
        })();
        let model = ui::UiModel {
            room_name: &self.session.land[&self.session.room].name,
            room_coord: self.session.room,
            player_x: player_pt.x,
            player_y: player_pt.y,
            hp,
            max_hp,
            kills: self.session.combat.kills,
            enemies_alive,
            weapon_name: weapon_name.as_deref(),
            weapon_ammo,
            interact_hint: hint_ru,
            status_msg: status,
            selector: selector.as_ref(),
            weapons: &weapons,
            items: &items,
            rooms: &rooms,
            triggers: &triggers,
            textured: gpu.textured,
            rtx: gpu.rtx,
            responsive: self.session.world.feel() == Feel::RESPONSIVE,
            zoom: self.session.camera.scale,
            paused: self.paused,
            skins: self.ui_skins.as_ref(),
            font: self.swf_font.as_ref(),
        };
        self.ui.render(&model);
        gpu.update_ui(self.ui.pixels());
        self.ui_dirty = false;
        self.last_ui_tick = self.session.world.ticks;
    }

    fn reset_time(&mut self) {
        self.controls = Controls::default();
        self.mouse_fire_held = false;
        self.last = Instant::now();
        self.stats = self.last;
        self.frames = 0;
    }

    fn fail(&mut self, events: &ActiveEventLoop, reason: String) {
        self.error = Some(reason);
        events.exit();
    }

    fn render(&mut self, events: &ActiveEventLoop) {
        let now = Instant::now();
        let running = self.running();
        if running {
            for _ in 0..self.clock.advance(now - self.last) {
                if self.smoke && self.scenario == 9 {
                    let action = match self.session.world.ticks {
                        6 | 9 => Some(KeyCode::KeyF),
                        12 | 23 => Some(KeyCode::KeyL),
                        17 => Some(KeyCode::KeyU),
                        10 => Some(KeyCode::Tab),
                        _ => None,
                    };
                    if let Some(key) = action {
                        self.interact(events, key);
                    }
                    if matches!(self.session.world.ticks, 12 | 17)
                        && !self.session.smoke_ok(self.session.world.ticks == 17)
                    {
                        self.fail(
                            events,
                            format!("Ammo transfer check failed: {:?}", self.session.panel()),
                        );
                        return;
                    }
                }
                let input = if self.smoke {
                    match self.scenario {
                        7 => Input {
                            jump: self.session.world.ticks == 2,
                            up: self.session.world.ticks >= 3 && self.session.world.ticks < 17,
                            ..Default::default()
                        },
                        4 | 5 if self.session.world.ticks >= 10 => Input {
                            horizontal: 1,
                            up: true,
                            jump: self.scenario == 5,
                            ..Default::default()
                        },
                        0 if self.session.world.ticks >= 30 => Input {
                            horizontal: -1,
                            ..Default::default()
                        },
                        1 if self.session.world.ticks >= 8 => Input {
                            up: true,
                            horizontal: 1,
                            ..Default::default()
                        },
                        3 if self.session.world.ticks >= 10 => Input {
                            up: true,
                            ..Default::default()
                        },
                        _ => Input::default(),
                    }
                } else {
                    self.controls.consume()
                };
                if input.reset {
                    self.select(events, self.scenario);
                    break;
                }
                if self.scenario == 6 {
                    *self
                        .session
                        .land
                        .get_mut(&self.origins[6])
                        .unwrap()
                        .grid
                        .2
                        .last_mut()
                        .unwrap() = lift(self.session.world.ticks + 1);
                }
                let changed = match self.session.tick(input) {
                    Ok(changed) => changed,
                    Err(e) => {
                        self.fail(events, format!("Session tick: {e:?}"));
                        return;
                    }
                };
                if changed || self.session.take_room_dirty() {
                    self.show_room();
                } else {
                    if self.mouse_fire_held
                        && !self.smoke
                        && self.running()
                        && let Ok(true) = self.session.fire()
                    {
                        self.ui_dirty = true;
                    }
                    self.pose.tick(&self.session.world);
                    let eye = self.session.world.eye_pos();
                    let grid = &self.session.land[&self.session.room].grid;
                    let light = self
                        .lights
                        .entry(self.session.room)
                        .or_insert_with(|| remains_sim::lighting::LightMap::new(grid.1.black));
                    light.step_fade();
                    light.cast(grid, eye.x, eye.y);
                }
            }
        }
        self.last = now;
        let alpha = self.clock.alpha();
        let Some((window, gpu)) = &mut self.display else {
            return;
        };
        let t = (self.session.world.ticks as f64 + alpha) / HZ as f64;
        gpu.update_panel(if self.smoke {
            self.session.panel()
        } else {
            Vec::new()
        });
        let equipped_id = self.session.equipped_weapon_id();
        let equipped = equipped_id.is_some();
        if equipped_id != self.active_weapon_tex {
            self.active_weapon_tex = equipped_id.clone();
            if let Some(id) = equipped_id {
                let entry = self.weapon_cache.entry(id.clone()).or_insert_with(|| {
                    self.weapon_bank.as_ref().and_then(|bank| {
                        match bank.render(&id, graphics::WEAPON_TEX_SIZE, 1.0) {
                            Ok(img) => Some(img),
                            Err(e) => {
                                eprintln!("Warning: weapon sprite vis{id} failed: {e}");
                                None
                            }
                        }
                    })
                });
                if let Some(img) = entry {
                    gpu.set_weapon_sprite(img);
                }
            }
        }
        let use_magic = equipped && self.player_magic.is_some();
        let active_player = if use_magic {
            self.player_magic.as_ref().unwrap()
        } else {
            &self.player
        };
        gpu.set_pose(active_player, self.pose, use_magic);
        gpu.update_objects(&self.session.objects[&self.session.room], alpha);
        if let Some((cx, cy)) = self.cursor {
            let size = window.inner_size();
            let [vx, vy, scale, _] = self.session.camera.view(alpha, size.width, size.height);
            self.session.combat.aim_world = Some(Point {
                x: cx / f64::from(scale.max(0.01)) + f64::from(vx),
                y: cy / f64::from(scale.max(0.01)) + f64::from(vy),
            });
        }
        let show_crosshair = equipped && !self.smoke && running;
        let player_pt = self.session.world.sample(alpha);
        let weapon_pose = combat::WeaponPose {
            player_x: player_pt.x,
            player_y: player_pt.y,
            player_height: self.session.world.height(),
            facing_left: self.pose.left,
            equipped,
            has_weapon_tex: gpu.has_weapon_tex,
            has_raider_tex: gpu.has_raider_tex,
        };
        gpu.update_combat(&self.session.combat.pack(
            self.session.room,
            show_crosshair,
            weapon_pose,
        ));
        if let Some(light) = self.lights.get_mut(&self.session.room)
            && light.take_dirty()
        {
            gpu.update_fog(light.pixels());
        }
        let platform = if self.scenario == 6 && self.session.room == self.origins[6] {
            let from = lift(self.session.world.ticks.saturating_sub(1));
            let to = lift(self.session.world.ticks);
            [
                (from.left + alpha * (to.left - from.left)) as f32,
                (from.top + alpha * (to.top - from.top)) as f32,
                120.,
                1.,
            ]
        } else {
            [0.; 4]
        };
        if !self.smoke && (self.ui_dirty || self.session.world.ticks != self.last_ui_tick) {
            self.refresh_ui();
        }
        let Some((window, gpu)) = &mut self.display else {
            return;
        };
        match gpu.draw(
            self.session.world.sample(alpha),
            self.session.world.height() as f32,
            t as f32,
            !running,
            (&self.session.camera, alpha),
            platform,
        ) {
            Ok(true) => self.frames += 1,
            Ok(false) => {
                window.request_redraw();
                return;
            }
            Err(e) => {
                self.fail(events, e);
                return;
            }
        }
        let elapsed = now - self.stats;
        if self.smoke
            && self.session.world.ticks
                >= if self.scenario == 5 {
                    62
                } else if self.scenario == 0 {
                    72
                } else {
                    u64::from(HZ)
                }
            && self.frames >= 2
        {
            use remains_sim::{Support, Water};
            let point = self.session.world.sample(1.);
            use remains_import::player::Clip;
            let expected = [
                Clip::Trot,
                Clip::Up,
                Clip::Swim,
                Clip::Ladder,
                Clip::Crawl,
                Clip::Trot,
                Clip::Stay,
                Clip::Jump,
                Clip::Stay,
                Clip::Stay,
            ][self.scenario];
            let ok = self.pose.clip == expected
                && match self.scenario {
                    0 => {
                        self.session.room == (0, 0)
                            && self.session.world.support() == Support::Solid
                            && point.x > 1700.
                    }
                    1 => {
                        self.session.world.support() == Support::Slope
                            && (point.x + point.y - 1520.).abs() < 1e-6
                    }
                    2 => self.session.world.water() == Water::Swimming,
                    3 => self.session.world.support() == Support::Ladder && point.x == 1415.,
                    4 => self.session.world.height() == 35. && point.y == 720. && point.x > 660.,
                    5 => {
                        self.session.world.water() == Water::Dry
                            && self.session.world.support() == Support::Solid
                            && point.x > 720.
                            && point.y == 400.
                    }
                    6 => {
                        self.session.world.support() == Support::Shelf
                            && point.x > 540.
                            && (point.y - lift(self.session.world.ticks).top).abs() < 1e-6
                    }
                    7 => self.session.world.flying() && point.y < 585.,
                    9 => self.session.smoke_ok(false),
                    8 => {
                        self.session.world.support() == Support::Shelf
                            && point.y > 410.
                            && point.y < 435.
                    }
                    _ => false,
                };
            let report = format!(
                "{} / {}: {:?} {:?}, {:?}, {point:?}, {} ticks, {} frames, {}",
                SCENARIOS[self.scenario].label,
                self.session.land[&self.session.room].name,
                self.session.world.support(),
                self.session.world.water(),
                self.pose,
                self.session.world.ticks,
                self.frames,
                gpu.adapter
            );
            if !ok {
                self.fail(events, report);
                return;
            }
            eprintln!("OK {report}");
            if self.scenario + 1 < SCENARIOS.len() {
                self.select(events, self.scenario + 1);
            } else {
                events.exit();
            }
            return;
        }
        if !self.smoke && (elapsed >= Duration::from_secs(1) || !running) {
            let fps = self.frames as f64 / elapsed.as_secs_f64().max(0.001);
            let mode = if self.session.world.feel() == Feel::RESPONSIVE {
                "RESP"
            } else {
                "CLASSIC"
            };
            let rtx = if gpu.rtx { "   /   RTX" } else { "" };
            let weapon = self
                .session
                .equipped_weapon_title()
                .map(|w| format!("   /   {w}"))
                .unwrap_or_default();
            let enemy_info = self
                .session
                .combat
                .enemies
                .iter()
                .find(|e| e.room == self.session.room && !e.dead)
                .map(|e| format!("   /   {} {:.0}/{:.0}", e.display_name, e.hp, e.max_hp))
                .unwrap_or_default();
            let kills = if self.session.combat.kills > 0 {
                format!("   /   KILLS {}", self.session.combat.kills)
            } else {
                String::new()
            };
            let note = self
                .session
                .interact_message()
                .map(|m| format!("   /   {m}"))
                .unwrap_or_default();
            window.set_title(&format!(
                "Remains Rust   /   {}   /   {:?} · {:?}   /   {mode}{rtx}{weapon}{enemy_info}{kills}{note}   /   {fps:.0} FPS   /   tick {}   /   {}",
                self.session.land[&self.session.room].name,
                self.session.world.support(),
                self.session.world.water(),
                self.session.world.ticks,
                gpu.adapter
            ));
            self.frames = 0;
            self.stats = now;
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.display.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title("Remains Rust")
            .with_inner_size(PhysicalSize::new(1280, 800))
            .with_min_inner_size(PhysicalSize::new(640, 400))
            .with_active(!self.smoke);
        let window = match events.create_window(attrs) {
            Ok(w) => Arc::new(w),
            Err(e) => return self.fail(events, e.to_string()),
        };
        match pollster::block_on(Graphics::new(
            window.clone(),
            &self.session.land[&self.session.room].grid,
            SCENARIOS[self.scenario].label,
        )) {
            Ok(mut gpu) => {
                if let Some(img) = &self.weapon_sprite {
                    gpu.set_weapon_sprite(img);
                }
                if let Some(img) = &self.raider_sprite {
                    gpu.set_raider_sprite(img);
                }
                let size = window.inner_size();
                if let Err(e) = self.session.resize(size.width, size.height) {
                    return self.fail(events, format!("Camera: {e:?}"));
                }
                self.display = Some((window, gpu));
                self.show_room();
                self.reset_time();
            }
            Err(e) => self.fail(events, e),
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = Some((position.x, position.y));
                if !self.smoke
                    && let Some((w, _)) = &self.display
                {
                    let size = w.inner_size();
                    self.ui
                        .set_cursor(position.x, position.y, size.width, size.height);
                    if self.ui.is_modal() {
                        self.ui_dirty = true;
                        w.request_redraw();
                    }
                }
            }
            WindowEvent::MouseInput {
                state,
                button: winit::event::MouseButton::Left,
                ..
            } if !self.smoke => {
                if !state.is_pressed() {
                    self.mouse_fire_held = false;
                    return;
                }
                if let (Some((cx, cy)), Some((w, _))) = (self.cursor, &self.display) {
                    let size = w.inner_size();
                    if let Some(action) = self.ui.click(cx, cy, size.width, size.height) {
                        self.handle_ui_action(events, action);
                        return;
                    }
                }
                if self.running() {
                    // Original Remains behavior (`celObj`): clicking a container, door, or sign
                    // interacts with it instead of firing a bullet!
                    if let Some(aim) = self.session.combat.aim_world {
                        match self.session.interact_at_world(aim.x, aim.y) {
                            Ok(true) => {
                                self.ui_dirty = true;
                                if self.session.take_room_dirty() {
                                    self.show_room();
                                }
                                if let Some((w, _)) = &self.display {
                                    w.request_redraw();
                                }
                                return;
                            }
                            Ok(false) => {}
                            Err(e) => eprintln!("Warning: click interact failed: {e:?}"),
                        }
                    }
                    self.mouse_fire_held = true;
                    match self.session.fire() {
                        Ok(true) => {
                            self.ui_dirty = true;
                            if let Some((w, _)) = &self.display {
                                w.request_redraw();
                            }
                        }
                        Ok(false) => {}
                        Err(e) => eprintln!("Warning: fire failed: {e:?}"),
                    }
                }
            }
            WindowEvent::MouseWheel { delta, .. } if self.running() && !self.smoke => {
                let y = match delta {
                    winit::event::MouseScrollDelta::LineDelta(_, y) => f64::from(y),
                    winit::event::MouseScrollDelta::PixelDelta(p) => p.y,
                };
                if y != 0.0 {
                    let step = if y > 0.0 { -1 } else { 1 };
                    if let Err(e) = self.session.cycle_weapon_dir(step) {
                        eprintln!("Warning: weapon scroll failed: {e:?}");
                    } else {
                        self.ui_dirty = true;
                        if let Some((w, _)) = &self.display {
                            w.request_redraw();
                        }
                    }
                }
            }
            WindowEvent::Focused(focus) => {
                self.focused = focus;
                if !focus {
                    self.reset_time();
                } else {
                    self.last = Instant::now();
                    self.stats = self.last;
                    self.frames = 0;
                }
                if let Some((w, _)) = &self.display {
                    w.request_redraw();
                }
            }
            WindowEvent::Resized(size) => {
                if let Err(e) = self.session.resize(size.width, size.height) {
                    return self.fail(events, format!("Camera: {e:?}"));
                }
                let minimized = size.width == 0 || size.height == 0;
                if minimized != self.minimized {
                    self.minimized = minimized;
                    self.reset_time();
                }
                if let Some((w, gpu)) = &mut self.display {
                    gpu.resize(size.width, size.height);
                    if !minimized {
                        w.request_redraw();
                    }
                }
            }
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        physical_key: PhysicalKey::Code(key),
                        state,
                        repeat: false,
                        ..
                    },
                is_synthetic: false,
                ..
            } => match key {
                KeyCode::Escape if state.is_pressed() => {
                    if self.smoke {
                        events.exit();
                    } else {
                        self.ui.toggle_menu();
                        self.ui_dirty = true;
                        self.reset_time();
                        if let Some((w, _)) = &self.display {
                            w.request_redraw();
                        }
                    }
                }
                KeyCode::Tab if state.is_pressed() && !self.smoke => {
                    self.ui.toggle_pip();
                    self.ui_dirty = true;
                    self.reset_time();
                    if let Some((w, _)) = &self.display {
                        w.request_redraw();
                    }
                }
                KeyCode::Digit1 | KeyCode::Digit2 | KeyCode::Digit3 | KeyCode::Digit4
                    if state.is_pressed()
                        && !self.smoke
                        && matches!(self.ui.mode, ui::UiMode::PipBuck(_)) =>
                {
                    self.ui.mode = ui::UiMode::PipBuck(match key {
                        KeyCode::Digit1 => ui::PipTab::Stat,
                        KeyCode::Digit2 => ui::PipTab::Inv,
                        KeyCode::Digit3 => ui::PipTab::Map,
                        _ => ui::PipTab::Opt,
                    });
                    self.ui_dirty = true;
                    if let Some((w, _)) = &self.display {
                        w.request_redraw();
                    }
                }
                KeyCode::KeyG if state.is_pressed() && !self.smoke => self.select(events, 9),
                KeyCode::KeyS
                    if state.is_pressed()
                        && self.running()
                        && !self.smoke
                        && (self.controls.held.contains(&KeyCode::ControlLeft)
                            || self.controls.held.contains(&KeyCode::ControlRight)) =>
                {
                    match self.session.save_default() {
                        Ok(path) => {
                            eprintln!("[save] saved to {}", path.display());
                            self.session
                                .interact
                                .set_status("SAVED", Some("Сохранено".into()));
                        }
                        Err(e) => {
                            eprintln!("[save] error: {e}");
                            self.session
                                .interact
                                .set_status("SAVE ERR", Some(format!("Ошибка сохранения: {e}")));
                        }
                    }
                }
                KeyCode::KeyL
                    if state.is_pressed()
                        && self.running()
                        && !self.smoke
                        && (self.controls.held.contains(&KeyCode::ControlLeft)
                            || self.controls.held.contains(&KeyCode::ControlRight)) =>
                {
                    match self.session.load_default() {
                        Ok(path) => {
                            eprintln!("[save] loaded from {}", path.display());
                            self.session
                                .interact
                                .set_status("LOADED", Some("Загружено".into()));
                            if self.session.take_room_dirty() {
                                self.show_room();
                            }
                        }
                        Err(e) => {
                            eprintln!("[save] error: {e}");
                            self.session
                                .interact
                                .set_status("LOAD ERR", Some(format!("Ошибка загрузки: {e}")));
                        }
                    }
                }
                KeyCode::KeyI | KeyCode::KeyO | KeyCode::KeyM
                    if state.is_pressed() && !self.smoke =>
                {
                    let target = match key {
                        KeyCode::KeyI => ui::PipTab::Inv,
                        KeyCode::KeyO => ui::PipTab::Stat,
                        _ => ui::PipTab::Map,
                    };
                    self.ui.mode = if self.ui.mode == ui::UiMode::PipBuck(target) {
                        ui::UiMode::Hud
                    } else {
                        ui::UiMode::PipBuck(target)
                    };
                    self.ui_dirty = true;
                    self.reset_time();
                    if let Some((w, _)) = &self.display {
                        w.request_redraw();
                    }
                }
                KeyCode::Digit1
                | KeyCode::Digit2
                | KeyCode::Digit3
                | KeyCode::Digit4
                | KeyCode::Digit5
                | KeyCode::Digit6
                | KeyCode::Digit7
                | KeyCode::Digit8
                | KeyCode::Digit9
                    if state.is_pressed() && self.running() && !self.smoke =>
                {
                    let slot = match key {
                        KeyCode::Digit1 => 0,
                        KeyCode::Digit2 => 1,
                        KeyCode::Digit3 => 2,
                        KeyCode::Digit4 => 3,
                        KeyCode::Digit5 => 4,
                        KeyCode::Digit6 => 5,
                        KeyCode::Digit7 => 6,
                        KeyCode::Digit8 => 7,
                        _ => 8,
                    };
                    if let Err(e) = self.session.equip_weapon_slot(slot) {
                        eprintln!("Warning: equip slot {slot} failed: {e:?}");
                    } else {
                        self.ui_dirty = true;
                    }
                }
                KeyCode::KeyF if state.is_pressed() && self.running() && !self.smoke => {
                    let back_kick = self.controls.held.contains(&KeyCode::ShiftLeft)
                        || self.controls.held.contains(&KeyCode::ShiftRight);
                    match self.session.kick(self.pose.left, back_kick) {
                        Ok(true) => {
                            self.ui_dirty = true;
                            if self.session.take_room_dirty() {
                                self.show_room();
                            }
                            if let Some((w, _)) = &self.display {
                                w.request_redraw();
                            }
                        }
                        Ok(false) => {}
                        Err(e) => eprintln!("Warning: kick failed: {e:?}"),
                    }
                }
                KeyCode::KeyR if state.is_pressed() && self.running() && !self.smoke => {
                    self.interact(events, KeyCode::KeyL);
                    self.ui_dirty = true;
                }
                KeyCode::KeyE if state.is_pressed() && self.running() && !self.smoke => {
                    match self.session.interact_key() {
                        Ok(true) => {
                            self.ui_dirty = true;
                            if self.session.take_room_dirty() {
                                self.show_room();
                            }
                        }
                        Ok(false) => {}
                        Err(e) => eprintln!("Warning: interact failed: {e:?}"),
                    }
                }
                KeyCode::KeyL
                | KeyCode::KeyU
                | KeyCode::KeyQ
                | KeyCode::PageUp
                | KeyCode::PageDown
                    if state.is_pressed() && self.running() && !self.smoke =>
                {
                    self.interact(events, key);
                    self.ui_dirty = true;
                }
                KeyCode::F1
                | KeyCode::F2
                | KeyCode::F3
                | KeyCode::F4
                | KeyCode::F7
                | KeyCode::F8
                | KeyCode::F9
                | KeyCode::F10
                | KeyCode::F11
                    if state.is_pressed() && !self.smoke =>
                {
                    self.select(
                        events,
                        match key {
                            KeyCode::F1 => 0,
                            KeyCode::F2 => 1,
                            KeyCode::F3 => 2,
                            KeyCode::F4 => 3,
                            KeyCode::F7 => 4,
                            KeyCode::F8 => 5,
                            KeyCode::F9 => 6,
                            KeyCode::F10 => 7,
                            _ => 8,
                        },
                    );
                }
                KeyCode::F6 if state.is_pressed() && !self.smoke => {
                    if let Err(e) = self.session.cycle_zoom() {
                        return self.fail(events, format!("Camera: {e:?}"));
                    }
                    if let Some((window, _)) = &self.display {
                        window.request_redraw();
                    }
                }
                KeyCode::F5 if state.is_pressed() && !self.smoke => {
                    if let Some((window, gpu)) = &mut self.display {
                        gpu.textured = !gpu.textured;
                        window.request_redraw();
                    }
                }
                KeyCode::Home if state.is_pressed() && !self.smoke => {
                    if let Some((window, gpu)) = &mut self.display {
                        gpu.rtx = !gpu.rtx;
                        window.request_redraw();
                    }
                }
                KeyCode::F12 if state.is_pressed() && !self.smoke => {
                    let next = if self.session.world.feel() == Feel::RESPONSIVE {
                        Feel::CLASSIC
                    } else {
                        Feel::RESPONSIVE
                    };
                    self.session.world.set_feel(next);
                    if let Some((window, _)) = &self.display {
                        window.request_redraw();
                    }
                }
                KeyCode::KeyP if state.is_pressed() => {
                    self.paused = !self.paused;
                    self.reset_time();
                    if let Some((w, _)) = &self.display {
                        w.request_redraw();
                    }
                }
                _ if self.running() && !self.smoke => self.controls.key(key, state.is_pressed()),
                _ => (),
            },
            WindowEvent::RedrawRequested if !self.minimized => self.render(events),
            _ => (),
        }
    }

    fn about_to_wait(&mut self, _events: &ActiveEventLoop) {
        if self.running()
            && let Some((w, _)) = &self.display
        {
            w.request_redraw();
        }
    }
}

fn run(smoke: bool) -> Result<(), String> {
    let mut args = env::args_os().skip(1);
    let mut root = env::current_exe().map_err(|e| e.to_string())?;
    root.pop();
    while let Some(arg) = args.next() {
        if arg == "--game-dir" {
            root = PathBuf::from(args.next().ok_or("Укажите каталог после --game-dir")?);
        } else if arg != "--smoke-test" {
            return Err(format!("Неизвестный аргумент {arg:?}"));
        }
    }
    let (land, materials) = remains_import::load_land(&root).map_err(|e| {
        format!(
            "{}\n{e}\nПоместите RemainsRust.exe рядом с Remains.exe и проверьте файлы игры.",
            root.display()
        )
    })?;
    for room in land.values() {
        if room.grid.1.boxes.len() > 32 {
            return Err(format!(
                "{} exceeds the atlas capacity of 32 objects",
                room.name
            ));
        }
    }
    let mut origins = [(0, 0); SCENARIOS.len()];
    for (index, case) in SCENARIOS.iter().enumerate() {
        origins[index] = land
            .iter()
            .find_map(|(&key, room)| (room.name == case.name).then_some(key))
            .ok_or_else(|| format!("Rooms/rooms_begin.xml — нет {}", case.name))?;
    }
    let bank = std::fs::read(root.join("texture.swf")).map_err(|e| format!("texture.swf — {e}"))?;
    let mut textures = remains_import::Textures::read(&bank, &materials)
        .map_err(|e| format!("texture.swf — {e}"))?;
    drop(bank);
    textures
        .load_scenery(&root, &land)
        .map_err(|e| format!("Room graphics — {e}"))?;
    let player = remains_import::player::Player::load(&root)
        .map_err(|e| format!("pfe.swf visualPlayer — {e}"))?;
    let player_magic = match remains_import::player::Player::load_with_magic(&root, true) {
        Ok(p) => Some(p),
        Err(e) => {
            eprintln!("Warning: magic horn visualPlayer load failed: {e}");
            None
        }
    };
    let weapon_bank = match remains_import::player::sprites::WeaponBank::open(&root) {
        Ok(bank) => Some(bank),
        Err(e) => {
            eprintln!("Warning: weapon bank open failed: {e}");
            None
        }
    };
    let weapon_sprite = weapon_bank.as_ref().and_then(|bank| {
        match bank.render("r32", graphics::WEAPON_TEX_SIZE, 1.0) {
            Ok(img) => Some(img),
            Err(e) => {
                eprintln!("Warning: weapon sprite load failed: {e}");
                None
            }
        }
    });
    let mut weapon_cache = std::collections::HashMap::new();
    if let Some(img) = weapon_sprite.clone() {
        weapon_cache.insert("r32".to_owned(), Some(img));
    }
    let raider_sprite = match remains_import::player::sprites::load_unit_sheet(
        &root,
        "sprRaider1",
        graphics::RAIDER_FRAME_SIZE,
        graphics::RAIDER_FRAME_SIZE,
        graphics::RAIDER_SHEET_ROWS,
    ) {
        Ok(img) => Some(img),
        Err(e) => {
            eprintln!("Warning: raider sprite sheet load failed: {e}");
            None
        }
    };
    let ui_skins = if smoke {
        None
    } else {
        match remains_import::player::ui_skins::load_ui_skins(&root) {
            Ok(skins) => Some(skins),
            Err(e) => {
                eprintln!("Warning: SWF UI skins load failed: {e}");
                None
            }
        }
    };
    let swf_font = if smoke {
        None
    } else {
        match remains_import::player::font::SwfFont::load_from_pfe(&root) {
            Ok(f) => Some(f),
            Err(e) => {
                eprintln!("Warning: SWF Lucida Console font load failed: {e}");
                None
            }
        }
    };
    let events = EventLoop::new().map_err(|e| e.to_string())?;
    events.set_control_flow(ControlFlow::Wait);
    if land.values().any(|room| room.grid.1.boxes.len() > 32) {
        return Err("Room exceeds the 32 object atlas limit".into());
    }
    let mut world = World::with_stats(SCENARIOS[0].start, materials.player_stats);
    if !smoke {
        world.set_feel(Feel::RESPONSIVE);
    }
    let mut session = session::GameSession::new(world, origins[0], land, materials)
        .map_err(|e| format!("Session: {e:?}"))?;
    if let Ok(pfe) = std::fs::read(root.join("pfe.swf"))
        && let Err(e) = session.bind_assets(root.clone(), pfe, "ru")
    {
        eprintln!("Warning: game data binding failed: {e}");
    }
    let mut app = App {
        session,
        lights: std::collections::HashMap::new(),
        textures,
        player,
        player_magic,
        weapon_bank,
        weapon_cache,
        active_weapon_tex: Some("r32".to_owned()),
        weapon_sprite,
        raider_sprite,
        pose: Default::default(),

        origins,
        scenario: 0,
        display: None,
        clock: Clock::default(),
        controls: Controls::default(),
        last: Instant::now(),
        stats: Instant::now(),
        frames: 0,
        paused: false,
        focused: true,
        minimized: false,
        smoke,
        cursor: None,
        mouse_fire_held: false,
        ui: ui::UiState::default(),
        ui_skins,
        swf_font,
        ui_dirty: true,
        last_ui_tick: u64::MAX,
        error: None,
    };
    events.run_app(&mut app).map_err(|e| e.to_string())?;
    if let Some(e) = app.error {
        return Err(e);
    }
    if smoke
        && (app.scenario + 1 != SCENARIOS.len()
            || app.session.world.ticks < u64::from(HZ)
            || app.frames < 2)
    {
        return Err("Проверка прервана".into());
    }
    Ok(())
}

fn main() {
    let smoke = env::args_os().any(|a| a == "--smoke-test");
    if let Err(e) = run(smoke) {
        eprintln!("{e}");
        if !smoke {
            use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MessageBoxW};
            let msg: Vec<u16> = e.encode_utf16().chain([0]).collect();
            // Both UTF-16 strings are NUL-terminated and live until the dialog returns.
            unsafe {
                MessageBoxW(
                    std::ptr::null_mut(),
                    msg.as_ptr(),
                    windows_sys::w!("Remains Rust"),
                    MB_ICONERROR,
                );
            }
        }
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dash_on_second_tap_within_five_ticks() {
        for delay in [1, 4, 5, 8] {
            let mut c = Controls::default();
            c.key(KeyCode::ShiftLeft, true);
            c.key(KeyCode::KeyD, true);
            c.key(KeyCode::KeyD, false);
            for _ in 0..delay {
                assert!(!c.consume().dash);
            }
            c.key(KeyCode::KeyD, true);
            c.key(KeyCode::KeyD, false);
            assert_eq!(c.consume().dash, delay < 5);
            assert!(!c.consume().dash);
        }
    }
    #[test]
    fn brief_tap_reaches_one_tick_and_held_key_repeats() {
        let mut c = Controls::default();
        c.key(KeyCode::KeyA, true);
        c.key(KeyCode::KeyA, false);
        assert_eq!(c.consume().horizontal, -1);
        assert_eq!(c.consume().horizontal, 0);
        c.key(KeyCode::ArrowRight, true);
        c.key(KeyCode::Backspace, true);
        assert!(c.consume().reset);
        let next = c.consume();
        assert!(!next.reset);
        assert_eq!(next.horizontal, 1);
    }

    #[test]
    fn space_jumps_w_climbs_and_double_s_drops() {
        let mut c = Controls::default();
        c.key(KeyCode::Space, true);
        let inp = c.consume();
        assert!(inp.jump);
        assert!(!inp.up);
        c.key(KeyCode::Space, false);

        c.key(KeyCode::KeyW, true);
        let inp = c.consume();
        assert!(inp.up);
        assert!(!inp.jump);
        c.key(KeyCode::KeyW, false);

        for delay in [1, 4, 5, 8] {
            let mut c = Controls::default();
            c.key(KeyCode::KeyS, true);
            c.key(KeyCode::KeyS, false);
            for _ in 0..delay {
                assert!(!c.consume().double_down);
            }
            c.key(KeyCode::KeyS, true);
            c.key(KeyCode::KeyS, false);
            assert_eq!(c.consume().double_down, delay < 5);
            assert!(!c.consume().double_down);
        }
    }

    #[test]
    fn horizontal_overlap_uses_last_key_and_dash_survives_shift_release() {
        let mut c = Controls::default();
        c.key(KeyCode::KeyA, true);
        assert_eq!(c.consume().horizontal, -1);
        c.key(KeyCode::KeyD, true);
        assert_eq!(c.consume().horizontal, 1);
        c.key(KeyCode::KeyD, false);
        assert_eq!(c.consume().horizontal, -1);
        c.key(KeyCode::KeyA, false);

        c.key(KeyCode::ShiftLeft, true);
        c.key(KeyCode::KeyD, true);
        c.key(KeyCode::KeyD, false);
        c.consume();
        c.key(KeyCode::KeyD, true);
        c.key(KeyCode::KeyD, false);
        c.key(KeyCode::ShiftLeft, false);
        assert!(c.consume().dash);
    }

    #[test]
    #[ignore = "requires REMAINS_GAME pointing to the base installation"]
    fn installed_tutorial_route() {
        let root = PathBuf::from(env::var_os("REMAINS_GAME").unwrap());
        let grid = remains_import::load(&root).unwrap();
        let mut w = World::default();
        let right = Input {
            horizontal: 1,
            ..Default::default()
        };
        for _ in 0..40 {
            w.tick(&grid, right);
        }
        assert_eq!(w.sample(1.).x, 335.);
        for _ in 0..65 {
            w.tick(
                &grid,
                Input {
                    down: true,
                    ..right
                },
            );
        }
        assert_eq!(w.height(), 35.);
        for _ in 0..18 {
            w.tick(&grid, Input { up: true, ..right });
        }
        for _ in 0..8 {
            w.tick(&grid, Input::default());
        }
        let p = w.sample(1.);
        assert_eq!(w.height(), 70.);
        assert!((665.0..=735.).contains(&p.x), "{p:?}");
        assert_eq!(w.support(), remains_sim::Support::Shelf);
        w.tick(
            &grid,
            Input {
                down: true,
                jump: true,
                ..Default::default()
            },
        );
        for _ in 0..40 {
            w.tick(&grid, Input::default());
        }
        assert_eq!(w.sample(1.).y, 640.);
        assert_eq!(w.support(), remains_sim::Support::Solid);
    }

    #[test]
    #[ignore = "requires REMAINS_GAME pointing to the base installation"]
    fn installed_terrain_routes() {
        use remains_sim::{Support, Water};
        let root = PathBuf::from(env::var_os("REMAINS_GAME").unwrap());
        let rooms = remains_import::load_begin(&root, &SCENARIOS.map(|s| s.name)).unwrap();
        let idle = Input::default();
        let up = Input { up: true, ..idle };
        let down = Input { down: true, ..idle };
        let step = |w: &mut World, index: usize, input: Input, ticks: usize| {
            for _ in 0..ticks {
                w.tick(&rooms[index], input);
            }
        };

        let mut ladder = World::at(SCENARIOS[3].start);
        step(&mut ladder, 3, idle, 10);
        step(&mut ladder, 3, up, 12);
        assert_eq!(ladder.support(), Support::Ladder);
        let p = ladder.sample(1.);
        assert_eq!(p, Point { x: 1415., y: 577. });
        step(&mut ladder, 3, idle, 10);
        assert_eq!(ladder.sample(1.), p);
        step(&mut ladder, 3, up, 23);
        assert_eq!(ladder.sample(1.).y, 480.);
        assert_eq!(ladder.support(), Support::Shelf);
        step(&mut ladder, 3, down, 26);
        assert_eq!(ladder.sample(1.).y, 640.);
        assert_eq!(ladder.support(), Support::Solid);

        let mut water = World::at(SCENARIOS[2].start);
        step(&mut water, 2, idle, 10);
        assert_eq!(water.water(), Water::Wading);
        step(&mut water, 2, idle, 22);
        assert_eq!(water.water(), Water::Swimming);
        let before = water.sample(1.).y;
        step(&mut water, 2, down, 8);
        assert!(water.sample(1.).y > before);
        step(&mut water, 2, up, 55);
        assert_ne!(water.water(), Water::Swimming, "{:?}", water.sample(1.));

        let mut shore = World::at(SCENARIOS[5].start);
        step(&mut shore, 5, idle, 10);
        step(
            &mut shore,
            5,
            Input {
                horizontal: 1,
                up: true,
                jump: true,
                ..idle
            },
            52,
        );
        assert_eq!(shore.water(), Water::Dry);
        assert_eq!(shore.support(), Support::Solid);
        assert!(shore.sample(1.).x > 720.);
        assert_eq!(shore.sample(1.).y, 400.);
        let mut slope = World::at(SCENARIOS[1].start);
        step(&mut slope, 1, idle, 8);
        let right = Input {
            up: true,
            horizontal: 1,
            ..idle
        };
        step(&mut slope, 1, right, 24);
        let p = slope.sample(1.);
        assert_eq!(slope.support(), Support::Slope, "{p:?}");
        assert!((p.x + p.y - 1520.).abs() < 1e-6);
        step(&mut slope, 1, right, 35);
        let p = slope.sample(1.);
        assert_eq!(p.y, 240., "{p:?}");
        assert_eq!(slope.support(), Support::Shelf);
        step(
            &mut slope,
            1,
            Input {
                horizontal: -1,
                ..idle
            },
            70,
        );
        assert_eq!(slope.sample(1.).y, 480., "{:?}", slope.sample(1.));
    }

    #[test]
    #[ignore = "requires REMAINS_GAME pointing to the base installation"]
    fn installed_floating_box() {
        let root = PathBuf::from(env::var_os("REMAINS_GAME").unwrap());
        let (mut land, materials) = remains_import::load_land(&root).unwrap();
        assert_eq!(
            land.values().map(|r| r.grid.1.boxes.len()).sum::<usize>(),
            117
        );
        let grid = &mut land.get_mut(&(4, 1)).unwrap().grid;
        let mut objects = remains_sim::objects::Objects::spawn(grid);
        let mut world = World::with_stats(SCENARIOS[8].start, materials.player_stats);
        for tick in 1..=120 {
            world.tick(grid, Input::default());
            world.step_objects(grid, &mut objects);
            assert_eq!(world.support() == remains_sim::Support::Shelf, tick >= 9);
            let expected = match tick {
                9 => 412.41840315121283,
                30 => 434.3456281849507,
                110 => 474.34697457978405,
                _ => continue,
            };
            assert!((world.sample(1.).y - expected).abs() < 1e-6);
        }
    }

    #[test]
    #[ignore = "requires REMAINS_GAME pointing to the base installation"]
    fn installed_room_exits() {
        let root = PathBuf::from(env::var_os("REMAINS_GAME").unwrap());
        let (land, _) = remains_import::load_land(&root).unwrap();
        let mut key = (1, 0);
        let mut w = World::default();
        let step = |world: &mut World, key: &mut remains_import::Coord, input: Input| {
            for _ in 0..90 {
                if world.tick_land(&land, key, input) {
                    assert_eq!(world.sample(0.), world.sample(1.));
                    return;
                }
            }
            panic!("No exit at {key:?} {:?}", world.sample(1.));
        };
        step(
            &mut w,
            &mut key,
            Input {
                horizontal: -1,
                ..Input::default()
            },
        );
        assert_eq!(key, (0, 0));
        assert_eq!(w.sample(1.).x, 1886.);
        step(
            &mut w,
            &mut key,
            Input {
                horizontal: 1,
                ..Input::default()
            },
        );
        assert_eq!(key, (1, 0));
        assert_eq!(w.sample(1.).x, 34.);
        key = (2, 1);
        w = World::at(Point { x: 950., y: 980. });
        step(&mut w, &mut key, Input::default());
        assert_eq!(key, (2, 2));
        assert_eq!(w.sample(1.).y, 80.);
        key = (4, 1);
        w = World::at(Point { x: 1615., y: 180. });
        step(
            &mut w,
            &mut key,
            Input {
                up: true,
                ..Input::default()
            },
        );
        assert_eq!(key, (4, 0));
        assert_eq!(w.sample(1.).y, 990.);
        assert_eq!(w.support(), remains_sim::Support::Ladder);
    }
}
