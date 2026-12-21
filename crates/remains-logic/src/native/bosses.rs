//! Idiomatic, optimized Rust rewrites for `block_15` (bosses, ThunderHead/Turret, and train).

use crate::native::{
    arg, arg_num, arg_opt_str, get_bool, get_num, is_instance, is_nullish, set_prop,
};
use crate::{Result, Runtime, V, V::*, s};

const DIE_SHAKE_DURATION: f64 = 150.0;
const DIE_SHAKE_DIVISOR: f64 = 15.0;
const BOSS_WEAPON_Y_RATIO: f64 = 0.58;
const ULTRA_WEAPON_Y_OFFSET: f64 = 110.0;
const SHIELD_COOLDOWN: f64 = 1000.0;
const THUNDER_HEAD_X1_OFFSET: f64 = 300.0 * 3.0;
const THUNDER_HEAD_WIDTH: f64 = 1370.0 * 3.0;
const THUNDER_HEAD_Y1_OFFSET: f64 = 170.0 * 3.0;
const THUNDER_HEAD_HEIGHT: f64 = 580.0 * 3.0;
const TURRET_HPBAR_Y_OFFSET: f64 = 140.0;

// ---------------------------------------------------------------------------
// Pure typed helpers
// ---------------------------------------------------------------------------

/// Compute a death-shake coordinate offset from remaining `timerDie` and a random sample in `[0, 1)`.
#[inline]
pub(crate) fn die_shake_offset(timer_die: f64, rand01: f64) -> f64 {
    ((rand01 - 0.5) * (DIE_SHAKE_DURATION - timer_die)) / DIE_SHAKE_DIVISOR
}

/// Compute boss weapon vertical anchor from `Y` and height `scY`.
#[inline]
pub(crate) fn boss_weapon_y(y: f64, sc_y: f64) -> f64 {
    y - sc_y * BOSS_WEAPON_Y_RATIO
}

/// Whether a boss should cast its defensive shield given current state and difficulty.
#[inline]
pub(crate) fn should_cast_shield(
    shield_hp: f64,
    shield_timer: f64,
    global_dif: f64,
    hp: f64,
    max_hp: f64,
) -> bool {
    shield_hp <= 0.0
        && shield_timer <= 0.0
        && (global_dif == 4.0 || (global_dif == 3.0 && hp < max_hp / 2.0))
}

/// Compute updated horizontal velocity `dx` when a boss jumps from solid ground.
#[inline]
pub(crate) fn boss_jump_dx(dx: f64, reverse_dir: bool, storona: f64, accel: f64) -> f64 {
    if reverse_dir {
        dx * 0.8
    } else {
        dx + (storona * accel) * 2.0
    }
}

/// Compute raider `aiJump` cooldown from a random sample in `[0, 1)`.
#[inline]
pub(crate) fn raider_ai_jump(rand01: f64) -> f64 {
    (30.0 + rand01 * 50.0).floor()
}

/// Select the grounded animation label for `UnitBossRaider`.
#[inline]
pub(crate) fn raider_ground_anim(dx: f64, is_running: bool) -> &'static str {
    if dx < 1.0 && dx > -1.0 {
        "stay"
    } else if is_running {
        "run"
    } else {
        "trot"
    }
}

/// Compute clamped jump body frame for `UnitBossRaider` using AS3 `Math.round` (`floor(x + 0.5)`).
#[inline]
pub(crate) fn raider_jump_frame(dy: f64) -> f64 {
    (16.0 + dy + 0.5).floor().clamp(1.0, 32.0)
}

/// Compute `(X1, X2, Y1, Y2)` arena bounds for `UnitThunderHead`.
#[inline]
pub(crate) fn thunder_head_bounds(x: f64, y: f64, sc_x: f64, sc_y: f64) -> (f64, f64, f64, f64) {
    let x1 = (x - sc_x / 2.0) + THUNDER_HEAD_X1_OFFSET;
    let x2 = x1 + THUNDER_HEAD_WIDTH;
    let y1 = (y - sc_y / 2.0) + THUNDER_HEAD_Y1_OFFSET;
    let y2 = y1 + THUNDER_HEAD_HEIGHT;
    (x1, x2, y1, y2)
}

/// Return `(kol_emit, max_emit, hp_mult)` for `UnitThunderHead.setLevel` on difficulties 3 and 4.
#[inline]
pub(crate) fn thunder_head_dif_config(dif: f64) -> Option<(f64, f64, f64)> {
    if dif == 3.0 {
        Some((3.0, 18.0, 1.1))
    } else if dif == 4.0 {
        Some((1.0, 21.0, 1.2))
    } else {
        None
    }
}

/// Compute next `t_doptest` cooldown for `UnitThunderHead.dopTest` from a random sample in `[0, 1)`.
#[inline]
pub(crate) fn thunder_head_doptest_cooldown(rand01: f64) -> f64 {
    (rand01 * 30.0 + 10.0).floor()
}

/// Compute `(redMultiplier, greenOffset, blueOffset)` for `UnitThunderHead.vzdrzhne`.
#[inline]
pub(crate) fn thunder_head_die_transform(intensity: f64) -> (f64, f64, f64) {
    let clamped = if intensity > 10.0 {
        10.0 - intensity / 10.0
    } else {
        intensity
    };
    (
        1.0 + clamped / 15.0,
        1.0 + clamped / 10.0,
        1.0 + clamped / 5.0,
    )
}

/// Return the HP multiplier for `UnitThunderTurret.setLevel` on difficulties 3 and 4.
#[inline]
pub(crate) fn thunder_turret_hp_mult(dif: f64) -> Option<f64> {
    if dif == 3.0 {
        Some(1.5)
    } else if dif == 4.0 {
        Some(2.0)
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// Shared runtime helpers
// ---------------------------------------------------------------------------

#[inline]
fn get_global_dif(c: &Runtime) -> Result<f64> {
    let world = c.get(c.class("World"), "w")?;
    let game = c.get(world, "game")?;
    get_num(c, &game, "globalDif")
}

#[inline]
fn apply_boss_command(c: &Runtime, me: &V, cmd: Option<&str>) -> Result<()> {
    match cmd {
        Some("off") => {
            set_prop(c, me, "walk", N(0.0))?;
            set_prop(c, me, "controlOn", B(false))?;
        }
        Some("on") => {
            set_prop(c, me, "controlOn", B(true))?;
        }
        _ => {}
    }
    Ok(())
}

fn set_boss_vis_pos(c: &Runtime, me: &V, apply_scale_x: bool) -> Result<()> {
    let vis = c.get(me.clone(), "vis")?;
    if !c.truth(vis.clone()) {
        return Ok(());
    }
    if c.equal(c.get(me.clone(), "sost")?, N(2.0)) {
        let x = get_num(c, me, "X")?;
        let rand_x = c.random();
        let timer_die = get_num(c, me, "timerDie")?;
        set_prop(c, &vis, "x", N(x + die_shake_offset(timer_die, rand_x)))?;
        let y = get_num(c, me, "Y")?;
        let rand_y = c.random();
        set_prop(c, &vis, "y", N(y + die_shake_offset(timer_die, rand_y)))?;
    } else {
        let x = c.get(me.clone(), "X")?;
        set_prop(c, &vis, "x", x)?;
        let y = c.get(me.clone(), "Y")?;
        set_prop(c, &vis, "y", y)?;
    }
    if apply_scale_x {
        let storona = c.get(me.clone(), "storona")?;
        set_prop(c, &vis, "scaleX", storona)?;
    }
    Ok(())
}

#[inline]
fn set_boss_weapon_pos(c: &Runtime, me: &V) -> Result<()> {
    let x = c.get(me.clone(), "X")?;
    set_prop(c, me, "weaponX", x)?;
    let y = get_num(c, me, "Y")?;
    let sc_y = get_num(c, me, "scY")?;
    set_prop(c, me, "weaponY", N(boss_weapon_y(y, sc_y)))
}

fn try_boss_cast_shield(c: &Runtime, me: &V) -> Result<()> {
    let shield_hp = get_num(c, me, "shithp")?;
    if shield_hp.is_nan() || shield_hp > 0.0 {
        return Ok(());
    }
    let shield_timer = get_num(c, me, "t_shit")?;
    if shield_timer.is_nan() || shield_timer > 0.0 {
        return Ok(());
    }
    let dif = get_global_dif(c)?;
    let (hp, max_hp) = if dif == 3.0 {
        (get_num(c, me, "hp")?, get_num(c, me, "maxhp")?)
    } else {
        (0.0, 0.0)
    };
    if should_cast_shield(shield_hp, shield_timer, dif, hp, max_hp) {
        let shield_max = c.get(me.clone(), "shitMaxHp")?;
        set_prop(c, me, "shithp", shield_max)?;
        set_prop(c, me, "t_shit", N(SHIELD_COOLDOWN))?;
    }
    Ok(())
}

fn apply_boss_jump_dx(c: &Runtime, me: &V) -> Result<()> {
    let reverse_dir = c.equal(c.get(me.clone(), "aiNapr")?, N(-1.0));
    let dx = get_num(c, me, "dx")?;
    let (storona, accel) = if reverse_dir {
        (0.0, 0.0)
    } else {
        (get_num(c, me, "storona")?, get_num(c, me, "accel")?)
    };
    set_prop(
        c,
        me,
        "dx",
        N(boss_jump_dx(dx, reverse_dir, storona, accel)),
    )
}

#[inline]
fn tele_filter_vis(c: &Runtime, tele_obj: &V) -> Result<Option<V>> {
    if is_instance(c, tele_obj, "UnitPlayer") {
        return Ok(None);
    }
    let vis = c.get(tele_obj.clone(), "vis")?;
    Ok(c.truth(vis.clone()).then_some(vis))
}

#[inline]
fn scale_hp_from_current(c: &Runtime, me: &V, mult: f64) -> Result<()> {
    let scaled = get_num(c, me, "hp")? * mult;
    let coerced = c.set(me.clone(), "maxhp", N(scaled))?;
    set_prop(c, me, "hp", coerced)
}

#[inline]
fn refill_hp(c: &Runtime, me: &V) -> Result<()> {
    let max_hp = c.get(me.clone(), "maxhp")?;
    set_prop(c, me, "hp", max_hp)
}

// ---------------------------------------------------------------------------
// UnitBossAlicorn
// ---------------------------------------------------------------------------

// @as3 ported fe.unit.UnitBossAlicorn.setVisPos | Position boss visual with death shake and facing scale.
pub(crate) fn unit_boss_alicorn_set_vis_pos(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    set_boss_vis_pos(c, &me, true)?;
    Ok(U)
}

// @as3 ported fe.unit.UnitBossAlicorn.upTeleObj | Pick up a target object with telekinesis and apply filter.
pub(crate) fn unit_boss_alicorn_up_tele_obj(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let target = arg(args, 0);
    if is_nullish(&target) {
        return Ok(U);
    }
    let tele_obj = c.set(me.clone(), "teleObj", target)?;
    if let Some(vis) = tele_filter_vis(c, &tele_obj)? {
        let filter = c.get(me.clone(), "teleFilter")?;
        set_prop(c, &vis, "filters", c.array(vec![filter]))?;
    }
    let fraction = c.get(me.clone(), "fraction")?;
    set_prop(c, &tele_obj, "fracLevit", fraction)?;
    let levit = if is_instance(c, &tele_obj, "UnitPlayer") {
        let world = c.get(c.class("World"), "w")?;
        let pers = c.get(world, "pers")?;
        c.get(pers, "teleEnemy")?
    } else {
        N(2.0)
    };
    set_prop(c, &tele_obj, "levit", levit)?;
    Ok(U)
}

// @as3 ported fe.unit.UnitBossAlicorn.dropTeleObj | Release the currently levitated telekinesis target.
pub(crate) fn unit_boss_alicorn_drop_tele_obj(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let tele_obj = c.get(me.clone(), "teleObj")?;
    if c.truth(tele_obj.clone()) {
        if let Some(vis) = tele_filter_vis(c, &tele_obj)? {
            set_prop(c, &vis, "filters", c.array(vec![]))?;
        }
        set_prop(c, &tele_obj, "levit", N(0.0))?;
        set_prop(c, &me, "teleObj", Null)?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitBossAlicorn.command | Handle scripted on/off control commands.
pub(crate) fn unit_boss_alicorn_command(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let cmd = arg_opt_str(c, args, 0);
    apply_boss_command(c, &me, cmd.as_deref())?;
    Ok(U)
}

// ---------------------------------------------------------------------------
// UnitBossDron
// ---------------------------------------------------------------------------

// @as3 ported fe.unit.UnitBossDron.setVisPos | Position drone boss visual with death shake.
pub(crate) fn unit_boss_dron_set_vis_pos(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    set_boss_vis_pos(c, &me, false)?;
    Ok(U)
}

// @as3 ported fe.unit.UnitBossDron.castShit | Activate drone shield when off cooldown on hard difficulties.
pub(crate) fn unit_boss_dron_cast_shit(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    try_boss_cast_shield(c, &me)?;
    Ok(U)
}

// @as3 ported fe.unit.UnitBossDron.command | Handle scripted on/off control commands.
pub(crate) fn unit_boss_dron_command(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let cmd = arg_opt_str(c, args, 0);
    apply_boss_command(c, &me, cmd.as_deref())?;
    Ok(U)
}

// ---------------------------------------------------------------------------
// UnitBossEncl
// ---------------------------------------------------------------------------

// @as3 ported fe.unit.UnitBossEncl.setWeaponPos | Position Enclave boss weapon anchor relative to body.
pub(crate) fn unit_boss_encl_set_weapon_pos(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    set_boss_weapon_pos(c, &me)?;
    Ok(U)
}

// @as3 ported fe.unit.UnitBossEncl.command | Handle scripted on/off control commands.
pub(crate) fn unit_boss_encl_command(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let cmd = arg_opt_str(c, args, 0);
    apply_boss_command(c, &me, cmd.as_deref())?;
    Ok(U)
}

// ---------------------------------------------------------------------------
// UnitBossNecr
// ---------------------------------------------------------------------------

// @as3 ported fe.unit.UnitBossNecr.setWeaponPos | Position Necr boss weapon anchor relative to body.
pub(crate) fn unit_boss_necr_set_weapon_pos(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    set_boss_weapon_pos(c, &me)?;
    Ok(U)
}

// @as3 ported fe.unit.UnitBossNecr.jump | Apply vertical and horizontal jump velocity when grounded.
pub(crate) fn unit_boss_necr_jump(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let mult = arg_num(c, args, 0, 1.0);
    if get_bool(c, &me, "stay")? {
        let jump_dy = get_num(c, &me, "jumpdy")?;
        set_prop(c, &me, "dy", N(-jump_dy * mult))?;
        apply_boss_jump_dx(c, &me)?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitBossNecr.setVis | Update Necr blend mode and filters for shadow or phase 2.
pub(crate) fn unit_boss_necr_set_vis(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let vis = c.get(me.clone(), "vis")?;
    set_prop(c, &vis, "blendMode", s("normal"))?;
    let filters = if get_bool(c, &me, "isShadow")? {
        c.array(vec![c.get(me.clone(), "shadowFilter")?])
    } else if c.equal(c.get(me.clone(), "phase")?, N(2.0)) {
        set_prop(c, &vis, "blendMode", s("screen"))?;
        c.array(vec![c.get(me.clone(), "ghostFilter")?])
    } else {
        c.array(vec![])
    };
    set_prop(c, &vis, "filters", filters)?;
    Ok(U)
}

// @as3 ported fe.unit.UnitBossNecr.command | Handle scripted on/off control commands.
pub(crate) fn unit_boss_necr_command(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let cmd = arg_opt_str(c, args, 0);
    apply_boss_command(c, &me, cmd.as_deref())?;
    Ok(U)
}

// ---------------------------------------------------------------------------
// UnitBossRaider
// ---------------------------------------------------------------------------

// @as3 ported fe.unit.UnitBossRaider.animate | Transition Raider boss animation label and jump body frame.
pub(crate) fn unit_boss_raider_animate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let next_state = if c.equal(c.get(me.clone(), "sost")?, N(3.0)) {
        "die"
    } else {
        let ai_state = c.get(me.clone(), "aiState")?;
        if c.equal(ai_state.clone(), N(4.0)) || c.equal(ai_state.clone(), N(6.0)) {
            "bac"
        } else if get_bool(c, &me, "stay")? {
            let dx = get_num(c, &me, "dx")?;
            raider_ground_anim(dx, c.equal(ai_state, N(1.0)))
        } else {
            "jump"
        }
    };
    let cur_state = c.get(me.clone(), "animState")?;
    if !c.equal(cur_state, s(next_state)) {
        let osn = c.get(c.get(me.clone(), "vis")?, "osn")?;
        c.call(osn.clone(), "gotoAndStop", vec![s(next_state)])?;
        set_prop(c, &me, "animState", s(next_state))?;
        if next_state == "jump" {
            let frame = raider_jump_frame(get_num(c, &me, "dy")?);
            let body = c.get(osn, "body")?;
            c.call(body, "gotoAndStop", vec![N(frame)])?;
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitBossRaider.setWeaponPos | Position Raider boss weapon anchor relative to body.
pub(crate) fn unit_boss_raider_set_weapon_pos(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    set_boss_weapon_pos(c, &me)?;
    Ok(U)
}

// @as3 ported fe.unit.UnitBossRaider.jump | Roll next aiJump delay and apply jump velocity if grounded or climbing.
pub(crate) fn unit_boss_raider_jump(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let mult = arg_num(c, args, 0, 1.0);
    set_prop(c, &me, "aiJump", N(raider_ai_jump(c.random())))?;
    let staying = get_bool(c, &me, "stay")?;
    if staying || get_bool(c, &me, "isLaz")? {
        let jump_dy = get_num(c, &me, "jumpdy")?;
        set_prop(c, &me, "dy", N(-jump_dy * mult))?;
        set_prop(c, &me, "isLaz", N(0.0))?;
    }
    if staying {
        apply_boss_jump_dx(c, &me)?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitBossRaider.command | Handle scripted on/off control commands.
pub(crate) fn unit_boss_raider_command(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let cmd = arg_opt_str(c, args, 0);
    apply_boss_command(c, &me, cmd.as_deref())?;
    Ok(U)
}

// ---------------------------------------------------------------------------
// UnitBossUltra
// ---------------------------------------------------------------------------

// @as3 ported fe.unit.UnitBossUltra.setVisPos | Position Ultra boss visual with death shake and facing scale.
pub(crate) fn unit_boss_ultra_set_vis_pos(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    set_boss_vis_pos(c, &me, true)?;
    Ok(U)
}

// @as3 ported fe.unit.UnitBossUltra.setWeaponPos | Position Ultra boss weapon anchor relative to visual.
pub(crate) fn unit_boss_ultra_set_weapon_pos(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let vis = c.get(me.clone(), "vis")?;
    let vis_x = c.get(vis.clone(), "x")?;
    set_prop(c, &me, "weaponX", vis_x)?;
    let vis_y = get_num(c, &vis, "y")?;
    set_prop(c, &me, "weaponY", N(vis_y - ULTRA_WEAPON_Y_OFFSET))?;
    Ok(U)
}

// @as3 ported fe.unit.UnitBossUltra.castShit | Activate Ultra boss shield when off cooldown on hard difficulties.
pub(crate) fn unit_boss_ultra_cast_shit(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    try_boss_cast_shield(c, &me)?;
    Ok(U)
}

// @as3 ported fe.unit.UnitBossUltra.command | Handle scripted on/off control commands.
pub(crate) fn unit_boss_ultra_command(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let cmd = arg_opt_str(c, args, 0);
    apply_boss_command(c, &me, cmd.as_deref())?;
    Ok(U)
}

// ---------------------------------------------------------------------------
// UnitThunderHead
// ---------------------------------------------------------------------------

// @as3 ported fe.unit.UnitThunderHead.dieTurret | Increase reloadDiv by 0.1 when a turret dies.
pub(crate) fn unit_thunder_head_die_turret(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let next = get_num(c, &me, "reloadDiv")? + 0.1;
    set_prop(c, &me, "reloadDiv", N(next))?;
    Ok(U)
}

// @as3 ported fe.unit.UnitThunderHead.setVisPos | Copy ThunderHead world coordinates to visual if present.
pub(crate) fn unit_thunder_head_set_vis_pos(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let vis = c.get(me.clone(), "vis")?;
    if c.truth(vis.clone()) {
        let x = c.get(me.clone(), "X")?;
        set_prop(c, &vis, "x", x)?;
        let y = c.get(me.clone(), "Y")?;
        set_prop(c, &vis, "y", y)?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitThunderHead.run | Compute arena bounds X1, X2, Y1, Y2 from position and size.
pub(crate) fn unit_thunder_head_run(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let x = get_num(c, &me, "X")?;
    let sc_x = get_num(c, &me, "scX")?;
    let y = get_num(c, &me, "Y")?;
    let sc_y = get_num(c, &me, "scY")?;
    let (x1, x2, y1, y2) = thunder_head_bounds(x, y, sc_x, sc_y);
    set_prop(c, &me, "X1", N(x1))?;
    set_prop(c, &me, "X2", N(x2))?;
    set_prop(c, &me, "Y1", N(y1))?;
    set_prop(c, &me, "Y2", N(y2))?;
    Ok(U)
}

// @as3 ported fe.unit.UnitThunderHead.setLevel | Adjust emitter limits and HP for difficulties 3 and 4.
pub(crate) fn unit_thunder_head_set_level(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if let Some((kol_emit, max_emit, hp_mult)) = thunder_head_dif_config(get_global_dif(c)?) {
        set_prop(c, &me, "kol_emit", N(kol_emit))?;
        set_prop(c, &me, "max_emit", N(max_emit))?;
        scale_hp_from_current(c, &me, hp_mult)?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitThunderHead.dopTest | Accept bullet if targeted or when doptest cooldown expires.
pub(crate) fn unit_thunder_head_dop_test(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let bullet = arg(args, 0);
    if c.equal(c.get(bullet, "targetObj")?, me.clone()) {
        return Ok(B(true));
    }
    let next_timer = get_num(c, &me, "t_doptest")? - 1.0;
    let stored = c.num(c.set(me.clone(), "t_doptest", N(next_timer))?);
    if stored > 0.0 {
        return Ok(B(false));
    }
    set_prop(
        c,
        &me,
        "t_doptest",
        N(thunder_head_doptest_cooldown(c.random())),
    )?;
    Ok(B(true))
}

// @as3 ported fe.unit.UnitThunderHead.makeNoise | No-op noise hook for ThunderHead.
pub(crate) fn unit_thunder_head_make_noise(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(U)
}

// @as3 ported fe.unit.UnitThunderHead.command | Handle scripted on, off, and vsos commands.
pub(crate) fn unit_thunder_head_command(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let cmd = arg_opt_str(c, args, 0);
    apply_boss_command(c, &me, cmd.as_deref())?;
    if cmd.as_deref() == Some("vsos") {
        set_prop(c, &me, "vsosOn", B(true))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitThunderHead.vzdrzhne | Update dieTransform color flash and apply to visual.
pub(crate) fn unit_thunder_head_vzdrzhne(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let intensity = arg_num(c, args, 0, 0.0);
    let (red_mult, green_off, blue_off) = thunder_head_die_transform(intensity);
    let die_transform = c.get(me.clone(), "dieTransform")?;
    set_prop(c, &die_transform, "redMultiplier", N(red_mult))?;
    set_prop(c, &die_transform, "greenOffset", N(green_off))?;
    set_prop(c, &die_transform, "blueOffset", N(blue_off))?;
    let transform = c.get(c.get(me.clone(), "vis")?, "transform")?;
    set_prop(c, &transform, "colorTransform", die_transform)?;
    Ok(U)
}

// ---------------------------------------------------------------------------
// UnitThunderTurret
// ---------------------------------------------------------------------------

// @as3 ported fe.unit.UnitThunderTurret.mega | Enable turret shield pole, invulnerability, and 10x HP.
pub(crate) fn unit_thunder_turret_mega(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let pole = c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "pole")?;
    set_prop(c, &pole, "visible", B(true))?;
    set_prop(c, &me, "invulner", B(true))?;
    let scaled = get_num(c, &me, "maxhp")? * 10.0;
    let new_max = c.set(me.clone(), "maxhp", N(scaled))?;
    set_prop(c, &me, "hp", new_max)?;
    Ok(U)
}

// @as3 ported fe.unit.UnitThunderTurret.setLevel | Scale turret HP for difficulties 3 and 4.
pub(crate) fn unit_thunder_turret_set_level(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if let Some(hp_mult) = thunder_turret_hp_mult(get_global_dif(c)?) {
        scale_hp_from_current(c, &me, hp_mult)?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitThunderTurret.animate | No-op animation hook (reads sost for parity).
pub(crate) fn unit_thunder_turret_animate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let _ = c.get(me, "sost")?;
    Ok(U)
}

// @as3 ported fe.unit.UnitThunderTurret.setVisPos | Position turret visual and current weapon visual.
pub(crate) fn unit_thunder_turret_set_vis_pos(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let vis = c.get(me.clone(), "vis")?;
    if c.truth(vis.clone()) {
        let x = c.get(me.clone(), "X")?;
        let y = c.get(me.clone(), "Y")?;
        set_prop(c, &vis, "x", x.clone())?;
        set_prop(c, &vis, "y", y.clone())?;
        let weapon_vis = c.get(c.get(me.clone(), "currentWeapon")?, "vis")?;
        set_prop(c, &weapon_vis, "x", x)?;
        let weapon_y = c.num(y) - get_num(c, &me, "scY")? / 2.0;
        set_prop(c, &weapon_vis, "y", N(weapon_y))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitThunderTurret.makeNoise | No-op noise hook for ThunderTurret.
pub(crate) fn unit_thunder_turret_make_noise(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(U)
}

// @as3 ported fe.unit.UnitThunderTurret.setHpbarPos | Position turret HP bar and sync zoom scale.
pub(crate) fn unit_thunder_turret_set_hpbar_pos(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let hpbar = c.get(me.clone(), "hpbar")?;
    let y = get_num(c, &me, "Y")?;
    set_prop(c, &hpbar, "y", N(y - TURRET_HPBAR_Y_OFFSET))?;
    let x = c.get(me.clone(), "X")?;
    set_prop(c, &hpbar, "x", x)?;
    let loc = c.get(me.clone(), "loc")?;
    if c.truth(loc.clone()) {
        let zoom = c.get(loc, "zoom")?;
        if !c.equal(zoom.clone(), N(1.0)) {
            let scale_y = c.set(hpbar.clone(), "scaleY", zoom)?;
            set_prop(c, &hpbar, "scaleX", scale_y)?;
        }
    }
    Ok(U)
}

// ---------------------------------------------------------------------------
// UnitTrain
// ---------------------------------------------------------------------------

// @as3 ported fe.unit.UnitTrain.control | Keep train HP topped up to maxhp.
pub(crate) fn unit_train_control(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    refill_hp(c, &me)?;
    Ok(U)
}

// @as3 ported fe.unit.UnitTrain.die | Prevent train death by refilling HP to maxhp.
pub(crate) fn unit_train_die(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    refill_hp(c, &me)?;
    Ok(U)
}

// @as3 ported fe.unit.UnitTrain.visDetails | Hide train HP bar if present.
pub(crate) fn unit_train_vis_details(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let hpbar = c.get(me.clone(), "hpbar")?;
    if c.truth(hpbar.clone()) {
        set_prop(c, &hpbar, "visible", B(false))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitTrain.setLevel | No-op level setter for train.
pub(crate) fn unit_train_set_level(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(U)
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Flow;
    use crate::native::test_util::{
        assert_same_prop, assert_same_result, call_legacy, snapshot_props,
    };

    fn test_host(c: &Runtime, obj: V, name: &str, args: &[V]) -> Result<V> {
        if name == "gotoAndStop" {
            let count = c.num(c.get(obj.clone(), "gotoCalls")?) + 1.0;
            let frame = args.first().cloned().unwrap_or(U);
            c.set(obj.clone(), "gotoCalls", N(count))?;
            c.set(obj, "lastFrame", frame)?;
            return Ok(U);
        }
        Err(Flow::Unbound(format!("{}.{}", c.class_name(obj), name)))
    }

    fn pair_runtimes(seed: u64) -> (Runtime, Runtime) {
        (Runtime::new(seed, test_host), Runtime::new(seed, test_host))
    }

    fn setup_world(c: &Runtime, global_dif: V, tele_enemy: V) {
        let game = c.object(&[("globalDif", global_dif)]);
        let pers = c.object(&[("teleEnemy", tele_enemy)]);
        let world_inst = c.object(&[("game", game), ("pers", pers)]);
        c.set(c.class("World"), "w", world_inst).unwrap();
    }

    fn assert_close(got: f64, expected: f64, label: &str) {
        if expected.is_nan() {
            assert!(got.is_nan(), "{label}: expected NaN, got {got}");
        } else {
            assert!(
                (got - expected).abs() < 1e-12,
                "{label}: expected {expected}, got {got}"
            );
        }
    }

    #[test]
    fn pure_helpers_behave_as_expected() {
        assert_close(die_shake_offset(0.0, 0.5), 0.0, "shake mid");
        assert_close(die_shake_offset(0.0, 1.0), 5.0, "shake max");
        assert_close(die_shake_offset(150.0, 0.0), 0.0, "shake done");
        assert!(die_shake_offset(f64::NAN, 0.2).is_nan(), "shake nan");

        assert_close(boss_weapon_y(200.0, 100.0), 142.0, "weapon y");

        assert!(should_cast_shield(0.0, 0.0, 4.0, 100.0, 100.0), "dif 4");
        assert!(
            should_cast_shield(-5.0, 0.0, 3.0, 49.0, 100.0),
            "dif 3 low hp"
        );
        assert!(
            !should_cast_shield(0.0, 0.0, 3.0, 50.0, 100.0),
            "dif 3 half hp"
        );
        assert!(!should_cast_shield(0.0, 0.0, 2.0, 1.0, 100.0), "dif 2");
        assert!(
            !should_cast_shield(1.0, 0.0, 4.0, 1.0, 100.0),
            "shield active"
        );
        assert!(
            !should_cast_shield(0.0, 1.0, 4.0, 1.0, 100.0),
            "on cooldown"
        );
        assert!(
            !should_cast_shield(f64::NAN, 0.0, 4.0, 1.0, 100.0),
            "nan shield hp"
        );

        assert_close(boss_jump_dx(10.0, true, 1.0, 5.0), 8.0, "jump reverse");
        assert_close(boss_jump_dx(10.0, false, -1.0, 5.0), 0.0, "jump forward");

        assert_eq!(raider_ai_jump(0.0), 30.0);
        assert_eq!(raider_ai_jump(0.9999), 79.0);

        assert_eq!(raider_ground_anim(0.5, true), "stay");
        assert_eq!(raider_ground_anim(-0.99, false), "stay");
        assert_eq!(raider_ground_anim(1.0, true), "run");
        assert_eq!(raider_ground_anim(-1.0, false), "trot");
        assert_eq!(raider_ground_anim(f64::NAN, true), "run");

        assert_eq!(raider_jump_frame(-50.0), 1.0);
        assert_eq!(raider_jump_frame(50.0), 32.0);
        assert_eq!(raider_jump_frame(-16.5), 1.0);
        assert_eq!(raider_jump_frame(0.5), 17.0);
        assert!(raider_jump_frame(f64::NAN).is_nan());

        assert_eq!(
            thunder_head_bounds(1000.0, 500.0, 200.0, 100.0),
            (1800.0, 5910.0, 960.0, 2700.0)
        );
        assert_eq!(thunder_head_dif_config(2.0), None);
        assert_eq!(thunder_head_dif_config(3.0), Some((3.0, 18.0, 1.1)));
        assert_eq!(thunder_head_dif_config(4.0), Some((1.0, 21.0, 1.2)));

        assert_eq!(thunder_head_doptest_cooldown(0.0), 10.0);
        assert_eq!(thunder_head_doptest_cooldown(0.9999), 39.0);

        let (r, g, b) = thunder_head_die_transform(5.0);
        assert_close(r, 1.0 + 5.0 / 15.0, "die transform r");
        assert_close(g, 1.5, "die transform g");
        assert_close(b, 2.0, "die transform b");
        let (r2, g2, b2) = thunder_head_die_transform(20.0);
        assert_close(r2, 1.0 + 8.0 / 15.0, "die transform clamped r");
        assert_close(g2, 1.8, "die transform clamped g");
        assert_close(b2, 2.6, "die transform clamped b");

        assert_eq!(thunder_turret_hp_mult(1.0), None);
        assert_eq!(thunder_turret_hp_mult(3.0), Some(1.5));
        assert_eq!(thunder_turret_hp_mult(4.0), Some(2.0));
    }

    #[test]
    fn boss_set_vis_pos_variants_match_legacy() {
        type NativeFn = fn(&Runtime, V, &[V]) -> Result<V>;
        let methods: &[(&str, NativeFn)] = &[
            ("UnitBossAlicorn", unit_boss_alicorn_set_vis_pos),
            ("UnitBossDron", unit_boss_dron_set_vis_pos),
            ("UnitBossUltra", unit_boss_ultra_set_vis_pos),
        ];
        for &(class_name, native_fn) in methods {
            for (has_vis, sost, timer_die, label) in [
                (false, N(2.0), N(10.0), "null vis"),
                (true, N(0.0), N(10.0), "idle"),
                (true, N(2.0), N(10.0), "dying shake"),
                (true, N(2.0), N(150.0), "dying end"),
                (true, N(2.0), N(f64::NAN), "dying nan timer"),
                (true, s("2"), N(30.0), "string sost 2"),
            ] {
                let (cn, cl) = pair_runtimes(1337);
                let make_boss = |c: &Runtime| {
                    let vis = if has_vis { c.object(&[]) } else { Null };
                    let b = c.object(&[
                        ("vis", vis.clone()),
                        ("sost", sost.clone()),
                        ("X", N(120.5)),
                        ("Y", N(-44.0)),
                        ("timerDie", timer_die.clone()),
                        ("storona", N(-1.0)),
                    ]);
                    (b, vis)
                };
                let (bn, vn) = make_boss(&cn);
                let (bl, vl) = make_boss(&cl);
                let tag = format!("{class_name}.setVisPos {label}");
                assert_same_result(
                    &native_fn(&cn, bn, &[]),
                    &call_legacy(&cl, class_name, "setVisPos", bl, &[]),
                    &tag,
                );
                assert_eq!(snapshot_props(&cn, &vn), snapshot_props(&cl, &vl), "{tag}");
                assert_eq!(cn.random(), cl.random(), "{tag}: rng sync");
            }
        }
    }

    #[test]
    fn alicorn_tele_obj_methods_match_legacy() {
        for (target_kind, label) in [
            ("null", "null arg"),
            ("undefined", "undefined arg"),
            ("omitted", "omitted arg"),
            ("player", "UnitPlayer target"),
            ("obj_vis", "Obj with vis"),
            ("obj_no_vis", "Obj without vis"),
        ] {
            let (cn, cl) = pair_runtimes(7);
            setup_world(&cn, N(2.0), N(5.0));
            setup_world(&cl, N(2.0), N(5.0));

            let make_scene = |c: &Runtime| {
                let filter = c.object(&[("kind", s("tele"))]);
                let boss = c.object(&[("teleFilter", filter), ("fraction", N(9.0))]);
                let (target, vis) = match target_kind {
                    "null" => (Null, Null),
                    "undefined" => (U, Null),
                    "omitted" => (U, Null),
                    "player" => {
                        let vis = c.object(&[]);
                        let t = c.instance("UnitPlayer");
                        c.set(t.clone(), "vis", vis.clone()).unwrap();
                        (t, vis)
                    }
                    "obj_vis" => {
                        let vis = c.object(&[]);
                        let t = c.object(&[("vis", vis.clone())]);
                        (t, vis)
                    }
                    _ => (c.object(&[("vis", Null)]), Null),
                };
                (boss, target, vis)
            };
            let (bn, tn, vn) = make_scene(&cn);
            let (bl, tl, vl) = make_scene(&cl);
            let an = if target_kind == "omitted" {
                vec![]
            } else {
                vec![tn.clone()]
            };
            let al = if target_kind == "omitted" {
                vec![]
            } else {
                vec![tl.clone()]
            };

            let tag = format!("upTeleObj {label}");
            assert_same_result(
                &unit_boss_alicorn_up_tele_obj(&cn, bn.clone(), &an),
                &call_legacy(&cl, "UnitBossAlicorn", "upTeleObj", bl.clone(), &al),
                &tag,
            );
            if matches!(target_kind, "player" | "obj_vis" | "obj_no_vis") {
                assert_same_prop(&cn, &tn, &cl, &tl, "fracLevit", &tag);
                assert_same_prop(&cn, &tn, &cl, &tl, "levit", &tag);
                let fn_v = cn.get(vn.clone(), "filters").unwrap_or(U);
                let fl_v = cl.get(vl.clone(), "filters").unwrap_or(U);
                assert_eq!(
                    cn.items(fn_v, true).unwrap().len(),
                    cl.items(fl_v, true).unwrap().len(),
                    "{tag}: filters len"
                );
                assert_eq!(
                    cn.get(vn.clone(), "filters").is_ok(),
                    cl.get(vl.clone(), "filters").is_ok(),
                    "{tag}: filters exists"
                );
            }

            let dtag = format!("dropTeleObj {label}");
            assert_same_result(
                &unit_boss_alicorn_drop_tele_obj(&cn, bn.clone(), &[]),
                &call_legacy(&cl, "UnitBossAlicorn", "dropTeleObj", bl.clone(), &[]),
                &dtag,
            );
            if matches!(target_kind, "player" | "obj_vis" | "obj_no_vis") {
                assert_same_prop(&cn, &tn, &cl, &tl, "levit", &dtag);
                assert_same_prop(&cn, &bn, &cl, &bl, "teleObj", &dtag);
                let fn_v = cn.get(vn, "filters").unwrap_or(U);
                let fl_v = cl.get(vl, "filters").unwrap_or(U);
                assert_eq!(
                    cn.items(fn_v, true).unwrap().len(),
                    cl.items(fl_v, true).unwrap().len(),
                    "{dtag}: drop filters len"
                );
            }
        }

        // Calling dropTeleObj when teleObj is null/undefined is a no-op.
        let (cn, cl) = pair_runtimes(1);
        let bn = cn.object(&[("teleObj", Null)]);
        let bl = cl.object(&[("teleObj", Null)]);
        assert_same_result(
            &unit_boss_alicorn_drop_tele_obj(&cn, bn.clone(), &[]),
            &call_legacy(&cl, "UnitBossAlicorn", "dropTeleObj", bl.clone(), &[]),
            "dropTeleObj null",
        );
        assert_eq!(snapshot_props(&cn, &bn), snapshot_props(&cl, &bl));
    }

    #[test]
    fn all_command_methods_match_legacy() {
        type NativeFn = fn(&Runtime, V, &[V]) -> Result<V>;
        let methods: &[(&str, NativeFn)] = &[
            ("UnitBossAlicorn", unit_boss_alicorn_command),
            ("UnitBossDron", unit_boss_dron_command),
            ("UnitBossEncl", unit_boss_encl_command),
            ("UnitBossNecr", unit_boss_necr_command),
            ("UnitBossRaider", unit_boss_raider_command),
            ("UnitBossUltra", unit_boss_ultra_command),
            ("UnitThunderHead", unit_thunder_head_command),
        ];
        for &(class_name, native_fn) in methods {
            for (args, label) in [
                (vec![s("off"), s("extra")], "off"),
                (vec![s("on")], "on"),
                (vec![s("vsos")], "vsos"),
                (vec![s("other")], "other"),
                (vec![Null], "null"),
                (vec![U], "undefined"),
                (vec![], "omitted"),
            ] {
                let (cn, cl) = pair_runtimes(1);
                let bn = cn.object(&[
                    ("walk", N(5.0)),
                    ("controlOn", B(true)),
                    ("vsosOn", B(false)),
                ]);
                let bl = cl.object(&[
                    ("walk", N(5.0)),
                    ("controlOn", B(true)),
                    ("vsosOn", B(false)),
                ]);
                let tag = format!("{class_name}.command {label}");
                assert_same_result(
                    &native_fn(&cn, bn.clone(), &args),
                    &call_legacy(&cl, class_name, "command", bl.clone(), &args),
                    &tag,
                );
                assert_eq!(snapshot_props(&cn, &bn), snapshot_props(&cl, &bl), "{tag}");
            }
        }
    }

    #[test]
    fn cast_shit_variants_match_legacy() {
        type NativeFn = fn(&Runtime, V, &[V]) -> Result<V>;
        let methods: &[(&str, NativeFn)] = &[
            ("UnitBossDron", unit_boss_dron_cast_shit),
            ("UnitBossUltra", unit_boss_ultra_cast_shit),
        ];
        for &(class_name, native_fn) in methods {
            for (shithp, t_shit, dif, hp, label) in [
                (N(10.0), N(0.0), N(4.0), N(10.0), "shield active"),
                (N(0.0), N(5.0), N(4.0), N(10.0), "cooldown active"),
                (N(f64::NAN), N(0.0), N(4.0), N(10.0), "nan shithp"),
                (N(0.0), N(f64::NAN), N(4.0), N(10.0), "nan timer"),
                (N(0.0), N(0.0), N(4.0), N(100.0), "dif 4 casts"),
                (N(0.0), N(0.0), N(3.0), N(49.0), "dif 3 low hp casts"),
                (
                    N(-1.0),
                    N(-2.0),
                    N(3.0),
                    N(50.0),
                    "dif 3 exact half no cast",
                ),
                (N(0.0), N(0.0), N(2.0), N(1.0), "dif 2 no cast"),
                (Null, Null, s("4"), N(100.0), "nulls + string dif 4"),
            ] {
                let (cn, cl) = pair_runtimes(1);
                setup_world(&cn, dif.clone(), N(0.0));
                setup_world(&cl, dif, N(0.0));
                let bn = cn.object(&[
                    ("shithp", shithp.clone()),
                    ("t_shit", t_shit.clone()),
                    ("hp", hp.clone()),
                    ("maxhp", N(100.0)),
                    ("shitMaxHp", N(250.0)),
                ]);
                let bl = cl.object(&[
                    ("shithp", shithp),
                    ("t_shit", t_shit),
                    ("hp", hp),
                    ("maxhp", N(100.0)),
                    ("shitMaxHp", N(250.0)),
                ]);
                let tag = format!("{class_name}.castShit {label}");
                assert_same_result(
                    &native_fn(&cn, bn.clone(), &[]),
                    &call_legacy(&cl, class_name, "castShit", bl.clone(), &[]),
                    &tag,
                );
                assert_eq!(snapshot_props(&cn, &bn), snapshot_props(&cl, &bl), "{tag}");
            }
        }
    }

    #[test]
    fn boss_set_weapon_pos_variants_match_legacy() {
        type NativeFn = fn(&Runtime, V, &[V]) -> Result<V>;
        for &(class_name, native_fn) in &[
            ("UnitBossEncl", unit_boss_encl_set_weapon_pos as NativeFn),
            ("UnitBossNecr", unit_boss_necr_set_weapon_pos as NativeFn),
            (
                "UnitBossRaider",
                unit_boss_raider_set_weapon_pos as NativeFn,
            ),
        ] {
            for args in [vec![], vec![N(3.0)], vec![s("bad")]] {
                let (cn, cl) = pair_runtimes(1);
                let bn = cn.object(&[("X", N(50.0)), ("Y", N(180.0)), ("scY", N(100.0))]);
                let bl = cl.object(&[("X", N(50.0)), ("Y", N(180.0)), ("scY", N(100.0))]);
                assert_same_result(
                    &native_fn(&cn, bn.clone(), &args),
                    &call_legacy(&cl, class_name, "setWeaponPos", bl.clone(), &args),
                    class_name,
                );
                assert_eq!(
                    snapshot_props(&cn, &bn),
                    snapshot_props(&cl, &bl),
                    "{class_name}"
                );
            }
        }

        let (cn, cl) = pair_runtimes(1);
        let vn = cn.object(&[("x", N(33.0)), ("y", N(220.0))]);
        let vl = cl.object(&[("x", N(33.0)), ("y", N(220.0))]);
        let un = cn.object(&[("vis", vn)]);
        let ul = cl.object(&[("vis", vl)]);
        assert_same_result(
            &unit_boss_ultra_set_weapon_pos(&cn, un.clone(), &[N(1.0)]),
            &call_legacy(&cl, "UnitBossUltra", "setWeaponPos", ul.clone(), &[N(1.0)]),
            "UnitBossUltra.setWeaponPos",
        );
        assert_same_prop(&cn, &un, &cl, &ul, "weaponX", "UnitBossUltra.setWeaponPos");
        assert_same_prop(&cn, &un, &cl, &ul, "weaponY", "UnitBossUltra.setWeaponPos");
    }

    #[test]
    fn necr_and_raider_jump_match_legacy() {
        for (stay, is_laz, ai_napr, args, label) in [
            (B(true), N(0.0), N(-1.0), vec![N(1.5)], "stay reverse"),
            (B(true), N(1.0), N(1.0), vec![], "stay default mult forward"),
            (B(false), N(1.0), N(1.0), vec![N(0.5)], "airborne climbing"),
            (B(false), N(0.0), N(-1.0), vec![N(2.0)], "airborne no laz"),
            (Null, Null, Null, vec![N(f64::NAN)], "nulls nan mult"),
        ] {
            let (cn, cl) = pair_runtimes(99);
            let make_boss = |c: &Runtime| {
                c.object(&[
                    ("stay", stay.clone()),
                    ("isLaz", is_laz.clone()),
                    ("aiNapr", ai_napr.clone()),
                    ("jumpdy", N(14.0)),
                    ("dy", N(0.0)),
                    ("dx", N(10.0)),
                    ("storona", N(-1.0)),
                    ("accel", N(2.5)),
                    ("aiJump", N(0.0)),
                ])
            };
            let bn = make_boss(&cn);
            let bl = make_boss(&cl);
            assert_same_result(
                &unit_boss_necr_jump(&cn, bn.clone(), &args),
                &call_legacy(&cl, "UnitBossNecr", "jump", bl.clone(), &args),
                &format!("necr jump {label}"),
            );
            assert_eq!(
                snapshot_props(&cn, &bn),
                snapshot_props(&cl, &bl),
                "necr jump {label}"
            );

            let (cn, cl) = pair_runtimes(99);
            let bn = make_boss(&cn);
            let bl = make_boss(&cl);
            assert_same_result(
                &unit_boss_raider_jump(&cn, bn.clone(), &args),
                &call_legacy(&cl, "UnitBossRaider", "jump", bl.clone(), &args),
                &format!("raider jump {label}"),
            );
            assert_eq!(
                snapshot_props(&cn, &bn),
                snapshot_props(&cl, &bl),
                "raider jump {label}"
            );
            assert_eq!(cn.random(), cl.random(), "raider jump rng {label}");
        }
    }

    #[test]
    fn necr_set_vis_matches_legacy() {
        for (is_shadow, phase, label) in [
            (B(true), N(1.0), "shadow phase 1"),
            (B(true), N(2.0), "shadow overrides phase 2"),
            (B(false), N(2.0), "phase 2 ghost"),
            (B(false), N(1.0), "phase 1 normal"),
            (Null, s("2"), "null shadow string phase 2"),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let make = |c: &Runtime| {
                let vis = c.object(&[]);
                let sf = c.object(&[("kind", s("shadow"))]);
                let gf = c.object(&[("kind", s("ghost"))]);
                let boss = c.object(&[
                    ("vis", vis.clone()),
                    ("isShadow", is_shadow.clone()),
                    ("phase", phase.clone()),
                    ("shadowFilter", sf),
                    ("ghostFilter", gf),
                ]);
                (boss, vis)
            };
            let (bn, vn) = make(&cn);
            let (bl, vl) = make(&cl);
            assert_same_result(
                &unit_boss_necr_set_vis(&cn, bn, &[]),
                &call_legacy(&cl, "UnitBossNecr", "setVis", bl, &[]),
                label,
            );
            assert_same_prop(&cn, &vn, &cl, &vl, "blendMode", label);
            let fn_f = cn.get(vn, "filters").unwrap();
            let fl_f = cl.get(vl, "filters").unwrap();
            assert_eq!(
                cn.items(fn_f, true).unwrap().len(),
                cl.items(fl_f, true).unwrap().len(),
                "{label}: filters length"
            );
        }
    }

    #[test]
    fn raider_animate_matches_legacy() {
        for (sost, ai_state, stay, dx, dy, anim_state, label) in [
            (N(3.0), N(1.0), B(true), N(0.0), N(0.0), s("stay"), "die"),
            (
                N(3.0),
                N(1.0),
                B(true),
                N(0.0),
                N(0.0),
                s("die"),
                "already die",
            ),
            (N(0.0), N(4.0), B(true), N(5.0), N(0.0), s("run"), "bac 4"),
            (N(0.0), N(6.0), B(false), N(5.0), N(0.0), s("run"), "bac 6"),
            (N(0.0), N(1.0), B(true), N(0.2), N(0.0), s("run"), "stay"),
            (N(0.0), N(1.0), B(true), N(2.5), N(0.0), s("stay"), "run"),
            (N(0.0), N(2.0), B(true), N(-2.5), N(0.0), s("stay"), "trot"),
            (
                N(0.0),
                N(1.0),
                B(true),
                N(f64::NAN),
                N(0.0),
                s("stay"),
                "nan dx runs",
            ),
            (
                N(0.0),
                N(1.0),
                B(false),
                N(0.0),
                N(-30.0),
                s("stay"),
                "jump clamp low",
            ),
            (
                N(0.0),
                N(1.0),
                B(false),
                N(0.0),
                N(30.0),
                s("stay"),
                "jump clamp high",
            ),
            (
                N(0.0),
                N(1.0),
                B(false),
                N(0.0),
                N(2.4),
                s("stay"),
                "jump mid",
            ),
            (
                N(0.0),
                N(1.0),
                B(false),
                N(0.0),
                N(f64::NAN),
                s("stay"),
                "jump nan dy",
            ),
            (
                N(0.0),
                N(1.0),
                B(false),
                N(0.0),
                N(2.0),
                s("jump"),
                "already jump",
            ),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let make = |c: &Runtime| {
                let body = c.object(&[("gotoCalls", N(0.0))]);
                let osn = c.object(&[("body", body.clone()), ("gotoCalls", N(0.0))]);
                let vis = c.object(&[("osn", osn.clone())]);
                let boss = c.object(&[
                    ("sost", sost.clone()),
                    ("aiState", ai_state.clone()),
                    ("stay", stay.clone()),
                    ("dx", dx.clone()),
                    ("dy", dy.clone()),
                    ("animState", anim_state.clone()),
                    ("vis", vis),
                ]);
                (boss, osn, body)
            };
            let (bn, on, body_n) = make(&cn);
            let (bl, ol, body_l) = make(&cl);
            assert_same_result(
                &unit_boss_raider_animate(&cn, bn.clone(), &[]),
                &call_legacy(&cl, "UnitBossRaider", "animate", bl.clone(), &[]),
                label,
            );
            assert_same_prop(&cn, &bn, &cl, &bl, "animState", label);
            assert_same_prop(&cn, &on, &cl, &ol, "gotoCalls", label);
            assert_same_prop(&cn, &on, &cl, &ol, "lastFrame", label);
            assert_same_prop(&cn, &body_n, &cl, &body_l, "gotoCalls", label);
            assert_same_prop(&cn, &body_n, &cl, &body_l, "lastFrame", label);
        }
    }

    #[test]
    fn thunder_head_methods_match_legacy() {
        // dieTurret
        let (cn, cl) = pair_runtimes(1);
        let hn = cn.object(&[("reloadDiv", N(1.0))]);
        let hl = cl.object(&[("reloadDiv", N(1.0))]);
        assert_same_result(
            &unit_thunder_head_die_turret(&cn, hn.clone(), &[]),
            &call_legacy(&cl, "UnitThunderHead", "dieTurret", hl.clone(), &[]),
            "dieTurret",
        );
        assert_same_prop(&cn, &hn, &cl, &hl, "reloadDiv", "dieTurret");

        // setVisPos
        for has_vis in [false, true] {
            let (cn, cl) = pair_runtimes(1);
            let vn = if has_vis { cn.object(&[]) } else { Null };
            let vl = if has_vis { cl.object(&[]) } else { Null };
            let hn = cn.object(&[("vis", vn.clone()), ("X", N(10.0)), ("Y", N(20.0))]);
            let hl = cl.object(&[("vis", vl.clone()), ("X", N(10.0)), ("Y", N(20.0))]);
            assert_same_result(
                &unit_thunder_head_set_vis_pos(&cn, hn, &[]),
                &call_legacy(&cl, "UnitThunderHead", "setVisPos", hl, &[]),
                "head setVisPos",
            );
            assert_eq!(snapshot_props(&cn, &vn), snapshot_props(&cl, &vl));
        }

        // run
        let (cn, cl) = pair_runtimes(1);
        let hn = cn.object(&[
            ("X", N(1000.0)),
            ("Y", N(500.0)),
            ("scX", N(200.0)),
            ("scY", N(100.0)),
        ]);
        let hl = cl.object(&[
            ("X", N(1000.0)),
            ("Y", N(500.0)),
            ("scX", N(200.0)),
            ("scY", N(100.0)),
        ]);
        assert_same_result(
            &unit_thunder_head_run(&cn, hn.clone(), &[N(2.0)]),
            &call_legacy(&cl, "UnitThunderHead", "run", hl.clone(), &[N(2.0)]),
            "head run",
        );
        assert_eq!(
            snapshot_props(&cn, &hn),
            snapshot_props(&cl, &hl),
            "head run"
        );

        // setLevel
        for dif in [N(2.0), N(3.0), N(4.0), s("3"), Null] {
            let (cn, cl) = pair_runtimes(1);
            setup_world(&cn, dif.clone(), N(0.0));
            setup_world(&cl, dif, N(0.0));
            let hn = cn.object(&[
                ("hp", N(1000.0)),
                ("maxhp", N(1000.0)),
                ("kol_emit", N(2.0)),
                ("max_emit", N(12.0)),
            ]);
            let hl = cl.object(&[
                ("hp", N(1000.0)),
                ("maxhp", N(1000.0)),
                ("kol_emit", N(2.0)),
                ("max_emit", N(12.0)),
            ]);
            assert_same_result(
                &unit_thunder_head_set_level(&cn, hn.clone(), &[N(5.0)]),
                &call_legacy(&cl, "UnitThunderHead", "setLevel", hl.clone(), &[N(5.0)]),
                "head setLevel",
            );
            assert_eq!(
                snapshot_props(&cn, &hn),
                snapshot_props(&cl, &hl),
                "head setLevel"
            );
        }

        // dopTest (targeted, countdown > 0, countdown hits 0 with RNG, missing bullet error)
        for (same_target, t_doptest, label) in [
            (true, N(5.0), "targeted"),
            (false, N(5.0), "decrement positive"),
            (false, N(1.0), "expires resets rng"),
            (false, N(0.0), "already zero resets rng"),
            (false, N(f64::NAN), "nan timer resets rng"),
        ] {
            let (cn, cl) = pair_runtimes(77);
            let hn = cn.object(&[("t_doptest", t_doptest.clone())]);
            let hl = cl.object(&[("t_doptest", t_doptest)]);
            let bn = cn.object(&[("targetObj", if same_target { hn.clone() } else { Null })]);
            let bl = cl.object(&[("targetObj", if same_target { hl.clone() } else { Null })]);
            assert_same_result(
                &unit_thunder_head_dop_test(&cn, hn.clone(), &[bn]),
                &call_legacy(&cl, "UnitThunderHead", "dopTest", hl.clone(), &[bl]),
                label,
            );
            assert_same_prop(&cn, &hn, &cl, &hl, "t_doptest", label);
            assert_eq!(cn.random(), cl.random(), "dopTest rng {label}");
        }
        let (cn, cl) = pair_runtimes(1);
        let hn = cn.object(&[("t_doptest", N(1.0))]);
        let hl = cl.object(&[("t_doptest", N(1.0))]);
        assert_same_result(
            &unit_thunder_head_dop_test(&cn, hn, &[]),
            &call_legacy(&cl, "UnitThunderHead", "dopTest", hl, &[]),
            "dopTest omitted bullet error",
        );

        // makeNoise
        let (cn, cl) = pair_runtimes(1);
        let hn = cn.object(&[]);
        let hl = cl.object(&[]);
        assert_same_result(
            &unit_thunder_head_make_noise(&cn, hn, &[N(3.0), B(true)]),
            &call_legacy(&cl, "UnitThunderHead", "makeNoise", hl, &[N(3.0), B(true)]),
            "head makeNoise",
        );

        // vzdrzhne
        for args in [
            vec![],
            vec![N(5.0)],
            vec![N(10.0)],
            vec![N(25.0)],
            vec![N(f64::NAN)],
        ] {
            let (cn, cl) = pair_runtimes(1);
            let make = |c: &Runtime| {
                let dt = c.object(&[]);
                let tr = c.object(&[]);
                let vis = c.object(&[("transform", tr.clone())]);
                let head = c.object(&[("dieTransform", dt.clone()), ("vis", vis)]);
                (head, dt, tr)
            };
            let (hn, dtn, trn) = make(&cn);
            let (hl, dtl, trl) = make(&cl);
            assert_same_result(
                &unit_thunder_head_vzdrzhne(&cn, hn, &args),
                &call_legacy(&cl, "UnitThunderHead", "vzdrzhne", hl, &args),
                "vzdrzhne",
            );
            assert_eq!(
                snapshot_props(&cn, &dtn),
                snapshot_props(&cl, &dtl),
                "vzdrzhne dt"
            );
            assert_eq!(
                cn.get(trn.clone(), "colorTransform").unwrap(),
                dtn,
                "vzdrzhne native colorTransform"
            );
            assert_eq!(
                cl.get(trl, "colorTransform").unwrap(),
                dtl,
                "vzdrzhne legacy colorTransform"
            );
        }
    }

    #[test]
    fn thunder_turret_and_train_methods_match_legacy() {
        // mega
        let (cn, cl) = pair_runtimes(1);
        let make_turret = |c: &Runtime| {
            let pole = c.object(&[("visible", B(false))]);
            let osn = c.object(&[("pole", pole.clone())]);
            let vis = c.object(&[("osn", osn)]);
            let t = c.object(&[
                ("vis", vis),
                ("invulner", B(false)),
                ("hp", N(50.0)),
                ("maxhp", N(80.0)),
            ]);
            (t, pole)
        };
        let (tn, pn) = make_turret(&cn);
        let (tl, pl) = make_turret(&cl);
        assert_same_result(
            &unit_thunder_turret_mega(&cn, tn.clone(), &[]),
            &call_legacy(&cl, "UnitThunderTurret", "mega", tl.clone(), &[]),
            "turret mega",
        );
        assert_same_prop(&cn, &pn, &cl, &pl, "visible", "turret mega");
        assert_same_prop(&cn, &tn, &cl, &tl, "invulner", "turret mega");
        assert_same_prop(&cn, &tn, &cl, &tl, "hp", "turret mega");
        assert_same_prop(&cn, &tn, &cl, &tl, "maxhp", "turret mega");

        // setLevel
        for dif in [N(2.0), N(3.0), N(4.0), s("4")] {
            let (cn, cl) = pair_runtimes(1);
            setup_world(&cn, dif.clone(), N(0.0));
            setup_world(&cl, dif, N(0.0));
            let tn = cn.object(&[("hp", N(100.0)), ("maxhp", N(100.0))]);
            let tl = cl.object(&[("hp", N(100.0)), ("maxhp", N(100.0))]);
            assert_same_result(
                &unit_thunder_turret_set_level(&cn, tn.clone(), &[]),
                &call_legacy(&cl, "UnitThunderTurret", "setLevel", tl.clone(), &[]),
                "turret setLevel",
            );
            assert_eq!(snapshot_props(&cn, &tn), snapshot_props(&cl, &tl));
        }

        // animate (including sost > 1 and null receiver error)
        for sost in [N(0.0), N(2.0)] {
            let (cn, cl) = pair_runtimes(1);
            let tn = cn.object(&[("sost", sost.clone())]);
            let tl = cl.object(&[("sost", sost)]);
            assert_same_result(
                &unit_thunder_turret_animate(&cn, tn, &[]),
                &call_legacy(&cl, "UnitThunderTurret", "animate", tl, &[]),
                "turret animate",
            );
        }
        let (cn, cl) = pair_runtimes(1);
        assert_same_result(
            &unit_thunder_turret_animate(&cn, Null, &[]),
            &call_legacy(&cl, "UnitThunderTurret", "animate", Null, &[]),
            "turret animate null receiver",
        );

        // setVisPos
        for has_vis in [false, true] {
            let (cn, cl) = pair_runtimes(1);
            let make = |c: &Runtime| {
                let vis = if has_vis { c.object(&[]) } else { Null };
                let wvis = c.object(&[]);
                let weapon = c.object(&[("vis", wvis.clone())]);
                let t = c.object(&[
                    ("vis", vis.clone()),
                    ("currentWeapon", weapon),
                    ("X", N(40.0)),
                    ("Y", N(100.0)),
                    ("scY", N(60.0)),
                ]);
                (t, vis, wvis)
            };
            let (tn, vn, wvn) = make(&cn);
            let (tl, vl, wvl) = make(&cl);
            assert_same_result(
                &unit_thunder_turret_set_vis_pos(&cn, tn, &[]),
                &call_legacy(&cl, "UnitThunderTurret", "setVisPos", tl, &[]),
                "turret setVisPos",
            );
            assert_eq!(snapshot_props(&cn, &vn), snapshot_props(&cl, &vl));
            assert_eq!(snapshot_props(&cn, &wvn), snapshot_props(&cl, &wvl));
        }

        // makeNoise
        let (cn, cl) = pair_runtimes(1);
        let tn = cn.object(&[]);
        let tl = cl.object(&[]);
        assert_same_result(
            &unit_thunder_turret_make_noise(&cn, tn, &[N(1.0), B(false)]),
            &call_legacy(
                &cl,
                "UnitThunderTurret",
                "makeNoise",
                tl,
                &[N(1.0), B(false)],
            ),
            "turret makeNoise",
        );

        // setHpbarPos
        for (has_loc, zoom, label) in [
            (false, N(1.0), "no loc"),
            (true, N(1.0), "zoom 1"),
            (true, N(1.75), "zoom 1.75"),
            (true, s("1"), "string zoom 1"),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let make = |c: &Runtime| {
                let hpbar = c.object(&[]);
                let loc = if has_loc {
                    c.object(&[("zoom", zoom.clone())])
                } else {
                    Null
                };
                let t = c.object(&[
                    ("hpbar", hpbar.clone()),
                    ("X", N(10.0)),
                    ("Y", N(300.0)),
                    ("loc", loc),
                ]);
                (t, hpbar)
            };
            let (tn, hn) = make(&cn);
            let (tl, hl) = make(&cl);
            assert_same_result(
                &unit_thunder_turret_set_hpbar_pos(&cn, tn, &[]),
                &call_legacy(&cl, "UnitThunderTurret", "setHpbarPos", tl, &[]),
                label,
            );
            assert_eq!(
                snapshot_props(&cn, &hn),
                snapshot_props(&cl, &hl),
                "{label}"
            );
        }

        // UnitTrain: control, die, visDetails, setLevel
        let (cn, cl) = pair_runtimes(1);
        let rn = cn.object(&[("hp", N(10.0)), ("maxhp", N(500.0))]);
        let rl = cl.object(&[("hp", N(10.0)), ("maxhp", N(500.0))]);
        assert_same_result(
            &unit_train_control(&cn, rn.clone(), &[]),
            &call_legacy(&cl, "UnitTrain", "control", rl.clone(), &[]),
            "train control",
        );
        assert_same_prop(&cn, &rn, &cl, &rl, "hp", "train control");

        let (cn, cl) = pair_runtimes(1);
        let rn = cn.object(&[("hp", N(0.0)), ("maxhp", N(500.0))]);
        let rl = cl.object(&[("hp", N(0.0)), ("maxhp", N(500.0))]);
        assert_same_result(
            &unit_train_die(&cn, rn.clone(), &[N(3.0)]),
            &call_legacy(&cl, "UnitTrain", "die", rl.clone(), &[N(3.0)]),
            "train die",
        );
        assert_same_prop(&cn, &rn, &cl, &rl, "hp", "train die");

        for has_hpbar in [false, true] {
            let (cn, cl) = pair_runtimes(1);
            let hn = if has_hpbar {
                cn.object(&[("visible", B(true))])
            } else {
                Null
            };
            let hl = if has_hpbar {
                cl.object(&[("visible", B(true))])
            } else {
                Null
            };
            let rn = cn.object(&[("hpbar", hn.clone())]);
            let rl = cl.object(&[("hpbar", hl.clone())]);
            assert_same_result(
                &unit_train_vis_details(&cn, rn, &[]),
                &call_legacy(&cl, "UnitTrain", "visDetails", rl, &[]),
                "train visDetails",
            );
            assert_eq!(snapshot_props(&cn, &hn), snapshot_props(&cl, &hl));
        }

        let (cn, cl) = pair_runtimes(1);
        let rn = cn.object(&[]);
        let rl = cl.object(&[]);
        assert_same_result(
            &unit_train_set_level(&cn, rn, &[N(4.0)]),
            &call_legacy(&cl, "UnitTrain", "setLevel", rl, &[N(4.0)]),
            "train setLevel",
        );
    }
}
