//! Idiomatic, optimized Rust rewrites for `block_14` (robots, drones, turrets, and mechanisms).

use crate::native::{
    arg, arg_bool, arg_i32, arg_num, get_bool, get_num, is_nullish, set_prop, to_i32,
};
use crate::{Flow, Result, Runtime, V, V::*, s};

const DRONE_TILT_FACTOR: f64 = 1.5;
const VORTEX_TILT_FACTOR: f64 = 2.5;
const DRONE_WEAPON_Y_OFFSET: f64 = 40.0;
const DRONE_TR_OFFSET_THRESHOLD: f64 = 100.0;
const ROLLER_CLOSE_DIST_SQ: f64 = 200.0 * 200.0;
const ROLLER_FAR_DIST_SQ: f64 = 600.0 * 600.0;
const SENTINEL_JUMP_FUEL: f64 = 90.0;
const SCYTHE_MAX_DR: f64 = 30.0;
const TURRET_MAX_OBSERV_DELTA: f64 = 20.0;
const RAD_TO_DEG: f64 = 180.0;

// ---------------------------------------------------------------------------
// Pure typed helpers
// ---------------------------------------------------------------------------

/// Compute clamped `needSkillLvl` in `1..=5` using AS3 `Math.round` (`floor(x + 0.5)`).
#[inline]
pub(crate) fn compute_need_skill_lvl(level: f64, rand01: f64) -> i32 {
    let raw = ((level * 0.25) * (rand01 * 0.7 + 0.3) + 0.5).floor();
    to_i32(raw).clamp(1, 5)
}

/// Visual alpha corresponding to an entity visibility flag.
#[inline]
pub(crate) fn vis_alpha(visible: bool) -> f64 {
    if visible { 1.0 } else { 0.1 }
}

/// Ease flying robot tilt `br` toward `dx * factor`.
#[inline]
pub(crate) fn smooth_drone_tilt(br: f64, dx: f64, factor: f64) -> f64 {
    br + (dx * factor - br) / 4.0
}

/// Compute discharge overlay frame (`1..=4`) for `UnitDron.animate`.
#[inline]
pub(crate) fn drone_dis_frame(rand01: f64) -> f64 {
    (rand01 * 4.0 + 1.0).floor()
}

/// Compute weapon Y anchor for `UnitDron.setWeaponPos`.
#[inline]
pub(crate) fn drone_weapon_y(y: f64, sc_y: f64, tr: f64) -> f64 {
    let base = y - sc_y / 2.0;
    if tr >= DRONE_TR_OFFSET_THRESHOLD {
        base + DRONE_WEAPON_Y_OFFSET
    } else {
        base
    }
}

/// Apply incremental thruster impulse to vertical velocity `dy`.
#[inline]
pub(crate) fn thrust_jump_dy(dy: f64, jump_dy: f64, scale: f64) -> f64 {
    dy - (jump_dy * scale) / 4.0
}

/// Select the alive animation label for `UnitRobobrain` for a non-nullish `aiState`.
#[inline]
pub(crate) fn robobrain_alive_anim(ai_state: f64) -> &'static str {
    if ai_state == 0.0 || ai_state == 4.0 {
        "stay"
    } else {
        "walk"
    }
}

/// Compute `(ax1, ax2, ay1, ay2)` bounds for point-based ridge/laser triggers.
#[inline]
pub(crate) fn point_trigger_bounds(x: f64, y: f64) -> (f64, f64, f64, f64) {
    (x - 5.0, x + 5.0, y - 30.0, y - 20.0)
}

/// Whether two half-open intervals `[a1, a2]` and `[b1, b2]` are strictly separated (or touching).
#[inline]
pub(crate) fn interval_separated(a1: f64, a2: f64, b1: f64, b2: f64) -> bool {
    b1 >= a2 || b2 <= a1
}

/// Compute observation gain for `UnitTurret.setLevel` from `delta` and random sample in `[0, 1)`.
#[inline]
pub(crate) fn turret_observ_gain(delta: f64, rand01: f64) -> f64 {
    delta.min(TURRET_MAX_OBSERV_DELTA) * (0.8 + rand01 * 0.4)
}

/// Compute levitating fixed-turret jitter rotation in `[-3, 3)`.
#[inline]
pub(crate) fn turret_jitter_rot(rand01: f64) -> f64 {
    rand01 * 6.0 - 3.0
}

/// Convert radians to degrees matching AS3 `(rad * 180.0) / Math.PI`.
#[inline]
pub(crate) fn radians_to_degrees(rad: f64) -> f64 {
    (rad * RAD_TO_DEG) / std::f64::consts::PI
}

/// Return the upward weapon Y offset for a numeric `turrettip`, if recognized.
#[inline]
pub(crate) fn turret_weapon_y_offset(tip: f64) -> Option<f64> {
    if tip == 0.0 || tip == 4.0 {
        Some(12.0)
    } else if tip == 1.0 {
        Some(60.0)
    } else if tip == 2.0 || tip == 5.0 {
        Some(20.0)
    } else if tip == 3.0 {
        Some(55.0)
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// Shared runtime helpers
// ---------------------------------------------------------------------------

#[inline]
fn add_level(c: &Runtime, me: &V, delta: i32) -> Result<V> {
    let old = c.get(me.clone(), "level")?;
    let next = c.bin("+", old, N(f64::from(delta)));
    c.set(me.clone(), "level", next.clone())?;
    Ok(next)
}

#[inline]
fn scale_prop(c: &Runtime, obj: &V, key: &str, factor: f64) -> Result<()> {
    let next = get_num(c, obj, key)? * factor;
    set_prop(c, obj, key, N(next))
}

#[inline]
fn update_inter_skill_level(c: &Runtime, me: &V, args: &[V]) -> Result<f64> {
    let delta = arg_i32(c, args, 0, 0);
    let level = c.num(add_level(c, me, delta)?);
    let need_skill = compute_need_skill_lvl(level, c.random());
    let inter = c.get(me.clone(), "inter")?;
    set_prop(c, &inter, "needSkillLvl", N(f64::from(need_skill)))?;
    Ok(level)
}

#[inline]
fn set_vis_props(c: &Runtime, vis: &V, visible: bool) -> Result<()> {
    set_prop(c, vis, "visible", B(visible))?;
    set_prop(c, vis, "alpha", N(vis_alpha(visible)))
}

#[inline]
fn copy_vis_pos(c: &Runtime, vis: &V, me: &V) -> Result<()> {
    set_prop(c, vis, "x", c.get(me.clone(), "X")?)?;
    set_prop(c, vis, "y", c.get(me.clone(), "Y")?)
}

#[inline]
fn grounded_jump(c: &Runtime, me: &V, args: &[V]) -> Result<V> {
    let scale = arg_num(c, args, 0, 1.0);
    if get_bool(c, me, "stay")? {
        let jump_dy = get_num(c, me, "jumpdy")?;
        set_prop(c, me, "dy", N((-jump_dy) * scale))?;
    }
    Ok(U)
}

#[inline]
fn fuel_jump(c: &Runtime, me: &V, args: &[V], fixed_reset: Option<f64>) -> Result<V> {
    let scale = arg_num(c, args, 0, 1.0);
    if get_bool(c, me, "stay")? {
        let reset = match fixed_reset {
            Some(v) => N(v),
            None => c.get(me.clone(), "jump_m")?,
        };
        set_prop(c, me, "jump_n", reset)?;
    } else {
        let next_fuel = get_num(c, me, "jump_n")? - 1.0;
        set_prop(c, me, "jump_n", N(next_fuel))?;
    }
    let dy = get_num(c, me, "dy")?;
    let jump_dy = get_num(c, me, "jumpdy")?;
    if dy > -jump_dy && get_num(c, me, "jump_n")? > 0.0 {
        set_prop(c, me, "dy", N(thrust_jump_dy(dy, jump_dy, scale)))?;
    }
    Ok(U)
}

#[inline]
fn set_weapon_pos_offset(c: &Runtime, me: &V, y_offset: f64) -> Result<V> {
    set_prop(c, me, "weaponX", c.get(me.clone(), "X")?)?;
    let weapon_y = get_num(c, me, "Y")? - y_offset;
    set_prop(c, me, "weaponY", N(weapon_y))?;
    Ok(U)
}

#[inline]
fn update_tilt_anim(c: &Runtime, me: &V, factor: f64) -> Result<V> {
    let br = get_num(c, me, "br")?;
    let dx = get_num(c, me, "dx")?;
    let next_br = smooth_drone_tilt(br, dx, factor);
    set_prop(c, me, "br", N(next_br))?;
    let vis = c.get(me.clone(), "vis")?;
    let osn = c.get(vis.clone(), "osn")?;
    let storona = get_num(c, me, "storona")?;
    set_prop(c, &osn, "rotation", N(next_br * storona))?;
    Ok(vis)
}

#[inline]
fn goto_frame_if_needed(c: &Runtime, mc: &V, target_frame: f64) -> Result<()> {
    if !c.equal(c.get(mc.clone(), "currentFrame")?, N(target_frame)) {
        c.call(mc.clone(), "gotoAndStop", vec![N(target_frame)])?;
    }
    Ok(())
}

#[inline]
fn set_anim_state(c: &Runtime, me: &V, label: &str) -> Result<()> {
    if !c.equal(c.get(me.clone(), "animState")?, s(label)) {
        let osn = c.get(c.get(me.clone(), "vis")?, "osn")?;
        c.call(osn, "gotoAndStop", vec![s(label)])?;
        set_prop(c, me, "animState", s(label))?;
    }
    Ok(())
}

#[inline]
fn fade_in_alpha(c: &Runtime, obj: &V, step: f64) -> Result<()> {
    let alpha = get_num(c, obj, "alpha")?;
    if alpha < 1.0 {
        set_prop(c, obj, "alpha", N(alpha + step))?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Dispatch adapters (39 methods)
// ---------------------------------------------------------------------------

// @as3 ported fe.unit.UnitAIRobot.jump | Apply grounded vertical jump velocity scaled by argument.
pub(crate) fn unit_ai_robot_jump(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    grounded_jump(c, &me, args)
}

// @as3 ported fe.unit.UnitDamager.setLevel | Increment damager level, pick skill requirement, and scale weapon damage.
pub(crate) fn unit_damager_set_level(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let level = update_inter_skill_level(c, &me, args)?;
    let weapon = c.get(me.clone(), "currentWeapon")?;
    if c.truth(weapon.clone()) {
        let mult = 1.0 + level * 0.05;
        scale_prop(c, &weapon, "damage", mult)?;
        scale_prop(c, &weapon, "damageExpl", mult)?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitDamager.setVis | Update damager and current weapon visibility and alpha.
pub(crate) fn unit_damager_set_vis(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let visible = arg_bool(c, args, 0, false);
    set_prop(c, &me, "isVis", B(visible))?;
    let vis = c.get(me.clone(), "vis")?;
    set_vis_props(c, &vis, visible)?;
    let weapon = c.get(me.clone(), "currentWeapon")?;
    if c.truth(weapon.clone()) {
        let weapon_vis = c.get(weapon, "vis")?;
        set_vis_props(c, &weapon_vis, visible)?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitDamager.setCel | No-op target setter override for UnitDamager.
pub(crate) fn unit_damager_set_cel(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(U)
}

// @as3 ported fe.unit.UnitDestr.setLevel | No-op level setter override for destructible units.
pub(crate) fn unit_destr_set_level(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(U)
}

// @as3 ported fe.unit.UnitDron.animate | Smooth drone body tilt and animate periodic electric discharge effect.
pub(crate) fn unit_dron_animate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let vis = update_tilt_anim(c, &me, DRONE_TILT_FACTOR)?;
    if get_bool(c, &me, "celUnit")? && (get_num(c, &me, "aiTCh")? % 15.0) == 1.0 {
        let dis = c.get(vis.clone(), "dis")?;
        set_prop(c, &dis, "visible", B(true))?;
        set_prop(c, &dis, "alpha", N(1.0))?;
        set_prop(c, &dis, "rotation", N(c.random() * 360.0))?;
        let frame = drone_dis_frame(c.random());
        c.call(dis, "gotoAndStop", vec![N(frame)])?;
    }
    let dis = c.get(vis, "dis")?;
    let alpha = get_num(c, &dis, "alpha")?;
    if alpha > 0.1 {
        set_prop(c, &dis, "alpha", N(alpha - 0.2))?;
    } else {
        set_prop(c, &dis, "visible", B(false))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitDron.setWeaponPos | Position drone weapon anchor at center with lowered offset when tr >= 100.
pub(crate) fn unit_dron_set_weapon_pos(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    set_prop(c, &me, "weaponX", c.get(me.clone(), "X")?)?;
    let y = get_num(c, &me, "Y")?;
    let sc_y = get_num(c, &me, "scY")?;
    let tr = get_num(c, &me, "tr")?;
    set_prop(c, &me, "weaponY", N(drone_weapon_y(y, sc_y, tr)))?;
    Ok(U)
}

// @as3 ported fe.unit.UnitEqd.setWeaponPos | Position UnitEqd weapon anchor 40px above unit Y.
pub(crate) fn unit_eqd_set_weapon_pos(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    set_weapon_pos_offset(c, &me, 40.0)
}

// @as3 ported fe.unit.UnitGutsy.setWeaponPos | Resolve frame-specific weapon offset and rotation from wPos lookup table.
pub(crate) fn unit_gutsy_set_weapon_pos(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let w_pos = c.get(me.clone(), "wPos")?;
    let anims = c.get(me.clone(), "anims")?;
    let anim_state = c.text(c.get(me.clone(), "animState")?);
    let anim = c.get(anims, &anim_state)?;
    let anim_id = c.text(c.get(anim.clone(), "id")?);
    let frames = c.get(w_pos, &anim_id)?;
    let frame_idx = c.text(N(get_num(c, &anim, "f")?.floor()));
    let pos = c.get(frames, &frame_idx)?;

    let x = get_num(c, &me, "X")?;
    let pos_x = get_num(c, &pos, "x")?;
    let vis_bmp = c.get(me.clone(), "visBmp")?;
    let vis_bmp_x = get_num(c, &vis_bmp, "x")?;
    let storona = get_num(c, &me, "storona")?;
    set_prop(c, &me, "weaponX", N(x + (pos_x + vis_bmp_x) * storona))?;

    let y = get_num(c, &me, "Y")?;
    let pos_y = get_num(c, &pos, "y")?;
    let vis_bmp_y = get_num(c, &vis_bmp, "y")?;
    set_prop(c, &me, "weaponY", N((y + pos_y) + vis_bmp_y))?;

    set_prop(c, &me, "weaponR", c.get(pos, "r")?)?;
    Ok(U)
}

// @as3 ported fe.unit.UnitGutsy.jump | Apply continuous hover thrust up to -jumpdy.
pub(crate) fn unit_gutsy_jump(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let scale = arg_num(c, args, 0, 1.0);
    let dy = get_num(c, &me, "dy")?;
    let jump_dy = get_num(c, &me, "jumpdy")?;
    if dy > -jump_dy {
        set_prop(c, &me, "dy", N(thrust_jump_dy(dy, jump_dy, scale)))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitMWall.addVisual | Attach movable wall visual to its World layer when enabled and location is active.
pub(crate) fn unit_mwall_add_visual(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if get_bool(c, &me, "disabled")? {
        return Ok(U);
    }
    let vis = c.get(me.clone(), "vis")?;
    if !c.truth(vis.clone()) {
        return Ok(U);
    }
    let loc = c.get(me.clone(), "loc")?;
    if !c.truth(loc.clone()) || !get_bool(c, &loc, "active")? {
        return Ok(U);
    }
    let vis_objs = c.get(c.get(c.get(c.class("World"), "w")?, "grafon")?, "visObjs")?;
    let sloy = c.text(c.get(me.clone(), "sloy")?);
    let layer = c.get(vis_objs, &sloy)?;
    c.call(layer, "addChild", vec![vis])?;
    Ok(U)
}

// @as3 ported fe.unit.UnitMWall.visDetails | No-op visual details override for UnitMWall.
pub(crate) fn unit_mwall_vis_details(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(U)
}

// @as3 ported fe.unit.UnitProtect.setWeaponPos | Position UnitProtect weapon anchor 40px above unit Y.
pub(crate) fn unit_protect_set_weapon_pos(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    set_weapon_pos_offset(c, &me, 40.0)
}

// @as3 ported fe.unit.UnitProtect.jump | Apply fuel-limited jump thrust resetting jump_n to jump_m on ground.
pub(crate) fn unit_protect_jump(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    fuel_jump(c, &me, args, None)
}

// @as3 ported fe.unit.UnitRobobrain.animate | Switch robobrain animation between die, stay, and walk states.
pub(crate) fn unit_robobrain_animate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let state = if c.equal(c.get(me.clone(), "sost")?, N(3.0)) {
        "die"
    } else {
        let ai_state = c.get(me.clone(), "aiState")?;
        if is_nullish(&ai_state) {
            "walk"
        } else {
            robobrain_alive_anim(c.num(ai_state))
        }
    };
    set_anim_state(c, &me, state)?;
    Ok(U)
}

// @as3 ported fe.unit.UnitRobobrain.setWeaponPos | Position UnitRobobrain weapon anchor 40px above unit Y.
pub(crate) fn unit_robobrain_set_weapon_pos(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    set_weapon_pos_offset(c, &me, 40.0)
}

// @as3 ported fe.unit.UnitRoller.setVisPos | Center roller visual vertically at Y - scY / 2.
pub(crate) fn unit_roller_set_vis_pos(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let vis = c.get(me.clone(), "vis")?;
    set_prop(c, &vis, "x", c.get(me.clone(), "X")?)?;
    let y = get_num(c, &me, "Y")?;
    let sc_y = get_num(c, &me, "scY")?;
    set_prop(c, &vis, "y", N(y - sc_y / 2.0))?;
    Ok(U)
}

// @as3 ported fe.unit.UnitRoller.animate | Toggle roller form by distance, update spin speed, and rotate body.
pub(crate) fn unit_roller_animate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let ai_state = c.get(me.clone(), "aiState")?;
    if c.equal(ai_state, N(0.0)) {
        let osn = c.get(c.get(me.clone(), "vis")?, "osn")?;
        goto_frame_if_needed(c, &osn, 1.0)?;
    } else {
        let rasst2 = get_num(c, &me, "rasst2")?;
        if rasst2 < ROLLER_CLOSE_DIST_SQ {
            let osn = c.get(c.get(me.clone(), "vis")?, "osn")?;
            if c.equal(c.get(osn.clone(), "currentFrame")?, N(1.0)) {
                c.call(osn, "gotoAndStop", vec![N(2.0)])?;
            }
        }
        if rasst2 > ROLLER_FAR_DIST_SQ {
            let osn = c.get(c.get(me.clone(), "vis")?, "osn")?;
            if c.equal(c.get(osn.clone(), "currentFrame")?, N(2.0)) {
                c.call(osn, "gotoAndStop", vec![N(1.0)])?;
            }
        }
    }
    if get_bool(c, &me, "stay")? || c.equal(c.get(me.clone(), "turnY")?, N(-1.0)) {
        let roll_dr = get_num(c, &me, "dx")? * 1.5;
        set_prop(c, &me, "rollDr", N(roll_dr))?;
    }
    set_prop(c, &me, "turnY", N(0.0))?;
    let osn = c.get(c.get(me.clone(), "vis")?, "osn")?;
    let next_rot = get_num(c, &osn, "rotation")? + get_num(c, &me, "rollDr")?;
    set_prop(c, &osn, "rotation", N(next_rot))?;
    Ok(U)
}

// @as3 ported fe.unit.UnitRoller.jump | Apply grounded vertical jump velocity scaled by argument.
pub(crate) fn unit_roller_jump(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    grounded_jump(c, &me, args)
}

// @as3 ported fe.unit.UnitScythe.forces | No-op physics force override for UnitScythe.
pub(crate) fn unit_scythe_forces(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(U)
}

// @as3 ported fe.unit.UnitScythe.animate | Spin scythe blade and fade in blade and glow alphas.
pub(crate) fn unit_scythe_animate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut dr = get_num(c, &me, "dr")?;
    if dr < SCYTHE_MAX_DR {
        dr += 0.5;
        set_prop(c, &me, "dr", N(dr))?;
    }
    let vis = c.get(me.clone(), "vis")?;
    let osn = c.get(vis.clone(), "osn")?;
    let next_rot = get_num(c, &osn, "rotation")? + dr;
    set_prop(c, &osn, "rotation", N(next_rot))?;
    let vzz = c.get(vis, "vzz")?;
    set_prop(c, &vzz, "rotation", N(next_rot))?;
    fade_in_alpha(c, &osn, 0.05)?;
    fade_in_alpha(c, &vzz, 0.02)?;
    Ok(U)
}

// @as3 ported fe.unit.UnitScythe.getNapr | Compute initial atan2 direction to target when napr is unset (-1).
pub(crate) fn unit_scythe_get_napr(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let cel = c.get(me.clone(), "cel")?;
    if is_nullish(&cel) {
        return Ok(U);
    }
    let dx = get_num(c, &cel, "X")? - get_num(c, &me, "X")?;
    let dy = get_num(c, &cel, "Y")? - get_num(c, &me, "Y")?;
    let angle = dx.atan2(dy);
    if c.equal(c.get(me.clone(), "napr")?, N(-1.0)) {
        set_prop(c, &me, "napr", N(angle))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitSentinel.animate | Switch sentinel animation between die, stay, and jump states.
pub(crate) fn unit_sentinel_animate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let state = if c.equal(c.get(me.clone(), "sost")?, N(3.0)) {
        "die"
    } else if get_bool(c, &me, "stay")? || get_num(c, &me, "jump_n")? <= 0.0 {
        "stay"
    } else {
        "jump"
    };
    set_anim_state(c, &me, state)?;
    Ok(U)
}

// @as3 ported fe.unit.UnitSentinel.setWeaponPos | Position UnitSentinel weapon anchor 90px above unit Y.
pub(crate) fn unit_sentinel_set_weapon_pos(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    set_weapon_pos_offset(c, &me, 90.0)
}

// @as3 ported fe.unit.UnitSentinel.jump | Apply fuel-limited jump thrust resetting jump_n to 90 on ground.
pub(crate) fn unit_sentinel_jump(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    fuel_jump(c, &me, args, Some(SENTINEL_JUMP_FUEL))
}

// @as3 ported fe.unit.UnitSpriteBot.setWeaponPos | Position UnitSpriteBot weapon anchor 1px above unit Y.
pub(crate) fn unit_sprite_bot_set_weapon_pos(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    set_weapon_pos_offset(c, &me, 1.0)
}

// @as3 ported fe.unit.UnitSpriteBot.animate | No-op animation override for UnitSpriteBot.
pub(crate) fn unit_sprite_bot_animate(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(U)
}

// @as3 ported fe.unit.UnitSpriteBot.zlo | Aggro spritebot and switch visual body to frame 2.
pub(crate) fn unit_sprite_bot_zlo(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    set_prop(c, &me, "vision", N(1.0))?;
    set_prop(c, &me, "aiState", N(1.0))?;
    let osn = c.get(c.get(me.clone(), "vis")?, "osn")?;
    goto_frame_if_needed(c, &osn, 2.0)?;
    Ok(U)
}

// @as3 ported fe.unit.UnitTransmitter.setVisPos | Sync transmitter visual position to (X, Y) when visual exists.
pub(crate) fn unit_transmitter_set_vis_pos(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let vis = c.get(me.clone(), "vis")?;
    if c.truth(vis.clone()) {
        copy_vis_pos(c, &vis, &me)?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitTrap.setVis | Update trap visibility, levitation flag, and visual alpha.
pub(crate) fn unit_trap_set_vis(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let visible = arg_bool(c, args, 0, false);
    set_prop(c, &me, "isVis", B(visible))?;
    set_prop(c, &me, "levitPoss", B(visible))?;
    let vis = c.get(me.clone(), "vis")?;
    set_vis_props(c, &vis, visible)?;
    Ok(U)
}

// @as3 ported fe.unit.UnitTrigger.setLevel | Increment trigger level and randomize interact skill requirement.
pub(crate) fn unit_trigger_set_level(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    update_inter_skill_level(c, &me, args)?;
    Ok(U)
}

// @as3 ported fe.unit.UnitTrigger.setVis | Update trigger visibility flag and visual alpha.
pub(crate) fn unit_trigger_set_vis(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let visible = arg_bool(c, args, 0, false);
    set_prop(c, &me, "isVis", B(visible))?;
    let vis = c.get(me.clone(), "vis")?;
    set_vis_props(c, &vis, visible)?;
    Ok(U)
}

// @as3 ported fe.unit.UnitTrigger.setArea | Compute trigger collision bounding box by trigger id.
pub(crate) fn unit_trigger_set_area(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let id = c.get(me.clone(), "id")?;
    if c.equal(id.clone(), s("trigridge")) || c.equal(id.clone(), s("triglaser")) {
        let x = get_num(c, &me, "X")?;
        let y = get_num(c, &me, "Y")?;
        let (ax1, ax2, ay1, ay2) = point_trigger_bounds(x, y);
        set_prop(c, &me, "ax1", N(ax1))?;
        set_prop(c, &me, "ax2", N(ax2))?;
        set_prop(c, &me, "ay1", N(ay1))?;
        set_prop(c, &me, "ay2", N(ay2))?;
    } else if c.equal(id, s("trigplate")) {
        set_prop(c, &me, "ax1", c.get(me.clone(), "X1")?)?;
        set_prop(c, &me, "ax2", c.get(me.clone(), "X2")?)?;
        let ay = N(get_num(c, &me, "Y")? - 1.0);
        set_prop(c, &me, "ay2", ay.clone())?;
        set_prop(c, &me, "ay1", ay)?;
    } else {
        set_prop(c, &me, "ax1", c.get(me.clone(), "X1")?)?;
        set_prop(c, &me, "ax2", c.get(me.clone(), "X2")?)?;
        set_prop(c, &me, "ay1", c.get(me.clone(), "Y1")?)?;
        set_prop(c, &me, "ay2", c.get(me.clone(), "Y2")?)?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitTrigger.areaTest | Test strict AABB overlap between trigger area and object bounds.
pub(crate) fn unit_trigger_area_test(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let obj = arg(args, 0);
    if is_nullish(&obj) {
        return Ok(B(false));
    }
    if interval_separated(
        get_num(c, &me, "ax1")?,
        get_num(c, &me, "ax2")?,
        get_num(c, &obj, "X1")?,
        get_num(c, &obj, "X2")?,
    ) {
        return Ok(B(false));
    }
    if interval_separated(
        get_num(c, &me, "ay1")?,
        get_num(c, &me, "ay2")?,
        get_num(c, &obj, "Y1")?,
        get_num(c, &obj, "Y2")?,
    ) {
        return Ok(B(false));
    }
    Ok(B(true))
}

// @as3 ported fe.unit.UnitTurret.setLevel | Scale turret HP, armor, crit, observation, and weapon damage by level.
pub(crate) fn unit_turret_set_level(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let delta = arg_i32(c, args, 0, 0);
    let mut level = c.num(add_level(c, &me, delta)?);
    if level < 0.0 {
        level = 0.0;
        set_prop(c, &me, "level", N(0.0))?;
    }
    let hp_mult = 1.0 + level * 0.2;
    let next_hp = N(get_num(c, &me, "hp")? * hp_mult);
    set_prop(c, &me, "maxhp", next_hp.clone())?;
    set_prop(c, &me, "hp", next_hp)?;
    set_prop(c, &me, "critCh", N(level * 0.01))?;

    let armor_mult = 1.0 + level * 0.1;
    scale_prop(c, &me, "armor", armor_mult)?;
    scale_prop(c, &me, "marmor", armor_mult)?;
    scale_prop(c, &me, "skin", armor_mult)?;

    let next_armor_hp = N(get_num(c, &me, "armor_hp")? * hp_mult);
    set_prop(c, &me, "armor_maxhp", next_armor_hp.clone())?;
    set_prop(c, &me, "armor_hp", next_armor_hp)?;

    let observ_gain = turret_observ_gain(f64::from(delta), c.random());
    let next_observ = get_num(c, &me, "observ")? + observ_gain;
    set_prop(c, &me, "observ", N(next_observ))?;

    let weapon = c.get(me.clone(), "currentWeapon")?;
    scale_prop(c, &weapon, "damage", 1.0 + level * 0.12)?;
    Ok(U)
}

// @as3 ported fe.unit.UnitTurret.setVisPos | Sync turret visual position to (X, Y).
pub(crate) fn unit_turret_set_vis_pos(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let vis = c.get(me.clone(), "vis")?;
    copy_vis_pos(c, &vis, &me)?;
    Ok(U)
}

// @as3 ported fe.unit.UnitTurret.animate | Update turret barrel, light, recoil, and deploy animations inside try/catch.
pub(crate) fn unit_turret_animate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    match (|| -> Result<()> {
        let osn = c.get(c.get(me.clone(), "vis")?, "osn")?;
        let puha = c.get(osn.clone(), "puha")?;
        let tr = c.get(me.clone(), "tr")?;
        c.call(puha.clone(), "gotoAndStop", vec![tr])?;

        let fixed = get_bool(c, &me, "fixed")?;
        if fixed && get_bool(c, &me, "levit")? {
            set_prop(c, &osn, "rotation", N(turret_jitter_rot(c.random())))?;
        } else if !c.equal(c.get(osn.clone(), "rotation")?, N(0.0)) {
            set_prop(c, &osn, "rotation", N(0.0))?;
        }

        let frame = c.get(osn.clone(), "currentFrame")?;
        if c.equal(frame.clone(), N(1.0)) {
            let weapon_rot = get_num(c, &c.get(me.clone(), "currentWeapon")?, "rot")?;
            set_prop(c, &puha, "rotation", N(radians_to_degrees(weapon_rot)))?;

            let ai_state = c.get(me.clone(), "aiState")?;
            let light_frame = c.bin("+", ai_state.clone(), N(1.0));
            let light = c.get(osn.clone(), "light")?;
            if !c.equal(c.get(light.clone(), "currentFrame")?, light_frame.clone()) {
                c.call(light, "gotoAndStop", vec![light_frame])?;
            }
            if get_bool(c, &me, "isShoot")? {
                set_prop(c, &me, "isShoot", B(false))?;
                let inner_puha = c.get(puha, "puha")?;
                c.call(inner_puha, "gotoAndPlay", vec![N(2.0)])?;
            }
            if c.equal(ai_state, N(0.0)) && get_bool(c, &me, "hidden")? && fixed {
                c.call(osn, "gotoAndPlay", vec![N(2.0)])?;
            }
        } else if c.equal(frame, N(6.0)) && get_num(c, &me, "aiState")? > 0.0 {
            c.call(osn, "gotoAndPlay", vec![N(7.0)])?;
        }
        Ok(())
    })() {
        Ok(()) | Err(Flow::Error(_)) => Ok(U),
        Err(other) => Err(other),
    }
}

// @as3 ported fe.unit.UnitTurret.setWeaponPos | Position turret weapon anchor according to turrettip variant.
pub(crate) fn unit_turret_set_weapon_pos(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    set_prop(c, &me, "weaponX", c.get(me.clone(), "X")?)?;
    let tip = c.get(me.clone(), "turrettip")?;
    if !is_nullish(&tip)
        && let Some(offset) = turret_weapon_y_offset(c.num(tip))
    {
        let weapon_y = get_num(c, &me, "Y")? - offset;
        set_prop(c, &me, "weaponY", N(weapon_y))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitVortex.animate | Smooth vortex body tilt proportional to horizontal velocity.
pub(crate) fn unit_vortex_animate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    update_tilt_anim(c, &me, VORTEX_TILT_FACTOR)?;
    Ok(U)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native::test_util::{
        assert_same_prop, assert_same_result, call_legacy, snapshot_props,
    };

    fn test_host(c: &Runtime, obj: V, name: &str, args: &[V]) -> Result<V> {
        match name {
            "gotoAndStop" | "gotoAndPlay" => {
                let count = c.num(c.get(obj.clone(), "calls")?) + 1.0;
                let frame = args.first().cloned().unwrap_or(U);
                c.set(obj.clone(), "calls", N(count))?;
                c.set(obj.clone(), "lastMethod", s(name))?;
                c.set(obj, "lastFrame", frame)?;
                Ok(U)
            }
            "addChild" => {
                let count = c.num(c.get(obj.clone(), "addChildCalls")?) + 1.0;
                let child = args.first().cloned().unwrap_or(U);
                c.set(obj.clone(), "addChildCalls", N(count))?;
                c.set(obj, "lastChild", child)?;
                Ok(U)
            }
            _ => Err(Flow::Unbound(format!("{}.{}", c.class_name(obj), name))),
        }
    }

    fn pair_runtimes(seed: u64) -> (Runtime, Runtime) {
        (Runtime::new(seed, test_host), Runtime::new(seed, test_host))
    }

    #[test]
    fn pure_helpers_behave_as_expected() {
        assert_eq!(compute_need_skill_lvl(0.0, 0.5), 1);
        assert_eq!(compute_need_skill_lvl(100.0, 1.0), 5);
        assert_eq!(compute_need_skill_lvl(f64::NAN, 0.5), 1);
        assert_eq!(compute_need_skill_lvl(12.0, 1.0), 3);
        assert_eq!(vis_alpha(true), 1.0);
        assert_eq!(vis_alpha(false), 0.1);
        assert_eq!(smooth_drone_tilt(0.0, 4.0, 1.5), 1.5);
        assert_eq!(smooth_drone_tilt(2.0, 4.0, 2.5), 4.0);
        assert_eq!(drone_dis_frame(0.0), 1.0);
        assert_eq!(drone_dis_frame(0.99), 4.0);
        assert_eq!(drone_weapon_y(100.0, 40.0, 99.0), 80.0);
        assert_eq!(drone_weapon_y(100.0, 40.0, 100.0), 120.0);
        assert_eq!(thrust_jump_dy(10.0, 8.0, 2.0), 6.0);
        assert_eq!(robobrain_alive_anim(0.0), "stay");
        assert_eq!(robobrain_alive_anim(4.0), "stay");
        assert_eq!(robobrain_alive_anim(1.0), "walk");
        assert_eq!(point_trigger_bounds(10.0, 50.0), (5.0, 15.0, 20.0, 30.0));
        assert!(interval_separated(0.0, 10.0, 10.0, 20.0));
        assert!(interval_separated(0.0, 10.0, -5.0, 0.0));
        assert!(!interval_separated(0.0, 10.0, 5.0, 15.0));
        assert!(!interval_separated(0.0, 10.0, f64::NAN, 5.0));
        assert_eq!(turret_observ_gain(50.0, 0.5), 20.0);
        assert_eq!(turret_observ_gain(5.0, 0.0), 4.0);
        assert_eq!(turret_jitter_rot(0.5), 0.0);
        assert_eq!(turret_jitter_rot(1.0), 3.0);
        assert_eq!(radians_to_degrees(std::f64::consts::PI), 180.0);
        assert_eq!(turret_weapon_y_offset(0.0), Some(12.0));
        assert_eq!(turret_weapon_y_offset(4.0), Some(12.0));
        assert_eq!(turret_weapon_y_offset(1.0), Some(60.0));
        assert_eq!(turret_weapon_y_offset(2.0), Some(20.0));
        assert_eq!(turret_weapon_y_offset(5.0), Some(20.0));
        assert_eq!(turret_weapon_y_offset(3.0), Some(55.0));
        assert_eq!(turret_weapon_y_offset(9.0), None);
        assert_eq!(turret_weapon_y_offset(f64::NAN), None);
    }

    #[test]
    fn jump_methods_match_legacy() {
        for stay in [false, true] {
            for args in [vec![], vec![N(1.5)], vec![s("2")], vec![N(f64::NAN)]] {
                // UnitAIRobot.jump & UnitRoller.jump
                for (cls, f) in [
                    (
                        "UnitAIRobot",
                        unit_ai_robot_jump as fn(&Runtime, V, &[V]) -> Result<V>,
                    ),
                    (
                        "UnitRoller",
                        unit_roller_jump as fn(&Runtime, V, &[V]) -> Result<V>,
                    ),
                ] {
                    let (cn, cl) = pair_runtimes(1);
                    let props = [("stay", B(stay)), ("jumpdy", N(12.0)), ("dy", N(3.0))];
                    let (mn, ml) = (cn.object(&props), cl.object(&props));
                    assert_same_result(
                        &f(&cn, mn.clone(), &args),
                        &call_legacy(&cl, cls, "jump", ml.clone(), &args),
                        cls,
                    );
                    assert_eq!(snapshot_props(&cn, &mn), snapshot_props(&cl, &ml), "{cls}");
                }
            }
        }

        // UnitGutsy.jump
        for (dy, args) in [
            (N(5.0), vec![]),
            (N(-12.0), vec![N(2.0)]),
            (N(-20.0), vec![N(2.0)]),
            (N(f64::NAN), vec![N(1.0)]),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let props = [("dy", dy), ("jumpdy", N(12.0))];
            let (mn, ml) = (cn.object(&props), cl.object(&props));
            assert_same_result(
                &unit_gutsy_jump(&cn, mn.clone(), &args),
                &call_legacy(&cl, "UnitGutsy", "jump", ml.clone(), &args),
                "UnitGutsy.jump",
            );
            assert_eq!(snapshot_props(&cn, &mn), snapshot_props(&cl, &ml));
        }

        // UnitProtect.jump & UnitSentinel.jump
        for (stay, jump_n, dy, args) in [
            (true, 0.0, 2.0, vec![]),
            (false, 2.0, 2.0, vec![N(1.5)]),
            (false, 1.0, 2.0, vec![N(1.5)]),
            (false, 5.0, -20.0, vec![N(1.0)]),
        ] {
            for (cls, f) in [
                (
                    "UnitProtect",
                    unit_protect_jump as fn(&Runtime, V, &[V]) -> Result<V>,
                ),
                (
                    "UnitSentinel",
                    unit_sentinel_jump as fn(&Runtime, V, &[V]) -> Result<V>,
                ),
            ] {
                let (cn, cl) = pair_runtimes(1);
                let props = [
                    ("stay", B(stay)),
                    ("jump_n", N(jump_n)),
                    ("jump_m", N(45.0)),
                    ("dy", N(dy)),
                    ("jumpdy", N(10.0)),
                ];
                let (mn, ml) = (cn.object(&props), cl.object(&props));
                assert_same_result(
                    &f(&cn, mn.clone(), &args),
                    &call_legacy(&cl, cls, "jump", ml.clone(), &args),
                    cls,
                );
                assert_eq!(snapshot_props(&cn, &mn), snapshot_props(&cl, &ml), "{cls}");
            }
        }
    }

    #[test]
    fn damager_destr_trap_trigger_methods_match_legacy() {
        // UnitDamager.setLevel (with and without currentWeapon, string/default delta)
        for (has_weapon, level, args) in [
            (true, N(4.0), vec![N(6.0)]),
            (false, N(1.0), vec![]),
            (true, N(30.0), vec![s("5")]),
            (true, s("2"), vec![N(3.0)]),
            (true, N(0.0), vec![N(f64::NAN)]),
        ] {
            let (cn, cl) = pair_runtimes(42);
            let make = |c: &Runtime| {
                let inter = c.object(&[]);
                let weapon = if has_weapon {
                    c.object(&[("damage", N(20.0)), ("damageExpl", N(10.0))])
                } else {
                    Null
                };
                let me = c.object(&[
                    ("level", level.clone()),
                    ("inter", inter.clone()),
                    ("currentWeapon", weapon.clone()),
                ]);
                (me, inter, weapon)
            };
            let (mn, in_, wn) = make(&cn);
            let (ml, il, wl) = make(&cl);
            assert_same_result(
                &unit_damager_set_level(&cn, mn.clone(), &args),
                &call_legacy(&cl, "UnitDamager", "setLevel", ml.clone(), &args),
                "UnitDamager.setLevel",
            );
            assert_same_prop(&cn, &mn, &cl, &ml, "level", "UnitDamager.setLevel");
            assert_eq!(snapshot_props(&cn, &in_), snapshot_props(&cl, &il));
            assert_eq!(snapshot_props(&cn, &wn), snapshot_props(&cl, &wl));
        }

        // UnitDamager.setVis, UnitTrap.setVis, UnitTrigger.setVis
        for args in [
            vec![],
            vec![B(true)],
            vec![B(false)],
            vec![N(1.0)],
            vec![Null],
        ] {
            for has_weapon in [false, true] {
                let (cn, cl) = pair_runtimes(1);
                let make = |c: &Runtime| {
                    let vis = c.object(&[]);
                    let wvis = c.object(&[]);
                    let w = if has_weapon {
                        c.object(&[("vis", wvis.clone())])
                    } else {
                        Null
                    };
                    let me = c.object(&[("vis", vis.clone()), ("currentWeapon", w)]);
                    (me, vis, wvis)
                };
                let (mn, vn, wn) = make(&cn);
                let (ml, vl, wl) = make(&cl);
                assert_same_result(
                    &unit_damager_set_vis(&cn, mn.clone(), &args),
                    &call_legacy(&cl, "UnitDamager", "setVis", ml.clone(), &args),
                    "UnitDamager.setVis",
                );
                assert_same_prop(&cn, &mn, &cl, &ml, "isVis", "UnitDamager.setVis");
                assert_eq!(snapshot_props(&cn, &vn), snapshot_props(&cl, &vl));
                assert_eq!(snapshot_props(&cn, &wn), snapshot_props(&cl, &wl));
            }
            for (cls, f) in [
                (
                    "UnitTrap",
                    unit_trap_set_vis as fn(&Runtime, V, &[V]) -> Result<V>,
                ),
                (
                    "UnitTrigger",
                    unit_trigger_set_vis as fn(&Runtime, V, &[V]) -> Result<V>,
                ),
            ] {
                let (cn, cl) = pair_runtimes(1);
                let vn = cn.object(&[]);
                let vl = cl.object(&[]);
                let mn = cn.object(&[("vis", vn.clone())]);
                let ml = cl.object(&[("vis", vl.clone())]);
                assert_same_result(
                    &f(&cn, mn.clone(), &args),
                    &call_legacy(&cl, cls, "setVis", ml.clone(), &args),
                    cls,
                );
                assert_eq!(snapshot_props(&cn, &mn), snapshot_props(&cl, &ml), "{cls}");
                assert_eq!(snapshot_props(&cn, &vn), snapshot_props(&cl, &vl), "{cls}");
            }
        }

        // UnitDamager.setVis error parity when vis is Null
        let (cn, cl) = pair_runtimes(1);
        let mn = cn.object(&[("vis", Null)]);
        let ml = cl.object(&[("vis", Null)]);
        assert_same_result(
            &unit_damager_set_vis(&cn, mn.clone(), &[B(true)]),
            &call_legacy(&cl, "UnitDamager", "setVis", ml.clone(), &[B(true)]),
            "UnitDamager.setVis null vis",
        );
        assert_same_prop(&cn, &mn, &cl, &ml, "isVis", "UnitDamager.setVis null vis");

        // No-ops: UnitDamager.setCel, UnitDestr.setLevel, UnitMWall.visDetails, UnitScythe.forces, UnitSpriteBot.animate
        for (cls, method, f, args) in [
            (
                "UnitDamager",
                "setCel",
                unit_damager_set_cel as fn(&Runtime, V, &[V]) -> Result<V>,
                vec![Null, N(1.0)],
            ),
            (
                "UnitDestr",
                "setLevel",
                unit_destr_set_level as fn(&Runtime, V, &[V]) -> Result<V>,
                vec![N(3.0)],
            ),
            (
                "UnitMWall",
                "visDetails",
                unit_mwall_vis_details as fn(&Runtime, V, &[V]) -> Result<V>,
                vec![],
            ),
            (
                "UnitScythe",
                "forces",
                unit_scythe_forces as fn(&Runtime, V, &[V]) -> Result<V>,
                vec![],
            ),
            (
                "UnitSpriteBot",
                "animate",
                unit_sprite_bot_animate as fn(&Runtime, V, &[V]) -> Result<V>,
                vec![],
            ),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let (mn, ml) = (cn.object(&[]), cl.object(&[]));
            assert_same_result(
                &f(&cn, mn, &args),
                &call_legacy(&cl, cls, method, ml, &args),
                &format!("{cls}.{method}"),
            );
        }

        // UnitTrigger.setLevel
        for (level, args) in [
            (N(2.0), vec![N(4.0)]),
            (N(50.0), vec![N(10.0)]),
            (N(-5.0), vec![]),
        ] {
            let (cn, cl) = pair_runtimes(99);
            let in_ = cn.object(&[]);
            let il = cl.object(&[]);
            let mn = cn.object(&[("level", level.clone()), ("inter", in_.clone())]);
            let ml = cl.object(&[("level", level), ("inter", il.clone())]);
            assert_same_result(
                &unit_trigger_set_level(&cn, mn.clone(), &args),
                &call_legacy(&cl, "UnitTrigger", "setLevel", ml.clone(), &args),
                "UnitTrigger.setLevel",
            );
            assert_same_prop(&cn, &mn, &cl, &ml, "level", "UnitTrigger.setLevel");
            assert_eq!(snapshot_props(&cn, &in_), snapshot_props(&cl, &il));
        }

        // UnitTrigger.setArea
        for id in ["trigridge", "triglaser", "trigplate", "trigbox"] {
            let (cn, cl) = pair_runtimes(1);
            let props = [
                ("id", s(id)),
                ("X", N(50.0)),
                ("Y", N(100.0)),
                ("X1", N(10.0)),
                ("X2", N(90.0)),
                ("Y1", N(20.0)),
                ("Y2", N(80.0)),
            ];
            let (mn, ml) = (cn.object(&props), cl.object(&props));
            assert_same_result(
                &unit_trigger_set_area(&cn, mn.clone(), &[]),
                &call_legacy(&cl, "UnitTrigger", "setArea", ml.clone(), &[]),
                id,
            );
            assert_eq!(snapshot_props(&cn, &mn), snapshot_props(&cl, &ml), "{id}");
        }

        // UnitTrigger.areaTest
        for (obj_spec, label) in [
            (None, "null obj"),
            (Some((15.0, 25.0, 30.0, 40.0)), "overlap"),
            (Some((100.0, 200.0, 30.0, 40.0)), "right edge"),
            (Some((0.0, 10.0, 30.0, 40.0)), "left touch"),
            (Some((15.0, 25.0, 80.0, 90.0)), "bottom touch"),
            (Some((15.0, 25.0, 0.0, 20.0)), "top touch"),
            (Some((f64::NAN, 25.0, 30.0, 40.0)), "nan x1"),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let area = [
                ("ax1", N(10.0)),
                ("ax2", N(100.0)),
                ("ay1", N(20.0)),
                ("ay2", N(80.0)),
            ];
            let (mn, ml) = (cn.object(&area), cl.object(&area));
            let arg_n = match obj_spec {
                None => Null,
                Some((x1, x2, y1, y2)) => {
                    cn.object(&[("X1", N(x1)), ("X2", N(x2)), ("Y1", N(y1)), ("Y2", N(y2))])
                }
            };
            let arg_l = match obj_spec {
                None => Null,
                Some((x1, x2, y1, y2)) => {
                    cl.object(&[("X1", N(x1)), ("X2", N(x2)), ("Y1", N(y1)), ("Y2", N(y2))])
                }
            };
            assert_same_result(
                &unit_trigger_area_test(&cn, mn, &[arg_n]),
                &call_legacy(&cl, "UnitTrigger", "areaTest", ml, &[arg_l]),
                label,
            );
        }
    }

    #[test]
    fn drone_vortex_gutsy_mwall_scythe_methods_match_legacy() {
        // UnitDron.animate
        for (cel, ai_tch, alpha) in [
            (B(true), 1.0, 0.5),
            (B(true), 16.0, 0.05),
            (B(true), 2.0, 0.5),
            (B(false), 1.0, 0.5),
            (Null, 1.0, 0.0),
        ] {
            let (cn, cl) = pair_runtimes(7);
            let make = |c: &Runtime| {
                let osn = c.object(&[]);
                let dis = c.object(&[("alpha", N(alpha)), ("calls", N(0.0))]);
                let vis = c.object(&[("osn", osn.clone()), ("dis", dis.clone())]);
                let me = c.object(&[
                    ("br", N(1.0)),
                    ("dx", N(4.0)),
                    ("storona", N(-1.0)),
                    ("celUnit", cel.clone()),
                    ("aiTCh", N(ai_tch)),
                    ("vis", vis),
                ]);
                (me, osn, dis)
            };
            let (mn, on, dn) = make(&cn);
            let (ml, ol, dl) = make(&cl);
            assert_same_result(
                &unit_dron_animate(&cn, mn.clone(), &[]),
                &call_legacy(&cl, "UnitDron", "animate", ml.clone(), &[]),
                "UnitDron.animate",
            );
            assert_same_prop(&cn, &mn, &cl, &ml, "br", "UnitDron.animate");
            assert_eq!(snapshot_props(&cn, &on), snapshot_props(&cl, &ol));
            assert_eq!(snapshot_props(&cn, &dn), snapshot_props(&cl, &dl));
        }

        // UnitVortex.animate
        let (cn, cl) = pair_runtimes(1);
        let on = cn.object(&[]);
        let ol = cl.object(&[]);
        let vn = cn.object(&[("osn", on.clone())]);
        let vl = cl.object(&[("osn", ol.clone())]);
        let props_n = [
            ("br", N(2.0)),
            ("dx", N(6.0)),
            ("storona", N(-1.0)),
            ("vis", vn),
        ];
        let props_l = [
            ("br", N(2.0)),
            ("dx", N(6.0)),
            ("storona", N(-1.0)),
            ("vis", vl),
        ];
        let (mn, ml) = (cn.object(&props_n), cl.object(&props_l));
        assert_same_result(
            &unit_vortex_animate(&cn, mn.clone(), &[]),
            &call_legacy(&cl, "UnitVortex", "animate", ml.clone(), &[]),
            "UnitVortex.animate",
        );
        assert_same_prop(&cn, &mn, &cl, &ml, "br", "UnitVortex.animate");
        assert_eq!(snapshot_props(&cn, &on), snapshot_props(&cl, &ol));

        // UnitDron.setWeaponPos
        for tr in [0.0, 99.9, 100.0, 150.0] {
            let (cn, cl) = pair_runtimes(1);
            let props = [
                ("X", N(15.0)),
                ("Y", N(100.0)),
                ("scY", N(50.0)),
                ("tr", N(tr)),
            ];
            let (mn, ml) = (cn.object(&props), cl.object(&props));
            assert_same_result(
                &unit_dron_set_weapon_pos(&cn, mn.clone(), &[]),
                &call_legacy(&cl, "UnitDron", "setWeaponPos", ml.clone(), &[]),
                "UnitDron.setWeaponPos",
            );
            assert_eq!(snapshot_props(&cn, &mn), snapshot_props(&cl, &ml));
        }

        // Fixed offset setWeaponPos: UnitEqd, UnitProtect, UnitRobobrain, UnitSentinel, UnitSpriteBot
        for (cls, f) in [
            (
                "UnitEqd",
                unit_eqd_set_weapon_pos as fn(&Runtime, V, &[V]) -> Result<V>,
            ),
            (
                "UnitProtect",
                unit_protect_set_weapon_pos as fn(&Runtime, V, &[V]) -> Result<V>,
            ),
            (
                "UnitRobobrain",
                unit_robobrain_set_weapon_pos as fn(&Runtime, V, &[V]) -> Result<V>,
            ),
            (
                "UnitSentinel",
                unit_sentinel_set_weapon_pos as fn(&Runtime, V, &[V]) -> Result<V>,
            ),
            (
                "UnitSpriteBot",
                unit_sprite_bot_set_weapon_pos as fn(&Runtime, V, &[V]) -> Result<V>,
            ),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let props = [("X", N(30.0)), ("Y", N(120.0))];
            let (mn, ml) = (cn.object(&props), cl.object(&props));
            assert_same_result(
                &f(&cn, mn.clone(), &[N(1.0)]),
                &call_legacy(&cl, cls, "setWeaponPos", ml.clone(), &[N(1.0)]),
                cls,
            );
            assert_eq!(snapshot_props(&cn, &mn), snapshot_props(&cl, &ml), "{cls}");
        }

        // UnitGutsy.setWeaponPos
        let (cn, cl) = pair_runtimes(1);
        let make = |c: &Runtime| {
            let pos = c.object(&[("x", N(5.0)), ("y", N(-12.0)), ("r", N(0.4))]);
            let frames = c.object(&[("2", pos)]);
            let w_pos = c.object(&[("idle", frames)]);
            let anim = c.object(&[("id", s("idle")), ("f", N(2.9))]);
            let anims = c.object(&[("0", anim)]);
            let vis_bmp = c.object(&[("x", N(3.0)), ("y", N(-4.0))]);
            c.object(&[
                ("wPos", w_pos),
                ("anims", anims),
                ("animState", N(0.0)),
                ("visBmp", vis_bmp),
                ("X", N(100.0)),
                ("Y", N(200.0)),
                ("storona", N(-1.0)),
            ])
        };
        let (mn, ml) = (make(&cn), make(&cl));
        assert_same_result(
            &unit_gutsy_set_weapon_pos(&cn, mn.clone(), &[N(0.0)]),
            &call_legacy(&cl, "UnitGutsy", "setWeaponPos", ml.clone(), &[N(0.0)]),
            "UnitGutsy.setWeaponPos",
        );
        assert_same_prop(&cn, &mn, &cl, &ml, "weaponX", "UnitGutsy.setWeaponPos");
        assert_same_prop(&cn, &mn, &cl, &ml, "weaponY", "UnitGutsy.setWeaponPos");
        assert_same_prop(&cn, &mn, &cl, &ml, "weaponR", "UnitGutsy.setWeaponPos");

        // UnitMWall.addVisual
        for (disabled, has_vis, has_loc, active) in [
            (true, true, true, true),
            (false, false, true, true),
            (false, true, false, true),
            (false, true, true, false),
            (false, true, true, true),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let make = |c: &Runtime| {
                let layer = c.object(&[("addChildCalls", N(0.0))]);
                let vis_objs = c.object(&[("front", layer.clone())]);
                let grafon = c.object(&[("visObjs", vis_objs)]);
                let world = c.object(&[("grafon", grafon)]);
                c.set(c.class("World"), "w", world).unwrap();
                let vis = if has_vis { c.object(&[]) } else { Null };
                let loc = if has_loc {
                    c.object(&[("active", B(active))])
                } else {
                    Null
                };
                let me = c.object(&[
                    ("disabled", B(disabled)),
                    ("vis", vis),
                    ("loc", loc),
                    ("sloy", s("front")),
                ]);
                (me, layer)
            };
            let (mn, ln) = make(&cn);
            let (ml, ll) = make(&cl);
            assert_same_result(
                &unit_mwall_add_visual(&cn, mn, &[]),
                &call_legacy(&cl, "UnitMWall", "addVisual", ml, &[]),
                "UnitMWall.addVisual",
            );
            assert_same_prop(&cn, &ln, &cl, &ll, "addChildCalls", "UnitMWall.addVisual");
        }

        // UnitScythe.animate & getNapr
        for (dr, osn_a, vzz_a) in [(10.0, 0.5, 0.99), (30.0, 1.0, 1.0)] {
            let (cn, cl) = pair_runtimes(1);
            let make = |c: &Runtime| {
                let osn = c.object(&[("rotation", N(15.0)), ("alpha", N(osn_a))]);
                let vzz = c.object(&[("rotation", N(0.0)), ("alpha", N(vzz_a))]);
                let vis = c.object(&[("osn", osn.clone()), ("vzz", vzz.clone())]);
                let me = c.object(&[("dr", N(dr)), ("vis", vis)]);
                (me, osn, vzz)
            };
            let (mn, on, zn) = make(&cn);
            let (ml, ol, zl) = make(&cl);
            assert_same_result(
                &unit_scythe_animate(&cn, mn.clone(), &[]),
                &call_legacy(&cl, "UnitScythe", "animate", ml.clone(), &[]),
                "UnitScythe.animate",
            );
            assert_same_prop(&cn, &mn, &cl, &ml, "dr", "UnitScythe.animate");
            assert_eq!(snapshot_props(&cn, &on), snapshot_props(&cl, &ol));
            assert_eq!(snapshot_props(&cn, &zn), snapshot_props(&cl, &zl));
        }
        for (has_cel, napr) in [(false, -1.0), (true, -1.0), (true, 0.5)] {
            let (cn, cl) = pair_runtimes(1);
            let make = |c: &Runtime| {
                let cel = if has_cel {
                    c.object(&[("X", N(30.0)), ("Y", N(40.0))])
                } else {
                    Null
                };
                c.object(&[
                    ("cel", cel),
                    ("X", N(10.0)),
                    ("Y", N(20.0)),
                    ("napr", N(napr)),
                ])
            };
            let (mn, ml) = (make(&cn), make(&cl));
            assert_same_result(
                &unit_scythe_get_napr(&cn, mn.clone(), &[]),
                &call_legacy(&cl, "UnitScythe", "getNapr", ml.clone(), &[]),
                "UnitScythe.getNapr",
            );
            assert_same_prop(&cn, &mn, &cl, &ml, "napr", "UnitScythe.getNapr");
        }
    }

    #[test]
    fn robobrain_roller_sentinel_spritebot_transmitter_turret_match_legacy() {
        // UnitRobobrain.animate (including null aiState!)
        for (sost, ai_state, cur_anim) in [
            (N(3.0), N(0.0), "stay"),
            (N(3.0), N(0.0), "die"),
            (N(1.0), N(0.0), "walk"),
            (N(1.0), N(4.0), "walk"),
            (N(1.0), N(2.0), "stay"),
            (N(1.0), Null, "stay"),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let make = |c: &Runtime| {
                let osn = c.object(&[("calls", N(0.0))]);
                let vis = c.object(&[("osn", osn.clone())]);
                let me = c.object(&[
                    ("sost", sost.clone()),
                    ("aiState", ai_state.clone()),
                    ("animState", s(cur_anim)),
                    ("vis", vis),
                ]);
                (me, osn)
            };
            let (mn, on) = make(&cn);
            let (ml, ol) = make(&cl);
            assert_same_result(
                &unit_robobrain_animate(&cn, mn.clone(), &[]),
                &call_legacy(&cl, "UnitRobobrain", "animate", ml.clone(), &[]),
                "UnitRobobrain.animate",
            );
            assert_same_prop(&cn, &mn, &cl, &ml, "animState", "UnitRobobrain.animate");
            assert_eq!(snapshot_props(&cn, &on), snapshot_props(&cl, &ol));
        }

        // UnitSentinel.animate
        for (sost, stay, jump_n, cur_anim) in [
            (3.0, true, 10.0, "stay"),
            (1.0, true, 10.0, "jump"),
            (1.0, false, 0.0, "jump"),
            (1.0, false, 5.0, "stay"),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let make = |c: &Runtime| {
                let osn = c.object(&[("calls", N(0.0))]);
                let vis = c.object(&[("osn", osn.clone())]);
                let me = c.object(&[
                    ("sost", N(sost)),
                    ("stay", B(stay)),
                    ("jump_n", N(jump_n)),
                    ("animState", s(cur_anim)),
                    ("vis", vis),
                ]);
                (me, osn)
            };
            let (mn, on) = make(&cn);
            let (ml, ol) = make(&cl);
            assert_same_result(
                &unit_sentinel_animate(&cn, mn.clone(), &[]),
                &call_legacy(&cl, "UnitSentinel", "animate", ml.clone(), &[]),
                "UnitSentinel.animate",
            );
            assert_same_prop(&cn, &mn, &cl, &ml, "animState", "UnitSentinel.animate");
            assert_eq!(snapshot_props(&cn, &on), snapshot_props(&cl, &ol));
        }

        // UnitRoller.setVisPos & animate
        let (cn, cl) = pair_runtimes(1);
        let vn = cn.object(&[]);
        let vl = cl.object(&[]);
        let mn = cn.object(&[
            ("vis", vn.clone()),
            ("X", N(50.0)),
            ("Y", N(120.0)),
            ("scY", N(40.0)),
        ]);
        let ml = cl.object(&[
            ("vis", vl.clone()),
            ("X", N(50.0)),
            ("Y", N(120.0)),
            ("scY", N(40.0)),
        ]);
        assert_same_result(
            &unit_roller_set_vis_pos(&cn, mn, &[]),
            &call_legacy(&cl, "UnitRoller", "setVisPos", ml, &[]),
            "UnitRoller.setVisPos",
        );
        assert_eq!(snapshot_props(&cn, &vn), snapshot_props(&cl, &vl));

        for (ai, rasst2, frame, stay, turn_y) in [
            (N(0.0), 100.0, 2.0, true, 0.0),
            (N(0.0), 100.0, 1.0, false, -1.0),
            (N(1.0), 1000.0, 1.0, false, 0.0),
            (N(1.0), 500_000.0, 2.0, true, 0.0),
            (N(1.0), 100_000.0, 1.0, false, 0.0),
            (Null, 1000.0, 1.0, true, 0.0),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let make = |c: &Runtime| {
                let osn = c.object(&[
                    ("currentFrame", N(frame)),
                    ("rotation", N(10.0)),
                    ("calls", N(0.0)),
                ]);
                let vis = c.object(&[("osn", osn.clone())]);
                let me = c.object(&[
                    ("aiState", ai.clone()),
                    ("rasst2", N(rasst2)),
                    ("stay", B(stay)),
                    ("turnY", N(turn_y)),
                    ("dx", N(4.0)),
                    ("rollDr", N(2.0)),
                    ("vis", vis),
                ]);
                (me, osn)
            };
            let (mn, on) = make(&cn);
            let (ml, ol) = make(&cl);
            assert_same_result(
                &unit_roller_animate(&cn, mn.clone(), &[]),
                &call_legacy(&cl, "UnitRoller", "animate", ml.clone(), &[]),
                "UnitRoller.animate",
            );
            assert_same_prop(&cn, &mn, &cl, &ml, "rollDr", "UnitRoller.animate");
            assert_same_prop(&cn, &mn, &cl, &ml, "turnY", "UnitRoller.animate");
            assert_eq!(snapshot_props(&cn, &on), snapshot_props(&cl, &ol));
        }

        // UnitSpriteBot.zlo
        for frame in [1.0, 2.0] {
            let (cn, cl) = pair_runtimes(1);
            let on = cn.object(&[("currentFrame", N(frame)), ("calls", N(0.0))]);
            let ol = cl.object(&[("currentFrame", N(frame)), ("calls", N(0.0))]);
            let mn = cn.object(&[("vis", cn.object(&[("osn", on.clone())]))]);
            let ml = cl.object(&[("vis", cl.object(&[("osn", ol.clone())]))]);
            assert_same_result(
                &unit_sprite_bot_zlo(&cn, mn.clone(), &[]),
                &call_legacy(&cl, "UnitSpriteBot", "zlo", ml.clone(), &[]),
                "UnitSpriteBot.zlo",
            );
            assert_same_prop(&cn, &mn, &cl, &ml, "vision", "UnitSpriteBot.zlo");
            assert_same_prop(&cn, &mn, &cl, &ml, "aiState", "UnitSpriteBot.zlo");
            assert_eq!(snapshot_props(&cn, &on), snapshot_props(&cl, &ol));
        }

        // UnitTransmitter.setVisPos & UnitTurret.setVisPos
        for has_vis in [false, true] {
            let (cn, cl) = pair_runtimes(1);
            let vn = if has_vis { cn.object(&[]) } else { Null };
            let vl = if has_vis { cl.object(&[]) } else { Null };
            let mn = cn.object(&[("vis", vn.clone()), ("X", N(7.0)), ("Y", N(9.0))]);
            let ml = cl.object(&[("vis", vl.clone()), ("X", N(7.0)), ("Y", N(9.0))]);
            assert_same_result(
                &unit_transmitter_set_vis_pos(&cn, mn, &[]),
                &call_legacy(&cl, "UnitTransmitter", "setVisPos", ml, &[]),
                "UnitTransmitter.setVisPos",
            );
            assert_eq!(snapshot_props(&cn, &vn), snapshot_props(&cl, &vl));
        }
        let (cn, cl) = pair_runtimes(1);
        let vn = cn.object(&[]);
        let vl = cl.object(&[]);
        let mn = cn.object(&[("vis", vn.clone()), ("X", N(11.0)), ("Y", N(22.0))]);
        let ml = cl.object(&[("vis", vl.clone()), ("X", N(11.0)), ("Y", N(22.0))]);
        assert_same_result(
            &unit_turret_set_vis_pos(&cn, mn, &[]),
            &call_legacy(&cl, "UnitTurret", "setVisPos", ml, &[]),
            "UnitTurret.setVisPos",
        );
        assert_eq!(snapshot_props(&cn, &vn), snapshot_props(&cl, &vl));

        // UnitTurret.setLevel
        for (level, delta) in [(2.0, 3.0), (1.0, -5.0), (5.0, 30.0)] {
            let (cn, cl) = pair_runtimes(123);
            let make = |c: &Runtime| {
                let w = c.object(&[("damage", N(10.0))]);
                let me = c.object(&[
                    ("level", N(level)),
                    ("hp", N(100.0)),
                    ("armor", N(20.0)),
                    ("marmor", N(10.0)),
                    ("skin", N(5.0)),
                    ("armor_hp", N(50.0)),
                    ("observ", N(10.0)),
                    ("currentWeapon", w.clone()),
                ]);
                (me, w)
            };
            let (mn, wn) = make(&cn);
            let (ml, wl) = make(&cl);
            assert_same_result(
                &unit_turret_set_level(&cn, mn.clone(), &[N(delta)]),
                &call_legacy(&cl, "UnitTurret", "setLevel", ml.clone(), &[N(delta)]),
                "UnitTurret.setLevel",
            );
            for k in [
                "level",
                "hp",
                "maxhp",
                "critCh",
                "armor",
                "marmor",
                "skin",
                "armor_hp",
                "armor_maxhp",
                "observ",
            ] {
                assert_same_prop(&cn, &mn, &cl, &ml, k, "UnitTurret.setLevel");
            }
            assert_eq!(snapshot_props(&cn, &wn), snapshot_props(&cl, &wl));
        }

        // UnitTurret.animate (normal frame 1, shoot, hide, frame 6 unfold, and caught error)
        for (frame, fixed, levit, ai_state, is_shoot, hidden, light_frame, rot, broken) in [
            (1.0, true, true, 0.0, true, true, 1.0, 5.0, false),
            (1.0, false, false, 1.0, false, false, 1.0, 5.0, false),
            (6.0, true, false, 2.0, false, false, 1.0, 0.0, false),
            (1.0, false, false, 0.0, false, false, 1.0, 0.0, true),
        ] {
            let (cn, cl) = pair_runtimes(55);
            let make = |c: &Runtime| {
                let inner_puha = c.object(&[("calls", N(0.0))]);
                let puha = c.object(&[("calls", N(0.0)), ("puha", inner_puha.clone())]);
                let light = c.object(&[("currentFrame", N(light_frame)), ("calls", N(0.0))]);
                let osn = c.object(&[
                    ("puha", puha.clone()),
                    ("light", light.clone()),
                    ("rotation", N(rot)),
                    ("currentFrame", N(frame)),
                    ("calls", N(0.0)),
                ]);
                let vis = if broken {
                    Null
                } else {
                    c.object(&[("osn", osn.clone())])
                };
                let weapon = c.object(&[("rot", N(std::f64::consts::PI / 2.0))]);
                let me = c.object(&[
                    ("vis", vis),
                    ("tr", N(2.0)),
                    ("fixed", B(fixed)),
                    ("levit", B(levit)),
                    ("aiState", N(ai_state)),
                    ("isShoot", B(is_shoot)),
                    ("hidden", B(hidden)),
                    ("currentWeapon", weapon),
                ]);
                (me, osn, puha, inner_puha, light)
            };
            let (mn, on, pn, ipn, ln) = make(&cn);
            let (ml, ol, pl, ipl, ll) = make(&cl);
            assert_same_result(
                &unit_turret_animate(&cn, mn.clone(), &[]),
                &call_legacy(&cl, "UnitTurret", "animate", ml.clone(), &[]),
                "UnitTurret.animate",
            );
            assert_same_prop(&cn, &mn, &cl, &ml, "isShoot", "UnitTurret.animate");
            assert_eq!(snapshot_props(&cn, &on), snapshot_props(&cl, &ol));
            assert_eq!(snapshot_props(&cn, &pn), snapshot_props(&cl, &pl));
            assert_eq!(snapshot_props(&cn, &ipn), snapshot_props(&cl, &ipl));
            assert_eq!(snapshot_props(&cn, &ln), snapshot_props(&cl, &ll));
        }

        // UnitTurret.setWeaponPos (including null and unknown turrettip)
        for tip in [N(0.0), N(1.0), N(2.0), N(3.0), N(4.0), N(5.0), N(9.0), Null] {
            let (cn, cl) = pair_runtimes(1);
            let props = [("X", N(40.0)), ("Y", N(100.0)), ("turrettip", tip.clone())];
            let (mn, ml) = (cn.object(&props), cl.object(&props));
            assert_same_result(
                &unit_turret_set_weapon_pos(&cn, mn.clone(), &[N(0.0)]),
                &call_legacy(&cl, "UnitTurret", "setWeaponPos", ml.clone(), &[N(0.0)]),
                "UnitTurret.setWeaponPos",
            );
            assert_eq!(snapshot_props(&cn, &mn), snapshot_props(&cl, &ml));
        }
    }
}
