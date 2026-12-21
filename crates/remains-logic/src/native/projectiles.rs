//! Rewritten projectile and melee/magic/throw weapon methods (migrated from `generated::block_12`).

use crate::native::{arg, arg_num, get_bool, get_num, is_instance, is_nullish, set_prop};
use crate::{Result, Runtime, V, V::*};

#[inline]
fn accuracy_falloff(precision: f64, antiprec: f64, dist: f64) -> f64 {
    if antiprec > 0.0 && dist < antiprec {
        (dist / antiprec) * 0.75 + 0.25
    } else {
        precision / dist
    }
}

/// Compute bullet accuracy from precision, anti-precision range, and travel distance.
#[cfg(test)]
#[inline]
pub(crate) fn compute_bullet_accuracy(precision: f64, antiprec: f64, dist: f64) -> f64 {
    if precision == 0.0 {
        1.0
    } else {
        accuracy_falloff(precision, antiprec, dist)
    }
}

/// Compute club damage with flat bonus, damage multipliers, skill bonus, and wear penalty.
#[inline]
pub(crate) fn compute_club_damage(
    base_damage: f64,
    mult: f64,
    dam_add: f64,
    dam_mult: f64,
    skill_plus_dam: f64,
    breaking: f64,
) -> f64 {
    ((((base_damage + dam_add) * dam_mult) * mult) * skill_plus_dam) * (1.0 - breaking * 0.6)
}

/// Compute club attack interval adjusted by skill configuration and optional owner multipliers.
#[inline]
pub(crate) fn compute_club_rapid(
    base_rapid: f64,
    mtip: f64,
    skill_conf: f64,
    rapid_mult: f64,
    owner_rapid_mult_cont: f64,
) -> f64 {
    let adjusted = base_rapid / skill_conf;
    if mtip == 2.0 {
        adjusted
    } else {
        (adjusted * rapid_mult) / owner_rapid_mult_cont
    }
}

/// Decay a weapon shake offset using a random sample in `[0.0, 1.0)`, snapping values in `(-1, 1)` to `0`.
#[cfg(test)]
#[inline]
pub(crate) fn decay_quake(value: f64, rand01: f64) -> f64 {
    let next = value * (rand01 * 0.3 + 0.5);
    if next < 1.0 && next > -1.0 { 0.0 } else { next }
}

/// Convert radians to degrees and add a club bloom rotation offset.
#[inline]
pub(crate) fn club_free_rotation(rot_rad: f64, bloom_offset_deg: f64) -> f64 {
    (rot_rad * 180.0) / std::f64::consts::PI + bloom_offset_deg
}

/// Compute attached club rotation from owner facing direction and weapon angle.
#[inline]
pub(crate) fn club_attached_rotation(storona: f64, weapon_r: f64) -> f64 {
    (90.0 * storona - 90.0) + weapon_r * storona
}

/// Compute magic damage with flat bonus and multipliers.
#[inline]
pub(crate) fn compute_magic_damage(
    base_damage: f64,
    mult: f64,
    dam_add: f64,
    dam_mult: f64,
) -> f64 {
    ((base_damage + dam_add) * dam_mult) * mult
}

/// Compute magic precision from base precision, weapon multiplier, and caller multiplier.
#[inline]
pub(crate) fn compute_magic_precision(precision: f64, prec_mult: f64, mult: f64) -> f64 {
    (precision * prec_mult) * mult
}

/// Compute throw launch velocity capped by weapon speed, propagating `NaN` like AS3 `Math.min`.
#[inline]
pub(crate) fn compute_throw_velocity(speed: f64, dx: f64, dy: f64, scale: f64) -> f64 {
    let max_vel = speed * scale;
    let aim_vel = ((dx * dx + dy * dy).sqrt() / 10.0) * scale - (dy / 10.0) * scale;
    if max_vel.is_nan() || aim_vel.is_nan() {
        f64::NAN
    } else {
        max_vel.min(aim_vel)
    }
}

/// Compute throw angular velocity from horizontal offset and throw velocity.
#[inline]
pub(crate) fn compute_throw_rotation(dx: f64, vel: f64) -> f64 {
    (-dx / (vel + 0.0001)) / 100.0
}

#[inline]
fn decay_quake_prop(c: &Runtime, me: &V, key: &str) -> Result<f64> {
    let raw = c.get(me.clone(), key)?;
    let val = c.num(raw.clone());
    if !is_nullish(&raw) && val == 0.0 {
        return Ok(val);
    }
    let decayed = val * (c.random() * 0.3 + 0.5);
    let stored = c.num(c.set(me.clone(), key, N(decayed))?);
    if stored < 1.0 && stored > -1.0 {
        set_prop(c, me, key, N(0.0))?;
        Ok(0.0)
    } else {
        Ok(stored)
    }
}

#[inline]
fn reset_melee_cooldown(c: &Runtime, me: &V) -> Result<V> {
    if get_num(c, me, "t_attack")? <= 0.0 {
        let rapid = c.get(me.clone(), "rapid")?;
        set_prop(c, me, "t_attack", rapid)?;
    }
    Ok(B(true))
}

// @as3 ported fe.weapon.Bullet.accuracy | Compute bullet accuracy from precision, antiprec, and distance.
pub(crate) fn bullet_accuracy(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let precision_val = c.get(me.clone(), "precision")?;
    let precision = c.num(precision_val.clone());
    if !is_nullish(&precision_val) && precision == 0.0 {
        return Ok(N(1.0));
    }
    let antiprec = get_num(c, &me, "antiprec")?;
    let dist = get_num(c, &me, "dist")?;
    Ok(N(accuracy_falloff(precision, antiprec, dist)))
}

// @as3 ported fe.weapon.Bullet.udar | Record a hit target if not already tracked in parr.
pub(crate) fn bullet_udar(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let target = arg(args, 0);
    let parr = c.get(me.clone(), "parr")?;
    if is_nullish(&parr) {
        // Preserve `new Array(target)` semantics (a single numeric arg sets array length).
        set_prop(c, &me, "parr", c.create("Array", vec![target])?)?;
        return Ok(B(true));
    }
    for entry in c.items(parr.clone(), true)? {
        if c.equal(entry, target.clone()) {
            return Ok(B(false));
        }
    }
    c.call(parr, "push", vec![target])?;
    Ok(B(true))
}

// @as3 ported fe.weapon.SmartBullet.setCel | Assign homing target unit and maneuverability.
pub(crate) fn smart_bullet_set_cel(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let target = arg(args, 0);
    let maneuver = arg_num(c, args, 1, 3.0);
    set_prop(c, &me, "cel", target)?;
    set_prop(c, &me, "manevr", N(maneuver))?;
    Ok(U)
}

// @as3 ported fe.weapon.WClub.resultDamage | Compute final melee club damage with bonuses and wear.
pub(crate) fn wclub_result_damage(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let base_damage = arg_num(c, args, 0, f64::NAN);
    let mult = arg_num(c, args, 1, 1.0);
    let dam_add = get_num(c, &me, "damAdd")?;
    let dam_mult = get_num(c, &me, "damMult")?;
    let skill_plus_dam = get_num(c, &me, "skillPlusDam")?;
    let breaking = get_num(c, &me, "breaking")?;
    Ok(N(compute_club_damage(
        base_damage,
        mult,
        dam_add,
        dam_mult,
        skill_plus_dam,
        breaking,
    )))
}

// @as3 ported fe.weapon.WClub.resultRapid | Compute club attack interval adjusted by skill and multipliers.
pub(crate) fn wclub_result_rapid(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let base_rapid = arg_num(c, args, 0, f64::NAN);
    let mtip = get_num(c, &me, "mtip")?;
    let skill_conf = get_num(c, &me, "skillConf")?;
    if mtip == 2.0 {
        return Ok(N(compute_club_rapid(
            base_rapid, mtip, skill_conf, 1.0, 1.0,
        )));
    }
    let rapid_mult = get_num(c, &me, "rapidMult")?;
    let owner = c.get(me, "owner")?;
    let owner_rapid_mult_cont = get_num(c, &owner, "rapidMultCont")?;
    Ok(N(compute_club_rapid(
        base_rapid,
        mtip,
        skill_conf,
        rapid_mult,
        owner_rapid_mult_cont,
    )))
}

// @as3 ported fe.weapon.WClub.animate | Decay club shake offsets and sync visual and slash transforms.
pub(crate) fn wclub_animate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let quake_x = decay_quake_prop(c, &me, "quakeX")?;
    let quake_y = decay_quake_prop(c, &me, "quakeY")?;

    let vis = c.get(me.clone(), "vis")?;
    let y_base = get_num(c, &me, "Y")?;
    let pl_y = get_num(c, &me, "plY")?;
    let vis_y = c.set(vis.clone(), "y", N((y_base + pl_y) + quake_y))?;

    let krep_val = c.get(me.clone(), "krep")?;
    if !is_nullish(&krep_val) && c.num(krep_val) == 0.0 {
        let x_base = get_num(c, &me, "X")?;
        let pl_x = get_num(c, &me, "plX")?;
        let storona = c.get(me.clone(), "storona")?;
        let rot = get_num(c, &me, "rot")?;
        let bloom_r = get_num(c, &me, "blumR")?;
        let length = get_num(c, &me, "dlina")?;

        let vis_x = c.set(vis.clone(), "x", N((x_base + pl_x) + quake_x))?;
        set_prop(c, &vis, "scaleY", storona.clone())?;
        let vis_rot = c.set(vis, "rotation", N(club_free_rotation(rot, bloom_r)))?;

        let visvzz = c.get(me, "visvzz")?;
        set_prop(c, &visvzz, "x", vis_x)?;
        set_prop(c, &visvzz, "y", vis_y)?;
        set_prop(c, &visvzz, "rotation", vis_rot)?;
        set_prop(c, &visvzz, "scaleY", N((length / 100.0) * c.num(storona)))?;
    } else {
        let x_base = c.get(me.clone(), "X")?;
        set_prop(c, &vis, "x", x_base)?;

        let owner = c.get(me, "owner")?;
        let owner_storona = c.get(owner.clone(), "storona")?;
        let owner_weapon_r = get_num(c, &owner, "weaponR")?;
        let rotation = club_attached_rotation(c.num(owner_storona.clone()), owner_weapon_r);
        set_prop(c, &vis, "scaleY", owner_storona)?;
        set_prop(c, &vis, "rotation", N(rotation))?;
    }
    Ok(U)
}

// @as3 ported fe.weapon.WKick.attack | Start kick attack cooldown when ready.
pub(crate) fn wkick_attack(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    reset_melee_cooldown(c, &me)
}

// @as3 ported fe.weapon.WKick.animate | No-op animation hook for kick weapon.
pub(crate) fn wkick_animate(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(U)
}

// @as3 ported fe.weapon.WMagic.resultDamage | Compute final magic damage with flat bonus and multipliers.
pub(crate) fn wmagic_result_damage(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let base_damage = arg_num(c, args, 0, f64::NAN);
    let mult = arg_num(c, args, 1, 1.0);
    let dam_add = get_num(c, &me, "damAdd")?;
    let dam_mult = get_num(c, &me, "damMult")?;
    Ok(N(compute_magic_damage(
        base_damage,
        mult,
        dam_add,
        dam_mult,
    )))
}

// @as3 ported fe.weapon.WMagic.resultPrec | Compute final magic precision with weapon and caller multipliers.
pub(crate) fn wmagic_result_prec(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let mult = arg_num(c, args, 0, 1.0);
    let precision = get_num(c, &me, "precision")?;
    let prec_mult = get_num(c, &me, "precMult")?;
    Ok(N(compute_magic_precision(precision, prec_mult, mult)))
}

// @as3 ported fe.weapon.WMagic.animate | Sync magic weapon visual position and preparation frame.
pub(crate) fn wmagic_animate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let vis = c.get(me.clone(), "vis")?;
    if !c.truth(vis.clone()) {
        return Ok(U);
    }
    let x = c.get(me.clone(), "X")?;
    let y = c.get(me.clone(), "Y")?;
    set_prop(c, &vis, "x", x)?;
    set_prop(c, &vis, "y", y)?;
    if get_bool(c, &me, "prep")? {
        let t_prep = c.get(me, "t_prep")?;
        let frame = if c.num(t_prep.clone()) > 1.0 {
            t_prep
        } else {
            N(1.0)
        };
        c.call(vis, "gotoAndStop", vec![frame])?;
    }
    Ok(U)
}

// @as3 ported fe.weapon.WPaint.animate | Sync paint weapon visual position and facing scale.
pub(crate) fn wpaint_animate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let vis = c.get(me.clone(), "vis")?;
    if c.truth(vis.clone()) {
        let y = c.get(me.clone(), "Y")?;
        set_prop(c, &vis, "y", y)?;
        let x = c.get(me.clone(), "X")?;
        set_prop(c, &vis, "x", x)?;
        let storona = c.get(me, "storona")?;
        set_prop(c, &vis, "scaleX", storona)?;
    }
    Ok(U)
}

// @as3 ported fe.weapon.WPunch.attack | Start punch attack cooldown when ready.
pub(crate) fn wpunch_attack(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    reset_melee_cooldown(c, &me)
}

// @as3 ported fe.weapon.WPunch.animate | No-op animation hook for punch weapon.
pub(crate) fn wpunch_animate(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(U)
}

// @as3 ported fe.weapon.WThrow.getVel | Compute throw launch velocity capped by weapon speed.
pub(crate) fn wthrow_get_vel(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let dx = arg_num(c, args, 0, f64::NAN);
    let dy = arg_num(c, args, 1, f64::NAN);
    let scale = arg_num(c, args, 2, f64::NAN);
    let speed = get_num(c, &me, "speed")?;
    Ok(N(compute_throw_velocity(speed, dx, dy, scale)))
}

// @as3 ported fe.weapon.WThrow.getRot | Compute throw angular velocity from horizontal offset and velocity.
pub(crate) fn wthrow_get_rot(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let dx = arg_num(c, args, 0, f64::NAN);
    let vel = arg_num(c, args, 2, f64::NAN);
    Ok(N(compute_throw_rotation(dx, vel)))
}

// @as3 ported fe.weapon.WThrow.reloadWeapon | No-op reload hook for thrown weapons.
pub(crate) fn wthrow_reload_weapon(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(U)
}

// @as3 ported fe.weapon.WThrow.getAmmo | Consume thrown weapon ammo from player inventory or local count.
pub(crate) fn wthrow_get_ammo(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let owner = c.get(me.clone(), "owner")?;
    if get_bool(c, &owner, "player")? {
        let ammo = c.get(me, "ammo")?;
        let player = crate::native::as_instance(c, &owner, "UnitPlayer");
        let consumed = c.call(player, "getInvAmmo", vec![ammo, N(1.0), N(1.0), B(true)])?;
        return Ok(B(c.num(consumed) > 0.0));
    }
    let kol_ammo = get_num(c, &me, "kolAmmo")?;
    if kol_ammo <= 0.0 {
        return Ok(B(false));
    }
    set_prop(c, &me, "kolAmmo", N(kol_ammo - 1.0))?;
    Ok(B(true))
}

// @as3 ported fe.weapon.WThrow.detonator | Activate all radio-linked mines in the current location matching id.
pub(crate) fn wthrow_detonator(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if !get_bool(c, &me, "radio")? {
        return Ok(B(false));
    }
    let loc = c.get(me.clone(), "loc")?;
    let units = c.get(loc, "units")?;
    let my_id = c.get(me, "id")?;
    for unit in c.items(units, true)? {
        if is_instance(c, &unit, "Mine") && c.equal(c.get(unit.clone(), "id")?, my_id.clone()) {
            c.call(unit, "activate", vec![])?;
        }
    }
    Ok(B(true))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Flow;
    use crate::native::test_util::{
        assert_same_prop, assert_same_result, call_legacy, snapshot_props,
    };

    fn test_host(c: &Runtime, obj: V, name: &str, _args: &[V]) -> Result<V> {
        if c.class_name(obj.clone()) == "Mine" && name == "activate" {
            let count = c.num(c.get(obj.clone(), "activations")?) + 1.0;
            c.set(obj, "activations", N(count))?;
            return Ok(U);
        }
        Err(Flow::Unbound(format!("{}.{}", c.class_name(obj), name)))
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

    #[test]
    fn pure_helpers_match_expected_formulas() {
        assert_close(
            compute_bullet_accuracy(0.0, 10.0, 5.0),
            1.0,
            "zero precision",
        );
        assert_close(
            compute_bullet_accuracy(50.0, 100.0, 0.0),
            0.25,
            "antiprec dist 0",
        );
        assert_close(
            compute_bullet_accuracy(50.0, 100.0, 50.0),
            0.625,
            "antiprec mid",
        );
        assert_close(
            compute_bullet_accuracy(50.0, 100.0, 100.0),
            0.5,
            "at antiprec boundary",
        );
        assert_close(compute_bullet_accuracy(50.0, 0.0, 25.0), 2.0, "no antiprec");
        assert!(compute_bullet_accuracy(f64::NAN, 0.0, 10.0).is_nan());

        assert_close(
            compute_club_damage(10.0, 1.5, 2.0, 2.0, 1.2, 0.5),
            ((((10.0 + 2.0) * 2.0) * 1.5) * 1.2) * (1.0 - 0.5 * 0.6),
            "club damage",
        );
        assert_close(
            compute_club_rapid(10.0, 2.0, 2.0, 3.0, 4.0),
            5.0,
            "club rapid mtip 2",
        );
        assert_close(
            compute_club_rapid(10.0, 1.0, 2.0, 3.0, 4.0),
            3.75,
            "club rapid normal",
        );

        assert_close(decay_quake(10.0, 0.0), 5.0, "decay min");
        assert_close(decay_quake(10.0, 1.0), 8.0, "decay max");
        assert_close(decay_quake(1.2, 0.0), 0.0, "decay snap positive");
        assert_close(decay_quake(-1.2, 0.0), 0.0, "decay snap negative");
        assert_close(decay_quake(2.0, 0.0), 1.0, "decay exact threshold 1.0");
        assert_close(decay_quake(-2.0, 0.0), -1.0, "decay exact threshold -1.0");

        assert_close(
            club_free_rotation(std::f64::consts::FRAC_PI_2, 15.0),
            105.0,
            "club free rot",
        );
        assert_close(
            club_attached_rotation(1.0, 25.0),
            25.0,
            "club attached right",
        );
        assert_close(
            club_attached_rotation(-1.0, 25.0),
            -205.0,
            "club attached left",
        );

        assert_close(
            compute_magic_damage(8.0, 1.25, 2.0, 1.5),
            ((8.0 + 2.0) * 1.5) * 1.25,
            "magic damage",
        );
        assert_close(
            compute_magic_precision(40.0, 1.5, 0.5),
            30.0,
            "magic precision",
        );

        assert_close(
            compute_throw_velocity(100.0, 30.0, 40.0, 2.0),
            2.0,
            "throw vel uncapped",
        );
        assert_close(
            compute_throw_velocity(1.0, 300.0, 400.0, 2.0),
            2.0,
            "throw vel capped",
        );
        assert!(
            compute_throw_velocity(10.0, f64::NAN, 4.0, 1.0).is_nan(),
            "throw vel nan dx"
        );
        assert!(
            compute_throw_velocity(f64::NAN, 3.0, 4.0, 1.0).is_nan(),
            "throw vel nan speed"
        );

        assert_close(
            compute_throw_rotation(100.0, 9.9999),
            -0.1,
            "throw rot normal",
        );
        assert_close(compute_throw_rotation(0.0, 0.0), 0.0, "throw rot zero");
    }

    #[test]
    fn bullet_accuracy_matches_legacy() {
        let cases: &[(V, V, V, &str)] = &[
            (N(0.0), N(100.0), N(50.0), "zero precision"),
            (N(50.0), N(100.0), N(0.0), "antiprec dist zero"),
            (N(50.0), N(100.0), N(40.0), "antiprec inner"),
            (N(50.0), N(100.0), N(100.0), "antiprec edge"),
            (N(50.0), N(-5.0), N(25.0), "negative antiprec"),
            (N(50.0), N(0.0), N(0.0), "div by zero"),
            (N(f64::NAN), N(0.0), N(10.0), "nan precision"),
            (
                N(f64::NAN),
                N(100.0),
                N(25.0),
                "nan precision inside antiprec",
            ),
            (Null, N(0.0), N(10.0), "null precision"),
            (U, N(0.0), N(10.0), "undefined precision"),
        ];
        for (prec, antiprec, dist, label) in cases {
            let (cn, cl) = pair_runtimes(1);
            let bn = cn.object(&[
                ("precision", prec.clone()),
                ("antiprec", antiprec.clone()),
                ("dist", dist.clone()),
            ]);
            let bl = cl.object(&[
                ("precision", prec.clone()),
                ("antiprec", antiprec.clone()),
                ("dist", dist.clone()),
            ]);
            let got = bullet_accuracy(&cn, bn, &[]);
            let exp = call_legacy(&cl, "Bullet", "accuracy", bl, &[]);
            assert_same_result(&got, &exp, label);
        }
    }

    #[test]
    fn bullet_udar_matches_legacy() {
        use crate::s;
        // Null and undefined parr initialization (including non-numeric, numeric, and missing arg).
        for (init_parr, target, label) in [
            (Null, s("enemy1"), "null parr string"),
            (U, s("enemy2"), "undefined parr string"),
            (Null, N(3.0), "null parr numeric length"),
            (Null, U, "null parr omitted arg"),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let bn = cn.object(&[("parr", init_parr.clone())]);
            let bl = cl.object(&[("parr", init_parr)]);
            let args = if label.contains("omitted") {
                vec![]
            } else {
                vec![target]
            };
            let got = bullet_udar(&cn, bn.clone(), &args);
            let exp = call_legacy(&cl, "Bullet", "udar", bl.clone(), &args);
            assert_same_result(&got, &exp, label);
            let pn = cn.get(bn, "parr").unwrap();
            let pl = cl.get(bl, "parr").unwrap();
            assert_eq!(
                cn.items(pn.clone(), true).unwrap(),
                cl.items(pl.clone(), true).unwrap(),
                "{label}: parr contents"
            );
            assert_same_prop(&cn, &pn, &cl, &pl, "length", label);
        }

        // Duplicate, new entry, loose equality, and null/undefined equivalence.
        let (cn, cl) = pair_runtimes(1);
        let pn = cn.array(vec![s("a"), N(2.0), Null]);
        let pl = cl.array(vec![s("a"), N(2.0), Null]);
        let bn = cn.object(&[("parr", pn.clone())]);
        let bl = cl.object(&[("parr", pl.clone())]);

        for (target, label) in [
            (s("a"), "dup string"),
            (s("2"), "loose eq number/string"),
            (U, "null equals undefined"),
            (s("b"), "new entry"),
            (s("b"), "dup newly pushed"),
        ] {
            let got = bullet_udar(&cn, bn.clone(), std::slice::from_ref(&target));
            let exp = call_legacy(&cl, "Bullet", "udar", bl.clone(), &[target]);
            assert_same_result(&got, &exp, label);
            assert_eq!(
                cn.items(pn.clone(), true).unwrap(),
                cl.items(pl.clone(), true).unwrap(),
                "{label}: parr items"
            );
        }
    }

    #[test]
    fn smart_bullet_set_cel_matches_legacy() {
        let (cn, cl) = pair_runtimes(1);
        let un = cn.instance("Unit");
        let ul = cl.instance("Unit");
        let cases: Vec<(Vec<V>, Vec<V>, &str)> = vec![
            (
                vec![un.clone(), N(5.5)],
                vec![ul.clone(), N(5.5)],
                "explicit args",
            ),
            (vec![un.clone()], vec![ul.clone()], "default maneuver"),
            (vec![], vec![], "no args"),
            (
                vec![Null, U],
                vec![Null, U],
                "null target undefined maneuver",
            ),
            (vec![un, N(-2.0)], vec![ul, N(-2.0)], "negative maneuver"),
        ];
        for (an, al, label) in cases {
            let bn = cn.instance("SmartBullet");
            let bl = cl.instance("SmartBullet");
            let got = smart_bullet_set_cel(&cn, bn.clone(), &an);
            let exp = call_legacy(&cl, "SmartBullet", "setCel", bl.clone(), &al);
            assert_same_result(&got, &exp, label);
            assert_same_prop(&cn, &bn, &cl, &bl, "manevr", label);
            assert_eq!(
                cn.class_name(cn.get(bn, "cel").unwrap()),
                cl.class_name(cl.get(bl, "cel").unwrap()),
                "{label}: cel class"
            );
        }
    }

    #[test]
    fn wclub_damage_and_rapid_match_legacy() {
        let (cn, cl) = pair_runtimes(1);
        let wn = cn.object(&[
            ("damAdd", N(3.0)),
            ("damMult", N(1.5)),
            ("skillPlusDam", N(1.2)),
            ("breaking", N(0.25)),
        ]);
        let wl = cl.object(&[
            ("damAdd", N(3.0)),
            ("damMult", N(1.5)),
            ("skillPlusDam", N(1.2)),
            ("breaking", N(0.25)),
        ]);
        for (args, label) in [
            (vec![N(10.0), N(2.0)], "normal"),
            (vec![N(10.0)], "default mult"),
            (vec![N(0.0), N(0.0)], "zero"),
            (vec![N(-5.0), N(1.5)], "negative"),
            (vec![], "omitted args"),
            (vec![N(f64::NAN), N(1.0)], "nan base"),
        ] {
            let got = wclub_result_damage(&cn, wn.clone(), &args);
            let exp = call_legacy(&cl, "WClub", "resultDamage", wl.clone(), &args);
            assert_same_result(&got, &exp, label);
        }

        // resultRapid with mtip == 2 (must not touch null owner) and mtip != 2.
        for (mtip, owner_present, args, label) in [
            (N(2.0), false, vec![N(12.0)], "mtip 2 null owner"),
            (N(1.0), true, vec![N(12.0)], "mtip 1 with owner"),
            (N(0.0), true, vec![N(12.0), N(99.0)], "mtip 0 ignores arg2"),
            (Null, true, vec![N(12.0)], "null mtip"),
            (N(1.0), true, vec![], "omitted base"),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let on = if owner_present {
                cn.object(&[("rapidMultCont", N(2.0))])
            } else {
                Null
            };
            let ol = if owner_present {
                cl.object(&[("rapidMultCont", N(2.0))])
            } else {
                Null
            };
            let wn = cn.object(&[
                ("mtip", mtip.clone()),
                ("skillConf", N(1.5)),
                ("rapidMult", N(3.0)),
                ("owner", on),
            ]);
            let wl = cl.object(&[
                ("mtip", mtip),
                ("skillConf", N(1.5)),
                ("rapidMult", N(3.0)),
                ("owner", ol),
            ]);
            let got = wclub_result_rapid(&cn, wn, &args);
            let exp = call_legacy(&cl, "WClub", "resultRapid", wl, &args);
            assert_same_result(&got, &exp, label);
        }
    }

    #[test]
    fn wclub_animate_matches_legacy() {
        for (krep, qx, qy, label) in [
            (
                N(0.0),
                N(10.0),
                N(-1.2),
                "free mode with quake decay and snap",
            ),
            (N(0.0), N(0.0), N(0.0), "free mode zero quake no rng"),
            (N(0.0), Null, U, "free mode null/undefined quake"),
            (N(1.0), N(5.0), N(-5.0), "attached mode with quake"),
            (Null, N(0.0), N(0.0), "null krep enters attached mode"),
        ] {
            let (cn, cl) = pair_runtimes(42);
            let make_club = |c: &Runtime| {
                let vis = c.object(&[]);
                let visvzz = c.object(&[]);
                let owner = c.object(&[("storona", N(-1.0)), ("weaponR", N(30.0))]);
                let club = c.object(&[
                    ("quakeX", qx.clone()),
                    ("quakeY", qy.clone()),
                    ("vis", vis.clone()),
                    ("visvzz", visvzz.clone()),
                    ("owner", owner),
                    ("krep", krep.clone()),
                    ("X", N(100.0)),
                    ("Y", N(200.0)),
                    ("plX", N(10.0)),
                    ("plY", N(-20.0)),
                    ("storona", N(1.0)),
                    ("rot", N(0.75)),
                    ("blumR", N(12.5)),
                    ("dlina", N(150.0)),
                ]);
                (club, vis, visvzz)
            };
            let (wn, vis_n, vzz_n) = make_club(&cn);
            let (wl, vis_l, vzz_l) = make_club(&cl);

            let got = wclub_animate(&cn, wn.clone(), &[]);
            let exp = call_legacy(&cl, "WClub", "animate", wl.clone(), &[]);
            assert_same_result(&got, &exp, label);
            assert_same_prop(&cn, &wn, &cl, &wl, "quakeX", label);
            assert_same_prop(&cn, &wn, &cl, &wl, "quakeY", label);
            assert_eq!(
                snapshot_props(&cn, &vis_n),
                snapshot_props(&cl, &vis_l),
                "{label}: vis"
            );
            assert_eq!(
                snapshot_props(&cn, &vzz_n),
                snapshot_props(&cl, &vzz_l),
                "{label}: visvzz"
            );
        }
    }

    #[test]
    fn melee_attack_and_noop_methods_match_legacy() {
        for (t_attack, label) in [
            (N(0.0), "zero cooldown"),
            (N(-3.0), "negative cooldown"),
            (N(5.0), "positive cooldown"),
            (Null, "null cooldown"),
            (U, "undefined cooldown"),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let kn = cn.object(&[("t_attack", t_attack.clone()), ("rapid", N(12.0))]);
            let kl = cl.object(&[("t_attack", t_attack.clone()), ("rapid", N(12.0))]);
            assert_same_result(
                &wkick_attack(&cn, kn.clone(), &[B(true)]),
                &call_legacy(&cl, "WKick", "attack", kl.clone(), &[B(true)]),
                &format!("wkick {label}"),
            );
            assert_same_prop(&cn, &kn, &cl, &kl, "t_attack", &format!("wkick {label}"));

            let pn = cn.object(&[("t_attack", t_attack.clone()), ("rapid", N(8.0))]);
            let pl = cl.object(&[("t_attack", t_attack), ("rapid", N(8.0))]);
            assert_same_result(
                &wpunch_attack(&cn, pn.clone(), &[B(false)]),
                &call_legacy(&cl, "WPunch", "attack", pl.clone(), &[B(false)]),
                &format!("wpunch {label}"),
            );
            assert_same_prop(&cn, &pn, &cl, &pl, "t_attack", &format!("wpunch {label}"));
        }

        let (cn, cl) = pair_runtimes(1);
        let obj_n = cn.object(&[]);
        let obj_l = cl.object(&[]);
        assert_same_result(
            &wkick_animate(&cn, obj_n.clone(), &[]),
            &call_legacy(&cl, "WKick", "animate", obj_l.clone(), &[]),
            "wkick animate",
        );
        assert_same_result(
            &wpunch_animate(&cn, obj_n.clone(), &[]),
            &call_legacy(&cl, "WPunch", "animate", obj_l.clone(), &[]),
            "wpunch animate",
        );
        assert_same_result(
            &wthrow_reload_weapon(&cn, obj_n, &[]),
            &call_legacy(&cl, "WThrow", "reloadWeapon", obj_l, &[]),
            "wthrow reloadWeapon",
        );
    }

    #[test]
    fn wmagic_methods_match_legacy() {
        let (cn, cl) = pair_runtimes(1);
        let wn = cn.object(&[
            ("damAdd", N(2.5)),
            ("damMult", N(1.4)),
            ("precision", N(60.0)),
            ("precMult", N(0.5)),
        ]);
        let wl = cl.object(&[
            ("damAdd", N(2.5)),
            ("damMult", N(1.4)),
            ("precision", N(60.0)),
            ("precMult", N(0.5)),
        ]);

        for (args, label) in [
            (vec![N(10.0), N(2.0)], "damage normal"),
            (vec![N(10.0)], "damage default mult"),
            (vec![], "damage omitted"),
            (vec![N(f64::NAN), N(1.0)], "damage nan"),
        ] {
            assert_same_result(
                &wmagic_result_damage(&cn, wn.clone(), &args),
                &call_legacy(&cl, "WMagic", "resultDamage", wl.clone(), &args),
                label,
            );
        }

        for (args, label) in [
            (vec![N(2.0), N(9.0)], "prec explicit"),
            (vec![], "prec default"),
            (vec![N(0.0)], "prec zero"),
            (vec![N(f64::NAN)], "prec nan"),
        ] {
            assert_same_result(
                &wmagic_result_prec(&cn, wn.clone(), &args),
                &call_legacy(&cl, "WMagic", "resultPrec", wl.clone(), &args),
                label,
            );
        }

        for (has_vis, prep, t_prep, label) in [
            (false, B(true), N(5.0), "null vis"),
            (true, B(false), N(5.0), "no prep"),
            (true, B(true), N(4.0), "prep frame > 1"),
            (true, B(true), N(1.0), "prep frame == 1"),
            (true, B(true), N(0.0), "prep frame <= 1"),
            (true, B(true), Null, "prep frame null"),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let vn = if has_vis {
                cn.instance("MovieClip")
            } else {
                Null
            };
            let vl = if has_vis {
                cl.instance("MovieClip")
            } else {
                Null
            };
            let mn = cn.object(&[
                ("vis", vn.clone()),
                ("X", N(12.0)),
                ("Y", N(34.0)),
                ("prep", prep.clone()),
                ("t_prep", t_prep.clone()),
            ]);
            let ml = cl.object(&[
                ("vis", vl.clone()),
                ("X", N(12.0)),
                ("Y", N(34.0)),
                ("prep", prep),
                ("t_prep", t_prep),
            ]);
            assert_same_result(
                &wmagic_animate(&cn, mn, &[]),
                &call_legacy(&cl, "WMagic", "animate", ml, &[]),
                label,
            );
            if has_vis {
                assert_eq!(
                    snapshot_props(&cn, &vn),
                    snapshot_props(&cl, &vl),
                    "{label}: vis"
                );
            }
        }
    }

    #[test]
    fn wpaint_animate_matches_legacy() {
        for (has_vis, label) in [(false, "null vis"), (true, "with vis")] {
            let (cn, cl) = pair_runtimes(1);
            let vn = if has_vis { cn.object(&[]) } else { Null };
            let vl = if has_vis { cl.object(&[]) } else { Null };
            let pn = cn.object(&[
                ("vis", vn.clone()),
                ("X", N(7.0)),
                ("Y", N(9.0)),
                ("storona", N(-1.0)),
            ]);
            let pl = cl.object(&[
                ("vis", vl.clone()),
                ("X", N(7.0)),
                ("Y", N(9.0)),
                ("storona", N(-1.0)),
            ]);
            assert_same_result(
                &wpaint_animate(&cn, pn, &[]),
                &call_legacy(&cl, "WPaint", "animate", pl, &[]),
                label,
            );
            if has_vis {
                assert_eq!(
                    snapshot_props(&cn, &vn),
                    snapshot_props(&cl, &vl),
                    "{label}: vis"
                );
            }
        }
    }

    #[test]
    fn wthrow_vel_and_rot_match_legacy() {
        let (cn, cl) = pair_runtimes(1);
        let wn = cn.object(&[("speed", N(25.0))]);
        let wl = cl.object(&[("speed", N(25.0))]);

        for (args, label) in [
            (vec![N(30.0), N(40.0), N(2.0)], "vel uncapped"),
            (vec![N(300.0), N(-400.0), N(2.0)], "vel capped"),
            (vec![N(0.0), N(0.0), N(1.0)], "vel zero"),
            (vec![N(f64::NAN), N(4.0), N(1.0)], "vel nan dx"),
            (vec![N(3.0), N(f64::NAN), N(1.0)], "vel nan dy"),
            (vec![], "vel omitted args"),
        ] {
            assert_same_result(
                &wthrow_get_vel(&cn, wn.clone(), &args),
                &call_legacy(&cl, "WThrow", "getVel", wl.clone(), &args),
                label,
            );
        }

        for (args, label) in [
            (vec![N(100.0), N(50.0), N(10.0)], "rot normal"),
            (vec![N(-100.0), N(0.0), N(0.0)], "rot zero vel"),
            (vec![N(0.0), N(0.0), N(0.0)], "rot all zero"),
            (vec![N(10.0), N(0.0), N(-0.0001)], "rot singularity"),
            (vec![], "rot omitted args"),
        ] {
            assert_same_result(
                &wthrow_get_rot(&cn, wn.clone(), &args),
                &call_legacy(&cl, "WThrow", "getRot", wl.clone(), &args),
                label,
            );
        }
    }

    #[test]
    fn wthrow_get_ammo_matches_legacy() {
        // Non-player branch using typed WThrow.kolAmmo.
        for (kol_ammo, label) in [
            (N(2.0), "npc has ammo"),
            (N(0.0), "npc empty"),
            (N(-1.0), "npc negative"),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let on = cn.object(&[("player", B(false))]);
            let ol = cl.object(&[("player", B(false))]);
            let wn = cn.instance("WThrow");
            let wl = cl.instance("WThrow");
            cn.set(wn.clone(), "owner", on).unwrap();
            cl.set(wl.clone(), "owner", ol).unwrap();
            cn.set(wn.clone(), "kolAmmo", kol_ammo.clone()).unwrap();
            cl.set(wl.clone(), "kolAmmo", kol_ammo).unwrap();
            assert_same_result(
                &wthrow_get_ammo(&cn, wn.clone(), &[]),
                &call_legacy(&cl, "WThrow", "getAmmo", wl.clone(), &[]),
                label,
            );
            assert_same_prop(&cn, &wn, &cl, &wl, "kolAmmo", label);
        }

        // Player branch delegating to UnitPlayer.getInvAmmo.
        for (initial_kol, label) in [
            (N(2.0), "player has ammo"),
            (N(0.0), "player empty"),
            (Null, "player null invent"),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let make_case = |c: &Runtime| {
                let player = c.instance("UnitPlayer");
                c.set(player.clone(), "player", B(true)).unwrap();
                let item = if matches!(initial_kol, Null) {
                    c.set(player.clone(), "invent", Null).unwrap();
                    Null
                } else {
                    let entry = c.object(&[("kol", initial_kol.clone())]);
                    let items = c.object(&[("grenade", entry.clone())]);
                    let invent = c.object(&[("items", items)]);
                    c.set(player.clone(), "invent", invent).unwrap();
                    entry
                };
                let weapon = c.instance("WThrow");
                c.set(weapon.clone(), "owner", player).unwrap();
                c.set(weapon.clone(), "ammo", crate::s("grenade")).unwrap();
                (weapon, item)
            };
            let (wn, item_n) = make_case(&cn);
            let (wl, item_l) = make_case(&cl);
            assert_same_result(
                &wthrow_get_ammo(&cn, wn, &[]),
                &call_legacy(&cl, "WThrow", "getAmmo", wl, &[]),
                label,
            );
            if !matches!(initial_kol, Null) {
                assert_same_prop(&cn, &item_n, &cl, &item_l, "kol", label);
            }
        }
    }

    #[test]
    fn wthrow_detonator_matches_legacy() {
        for (radio, label) in [(B(false), "radio off"), (B(true), "radio on")] {
            let (cn, cl) = pair_runtimes(1);
            let make_case = |c: &Runtime| {
                let m_match = c.instance("Mine");
                c.set(m_match.clone(), "id", N(7.0)).unwrap();
                c.set(m_match.clone(), "activations", N(0.0)).unwrap();
                let m_other = c.instance("Mine");
                c.set(m_other.clone(), "id", N(9.0)).unwrap();
                c.set(m_other.clone(), "activations", N(0.0)).unwrap();
                let m_match_str = c.instance("Mine");
                c.set(m_match_str.clone(), "id", crate::s("7")).unwrap();
                c.set(m_match_str.clone(), "activations", N(0.0)).unwrap();
                let not_mine = c.instance("Unit");
                c.set(not_mine.clone(), "id", N(7.0)).unwrap();
                let units = c.array(vec![
                    m_match.clone(),
                    Null,
                    m_other.clone(),
                    not_mine,
                    m_match_str.clone(),
                ]);
                let loc = c.object(&[("units", units)]);
                let weapon = c.object(&[("radio", radio.clone()), ("loc", loc), ("id", N(7.0))]);
                (weapon, vec![m_match, m_other, m_match_str])
            };
            let (wn, mines_n) = make_case(&cn);
            let (wl, mines_l) = make_case(&cl);
            assert_same_result(
                &wthrow_detonator(&cn, wn, &[]),
                &call_legacy(&cl, "WThrow", "detonator", wl, &[]),
                label,
            );
            for (idx, (mn, ml)) in mines_n.iter().zip(mines_l.iter()).enumerate() {
                assert_same_prop(
                    &cn,
                    mn,
                    &cl,
                    ml,
                    "activations",
                    &format!("{label} mine {idx}"),
                );
            }
        }
    }
}
