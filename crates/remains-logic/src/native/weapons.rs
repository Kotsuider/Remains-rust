//! Rewritten weapon base methods (migrated from `generated::block_11`).

use crate::native::{arg, arg_i32, arg_num, as_instance, get_bool, get_num, is_nullish, set_prop};
use crate::{Flow, Result, Runtime, V, V::*, s};

/// Convert raw XML mass to internal physics mass (`> 0` scaled by `1/50`, else `0`).
#[inline]
pub(crate) fn compute_weapon_massa(raw_massa: f64) -> f64 {
    if raw_massa > 0.0 {
        raw_massa / 50.0
    } else {
        0.0
    }
}

/// Convert an angle in degrees to radians.
#[inline]
pub(crate) fn deg_to_rad(deg: f64) -> f64 {
    (deg * std::f64::consts::PI) / 180.0
}

/// Derive `(critM, critCh)` from the XML `@crit` attribute value.
#[inline]
pub(crate) fn compute_crit_params(crit: f64) -> (f64, f64) {
    (crit - 1.0, 0.1 * crit)
}

/// Convert XML `@prec` or `@antiprec` value into world-space units.
#[inline]
pub(crate) fn scale_precision(value: f64) -> f64 {
    value * 40.0
}

/// Compute final weapon damage with flat bonus, multipliers, skill bonus, and wear penalty.
#[inline]
pub(crate) fn compute_weapon_damage(
    base_damage: f64,
    mult: f64,
    dam_add: f64,
    dam_mult: f64,
    skill_plus_dam: f64,
    breaking: f64,
) -> f64 {
    ((((base_damage + dam_add) * dam_mult) * mult) * skill_plus_dam) * (1.0 - breaking * 0.3)
}

/// Compute effective weapon precision scaled by multipliers and owner stance modifier.
#[inline]
pub(crate) fn compute_weapon_precision(
    precision: f64,
    prec_mult: f64,
    mult: f64,
    stance_mult: f64,
    owner_prec_mult_cont: f64,
) -> f64 {
    (((precision * prec_mult) * (1.0 + (stance_mult - 1.0) * 0.5)) * mult) * owner_prec_mult_cont
}

/// Compute total bullet knockback from base, weapon multiplier, and ammo multiplier.
#[inline]
pub(crate) fn compute_bullet_knockback(base: f64, mult: f64, ammo_mult: f64) -> f64 {
    (base * mult) * ammo_mult
}

/// Compute total bullet piercing from base, weapon bonus, and ammo bonus.
#[inline]
pub(crate) fn compute_bullet_pier(base: f64, add: f64, ammo_add: f64) -> f64 {
    (base + add) + ammo_add
}

/// Compute combined critical hit chance from weapon, owner, and bonus values.
#[inline]
pub(crate) fn compute_crit_chance(weapon_crit_ch: f64, owner_crit_ch: f64, critch_add: f64) -> f64 {
    (weapon_crit_ch + owner_crit_ch) + critch_add
}

/// Cap `value` at `max_value`, leaving `NaN` untouched like AS3 `>`.
#[inline]
pub(crate) fn clamp_max(value: f64, max_value: f64) -> f64 {
    if value > max_value { max_value } else { value }
}

/// Compute weapon visual X position after recoil displacement.
#[inline]
pub(crate) fn compute_recoil_x(x: f64, t_ret: f64, scale_x: f64) -> f64 {
    x - (t_ret * scale_x) * 2.0
}

/// Compute free-aim weapon visual rotation in degrees (`rot_rad` in radians).
#[inline]
pub(crate) fn compute_free_rotation(rot_rad: f64, rot_up: f64, facing_left: bool) -> f64 {
    let base = (rot_rad * 180.0) / std::f64::consts::PI;
    if facing_left {
        (base + 180.0) + rot_up
    } else {
        base - rot_up
    }
}

/// Compute attached weapon visual rotation in degrees (`rot_rad` in radians).
#[inline]
pub(crate) fn compute_attached_rotation(
    rot_rad: f64,
    rot_up: f64,
    owner_storona: f64,
    weap_storona: f64,
) -> f64 {
    let base = (rot_rad * 180.0) / std::f64::consts::PI;
    (base + 90.0 * (1.0 - owner_storona)) - rot_up * weap_storona
}

#[inline]
fn xml_attr_if_present(c: &Runtime, xml: &V, attr: &str) -> Result<Option<V>> {
    let value = c.get(xml.clone(), attr)?;
    let len = c.call(value.clone(), "length", vec![])?;
    Ok(if c.truth(len) { Some(value) } else { None })
}

#[inline]
fn copy_xml_attrs(c: &Runtime, me: &V, xml: &V, mapping: &[(&str, &str)]) -> Result<()> {
    for &(attr, prop) in mapping {
        if let Some(value) = xml_attr_if_present(c, xml, attr)? {
            set_prop(c, me, prop, value)?;
        }
    }
    Ok(())
}

#[inline]
fn uses_inventory_ammo(c: &Runtime, me: &V, ammo: &V) -> Result<bool> {
    if c.equal(ammo.clone(), s("recharg")) || c.equal(ammo.clone(), s("not")) {
        return Ok(false);
    }
    Ok(get_num(c, me, "holder")? > 0.0)
}

// @as3 ported fe.weapon.Weapon.err | Format an error string identifying the weapon and its owner.
pub(crate) fn weapon_err(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let nazv = c.text(c.get(me.clone(), "nazv")?);
    let owner = c.get(me.clone(), "owner")?;
    let owner_nazv = if c.truth(owner.clone()) {
        c.text(c.get(owner, "nazv")?)
    } else {
        "????".to_owned()
    };
    Ok(S(format!("Error weapon {nazv}:{owner_nazv}")))
}

// @as3 ported fe.weapon.Weapon.getVisParam | Read visual configuration attributes from XML onto the weapon.
pub(crate) fn weapon_get_vis_param(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let xml = arg(args, 0);
    if is_nullish(&xml) {
        return Ok(U);
    }
    let vweap = c.get(xml.clone(), "@vweap")?;
    if c.num(c.call(vweap.clone(), "length", vec![])?) > 0.0 {
        set_prop(c, &me, "svisv", vweap)?;
    }
    if let Some(value) = xml_attr_if_present(c, &xml, "@tipdec")? {
        set_prop(c, &me, "tipDecal", value)?;
    }
    if xml_attr_if_present(c, &xml, "@shell")?.is_some() {
        set_prop(c, &me, "shell", B(true))?;
    }
    if let Some(value) = xml_attr_if_present(c, &xml, "@spring")? {
        set_prop(c, &me, "spring", value)?;
    }
    if xml_attr_if_present(c, &xml, "@bulanim")?.is_some() {
        set_prop(c, &me, "bulAnim", B(true))?;
    }
    if xml_attr_if_present(c, &xml, "@phisbul")?.is_some() {
        set_prop(c, &me, "bulBlend", s("normal"))?;
    }
    copy_xml_attrs(
        c,
        &me,
        &xml,
        &[
            ("@visexpl", "visexpl"),
            ("@shine", "shine"),
            ("@vbul", "visbul"),
            ("@flare", "flare"),
        ],
    )?;
    Ok(U)
}

// @as3 ported fe.weapon.Weapon.getSndParam | Read sound configuration attributes from XML onto the weapon.
pub(crate) fn weapon_get_snd_param(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let xml = arg(args, 0);
    if is_nullish(&xml) {
        return Ok(U);
    }
    copy_xml_attrs(
        c,
        &me,
        &xml,
        &[
            ("@shoot", "sndShoot"),
            ("@shoot_n", "sndShoot_n"),
            ("@reload", "sndReload"),
            ("@hit", "sndHit"),
            ("@prep", "sndPrep"),
            ("@t1", "snd_t_prep1"),
            ("@t2", "snd_t_prep2"),
            ("@noise", "noise"),
        ],
    )?;
    Ok(U)
}

// @as3 ported fe.weapon.Weapon.getDopParam | Read secondary effect attributes from XML onto the weapon.
pub(crate) fn weapon_get_dop_param(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let xml = arg(args, 0);
    if is_nullish(&xml) {
        return Ok(U);
    }
    copy_xml_attrs(
        c,
        &me,
        &xml,
        &[
            ("@vision", "visionMult"),
            ("@effect", "dopEffect"),
            ("@damage", "dopDamage"),
            ("@ch", "dopCh"),
            ("@probiv", "probiv"),
        ],
    )?;
    Ok(U)
}

// @as3 ported fe.weapon.Weapon.getPhisParam | Read physics and ballistics attributes from XML onto the weapon.
pub(crate) fn weapon_get_phis_param(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let xml = arg(args, 0);
    if is_nullish(&xml) {
        return Ok(U);
    }
    let raw_massa = get_num(c, &xml, "@massa")?;
    set_prop(c, &me, "massa", N(compute_weapon_massa(raw_massa)))?;
    if let Some(value) = xml_attr_if_present(c, &xml, "@m")? {
        set_prop(c, &me, "mass", value)?;
    }
    if let Some(value) = xml_attr_if_present(c, &xml, "@drot")? {
        set_prop(c, &me, "drot", N(deg_to_rad(c.num(value))))?;
    }
    if let Some(value) = xml_attr_if_present(c, &xml, "@drot2")? {
        set_prop(c, &me, "drot2", N(deg_to_rad(c.num(value))))?;
    }
    copy_xml_attrs(
        c,
        &me,
        &xml,
        &[
            ("@recoil", "recoil"),
            ("@speed", "speed"),
            ("@deviation", "deviation"),
            ("@flame", "flame"),
            ("@grav", "grav"),
        ],
    )?;
    let owner = c.get(me.clone(), "owner")?;
    if c.truth(owner.clone()) {
        let owner_fraction = c.get(owner, "fraction")?;
        let player_fraction = c.get(c.class("Unit"), "F_PLAYER")?;
        if !c.equal(owner_fraction, player_fraction)
            && let Some(grav2) = xml_attr_if_present(c, &xml, "@grav2")?
        {
            set_prop(c, &me, "grav", grav2)?;
        }
    }
    copy_xml_attrs(c, &me, &xml, &[("@accel", "accel"), ("@navod", "navod")])?;
    if xml_attr_if_present(c, &xml, "@distexpl")?.is_some() {
        set_prop(c, &me, "distExpl", B(true))?;
    }
    if xml_attr_if_present(c, &xml, "@volna")?.is_some() {
        set_prop(c, &me, "volna", B(true))?;
    }
    Ok(U)
}

// @as3 ported fe.weapon.Weapon.getCharParam | Read combat characteristic attributes from XML onto the weapon.
pub(crate) fn weapon_get_char_param(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let xml = arg(args, 0);
    if is_nullish(&xml) {
        return Ok(U);
    }
    copy_xml_attrs(
        c,
        &me,
        &xml,
        &[
            ("@maxhp", "maxhp"),
            ("@damage", "damage"),
            ("@damexpl", "damageExpl"),
            ("@rapid", "rapid"),
            ("@pier", "pier"),
        ],
    )?;
    if let Some(value) = xml_attr_if_present(c, &xml, "@crit")? {
        let (crit_m, crit_ch) = compute_crit_params(c.num(value));
        set_prop(c, &me, "critM", N(crit_m))?;
        set_prop(c, &me, "critCh", N(crit_ch))?;
    }
    copy_xml_attrs(
        c,
        &me,
        &xml,
        &[
            ("@critdam", "critDamPlus"),
            ("@knock", "otbros"),
            ("@tipdam", "tipDamage"),
        ],
    )?;
    if let Some(value) = xml_attr_if_present(c, &xml, "@prec")? {
        set_prop(c, &me, "precision", N(scale_precision(c.num(value))))?;
    }
    if let Some(value) = xml_attr_if_present(c, &xml, "@antiprec")? {
        set_prop(c, &me, "antiprec", N(scale_precision(c.num(value))))?;
    }
    copy_xml_attrs(
        c,
        &me,
        &xml,
        &[
            ("@destroy", "destroy"),
            ("@kol", "kol"),
            ("@dkol", "dkol"),
            ("@expl", "explRadius"),
            ("@expltip", "explTip"),
            ("@explkol", "explKol"),
            ("@prep", "prep"),
        ],
    )?;
    let is_auto = get_num(c, &me, "rapid")? <= 6.0;
    set_prop(c, &me, "auto", B(is_auto))?;
    if let Some(value) = xml_attr_if_present(c, &xml, "@auto")? {
        let auto_flag = !c.equal(value, s("0"));
        set_prop(c, &me, "auto", B(auto_flag))?;
    }
    Ok(U)
}

// @as3 ported fe.weapon.Weapon.getAmmoParam | Read magazine, reload, mana, and magic cost attributes from XML.
pub(crate) fn weapon_get_ammo_param(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let xml = arg(args, 0);
    if is_nullish(&xml) {
        return Ok(U);
    }
    copy_xml_attrs(
        c,
        &me,
        &xml,
        &[
            ("@holder", "holder"),
            ("@rashod", "rashod"),
            ("@reload", "reload"),
            ("@recharg", "recharg"),
        ],
    )?;
    if let Some(value) = xml_attr_if_present(c, &xml, "@mana")? {
        let stored = c.set(me.clone(), "dmana", value)?;
        set_prop(c, &me, "mana", stored)?;
    }
    if let Some(value) = xml_attr_if_present(c, &xml, "@magic")? {
        let stored = c.set(me.clone(), "dmagic", value)?;
        set_prop(c, &me, "magic", stored)?;
    }
    Ok(U)
}

// @as3 ported fe.weapon.Weapon.addVisual2 | Attach the weapon visual to its world layer for type 5 weapons.
pub(crate) fn weapon_add_visual2(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if c.equal(c.get(me.clone(), "tip")?, N(5.0)) {
        let vis = c.get(me.clone(), "vis")?;
        if c.truth(vis.clone()) {
            let vis_objs = c.get(c.get(c.get(c.class("World"), "w")?, "grafon")?, "visObjs")?;
            let layer_key = c.text(c.get(me.clone(), "sloy")?);
            let layer = c.get(vis_objs, &layer_key)?;
            c.call(layer, "addChild", vec![vis])?;
        }
    }
    Ok(U)
}

// @as3 ported fe.weapon.Weapon.attackPos | Return whether the weapon's attack and reload cooldowns have elapsed.
pub(crate) fn weapon_attack_pos(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let ready = if get_num(c, &me, "t_attack")? <= 0.0 {
        get_num(c, &me, "t_reload")? <= 0.0
    } else {
        false
    };
    Ok(B(ready))
}

// @as3 ported fe.weapon.Weapon.getBulXY | Compute bullet spawn coordinates from the emitter clip or fall back to weapon X/Y.
pub(crate) fn weapon_get_bul_xy(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let transform = (|| -> Result<bool> {
        let vis = c.get(me.clone(), "vis")?;
        if !c.truth(vis.clone()) {
            return Ok(false);
        }
        let emit = c.get(vis.clone(), "emit")?;
        if !c.truth(emit.clone()) {
            return Ok(false);
        }
        let parent = c.get(vis.clone(), "parent")?;
        if !c.truth(parent.clone()) {
            return Ok(false);
        }
        let emit_x = c.get(emit.clone(), "x")?;
        let emit_y = c.get(emit, "y")?;
        let local_pt = c.create("Point", vec![emit_x, emit_y])?;
        let global_pt = c.call(vis, "localToGlobal", vec![local_pt])?;
        let parent_pt = c.call(parent, "globalToLocal", vec![global_pt])?;
        let bul_x = c.get(parent_pt.clone(), "x")?;
        set_prop(c, &me, "bulX", bul_x)?;
        let bul_y = c.get(parent_pt, "y")?;
        set_prop(c, &me, "bulY", bul_y)?;
        Ok(true)
    })();
    match transform {
        Ok(true) => Ok(U),
        Ok(false) | Err(Flow::Error(_)) => {
            let x = c.get(me.clone(), "X")?;
            set_prop(c, &me, "bulX", x)?;
            let y = c.get(me.clone(), "Y")?;
            set_prop(c, &me, "bulY", y)?;
            Ok(U)
        }
        Err(other) => Err(other),
    }
}

// @as3 ported fe.weapon.Weapon.resultDamage | Compute final weapon damage from base damage, multipliers, skill, and wear.
pub(crate) fn weapon_result_damage(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let base_damage = arg_num(c, args, 0, f64::NAN);
    let mult = arg_num(c, args, 1, 1.0);
    let dam_add = get_num(c, &me, "damAdd")?;
    let dam_mult = get_num(c, &me, "damMult")?;
    let skill_plus_dam = get_num(c, &me, "skillPlusDam")?;
    let breaking = get_num(c, &me, "breaking")?;
    Ok(N(compute_weapon_damage(
        base_damage,
        mult,
        dam_add,
        dam_mult,
        skill_plus_dam,
        breaking,
    )))
}

// @as3 ported fe.weapon.Weapon.resultPrec | Compute effective weapon precision including stance and owner modifiers.
pub(crate) fn weapon_result_prec(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let mult = arg_num(c, args, 0, 1.0);
    let stance_mult = arg_num(c, args, 1, 1.0);
    let precision = get_num(c, &me, "precision")?;
    let prec_mult = get_num(c, &me, "precMult")?;
    let owner = c.get(me.clone(), "owner")?;
    let owner_prec_mult_cont = get_num(c, &owner, "precMultCont")?;
    Ok(N(compute_weapon_precision(
        precision,
        prec_mult,
        mult,
        stance_mult,
        owner_prec_mult_cont,
    )))
}

// @as3 ported fe.weapon.Weapon.resultRapid | Return the base rapid interval coerced to Number.
pub(crate) fn weapon_result_rapid(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    Ok(N(arg_num(c, args, 0, f64::NAN)))
}

// @as3 ported fe.weapon.Weapon.setBullet | Copy weapon, ammo modifier, and owner crit properties onto a spawned bullet.
pub(crate) fn weapon_set_bullet(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let bullet = arg(args, 0);
    set_prop(c, &bullet, "tipDamage", c.get(me.clone(), "tipDamage")?)?;
    set_prop(c, &bullet, "tipDecal", c.get(me.clone(), "tipDecal")?)?;

    let knockback = compute_bullet_knockback(
        get_num(c, &me, "otbros")?,
        get_num(c, &me, "otbrosMult")?,
        get_num(c, &me, "ammoOtbros")?,
    );
    set_prop(c, &bullet, "otbros", N(knockback))?;

    let pier = compute_bullet_pier(
        get_num(c, &me, "pier")?,
        get_num(c, &me, "pierAdd")?,
        get_num(c, &me, "ammoPier")?,
    );
    set_prop(c, &bullet, "pier", N(pier))?;

    set_prop(c, &bullet, "armorMult", c.get(me.clone(), "ammoArmor")?)?;
    set_prop(c, &bullet, "destroy", c.get(me.clone(), "destroy")?)?;

    let precision = get_num(c, &me, "precision")? * get_num(c, &me, "ammoPrec")?;
    set_prop(c, &bullet, "precision", N(precision))?;

    set_prop(c, &bullet, "explTip", c.get(me.clone(), "explTip")?)?;

    let expl_radius = get_num(c, &me, "explRadius")? * get_num(c, &me, "explRadMult")?;
    set_prop(c, &bullet, "explRadius", N(expl_radius))?;

    set_prop(c, &bullet, "explKol", c.get(me.clone(), "explKol")?)?;
    set_prop(c, &bullet, "spring", c.get(me.clone(), "spring")?)?;
    set_prop(c, &bullet, "flare", c.get(me.clone(), "flare")?)?;

    let raw_probiv = get_num(c, &me, "probiv")? + get_num(c, &me, "ammoProbiv")?;
    let stored_probiv = c.num(c.set(bullet.clone(), "probiv", N(raw_probiv))?);
    if stored_probiv > 1.0 {
        set_prop(c, &bullet, "probiv", N(clamp_max(stored_probiv, 1.0)))?;
    }

    let ammo_mod_raw = c.get(me.clone(), "ammoMod")?;
    let ammo_mod = c.num(ammo_mod_raw.clone());
    if ammo_mod >= 0.0 {
        set_prop(c, &bullet, "tipDamage", ammo_mod_raw)?;
        if ammo_mod == 8.0 {
            let zero = c.set(bullet.clone(), "otbros", N(0.0))?;
            set_prop(c, &bullet, "destroy", zero)?;
        }
    }

    let owner = c.get(me.clone(), "owner")?;
    let mut cached_crit_ch = None;
    if c.truth(owner.clone()) {
        let weap_crit_ch = get_num(c, &me, "critCh")?;
        cached_crit_ch = Some(weap_crit_ch);
        let owner_crit_ch = get_num(c, &owner, "critCh")?;
        let critch_add = get_num(c, &me, "critchAdd")?;
        set_prop(
            c,
            &bullet,
            "critCh",
            N(compute_crit_chance(weap_crit_ch, owner_crit_ch, critch_add)),
        )?;
        set_prop(c, &bullet, "critInvis", c.get(owner.clone(), "critInvis")?)?;
        let crit_dam_mult = get_num(c, &owner, "critDamMult")? + get_num(c, &me, "critDamPlus")?;
        set_prop(c, &bullet, "critDamMult", N(crit_dam_mult))?;
        set_prop(c, &bullet, "critM", c.get(me.clone(), "critM")?)?;
    }

    let abs_pier_rnd = get_num(c, &me, "absPierRnd")?;
    if abs_pier_rnd > 0.0 {
        let roll = c.random();
        let weap_crit_ch = match cached_crit_ch {
            Some(v) => v,
            None => get_num(c, &me, "critCh")?,
        };
        if roll < abs_pier_rnd * weap_crit_ch {
            set_prop(c, &bullet, "pier", N(1000.0))?;
        }
    }
    Ok(U)
}

// @as3 ported fe.weapon.Weapon.status | Return the numeric status code for the weapon's current readiness state.
pub(crate) fn weapon_status(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if get_num(c, &me, "hp")? <= 0.0 {
        return Ok(N(5.0));
    }
    if get_bool(c, &me, "jammed")? {
        return Ok(N(2.0));
    }
    let ammo = c.get(me.clone(), "ammo")?;
    if uses_inventory_ammo(c, &me, &ammo)? {
        let hold = get_num(c, &me, "hold")?;
        let rashod = get_num(c, &me, "rashod")?;
        if hold < rashod {
            let items = c.get(c.get(c.get(c.class("World"), "w")?, "invent")?, "items")?;
            let item = c.get(items, &c.text(ammo))?;
            return Ok(N(if get_num(c, &item, "kol")? < rashod {
                4.0
            } else {
                2.0
            }));
        }
    }
    let dmagic = get_num(c, &me, "dmagic")?;
    let owner = c.get(me.clone(), "owner")?;
    let mana = get_num(c, &owner, "mana")?;
    if dmagic > mana && mana < get_num(c, &owner, "maxmana")? * 0.99 {
        return Ok(N(6.0));
    }
    if get_num(c, &me, "t_attack")? > 0.0 {
        return Ok(N(1.0));
    }
    if get_num(c, &me, "t_reload")? > 0.0 {
        return Ok(N(3.0));
    }
    Ok(N(0.0))
}

// @as3 ported fe.weapon.Weapon.avail | Return the availability code based on HP, player level, skill level, and ammo.
pub(crate) fn weapon_avail(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if get_num(c, &me, "hp")? <= 0.0 {
        return Ok(N(-2.0));
    }
    let perslvl = c.get(me.clone(), "perslvl")?;
    let mut cached_pers = None;
    if c.truth(perslvl.clone()) {
        let owner_player = as_instance(c, &c.get(me.clone(), "owner")?, "UnitPlayer");
        let pers = c.get(owner_player, "pers")?;
        if get_num(c, &pers, "level")? < c.num(perslvl) {
            return Ok(N(-1.0));
        }
        cached_pers = Some(pers);
    }
    let pers = match cached_pers {
        Some(pers) => pers,
        None => {
            let owner_player = as_instance(c, &c.get(me.clone(), "owner")?, "UnitPlayer");
            c.get(owner_player, "pers")?
        }
    };
    let lvl = get_num(c, &me, "lvl")?;
    let skill = c.get(me.clone(), "skill")?;
    let level_diff = lvl - c.num(c.call(pers, "getWeapLevel", vec![skill])?);
    if get_bool(c, &c.get(c.class("World"), "w")?, "weaponsLevelsOff")?
        && (level_diff > 2.0 || (get_bool(c, &me, "lvlNoUse")? && level_diff > 0.0))
    {
        return Ok(N(-1.0));
    }
    let ammo = c.get(me.clone(), "ammo")?;
    if uses_inventory_ammo(c, &me, &ammo)? {
        let items = c.get(c.get(c.get(c.class("World"), "w")?, "invent")?, "items")?;
        let item = c.get(items, &c.text(ammo))?;
        if get_num(c, &item, "kol")? < get_num(c, &me, "rashod")? {
            return Ok(N(0.0));
        }
    }
    Ok(N(1.0))
}

// @as3 ported fe.weapon.Weapon.repair | Restore weapon HP by an integer amount capped at maxhp.
pub(crate) fn weapon_repair(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let amount = arg_i32(c, args, 0, 0);
    let old_hp = get_num(c, &me, "hp")?;
    let stored = c.num(c.set(me.clone(), "hp", N(old_hp + f64::from(amount)))?);
    let max_hp = get_num(c, &me, "maxhp")?;
    if stored > max_hp {
        set_prop(c, &me, "hp", N(clamp_max(stored, max_hp)))?;
    }
    Ok(U)
}

// @as3 ported fe.weapon.Weapon.crash | No-op weapon wear hook in the base Weapon class.
pub(crate) fn weapon_crash(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(U)
}

// @as3 ported fe.weapon.Weapon.detonator | Return false because base Weapon has no detonator.
pub(crate) fn weapon_detonator(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(B(false))
}

// @as3 ported fe.weapon.Weapon.animate | Update weapon visual position, prep animation frame, facing, and rotation.
pub(crate) fn weapon_animate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let vis = c.get(me.clone(), "vis")?;
    if !c.truth(vis.clone()) {
        return Ok(U);
    }
    let x = get_num(c, &me, "X")?;
    let t_ret = get_num(c, &me, "t_ret")?;
    let scale_x = get_num(c, &vis, "scaleX")?;
    set_prop(c, &vis, "x", N(compute_recoil_x(x, t_ret, scale_x)))?;
    set_prop(c, &vis, "y", c.get(me.clone(), "Y")?)?;

    let prep_val = c.get(me.clone(), "prep")?;
    if c.truth(prep_val.clone()) && get_num(c, &me, "t_shoot")? <= 0.0 {
        let prep = c.num(prep_val);
        let t_prep_val = c.get(me.clone(), "t_prep")?;
        let t_prep = c.num(t_prep_val.clone());
        if t_prep < prep && t_prep > 1.0 {
            c.call(vis.clone(), "gotoAndStop", vec![t_prep_val])?;
        }
        if t_prep >= prep {
            match c.call(vis.clone(), "gotoAndStop", vec![s("ready")]) {
                Ok(_) | Err(Flow::Error(_)) => {}
                Err(other) => return Err(other),
            }
        }
        if t_prep <= 1.0 && get_num(c, &me, "t_reload")? == 0.0 {
            c.call(vis.clone(), "gotoAndStop", vec![N(1.0)])?;
        }
    }

    if c.equal(c.get(me.clone(), "krep")?, N(0.0)) {
        let cel_x = get_num(c, &c.get(me.clone(), "owner")?, "celX")?;
        if x > cel_x {
            set_prop(c, &vis, "scaleX", N(-1.0))?;
            let rot = get_num(c, &me, "rot")?;
            let rot_up = get_num(c, &me, "rotUp")?;
            set_prop(
                c,
                &vis,
                "rotation",
                N(compute_free_rotation(rot, rot_up, true)),
            )?;
        } else if x < cel_x {
            set_prop(c, &vis, "scaleX", N(1.0))?;
            let rot = get_num(c, &me, "rot")?;
            let rot_up = get_num(c, &me, "rotUp")?;
            set_prop(
                c,
                &vis,
                "rotation",
                N(compute_free_rotation(rot, rot_up, false)),
            )?;
        }
    } else {
        let owner = c.get(me.clone(), "owner")?;
        let owner_storona = c.get(owner, "storona")?;
        let owner_storona_num = c.num(owner_storona.clone());
        set_prop(c, &vis, "scaleX", owner_storona)?;
        let rot = get_num(c, &me, "rot")?;
        let rot_up = get_num(c, &me, "rotUp")?;
        let weap_storona = get_num(c, &me, "storona")?;
        set_prop(
            c,
            &vis,
            "rotation",
            N(compute_attached_rotation(
                rot,
                rot_up,
                owner_storona_num,
                weap_storona,
            )),
        )?;
    }
    Ok(U)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native::test_util::{
        assert_same_prop, assert_same_result, call_legacy, snapshot_props, values_eq,
    };

    fn test_host(c: &Runtime, obj: V, name: &str, args: &[V]) -> Result<V> {
        match name {
            "localToGlobal" => {
                if c.truth(c.get(obj.clone(), "throwLocal")?) {
                    return Err(Flow::Error("localToGlobal failed".into()));
                }
                let pt = args.first().cloned().unwrap_or(U);
                let x = c.num(c.get(pt.clone(), "x")?) + c.num(c.get(obj.clone(), "ox")?);
                let y = c.num(c.get(pt, "y")?) + c.num(c.get(obj, "oy")?);
                c.create("Point", vec![N(x), N(y)])
            }
            "globalToLocal" => {
                if c.truth(c.get(obj.clone(), "throwGlobal")?) {
                    return Err(Flow::Error("globalToLocal failed".into()));
                }
                let pt = args.first().cloned().unwrap_or(U);
                let x = c.num(c.get(pt.clone(), "x")?) - c.num(c.get(obj.clone(), "px")?);
                let y = c.num(c.get(pt, "y")?) - c.num(c.get(obj, "py")?);
                c.create("Point", vec![N(x), N(y)])
            }
            "getWeapLevel" => {
                let skill = c.text(args.first().cloned().unwrap_or(U));
                let val = c.get(obj, &format!("lvl_{skill}"))?;
                Ok(N(c.num(val)))
            }
            _ => Err(Flow::Unbound(format!("{}.{}", c.class_name(obj), name))),
        }
    }

    fn pair_runtimes(seed: u64) -> (Runtime, Runtime) {
        (Runtime::new(seed, test_host), Runtime::new(seed, test_host))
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

    fn assert_same_xml_props(
        cn: &Runtime,
        on: &V,
        cl: &Runtime,
        ol: &V,
        keys: &[&str],
        label: &str,
    ) {
        assert_eq!(
            snapshot_props(cn, on)
                .into_iter()
                .map(|(k, _)| k)
                .collect::<Vec<_>>(),
            snapshot_props(cl, ol)
                .into_iter()
                .map(|(k, _)| k)
                .collect::<Vec<_>>(),
            "{label}: property keys mismatch"
        );
        for &key in keys {
            let a = cn.get(on.clone(), key).unwrap();
            let b = cl.get(ol.clone(), key).unwrap();
            if cn.class_name(a.clone()) == "XMLList" || cl.class_name(b.clone()) == "XMLList" {
                assert_eq!(cn.text(a), cl.text(b), "{label}.{key}: XML text mismatch");
            } else {
                assert!(
                    values_eq(&a, &b),
                    "{label}.{key}: mismatch: native={a:?}, legacy={b:?}"
                );
            }
        }
    }

    fn setup_world_items(c: &Runtime, ammo: &str, kol: f64, weapons_levels_off: bool) {
        let item = c.object(&[("kol", N(kol))]);
        let items = c.object(&[(ammo, item)]);
        let invent = c.object(&[("items", items)]);
        let world_w = c.object(&[
            ("invent", invent),
            ("weaponsLevelsOff", B(weapons_levels_off)),
        ]);
        c.set(c.class("World"), "w", world_w).unwrap();
    }

    #[test]
    fn pure_helpers_match_expected_formulas() {
        assert_close(compute_weapon_massa(250.0), 5.0, "massa positive");
        assert_close(compute_weapon_massa(0.0), 0.0, "massa zero");
        assert_close(compute_weapon_massa(-10.0), 0.0, "massa negative");
        assert_close(compute_weapon_massa(f64::NAN), 0.0, "massa nan");

        assert_close(deg_to_rad(180.0), std::f64::consts::PI, "deg_to_rad 180");
        assert_close(
            deg_to_rad(-90.0),
            -std::f64::consts::FRAC_PI_2,
            "deg_to_rad -90",
        );
        assert_close(deg_to_rad(0.0), 0.0, "deg_to_rad 0");

        let (crit_m, crit_ch) = compute_crit_params(2.5);
        assert_close(crit_m, 1.5, "critM");
        assert_close(crit_ch, 0.25, "critCh");

        assert_close(scale_precision(3.5), 140.0, "scale_precision");

        assert_close(
            compute_weapon_damage(10.0, 1.5, 2.0, 2.0, 1.25, 0.5),
            ((((10.0 + 2.0) * 2.0) * 1.5) * 1.25) * (1.0 - 0.5 * 0.3),
            "weapon damage",
        );
        assert!(compute_weapon_damage(f64::NAN, 1.0, 0.0, 1.0, 1.0, 0.0).is_nan());

        assert_close(
            compute_weapon_precision(40.0, 1.2, 0.5, 3.0, 2.0),
            (((40.0 * 1.2) * (1.0 + (3.0 - 1.0) * 0.5)) * 0.5) * 2.0,
            "weapon precision",
        );

        assert_close(compute_bullet_knockback(2.0, 1.5, 3.0), 9.0, "knockback");
        assert_close(compute_bullet_pier(1.0, 2.0, 3.0), 6.0, "pier");
        assert_close(compute_crit_chance(0.1, 0.2, 0.05), 0.35, "crit chance");

        assert_close(clamp_max(0.5, 1.0), 0.5, "clamp below");
        assert_close(clamp_max(1.0, 1.0), 1.0, "clamp exact");
        assert_close(clamp_max(2.5, 1.0), 1.0, "clamp above");
        assert!(clamp_max(f64::NAN, 1.0).is_nan(), "clamp nan");

        assert_close(compute_recoil_x(100.0, 3.0, -1.0), 106.0, "recoil left");
        assert_close(compute_recoil_x(100.0, 3.0, 1.0), 94.0, "recoil right");

        assert_close(
            compute_free_rotation(std::f64::consts::FRAC_PI_2, 10.0, true),
            280.0,
            "free rot left",
        );
        assert_close(
            compute_free_rotation(std::f64::consts::FRAC_PI_2, 10.0, false),
            80.0,
            "free rot right",
        );
        assert_close(
            compute_attached_rotation(0.0, 15.0, -1.0, 1.0),
            165.0,
            "attached rot mismatch storona",
        );
    }

    #[test]
    fn weapon_err_matches_legacy() {
        for (nazv, owner_nazv, label) in [
            (s("Pistol"), Some(s("Player")), "with owner"),
            (s("Laser"), None, "no owner"),
            (Null, Some(Null), "null names"),
            (U, Some(s("Boss")), "undefined weapon name"),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let on = owner_nazv
                .clone()
                .map_or(Null, |n| cn.object(&[("nazv", n)]));
            let ol = owner_nazv.map_or(Null, |n| cl.object(&[("nazv", n)]));
            let wn = cn.object(&[("nazv", nazv.clone()), ("owner", on)]);
            let wl = cl.object(&[("nazv", nazv), ("owner", ol)]);
            let got = weapon_err(&cn, wn, &[]);
            let exp = call_legacy(&cl, "Weapon", "err", wl, &[]);
            assert_same_result(&got, &exp, label);
        }
    }

    #[test]
    fn weapon_get_vis_param_matches_legacy() {
        let cases = [
            (None, "null xml"),
            (Some("<v/>"), "empty xml"),
            (
                Some(
                    "<v vweap='gun1' tipdec='dec' shell='1' spring='0.5' bulanim='1' phisbul='1' visexpl='exp' shine='sh' vbul='vb' flare='fl'/>",
                ),
                "all attrs",
            ),
            (
                Some("<v vweap='' shell='0' tipdec=''/>"),
                "empty attr values",
            ),
        ];
        let keys = [
            "svisv", "tipDecal", "shell", "spring", "bulAnim", "bulBlend", "visexpl", "shine",
            "visbul", "flare",
        ];
        for (xml_src, label) in cases {
            let (cn, cl) = pair_runtimes(1);
            let wn = cn.object(&[]);
            let wl = cl.object(&[]);
            let xn = xml_src.map_or(Null, |x| cn.xml(x).unwrap());
            let xl = xml_src.map_or(Null, |x| cl.xml(x).unwrap());
            let got = weapon_get_vis_param(&cn, wn.clone(), &[xn]);
            let exp = call_legacy(&cl, "Weapon", "getVisParam", wl.clone(), &[xl]);
            assert_same_result(&got, &exp, label);
            let present: Vec<&str> = keys
                .iter()
                .copied()
                .filter(|k| !matches!(cn.get(wn.clone(), k).unwrap(), U))
                .collect();
            assert_same_xml_props(&cn, &wn, &cl, &wl, &present, label);
        }
    }

    #[test]
    fn weapon_get_snd_param_matches_legacy() {
        let cases = [
            (None, "null xml"),
            (Some("<s/>"), "empty xml"),
            (
                Some(
                    "<s shoot='a' shoot_n='b' reload='c' hit='d' prep='e' t1='f' t2='g' noise='12'/>",
                ),
                "all attrs",
            ),
        ];
        let keys = [
            "sndShoot",
            "sndShoot_n",
            "sndReload",
            "sndHit",
            "sndPrep",
            "snd_t_prep1",
            "snd_t_prep2",
            "noise",
        ];
        for (xml_src, label) in cases {
            let (cn, cl) = pair_runtimes(1);
            let wn = cn.object(&[]);
            let wl = cl.object(&[]);
            let xn = xml_src.map_or(Null, |x| cn.xml(x).unwrap());
            let xl = xml_src.map_or(Null, |x| cl.xml(x).unwrap());
            let got = weapon_get_snd_param(&cn, wn.clone(), &[xn]);
            let exp = call_legacy(&cl, "Weapon", "getSndParam", wl.clone(), &[xl]);
            assert_same_result(&got, &exp, label);
            let present: Vec<&str> = keys
                .iter()
                .copied()
                .filter(|k| !matches!(cn.get(wn.clone(), k).unwrap(), U))
                .collect();
            assert_same_xml_props(&cn, &wn, &cl, &wl, &present, label);
        }
    }

    #[test]
    fn weapon_get_dop_param_matches_legacy() {
        let cases = [
            (None, "null xml"),
            (Some("<d/>"), "empty xml"),
            (
                Some("<d vision='1.5' effect='burn' damage='4' ch='0.2' probiv='0.3'/>"),
                "all attrs",
            ),
        ];
        let keys = ["visionMult", "dopEffect", "dopDamage", "dopCh", "probiv"];
        for (xml_src, label) in cases {
            let (cn, cl) = pair_runtimes(1);
            let wn = cn.object(&[]);
            let wl = cl.object(&[]);
            let xn = xml_src.map_or(Null, |x| cn.xml(x).unwrap());
            let xl = xml_src.map_or(Null, |x| cl.xml(x).unwrap());
            let got = weapon_get_dop_param(&cn, wn.clone(), &[xn]);
            let exp = call_legacy(&cl, "Weapon", "getDopParam", wl.clone(), &[xl]);
            assert_same_result(&got, &exp, label);
            let present: Vec<&str> = keys
                .iter()
                .copied()
                .filter(|k| !matches!(cn.get(wn.clone(), k).unwrap(), U))
                .collect();
            assert_same_xml_props(&cn, &wn, &cl, &wl, &present, label);
        }
    }

    #[test]
    fn weapon_get_phis_param_matches_legacy() {
        let cases = [
            (None, None, "null xml"),
            (Some("<p/>"), None, "empty xml no owner"),
            (
                Some(
                    "<p massa='100' m='2.5' drot='90' drot2='45' recoil='3' speed='500' deviation='1' flame='2' grav='0.5' grav2='0.9' accel='1.1' navod='1' distexpl='1' volna='1'/>",
                ),
                Some(2.0),
                "enemy owner uses grav2",
            ),
            (
                Some("<p massa='-5' grav='0.4' grav2='0.9'/>"),
                Some(1.0),
                "player owner ignores grav2",
            ),
        ];
        let keys = [
            "massa",
            "mass",
            "drot",
            "drot2",
            "recoil",
            "speed",
            "deviation",
            "flame",
            "grav",
            "accel",
            "navod",
            "distExpl",
            "volna",
        ];
        for (xml_src, owner_frac, label) in cases {
            let (cn, cl) = pair_runtimes(1);
            cn.set(cn.class("Unit"), "F_PLAYER", N(1.0)).unwrap();
            cl.set(cl.class("Unit"), "F_PLAYER", N(1.0)).unwrap();
            let on = owner_frac.map_or(Null, |f| cn.object(&[("fraction", N(f))]));
            let ol = owner_frac.map_or(Null, |f| cl.object(&[("fraction", N(f))]));
            let wn = cn.object(&[("owner", on)]);
            let wl = cl.object(&[("owner", ol)]);
            let xn = xml_src.map_or(Null, |x| cn.xml(x).unwrap());
            let xl = xml_src.map_or(Null, |x| cl.xml(x).unwrap());
            let got = weapon_get_phis_param(&cn, wn.clone(), &[xn]);
            let exp = call_legacy(&cl, "Weapon", "getPhisParam", wl.clone(), &[xl]);
            assert_same_result(&got, &exp, label);
            let present: Vec<&str> = keys
                .iter()
                .copied()
                .filter(|k| !matches!(cn.get(wn.clone(), k).unwrap(), U))
                .collect();
            assert_same_xml_props(&cn, &wn, &cl, &wl, &present, label);
        }
    }

    #[test]
    fn weapon_get_char_param_matches_legacy() {
        let cases = [
            (None, 5.0, "null xml"),
            (Some("<c/>"), 6.0, "empty xml rapid 6 auto true"),
            (Some("<c/>"), 6.1, "empty xml rapid 6.1 auto false"),
            (
                Some(
                    "<c maxhp='100' damage='20' damexpl='5' rapid='10' pier='2' crit='3' critdam='0.5' knock='4' tipdam='1' prec='2' antiprec='0.5' destroy='1' kol='3' dkol='1' expl='40' expltip='2' explkol='6' prep='8' auto='0'/>",
                ),
                4.0,
                "all attrs explicit auto 0",
            ),
            (Some("<c rapid='12' auto='1'/>"), 4.0, "explicit auto 1"),
        ];
        let keys = [
            "maxhp",
            "damage",
            "damageExpl",
            "rapid",
            "pier",
            "critM",
            "critCh",
            "critDamPlus",
            "otbros",
            "tipDamage",
            "precision",
            "antiprec",
            "destroy",
            "kol",
            "dkol",
            "explRadius",
            "explTip",
            "explKol",
            "prep",
            "auto",
        ];
        for (xml_src, init_rapid, label) in cases {
            let (cn, cl) = pair_runtimes(1);
            let wn = cn.object(&[("rapid", N(init_rapid))]);
            let wl = cl.object(&[("rapid", N(init_rapid))]);
            let xn = xml_src.map_or(Null, |x| cn.xml(x).unwrap());
            let xl = xml_src.map_or(Null, |x| cl.xml(x).unwrap());
            let got = weapon_get_char_param(&cn, wn.clone(), &[xn]);
            let exp = call_legacy(&cl, "Weapon", "getCharParam", wl.clone(), &[xl]);
            assert_same_result(&got, &exp, label);
            let present: Vec<&str> = keys
                .iter()
                .copied()
                .filter(|k| !matches!(cn.get(wn.clone(), k).unwrap(), U))
                .collect();
            assert_same_xml_props(&cn, &wn, &cl, &wl, &present, label);
        }
    }

    #[test]
    fn weapon_get_ammo_param_matches_legacy() {
        let cases = [
            (None, "null xml"),
            (Some("<a/>"), "empty xml"),
            (
                Some("<a holder='30' rashod='1' reload='40' recharg='5' mana='12' magic='7'/>"),
                "all attrs",
            ),
        ];
        let keys = [
            "holder", "rashod", "reload", "recharg", "dmana", "mana", "dmagic", "magic",
        ];
        for (xml_src, label) in cases {
            let (cn, cl) = pair_runtimes(1);
            let wn = cn.object(&[]);
            let wl = cl.object(&[]);
            let xn = xml_src.map_or(Null, |x| cn.xml(x).unwrap());
            let xl = xml_src.map_or(Null, |x| cl.xml(x).unwrap());
            let got = weapon_get_ammo_param(&cn, wn.clone(), &[xn]);
            let exp = call_legacy(&cl, "Weapon", "getAmmoParam", wl.clone(), &[xl]);
            assert_same_result(&got, &exp, label);
            let present: Vec<&str> = keys
                .iter()
                .copied()
                .filter(|k| !matches!(cn.get(wn.clone(), k).unwrap(), U))
                .collect();
            assert_same_xml_props(&cn, &wn, &cl, &wl, &present, label);
        }
    }

    #[test]
    fn weapon_add_visual2_matches_legacy() {
        for (tip, has_vis, label) in [
            (N(5.0), true, "type 5 with vis"),
            (N(5.0), false, "type 5 without vis"),
            (N(2.0), true, "other type"),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let layer_n = cn.object(&[]);
            let layer_l = cl.object(&[]);
            let vis_objs_n = cn.object(&[("front", layer_n.clone())]);
            let vis_objs_l = cl.object(&[("front", layer_l.clone())]);
            cn.set(
                cn.class("World"),
                "w",
                cn.object(&[("grafon", cn.object(&[("visObjs", vis_objs_n)]))]),
            )
            .unwrap();
            cl.set(
                cl.class("World"),
                "w",
                cl.object(&[("grafon", cl.object(&[("visObjs", vis_objs_l)]))]),
            )
            .unwrap();
            let vis_n = if has_vis {
                cn.object(&[("tag", s("w"))])
            } else {
                Null
            };
            let vis_l = if has_vis {
                cl.object(&[("tag", s("w"))])
            } else {
                Null
            };
            let wn = cn.object(&[
                ("tip", tip.clone()),
                ("vis", vis_n.clone()),
                ("sloy", s("front")),
            ]);
            let wl = cl.object(&[("tip", tip), ("vis", vis_l.clone()), ("sloy", s("front"))]);
            let got = weapon_add_visual2(&cn, wn, &[]);
            let exp = call_legacy(&cl, "Weapon", "addVisual2", wl, &[]);
            assert_same_result(&got, &exp, label);
            let num_n = cn.get(layer_n.clone(), "numChildren").unwrap();
            let num_l = cl.get(layer_l.clone(), "numChildren").unwrap();
            assert!(
                values_eq(&num_n, &num_l),
                "{label}.numChildren: native={num_n:?}, legacy={num_l:?}"
            );
            if has_vis {
                let has_n = cn.call(layer_n, "contains", vec![vis_n]).unwrap();
                let has_l = cl.call(layer_l, "contains", vec![vis_l]).unwrap();
                assert_eq!(has_n, has_l, "{label}.contains");
            }
        }
    }

    #[test]
    fn weapon_attack_pos_matches_legacy() {
        for (t_attack, t_reload, label) in [
            (N(0.0), N(0.0), "ready"),
            (N(-1.0), N(-2.0), "negative ready"),
            (N(1.0), N(0.0), "attacking"),
            (N(0.0), N(1.0), "reloading"),
            (N(f64::NAN), N(0.0), "nan attack"),
            (N(0.0), N(f64::NAN), "nan reload"),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let wn = cn.object(&[
                ("t_attack", t_attack.clone()),
                ("t_reload", t_reload.clone()),
            ]);
            let wl = cl.object(&[("t_attack", t_attack), ("t_reload", t_reload)]);
            let got = weapon_attack_pos(&cn, wn, &[]);
            let exp = call_legacy(&cl, "Weapon", "attackPos", wl, &[]);
            assert_same_result(&got, &exp, label);
        }
    }

    #[test]
    fn weapon_get_bul_xy_matches_legacy() {
        for (mode, label) in [
            ("ok", "transform success"),
            ("no_vis", "missing vis"),
            ("no_emit", "missing emit"),
            ("no_parent", "missing parent"),
            ("throw_local", "localToGlobal error fallback"),
            ("throw_global", "globalToLocal error fallback"),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let make = |c: &Runtime| {
                let emit = if mode == "no_emit" {
                    Null
                } else {
                    c.object(&[("x", N(10.0)), ("y", N(20.0))])
                };
                let parent = if mode == "no_parent" {
                    Null
                } else {
                    c.object(&[
                        ("px", N(5.0)),
                        ("py", N(7.0)),
                        ("throwGlobal", B(mode == "throw_global")),
                    ])
                };
                let vis = if mode == "no_vis" {
                    Null
                } else {
                    c.object(&[
                        ("emit", emit),
                        ("parent", parent),
                        ("ox", N(100.0)),
                        ("oy", N(200.0)),
                        ("throwLocal", B(mode == "throw_local")),
                    ])
                };
                c.object(&[("vis", vis), ("X", N(33.0)), ("Y", N(44.0))])
            };
            let wn = make(&cn);
            let wl = make(&cl);
            let got = weapon_get_bul_xy(&cn, wn.clone(), &[]);
            let exp = call_legacy(&cl, "Weapon", "getBulXY", wl.clone(), &[]);
            assert_same_result(&got, &exp, label);
            assert_same_prop(&cn, &wn, &cl, &wl, "bulX", label);
            assert_same_prop(&cn, &wn, &cl, &wl, "bulY", label);
        }
    }

    #[test]
    fn weapon_result_damage_matches_legacy() {
        for (args, breaking, label) in [
            (vec![N(10.0)], 0.0, "default mult"),
            (vec![N(10.0), N(1.5)], 0.5, "explicit mult and wear"),
            (vec![], 0.0, "missing base damage"),
            (vec![N(f64::NAN), N(2.0)], 0.2, "nan base damage"),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let wn = cn.object(&[
                ("damAdd", N(3.0)),
                ("damMult", N(2.0)),
                ("skillPlusDam", N(1.25)),
                ("breaking", N(breaking)),
            ]);
            let wl = cl.object(&[
                ("damAdd", N(3.0)),
                ("damMult", N(2.0)),
                ("skillPlusDam", N(1.25)),
                ("breaking", N(breaking)),
            ]);
            let got = weapon_result_damage(&cn, wn, &args);
            let exp = call_legacy(&cl, "Weapon", "resultDamage", wl, &args);
            assert_same_result(&got, &exp, label);
        }
    }

    #[test]
    fn weapon_result_prec_matches_legacy() {
        for (args, label) in [
            (vec![], "default args"),
            (vec![N(0.5)], "single arg"),
            (vec![N(0.8), N(3.0)], "both args"),
            (vec![N(f64::NAN), N(2.0)], "nan mult"),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let wn = cn.object(&[
                ("precision", N(50.0)),
                ("precMult", N(1.2)),
                ("owner", cn.object(&[("precMultCont", N(0.75))])),
            ]);
            let wl = cl.object(&[
                ("precision", N(50.0)),
                ("precMult", N(1.2)),
                ("owner", cl.object(&[("precMultCont", N(0.75))])),
            ]);
            let got = weapon_result_prec(&cn, wn, &args);
            let exp = call_legacy(&cl, "Weapon", "resultPrec", wl, &args);
            assert_same_result(&got, &exp, label);
        }
    }

    #[test]
    fn weapon_result_rapid_matches_legacy() {
        for (args, label) in [
            (vec![], "missing"),
            (vec![N(12.0)], "numeric"),
            (vec![s("7.5"), N(2.0)], "string with unused arg"),
            (vec![Null], "null"),
            (vec![N(f64::NAN)], "nan"),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let wn = cn.object(&[]);
            let wl = cl.object(&[]);
            let got = weapon_result_rapid(&cn, wn, &args);
            let exp = call_legacy(&cl, "Weapon", "resultRapid", wl, &args);
            assert_same_result(&got, &exp, label);
        }
    }

    #[test]
    fn weapon_set_bullet_matches_legacy() {
        for (ammo_mod, probiv, has_owner, abs_pier_rnd, label) in [
            (N(-1.0), 0.4, false, 0.0, "basic no owner"),
            (N(3.0), 0.9, true, 0.0, "ammoMod override and probiv clamp"),
            (
                N(8.0),
                0.2,
                true,
                10.0,
                "ammoMod 8 resets otbros/destroy and absPier",
            ),
            (N(8.0), f64::NAN, false, 5.0, "no owner absPier nan probiv"),
        ] {
            let (cn, cl) = pair_runtimes(42);
            let make = |c: &Runtime| {
                let owner = if has_owner {
                    c.object(&[
                        ("critCh", N(0.2)),
                        ("critInvis", N(0.1)),
                        ("critDamMult", N(1.5)),
                    ])
                } else {
                    Null
                };
                c.object(&[
                    ("tipDamage", N(1.0)),
                    ("tipDecal", s("hole")),
                    ("otbros", N(2.0)),
                    ("otbrosMult", N(1.5)),
                    ("ammoOtbros", N(2.0)),
                    ("pier", N(1.0)),
                    ("pierAdd", N(0.5)),
                    ("ammoPier", N(1.0)),
                    ("ammoArmor", N(0.8)),
                    ("destroy", N(5.0)),
                    ("precision", N(40.0)),
                    ("ammoPrec", N(1.2)),
                    ("explTip", N(2.0)),
                    ("explRadius", N(50.0)),
                    ("explRadMult", N(1.1)),
                    ("explKol", N(4.0)),
                    ("spring", N(0.3)),
                    ("flare", s("fl")),
                    ("probiv", N(probiv)),
                    ("ammoProbiv", N(0.5)),
                    ("ammoMod", ammo_mod.clone()),
                    ("owner", owner),
                    ("critCh", N(0.15)),
                    ("critchAdd", N(0.05)),
                    ("critDamPlus", N(0.4)),
                    ("critM", N(1.0)),
                    ("absPierRnd", N(abs_pier_rnd)),
                ])
            };
            let wn = make(&cn);
            let wl = make(&cl);
            let bn = cn.object(&[]);
            let bl = cl.object(&[]);
            let got = weapon_set_bullet(&cn, wn, std::slice::from_ref(&bn));
            let exp = call_legacy(&cl, "Weapon", "setBullet", wl, std::slice::from_ref(&bl));
            assert_same_result(&got, &exp, label);
            assert_eq!(
                snapshot_props(&cn, &bn),
                snapshot_props(&cl, &bl),
                "{label}"
            );
            assert_eq!(cn.seed.get(), cl.seed.get(), "{label}: rng seed mismatch");
        }
    }

    #[test]
    fn weapon_status_matches_legacy() {
        let cases = [
            (
                0.0, false, "9mm", 10.0, 5.0, 1.0, 0.0, 0.0, 100.0, 0.0, 0.0, "broken",
            ),
            (
                10.0, true, "9mm", 10.0, 5.0, 1.0, 0.0, 0.0, 100.0, 0.0, 0.0, "jammed",
            ),
            (
                10.0, false, "9mm", 10.0, 0.0, 1.0, 0.0, 0.0, 100.0, 0.0, 0.0, "no ammo",
            ),
            (
                10.0,
                false,
                "9mm",
                10.0,
                0.0,
                1.0,
                5.0,
                0.0,
                100.0,
                0.0,
                0.0,
                "needs reload",
            ),
            (
                10.0, false, "recharg", 10.0, 0.0, 1.0, 0.0, 50.0, 100.0, 0.0, 0.0, "low mana",
            ),
            (
                10.0,
                false,
                "not",
                0.0,
                0.0,
                1.0,
                0.0,
                50.0,
                100.0,
                2.0,
                0.0,
                "attacking",
            ),
            (
                10.0,
                false,
                "not",
                0.0,
                0.0,
                1.0,
                0.0,
                50.0,
                100.0,
                0.0,
                3.0,
                "reloading",
            ),
            (
                10.0, false, "not", 0.0, 0.0, 1.0, 0.0, 10.0, 100.0, 0.0, 0.0, "ready",
            ),
        ];
        for (
            hp,
            jammed,
            ammo,
            holder,
            hold,
            rashod,
            kol,
            dmagic,
            mana,
            t_attack,
            t_reload,
            label,
        ) in cases
        {
            let (cn, cl) = pair_runtimes(1);
            setup_world_items(&cn, "9mm", kol, false);
            setup_world_items(&cl, "9mm", kol, false);
            let make = |c: &Runtime| {
                c.object(&[
                    ("hp", N(hp)),
                    ("jammed", B(jammed)),
                    ("ammo", s(ammo)),
                    ("holder", N(holder)),
                    ("hold", N(hold)),
                    ("rashod", N(rashod)),
                    ("dmagic", N(dmagic)),
                    (
                        "owner",
                        c.object(&[("mana", N(mana)), ("maxmana", N(100.0))]),
                    ),
                    ("t_attack", N(t_attack)),
                    ("t_reload", N(t_reload)),
                ])
            };
            let wn = make(&cn);
            let wl = make(&cl);
            let got = weapon_status(&cn, wn, &[]);
            let exp = call_legacy(&cl, "Weapon", "status", wl, &[]);
            assert_same_result(&got, &exp, label);
        }
        // Low mana branch where mana < maxmana * 0.99.
        let (cn, cl) = pair_runtimes(1);
        let make = |c: &Runtime| {
            c.object(&[
                ("hp", N(10.0)),
                ("jammed", B(false)),
                ("ammo", s("not")),
                ("holder", N(0.0)),
                ("dmagic", N(50.0)),
                (
                    "owner",
                    c.object(&[("mana", N(40.0)), ("maxmana", N(100.0))]),
                ),
                ("t_attack", N(0.0)),
                ("t_reload", N(0.0)),
            ])
        };
        let got = weapon_status(&cn, make(&cn), &[]);
        let exp = call_legacy(&cl, "Weapon", "status", make(&cl), &[]);
        assert_same_result(&got, &exp, "insufficient mana");
    }

    #[test]
    fn weapon_avail_matches_legacy() {
        let cases = [
            (
                0.0, 0.0, 5.0, 1.0, 1.0, false, false, "not", 0.0, 0.0, "broken",
            ),
            (
                10.0,
                10.0,
                5.0,
                1.0,
                1.0,
                false,
                false,
                "not",
                0.0,
                0.0,
                "pers level too low",
            ),
            (
                10.0,
                5.0,
                5.0,
                5.0,
                2.0,
                true,
                false,
                "not",
                0.0,
                0.0,
                "skill diff > 2",
            ),
            (
                10.0,
                0.0,
                5.0,
                3.0,
                2.0,
                true,
                true,
                "not",
                0.0,
                0.0,
                "lvlNoUse diff > 0",
            ),
            (
                10.0,
                0.0,
                5.0,
                3.0,
                2.0,
                false,
                true,
                "not",
                0.0,
                0.0,
                "levels off false",
            ),
            (
                10.0,
                0.0,
                5.0,
                1.0,
                2.0,
                true,
                false,
                "9mm",
                10.0,
                0.0,
                "no inventory ammo",
            ),
            (
                10.0,
                0.0,
                5.0,
                1.0,
                2.0,
                true,
                false,
                "9mm",
                10.0,
                5.0,
                "available",
            ),
        ];
        for (
            hp,
            perslvl,
            p_lvl,
            w_lvl,
            skill_lvl,
            enforced,
            lvl_no_use,
            ammo,
            holder,
            kol,
            label,
        ) in cases
        {
            let (cn, cl) = pair_runtimes(1);
            setup_world_items(&cn, "9mm", kol, enforced);
            setup_world_items(&cl, "9mm", kol, enforced);
            let make = |c: &Runtime| {
                let pers = c.object(&[("level", N(p_lvl)), ("lvl_pistol", N(skill_lvl))]);
                let owner = c.instance("UnitPlayer");
                c.set(owner.clone(), "pers", pers).unwrap();
                c.object(&[
                    ("hp", N(hp)),
                    ("perslvl", N(perslvl)),
                    ("owner", owner),
                    ("lvl", N(w_lvl)),
                    ("skill", s("pistol")),
                    ("lvlNoUse", B(lvl_no_use)),
                    ("ammo", s(ammo)),
                    ("holder", N(holder)),
                    ("rashod", N(1.0)),
                ])
            };
            let wn = make(&cn);
            let wl = make(&cl);
            let got = weapon_avail(&cn, wn, &[]);
            let exp = call_legacy(&cl, "Weapon", "avail", wl, &[]);
            assert_same_result(&got, &exp, label);
        }
    }

    #[test]
    fn weapon_repair_matches_legacy() {
        for (hp, maxhp, args, label) in [
            (50.0, 100.0, vec![N(20.0)], "partial repair"),
            (90.0, 100.0, vec![N(25.0)], "clamped to maxhp"),
            (50.0, 100.0, vec![N(-10.0)], "negative repair"),
            (50.0, 100.0, vec![], "missing arg"),
            (50.0, f64::NAN, vec![N(10.0)], "nan maxhp"),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let wn = cn.object(&[("hp", N(hp)), ("maxhp", N(maxhp))]);
            let wl = cl.object(&[("hp", N(hp)), ("maxhp", N(maxhp))]);
            let got = weapon_repair(&cn, wn.clone(), &args);
            let exp = call_legacy(&cl, "Weapon", "repair", wl.clone(), &args);
            assert_same_result(&got, &exp, label);
            assert_same_prop(&cn, &wn, &cl, &wl, "hp", label);
        }
    }

    #[test]
    fn weapon_crash_and_detonator_match_legacy() {
        let (cn, cl) = pair_runtimes(1);
        let wn = cn.object(&[]);
        let wl = cl.object(&[]);
        assert_same_result(
            &weapon_crash(&cn, wn.clone(), &[N(3.0)]),
            &call_legacy(&cl, "Weapon", "crash", wl.clone(), &[N(3.0)]),
            "crash",
        );
        assert_same_result(
            &weapon_detonator(&cn, wn, &[]),
            &call_legacy(&cl, "Weapon", "detonator", wl, &[]),
            "detonator",
        );
    }

    #[test]
    fn weapon_animate_matches_legacy() {
        let cases = [
            (false, 0.0, 0.0, 0.0, 0.0, 0.0, 50.0, 100.0, "no vis"),
            (
                true,
                5.0,
                0.0,
                3.0,
                0.0,
                0.0,
                150.0,
                100.0,
                "free left prep mid",
            ),
            (
                true,
                5.0,
                0.0,
                5.0,
                0.0,
                0.0,
                50.0,
                100.0,
                "free right ready",
            ),
            (
                true,
                5.0,
                0.0,
                1.0,
                0.0,
                0.0,
                100.0,
                100.0,
                "free equal x prep 1",
            ),
            (
                true,
                0.0,
                0.0,
                0.0,
                0.0,
                1.0,
                50.0,
                100.0,
                "attached krep 1",
            ),
        ];
        for (has_vis, prep, t_shoot, t_prep, t_reload, krep, x, cel_x, label) in cases {
            let (cn, cl) = pair_runtimes(1);
            let make = |c: &Runtime| {
                let vis = if has_vis {
                    c.object(&[("scaleX", N(1.0))])
                } else {
                    Null
                };
                let owner = c.object(&[("celX", N(cel_x)), ("storona", N(-1.0))]);
                (
                    vis.clone(),
                    c.object(&[
                        ("vis", vis),
                        ("X", N(x)),
                        ("Y", N(20.0)),
                        ("t_ret", N(3.0)),
                        ("prep", N(prep)),
                        ("t_shoot", N(t_shoot)),
                        ("t_prep", N(t_prep)),
                        ("t_reload", N(t_reload)),
                        ("krep", N(krep)),
                        ("owner", owner),
                        ("rot", N(std::f64::consts::FRAC_PI_4)),
                        ("rotUp", N(12.0)),
                        ("storona", N(1.0)),
                    ]),
                )
            };
            let (vn, wn) = make(&cn);
            let (vl, wl) = make(&cl);
            let got = weapon_animate(&cn, wn, &[]);
            let exp = call_legacy(&cl, "Weapon", "animate", wl, &[]);
            assert_same_result(&got, &exp, label);
            if has_vis {
                assert_eq!(
                    snapshot_props(&cn, &vn),
                    snapshot_props(&cl, &vl),
                    "{label}"
                );
            }
        }
    }
}
