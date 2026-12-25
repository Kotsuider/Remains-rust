//! Live combat layer bridged to `remains-logic` (`Unit.damage`, `Res.txt`, `Weapon.hold`).
use crate::hud::{
    COMBAT_SIZE, MAX_BULLETS, MAX_DECALS, MAX_DMG_NUMS, MAX_ENEMIES, MAX_FX, MAX_PARTICLES,
};
use crate::session::GameSession;
use remains_import::{Coord, Grid, HEIGHT, WIDTH};
use remains_logic::{Result, V};
use remains_sim::Point;

pub const ENEMY_W: f64 = 50.0;
pub const ENEMY_H: f64 = 70.0;
const BULLET_SPEED: f64 = 42.0;
const BULLET_LIFE: u16 = 45;
const FIRE_COOLDOWN: u16 = 9;

#[derive(Clone, Debug)]
pub struct Enemy {
    pub id: String,
    pub display_name: String,
    pub room: Coord,
    pub x: f64,
    pub y: f64,
    pub hp: f64,
    pub max_hp: f64,
    pub patrol_min: f64,
    pub patrol_max: f64,
    pub dir: f64,
    pub hit_flash: u8,
    pub dead: bool,
    pub anim_row: u8,
    pub anim_frame: f32,
    pub rt_unit: Option<V>,
}

#[derive(Clone, Debug)]
pub struct Bullet {
    pub room: Coord,
    pub x: f64,
    pub y: f64,
    pub prev_x: f64,
    pub prev_y: f64,
    pub vx: f64,
    pub vy: f64,
    pub damage: f64,
    pub life: u16,
    pub max_life: u16,
}

#[derive(Clone, Debug)]
pub struct FlashFx {
    pub room: Coord,
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub radius: f64,
    pub life: u8,
    pub max_life: u8,
    /// `0` = muzzle flash, `1` = hit spark/blood, `2` = wall dust/spark, `3` = muzzle smoke puff.
    pub kind: u8,
}

#[derive(Clone, Debug)]
pub struct Particle {
    pub room: Coord,
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub angle: f32,
    pub spin: f32,
    pub life: u16,
    /// `0` = brass shell casing, `1` = blood droplet, `2` = stone/brick chip.
    pub kind: u8,
}

#[derive(Clone, Debug)]
pub struct Decal {
    pub room: Coord,
    pub x: f64,
    pub y: f64,
    pub radius: f32,
    /// `0` = bullet hole/scorch, `1` = wall blood splatter, `2` = floor blood pool.
    pub kind: u8,
    pub seed: u8,
}

#[derive(Clone, Debug)]
pub struct DamageNumber {
    pub room: Coord,
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub amount: u32,
    pub is_kill: bool,
    pub life: u8,
    pub max_life: u8,
}

#[derive(Default)]
pub struct CombatState {
    pub enemies: Vec<Enemy>,
    pub bullets: Vec<Bullet>,
    pub fx: Vec<FlashFx>,
    pub particles: Vec<Particle>,
    pub decals: Vec<Decal>,
    pub dmg_nums: Vec<DamageNumber>,
    pub fx_rng: u32,
    pub aim_world: Option<Point>,
    pub cooldown: u16,
    pub kick_cooldown: u16,
    pub kills: u32,
}

impl CombatState {
    fn next_rand(&mut self) -> f64 {
        let mut x = if self.fx_rng == 0 {
            0x9e37_79b9
        } else {
            self.fx_rng
        };
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.fx_rng = x;
        f64::from(x & 0x00ff_ffff) / f64::from(0x0100_0000u32)
    }

    fn push_decal(&mut self, decal: Decal) {
        if self.decals.len() >= MAX_DECALS {
            self.decals.remove(0);
        }
        self.decals.push(decal);
    }

    fn push_particle(&mut self, particle: Particle) {
        if self.particles.len() >= MAX_PARTICLES {
            self.particles.remove(0);
        }
        self.particles.push(particle);
    }
}

fn is_solid(grid: &Grid, x: f64, y: f64) -> bool {
    if !(0.0..(WIDTH * 40) as f64).contains(&x) || !(0.0..(HEIGHT * 40) as f64).contains(&y) {
        return true;
    }
    let tx = (x / 40.0).floor() as usize;
    let ty = (y / 40.0).floor() as usize;
    let tile = grid.0[ty * WIDTH + tx];
    if tile.phis == 0 || tile.shelf {
        return false;
    }
    let local_y = y - (ty * 40) as f64;
    let top = f64::from(tile.quarter) * 10.0;
    local_y >= top
}

enum TileHit {
    Damaged(usize),
    Destroyed(usize),
    Solid,
}

fn damage_tile_at(grid: &mut Grid, x: f64, y: f64, dmg: f64) -> TileHit {
    if !(0.0..(WIDTH * 40) as f64).contains(&x) || !(0.0..(HEIGHT * 40) as f64).contains(&y) {
        return TileHit::Solid;
    }
    let tx = (x / 40.0).floor() as usize;
    let ty = (y / 40.0).floor() as usize;
    let idx = ty * WIDTH + tx;
    let tile = &mut grid.0[idx];
    if tile.indestructible || tile.hp == 0 {
        return TileHit::Solid;
    }
    let effective = dmg.round().max(0.0) as u32;
    if effective <= tile.threshold {
        return TileHit::Solid;
    }
    tile.hp = tile.hp.saturating_sub(effective);
    if tile.hp == 0 {
        tile.phis = 0;
        tile.front = None;
        tile.sprites = [0, 0];
        tile.shelf = false;
        tile.slope = 0;
        tile.quarter = 0;
        TileHit::Destroyed(idx)
    } else {
        TileHit::Damaged(idx)
    }
}

fn find_floor_y(grid: &Grid, x: f64, start_y: f64) -> Option<f64> {
    if !(40.0..((WIDTH - 1) * 40) as f64).contains(&x) {
        return None;
    }
    // Check that body space around start_y is clear and scan downward for solid ground.
    let mut y = start_y.clamp(80.0, ((HEIGHT - 2) * 40) as f64);
    if is_solid(grid, x, y - 35.0) {
        return None;
    }
    while y < ((HEIGHT - 1) * 40) as f64 {
        if is_solid(grid, x, y) {
            let floor_y = (y / 40.0).floor() * 40.0;
            if !is_solid(grid, x, floor_y - 20.0) && !is_solid(grid, x, floor_y - 60.0) {
                return Some(floor_y);
            }
            return None;
        }
        y += 8.0;
    }
    None
}

#[derive(Clone, Copy, Debug, Default)]
pub struct WeaponPose {
    pub player_x: f64,
    pub player_y: f64,
    pub player_height: f64,
    pub facing_left: bool,
    pub equipped: bool,
    pub has_weapon_tex: bool,
    pub has_raider_tex: bool,
}

impl CombatState {
    pub fn clear(&mut self) {
        self.enemies.clear();
        self.bullets.clear();
        self.fx.clear();
        self.particles.clear();
        self.decals.clear();
        self.dmg_nums.clear();
        self.cooldown = 0;
        self.kick_cooldown = 0;
        self.kills = 0;
    }

    /// Pack live entities into the GPU `COMBAT_OFFSET` layout.
    pub fn pack(&self, room: Coord, show_crosshair: bool, pose: WeaponPose) -> Vec<u32> {
        let mut out = vec![0u32; COMBAT_SIZE];
        let mut cursor = 0usize;

        let enemies: Vec<&Enemy> = self
            .enemies
            .iter()
            .filter(|e| e.room == room)
            .take(MAX_ENEMIES)
            .collect();
        out[cursor] = enemies.len() as u32;
        cursor += 1;
        for i in 0..MAX_ENEMIES {
            if let Some(e) = enemies.get(i) {
                let hp_ratio = (e.hp / e.max_hp.max(1.0)).clamp(0.0, 1.0) as f32;
                let mut flags = u32::from(e.hit_flash.min(7));
                if e.dir < 0.0 {
                    flags |= 1 << 4;
                }
                if e.dead {
                    flags |= 1 << 5;
                }
                flags |= (u32::from(e.anim_row) & 0x0f) << 8;
                flags |= ((e.anim_frame.floor().max(0.0) as u32) & 0xff) << 16;
                out[cursor] = (e.x as f32).to_bits();
                out[cursor + 1] = (e.y as f32).to_bits();
                out[cursor + 2] = (ENEMY_W as f32).to_bits();
                out[cursor + 3] = (ENEMY_H as f32).to_bits();
                out[cursor + 4] = hp_ratio.to_bits();
                out[cursor + 5] = flags;
            }
            cursor += 6;
        }

        let bullets: Vec<&Bullet> = self
            .bullets
            .iter()
            .filter(|b| b.room == room)
            .take(MAX_BULLETS)
            .collect();
        out[cursor] = bullets.len() as u32;
        cursor += 1;
        for i in 0..MAX_BULLETS {
            if let Some(b) = bullets.get(i) {
                let life = (f32::from(b.life) / f32::from(b.max_life.max(1))).clamp(0.0, 1.0);
                out[cursor] = (b.x as f32).to_bits();
                out[cursor + 1] = (b.y as f32).to_bits();
                out[cursor + 2] = (b.prev_x as f32).to_bits();
                out[cursor + 3] = (b.prev_y as f32).to_bits();
                out[cursor + 4] = life.to_bits();
            }
            cursor += 5;
        }

        let fx: Vec<&FlashFx> = self
            .fx
            .iter()
            .filter(|f| f.room == room)
            .take(MAX_FX)
            .collect();
        out[cursor] = fx.len() as u32;
        cursor += 1;
        for i in 0..MAX_FX {
            if let Some(f) = fx.get(i) {
                let alpha = (f32::from(f.life) / f32::from(f.max_life.max(1))).clamp(0.0, 1.0);
                let packed = f32::from(f.kind.min(3)) * 2.0 + alpha;
                out[cursor] = (f.x as f32).to_bits();
                out[cursor + 1] = (f.y as f32).to_bits();
                out[cursor + 2] = (f.radius as f32).to_bits();
                out[cursor + 3] = packed.to_bits();
            }
            cursor += 4;
        }

        if show_crosshair && let Some(aim) = self.aim_world {
            out[cursor] = (aim.x as f32).to_bits();
            out[cursor + 1] = (aim.y as f32).to_bits();
            out[cursor + 2] = 1.0f32.to_bits();
            out[cursor + 3] = (f32::from(self.cooldown) / f32::from(FIRE_COOLDOWN)).to_bits();
        }
        cursor += 4;

        // Weapon sprite & dynamic muzzle light block (offset 8170 in `data`).
        let pivot_x = pose.player_x;
        let pivot_y = pose.player_y - pose.player_height * 0.66;
        let (aim_angle, aim_left) = if let Some(aim) = self.aim_world {
            let dx = aim.x - pivot_x;
            let dy = aim.y - pivot_y;
            (dy.atan2(dx) as f32, dx < 0.0)
        } else if pose.facing_left {
            (std::f32::consts::PI, true)
        } else {
            (0.0, false)
        };
        let (cos_a, sin_a) = (aim_angle.cos() as f64, aim_angle.sin() as f64);
        let mount_x = (pivot_x + cos_a * 24.0) as f32;
        let mount_y = (pivot_y + sin_a * 16.0) as f32;
        let cd_ratio = (f32::from(self.cooldown) / f32::from(FIRE_COOLDOWN)).clamp(0.0, 1.0);
        let recoil = cd_ratio * cd_ratio;

        let mut muzzle_x = mount_x + aim_angle.cos() * 18.0;
        let mut muzzle_y = mount_y + aim_angle.sin() * 18.0;
        let mut muzzle_flash = 0.0f32;
        for f in &self.fx {
            if f.room == room && f.kind == 0 {
                let a = (f32::from(f.life) / f32::from(f.max_life.max(1))).clamp(0.0, 1.0);
                if a > muzzle_flash {
                    muzzle_flash = a;
                    muzzle_x = f.x as f32;
                    muzzle_y = f.y as f32;
                }
            }
        }

        let mut w_flags = 0u32;
        if pose.equipped {
            w_flags |= 1;
        }
        if pose.has_weapon_tex {
            w_flags |= 1 << 1;
        }
        if pose.has_raider_tex {
            w_flags |= 1 << 2;
        }
        if aim_left {
            w_flags |= 1 << 3;
        }

        out[cursor] = mount_x.to_bits();
        out[cursor + 1] = mount_y.to_bits();
        out[cursor + 2] = aim_angle.to_bits();
        out[cursor + 3] = recoil.to_bits();
        out[cursor + 4] = muzzle_x.to_bits();
        out[cursor + 5] = muzzle_y.to_bits();
        out[cursor + 6] = muzzle_flash.to_bits();
        out[cursor + 7] = w_flags;
        cursor += 8;

        // Physical particles (brass shells, blood droplets, wall chips) at offset 8210.
        let particles: Vec<&Particle> = self
            .particles
            .iter()
            .filter(|pt| pt.room == room)
            .take(MAX_PARTICLES)
            .collect();
        out[cursor] = particles.len() as u32;
        cursor += 1;
        for i in 0..MAX_PARTICLES {
            if let Some(pt) = particles.get(i) {
                let fade = (f32::from(pt.life) / 30.0).clamp(0.0, 1.0);
                out[cursor] = (pt.x as f32).to_bits();
                out[cursor + 1] = (pt.y as f32).to_bits();
                out[cursor + 2] = pt.angle.to_bits();
                out[cursor + 3] = fade.to_bits();
                out[cursor + 4] = u32::from(pt.kind);
            }
            cursor += 5;
        }

        // Persistent room decals (bullet holes, blood splatters/pools) at offset 8451.
        let decals: Vec<&Decal> = self
            .decals
            .iter()
            .filter(|d| d.room == room)
            .take(MAX_DECALS)
            .collect();
        out[cursor] = decals.len() as u32;
        cursor += 1;
        for i in 0..MAX_DECALS {
            if let Some(d) = decals.get(i) {
                let packed = u32::from(d.kind) | (u32::from(d.seed) << 8);
                out[cursor] = (d.x as f32).to_bits();
                out[cursor + 1] = (d.y as f32).to_bits();
                out[cursor + 2] = d.radius.to_bits();
                out[cursor + 3] = packed;
            }
            cursor += 4;
        }

        // Floating damage numbers at offset 8644.
        let nums: Vec<&DamageNumber> = self
            .dmg_nums
            .iter()
            .filter(|n| n.room == room)
            .take(MAX_DMG_NUMS)
            .collect();
        out[cursor] = nums.len() as u32;
        cursor += 1;
        for i in 0..MAX_DMG_NUMS {
            if let Some(n) = nums.get(i) {
                let alpha = (f32::from(n.life) / f32::from(n.max_life.max(1))).clamp(0.0, 1.0);
                let packed = (n.amount & 0xffff) | (u32::from(n.is_kill) << 16);
                out[cursor] = (n.x as f32).to_bits();
                out[cursor + 1] = (n.y as f32).to_bits();
                out[cursor + 2] = alpha.to_bits();
                out[cursor + 3] = packed;
            }
            cursor += 4;
        }
        debug_assert_eq!(cursor, COMBAT_SIZE);
        out
    }
}

impl GameSession {
    /// Spawn a live raider on solid ground facing the player (used in the Armory scenario).
    pub fn spawn_raider(&mut self, room: Coord, near_x: f64, near_y: f64) -> Result<()> {
        let grid = &self.land[&room].grid;
        let mut spawn = None;
        for offset in [-260.0, -320.0, -200.0, -380.0, -150.0, 220.0, -450.0] {
            let candidate_x = near_x + offset;
            if let Some(floor_y) = find_floor_y(grid, candidate_x, near_y - 40.0) {
                spawn = Some((candidate_x, floor_y));
                break;
            }
        }
        let (x, y) = spawn.unwrap_or((near_x - 220.0, near_y));
        let mut patrol_min = x;
        let mut patrol_max = x;
        for step in 1..=6 {
            let lx = x - f64::from(step) * 20.0;
            if !is_solid(grid, lx, y - 35.0) && is_solid(grid, lx, y + 6.0) {
                patrol_min = lx;
            } else {
                break;
            }
        }
        for step in 1..=6 {
            let rx = x + f64::from(step) * 20.0;
            if !is_solid(grid, rx, y - 35.0) && is_solid(grid, rx, y + 6.0) {
                patrol_max = rx;
            } else {
                break;
            }
        }

        let rt = &self.logic.rt;
        let unit = rt.instance("Unit");
        let max_hp = 50.0;
        for (k, v) in [
            ("id", "raider".into()),
            ("hp", max_hp.into()),
            ("maxhp", max_hp.into()),
            ("X", x.into()),
            ("Y", y.into()),
            ("scX", ENEMY_W.into()),
            ("scY", ENEMY_H.into()),
            ("fraction", 1.into()),
            ("sost", 0.into()),
            ("vulner", rt.array(vec![1.into(); 16])),
            ("resists", rt.array(vec![0.into(); 16])),
            ("effects", rt.array(vec![])),
        ] {
            rt.set(unit.clone(), k, v)?;
        }
        let display_name = rt
            .call(rt.class("Res"), "txt", vec!["u".into(), "raider".into()])
            .map(|v| rt.text(v))
            .ok()
            .filter(|s| !s.is_empty() && s != "undefined" && s != "null")
            .unwrap_or_else(|| "Raider".into());

        self.combat.enemies.push(Enemy {
            id: "raider".into(),
            display_name,
            room,
            x,
            y,
            hp: max_hp,
            max_hp,
            patrol_min,
            patrol_max,
            dir: if near_x >= x { 1.0 } else { -1.0 },
            hit_flash: 0,
            dead: false,
            anim_row: 0,
            anim_frame: 0.0,
            rt_unit: Some(unit),
        });
        Ok(())
    }

    pub fn equipped_weapon_id(&self) -> Option<String> {
        let rt = &self.logic.rt;
        let gun = rt.get(self.logic.player.clone(), "currentWeapon").ok()?;
        if !rt.truth(gun.clone()) {
            return None;
        }
        let id = rt.text(rt.get(gun, "id").ok()?);
        (!id.is_empty() && id != "undefined" && id != "null").then_some(id)
    }

    pub fn equipped_weapon_title(&self) -> Option<String> {
        let rt = &self.logic.rt;
        let gun = rt.get(self.logic.player.clone(), "currentWeapon").ok()?;
        if !rt.truth(gun.clone()) {
            return None;
        }
        let id = rt.text(rt.get(gun.clone(), "id").ok()?);
        let hold = rt.num(rt.get(gun.clone(), "hold").ok()?) as u32;
        let holder = rt.num(rt.get(gun, "holder").ok()?) as u32;
        let loc_name = rt
            .call(rt.class("Res"), "txt", vec!["w".into(), id.clone().into()])
            .map(|v| rt.text(v))
            .ok()
            .filter(|s| !s.is_empty() && s != "undefined" && s != "null")
            .unwrap_or(id);
        Some(format!("{loc_name} · {hold}/{holder}"))
    }

    /// Fire the currently equipped weapon toward `self.combat.aim_world` (or facing direction).
    pub fn fire(&mut self) -> Result<bool> {
        if self.combat.cooldown > 0 {
            return Ok(false);
        }
        let rt = &self.logic.rt;
        let gun = rt.get(self.logic.player.clone(), "currentWeapon")?;
        if !rt.truth(gun.clone()) {
            return Ok(false);
        }
        let hold = rt.num(rt.get(gun.clone(), "hold")?);
        if hold < 1.0 {
            return Ok(false);
        }
        let weapon_id = rt.text(rt.get(gun.clone(), "id")?);
        let mut dmg = rt.num(rt.get(gun.clone(), "damage")?);
        if dmg <= 0.0 || dmg.is_nan() {
            dmg = rt
                .call(
                    rt.class("Weapon"),
                    "create",
                    vec![self.logic.player.clone(), weapon_id.into(), 0.into()],
                )
                .and_then(|w| Ok(rt.num(rt.get(w, "damage")?)))
                .ok()
                .filter(|&d| d > 0.0 && !d.is_nan())
                .unwrap_or(14.0);
            let _ = rt.set(gun.clone(), "damage", dmg.into());
        }
        // Deduct 1 round from the live Runtime weapon and refresh GUI/inventory panel.
        rt.set(gun, "hold", (hold - 1.0).max(0.0).into())?;
        let _ = rt.call(self.logic.gui.clone(), "setWeapon", vec![]);
        let _ = self.refresh_panel_current();

        let p = self.world.sample(1.0);
        let pivot_y = p.y - self.world.height() * 0.66;
        let aim = self.combat.aim_world.unwrap_or(Point {
            x: p.x + 200.0,
            y: pivot_y,
        });
        let dx = aim.x - p.x;
        let dy = aim.y - pivot_y;
        let len = (dx * dx + dy * dy).sqrt().max(1e-3);
        let (nx, ny) = (dx / len, dy / len);
        let muzzle_x = p.x + nx * 46.0;
        let muzzle_y = pivot_y + ny * 38.0;

        self.combat.bullets.push(Bullet {
            room: self.room,
            x: muzzle_x,
            y: muzzle_y,
            prev_x: muzzle_x,
            prev_y: muzzle_y,
            vx: nx * BULLET_SPEED,
            vy: ny * BULLET_SPEED,
            damage: dmg,
            life: BULLET_LIFE,
            max_life: BULLET_LIFE,
        });
        self.combat.fx.push(FlashFx {
            room: self.room,
            x: muzzle_x,
            y: muzzle_y,
            vx: 0.0,
            vy: 0.0,
            radius: 22.0,
            life: 4,
            max_life: 4,
            kind: 0,
        });
        self.combat.fx.push(FlashFx {
            room: self.room,
            x: muzzle_x + nx * 4.0,
            y: muzzle_y + ny * 4.0,
            vx: nx * 1.4,
            vy: ny * 0.6 - 0.9,
            radius: 16.0,
            life: 14,
            max_life: 14,
            kind: 3,
        });
        // Eject a spinning brass shell casing (mirrors Weapon.as emitShell).
        let eject_dir = if nx >= 0.0 { -1.0 } else { 1.0 };
        let r1 = self.combat.next_rand() - 0.5;
        let r2 = self.combat.next_rand() - 0.5;
        let breech_x = p.x + nx * 18.0;
        let breech_y = pivot_y + ny * 12.0 - 4.0;
        self.combat.push_particle(Particle {
            room: self.room,
            x: breech_x,
            y: breech_y,
            vx: eject_dir * (2.8 + r1 * 1.8),
            vy: -5.8 + r2 * 1.8,
            angle: (r1 * std::f64::consts::PI) as f32,
            spin: (eject_dir * (0.34 + r2.abs() * 0.25)) as f32,
            life: 240,
            kind: 0,
        });
        self.combat.cooldown = FIRE_COOLDOWN;
        Ok(true)
    }

    /// Melee hoof attack (`F`) or back-hoof kick (`Shift+F`, mirrors `WKick.as`:
    /// back kick flips strike direction, doubles damage, increases knockback and tile break).
    pub fn kick(&mut self, facing_left: bool, back_kick: bool) -> Result<bool> {
        if self.combat.kick_cooldown > 0 {
            return Ok(false);
        }
        let room = self.room;
        if !self.land.contains_key(&room) {
            return Ok(false);
        }
        let p = self.world.sample(1.0);
        let base_dir = if facing_left { -1.0 } else { 1.0 };
        let strike_dir = if back_kick { -base_dir } else { base_dir };
        let reach = if back_kick { 74.0 } else { 62.0 };
        let dmg = if back_kick { 24.0 } else { 12.0 };
        let knock = strike_dir * if back_kick { 42.0 } else { 26.0 };
        let sx = p.x + strike_dir * reach * 0.72;
        let sy = p.y - self.world.height() * 0.48;

        // Visual shockwave burst at hoof strike point.
        self.combat.fx.push(FlashFx {
            room,
            x: sx,
            y: sy,
            vx: strike_dir * 1.4,
            vy: -0.2,
            radius: if back_kick { 28.0 } else { 20.0 },
            life: if back_kick { 9 } else { 7 },
            max_life: if back_kick { 9 } else { 7 },
            kind: 2,
        });

        // Damage destructible tile directly ahead of hoof.
        let mut broke_tile = false;
        if let Some(r) = self.land.get_mut(&room) {
            let hit = damage_tile_at(&mut r.grid, p.x + strike_dir * reach, sy, dmg);
            match hit {
                TileHit::Damaged(idx) => {
                    self.modified_tiles.insert((room, idx));
                }
                TileHit::Destroyed(idx) => {
                    self.modified_tiles.insert((room, idx));
                    broke_tile = true;
                }
                TileHit::Solid => {}
            }
        }
        if broke_tile {
            self.room_dirty = true;
        }

        // Hit enemies within melee strike range.
        let mut hit_fx = Vec::new();
        let grid_x_ok = |gx: f64, gy: f64| !is_solid(&self.land[&room].grid, gx, gy);
        let mut enemy_updates: Vec<(usize, f64, f64, f64, bool)> = Vec::new();
        for (idx, e) in self.combat.enemies.iter().enumerate() {
            if e.dead || e.room != room {
                continue;
            }
            let dx = e.x - p.x;
            let same_side = dx * strike_dir >= -12.0;
            if same_side && dx.abs() <= reach + ENEMY_W * 0.5 && (e.y - p.y).abs() <= 68.0 {
                let mut next_hp = (e.hp - dmg).max(0.0);
                if let Some(unit) = &e.rt_unit
                    && self
                        .logic
                        .rt
                        .call(unit.clone(), "damage", vec![dmg.into(), 0.into(), V::Null])
                        .is_ok()
                    && let Ok(hp) = self.logic.rt.get(unit.clone(), "hp")
                {
                    next_hp = self.logic.rt.num(hp).max(0.0);
                }
                let next_x = (e.x + knock).clamp(e.patrol_min, e.patrol_max);
                let safe_x = if grid_x_ok(next_x, e.y - 35.0) {
                    next_x
                } else {
                    e.x
                };
                enemy_updates.push((idx, next_hp, safe_x, e.y - 38.0, next_hp <= 0.0));
            }
        }
        for (idx, next_hp, safe_x, hy, killed) in enemy_updates {
            let e = &mut self.combat.enemies[idx];
            let dealt = (e.hp - next_hp).max(dmg).round() as u32;
            e.hp = next_hp;
            e.x = safe_x;
            e.hit_flash = 7;
            if killed && !e.dead {
                e.dead = true;
                e.anim_row = 4;
                e.anim_frame = 0.0;
                self.combat.kills += 1;
            }
            hit_fx.push((safe_x, hy, dealt, killed));
        }
        for (hx, hy, dealt, killed) in hit_fx {
            if self.combat.dmg_nums.len() >= MAX_DMG_NUMS {
                self.combat.dmg_nums.remove(0);
            }
            self.combat.dmg_nums.push(DamageNumber {
                room,
                x: hx,
                y: hy - 18.0,
                vx: strike_dir * 0.45,
                vy: -2.6,
                amount: dealt,
                is_kill: killed,
                life: 36,
                max_life: 36,
            });
            self.combat.fx.push(FlashFx {
                room,
                x: hx,
                y: hy,
                vx: strike_dir * 0.8,
                vy: -0.4,
                radius: 26.0,
                life: 8,
                max_life: 8,
                kind: 1,
            });
        }

        self.interact.set_status(
            if back_kick { "KICK" } else { "PUNCH" },
            Some(if back_kick {
                "Пинок задним копытом!".into()
            } else {
                "Удар копытом".into()
            }),
        );
        self.combat.kick_cooldown = if back_kick { 20 } else { 15 };
        Ok(true)
    }

    pub fn tick_combat(&mut self) {
        self.combat.cooldown = self.combat.cooldown.saturating_sub(1);
        self.combat.kick_cooldown = self.combat.kick_cooldown.saturating_sub(1);
        for f in &mut self.combat.fx {
            f.life = f.life.saturating_sub(1);
            f.x += f.vx;
            f.y += f.vy;
            if f.kind == 3 || f.kind == 2 {
                f.radius += 0.9;
                f.vx *= 0.88;
                f.vy *= 0.92;
            }
        }
        self.combat.fx.retain(|f| f.life > 0);
        for n in &mut self.combat.dmg_nums {
            n.life = n.life.saturating_sub(1);
            n.x += n.vx;
            n.y += n.vy;
            n.vy *= 0.94;
        }
        self.combat.dmg_nums.retain(|n| n.life > 0);

        let room = self.room;
        if !self.land.contains_key(&room) {
            return;
        }
        let player_x = self.world.sample(1.0).x;

        // Step physical particles (brass shells, blood droplets, wall chips) & stamp decals on landing.
        let mut new_decals: Vec<Decal> = Vec::new();
        {
            let grid_ro = &self.land[&room].grid;
            for pt in &mut self.combat.particles {
                pt.life = pt.life.saturating_sub(1);
                if pt.room != room {
                    continue;
                }
                let prev_x = pt.x;
                let prev_y = pt.y;
                pt.vy += if pt.kind == 1 { 0.42 } else { 0.50 };
                let nx = pt.x + pt.vx;
                let ny = pt.y + pt.vy;
                if is_solid(grid_ro, nx, ny) {
                    if pt.kind == 1 {
                        // Blood droplet lands and leaves a persistent splatter/pool decal.
                        let is_floor = is_solid(grid_ro, prev_x, ny);
                        let seed = ((pt.x as i32 * 31 + pt.y as i32 * 17) & 0xff) as u8;
                        new_decals.push(Decal {
                            room,
                            x: if is_floor { prev_x } else { nx },
                            y: if is_floor {
                                (ny / 40.0).floor() * 40.0 + 1.5
                            } else {
                                ny
                            },
                            radius: if is_floor { 6.5 } else { 4.2 },
                            kind: if is_floor { 2 } else { 1 },
                            seed,
                        });
                        pt.life = 0;
                        continue;
                    }
                    // Brass shell / stone chip bounces on solid floor/wall.
                    if is_solid(grid_ro, prev_x, ny) {
                        pt.y = if pt.vy > 0.0 {
                            (ny / 40.0).floor() * 40.0 - 1.5
                        } else {
                            prev_y
                        };
                        pt.vy = -pt.vy * 0.42;
                        pt.vx *= 0.70;
                        pt.spin *= 0.62;
                        if pt.vy.abs() < 0.8 {
                            pt.vy = 0.0;
                            pt.spin = 0.0;
                        }
                    } else {
                        pt.vx = -pt.vx * 0.45;
                        pt.x = prev_x;
                    }
                } else {
                    pt.x = nx;
                    pt.y = ny;
                }
                pt.angle += pt.spin;
                if pt.kind == 1 && pt.vy.abs() > 0.1 {
                    pt.angle = pt.vy.atan2(pt.vx) as f32;
                }
            }
        }
        for d in new_decals {
            self.combat.push_decal(d);
        }
        self.combat.particles.retain(|pt| pt.life > 0);

        // Update patrolling enemies and their BlitAnim sheet row/frame.
        for e in &mut self.combat.enemies {
            e.hit_flash = e.hit_flash.saturating_sub(1);
            if e.room != room {
                continue;
            }
            if e.dead {
                // Row 4 = `die` (20 frames, plays once and holds at frame 19).
                e.anim_row = 4;
                if e.anim_frame < 19.0 {
                    e.anim_frame = (e.anim_frame + 0.6).min(19.0);
                }
                continue;
            }
            if (player_x - e.x).abs() < 340.0 {
                e.dir = if player_x >= e.x { 1.0 } else { -1.0 };
                e.anim_row = 0; // `stay`
                e.anim_frame = 0.0;
            } else {
                e.x += e.dir * 1.4;
                if e.x <= e.patrol_min {
                    e.x = e.patrol_min;
                    e.dir = 1.0;
                } else if e.x >= e.patrol_max {
                    e.x = e.patrol_max;
                    e.dir = -1.0;
                }
                // Row 1 = `trot` (17 looping frames from AllData.as:78).
                if e.anim_row != 1 {
                    e.anim_row = 1;
                    e.anim_frame = 0.0;
                } else {
                    e.anim_frame = (e.anim_frame + 0.65) % 17.0;
                }
            }
            if let Some(unit) = &e.rt_unit {
                let _ = self.logic.rt.set(unit.clone(), "X", e.x.into());
                let _ = self.logic.rt.set(unit.clone(), "Y", e.y.into());
            }
        }

        // Advance bullets with 4 substeps for clean hit detection and tile destruction.
        let mut hits: Vec<(usize, f64, f64, f64)> = Vec::new();
        let mut impacts: Vec<(f64, f64, bool)> = Vec::new();
        let mut destroyed_any = false;
        let grid_mut = &mut self.land.get_mut(&room).unwrap().grid;
        for b in &mut self.combat.bullets {
            if b.room != room || b.life == 0 {
                b.life = 0;
                continue;
            }
            b.prev_x = b.x;
            b.prev_y = b.y;
            let mut stopped = false;
            for _ in 0..4 {
                b.x += b.vx * 0.25;
                b.y += b.vy * 0.25;
                if is_solid(grid_mut, b.x, b.y) {
                    let hit = damage_tile_at(grid_mut, b.x, b.y, b.damage);
                    let broke = match hit {
                        TileHit::Damaged(idx) => {
                            self.modified_tiles.insert((room, idx));
                            false
                        }
                        TileHit::Destroyed(idx) => {
                            self.modified_tiles.insert((room, idx));
                            true
                        }
                        TileHit::Solid => false,
                    };
                    if broke {
                        destroyed_any = true;
                    }
                    impacts.push((b.x, b.y, broke));
                    stopped = true;
                    break;
                }
                if let Some(idx) = self.combat.enemies.iter().position(|e| {
                    !e.dead
                        && e.room == room
                        && b.x >= e.x - ENEMY_W * 0.5
                        && b.x <= e.x + ENEMY_W * 0.5
                        && b.y >= e.y - ENEMY_H
                        && b.y <= e.y
                }) {
                    hits.push((idx, b.damage, b.x, b.y));
                    stopped = true;
                    break;
                }
            }
            b.life = if stopped { 0 } else { b.life.saturating_sub(1) };
        }
        if destroyed_any {
            self.room_dirty = true;
        }
        self.combat.bullets.retain(|b| b.life > 0);
        let grid = &self.land.get(&room).unwrap().grid;

        for (x, y, broke) in impacts {
            self.combat.fx.push(FlashFx {
                room,
                x,
                y,
                vx: 0.0,
                vy: -0.45,
                radius: if broke { 24.0 } else { 11.0 },
                life: if broke { 12 } else { 8 },
                max_life: if broke { 12 } else { 8 },
                kind: 2,
            });
            if !broke {
                let seed = ((x as i32 * 53 + y as i32 * 29) & 0xff) as u8;
                let r = self.combat.next_rand();
                self.combat.push_decal(Decal {
                    room,
                    x,
                    y,
                    radius: (4.2 + r * 2.2) as f32,
                    kind: 0,
                    seed,
                });
            }
            let chip_count = if broke { 8 } else { 4 };
            for _ in 0..chip_count {
                let a = (self.combat.next_rand() - 0.5) * std::f64::consts::TAU;
                let spd = 1.6 + self.combat.next_rand() * 3.8;
                let spin = ((self.combat.next_rand() - 0.5) * 0.6) as f32;
                self.combat.push_particle(Particle {
                    room,
                    x,
                    y,
                    vx: a.cos() * spd,
                    vy: -2.0 + a.sin() * spd * 0.65,
                    angle: a as f32,
                    spin,
                    life: 48,
                    kind: 2,
                });
            }
        }

        let mut hit_fx_queue: Vec<(f64, f64, f64, u32, bool)> = Vec::new();
        for (idx, dmg, hx, hy) in hits {
            let e = &mut self.combat.enemies[idx];
            if e.dead {
                continue;
            }
            let before_hp = e.hp;
            if let Some(unit) = &e.rt_unit {
                match self.logic.rt.call(
                    unit.clone(),
                    "damage",
                    vec![dmg.into(), 0.into(), V::Null],
                ) {
                    Ok(_) => {
                        if let Ok(hp) = self.logic.rt.get(unit.clone(), "hp") {
                            e.hp = self.logic.rt.num(hp).max(0.0);
                        } else {
                            e.hp = (e.hp - dmg).max(0.0);
                        }
                    }
                    Err(_) => {
                        e.hp = (e.hp - dmg).max(0.0);
                    }
                }
            } else {
                e.hp = (e.hp - dmg).max(0.0);
            }
            let dealt = (before_hp - e.hp).max(dmg).round().max(1.0) as u32;
            e.hit_flash = 6;
            let knock = if player_x < e.x { 10.0 } else { -10.0 };
            let next_x = (e.x + knock).clamp(e.patrol_min, e.patrol_max);
            if !is_solid(grid, next_x, e.y - 35.0) {
                e.x = next_x;
            }
            let killed = e.hp <= 0.0;
            if killed {
                e.dead = true;
                e.anim_row = 4;
                e.anim_frame = 0.0;
                self.combat.kills += 1;
                eprintln!("[combat] defeated {} ({})", e.display_name, e.id);
            }
            self.combat.fx.push(FlashFx {
                room,
                x: hx,
                y: hy,
                vx: knock * 0.14,
                vy: -0.35,
                radius: 24.0,
                life: 7,
                max_life: 7,
                kind: 1,
            });
            hit_fx_queue.push((hx, hy, knock.signum(), dealt, killed));
        }

        for (hx, hy, dir_sign, dealt, killed) in hit_fx_queue {
            let drift = (self.combat.next_rand() - 0.5) * 1.1;
            if self.combat.dmg_nums.len() >= MAX_DMG_NUMS {
                self.combat.dmg_nums.remove(0);
            }
            self.combat.dmg_nums.push(DamageNumber {
                room,
                x: hx + drift * 10.0,
                y: hy - 22.0,
                vx: drift * 0.55,
                vy: -2.4,
                amount: dealt,
                is_kill: killed,
                life: 36,
                max_life: 36,
            });
            let drops = if killed { 16 } else { 7 };
            for _ in 0..drops {
                let spread = (self.combat.next_rand() - 0.5) * 1.5;
                let spd = 2.0 + self.combat.next_rand() * if killed { 5.2 } else { 3.8 };
                let vx_scale = 0.65 + self.combat.next_rand() * 0.55;
                self.combat.push_particle(Particle {
                    room,
                    x: hx,
                    y: hy,
                    vx: dir_sign * spd * vx_scale,
                    vy: -2.2 + spread * 2.8,
                    angle: 0.0,
                    spin: 0.0,
                    life: 75,
                    kind: 1,
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use remains_import::{Land, Magazine, Materials, Room};
    use remains_sim::World;

    fn test_session() -> GameSession {
        let mut grid = Grid::default();
        for x in 0..WIDTH {
            grid.0[15 * WIDTH + x].phis = 1;
        }
        let mut land = Land::new();
        land.insert(
            (0, 0),
            Room {
                name: "arena".into(),
                grid,
            },
        );
        let mut data = Materials::default();
        data.magazines.insert(
            "r32".into(),
            Magazine {
                ammo: "p32".into(),
                capacity: 5,
                hp: 100.,
                skill: 0,
                level: 1,
                kind: 0,
            },
        );
        data.ammo_mass.insert("p32".into(), 0.2);
        let world = World::at(Point { x: 400., y: 600. });
        let s = GameSession::new(world, (0, 0), land, data).unwrap();
        s.logic.equip_test_weapon("r32", 5).unwrap();
        s
    }

    #[test]
    fn firing_consumes_ammo_and_damages_enemy_via_runtime() {
        let mut s = test_session();
        s.spawn_raider((0, 0), 400., 600.).unwrap();
        assert_eq!(s.combat.enemies.len(), 1);
        let target = &s.combat.enemies[0];
        let initial_hp = target.hp;
        s.combat.aim_world = Some(Point {
            x: target.x,
            y: target.y - 35.0,
        });

        assert!(s.fire().unwrap());
        assert_eq!(s.combat.bullets.len(), 1);
        assert!(s.combat.particles.iter().any(|pt| pt.kind == 0));
        let gun = s
            .logic
            .rt
            .get(s.logic.player.clone(), "currentWeapon")
            .unwrap();
        assert_eq!(s.logic.rt.num(s.logic.rt.get(gun, "hold").unwrap()), 4.0);

        for _ in 0..20 {
            s.tick_combat();
        }
        assert!(s.combat.enemies[0].hp < initial_hp);
        assert_eq!(s.combat.enemies[0].hp, initial_hp - 14.0);
        assert!(s.combat.dmg_nums.iter().any(|n| n.amount == 14));
        assert_eq!(
            s.combat.pack((0, 0), true, WeaponPose::default()).len(),
            COMBAT_SIZE
        );

        // Finish the raider off.
        for _ in 0..4 {
            s.combat.cooldown = 0;
            assert!(s.fire().unwrap());
            for _ in 0..20 {
                s.tick_combat();
            }
        }
        assert!(s.combat.enemies[0].dead);
        assert_eq!(s.combat.kills, 1);
        assert!(!s.fire().unwrap());
    }

    #[test]
    fn destructible_tile_breaks_and_indestructible_holds() {
        let mut s = test_session();
        let grid = &mut s.land.get_mut(&(0, 0)).unwrap().grid;
        // Destructible block at x=12 (480..520), y=14 (560..600)
        let d_idx = 14 * WIDTH + 12;
        grid.0[d_idx].phis = 1;
        grid.0[d_idx].hp = 20;
        grid.0[d_idx].threshold = 5;
        // Indestructible block at x=13
        let i_idx = 14 * WIDTH + 13;
        grid.0[i_idx].phis = 1;
        grid.0[i_idx].hp = 20;
        grid.0[i_idx].indestructible = true;

        // First shot deals 14 damage -> hp becomes 6, still solid
        s.combat.aim_world = Some(Point { x: 500., y: 580. });
        assert!(s.fire().unwrap());
        for _ in 0..10 {
            s.tick_combat();
        }
        assert_eq!(s.land[&(0, 0)].grid.0[d_idx].hp, 6);
        assert_eq!(s.land[&(0, 0)].grid.0[d_idx].phis, 1);
        assert!(!s.room_dirty);

        // Second shot destroys the tile and flags room_dirty
        s.combat.cooldown = 0;
        assert!(s.fire().unwrap());
        for _ in 0..10 {
            s.tick_combat();
        }
        assert_eq!(s.land[&(0, 0)].grid.0[d_idx].hp, 0);
        assert_eq!(s.land[&(0, 0)].grid.0[d_idx].phis, 0);
        assert!(s.take_room_dirty());

        // Indestructible block survives the next bullet
        s.combat.cooldown = 0;
        assert!(s.fire().unwrap());
        for _ in 0..10 {
            s.tick_combat();
        }
        assert_eq!(s.land[&(0, 0)].grid.0[i_idx].hp, 20);
        assert_eq!(s.land[&(0, 0)].grid.0[i_idx].phis, 1);
        assert!(!s.room_dirty);
    }

    #[test]
    fn hoof_punch_and_back_kick_hit_expected_sides() {
        let mut s = test_session();
        // Spawn enemy to the left of player (facing right -> enemy is behind player).
        s.spawn_raider((0, 0), 400., 600.).unwrap();
        let ex = s.combat.enemies[0].x;
        let p_x = s.world.sample(1.0).x;
        let face_enemy_left = ex < p_x;
        s.combat.enemies[0].x = p_x + if face_enemy_left { -48.0 } else { 48.0 };
        s.combat.enemies[0].patrol_min = s.combat.enemies[0].x - 60.0;
        s.combat.enemies[0].patrol_max = s.combat.enemies[0].x + 60.0;
        let initial_hp = s.combat.enemies[0].hp;

        // Front punch facing away misses.
        assert!(s.kick(!face_enemy_left, false).unwrap());
        assert_eq!(s.combat.enemies[0].hp, initial_hp);

        // Back kick facing away strikes behind for 2x damage (24).
        s.combat.kick_cooldown = 0;
        assert!(s.kick(!face_enemy_left, true).unwrap());
        assert_eq!(s.combat.enemies[0].hp, initial_hp - 24.0);
        assert!(s.combat.dmg_nums.iter().any(|n| n.amount == 24));
    }
}
