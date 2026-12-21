//! Idiomatic, optimized Rust rewrites for `block_13` (characters & creatures).

use crate::native::{
    arg, arg_bool, arg_i32, arg_num, get_bool, get_num, is_instance, is_nullish, set_prop, to_i32,
};
use crate::{Flow, Result, Runtime, V, V::*, s};

const AI_JUMP_BASE: f64 = 30.0;
const AI_JUMP_RANGE: f64 = 50.0;
const SWIM_JUMP_RATIO: f64 = 0.6;

// ---------------------------------------------------------------------------
// Pure typed helpers
// ---------------------------------------------------------------------------

/// AS3 `Math.round` semantics (`floor(x + 0.5)`).
#[inline]
pub(crate) fn as3_round(value: f64) -> f64 {
    (value + 0.5).floor()
}

/// AS3 two-argument `Math.min` semantics (propagating `NaN`).
#[inline]
pub(crate) fn as3_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.min(b)
    }
}

/// Compute a random factor uniformly in `[0.9, 1.1)` from a sample in `[0, 1)`.
#[inline]
pub(crate) fn random_jitter(rand01: f64) -> f64 {
    0.9 + rand01 * 0.2
}

/// Compute randomized `aiJump` cooldown ticks in `[30, 79]` from a sample in `[0, 1)`.
#[inline]
pub(crate) fn ai_jump_cooldown(rand01: f64) -> f64 {
    (AI_JUMP_BASE + rand01 * AI_JUMP_RANGE).floor()
}

/// Compute upward jump velocity `dy` from positive `jumpdy` and jump multiplier.
#[inline]
pub(crate) fn creature_jump_dy(jump_dy: f64, mult: f64) -> f64 {
    (-jump_dy) * mult
}

/// Compute updated horizontal velocity `dx` after a grounded directional jump impulse.
#[inline]
pub(crate) fn directional_jump_dx(dx: f64, storona: f64, accel: f64, scale: f64) -> f64 {
    dx + (storona * accel) * scale
}

/// Compute randomized horizontal jump velocity for `UnitFish`.
#[inline]
pub(crate) fn fish_jump_dx(jump_dy: f64, rand01: f64) -> f64 {
    (jump_dy * (rand01 - 0.5)) * 0.5
}

/// Compute vertical sprite anchor when clinging to a vertical wall.
#[inline]
pub(crate) fn wall_mid_y(y: f64, sc_y: f64) -> f64 {
    y - sc_y / 2.0
}

/// Convert mercenary weapon angle (radians) and facing direction into arm rotation degrees.
#[inline]
pub(crate) fn arm_rotation_deg(rot_rad: f64, storona: f64) -> f64 {
    (rot_rad * 180.0) / std::f64::consts::PI + 90.0 * (1.0 - storona)
}

/// Scale a base stat linearly by level (`base * (1.0 + level * rate)`).
#[inline]
pub(crate) fn scale_by_level(base: f64, level: f64, rate: f64) -> f64 {
    base * (1.0 + level * rate)
}

/// Compute `UnitMsp` observation increase from a level delta and random sample in `[0, 1)`.
#[inline]
pub(crate) fn msp_observ_gain(level_delta: f64, rand01: f64) -> f64 {
    as3_min(level_delta * 0.6, 15.0) * random_jitter(rand01)
}

/// Compute idle animation cooldown delay for `UnitNPC` from a sample in `[0, 1)`.
#[inline]
pub(crate) fn npc_anim_delay(rand01: f64) -> f64 {
    rand01 * 200.0 + 150.0
}

/// Select idle move variant (`1` or `2`, or `to_i32` on non-finite input) for `UnitNPC`.
#[inline]
pub(crate) fn npc_move_frame(rand01: f64) -> i32 {
    to_i32((rand01 * 2.0 + 1.0).floor())
}

/// Return horizontal and vertical weapon offsets for `UnitPet`.
#[inline]
pub(crate) fn pet_weapon_offset(is_phoenix: bool) -> (f64, f64) {
    if is_phoenix {
        (15.0, 20.0)
    } else {
        (11.0, 18.0)
    }
}

/// Smooth `UnitSpectre` lean angle `br` toward `dx * 4.0`.
#[inline]
pub(crate) fn spectre_next_br(br: f64, dx: f64) -> f64 {
    br + ((dx * 4.0) - br) / 4.0
}

/// Return `(vision, ear)` values for a buried `UnitZombie` by `digger` tier.
#[inline]
pub(crate) fn zombie_dig_senses(digger: f64) -> (f64, f64) {
    if digger == 1.0 {
        (0.75, 0.2)
    } else if digger == 2.0 {
        (0.0, 1.8)
    } else {
        (0.0, 0.0)
    }
}

/// Select `UnitBat` animation label from lifecycle `sost` and `aiState`.
#[inline]
pub(crate) fn bat_anim_label(is_dead: bool, ai_is_stay: bool, ai_is_attack: bool) -> &'static str {
    if is_dead {
        "die"
    } else if ai_is_stay {
        "stay"
    } else if ai_is_attack {
        "attack"
    } else {
        "fly"
    }
}

/// Compute `UnitAlicorn` weapon/magic world position from body, frame offset, and bitmap offset.
#[inline]
pub(crate) fn alicorn_weapon_xy(
    x: f64,
    y: f64,
    entry_x: f64,
    entry_y: f64,
    bmp_x: f64,
    bmp_y: f64,
    storona: f64,
) -> (f64, f64) {
    (x + (entry_x + bmp_x) * storona, (y + entry_y) + bmp_y)
}

// ---------------------------------------------------------------------------
// Shared runtime helpers
// ---------------------------------------------------------------------------

#[inline]
fn set_anim_state(c: &Runtime, me: &V, target: &str) -> Result<()> {
    let current = c.get(me.clone(), "animState")?;
    if !c.equal(current, s(target)) {
        let osn = c.get(c.get(me.clone(), "vis")?, "osn")?;
        c.call(osn, "gotoAndStop", vec![s(target)])?;
        set_prop(c, me, "animState", s(target))?;
    }
    Ok(())
}

#[inline]
fn ignore_flow_error(res: Result<()>) -> Result<()> {
    match res {
        Ok(()) | Err(Flow::Error(_)) => Ok(()),
        Err(other) => Err(other),
    }
}

#[inline]
fn set_ai_jump_cooldown(c: &Runtime, me: &V) -> Result<()> {
    let roll = c.random();
    set_prop(c, me, "aiJump", N(ai_jump_cooldown(roll)))
}

#[inline]
fn apply_swim_flap(c: &Runtime, me: &V) -> Result<()> {
    if get_bool(c, me, "isPlav")? {
        let dy = get_num(c, me, "dy")?;
        let plav_dy = get_num(c, me, "plavdy")?;
        set_prop(c, me, "dy", N(dy - plav_dy))?;
    }
    Ok(())
}

#[inline]
fn apply_ai_plav_jump(c: &Runtime, me: &V) -> Result<()> {
    if !get_bool(c, me, "isPlav")? && get_bool(c, me, "aiPlav")? {
        let jump_dy = get_num(c, me, "jumpdy")?;
        set_prop(c, me, "dy", N(creature_jump_dy(jump_dy, SWIM_JUMP_RATIO)))?;
    }
    Ok(())
}

fn apply_ant_monstrik_jump(c: &Runtime, me: &V, mult: f64) -> Result<()> {
    if get_bool(c, me, "stay")? {
        let jump_dy = get_num(c, me, "jumpdy")?;
        set_prop(c, me, "dy", N(creature_jump_dy(jump_dy, mult)))?;
        let dx = get_num(c, me, "dx")?;
        let storona = get_num(c, me, "storona")?;
        let accel = get_num(c, me, "accel")?;
        set_prop(c, me, "dx", N(directional_jump_dx(dx, storona, accel, 5.0)))?;
    }
    apply_ai_plav_jump(c, me)?;
    apply_swim_flap(c, me)
}

#[inline]
fn apply_tele_filters(c: &Runtime, me: &V, tele_obj: &V, attach: bool) -> Result<()> {
    if !is_instance(c, tele_obj, "UnitPlayer") {
        let vis = c.get(tele_obj.clone(), "vis")?;
        if c.truth(vis.clone()) {
            let filters = if attach {
                vec![c.get(me.clone(), "teleFilter")?]
            } else {
                vec![]
            };
            set_prop(c, &vis, "filters", c.array(filters))?;
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn apply_pet_stats(
    c: &Runtime,
    me: &V,
    hp_key: &str,
    hp_rate: f64,
    dam_key: &str,
    skin_key: &str,
    vulner_key: &str,
    level: f64,
) -> Result<()> {
    let pers = c.get(c.get(me.clone(), "gg")?, "pers")?;
    let max_hp = scale_by_level(get_num(c, &pers, hp_key)?, level, hp_rate);
    set_prop(c, me, "maxhp", N(max_hp))?;
    let dam = scale_by_level(get_num(c, &pers, dam_key)?, level, 0.1);
    set_prop(c, me, "dam", N(dam))?;
    let weapon = c.get(me.clone(), "currentWeapon")?;
    set_prop(c, &weapon, "damage", N(dam))?;
    let skin = c.get(pers.clone(), skin_key)?;
    set_prop(c, me, "skin", skin)?;
    let vulner = c.get(pers, vulner_key)?;
    set_prop(c, me, "allVulnerMult", vulner)
}

// ---------------------------------------------------------------------------
// Dispatch adapters (36 methods from block_13)
// ---------------------------------------------------------------------------

// @as3 ported fe.unit.UnitAlicorn.setWeaponPos | Compute alicorn weapon and magic anchor from current animation frame.
pub(crate) fn unit_alicorn_set_weapon_pos(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let w_pos_map = c.get(me.clone(), "wPos")?;
    let anims = c.get(me.clone(), "anims")?;
    let anim_state = c.text(c.get(me.clone(), "animState")?);
    let anim = c.get(anims, &anim_state)?;
    let anim_id = c.text(c.get(anim.clone(), "id")?);
    let frame = c.text(N(get_num(c, &anim, "f")?.floor()));
    let entry = c.get(c.get(w_pos_map, &anim_id)?, &frame)?;

    let x = get_num(c, &me, "X")?;
    let entry_x = get_num(c, &entry, "x")?;
    let vis_bmp = c.get(me.clone(), "visBmp")?;
    let bmp_x = get_num(c, &vis_bmp, "x")?;
    let storona = get_num(c, &me, "storona")?;
    let y = get_num(c, &me, "Y")?;
    let entry_y = get_num(c, &entry, "y")?;
    let bmp_y = get_num(c, &vis_bmp, "y")?;

    let (wx, wy) = alicorn_weapon_xy(x, y, entry_x, entry_y, bmp_x, bmp_y, storona);
    set_prop(c, &me, "magicX", N(wx))?;
    set_prop(c, &me, "weaponX", N(wx))?;
    set_prop(c, &me, "magicY", N(wy))?;
    set_prop(c, &me, "weaponY", N(wy))?;
    let weapon_r = c.get(entry, "r")?;
    set_prop(c, &me, "weaponR", weapon_r)?;
    Ok(U)
}

// @as3 ported fe.unit.UnitAlicorn.jump | Launch alicorn upward when not already airborne and mark flying.
pub(crate) fn unit_alicorn_jump(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let mult = arg_num(c, args, 0, 1.0);
    if !get_bool(c, &me, "isFly")? {
        let jump_dy = get_num(c, &me, "jumpdy")?;
        set_prop(c, &me, "dy", N(creature_jump_dy(jump_dy, mult)))?;
    }
    set_prop(c, &me, "isFly", B(true))?;
    Ok(U)
}

// @as3 ported fe.unit.UnitAlicorn.castNomater | Disable materialization and reset immaterialize timers.
pub(crate) fn unit_alicorn_cast_nomater(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    set_prop(c, &me, "mater", B(false))?;
    set_prop(c, &me, "t_nomater", N(0.0))?;
    let t_gotov = c.get(me.clone(), "tNomater")?;
    set_prop(c, &me, "t_gotov", t_gotov)?;
    Ok(U)
}

// @as3 ported fe.unit.UnitAlicorn.superSilaVse | End invisibility superpower when active.
pub(crate) fn unit_alicorn_super_sila_vse(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if c.equal(c.get(me.clone(), "superSilaTip")?, N(1.0)) {
        set_prop(c, &me, "superInvis", B(false))?;
        set_prop(c, &me, "isVis", B(true))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitAlicorn.upTeleObj | Pick up an object with telekinesis and apply filters and levitation.
pub(crate) fn unit_alicorn_up_tele_obj(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let target = arg(args, 0);
    if is_nullish(&target) {
        return Ok(U);
    }
    set_prop(c, &me, "teleObj", target.clone())?;
    apply_tele_filters(c, &me, &target, true)?;
    let fraction = c.get(me.clone(), "fraction")?;
    set_prop(c, &target, "fracLevit", fraction)?;
    if is_instance(c, &target, "UnitPlayer") {
        let tr = c.get(me.clone(), "tr")?;
        let world = c.get(c.class("World"), "w")?;
        let pers = c.get(world, "pers")?;
        let tele_enemy = c.get(pers, "teleEnemy")?;
        let levit = if c.equal(tr, N(2.0)) {
            tele_enemy
        } else {
            N(to_i32(c.num(tele_enemy) * 0.5) as f64)
        };
        set_prop(c, &target, "levit", levit)?;
    } else {
        set_prop(c, &target, "levit", N(2.0))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitAlicorn.dropTeleObj | Release the currently levitated telekinesis object.
pub(crate) fn unit_alicorn_drop_tele_obj(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let target = c.get(me.clone(), "teleObj")?;
    if c.truth(target.clone()) {
        apply_tele_filters(c, &me, &target, false)?;
        set_prop(c, &target, "levit", N(0.0))?;
        set_prop(c, &me, "teleObj", Null)?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitAnt.setVisPos | Position and orient ant sprite for floor or wall climbing.
pub(crate) fn unit_ant_set_vis_pos(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let vis = c.get(me.clone(), "vis")?;
    if !c.truth(vis.clone()) {
        return Ok(U);
    }
    let is_laz = c.get(me.clone(), "isLaz")?;
    if c.equal(is_laz.clone(), N(0.0)) {
        set_prop(c, &vis, "x", c.get(me.clone(), "X")?)?;
        set_prop(c, &vis, "y", c.get(me.clone(), "Y")?)?;
        set_prop(c, &vis, "scaleX", c.get(me.clone(), "storona")?)?;
        set_prop(c, &vis, "scaleY", N(1.0))?;
        set_prop(c, &vis, "rotation", N(0.0))?;
    } else if c.equal(is_laz.clone(), N(1.0)) {
        set_prop(c, &vis, "x", c.get(me.clone(), "X2")?)?;
        let mid_y = wall_mid_y(get_num(c, &me, "Y")?, get_num(c, &me, "scY")?);
        set_prop(c, &vis, "y", N(mid_y))?;
        set_prop(c, &vis, "rotation", N(-90.0))?;
        set_prop(c, &vis, "scaleX", N(-get_num(c, &me, "vstorona")?))?;
    } else if c.equal(is_laz, N(-1.0)) {
        set_prop(c, &vis, "x", c.get(me.clone(), "X1")?)?;
        let mid_y = wall_mid_y(get_num(c, &me, "Y")?, get_num(c, &me, "scY")?);
        set_prop(c, &vis, "y", N(mid_y))?;
        set_prop(c, &vis, "rotation", N(90.0))?;
        set_prop(c, &vis, "scaleX", c.get(me.clone(), "vstorona")?)?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitAnt.jump | Jump from ground, climb, or swim using shared creature jump logic.
pub(crate) fn unit_ant_jump(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    apply_ant_monstrik_jump(c, &me, arg_num(c, args, 0, 1.0))?;
    Ok(U)
}

// @as3 ported fe.unit.UnitBat.animate | Switch bat animation state from lifecycle and AI state.
pub(crate) fn unit_bat_animate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let sost = c.get(me.clone(), "sost")?;
    let is_dead = c.equal(sost.clone(), N(2.0)) || c.equal(sost, N(3.0));
    let label = if is_dead {
        bat_anim_label(true, false, false)
    } else {
        let ai_state = c.get(me.clone(), "aiState")?;
        bat_anim_label(
            false,
            c.equal(ai_state.clone(), N(0.0)),
            c.equal(ai_state, N(6.0)),
        )
    };
    set_anim_state(c, &me, label)?;
    Ok(U)
}

// @as3 ported fe.unit.UnitBloat.animate | No-op animation hook for bloat units.
pub(crate) fn unit_bloat_animate(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(U)
}

// @as3 ported fe.unit.UnitBloatEmitter.setVisPos | Sync bloat emitter sprite position to world coordinates.
pub(crate) fn unit_bloat_emitter_set_vis_pos(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let vis = c.get(me.clone(), "vis")?;
    set_prop(c, &vis, "x", c.get(me.clone(), "X")?)?;
    set_prop(c, &vis, "y", c.get(me.clone(), "Y")?)?;
    Ok(U)
}

// @as3 ported fe.unit.UnitBloatEmitter.setNull | Clear emitter effects, randomize respawn cooldown, and re-enable.
pub(crate) fn unit_bloat_emitter_set_null(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let reset = arg_bool(c, args, 0, false);
    if c.equal(c.get(me.clone(), "sost")?, N(1.0)) && reset {
        let effects = c.get(me.clone(), "effects")?;
        if c.num(c.get(effects.clone(), "length")?) > 0.0 {
            for eff in c.items(effects, true)? {
                c.call(eff, "unsetEff", vec![])?;
            }
            set_prop(c, &me, "effects", c.array(vec![]))?;
        }
        let base_cooldown = get_num(c, &c.class("World"), "oduplenie")?;
        let roll = c.random();
        set_prop(
            c,
            &me,
            "oduplenie",
            N(as3_round(base_cooldown * random_jitter(roll))),
        )?;
        set_prop(c, &me, "disabled", B(false))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitCaptive.animate | No-op animation hook for captive units.
pub(crate) fn unit_captive_animate(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(U)
}

// @as3 ported fe.unit.UnitFish.animate | Update fish animation label and pitch rotation.
pub(crate) fn unit_fish_animate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let sost = c.get(me.clone(), "sost")?;
    if c.equal(sost.clone(), N(2.0)) || c.equal(sost, N(3.0)) {
        set_anim_state(c, &me, "die")?;
        let osn = c.get(c.get(me.clone(), "vis")?, "osn")?;
        set_prop(c, &osn, "rotation", N(0.0))?;
    } else if get_bool(c, &me, "isPlav")? {
        let ai_state = c.get(me.clone(), "aiState")?;
        let label = if c.num(ai_state.clone()) <= 1.0 {
            "plav"
        } else if c.equal(ai_state, N(6.0)) {
            "attack"
        } else {
            "run"
        };
        set_anim_state(c, &me, label)?;
        let osn = c.get(c.get(me.clone(), "vis")?, "osn")?;
        let dy = get_num(c, &me, "dy")?;
        set_prop(c, &osn, "rotation", N(dy * 3.0))?;
    } else {
        set_anim_state(c, &me, "stay")?;
        let osn = c.get(c.get(me.clone(), "vis")?, "osn")?;
        let dy = get_num(c, &me, "dy")?;
        set_prop(c, &osn, "rotation", N(dy * 4.0))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitFish.jump | Apply randomized fish jump impulse when grounded.
pub(crate) fn unit_fish_jump(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if get_bool(c, &me, "stay")? {
        let jump_dy = get_num(c, &me, "jumpdy")?;
        let r_dy = c.random();
        set_prop(c, &me, "dy", N(creature_jump_dy(jump_dy, r_dy)))?;
        let r_dx = c.random();
        set_prop(c, &me, "dx", N(fish_jump_dx(jump_dy, r_dx)))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitHellhound.jump | Jump from ground or wall, or swim upward if submerged.
pub(crate) fn unit_hellhound_jump(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let mult = arg_num(c, args, 0, 1.0);
    if get_bool(c, &me, "stay")? || get_bool(c, &me, "isLaz")? {
        let jump_dy = get_num(c, &me, "jumpdy")?;
        set_prop(c, &me, "dy", N(creature_jump_dy(jump_dy, mult)))?;
        set_prop(c, &me, "isLaz", N(0.0))?;
        set_ai_jump_cooldown(c, &me)?;
    } else {
        apply_swim_flap(c, &me)?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitMerc.setVisPos | Position mercenary sprite and align arm rotation to weapon angle.
pub(crate) fn unit_merc_set_vis_pos(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let vis = c.get(me.clone(), "vis")?;
    if c.truth(vis.clone()) {
        set_prop(c, &vis, "x", c.get(me.clone(), "X")?)?;
        set_prop(c, &vis, "y", c.get(me.clone(), "Y")?)?;
        set_prop(c, &vis, "scaleX", c.get(me.clone(), "storona")?)?;
    }
    let arm = c.get(me.clone(), "arm")?;
    if c.truth(arm.clone()) {
        let weapon = c.get(me.clone(), "currentWeapon")?;
        if c.truth(weapon.clone()) {
            let rot = get_num(c, &weapon, "rot")?;
            let storona = get_num(c, &me, "storona")?;
            set_prop(c, &arm, "rotation", N(arm_rotation_deg(rot, storona)))?;
        }
        set_prop(c, &arm, "scaleX", c.get(me.clone(), "storona")?)?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitMonstrik.jump | Jump from ground, climb, or swim using shared creature jump logic.
pub(crate) fn unit_monstrik_jump(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    apply_ant_monstrik_jump(c, &me, arg_num(c, args, 0, 1.0))?;
    Ok(U)
}

// @as3 ported fe.unit.UnitMsp.setVisPos | Position and rotate spider-bot sprite for floor, ceiling, or walls.
pub(crate) fn unit_msp_set_vis_pos(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let vis = c.get(me.clone(), "vis")?;
    if !c.truth(vis.clone()) {
        return Ok(U);
    }
    let cep = c.get(me.clone(), "cep")?;
    if c.equal(cep.clone(), N(0.0)) {
        set_prop(c, &vis, "x", c.get(me.clone(), "X")?)?;
        set_prop(c, &vis, "y", c.get(me.clone(), "Y")?)?;
        set_prop(c, &vis, "rotation", N(0.0))?;
    } else if c.equal(cep.clone(), N(1.0)) {
        set_prop(c, &vis, "x", c.get(me.clone(), "X")?)?;
        set_prop(c, &vis, "y", c.get(me.clone(), "Y1")?)?;
        set_prop(c, &vis, "rotation", N(180.0))?;
    } else if c.equal(cep.clone(), N(3.0)) {
        set_prop(c, &vis, "x", c.get(me.clone(), "X2")?)?;
        let mid_y = wall_mid_y(get_num(c, &me, "Y")?, get_num(c, &me, "scY")?);
        set_prop(c, &vis, "y", N(mid_y))?;
        set_prop(c, &vis, "rotation", N(-90.0))?;
    } else if c.equal(cep, N(2.0)) {
        set_prop(c, &vis, "x", c.get(me.clone(), "X1")?)?;
        let mid_y = wall_mid_y(get_num(c, &me, "Y")?, get_num(c, &me, "scY")?);
        set_prop(c, &vis, "y", N(mid_y))?;
        set_prop(c, &vis, "rotation", N(90.0))?;
    }
    set_prop(c, &vis, "scaleX", c.get(me.clone(), "storona")?)?;
    Ok(U)
}

// @as3 ported fe.unit.UnitMsp.animate | Drive spider-bot frame and animation label from AI and movement state.
pub(crate) fn unit_msp_animate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let vis = c.get(me.clone(), "vis")?;
    let ai_state = c.get(me.clone(), "aiState")?;
    c.call(vis, "gotoAndStop", vec![ai_state.clone()])?;
    let label = if c.equal(ai_state.clone(), N(0.0)) || c.equal(ai_state.clone(), N(1.0)) {
        "stay"
    } else if c.equal(ai_state.clone(), N(2.0)) || c.equal(ai_state, N(4.0)) {
        "wake"
    } else if get_bool(c, &me, "stay")? || get_bool(c, &me, "levit")? {
        "walk"
    } else {
        "jump"
    };
    set_anim_state(c, &me, label)?;
    Ok(U)
}

// @as3 ported fe.unit.UnitMsp.jump | Apply vertical jump velocity when spider-bot is grounded.
pub(crate) fn unit_msp_jump(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let mult = arg_num(c, args, 0, 1.0);
    if get_bool(c, &me, "stay")? {
        let jump_dy = get_num(c, &me, "jumpdy")?;
        set_prop(c, &me, "dy", N(creature_jump_dy(jump_dy, mult)))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitMsp.setLevel | Scale spider-bot level, HP, damage, and observation.
pub(crate) fn unit_msp_set_level(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let delta = arg_i32(c, args, 0, 0) as f64;
    let mut level = get_num(c, &me, "level")? + delta;
    set_prop(c, &me, "level", N(level))?;
    if level < 0.0 {
        level = 0.0;
        set_prop(c, &me, "level", N(0.0))?;
    }
    let scaled_hp = N(scale_by_level(get_num(c, &me, "hp")?, level, 0.12));
    set_prop(c, &me, "maxhp", scaled_hp.clone())?;
    set_prop(c, &me, "hp", scaled_hp)?;
    let scaled_dam = scale_by_level(get_num(c, &me, "dam")?, level, 0.2);
    set_prop(c, &me, "dam", N(scaled_dam))?;
    let observ = get_num(c, &me, "observ")?;
    let roll = c.random();
    set_prop(c, &me, "observ", N(observ + msp_observ_gain(delta, roll)))?;
    Ok(U)
}

// @as3 ported fe.unit.UnitNPC.animate | Trigger periodic idle moves and fly/stay state transitions.
pub(crate) fn unit_npc_animate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let t_anim = get_num(c, &me, "t_anim")?;
    if t_anim > 0.0 {
        set_prop(c, &me, "t_anim", N(t_anim - 1.0))?;
    } else {
        let r_delay = c.random();
        set_prop(c, &me, "t_anim", N(npc_anim_delay(r_delay)))?;
        let r_frame = c.random();
        let frame = npc_move_frame(r_frame);
        let res = (|| -> Result<()> {
            let osn = c.get(c.get(me.clone(), "vis")?, "osn")?;
            c.call(osn, "gotoAndPlay", vec![S(format!("move{frame}"))])?;
            Ok(())
        })();
        ignore_flow_error(res)?;
    }
    if get_bool(c, &me, "animFly")? {
        let res = (|| -> Result<()> {
            let label = if get_bool(c, &me, "isFly")? {
                "fly"
            } else {
                "stay"
            };
            set_anim_state(c, &me, label)
        })();
        ignore_flow_error(res)?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitNPC.hide | Deactivate NPC interaction and hide unit and weapon visuals.
pub(crate) fn unit_npc_hide(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let inter = c.get(me.clone(), "inter")?;
    set_prop(c, &inter, "active", B(false))?;
    set_prop(c, &me, "isVis", B(false))?;
    let vis = c.get(me.clone(), "vis")?;
    if c.truth(vis.clone()) {
        set_prop(c, &vis, "visible", B(false))?;
    }
    let weapon = c.get(me.clone(), "currentWeapon")?;
    if c.truth(weapon.clone()) {
        let weapon_vis = c.get(weapon, "vis")?;
        set_prop(c, &weapon_vis, "visible", B(false))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitPet.setLevel | Scale pet stats and preserve HP ratio for phoenix, owl, or moon.
pub(crate) fn unit_pet_set_level(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let level = (arg_i32(c, args, 0, 1) as f64) - 1.0;
    set_prop(c, &me, "level", N(level))?;
    let hp_ratio = get_num(c, &me, "hp")? / get_num(c, &me, "maxhp")?;
    let id = c.get(me.clone(), "id")?;
    if c.equal(id.clone(), s("phoenix")) {
        apply_pet_stats(
            c,
            &me,
            "petHP",
            0.12,
            "petDam",
            "petSkin",
            "petVulner",
            level,
        )?;
    } else if c.equal(id.clone(), s("owl")) {
        apply_pet_stats(
            c,
            &me,
            "owlHP",
            0.1,
            "owlDam",
            "owlSkin",
            "owlVulner",
            level,
        )?;
    } else if c.equal(id, s("moon")) {
        let gg = c.get(me.clone(), "gg")?;
        let pers = c.get(gg.clone(), "pers")?;
        let spell_power = get_num(c, &gg, "spellPower")?;
        let max_hp = scale_by_level(get_num(c, &pers, "moonHP")?, level, 0.1) * spell_power;
        set_prop(c, &me, "maxhp", N(max_hp))?;
        let dam = scale_by_level(get_num(c, &pers, "moonDam")?, level, 0.1) * spell_power;
        set_prop(c, &me, "dam", N(dam))?;
    }
    let final_max_hp = get_num(c, &me, "maxhp")?;
    set_prop(c, &me, "hp", N(hp_ratio * final_max_hp))?;
    Ok(U)
}

// @as3 ported fe.unit.UnitPet.setWeaponPos | Position pet weapon and magic anchors from species offset.
pub(crate) fn unit_pet_set_weapon_pos(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let (ox, oy) = pet_weapon_offset(c.equal(c.get(me.clone(), "id")?, s("phoenix")));
    let wx = N(get_num(c, &me, "X")? + ox * get_num(c, &me, "storona")?);
    set_prop(c, &me, "weaponX", wx.clone())?;
    let wy = N(get_num(c, &me, "Y")? - oy);
    set_prop(c, &me, "weaponY", wy.clone())?;
    set_prop(c, &me, "magicX", wx)?;
    set_prop(c, &me, "magicY", wy)?;
    Ok(U)
}

// @as3 ported fe.unit.UnitRaider.jump | Schedule next jump and apply ground, wall, or swim impulse.
pub(crate) fn unit_raider_jump(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let mult = arg_num(c, args, 0, 1.0);
    set_ai_jump_cooldown(c, &me)?;
    if get_bool(c, &me, "stay")? || get_bool(c, &me, "isLaz")? {
        let jump_dy = get_num(c, &me, "jumpdy")?;
        set_prop(c, &me, "dy", N(creature_jump_dy(jump_dy, mult)))?;
        set_prop(c, &me, "isLaz", N(0.0))?;
    }
    if get_bool(c, &me, "stay")? {
        let dx = get_num(c, &me, "dx")?;
        let new_dx = if c.equal(c.get(me.clone(), "aiNapr")?, N(-1.0)) {
            dx * 0.8
        } else {
            let storona = get_num(c, &me, "storona")?;
            let accel = get_num(c, &me, "accel")?;
            directional_jump_dx(dx, storona, accel, 2.0)
        };
        set_prop(c, &me, "dx", N(new_dx))?;
    }
    apply_ai_plav_jump(c, &me)?;
    apply_swim_flap(c, &me)?;
    Ok(U)
}

// @as3 ported fe.unit.UnitSlime.setVisPos | Position slime sprite upright or inverted when clinging.
pub(crate) fn unit_slime_set_vis_pos(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let vis = c.get(me.clone(), "vis")?;
    if !c.truth(vis.clone()) {
        return Ok(U);
    }
    if c.equal(c.get(me.clone(), "aiState")?, N(1.0)) {
        set_prop(c, &vis, "rotation", N(180.0))?;
        set_prop(c, &vis, "x", c.get(me.clone(), "X")?)?;
        let y = get_num(c, &me, "Y")?;
        set_prop(c, &vis, "y", N(y - 40.0))?;
    } else {
        set_prop(c, &vis, "rotation", N(0.0))?;
        set_prop(c, &vis, "x", c.get(me.clone(), "X")?)?;
        set_prop(c, &vis, "y", c.get(me.clone(), "Y")?)?;
        set_prop(c, &vis, "scaleX", c.get(me.clone(), "storona")?)?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitSlime.setVis | Toggle slime visibility and visual alpha.
pub(crate) fn unit_slime_set_vis(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let visible = arg_bool(c, args, 0, false);
    set_prop(c, &me, "isVis", B(visible))?;
    let vis = c.get(me.clone(), "vis")?;
    set_prop(c, &vis, "visible", B(visible))?;
    set_prop(c, &vis, "alpha", N(if visible { 1.0 } else { 0.1 }))?;
    Ok(U)
}

// @as3 ported fe.unit.UnitSpectre.udarBullet | Ignore bullet hits by returning -1.
pub(crate) fn unit_spectre_udar_bullet(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(N(-1.0))
}

// @as3 ported fe.unit.UnitSpectre.animate | Smooth spectre lean angle toward horizontal velocity.
pub(crate) fn unit_spectre_animate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let br = get_num(c, &me, "br")?;
    let dx = get_num(c, &me, "dx")?;
    let next_br = spectre_next_br(br, dx);
    set_prop(c, &me, "br", N(next_br))?;
    let osn = c.get(c.get(me.clone(), "vis")?, "osn")?;
    let storona = get_num(c, &me, "storona")?;
    set_prop(c, &osn, "rotation", N(next_br * storona))?;
    Ok(U)
}

// @as3 ported fe.unit.UnitZombie.setWeaponPos | Position zombie weapon anchor relative to body facing.
pub(crate) fn unit_zombie_set_weapon_pos(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let wx = get_num(c, &me, "X")? + get_num(c, &me, "storona")? * 30.0;
    set_prop(c, &me, "weaponX", N(wx))?;
    let wy = get_num(c, &me, "Y")? - get_num(c, &me, "scY")? * 0.8;
    set_prop(c, &me, "weaponY", N(wy))?;
    Ok(U)
}

// @as3 ported fe.unit.UnitZombie.command | Surface a buried digger zombie into attack state.
pub(crate) fn unit_zombie_command(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if get_num(c, &me, "digger")? >= 2.0 {
        set_prop(c, &me, "digger", N(1.0))?;
        set_prop(c, &me, "aiState", N(6.0))?;
        set_prop(c, &me, "aiTCh", N(24.0))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitZombie.jump | Jump from ground with randomized cooldown or swim upward.
pub(crate) fn unit_zombie_jump(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let mult = arg_num(c, args, 0, 1.0);
    if get_bool(c, &me, "stay")? {
        let jump_dy = get_num(c, &me, "jumpdy")?;
        set_prop(c, &me, "dy", N(creature_jump_dy(jump_dy, mult)))?;
        set_ai_jump_cooldown(c, &me)?;
    } else {
        apply_swim_flap(c, &me)?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitZombie.zakop | Bury zombie underground and configure digger senses.
pub(crate) fn unit_zombie_zakop(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    set_prop(c, &me, "knocked", N(0.0))?;
    set_prop(c, &me, "aiState", N(5.0))?;
    set_prop(c, &me, "scY", N(0.0))?;
    set_prop(c, &me, "Y1", c.get(me.clone(), "Y2")?)?;
    set_prop(c, &me, "overLook", B(true))?;
    set_prop(c, &me, "levitPoss", B(false))?;
    set_prop(c, &me, "activateTrap", N(0.0))?;
    set_prop(c, &me, "stealthMult", N(0.0))?;
    set_prop(c, &me, "invis", B(true))?;
    set_prop(c, &me, "fixed", B(true))?;

    let digger = c.get(me.clone(), "digger")?;
    if c.equal(digger.clone(), N(1.0)) {
        let (vision, ear) = zombie_dig_senses(1.0);
        set_prop(c, &me, "vision", N(vision))?;
        set_prop(c, &me, "ear", N(ear))?;
    } else if c.equal(digger, N(2.0)) {
        let (vision, ear) = zombie_dig_senses(2.0);
        set_prop(c, &me, "vision", N(vision))?;
        set_prop(c, &me, "ear", N(ear))?;
    } else {
        let (vision, ear) = zombie_dig_senses(0.0);
        set_prop(c, &me, "ear", N(ear))?;
        set_prop(c, &me, "vision", N(vision))?;
    }

    let vlight = c.get(me.clone(), "vlight")?;
    if c.truth(vlight.clone()) {
        set_prop(c, &vlight, "alpha", N(0.0))?;
        set_prop(c, &vlight, "y", N(0.0))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitZombie.superSilaVse | End zombie superpower and restore modified stats or teleUnit.
pub(crate) fn unit_zombie_super_sila_vse(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    set_prop(c, &me, "super_on", B(false))?;
    let tip = c.get(me.clone(), "superSilaTip")?;
    if c.equal(tip.clone(), N(1.0)) {
        let max_speed = get_num(c, &me, "vJump")? + 3.0;
        set_prop(c, &me, "maxSpeed", N(max_speed))?;
        set_prop(c, &me, "grav", N(1.0))?;
    } else if c.equal(tip.clone(), N(2.0)) || c.equal(tip.clone(), N(7.0)) {
        let tele_unit = c.get(me.clone(), "teleUnit")?;
        if c.truth(tele_unit.clone()) && c.equal(c.get(tele_unit.clone(), "levit")?, N(2.0)) {
            set_prop(c, &tele_unit, "levit", N(0.0))?;
        }
        set_prop(c, &me, "teleUnit", Null)?;
    } else if c.equal(tip, N(5.0)) {
        set_prop(c, &me, "radioactiv", c.get(me.clone(), "radMin")?)?;
        set_prop(c, &me, "radrad", c.get(me.clone(), "radradMin")?)?;
    }
    Ok(U)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native::test_util::{
        assert_same_prop, assert_same_result, call_legacy, snapshot_props,
    };

    fn pair_runtimes(seed: u64) -> (Runtime, Runtime) {
        let noop = |_c: &Runtime, _o: V, _n: &str, _a: &[V]| Ok(U);
        (Runtime::new(seed, noop), Runtime::new(seed, noop))
    }

    fn setup_world_tele(c: &Runtime, tele_enemy: V) {
        let pers = c.object(&[("teleEnemy", tele_enemy)]);
        let w = c.object(&[("pers", pers)]);
        c.set(c.class("World"), "w", w).unwrap();
    }

    #[test]
    fn pure_helpers_behave_as_expected() {
        assert_eq!(as3_round(2.5), 3.0);
        assert_eq!(as3_round(-1.5), -1.0);
        assert!(as3_min(f64::NAN, 5.0).is_nan());
        assert!(as3_min(5.0, f64::NAN).is_nan());
        assert_eq!(as3_min(3.0, 9.0), 3.0);
        assert_eq!(random_jitter(0.0), 0.9);
        assert_eq!(random_jitter(0.5), 1.0);
        assert_eq!(ai_jump_cooldown(0.0), 30.0);
        assert_eq!(ai_jump_cooldown(0.99), 79.0);
        assert_eq!(creature_jump_dy(10.0, 1.5), -15.0);
        assert_eq!(directional_jump_dx(2.0, -1.0, 0.5, 5.0), -0.5);
        assert_eq!(fish_jump_dx(10.0, 0.5), 0.0);
        assert_eq!(fish_jump_dx(10.0, 1.0), 2.5);
        assert_eq!(wall_mid_y(100.0, 40.0), 80.0);
        assert!((arm_rotation_deg(std::f64::consts::PI, 1.0) - 180.0).abs() < 1e-9);
        assert!((arm_rotation_deg(0.0, -1.0) - 180.0).abs() < 1e-9);
        assert_eq!(scale_by_level(100.0, 5.0, 0.12), 160.0);
        assert_eq!(msp_observ_gain(10.0, 0.5), 6.0);
        assert_eq!(msp_observ_gain(100.0, 0.5), 15.0);
        assert!(msp_observ_gain(f64::NAN, 0.5).is_nan());
        assert_eq!(npc_anim_delay(0.0), 150.0);
        assert_eq!(npc_anim_delay(0.5), 250.0);
        assert_eq!(npc_move_frame(0.0), 1);
        assert_eq!(npc_move_frame(0.9), 2);
        assert_eq!(npc_move_frame(f64::NAN), 0);
        assert_eq!(pet_weapon_offset(true), (15.0, 20.0));
        assert_eq!(pet_weapon_offset(false), (11.0, 18.0));
        assert_eq!(spectre_next_br(0.0, 4.0), 4.0);
        assert_eq!(spectre_next_br(8.0, 1.0), 7.0);
        assert_eq!(zombie_dig_senses(1.0), (0.75, 0.2));
        assert_eq!(zombie_dig_senses(2.0), (0.0, 1.8));
        assert_eq!(zombie_dig_senses(0.0), (0.0, 0.0));
        assert_eq!(bat_anim_label(true, true, true), "die");
        assert_eq!(bat_anim_label(false, true, true), "stay");
        assert_eq!(bat_anim_label(false, false, true), "attack");
        assert_eq!(bat_anim_label(false, false, false), "fly");
        assert_eq!(
            alicorn_weapon_xy(10.0, 20.0, 3.0, 4.0, 5.0, 6.0, -1.0),
            (2.0, 30.0)
        );
    }

    #[test]
    fn unit_alicorn_methods_match_legacy() {
        // setWeaponPos
        for (storona, f_val, args, label) in [
            (N(1.0), N(2.9), vec![], "facing right floor"),
            (N(-1.0), N(0.1), vec![N(3.0)], "facing left arg"),
            (N(1.0), N(0.0), vec![s("bad")], "zero frame bad arg"),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let make_unit = |c: &Runtime| {
                let entry0 = c.object(&[("x", N(4.0)), ("y", N(-3.0)), ("r", N(0.5))]);
                let entry2 = c.object(&[("x", N(10.0)), ("y", N(5.0)), ("r", s("1.2"))]);
                let w_frames = c.object(&[("0", entry0), ("2", entry2)]);
                let w_pos = c.object(&[("idle", w_frames)]);
                let anim = c.object(&[("id", s("idle")), ("f", f_val.clone())]);
                let anims = c.object(&[("stand", anim)]);
                let vis_bmp = c.object(&[("x", N(-2.0)), ("y", N(7.0))]);
                c.object(&[
                    ("wPos", w_pos),
                    ("anims", anims),
                    ("animState", s("stand")),
                    ("visBmp", vis_bmp),
                    ("X", N(100.0)),
                    ("Y", N(200.0)),
                    ("storona", storona.clone()),
                ])
            };
            let un = make_unit(&cn);
            let ul = make_unit(&cl);
            assert_same_result(
                &unit_alicorn_set_weapon_pos(&cn, un.clone(), &args),
                &call_legacy(&cl, "UnitAlicorn", "setWeaponPos", ul.clone(), &args),
                label,
            );
            for key in ["magicX", "weaponX", "magicY", "weaponY", "weaponR"] {
                assert_same_prop(&cn, &un, &cl, &ul, key, label);
            }
        }

        // jump
        for (is_fly, args, label) in [
            (B(false), vec![], "grounded default"),
            (B(false), vec![N(1.5)], "grounded mult"),
            (B(true), vec![N(2.0)], "already flying"),
            (Null, vec![N(f64::NAN)], "null isFly nan mult"),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let un = cn.object(&[
                ("isFly", is_fly.clone()),
                ("jumpdy", N(12.0)),
                ("dy", N(3.0)),
            ]);
            let ul = cl.object(&[("isFly", is_fly), ("jumpdy", N(12.0)), ("dy", N(3.0))]);
            assert_same_result(
                &unit_alicorn_jump(&cn, un.clone(), &args),
                &call_legacy(&cl, "UnitAlicorn", "jump", ul.clone(), &args),
                label,
            );
            assert_eq!(
                snapshot_props(&cn, &un),
                snapshot_props(&cl, &ul),
                "{label}"
            );
        }

        // castNomater
        let (cn, cl) = pair_runtimes(1);
        let un = cn.object(&[
            ("mater", B(true)),
            ("t_nomater", N(9.0)),
            ("tNomater", N(45.0)),
        ]);
        let ul = cl.object(&[
            ("mater", B(true)),
            ("t_nomater", N(9.0)),
            ("tNomater", N(45.0)),
        ]);
        assert_same_result(
            &unit_alicorn_cast_nomater(&cn, un.clone(), &[]),
            &call_legacy(&cl, "UnitAlicorn", "castNomater", ul.clone(), &[]),
            "UnitAlicorn.castNomater",
        );
        assert_eq!(snapshot_props(&cn, &un), snapshot_props(&cl, &ul));

        // superSilaVse
        for tip in [N(1.0), N(2.0), s("1"), Null] {
            let (cn, cl) = pair_runtimes(1);
            let un = cn.object(&[
                ("superSilaTip", tip.clone()),
                ("superInvis", B(true)),
                ("isVis", B(false)),
            ]);
            let ul = cl.object(&[
                ("superSilaTip", tip),
                ("superInvis", B(true)),
                ("isVis", B(false)),
            ]);
            assert_same_result(
                &unit_alicorn_super_sila_vse(&cn, un.clone(), &[]),
                &call_legacy(&cl, "UnitAlicorn", "superSilaVse", ul.clone(), &[]),
                "UnitAlicorn.superSilaVse",
            );
            assert_eq!(snapshot_props(&cn, &un), snapshot_props(&cl, &ul));
        }

        // upTeleObj & dropTeleObj
        for (is_player, has_vis, tr, tele_enemy, label) in [
            (false, true, N(1.0), N(11.0), "box with vis"),
            (false, false, N(1.0), N(11.0), "box without vis"),
            (true, true, N(2.0), s("9"), "player tr=2 raw"),
            (true, true, N(1.0), N(11.0), "player tr=1 half int"),
        ] {
            let (cn, cl) = pair_runtimes(1);
            setup_world_tele(&cn, tele_enemy.clone());
            setup_world_tele(&cl, tele_enemy);
            let make_setup = |c: &Runtime| {
                let target_class = if is_player { "UnitPlayer" } else { "Box" };
                let target = c.instance(target_class);
                let vis = if has_vis {
                    c.object(&[("filters", c.array(vec![]))])
                } else {
                    Null
                };
                c.set(target.clone(), "vis", vis.clone()).unwrap();
                let unit = c.object(&[
                    ("teleFilter", s("glow")),
                    ("fraction", N(3.0)),
                    ("tr", tr.clone()),
                ]);
                (unit, target, vis)
            };
            let (un, tn, vn) = make_setup(&cn);
            let (ul, tl, vl) = make_setup(&cl);
            assert_same_result(
                &unit_alicorn_up_tele_obj(&cn, un.clone(), std::slice::from_ref(&tn)),
                &call_legacy(
                    &cl,
                    "UnitAlicorn",
                    "upTeleObj",
                    ul.clone(),
                    std::slice::from_ref(&tl),
                ),
                label,
            );
            assert_same_prop(&cn, &tn, &cl, &tl, "fracLevit", label);
            assert_same_prop(&cn, &tn, &cl, &tl, "levit", label);
            if has_vis {
                let fn_v = cn.get(vn.clone(), "filters").unwrap();
                let fl_v = cl.get(vl.clone(), "filters").unwrap();
                assert_eq!(
                    cn.items(fn_v, true).unwrap(),
                    cl.items(fl_v, true).unwrap(),
                    "{label} up filters"
                );
            }
            assert_same_result(
                &unit_alicorn_drop_tele_obj(&cn, un.clone(), &[]),
                &call_legacy(&cl, "UnitAlicorn", "dropTeleObj", ul.clone(), &[]),
                label,
            );
            assert_same_prop(&cn, &tn, &cl, &tl, "levit", label);
            assert_same_prop(&cn, &un, &cl, &ul, "teleObj", label);
            if has_vis {
                let fn_v = cn.get(vn, "filters").unwrap();
                let fl_v = cl.get(vl, "filters").unwrap();
                assert_eq!(
                    cn.items(fn_v, true).unwrap(),
                    cl.items(fl_v, true).unwrap(),
                    "{label} drop filters"
                );
            }
        }

        // upTeleObj null/undefined & dropTeleObj null
        for args in [vec![], vec![Null], vec![U]] {
            let (cn, cl) = pair_runtimes(1);
            let un = cn.object(&[("teleObj", Null)]);
            let ul = cl.object(&[("teleObj", Null)]);
            assert_same_result(
                &unit_alicorn_up_tele_obj(&cn, un.clone(), &args),
                &call_legacy(&cl, "UnitAlicorn", "upTeleObj", ul.clone(), &args),
                "UnitAlicorn.upTeleObj nullish",
            );
            assert_same_result(
                &unit_alicorn_drop_tele_obj(&cn, un.clone(), &[]),
                &call_legacy(&cl, "UnitAlicorn", "dropTeleObj", ul.clone(), &[]),
                "UnitAlicorn.dropTeleObj null",
            );
            assert_eq!(snapshot_props(&cn, &un), snapshot_props(&cl, &ul));
        }
    }

    #[test]
    fn unit_ant_and_monstrik_match_legacy() {
        // UnitAnt.setVisPos
        for (has_vis, is_laz, label) in [
            (false, N(0.0), "no vis"),
            (true, N(0.0), "floor"),
            (true, N(1.0), "right wall"),
            (true, N(-1.0), "left wall"),
            (true, N(2.0), "other"),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let vn = if has_vis { cn.object(&[]) } else { Null };
            let vl = if has_vis { cl.object(&[]) } else { Null };
            let make_ant = |c: &Runtime, vis: V| {
                c.object(&[
                    ("vis", vis),
                    ("isLaz", is_laz.clone()),
                    ("X", N(50.0)),
                    ("X1", N(30.0)),
                    ("X2", N(70.0)),
                    ("Y", N(120.0)),
                    ("scY", N(40.0)),
                    ("storona", N(-1.0)),
                    ("vstorona", N(1.0)),
                ])
            };
            let un = make_ant(&cn, vn.clone());
            let ul = make_ant(&cl, vl.clone());
            assert_same_result(
                &unit_ant_set_vis_pos(&cn, un, &[]),
                &call_legacy(&cl, "UnitAnt", "setVisPos", ul, &[]),
                label,
            );
            assert_eq!(
                snapshot_props(&cn, &vn),
                snapshot_props(&cl, &vl),
                "{label}"
            );
        }

        // UnitAnt.jump & UnitMonstrik.jump
        type JumpFn = fn(&Runtime, V, &[V]) -> Result<V>;
        for &(class_name, native_fn) in &[
            ("UnitAnt", unit_ant_jump as JumpFn),
            ("UnitMonstrik", unit_monstrik_jump as JumpFn),
        ] {
            for (stay, is_plav, ai_plav, args, label) in [
                (B(true), B(false), B(false), vec![], "stay default"),
                (B(true), B(false), B(true), vec![N(1.5)], "stay + aiPlav"),
                (B(false), B(false), B(true), vec![N(2.0)], "air aiPlav"),
                (B(false), B(true), B(true), vec![N(2.0)], "swimming"),
                (
                    B(true),
                    B(true),
                    B(false),
                    vec![N(f64::NAN)],
                    "stay swim nan",
                ),
            ] {
                let (cn, cl) = pair_runtimes(1);
                let make_u = |c: &Runtime| {
                    c.object(&[
                        ("stay", stay.clone()),
                        ("isPlav", is_plav.clone()),
                        ("aiPlav", ai_plav.clone()),
                        ("jumpdy", N(10.0)),
                        ("dy", N(2.0)),
                        ("dx", N(1.0)),
                        ("storona", N(-1.0)),
                        ("accel", N(0.4)),
                        ("plavdy", N(3.5)),
                    ])
                };
                let un = make_u(&cn);
                let ul = make_u(&cl);
                let tag = format!("{class_name}.jump {label}");
                assert_same_result(
                    &native_fn(&cn, un.clone(), &args),
                    &call_legacy(&cl, class_name, "jump", ul.clone(), &args),
                    &tag,
                );
                assert_eq!(snapshot_props(&cn, &un), snapshot_props(&cl, &ul), "{tag}");
            }
        }
    }

    #[test]
    fn unit_bat_bloat_captive_match_legacy() {
        // UnitBat.animate
        for (sost, ai_state, anim_state) in [
            (N(2.0), N(0.0), s("fly")),
            (N(3.0), N(6.0), s("die")),
            (N(1.0), N(0.0), s("fly")),
            (N(1.0), N(6.0), s("stay")),
            (N(1.0), N(4.0), s("stay")),
            (N(1.0), N(4.0), s("fly")),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let on = cn.object(&[]);
            let ol = cl.object(&[]);
            let un = cn.object(&[
                ("sost", sost.clone()),
                ("aiState", ai_state.clone()),
                ("animState", anim_state.clone()),
                ("vis", cn.object(&[("osn", on.clone())])),
            ]);
            let ul = cl.object(&[
                ("sost", sost),
                ("aiState", ai_state),
                ("animState", anim_state),
                ("vis", cl.object(&[("osn", ol.clone())])),
            ]);
            assert_same_result(
                &unit_bat_animate(&cn, un.clone(), &[]),
                &call_legacy(&cl, "UnitBat", "animate", ul.clone(), &[]),
                "UnitBat.animate",
            );
            assert_eq!(snapshot_props(&cn, &un), snapshot_props(&cl, &ul));
            assert_eq!(snapshot_props(&cn, &on), snapshot_props(&cl, &ol));
        }

        // UnitBloat.animate & UnitCaptive.animate
        let (cn, cl) = pair_runtimes(1);
        let un = cn.object(&[]);
        let ul = cl.object(&[]);
        assert_same_result(
            &unit_bloat_animate(&cn, un.clone(), &[]),
            &call_legacy(&cl, "UnitBloat", "animate", ul.clone(), &[]),
            "UnitBloat.animate",
        );
        assert_same_result(
            &unit_captive_animate(&cn, un, &[]),
            &call_legacy(&cl, "UnitCaptive", "animate", ul, &[]),
            "UnitCaptive.animate",
        );

        // UnitBloatEmitter.setVisPos
        let (cn, cl) = pair_runtimes(1);
        let vn = cn.object(&[]);
        let vl = cl.object(&[]);
        let un = cn.object(&[("vis", vn.clone()), ("X", N(12.0)), ("Y", N(34.0))]);
        let ul = cl.object(&[("vis", vl.clone()), ("X", N(12.0)), ("Y", N(34.0))]);
        assert_same_result(
            &unit_bloat_emitter_set_vis_pos(&cn, un, &[]),
            &call_legacy(&cl, "UnitBloatEmitter", "setVisPos", ul, &[]),
            "UnitBloatEmitter.setVisPos",
        );
        assert_eq!(snapshot_props(&cn, &vn), snapshot_props(&cl, &vl));

        // UnitBloatEmitter.setNull
        for (sost, args, has_effects, label) in [
            (N(1.0), vec![B(true)], false, "active reset no effects"),
            (N(1.0), vec![B(true)], true, "active reset with effects"),
            (N(1.0), vec![B(false)], true, "active no reset"),
            (N(1.0), vec![], false, "active omitted"),
            (N(2.0), vec![B(true)], true, "inactive"),
        ] {
            let (cn, cl) = pair_runtimes(42);
            cn.set(cn.class("World"), "oduplenie", N(250.0)).unwrap();
            cl.set(cl.class("World"), "oduplenie", N(250.0)).unwrap();
            let en = if has_effects {
                cn.array(vec![cn.object(&[]), cn.object(&[])])
            } else {
                cn.array(vec![])
            };
            let el = if has_effects {
                cl.array(vec![cl.object(&[]), cl.object(&[])])
            } else {
                cl.array(vec![])
            };
            let un = cn.object(&[
                ("sost", sost.clone()),
                ("effects", en),
                ("disabled", B(true)),
                ("oduplenie", N(0.0)),
            ]);
            let ul = cl.object(&[
                ("sost", sost),
                ("effects", el),
                ("disabled", B(true)),
                ("oduplenie", N(0.0)),
            ]);
            assert_same_result(
                &unit_bloat_emitter_set_null(&cn, un.clone(), &args),
                &call_legacy(&cl, "UnitBloatEmitter", "setNull", ul.clone(), &args),
                label,
            );
            assert_same_prop(&cn, &un, &cl, &ul, "disabled", label);
            assert_same_prop(&cn, &un, &cl, &ul, "oduplenie", label);
            let eff_n = cn.get(un, "effects").unwrap();
            let eff_l = cl.get(ul, "effects").unwrap();
            assert_eq!(
                cn.items(eff_n, true).unwrap().len(),
                cl.items(eff_l, true).unwrap().len(),
                "{label} effects len"
            );
        }
    }

    #[test]
    fn unit_fish_hellhound_merc_match_legacy() {
        // UnitFish.animate
        for (sost, is_plav, ai_state, anim_state, label) in [
            (N(2.0), B(true), N(0.0), s("plav"), "dead"),
            (N(1.0), B(true), N(1.0), s("stay"), "swim plav"),
            (N(1.0), B(true), N(6.0), s("plav"), "swim attack"),
            (N(1.0), B(true), N(3.0), s("plav"), "swim run"),
            (N(1.0), B(false), N(6.0), s("run"), "land stay"),
            (N(1.0), B(true), N(f64::NAN), s("stay"), "nan aiState"),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let on = cn.object(&[]);
            let ol = cl.object(&[]);
            let un = cn.object(&[
                ("sost", sost.clone()),
                ("isPlav", is_plav.clone()),
                ("aiState", ai_state.clone()),
                ("animState", anim_state.clone()),
                ("dy", N(2.5)),
                ("vis", cn.object(&[("osn", on.clone())])),
            ]);
            let ul = cl.object(&[
                ("sost", sost),
                ("isPlav", is_plav),
                ("aiState", ai_state),
                ("animState", anim_state),
                ("dy", N(2.5)),
                ("vis", cl.object(&[("osn", ol.clone())])),
            ]);
            assert_same_result(
                &unit_fish_animate(&cn, un.clone(), &[]),
                &call_legacy(&cl, "UnitFish", "animate", ul.clone(), &[]),
                label,
            );
            assert_same_prop(&cn, &un, &cl, &ul, "animState", label);
            assert_eq!(
                snapshot_props(&cn, &on),
                snapshot_props(&cl, &ol),
                "{label}"
            );
        }

        // UnitFish.jump
        for stay in [B(true), B(false)] {
            let (cn, cl) = pair_runtimes(77);
            let un = cn.object(&[
                ("stay", stay.clone()),
                ("jumpdy", N(14.0)),
                ("dx", N(1.0)),
                ("dy", N(2.0)),
            ]);
            let ul = cl.object(&[
                ("stay", stay),
                ("jumpdy", N(14.0)),
                ("dx", N(1.0)),
                ("dy", N(2.0)),
            ]);
            assert_same_result(
                &unit_fish_jump(&cn, un.clone(), &[]),
                &call_legacy(&cl, "UnitFish", "jump", ul.clone(), &[]),
                "UnitFish.jump",
            );
            assert_eq!(snapshot_props(&cn, &un), snapshot_props(&cl, &ul));
        }

        // UnitHellhound.jump
        for (stay, is_laz, is_plav, args, label) in [
            (B(true), N(0.0), B(false), vec![], "stay default"),
            (B(false), N(1.0), B(false), vec![N(1.2)], "climbing"),
            (B(false), N(0.0), B(true), vec![N(1.2)], "swim"),
            (B(false), N(0.0), B(false), vec![N(1.2)], "air no-op"),
        ] {
            let (cn, cl) = pair_runtimes(13);
            let make_h = |c: &Runtime| {
                c.object(&[
                    ("stay", stay.clone()),
                    ("isLaz", is_laz.clone()),
                    ("isPlav", is_plav.clone()),
                    ("jumpdy", N(15.0)),
                    ("plavdy", N(4.0)),
                    ("dy", N(1.0)),
                    ("aiJump", N(0.0)),
                ])
            };
            let un = make_h(&cn);
            let ul = make_h(&cl);
            assert_same_result(
                &unit_hellhound_jump(&cn, un.clone(), &args),
                &call_legacy(&cl, "UnitHellhound", "jump", ul.clone(), &args),
                label,
            );
            assert_eq!(
                snapshot_props(&cn, &un),
                snapshot_props(&cl, &ul),
                "{label}"
            );
        }

        // UnitMerc.setVisPos
        for (has_vis, has_arm, has_weapon, storona, label) in [
            (true, true, true, N(1.0), "full right"),
            (true, true, true, N(-1.0), "full left"),
            (true, true, false, N(1.0), "no weapon"),
            (false, false, false, N(1.0), "no vis no arm"),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let make_m = |c: &Runtime| {
                let vis = if has_vis { c.object(&[]) } else { Null };
                let arm = if has_arm { c.object(&[]) } else { Null };
                let weapon = if has_weapon {
                    c.object(&[("rot", N(0.5))])
                } else {
                    Null
                };
                let unit = c.object(&[
                    ("vis", vis.clone()),
                    ("arm", arm.clone()),
                    ("currentWeapon", weapon),
                    ("X", N(20.0)),
                    ("Y", N(40.0)),
                    ("storona", storona.clone()),
                ]);
                (unit, vis, arm)
            };
            let (un, vn, an) = make_m(&cn);
            let (ul, vl, al) = make_m(&cl);
            assert_same_result(
                &unit_merc_set_vis_pos(&cn, un, &[]),
                &call_legacy(&cl, "UnitMerc", "setVisPos", ul, &[]),
                label,
            );
            assert_eq!(
                snapshot_props(&cn, &vn),
                snapshot_props(&cl, &vl),
                "{label} vis"
            );
            assert_eq!(
                snapshot_props(&cn, &an),
                snapshot_props(&cl, &al),
                "{label} arm"
            );
        }
    }

    #[test]
    fn unit_msp_and_npc_match_legacy() {
        // UnitMsp.setVisPos
        for (has_vis, cep, label) in [
            (false, N(0.0), "no vis"),
            (true, N(0.0), "floor"),
            (true, N(1.0), "ceiling"),
            (true, N(2.0), "left wall"),
            (true, N(3.0), "right wall"),
            (true, N(9.0), "unknown cep"),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let vn = if has_vis { cn.object(&[]) } else { Null };
            let vl = if has_vis { cl.object(&[]) } else { Null };
            let make_m = |c: &Runtime, vis: V| {
                c.object(&[
                    ("vis", vis),
                    ("cep", cep.clone()),
                    ("X", N(10.0)),
                    ("X1", N(5.0)),
                    ("X2", N(15.0)),
                    ("Y", N(100.0)),
                    ("Y1", N(60.0)),
                    ("scY", N(30.0)),
                    ("storona", N(-1.0)),
                ])
            };
            let un = make_m(&cn, vn.clone());
            let ul = make_m(&cl, vl.clone());
            assert_same_result(
                &unit_msp_set_vis_pos(&cn, un, &[]),
                &call_legacy(&cl, "UnitMsp", "setVisPos", ul, &[]),
                label,
            );
            assert_eq!(
                snapshot_props(&cn, &vn),
                snapshot_props(&cl, &vl),
                "{label}"
            );
        }

        // UnitMsp.animate
        for (ai_state, stay, levit, anim_state, label) in [
            (N(0.0), B(false), B(false), s("walk"), "stay 0"),
            (N(1.0), B(false), B(false), s("stay"), "stay 1 same"),
            (N(2.0), B(false), B(false), s("stay"), "wake 2"),
            (N(4.0), B(false), B(false), s("stay"), "wake 4"),
            (N(3.0), B(true), B(false), s("stay"), "walk stay"),
            (N(3.0), B(false), B(true), s("stay"), "walk levit"),
            (N(3.0), B(false), B(false), s("walk"), "jump"),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let on = cn.object(&[]);
            let ol = cl.object(&[]);
            let vn = cn.object(&[("osn", on.clone())]);
            let vl = cl.object(&[("osn", ol.clone())]);
            let un = cn.object(&[
                ("vis", vn.clone()),
                ("aiState", ai_state.clone()),
                ("stay", stay.clone()),
                ("levit", levit.clone()),
                ("animState", anim_state.clone()),
            ]);
            let ul = cl.object(&[
                ("vis", vl.clone()),
                ("aiState", ai_state),
                ("stay", stay),
                ("levit", levit),
                ("animState", anim_state),
            ]);
            assert_same_result(
                &unit_msp_animate(&cn, un.clone(), &[]),
                &call_legacy(&cl, "UnitMsp", "animate", ul.clone(), &[]),
                label,
            );
            assert_same_prop(&cn, &un, &cl, &ul, "animState", label);
            assert_eq!(
                snapshot_props(&cn, &vn),
                snapshot_props(&cl, &vl),
                "{label} vis"
            );
            assert_eq!(
                snapshot_props(&cn, &on),
                snapshot_props(&cl, &ol),
                "{label} osn"
            );
        }

        // UnitMsp.jump
        for (stay, args) in [
            (B(true), vec![]),
            (B(true), vec![N(2.0)]),
            (B(false), vec![N(2.0)]),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let un = cn.object(&[("stay", stay.clone()), ("jumpdy", N(9.0)), ("dy", N(0.0))]);
            let ul = cl.object(&[("stay", stay), ("jumpdy", N(9.0)), ("dy", N(0.0))]);
            assert_same_result(
                &unit_msp_jump(&cn, un.clone(), &args),
                &call_legacy(&cl, "UnitMsp", "jump", ul.clone(), &args),
                "UnitMsp.jump",
            );
            assert_eq!(snapshot_props(&cn, &un), snapshot_props(&cl, &ul));
        }

        // UnitMsp.setLevel
        for (level, args, label) in [
            (N(1.0), vec![N(3.0)], "positive delta"),
            (N(1.0), vec![N(-5.0)], "clamp negative"),
            (N(2.0), vec![], "omitted delta"),
            (N(f64::NAN), vec![N(1.0)], "nan level"),
        ] {
            let (cn, cl) = pair_runtimes(55);
            let make_m = |c: &Runtime| {
                c.object(&[
                    ("level", level.clone()),
                    ("hp", N(100.0)),
                    ("maxhp", N(100.0)),
                    ("dam", N(20.0)),
                    ("observ", N(5.0)),
                ])
            };
            let un = make_m(&cn);
            let ul = make_m(&cl);
            assert_same_result(
                &unit_msp_set_level(&cn, un.clone(), &args),
                &call_legacy(&cl, "UnitMsp", "setLevel", ul.clone(), &args),
                label,
            );
            assert_eq!(
                snapshot_props(&cn, &un),
                snapshot_props(&cl, &ul),
                "{label}"
            );
        }

        // UnitNPC.animate (normal + caught Flow::Error paths)
        for (t_anim, anim_fly, is_fly, has_vis, anim_state, label) in [
            (
                N(5.0),
                B(false),
                B(false),
                true,
                s("stay"),
                "decrement timer",
            ),
            (
                N(0.0),
                B(true),
                B(true),
                true,
                s("stay"),
                "trigger move and fly",
            ),
            (
                N(0.0),
                B(true),
                B(false),
                true,
                s("fly"),
                "trigger move and stay",
            ),
            (
                N(0.0),
                B(true),
                B(true),
                false,
                s("stay"),
                "swallow missing vis error",
            ),
        ] {
            let (cn, cl) = pair_runtimes(21);
            let on = cn.object(&[]);
            let ol = cl.object(&[]);
            let vn = if has_vis {
                cn.object(&[("osn", on.clone())])
            } else {
                Null
            };
            let vl = if has_vis {
                cl.object(&[("osn", ol.clone())])
            } else {
                Null
            };
            let make_n = |c: &Runtime, vis: V| {
                c.object(&[
                    ("t_anim", t_anim.clone()),
                    ("animFly", anim_fly.clone()),
                    ("isFly", is_fly.clone()),
                    ("animState", anim_state.clone()),
                    ("vis", vis),
                ])
            };
            let un = make_n(&cn, vn);
            let ul = make_n(&cl, vl);
            assert_same_result(
                &unit_npc_animate(&cn, un.clone(), &[]),
                &call_legacy(&cl, "UnitNPC", "animate", ul.clone(), &[]),
                label,
            );
            assert_same_prop(&cn, &un, &cl, &ul, "t_anim", label);
            assert_same_prop(&cn, &un, &cl, &ul, "animState", label);
            if has_vis {
                assert_eq!(
                    snapshot_props(&cn, &on),
                    snapshot_props(&cl, &ol),
                    "{label} osn"
                );
            }
        }

        // UnitNPC.hide
        for (has_vis, has_weapon) in [(true, true), (false, false), (true, false)] {
            let (cn, cl) = pair_runtimes(1);
            let make_n = |c: &Runtime| {
                let inter = c.object(&[("active", B(true))]);
                let vis = if has_vis {
                    c.object(&[("visible", B(true))])
                } else {
                    Null
                };
                let w_vis = c.object(&[("visible", B(true))]);
                let weapon = if has_weapon {
                    c.object(&[("vis", w_vis.clone())])
                } else {
                    Null
                };
                let unit = c.object(&[
                    ("inter", inter.clone()),
                    ("isVis", B(true)),
                    ("vis", vis.clone()),
                    ("currentWeapon", weapon),
                ]);
                (unit, inter, vis, w_vis)
            };
            let (un, in_, vn, wn) = make_n(&cn);
            let (ul, il, vl, wl) = make_n(&cl);
            assert_same_result(
                &unit_npc_hide(&cn, un.clone(), &[]),
                &call_legacy(&cl, "UnitNPC", "hide", ul.clone(), &[]),
                "UnitNPC.hide",
            );
            assert_same_prop(&cn, &un, &cl, &ul, "isVis", "UnitNPC.hide");
            assert_eq!(snapshot_props(&cn, &in_), snapshot_props(&cl, &il));
            assert_eq!(snapshot_props(&cn, &vn), snapshot_props(&cl, &vl));
            if has_weapon {
                assert_eq!(snapshot_props(&cn, &wn), snapshot_props(&cl, &wl));
            }
        }
    }

    #[test]
    fn unit_pet_raider_slime_spectre_zombie_match_legacy() {
        // UnitPet.setLevel
        for (id, args, label) in [
            (s("phoenix"), vec![N(4.0)], "phoenix lv4"),
            (s("owl"), vec![N(3.0)], "owl lv3"),
            (s("moon"), vec![], "moon omitted"),
            (s("other"), vec![U], "other undefined"),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let make_p = |c: &Runtime| {
                let pers = c.object(&[
                    ("petHP", N(80.0)),
                    ("petDam", N(15.0)),
                    ("petSkin", s("p_skin")),
                    ("petVulner", N(0.8)),
                    ("owlHP", N(60.0)),
                    ("owlDam", N(10.0)),
                    ("owlSkin", s("o_skin")),
                    ("owlVulner", N(0.9)),
                    ("moonHP", N(50.0)),
                    ("moonDam", N(25.0)),
                ]);
                let gg = c.object(&[("pers", pers), ("spellPower", N(1.5))]);
                let weapon = c.object(&[("damage", N(0.0))]);
                let unit = c.object(&[
                    ("id", id.clone()),
                    ("hp", N(50.0)),
                    ("maxhp", N(100.0)),
                    ("gg", gg),
                    ("currentWeapon", weapon.clone()),
                ]);
                (unit, weapon)
            };
            let (un, wn) = make_p(&cn);
            let (ul, wl) = make_p(&cl);
            assert_same_result(
                &unit_pet_set_level(&cn, un.clone(), &args),
                &call_legacy(&cl, "UnitPet", "setLevel", ul.clone(), &args),
                label,
            );
            for key in ["level", "maxhp", "dam", "hp", "skin", "allVulnerMult"] {
                assert_same_prop(&cn, &un, &cl, &ul, key, label);
            }
            assert_eq!(
                snapshot_props(&cn, &wn),
                snapshot_props(&cl, &wl),
                "{label} weapon"
            );
        }

        // UnitPet.setWeaponPos
        for id in [s("phoenix"), s("owl")] {
            let (cn, cl) = pair_runtimes(1);
            let un = cn.object(&[
                ("id", id.clone()),
                ("X", N(40.0)),
                ("Y", N(90.0)),
                ("storona", N(-1.0)),
            ]);
            let ul = cl.object(&[
                ("id", id),
                ("X", N(40.0)),
                ("Y", N(90.0)),
                ("storona", N(-1.0)),
            ]);
            assert_same_result(
                &unit_pet_set_weapon_pos(&cn, un.clone(), &[N(1.0)]),
                &call_legacy(&cl, "UnitPet", "setWeaponPos", ul.clone(), &[N(1.0)]),
                "UnitPet.setWeaponPos",
            );
            assert_eq!(snapshot_props(&cn, &un), snapshot_props(&cl, &ul));
        }

        // UnitRaider.jump
        for (stay, is_laz, ai_napr, is_plav, ai_plav, args, label) in [
            (
                B(true),
                N(0.0),
                N(-1.0),
                B(false),
                B(false),
                vec![N(1.5)],
                "stay reverse",
            ),
            (
                B(true),
                N(1.0),
                N(1.0),
                B(false),
                B(true),
                vec![],
                "stay fwd aiPlav",
            ),
            (
                B(false),
                N(1.0),
                N(1.0),
                B(false),
                B(false),
                vec![N(0.5)],
                "climb",
            ),
            (
                B(false),
                N(0.0),
                N(1.0),
                B(true),
                B(true),
                vec![N(1.0)],
                "swim",
            ),
        ] {
            let (cn, cl) = pair_runtimes(88);
            let make_r = |c: &Runtime| {
                c.object(&[
                    ("stay", stay.clone()),
                    ("isLaz", is_laz.clone()),
                    ("aiNapr", ai_napr.clone()),
                    ("isPlav", is_plav.clone()),
                    ("aiPlav", ai_plav.clone()),
                    ("jumpdy", N(16.0)),
                    ("plavdy", N(3.0)),
                    ("dx", N(5.0)),
                    ("dy", N(1.0)),
                    ("storona", N(1.0)),
                    ("accel", N(0.6)),
                ])
            };
            let un = make_r(&cn);
            let ul = make_r(&cl);
            assert_same_result(
                &unit_raider_jump(&cn, un.clone(), &args),
                &call_legacy(&cl, "UnitRaider", "jump", ul.clone(), &args),
                label,
            );
            assert_eq!(
                snapshot_props(&cn, &un),
                snapshot_props(&cl, &ul),
                "{label}"
            );
        }

        // UnitSlime.setVisPos & setVis
        for (has_vis, ai_state) in [(false, N(0.0)), (true, N(1.0)), (true, N(0.0))] {
            let (cn, cl) = pair_runtimes(1);
            let vn = if has_vis { cn.object(&[]) } else { Null };
            let vl = if has_vis { cl.object(&[]) } else { Null };
            let un = cn.object(&[
                ("vis", vn.clone()),
                ("aiState", ai_state.clone()),
                ("X", N(30.0)),
                ("Y", N(100.0)),
                ("storona", N(-1.0)),
            ]);
            let ul = cl.object(&[
                ("vis", vl.clone()),
                ("aiState", ai_state),
                ("X", N(30.0)),
                ("Y", N(100.0)),
                ("storona", N(-1.0)),
            ]);
            assert_same_result(
                &unit_slime_set_vis_pos(&cn, un, &[]),
                &call_legacy(&cl, "UnitSlime", "setVisPos", ul, &[]),
                "UnitSlime.setVisPos",
            );
            assert_eq!(snapshot_props(&cn, &vn), snapshot_props(&cl, &vl));
        }
        for args in [vec![B(true)], vec![B(false)], vec![]] {
            let (cn, cl) = pair_runtimes(1);
            let vn = cn.object(&[]);
            let vl = cl.object(&[]);
            let un = cn.object(&[("vis", vn.clone())]);
            let ul = cl.object(&[("vis", vl.clone())]);
            assert_same_result(
                &unit_slime_set_vis(&cn, un.clone(), &args),
                &call_legacy(&cl, "UnitSlime", "setVis", ul.clone(), &args),
                "UnitSlime.setVis",
            );
            assert_same_prop(&cn, &un, &cl, &ul, "isVis", "UnitSlime.setVis");
            assert_eq!(snapshot_props(&cn, &vn), snapshot_props(&cl, &vl));
        }

        // UnitSpectre.udarBullet & animate
        let (cn, cl) = pair_runtimes(1);
        let on = cn.object(&[]);
        let ol = cl.object(&[]);
        let un = cn.object(&[
            ("br", N(4.0)),
            ("dx", N(2.5)),
            ("storona", N(-1.0)),
            ("vis", cn.object(&[("osn", on.clone())])),
        ]);
        let ul = cl.object(&[
            ("br", N(4.0)),
            ("dx", N(2.5)),
            ("storona", N(-1.0)),
            ("vis", cl.object(&[("osn", ol.clone())])),
        ]);
        assert_same_result(
            &unit_spectre_udar_bullet(&cn, un.clone(), &[Null, N(3.0)]),
            &call_legacy(
                &cl,
                "UnitSpectre",
                "udarBullet",
                ul.clone(),
                &[Null, N(3.0)],
            ),
            "UnitSpectre.udarBullet",
        );
        assert_same_result(
            &unit_spectre_animate(&cn, un.clone(), &[]),
            &call_legacy(&cl, "UnitSpectre", "animate", ul.clone(), &[]),
            "UnitSpectre.animate",
        );
        assert_same_prop(&cn, &un, &cl, &ul, "br", "UnitSpectre.animate");
        assert_eq!(snapshot_props(&cn, &on), snapshot_props(&cl, &ol));

        // UnitZombie.setWeaponPos
        let (cn, cl) = pair_runtimes(1);
        let un = cn.object(&[
            ("X", N(50.0)),
            ("Y", N(120.0)),
            ("storona", N(-1.0)),
            ("scY", N(60.0)),
        ]);
        let ul = cl.object(&[
            ("X", N(50.0)),
            ("Y", N(120.0)),
            ("storona", N(-1.0)),
            ("scY", N(60.0)),
        ]);
        assert_same_result(
            &unit_zombie_set_weapon_pos(&cn, un.clone(), &[N(0.0)]),
            &call_legacy(&cl, "UnitZombie", "setWeaponPos", ul.clone(), &[N(0.0)]),
            "UnitZombie.setWeaponPos",
        );
        assert_eq!(snapshot_props(&cn, &un), snapshot_props(&cl, &ul));

        // UnitZombie.command
        for digger in [N(1.0), N(2.0), N(3.0), N(f64::NAN)] {
            let (cn, cl) = pair_runtimes(1);
            let un = cn.object(&[
                ("digger", digger.clone()),
                ("aiState", N(5.0)),
                ("aiTCh", N(0.0)),
            ]);
            let ul = cl.object(&[("digger", digger), ("aiState", N(5.0)), ("aiTCh", N(0.0))]);
            assert_same_result(
                &unit_zombie_command(&cn, un.clone(), &[s("wake"), Null]),
                &call_legacy(&cl, "UnitZombie", "command", ul.clone(), &[s("wake"), Null]),
                "UnitZombie.command",
            );
            assert_eq!(snapshot_props(&cn, &un), snapshot_props(&cl, &ul));
        }

        // UnitZombie.jump
        for (stay, is_plav, args) in [
            (B(true), B(false), vec![]),
            (B(true), B(false), vec![N(1.5)]),
            (B(false), B(true), vec![N(1.0)]),
            (B(false), B(false), vec![N(1.0)]),
        ] {
            let (cn, cl) = pair_runtimes(31);
            let un = cn.object(&[
                ("stay", stay.clone()),
                ("isPlav", is_plav.clone()),
                ("jumpdy", N(11.0)),
                ("plavdy", N(2.5)),
                ("dy", N(0.0)),
            ]);
            let ul = cl.object(&[
                ("stay", stay),
                ("isPlav", is_plav),
                ("jumpdy", N(11.0)),
                ("plavdy", N(2.5)),
                ("dy", N(0.0)),
            ]);
            assert_same_result(
                &unit_zombie_jump(&cn, un.clone(), &args),
                &call_legacy(&cl, "UnitZombie", "jump", ul.clone(), &args),
                "UnitZombie.jump",
            );
            assert_eq!(snapshot_props(&cn, &un), snapshot_props(&cl, &ul));
        }

        // UnitZombie.zakop
        for (digger, has_vlight) in [(N(1.0), true), (N(2.0), false), (N(0.0), true)] {
            let (cn, cl) = pair_runtimes(1);
            let vn = if has_vlight {
                cn.object(&[("alpha", N(1.0)), ("y", N(20.0))])
            } else {
                Null
            };
            let vl = if has_vlight {
                cl.object(&[("alpha", N(1.0)), ("y", N(20.0))])
            } else {
                Null
            };
            let un = cn.object(&[
                ("digger", digger.clone()),
                ("Y2", N(140.0)),
                ("vlight", vn.clone()),
            ]);
            let ul = cl.object(&[("digger", digger), ("Y2", N(140.0)), ("vlight", vl.clone())]);
            assert_same_result(
                &unit_zombie_zakop(&cn, un.clone(), &[]),
                &call_legacy(&cl, "UnitZombie", "zakop", ul.clone(), &[]),
                "UnitZombie.zakop",
            );
            for key in [
                "knocked",
                "aiState",
                "scY",
                "Y1",
                "overLook",
                "levitPoss",
                "activateTrap",
                "stealthMult",
                "invis",
                "fixed",
                "vision",
                "ear",
            ] {
                assert_same_prop(&cn, &un, &cl, &ul, key, "UnitZombie.zakop");
            }
            assert_eq!(snapshot_props(&cn, &vn), snapshot_props(&cl, &vl));
        }

        // UnitZombie.superSilaVse
        for (tip, tele_levit, label) in [
            (N(1.0), N(0.0), "tip 1"),
            (N(2.0), N(2.0), "tip 2 levit=2"),
            (N(7.0), N(1.0), "tip 7 levit=1"),
            (N(2.0), N(-1.0), "tip 2 null teleUnit"),
            (N(5.0), N(0.0), "tip 5 rad"),
            (N(9.0), N(0.0), "tip other"),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let tn = if matches!(tele_levit, N(x) if x < 0.0) {
                Null
            } else {
                cn.object(&[("levit", tele_levit.clone())])
            };
            let tl = if matches!(tele_levit, N(x) if x < 0.0) {
                Null
            } else {
                cl.object(&[("levit", tele_levit)])
            };
            let un = cn.object(&[
                ("super_on", B(true)),
                ("superSilaTip", tip.clone()),
                ("vJump", N(4.0)),
                ("teleUnit", tn.clone()),
                ("radMin", N(1.0)),
                ("radradMin", N(2.0)),
            ]);
            let ul = cl.object(&[
                ("super_on", B(true)),
                ("superSilaTip", tip),
                ("vJump", N(4.0)),
                ("teleUnit", tl.clone()),
                ("radMin", N(1.0)),
                ("radradMin", N(2.0)),
            ]);
            assert_same_result(
                &unit_zombie_super_sila_vse(&cn, un.clone(), &[]),
                &call_legacy(&cl, "UnitZombie", "superSilaVse", ul.clone(), &[]),
                label,
            );
            assert_same_prop(&cn, &un, &cl, &ul, "super_on", label);
            for key in ["maxSpeed", "grav", "teleUnit", "radioactiv", "radrad"] {
                assert_same_prop(&cn, &un, &cl, &ul, key, label);
            }
            if !is_nullish(&tn) {
                assert_same_prop(&cn, &tn, &cl, &tl, "levit", label);
            }
        }
    }
}
