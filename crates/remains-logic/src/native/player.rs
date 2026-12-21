//! Rewritten player, effect, mine, spell, and pony methods (migrated from `generated::block_10`).

use crate::native::{
    arg, arg_bool, arg_i32, arg_num, as_instance, get_bool, get_num, is_nullish, set_prop, to_i32,
};
use crate::{Result, Runtime, V, V::*, s};

/// Computed player movement speeds produced by `UnitPlayer.setSpeeds`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PlayerSpeeds {
    pub walk: f64,
    pub run: f64,
    pub swim: f64,
    pub crouch: f64,
    pub climb: f64,
}

/// Updated observation meter state produced by `UnitPlayer.observation`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ObservationResult {
    pub next_obs: f64,
    pub trigger_is_obs: bool,
    pub spotted: bool,
}

/// Convert an effect duration in seconds into simulation frames.
#[inline]
pub(crate) fn effect_duration_frames(seconds: f64, test_eff: bool) -> f64 {
    seconds * if test_eff { 3.0 } else { 30.0 }
}

/// Return the display alpha for a mine based on visibility.
#[inline]
pub(crate) fn mine_alpha(visible: bool) -> f64 {
    if visible { 1.0 } else { 0.1 }
}

/// Compute clamped walk/run speeds and derived movement speeds for the player.
///
/// Uses `if x > max { max } else { x }` instead of `f64::min` to preserve AS3 `NaN` semantics.
#[inline]
pub(crate) fn compute_player_speeds(
    base_speed: f64,
    all_speed_mult: f64,
    run_speed_mult: f64,
    max_speed: f64,
) -> PlayerSpeeds {
    let mut walk = base_speed * all_speed_mult;
    if walk > max_speed {
        walk = max_speed;
    }
    let mut run = walk * run_speed_mult;
    if run > max_speed {
        run = max_speed;
    }
    PlayerSpeeds {
        walk,
        run,
        swim: walk * 0.75,
        crouch: walk * 0.5,
        climb: walk * 0.75,
    }
}

/// Compute mana consumed by telekinetic knockback.
#[inline]
pub(crate) fn tele_knockback_mana_cost(tele_mult: f64, strength: f64) -> f64 {
    (tele_mult * strength) * 5.0
}

/// Compute the fraction of full throw force affordable with current mana.
///
/// Uses `if cost > mana` to preserve AS3 `NaN` behavior (returns `1.0` when either is `NaN`).
#[inline]
pub(crate) fn compute_throw_force_ratio(
    mass: f64,
    throw_dmagic: f64,
    all_dmana_mult: f64,
    mana: f64,
) -> f64 {
    let cost = (mass * throw_dmagic) * all_dmana_mult;
    if cost > mana { mana / cost } else { 1.0 }
}

/// Compute updated observation meter state after a detection tick.
///
/// Preserves exact AS3 operation ordering and `NaN` comparison semantics.
#[allow(clippy::too_many_arguments)]
pub(crate) fn compute_observation(
    mut delta: f64,
    observer_skill: f64,
    sneak: f64,
    demask: f64,
    visi_mult: f64,
    stealth_mult: f64,
    lurked: bool,
    is_sit: bool,
    sneak_lurk: f64,
    obs: f64,
    max_obs: f64,
) -> ObservationResult {
    let mut eff_sneak = sneak - demask / 20.0;
    if eff_sneak < 0.0 {
        eff_sneak = 0.0;
    }
    if observer_skill > -1000.0 {
        if observer_skill > eff_sneak {
            delta *= 1.0 + (observer_skill - eff_sneak) * 0.2;
        } else if observer_skill < eff_sneak {
            delta /= 1.0 - (observer_skill - eff_sneak) * 0.3;
        }
    }
    delta *= visi_mult * stealth_mult;
    if lurked {
        delta -= sneak_lurk;
    }
    if is_sit {
        delta -= sneak_lurk / 5.0;
    }
    if delta < 0.0 {
        delta = 0.0;
    }
    let mut next_obs = obs + delta;
    let max_cap = max_obs * 2.0;
    if next_obs > max_cap {
        next_obs = max_cap;
    }
    ObservationResult {
        next_obs,
        trigger_is_obs: delta > 0.0,
        spotted: next_obs >= max_obs,
    }
}

/// Scale the per-tick radiation/gas exposure fraction for body-part damage (`ddam<slot>`).
///
/// Uses `if factor < 0.25` to preserve AS3 `NaN` behavior (clamps to `1.0` for `NaN`).
#[inline]
pub(crate) fn scale_gas_factor(factor: f64) -> f64 {
    if factor < 0.25 { factor * 4.0 } else { 1.0 }
}

/// Compute ammo taken (`i32`) and remaining stack count (`f64`) from an inventory entry.
///
/// Returns `None` when `available < min_required`, preserving AS3 `NaN` semantics.
#[inline]
pub(crate) fn take_inv_ammo(
    available: f64,
    requested: i32,
    min_required: i32,
) -> Option<(i32, f64)> {
    let req = f64::from(requested);
    if available < f64::from(min_required) {
        return None;
    }
    if available < req {
        Some((to_i32(available), 0.0))
    } else {
        Some((requested, available - req))
    }
}

/// Compute punch weapon position `(x, y, rot)` relative to the player.
#[inline]
pub(crate) fn compute_punch_weapon_pos(
    x: f64,
    y: f64,
    sc_x: f64,
    sc_y: f64,
    target_x: f64,
) -> (f64, f64, f64) {
    let facing_right = target_x > x;
    let dir = if facing_right { 1.0 } else { -1.0 };
    let rot = if facing_right {
        0.0
    } else {
        std::f64::consts::PI
    };
    (x + (sc_x / 3.0) * dir, y - sc_y / 2.0, rot)
}

/// Select the active levitation filter slot: `2` for foreign, `1` for self, `0` for none.
#[inline]
pub(crate) fn select_levit_filter(
    levit: f64,
    same_frac: bool,
    has_filter2: bool,
    d_jump: bool,
) -> u8 {
    if levit >= 1.0 && !same_frac && has_filter2 {
        2
    } else if (levit == 1.0 && same_frac) || (d_jump && levit < 2.0) {
        1
    } else {
        0
    }
}

/// Return the player sprite alpha based on active stealth state.
#[inline]
pub(crate) fn player_alpha(stealth: bool) -> f64 {
    if stealth { 0.5 } else { 1.0 }
}

/// AS3 `Math.round` (rounds half toward `+Infinity`, matching `host.rs`).
#[inline]
fn as3_round(x: f64) -> f64 {
    (x + 0.5).floor()
}

/// Compute the idle/lean animation frame index for the player.
pub(crate) fn compute_stay_frame(sh_x1: f64, sh_x2: f64, facing_right: bool, is_sit: bool) -> i32 {
    let idle_frame = if is_sit { 2 } else { 1 };
    if sh_x2 >= 1.0 {
        return idle_frame;
    }
    let (primary, secondary) = if facing_right {
        (sh_x2, sh_x1)
    } else {
        (sh_x1, sh_x2)
    };
    if is_sit {
        if primary > 0.0 {
            return to_i32(49.0 + as3_round(primary * 10.0));
        }
        if secondary > 0.0 {
            return to_i32(60.0 + as3_round(secondary * 10.0));
        }
    } else {
        if primary > 0.3 {
            return to_i32(27.0 + as3_round((primary - 0.3) * 13.0));
        }
        if secondary > 0.3 {
            return to_i32(38.0 + as3_round((secondary - 0.3) * 13.0));
        }
    }
    idle_frame
}

#[inline]
fn xml_has_len(c: &Runtime, value: &V) -> Result<bool> {
    Ok(c.truth(c.call(value.clone(), "length", vec![])?))
}

// @as3 ported fe.unit.Effect.getXmlParam | Populate effect properties from matching XML definition.
pub(crate) fn effect_get_xml_param(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    set_prop(c, &me, "t", N(1.0))?;
    set_prop(c, &me, "post", Null)?;
    set_prop(c, &me, "postBad", B(false))?;
    set_prop(c, &me, "del", c.array(vec![]))?;
    set_prop(c, &me, "him", N(0.0))?;
    set_prop(c, &me, "lvl", N(1.0))?;
    set_prop(c, &me, "forever", B(false))?;

    let eff_id = c.get(me.clone(), "id")?;
    let eff_list = c.get(c.get(c.class("AllData"), "d")?, "eff")?;
    let node = c.select(eff_list, |candidate| {
        Ok(c.equal(c.get(candidate, "@id")?, eff_id.clone()))
    })?;

    if xml_has_len(c, &node)? {
        set_prop(c, &me, "tip", c.get(node.clone(), "@tip")?)?;
        let base_t = c.num(c.get(node.clone(), "@t")?);
        let test_eff = get_bool(c, &c.get(c.class("World"), "w")?, "testEff")?;
        set_prop(c, &me, "t", N(effect_duration_frames(base_t, test_eff)))?;

        if c.equal(c.get(me.clone(), "val")?, N(0.0)) {
            set_prop(c, &me, "val", c.get(node.clone(), "@val")?)?;
        }
        if xml_has_len(c, &c.get(node.clone(), "sk")?)? {
            set_prop(c, &me, "params", B(true))?;
        }
        let post = c.get(node.clone(), "@post")?;
        if xml_has_len(c, &post)? {
            set_prop(c, &me, "post", post)?;
        }
        let post_bad = c.get(node.clone(), "@postbad")?;
        if xml_has_len(c, &post_bad)? {
            set_prop(c, &me, "post", post_bad)?;
            set_prop(c, &me, "postBad", B(true))?;
        }
        for (attr, prop) in [
            ("@him", "him"),
            ("@lvl1", "lvl1"),
            ("@lvl2", "lvl2"),
            ("@lvl3", "lvl3"),
        ] {
            let value = c.get(node.clone(), attr)?;
            if xml_has_len(c, &value)? {
                set_prop(c, &me, prop, value)?;
            }
        }
        if xml_has_len(c, &c.get(node.clone(), "@add")?)? {
            set_prop(c, &me, "add", B(true))?;
        }
        let del_nodes = c.get(node, "del")?;
        if xml_has_len(c, &del_nodes)? {
            let me_del = c.get(me.clone(), "del")?;
            for item in c.items(del_nodes, true)? {
                c.call(me_del.clone(), "push", vec![c.get(item, "@id")?])?;
            }
        }
    }

    if c.equal(c.get(me.clone(), "t")?, N(0.0)) {
        set_prop(c, &me, "t", N(30.0))?;
        set_prop(c, &me, "forever", B(true))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.Effect.visEff | Apply visual effects for shadow potion, inhibitor, and freezing.
pub(crate) fn effect_vis_eff(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let id = c.get(me.clone(), "id")?;
    if c.equal(id.clone(), s("potion_shadow")) && get_bool(c, &me, "player")? {
        let owner_player = as_instance(c, &c.get(me.clone(), "owner")?, "UnitPlayer");
        set_prop(c, &owner_player, "f_shad", B(true))?;
        c.call(owner_player, "setFilters", vec![])?;
    }
    if c.equal(id.clone(), s("inhibitor")) {
        let owner = c.get(me.clone(), "owner")?;
        let inh = c.get(c.get(owner, "vis")?, "inh")?;
        if c.truth(inh.clone()) {
            set_prop(c, &inh, "visible", B(true))?;
            c.call(inh, "gotoAndPlay", vec![N(1.0)])?;
        }
    }
    if c.equal(id, s("freezing")) {
        let owner = c.get(me, "owner")?;
        let transform = c.create(
            "ColorTransform",
            vec![N(0.7), N(0.7), N(1.0), N(1.0), N(100.0), N(100.0), N(130.0)],
        )?;
        let owner_transform = c.get(owner.clone(), "cTransform")?;
        if c.truth(owner_transform.clone()) {
            c.call(transform.clone(), "concat", vec![owner_transform])?;
        }
        let vis_transform = c.get(c.get(owner, "vis")?, "transform")?;
        set_prop(c, &vis_transform, "colorTransform", transform)?;
    }
    Ok(U)
}

// @as3 ported fe.unit.Mine.setVis | Update mine visibility flags, sprite visibility, and alpha.
pub(crate) fn mine_set_vis(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let visible = arg_bool(c, args, 0, false);
    set_prop(c, &me, "isVis", B(visible))?;
    set_prop(c, &me, "levitPoss", B(visible))?;
    let vis = c.get(me, "vis")?;
    set_prop(c, &vis, "visible", B(visible))?;
    set_prop(c, &vis, "alpha", N(mine_alpha(visible)))?;
    Ok(U)
}

// @as3 ported fe.unit.Spell.step | Decrement active spell cooldown timer by one frame.
pub(crate) fn spell_step(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let cooldown = get_num(c, &me, "t_culd")?;
    if cooldown > 0.0 {
        set_prop(c, &me, "t_culd", N(cooldown - 1.0))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.Spell.cast_mshit | Assign magic shield HP on spell owner.
pub(crate) fn spell_cast_mshit(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let owner = c.get(me.clone(), "owner")?;
    let is_alicorn_player =
        get_bool(c, &owner, "player")? && get_bool(c, &c.get(c.class("World"), "w")?, "alicorn")?;
    let shield_hp = if is_alicorn_player {
        let pers = c.get(c.get(c.class("World"), "w")?, "pers")?;
        c.get(pers, "alicornShitHP")?
    } else {
        let hp = get_num(c, &me, "hp")?;
        let power = get_num(c, &me, "power")?;
        N(hp * power)
    };
    set_prop(c, &owner, "shithp", shield_hp)?;
    Ok(U)
}

// @as3 ported fe.unit.Spell.cast_cryst | Set crystal spell state and player cooldown timer.
pub(crate) fn spell_cast_cryst(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    set_prop(c, &me, "est", N(1.0))?;
    if get_bool(c, &me, "player")? {
        let gg = c.get(me.clone(), "gg")?;
        if get_num(c, &gg, "t_cryst")? > 0.0 {
            set_prop(c, &me, "est", N(2.0))?;
        }
        set_prop(c, &gg, "t_cryst", N(5.0))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitPlayer.testFunction | Enable debug/cheat flags when chitOn is active.
pub(crate) fn unit_player_test_function(c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    let world = c.get(c.class("World"), "w")?;
    if get_bool(c, &world, "chitOn")? {
        set_prop(c, &world, "godMode", B(true))?;
        set_prop(c, &world, "chit", s("port"))?;
        set_prop(c, &world, "drawAllMap", B(true))?;
        set_prop(c, &world, "black", B(false))?;
        set_prop(c, &world, "showAddInfo", B(true))?;
        let vis_light = c.get(c.get(world, "grafon")?, "visLight")?;
        set_prop(c, &vis_light, "visible", B(false))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitPlayer.setSpeeds | Compute clamped player movement speeds from character multipliers.
pub(crate) fn unit_player_set_speeds(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let base_speed = get_num(c, &me, "osnSpeed")?;
    let pers = c.get(me.clone(), "pers")?;
    let all_speed_mult = get_num(c, &pers, "allSpeedMult")?;
    let max_speed = get_num(c, &pers, "maxSpeed")?;
    let run_speed_mult = get_num(c, &pers, "runSpeedMult")?;
    let speeds = compute_player_speeds(base_speed, all_speed_mult, run_speed_mult, max_speed);

    set_prop(c, &me, "walkSpeed", N(speeds.walk))?;
    set_prop(c, &me, "runSpeed", N(speeds.run))?;
    set_prop(c, &me, "plavSpeed", N(speeds.swim))?;
    set_prop(c, &me, "sitSpeed", N(speeds.crouch))?;
    set_prop(c, &me, "lazSpeed", N(speeds.climb))?;
    Ok(U)
}

// @as3 ported fe.unit.UnitPlayer.otbrosTele | Deduct mana cost for telekinetic knockback.
pub(crate) fn unit_player_otbros_tele(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let strength = arg_num(c, args, 0, f64::NAN);
    let mana = get_num(c, &me, "mana")?;
    let tele_mult = get_num(c, &c.get(me.clone(), "pers")?, "teleMult")?;
    set_prop(
        c,
        &me,
        "mana",
        N(mana - tele_knockback_mana_cost(tele_mult, strength)),
    )?;
    Ok(U)
}

// @as3 ported fe.unit.UnitPlayer.castSpell | No-op spell cast hook on UnitPlayer.
pub(crate) fn unit_player_cast_spell(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(U)
}

// @as3 ported fe.unit.UnitPlayer.spellDisact | Clear controller defense key when spell deactivates.
pub(crate) fn unit_player_spell_disact(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let ctr = c.get(me, "ctr")?;
    set_prop(c, &ctr, "keyDef", B(false))?;
    Ok(U)
}

// @as3 ported fe.unit.UnitPlayer.throwForceRelat | Return affordable throw force ratio for current telekinesis object.
pub(crate) fn unit_player_throw_force_relat(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let tele_obj = c.get(me.clone(), "teleObj")?;
    if !c.truth(tele_obj.clone()) {
        return Ok(N(0.0));
    }
    let mass = get_num(c, &tele_obj, "massa")?;
    let pers = c.get(me.clone(), "pers")?;
    let throw_dmagic = get_num(c, &pers, "throwDmagic")?;
    let all_dmana_mult = get_num(c, &pers, "allDManaMult")?;
    let mana = get_num(c, &me, "mana")?;
    Ok(N(compute_throw_force_ratio(
        mass,
        throw_dmagic,
        all_dmana_mult,
        mana,
    )))
}

// @as3 ported fe.unit.UnitPlayer.controlOn | Restore player control, weapon visibility, and PipBuck input.
pub(crate) fn unit_player_control_on(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if get_bool(c, &c.get(me.clone(), "pers")?, "dead")? {
        return Ok(U);
    }
    set_prop(c, &me, "invulner", B(false))?;
    set_prop(c, &me, "ggControl", B(true))?;
    let weapon = c.get(me, "currentWeapon")?;
    if c.truth(weapon.clone()) {
        set_prop(c, &c.get(weapon, "vis")?, "visible", B(true))?;
    }
    let pip = c.get(c.get(c.class("World"), "w")?, "pip")?;
    set_prop(c, &pip, "noAct", B(false))?;
    Ok(U)
}

// @as3 ported fe.unit.UnitPlayer.unlurk | Exit lurk state and queue unlurk animation if standing.
pub(crate) fn unit_player_unlurk(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if get_bool(c, &me, "lurked")? && get_bool(c, &me, "stay")? {
        set_prop(c, &me, "t_work", N(10.0))?;
        set_prop(c, &me, "work", s("unlurk"))?;
    }
    set_prop(c, &me, "lurked", B(false))?;
    Ok(U)
}

// @as3 ported fe.unit.UnitPlayer.endAllEffect | Unset all active effects on the player and clear the list.
pub(crate) fn unit_player_end_all_effect(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let effects = c.get(me.clone(), "effects")?;
    if get_num(c, &effects, "length")? > 0.0 {
        for effect in c.items(effects, true)? {
            c.call(effect, "unsetEff", vec![])?;
        }
        set_prop(c, &me, "effects", c.array(vec![]))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitPlayer.clearAddictions | Reset every addiction entry on the player character to zero.
pub(crate) fn unit_player_clear_addictions(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let addictions = c.get(c.get(me, "pers")?, "addictions")?;
    for key in c.items(addictions.clone(), false)? {
        set_prop(c, &addictions, &c.text(key), N(0.0))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitPlayer.observation | Advance the stealth observation meter and return whether spotted.
pub(crate) fn unit_player_observation(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let delta = arg_num(c, args, 0, f64::NAN);
    let observer_skill = arg_num(c, args, 1, -1000.0);
    let sneak = get_num(c, &me, "sneak")?;
    let demask = get_num(c, &me, "demask")?;
    let pers = c.get(me.clone(), "pers")?;
    let visi_mult = get_num(c, &pers, "visiMult")?;
    let stealth_mult = get_num(c, &me, "stealthMult")?;
    let lurked = get_bool(c, &me, "lurked")?;
    let is_sit = get_bool(c, &me, "isSit")?;
    let sneak_lurk = if lurked || is_sit {
        get_num(c, &pers, "sneakLurk")?
    } else {
        0.0
    };
    let obs = get_num(c, &me, "obs")?;
    let max_obs = get_num(c, &me, "maxObs")?;

    let result = compute_observation(
        delta,
        observer_skill,
        sneak,
        demask,
        visi_mult,
        stealth_mult,
        lurked,
        is_sit,
        sneak_lurk,
        obs,
        max_obs,
    );
    set_prop(c, &me, "obs", N(result.next_obs))?;
    if result.trigger_is_obs {
        set_prop(c, &me, "isObs", N(30.0))?;
    }
    Ok(B(result.spotted))
}

// @as3 ported fe.unit.UnitPlayer.raddamage | Apply radiation or slot-specific gas damage unless shielded.
pub(crate) fn unit_player_raddamage(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let factor = arg_num(c, args, 0, f64::NAN);
    let amount = arg_num(c, args, 1, f64::NAN);
    let slot = arg_i32(c, args, 2, 0);

    if get_num(c, &me, "t_nogas")? > 0.0 {
        return Ok(U);
    }
    if slot == 0 {
        let gg = c.get(c.get(c.class("World"), "w")?, "gg")?;
        let drad = get_num(c, &gg, "drad")?;
        set_prop(c, &gg, "drad", N(drad + amount * factor))?;
    } else {
        let key = format!("ddam{slot}");
        let current = c.get(me.clone(), &key)?;
        if !is_nullish(&current) {
            let scaled = scale_gas_factor(factor);
            set_prop(c, &me, &key, N(c.num(current) + amount * scaled))?;
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitPlayer.getInvAmmo | Query and optionally consume ammo from player inventory.
pub(crate) fn unit_player_get_inv_ammo(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let raw_id = arg(args, 0);
    let item_key = if is_nullish(&raw_id) {
        "null".to_string()
    } else {
        c.text(raw_id)
    };
    let requested = arg_i32(c, args, 1, 1);
    let min_required = arg_i32(c, args, 2, 1);
    let consume = arg_bool(c, args, 3, false);

    let invent = c.get(me, "invent")?;
    if is_nullish(&invent) {
        return Ok(N(-1.0));
    }
    let item = c.get(c.get(invent, "items")?, &item_key)?;
    let available = get_num(c, &item, "kol")?;
    let Some((taken, remaining)) = take_inv_ammo(available, requested, min_required) else {
        return Ok(N(-1.0));
    };
    if consume {
        set_prop(c, &item, "kol", N(remaining))?;
    }
    Ok(N(f64::from(taken)))
}

// @as3 ported fe.unit.UnitPlayer.setPunchWeaponPos | Position and orient a punch weapon relative to the player.
pub(crate) fn unit_player_set_punch_weapon_pos(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let weapon = arg(args, 0);
    let x = get_num(c, &me, "X")?;
    let sc_x = get_num(c, &me, "scX")?;
    let target_x = get_num(c, &me, "celX")?;
    let y = get_num(c, &me, "Y")?;
    let sc_y = get_num(c, &me, "scY")?;
    let (wx, wy, rot) = compute_punch_weapon_pos(x, y, sc_x, sc_y, target_x);

    set_prop(c, &weapon, "X", N(wx))?;
    set_prop(c, &weapon, "Y", N(wy))?;
    set_prop(c, &weapon, "rot", N(rot))?;
    Ok(U)
}

// @as3 ported fe.unit.UnitPlayer.setFilters | Rebuild player display filters and stealth alpha.
pub(crate) fn unit_player_set_filters(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut filters = Vec::new();
    if get_bool(c, &me, "f_levit")? {
        let levit = get_num(c, &me, "levit")?;
        let same_frac = if levit >= 1.0 {
            c.equal(
                c.get(me.clone(), "fracLevit")?,
                c.get(me.clone(), "fraction")?,
            )
        } else {
            false
        };
        let filter2 = if levit >= 1.0 && !same_frac {
            Some(c.get(me.clone(), "levitFilter2")?)
        } else {
            None
        };
        let has_filter2 = filter2.as_ref().is_some_and(|v| c.truth(v.clone()));
        let d_jump = if !(levit == 1.0 && same_frac) && !has_filter2 {
            get_bool(c, &me, "dJump")?
        } else {
            false
        };
        match select_levit_filter(levit, same_frac, has_filter2, d_jump) {
            2 => filters.push(filter2.unwrap()),
            1 => filters.push(c.get(me.clone(), "levitFilter1")?),
            _ => {}
        }
    }
    if get_bool(c, &me, "f_die")? {
        filters.push(c.get(me.clone(), "dieFilter")?);
    }
    if get_bool(c, &me, "f_shad")? {
        filters.push(c.get(me.clone(), "shadowFilter")?);
    }
    if get_bool(c, &me, "f_dash")? {
        filters.push(c.get(me.clone(), "dashFilter")?);
    }
    let stealth = get_bool(c, &me, "f_stealth")?;
    if stealth {
        filters.push(c.get(me.clone(), "stealthFilter")?);
    }
    let vis = c.get(me.clone(), "vis")?;
    set_prop(c, &vis, "alpha", N(player_alpha(stealth)))?;
    if get_bool(c, &me, "f_inv")? {
        filters.push(c.get(me.clone(), "invulnerFilter1")?);
        filters.push(c.get(me, "invulnerFilter2")?);
    }
    let osn = c.get(vis, "osn")?;
    set_prop(c, &osn, "filters", c.array(filters))?;
    Ok(U)
}

// @as3 ported fe.unit.UnitPlayer.stopAnim | Stop the player's body movieclip animation.
pub(crate) fn unit_player_stop_anim(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let body = c.get(c.get(c.get(me, "vis")?, "osn")?, "body")?;
    c.call(body, "stop", vec![])?;
    Ok(U)
}

// @as3 ported fe.unit.UnitPlayer.getStayFrame | Select the standing or crouching idle/lean frame index.
pub(crate) fn unit_player_get_stay_frame(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let sh_x2 = get_num(c, &me, "shX2")?;
    if sh_x2 >= 1.0 {
        let is_sit = get_bool(c, &me, "isSit")?;
        return Ok(N(f64::from(compute_stay_frame(0.0, sh_x2, false, is_sit))));
    }
    let facing_right = get_num(c, &me, "storona")? > 0.0;
    let is_sit = get_bool(c, &me, "isSit")?;
    let sh_x1 = get_num(c, &me, "shX1")?;
    Ok(N(f64::from(compute_stay_frame(
        sh_x1,
        sh_x2,
        facing_right,
        is_sit,
    ))))
}

// @as3 ported fe.unit.UnitPlayer.refreshVis | Replay current player frame label and refresh magic filter colors.
pub(crate) fn unit_player_refresh_vis(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let osn = c.get(c.get(me.clone(), "vis")?, "osn")?;
    let label = c.get(osn.clone(), "currentFrameLabel")?;
    c.call(osn.clone(), "gotoAndStop", vec![s("nope")])?;
    c.call(osn, "gotoAndStop", vec![label])?;
    let magic_color = c.get(c.get(c.get(c.class("World"), "w")?, "app")?, "cMagic")?;
    let applied_color = c.set(me.clone(), "teleColor", magic_color)?;
    set_prop(
        c,
        &c.get(me.clone(), "levitFilter1")?,
        "color",
        applied_color.clone(),
    )?;
    set_prop(c, &c.get(me, "teleFilter")?, "color", applied_color)?;
    Ok(U)
}

// @as3 ported fe.unit.UnitPon.weaponLevit | Apply telekinesis glow filter to held weapon when unmounted.
pub(crate) fn unit_pon_weapon_levit(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let weapon = c.get(me.clone(), "currentWeapon")?;
    if !c.truth(weapon.clone()) {
        return Ok(U);
    }
    let tele_filter = c.get(me.clone(), "teleFilter")?;
    if !c.truth(tele_filter.clone()) {
        return Ok(U);
    }
    if c.equal(c.get(me, "weaponKrep")?, N(0.0)) && !c.equal(c.get(weapon.clone(), "tip")?, N(5.0))
    {
        let vis = c.get(weapon, "vis")?;
        let kor = c.get(vis.clone(), "kor")?;
        let target = if c.truth(kor.clone()) { kor } else { vis };
        set_prop(c, &target, "filters", c.array(vec![tele_filter]))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitPonPon.animate | Empty animation hook on UnitPonPon.
pub(crate) fn unit_pon_pon_animate(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(U)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native::test_util::{
        assert_same_prop, assert_same_result, call_legacy, snapshot_props,
    };

    fn make_runtime() -> Runtime {
        Runtime::new(42, |c, obj, name, _args| match name {
            "setFilters" | "unsetEff" | "stop" | "concat" => {
                let count = c.num(c.get(obj.clone(), "$calls").unwrap_or(N(0.0)));
                let prev = if count.is_nan() { 0.0 } else { count };
                let _ = c.set(obj, "$calls", N(prev + 1.0));
                Ok(U)
            }
            _ => Ok(U),
        })
    }

    #[test]
    fn pure_helpers_behave_as_expected() {
        assert_eq!(effect_duration_frames(2.5, false), 75.0);
        assert_eq!(effect_duration_frames(2.5, true), 7.5);
        assert_eq!(mine_alpha(true), 1.0);
        assert_eq!(mine_alpha(false), 0.1);

        let speeds = compute_player_speeds(10.0, 1.5, 2.0, 20.0);
        assert_eq!(speeds.walk, 15.0);
        assert_eq!(speeds.run, 20.0);
        assert_eq!(speeds.swim, 11.25);
        assert_eq!(speeds.crouch, 7.5);
        assert_eq!(speeds.climb, 11.25);
        assert!(
            compute_player_speeds(f64::NAN, 1.0, 1.5, 10.0)
                .walk
                .is_nan()
        );

        assert_eq!(tele_knockback_mana_cost(1.2, 3.0), 18.0);
        assert_eq!(compute_throw_force_ratio(2.0, 5.0, 1.0, 4.0), 0.4);
        assert_eq!(compute_throw_force_ratio(2.0, 5.0, 1.0, 10.0), 1.0);
        assert_eq!(compute_throw_force_ratio(f64::NAN, 1.0, 1.0, 5.0), 1.0);

        let obs = compute_observation(10.0, 5.0, 2.0, 40.0, 1.0, 1.0, false, false, 0.0, 2.0, 15.0);
        assert!((obs.next_obs - 22.0).abs() < 1e-12);
        assert!(obs.trigger_is_obs);
        assert!(obs.spotted);

        assert_eq!(scale_gas_factor(0.1), 0.4);
        assert_eq!(scale_gas_factor(0.25), 1.0);
        assert_eq!(scale_gas_factor(f64::NAN), 1.0);

        assert_eq!(take_inv_ammo(5.0, 10, 3), Some((5, 0.0)));
        assert_eq!(take_inv_ammo(5.7, 10, 3), Some((5, 0.0)));
        assert_eq!(take_inv_ammo(10.0, 4, 1), Some((4, 6.0)));
        assert_eq!(take_inv_ammo(2.0, 4, 3), None);
        let (taken_nan, rem_nan) = take_inv_ammo(f64::NAN, 4, 3).unwrap();
        assert_eq!(taken_nan, 4);
        assert!(rem_nan.is_nan());

        let (wx, wy, rot) = compute_punch_weapon_pos(10.0, 20.0, 30.0, 40.0, 25.0);
        assert_eq!((wx, wy, rot), (20.0, 0.0, 0.0));
        let (wx2, wy2, rot2) = compute_punch_weapon_pos(10.0, 20.0, 30.0, 40.0, 5.0);
        assert_eq!((wx2, wy2, rot2), (0.0, 0.0, std::f64::consts::PI));

        assert_eq!(select_levit_filter(1.0, false, true, false), 2);
        assert_eq!(select_levit_filter(1.0, true, false, false), 1);
        assert_eq!(select_levit_filter(0.5, false, false, true), 1);
        assert_eq!(select_levit_filter(2.0, true, false, true), 0);
        assert_eq!(select_levit_filter(f64::NAN, false, false, true), 0);

        assert_eq!(player_alpha(true), 0.5);
        assert_eq!(player_alpha(false), 1.0);

        assert_eq!(compute_stay_frame(0.0, 1.0, true, false), 1);
        assert_eq!(compute_stay_frame(0.0, 1.0, true, true), 2);
        assert_eq!(compute_stay_frame(0.0, 0.5, true, true), 54);
        assert_eq!(compute_stay_frame(0.4, 0.0, true, true), 64);
        assert_eq!(compute_stay_frame(0.5, 0.0, true, false), 41);
        assert_eq!(compute_stay_frame(0.5, 0.0, false, false), 30);
        assert_eq!(compute_stay_frame(0.0, 0.5, false, false), 41);
        assert_eq!(compute_stay_frame(0.2, 0.2, true, false), 1);
        assert_eq!(compute_stay_frame(0.2, 0.2, true, true), 51);
    }

    #[test]
    fn effect_get_xml_param_matches_legacy() {
        let xml_text = r#"<all>
            <eff id="full" tip="Tip!" t="2" val="7" post="after" postbad="bad" him="3" lvl1="a" lvl2="b" lvl3="c" add="1">
                <sk/>
                <del id="d1"/>
                <del id="d2"/>
            </eff>
            <eff id="zero" tip="Z" t="0" val="0"/>
        </all>"#;
        for (eff_id, val, test_eff) in [
            ("full", 0.0, false),
            ("full", 9.0, true),
            ("zero", 0.0, false),
            ("missing", 3.0, false),
        ] {
            let setup = |c: &Runtime| {
                let d = c.xml(xml_text).unwrap();
                c.set(c.class("AllData"), "d", d).unwrap();
                let w = c.object(&[("testEff", B(test_eff))]);
                c.set(c.class("World"), "w", w).unwrap();
                let me = c.instance("Effect");
                c.set(me.clone(), "id", s(eff_id)).unwrap();
                c.set(me.clone(), "val", N(val)).unwrap();
                me
            };
            let cn = make_runtime();
            let cl = make_runtime();
            let mn = setup(&cn);
            let ml = setup(&cl);
            let rn = effect_get_xml_param(&cn, mn.clone(), &[]);
            let rl = call_legacy(&cl, "Effect", "getXmlParam", ml.clone(), &[]);
            assert_same_result(&rn, &rl, eff_id);
            for k in [
                "t", "post", "postBad", "him", "lvl", "forever", "tip", "val", "params", "lvl1",
                "lvl2", "lvl3", "add",
            ] {
                assert_same_prop(&cn, &mn, &cl, &ml, k, eff_id);
            }
            assert_eq!(
                cn.text(cn.get(mn, "del").unwrap()),
                cl.text(cl.get(ml, "del").unwrap())
            );
        }
    }

    #[test]
    fn effect_vis_eff_matches_legacy() {
        for (eff_id, player, has_inh, has_ct) in [
            ("potion_shadow", true, false, false),
            ("potion_shadow", false, false, false),
            ("inhibitor", false, true, false),
            ("inhibitor", false, false, false),
            ("freezing", false, false, true),
            ("freezing", false, false, false),
        ] {
            let setup = |c: &Runtime| {
                let owner = c.instance("UnitPlayer");
                let inh = if has_inh {
                    c.object(&[("visible", B(false))])
                } else {
                    Null
                };
                let ct = if has_ct {
                    c.object(&[("tag", s("orig"))])
                } else {
                    Null
                };
                let transform = c.object(&[("colorTransform", Null)]);
                let vis = c.object(&[
                    ("inh", inh),
                    ("transform", transform),
                    ("osn", c.object(&[])),
                ]);
                c.set(owner.clone(), "vis", vis).unwrap();
                c.set(owner.clone(), "cTransform", ct).unwrap();
                c.set(owner.clone(), "f_shad", B(false)).unwrap();
                let me = c.instance("Effect");
                c.set(me.clone(), "id", s(eff_id)).unwrap();
                c.set(me.clone(), "player", B(player)).unwrap();
                c.set(me.clone(), "owner", owner.clone()).unwrap();
                (me, owner)
            };
            let cn = make_runtime();
            let cl = make_runtime();
            let (mn, on) = setup(&cn);
            let (ml, ol) = setup(&cl);
            let rn = effect_vis_eff(&cn, mn, &[]);
            let rl = call_legacy(&cl, "Effect", "visEff", ml, &[]);
            assert_same_result(&rn, &rl, eff_id);
            assert_same_prop(&cn, &on, &cl, &ol, "f_shad", eff_id);
            assert_eq!(
                snapshot_props(&cn, &cn.get(on.clone(), "vis").unwrap()),
                snapshot_props(&cl, &cl.get(ol.clone(), "vis").unwrap())
            );
            let tn = cn
                .get(
                    cn.get(cn.get(on, "vis").unwrap(), "transform").unwrap(),
                    "colorTransform",
                )
                .unwrap();
            let tl = cl
                .get(
                    cl.get(cl.get(ol, "vis").unwrap(), "transform").unwrap(),
                    "colorTransform",
                )
                .unwrap();
            assert_eq!(cn.class_name(tn), cl.class_name(tl));
        }
    }

    #[test]
    fn mine_and_spell_methods_match_legacy() {
        for arg_v in [vec![B(true)], vec![B(false)], vec![N(1.0)], vec![]] {
            let setup = |c: &Runtime| {
                let me = c.instance("Mine");
                c.set(me.clone(), "vis", c.object(&[])).unwrap();
                me
            };
            let cn = make_runtime();
            let cl = make_runtime();
            let mn = setup(&cn);
            let ml = setup(&cl);
            assert_same_result(
                &mine_set_vis(&cn, mn.clone(), &arg_v),
                &call_legacy(&cl, "Mine", "setVis", ml.clone(), &arg_v),
                "Mine.setVis",
            );
            assert_same_prop(&cn, &mn, &cl, &ml, "isVis", "Mine.setVis");
            assert_same_prop(&cn, &mn, &cl, &ml, "levitPoss", "Mine.setVis");
            assert_eq!(
                snapshot_props(&cn, &cn.get(mn, "vis").unwrap()),
                snapshot_props(&cl, &cl.get(ml, "vis").unwrap())
            );
        }

        for culd in [N(5.0), N(0.0), N(-2.0), N(f64::NAN)] {
            let cn = make_runtime();
            let cl = make_runtime();
            let mn = cn.instance("Spell");
            let ml = cl.instance("Spell");
            cn.set(mn.clone(), "t_culd", culd.clone()).unwrap();
            cl.set(ml.clone(), "t_culd", culd).unwrap();
            assert_same_result(
                &spell_step(&cn, mn.clone(), &[]),
                &call_legacy(&cl, "Spell", "step", ml.clone(), &[]),
                "Spell.step",
            );
            assert_same_prop(&cn, &mn, &cl, &ml, "t_culd", "Spell.step");
        }

        for (player, alicorn) in [(true, true), (true, false), (false, true)] {
            let setup = |c: &Runtime| {
                let pers = c.object(&[("alicornShitHP", N(250.0))]);
                let w = c.object(&[("alicorn", B(alicorn)), ("pers", pers)]);
                c.set(c.class("World"), "w", w).unwrap();
                let owner = c.object(&[("player", B(player))]);
                let me = c.instance("Spell");
                c.set(me.clone(), "owner", owner.clone()).unwrap();
                c.set(me.clone(), "hp", N(12.0)).unwrap();
                c.set(me.clone(), "power", N(3.5)).unwrap();
                (me, owner)
            };
            let cn = make_runtime();
            let cl = make_runtime();
            let (mn, on) = setup(&cn);
            let (ml, ol) = setup(&cl);
            assert_same_result(
                &spell_cast_mshit(&cn, mn, &[]),
                &call_legacy(&cl, "Spell", "cast_mshit", ml, &[]),
                "Spell.cast_mshit",
            );
            assert_same_prop(&cn, &on, &cl, &ol, "shithp", "Spell.cast_mshit");
        }

        for (player, t_cryst) in [(true, 0.0), (true, 2.5), (false, 2.5)] {
            let setup = |c: &Runtime| {
                let gg = c.object(&[("t_cryst", N(t_cryst))]);
                let me = c.instance("Spell");
                c.set(me.clone(), "player", B(player)).unwrap();
                c.set(me.clone(), "gg", gg.clone()).unwrap();
                (me, gg)
            };
            let cn = make_runtime();
            let cl = make_runtime();
            let (mn, gn) = setup(&cn);
            let (ml, gl) = setup(&cl);
            assert_same_result(
                &spell_cast_cryst(&cn, mn.clone(), &[]),
                &call_legacy(&cl, "Spell", "cast_cryst", ml.clone(), &[]),
                "Spell.cast_cryst",
            );
            assert_same_prop(&cn, &mn, &cl, &ml, "est", "Spell.cast_cryst");
            assert_same_prop(&cn, &gn, &cl, &gl, "t_cryst", "Spell.cast_cryst");
        }
    }

    #[test]
    fn unit_player_simple_methods_match_legacy() {
        // testFunction
        for chit_on in [false, true] {
            let setup = |c: &Runtime| {
                let vis_light = c.object(&[("visible", B(true))]);
                let grafon = c.object(&[("visLight", vis_light)]);
                let w = c.object(&[("chitOn", B(chit_on)), ("grafon", grafon)]);
                c.set(c.class("World"), "w", w.clone()).unwrap();
                (c.instance("UnitPlayer"), w)
            };
            let cn = make_runtime();
            let cl = make_runtime();
            let (mn, wn) = setup(&cn);
            let (ml, wl) = setup(&cl);
            assert_same_result(
                &unit_player_test_function(&cn, mn, &[]),
                &call_legacy(&cl, "UnitPlayer", "testFunction", ml, &[]),
                "testFunction",
            );
            assert_eq!(snapshot_props(&cn, &wn), snapshot_props(&cl, &wl));
            let vn = cn.get(cn.get(wn, "grafon").unwrap(), "visLight").unwrap();
            let vl = cl.get(cl.get(wl, "grafon").unwrap(), "visLight").unwrap();
            assert_same_prop(&cn, &vn, &cl, &vl, "visible", "testFunction.visLight");
        }

        // setSpeeds
        for (osn, all_m, run_m, max_s) in [
            (8.0, 1.0, 1.5, 20.0),
            (10.0, 2.5, 1.5, 18.0),
            (10.0, 1.2, 2.0, 18.0),
            (f64::NAN, 1.0, 2.0, 10.0),
            (10.0, 1.0, 2.0, f64::NAN),
        ] {
            let setup = |c: &Runtime| {
                let pers = c.object(&[
                    ("allSpeedMult", N(all_m)),
                    ("runSpeedMult", N(run_m)),
                    ("maxSpeed", N(max_s)),
                ]);
                let me = c.instance("UnitPlayer");
                c.set(me.clone(), "osnSpeed", N(osn)).unwrap();
                c.set(me.clone(), "pers", pers).unwrap();
                me
            };
            let cn = make_runtime();
            let cl = make_runtime();
            let mn = setup(&cn);
            let ml = setup(&cl);
            assert_same_result(
                &unit_player_set_speeds(&cn, mn.clone(), &[]),
                &call_legacy(&cl, "UnitPlayer", "setSpeeds", ml.clone(), &[]),
                "setSpeeds",
            );
            for k in ["walkSpeed", "runSpeed", "plavSpeed", "sitSpeed", "lazSpeed"] {
                assert_same_prop(&cn, &mn, &cl, &ml, k, "setSpeeds");
            }
        }

        // otbrosTele
        for arg_v in [vec![N(2.0)], vec![N(0.0)], vec![]] {
            let setup = |c: &Runtime| {
                let pers = c.object(&[("teleMult", N(1.5))]);
                let me = c.instance("UnitPlayer");
                c.set(me.clone(), "mana", N(50.0)).unwrap();
                c.set(me.clone(), "pers", pers).unwrap();
                me
            };
            let cn = make_runtime();
            let cl = make_runtime();
            let mn = setup(&cn);
            let ml = setup(&cl);
            assert_same_result(
                &unit_player_otbros_tele(&cn, mn.clone(), &arg_v),
                &call_legacy(&cl, "UnitPlayer", "otbrosTele", ml.clone(), &arg_v),
                "otbrosTele",
            );
            assert_same_prop(&cn, &mn, &cl, &ml, "mana", "otbrosTele");
        }

        // castSpell & spellDisact & UnitPonPon.animate
        let cn = make_runtime();
        let cl = make_runtime();
        let mn = cn.instance("UnitPlayer");
        let ml = cl.instance("UnitPlayer");
        assert_same_result(
            &unit_player_cast_spell(&cn, mn.clone(), &[s("shield")]),
            &call_legacy(&cl, "UnitPlayer", "castSpell", ml.clone(), &[s("shield")]),
            "castSpell",
        );
        cn.set(mn.clone(), "ctr", cn.object(&[("keyDef", B(true))]))
            .unwrap();
        cl.set(ml.clone(), "ctr", cl.object(&[("keyDef", B(true))]))
            .unwrap();
        assert_same_result(
            &unit_player_spell_disact(&cn, mn.clone(), &[]),
            &call_legacy(&cl, "UnitPlayer", "spellDisact", ml.clone(), &[]),
            "spellDisact",
        );
        assert_eq!(
            snapshot_props(&cn, &cn.get(mn, "ctr").unwrap()),
            snapshot_props(&cl, &cl.get(ml, "ctr").unwrap())
        );
        assert_same_result(
            &unit_pon_pon_animate(&cn, cn.instance("UnitPonPon"), &[]),
            &call_legacy(&cl, "UnitPonPon", "animate", cl.instance("UnitPonPon"), &[]),
            "UnitPonPon.animate",
        );
    }

    #[test]
    fn unit_player_throw_control_unlurk_effects_addictions_match_legacy() {
        // throwForceRelat
        for (has_obj, massa, mana) in [
            (false, 0.0, 10.0),
            (true, 5.0, 10.0),
            (true, 5.0, 100.0),
            (true, f64::NAN, 10.0),
        ] {
            let setup = |c: &Runtime| {
                let tele = if has_obj {
                    c.object(&[("massa", N(massa))])
                } else {
                    Null
                };
                let pers = c.object(&[("throwDmagic", N(4.0)), ("allDManaMult", N(1.5))]);
                let me = c.instance("UnitPlayer");
                c.set(me.clone(), "teleObj", tele).unwrap();
                c.set(me.clone(), "pers", pers).unwrap();
                c.set(me.clone(), "mana", N(mana)).unwrap();
                me
            };
            let cn = make_runtime();
            let cl = make_runtime();
            let mn = setup(&cn);
            let ml = setup(&cl);
            assert_same_result(
                &unit_player_throw_force_relat(&cn, mn, &[]),
                &call_legacy(&cl, "UnitPlayer", "throwForceRelat", ml, &[]),
                "throwForceRelat",
            );
        }

        // controlOn
        for (dead, has_weapon) in [(true, true), (false, true), (false, false)] {
            let setup = |c: &Runtime| {
                let pip = c.object(&[("noAct", B(true))]);
                c.set(c.class("World"), "w", c.object(&[("pip", pip.clone())]))
                    .unwrap();
                let pers = c.object(&[("dead", B(dead))]);
                let weapon = if has_weapon {
                    c.object(&[("vis", c.object(&[("visible", B(false))]))])
                } else {
                    Null
                };
                let me = c.instance("UnitPlayer");
                c.set(me.clone(), "pers", pers).unwrap();
                c.set(me.clone(), "invulner", B(true)).unwrap();
                c.set(me.clone(), "ggControl", B(false)).unwrap();
                c.set(me.clone(), "currentWeapon", weapon.clone()).unwrap();
                (me, pip, weapon)
            };
            let cn = make_runtime();
            let cl = make_runtime();
            let (mn, pn, wn) = setup(&cn);
            let (ml, pl, wl) = setup(&cl);
            assert_same_result(
                &unit_player_control_on(&cn, mn.clone(), &[]),
                &call_legacy(&cl, "UnitPlayer", "controlOn", ml.clone(), &[]),
                "controlOn",
            );
            assert_same_prop(&cn, &mn, &cl, &ml, "invulner", "controlOn");
            assert_same_prop(&cn, &mn, &cl, &ml, "ggControl", "controlOn");
            assert_same_prop(&cn, &pn, &cl, &pl, "noAct", "controlOn");
            if has_weapon {
                assert_eq!(
                    snapshot_props(&cn, &cn.get(wn, "vis").unwrap()),
                    snapshot_props(&cl, &cl.get(wl, "vis").unwrap())
                );
            }
        }

        // unlurk
        for (lurked, stay) in [(true, true), (true, false), (false, true)] {
            let cn = make_runtime();
            let cl = make_runtime();
            let mn = cn.instance("UnitPlayer");
            let ml = cl.instance("UnitPlayer");
            for (c, m) in [(&cn, &mn), (&cl, &ml)] {
                c.set(m.clone(), "lurked", B(lurked)).unwrap();
                c.set(m.clone(), "stay", B(stay)).unwrap();
            }
            assert_same_result(
                &unit_player_unlurk(&cn, mn.clone(), &[]),
                &call_legacy(&cl, "UnitPlayer", "unlurk", ml.clone(), &[]),
                "unlurk",
            );
            for k in ["lurked", "t_work", "work"] {
                assert_same_prop(&cn, &mn, &cl, &ml, k, "unlurk");
            }
        }

        // endAllEffect & clearAddictions
        for count in [0, 2] {
            let setup = |c: &Runtime| {
                let mut list = Vec::new();
                for _ in 0..count {
                    list.push(c.object(&[("$calls", N(0.0))]));
                }
                let me = c.instance("UnitPlayer");
                c.set(me.clone(), "effects", c.array(list)).unwrap();
                let addictions = c.object(&[("dash", N(5.0)), ("med", N(2.0))]);
                c.set(
                    me.clone(),
                    "pers",
                    c.object(&[("addictions", addictions.clone())]),
                )
                .unwrap();
                (me, addictions)
            };
            let cn = make_runtime();
            let cl = make_runtime();
            let (mn, an) = setup(&cn);
            let (ml, al) = setup(&cl);
            let en = cn
                .items(cn.get(mn.clone(), "effects").unwrap(), true)
                .unwrap();
            let el = cl
                .items(cl.get(ml.clone(), "effects").unwrap(), true)
                .unwrap();
            assert_same_result(
                &unit_player_end_all_effect(&cn, mn.clone(), &[]),
                &call_legacy(&cl, "UnitPlayer", "endAllEffect", ml.clone(), &[]),
                "endAllEffect",
            );
            for (a, b) in en.iter().zip(el.iter()) {
                assert_same_prop(&cn, a, &cl, b, "$calls", "endAllEffect");
            }
            assert_eq!(
                cn.num(
                    cn.get(cn.get(mn.clone(), "effects").unwrap(), "length")
                        .unwrap()
                ),
                cl.num(
                    cl.get(cl.get(ml.clone(), "effects").unwrap(), "length")
                        .unwrap()
                )
            );
            assert_same_result(
                &unit_player_clear_addictions(&cn, mn, &[]),
                &call_legacy(&cl, "UnitPlayer", "clearAddictions", ml, &[]),
                "clearAddictions",
            );
            assert_eq!(snapshot_props(&cn, &an), snapshot_props(&cl, &al));
        }
    }

    #[test]
    fn observation_raddamage_and_ammo_match_legacy() {
        for (args, sneak, demask, lurked, is_sit, obs) in [
            (vec![N(10.0), N(5.0)], 2.0, 40.0, false, false, 0.0),
            (vec![N(10.0), N(1.0)], 5.0, 0.0, true, true, 5.0),
            (vec![N(10.0)], 3.0, 0.0, false, true, 15.0),
            (vec![N(0.0), N(5.0)], 5.0, 0.0, false, false, 4.0),
            (vec![N(f64::NAN), N(5.0)], 5.0, 0.0, false, false, 4.0),
        ] {
            let setup = |c: &Runtime| {
                let pers = c.object(&[("visiMult", N(1.2)), ("sneakLurk", N(1.5))]);
                let me = c.instance("UnitPlayer");
                c.set(me.clone(), "sneak", N(sneak)).unwrap();
                c.set(me.clone(), "demask", N(demask)).unwrap();
                c.set(me.clone(), "pers", pers).unwrap();
                c.set(me.clone(), "stealthMult", N(0.8)).unwrap();
                c.set(me.clone(), "lurked", B(lurked)).unwrap();
                c.set(me.clone(), "isSit", B(is_sit)).unwrap();
                c.set(me.clone(), "obs", N(obs)).unwrap();
                c.set(me.clone(), "maxObs", N(10.0)).unwrap();
                c.set(me.clone(), "isObs", N(0.0)).unwrap();
                me
            };
            let cn = make_runtime();
            let cl = make_runtime();
            let mn = setup(&cn);
            let ml = setup(&cl);
            assert_same_result(
                &unit_player_observation(&cn, mn.clone(), &args),
                &call_legacy(&cl, "UnitPlayer", "observation", ml.clone(), &args),
                "observation",
            );
            assert_same_prop(&cn, &mn, &cl, &ml, "obs", "observation");
            assert_same_prop(&cn, &mn, &cl, &ml, "isObs", "observation");
        }

        // raddamage
        for (args, t_nogas) in [
            (vec![N(0.5), N(10.0)], 0.0),
            (vec![N(0.5), N(10.0), N(0.0)], 5.0),
            (vec![N(0.1), N(10.0), N(1.0)], 0.0),
            (vec![N(0.5), N(10.0), N(1.0)], 0.0),
            (vec![N(f64::NAN), N(10.0), N(1.0)], 0.0),
            (vec![N(0.5), N(10.0), N(2.0)], 0.0),
        ] {
            let setup = |c: &Runtime| {
                let gg = c.object(&[("drad", N(3.0))]);
                c.set(c.class("World"), "w", c.object(&[("gg", gg.clone())]))
                    .unwrap();
                let me = c.instance("UnitPlayer");
                c.set(me.clone(), "t_nogas", N(t_nogas)).unwrap();
                c.set(me.clone(), "ddam1", N(2.0)).unwrap();
                c.set(me.clone(), "ddam2", Null).unwrap();
                (me, gg)
            };
            let cn = make_runtime();
            let cl = make_runtime();
            let (mn, gn) = setup(&cn);
            let (ml, gl) = setup(&cl);
            assert_same_result(
                &unit_player_raddamage(&cn, mn.clone(), &args),
                &call_legacy(&cl, "UnitPlayer", "raddamage", ml.clone(), &args),
                "raddamage",
            );
            assert_same_prop(&cn, &gn, &cl, &gl, "drad", "raddamage");
            assert_same_prop(&cn, &mn, &cl, &ml, "ddam1", "raddamage");
            assert_same_prop(&cn, &mn, &cl, &ml, "ddam2", "raddamage");
        }

        // getInvAmmo
        for (has_inv, kol, args) in [
            (false, 0.0, vec![s("9mm")]),
            (true, 10.0, vec![s("9mm"), N(4.0), N(1.0), B(true)]),
            (true, 5.7, vec![s("9mm"), N(8.0), N(2.0), B(true)]),
            (true, 5.7, vec![s("9mm"), N(8.0), N(2.0), B(false)]),
            (true, 1.0, vec![s("9mm"), N(4.0), N(2.0), B(true)]),
            (true, 3.0, vec![U, N(1.0), N(1.0), B(true)]),
        ] {
            let setup = |c: &Runtime| {
                let item = c.object(&[("kol", N(kol))]);
                let items = c.object(&[("9mm", item.clone()), ("null", item.clone())]);
                let invent = if has_inv {
                    c.object(&[("items", items)])
                } else {
                    Null
                };
                let me = c.instance("UnitPlayer");
                c.set(me.clone(), "invent", invent).unwrap();
                (me, item)
            };
            let cn = make_runtime();
            let cl = make_runtime();
            let (mn, in_) = setup(&cn);
            let (ml, il) = setup(&cl);
            assert_same_result(
                &unit_player_get_inv_ammo(&cn, mn, &args),
                &call_legacy(&cl, "UnitPlayer", "getInvAmmo", ml, &args),
                "getInvAmmo",
            );
            assert_same_prop(&cn, &in_, &cl, &il, "kol", "getInvAmmo");
        }
    }

    #[test]
    fn weapon_pos_filters_anim_stay_refresh_and_levit_match_legacy() {
        // setPunchWeaponPos
        for cel_x in [50.0, 5.0, 10.0] {
            let setup = |c: &Runtime| {
                let me = c.instance("UnitPlayer");
                c.set(me.clone(), "X", N(10.0)).unwrap();
                c.set(me.clone(), "Y", N(20.0)).unwrap();
                c.set(me.clone(), "scX", N(30.0)).unwrap();
                c.set(me.clone(), "scY", N(40.0)).unwrap();
                c.set(me.clone(), "celX", N(cel_x)).unwrap();
                (me, c.instance("WPunch"))
            };
            let cn = make_runtime();
            let cl = make_runtime();
            let (mn, wn) = setup(&cn);
            let (ml, wl) = setup(&cl);
            assert_same_result(
                &unit_player_set_punch_weapon_pos(&cn, mn, std::slice::from_ref(&wn)),
                &call_legacy(
                    &cl,
                    "UnitPlayer",
                    "setPunchWeaponPos",
                    ml,
                    std::slice::from_ref(&wl),
                ),
                "setPunchWeaponPos",
            );
            for k in ["X", "Y", "rot"] {
                assert_same_prop(&cn, &wn, &cl, &wl, k, "setPunchWeaponPos");
            }
        }

        // setFilters
        for (f_levit, levit, frac_levit, has_f2, d_jump, f_stealth, f_inv) in [
            (true, 1.0, 2.0, true, false, true, true),
            (true, 1.0, 1.0, true, false, false, false),
            (true, 0.0, 1.0, false, true, false, true),
            (true, 2.0, 1.0, false, true, false, false),
            (true, f64::NAN, 1.0, false, true, false, false),
            (false, 1.0, 2.0, true, true, true, false),
        ] {
            let setup = |c: &Runtime| {
                let osn = c.object(&[]);
                let vis = c.object(&[("osn", osn.clone())]);
                let me = c.instance("UnitPlayer");
                c.set(me.clone(), "f_levit", B(f_levit)).unwrap();
                c.set(me.clone(), "levit", N(levit)).unwrap();
                c.set(me.clone(), "fracLevit", N(frac_levit)).unwrap();
                c.set(me.clone(), "fraction", N(1.0)).unwrap();
                c.set(me.clone(), "levitFilter1", s("L1")).unwrap();
                c.set(
                    me.clone(),
                    "levitFilter2",
                    if has_f2 { s("L2") } else { Null },
                )
                .unwrap();
                c.set(me.clone(), "dJump", B(d_jump)).unwrap();
                c.set(me.clone(), "f_die", B(true)).unwrap();
                c.set(me.clone(), "dieFilter", s("DIE")).unwrap();
                c.set(me.clone(), "f_shad", B(true)).unwrap();
                c.set(me.clone(), "shadowFilter", s("SHAD")).unwrap();
                c.set(me.clone(), "f_dash", B(true)).unwrap();
                c.set(me.clone(), "dashFilter", s("DASH")).unwrap();
                c.set(me.clone(), "f_stealth", B(f_stealth)).unwrap();
                c.set(me.clone(), "stealthFilter", s("ST")).unwrap();
                c.set(me.clone(), "f_inv", B(f_inv)).unwrap();
                c.set(me.clone(), "invulnerFilter1", s("I1")).unwrap();
                c.set(me.clone(), "invulnerFilter2", s("I2")).unwrap();
                c.set(me.clone(), "vis", vis.clone()).unwrap();
                (me, vis, osn)
            };
            let cn = make_runtime();
            let cl = make_runtime();
            let (mn, vn, on) = setup(&cn);
            let (ml, vl, ol) = setup(&cl);
            assert_same_result(
                &unit_player_set_filters(&cn, mn, &[]),
                &call_legacy(&cl, "UnitPlayer", "setFilters", ml, &[]),
                "setFilters",
            );
            assert_same_prop(&cn, &vn, &cl, &vl, "alpha", "setFilters");
            assert_eq!(
                cn.text(cn.get(on, "filters").unwrap()),
                cl.text(cl.get(ol, "filters").unwrap())
            );
        }

        // stopAnim & refreshVis
        {
            let setup = |c: &Runtime| {
                let body = c.object(&[("$calls", N(0.0))]);
                let osn = c.object(&[("body", body.clone()), ("currentFrameLabel", s("idle"))]);
                let vis = c.object(&[("osn", osn.clone())]);
                let app = c.object(&[("cMagic", N(0x33aa55 as f64))]);
                c.set(c.class("World"), "w", c.object(&[("app", app)]))
                    .unwrap();
                let lf1 = c.object(&[]);
                let tf = c.object(&[]);
                let me = c.instance("UnitPlayer");
                c.set(me.clone(), "vis", vis).unwrap();
                c.set(me.clone(), "levitFilter1", lf1.clone()).unwrap();
                c.set(me.clone(), "teleFilter", tf.clone()).unwrap();
                (me, body, osn, lf1, tf)
            };
            let cn = make_runtime();
            let cl = make_runtime();
            let (mn, bn, on, l1n, tfn) = setup(&cn);
            let (ml, bl, ol, l1l, tfl) = setup(&cl);
            assert_same_result(
                &unit_player_stop_anim(&cn, mn.clone(), &[]),
                &call_legacy(&cl, "UnitPlayer", "stopAnim", ml.clone(), &[]),
                "stopAnim",
            );
            assert_same_prop(&cn, &bn, &cl, &bl, "$calls", "stopAnim");
            assert_same_result(
                &unit_player_refresh_vis(&cn, mn.clone(), &[]),
                &call_legacy(&cl, "UnitPlayer", "refreshVis", ml.clone(), &[]),
                "refreshVis",
            );
            assert_same_prop(&cn, &on, &cl, &ol, "currentFrame", "refreshVis");
            assert_same_prop(&cn, &mn, &cl, &ml, "teleColor", "refreshVis");
            assert_same_prop(&cn, &l1n, &cl, &l1l, "color", "refreshVis.levitFilter1");
            assert_same_prop(&cn, &tfn, &cl, &tfl, "color", "refreshVis.teleFilter");
        }

        // getStayFrame
        for (sh_x1, sh_x2, storona, is_sit) in [
            (0.0, 1.0, 1.0, false),
            (0.0, 1.0, 1.0, true),
            (0.0, 0.5, 1.0, true),
            (0.4, 0.0, 1.0, true),
            (0.0, 0.6, 1.0, false),
            (0.6, 0.0, 1.0, false),
            (0.5, 0.0, -1.0, true),
            (0.0, 0.5, -1.0, true),
            (0.5, 0.0, -1.0, false),
            (0.0, 0.5, -1.0, false),
            (0.1, 0.1, 1.0, false),
            (f64::NAN, 0.2, 1.0, false),
        ] {
            let cn = make_runtime();
            let cl = make_runtime();
            let mn = cn.instance("UnitPlayer");
            let ml = cl.instance("UnitPlayer");
            for (c, m) in [(&cn, &mn), (&cl, &ml)] {
                c.set(m.clone(), "shX1", N(sh_x1)).unwrap();
                c.set(m.clone(), "shX2", N(sh_x2)).unwrap();
                c.set(m.clone(), "storona", N(storona)).unwrap();
                c.set(m.clone(), "isSit", B(is_sit)).unwrap();
            }
            assert_same_result(
                &unit_player_get_stay_frame(&cn, mn, &[]),
                &call_legacy(&cl, "UnitPlayer", "getStayFrame", ml, &[]),
                "getStayFrame",
            );
        }

        // UnitPon.weaponLevit
        for (has_w, has_tf, krep, tip, has_kor) in [
            (false, true, N(0.0), 1.0, true),
            (true, false, N(0.0), 1.0, true),
            (true, true, Null, 1.0, true),
            (true, true, N(0.0), 5.0, true),
            (true, true, N(0.0), 1.0, true),
            (true, true, N(0.0), 1.0, false),
        ] {
            let setup = |c: &Runtime| {
                let kor = if has_kor { c.object(&[]) } else { Null };
                let vis = c.object(&[("kor", kor.clone())]);
                let w = if has_w {
                    c.object(&[("tip", N(tip)), ("vis", vis.clone())])
                } else {
                    Null
                };
                let me = c.instance("UnitPon");
                c.set(me.clone(), "currentWeapon", w).unwrap();
                c.set(
                    me.clone(),
                    "teleFilter",
                    if has_tf { s("TF") } else { Null },
                )
                .unwrap();
                c.set(me.clone(), "weaponKrep", krep.clone()).unwrap();
                (me, vis, kor)
            };
            let cn = make_runtime();
            let cl = make_runtime();
            let (mn, vn, kn) = setup(&cn);
            let (ml, vl, kl) = setup(&cl);
            assert_same_result(
                &unit_pon_weapon_levit(&cn, mn, &[]),
                &call_legacy(&cl, "UnitPon", "weaponLevit", ml, &[]),
                "weaponLevit",
            );
            assert_eq!(
                cn.text(cn.get(vn, "filters").unwrap()),
                cl.text(cl.get(vl, "filters").unwrap())
            );
            if has_kor {
                assert_eq!(
                    cn.text(cn.get(kn, "filters").unwrap()),
                    cl.text(cl.get(kl, "filters").unwrap())
                );
            }
        }
    }
}
