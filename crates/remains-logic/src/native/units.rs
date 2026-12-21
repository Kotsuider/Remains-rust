//! Rewritten shared `Unit` and `VirtualUnit` methods (migrated from `generated::block_09`).

use crate::native::{
    arg, arg_bool, arg_i32, arg_num, as_instance, get_bool, get_num, is_nullish, set_prop,
};
use crate::{Flow, Result, Runtime, V, V::*, s};

const HERO_BASE_VULNERS: &[(&str, f64)] = &[
    ("D_EMP", 0.8),
    ("D_BALE", 0.7),
    ("D_NECRO", 0.7),
    ("D_ASTRO", 0.7),
];

const HERO_2_VULNERS: &[(&str, f64)] = &[
    ("D_BUL", 0.5),
    ("D_PHIS", 0.65),
    ("D_BLADE", 0.65),
    ("D_EXPL", 0.75),
];

const HERO_3_VULNERS: &[(&str, f64)] = &[
    ("D_LASER", 0.6),
    ("D_PLASMA", 0.5),
    ("D_EMP", 0.75),
    ("D_SPARK", 0.7),
    ("D_FIRE", 0.7),
];

/// Scale a unit stat linearly by level using `base * (1.0 + level * rate)`.
#[inline]
pub(crate) fn scale_by_level(base: f64, level: f64, rate: f64) -> f64 {
    base * (1.0 + level * rate)
}

/// Compute the randomized observation bonus gained from `level_delta`.
#[inline]
pub(crate) fn observ_gain(level_delta: f64, roll: f64) -> f64 {
    (level_delta * 0.6).min(15.0) * (0.9 + roll * 0.2)
}

/// Compute a unit's bounding rectangle `(X1, Y1, X2, Y2)` from its bottom-center anchor and size.
#[inline]
pub(crate) fn unit_bounds(x: f64, y: f64, sc_x: f64, sc_y: f64) -> (f64, f64, f64, f64) {
    let half_w = sc_x / 2.0;
    (x - half_w, y - sc_y, x + half_w, y)
}

/// Compute the bounced horizontal velocity after hitting a room boundary.
#[inline]
pub(crate) fn bounce_velocity(vel: f64, elast: f64, sign: f64) -> f64 {
    sign * vel.abs() * elast
}

/// Clamp a unit vertically against `[sc_y, lim_y]`, matching the sequential top-then-bottom checks.
#[inline]
pub(crate) fn resolve_vertical_bounds(
    y: f64,
    dy: f64,
    sc_y: f64,
    lim_y: f64,
) -> (f64, f64, bool, bool) {
    let mut new_y = y;
    let mut new_dy = dy;
    let mut hit_top = false;
    let mut hit_bottom = false;
    if new_y - sc_y < 0.0 {
        new_y = sc_y - 0.1;
        new_dy = 0.0;
        hit_top = true;
    }
    if new_y > lim_y {
        new_y = lim_y - 1.0;
        new_dy = 0.0;
        hit_bottom = true;
    }
    (new_y, new_dy, hit_top, hit_bottom)
}

/// Test whether a unit's offset AABB strictly overlaps a tile's physics AABB (AS3 `NaN`-safe).
#[inline]
pub(crate) fn tiles_overlap(
    unit: (f64, f64, f64, f64),
    offset: (f64, f64),
    tile: (f64, f64, f64, f64),
) -> bool {
    let (x1, y1, x2, y2) = unit;
    let (off_x, off_y) = offset;
    let (tx1, ty1, tx2, ty2) = tile;
    !(x2 + off_x <= tx1 || x1 + off_x >= tx2 || y2 + off_y <= ty1 || y1 + off_y >= ty2)
}

/// Test whether a unit moving vertically by `step_y` from `me_y2 + offset_y` crosses a box shelf.
#[inline]
pub(crate) fn is_shelf_contact(
    unit: (f64, f64, f64),
    step_y: f64,
    offset_y: f64,
    shelf: (f64, f64, f64),
) -> bool {
    let (me_x1, me_x2, me_y2) = unit;
    let (box_x1, box_x2, box_y1) = shelf;
    !(me_x2 < box_x1 || me_x1 > box_x2)
        && (me_y2 + offset_y) <= box_y1
        && ((me_y2 + step_y) + offset_y) > box_y1
}

/// Compute clamped `(shX1, shX2)` overhang ratios for standing on a box shelf (AS3 `NaN`-safe).
#[inline]
pub(crate) fn shelf_overlap_ratios(
    me_x1: f64,
    me_x2: f64,
    sc_x: f64,
    box_x1: f64,
    box_x2: f64,
) -> (f64, f64) {
    let left_ratio = -(me_x1 - box_x1) / sc_x;
    let right_ratio = (me_x2 - box_x2) / sc_x;
    let sh_x1 = if left_ratio < 1.0 { left_ratio } else { 1.0 };
    let sh_x2 = if right_ratio < 1.0 { right_ratio } else { 1.0 };
    (sh_x1, sh_x2)
}

/// Compute the downward velocity transferred from a landing unit to a dynamic box shelf.
#[inline]
pub(crate) fn shelf_dy_impulse(box_dy: f64, unit_dy: f64, unit_mass: f64, box_mass: f64) -> f64 {
    box_dy + (unit_dy * unit_mass) / (unit_mass + box_mass)
}

/// Compute the clamped vertical health-bar position for non-boss units (AS3 `NaN`-safe).
#[inline]
pub(crate) fn hpbar_y(y: f64, stay_y: f64) -> f64 {
    let pos = (y - stay_y) - 20.0;
    if pos < 20.0 { 20.0 } else { pos }
}

/// Compute the world position and rotation angle of a `WPunch` weapon attached to a unit.
#[inline]
pub(crate) fn punch_weapon_pose(
    x: f64,
    y: f64,
    sc_x: f64,
    sc_y: f64,
    storona: f64,
) -> (f64, f64, f64) {
    let wx = x + (sc_x / 3.0) * storona;
    let wy = y - sc_y * 0.75;
    let rot = if storona > 0.0 {
        0.0
    } else {
        std::f64::consts::PI
    };
    (wx, wy, rot)
}

/// Compute the randomized knockback multiplier capped at `3.0` (AS3 `NaN`-safe).
#[inline]
pub(crate) fn knockback_factor(roll: f64, knocked: f64, mass: f64) -> f64 {
    let k = (roll * 0.4 + 0.8) * (knocked / mass);
    if k > 3.0 { 3.0 } else { k }
}

/// Apply one axis of bullet knockback impulse to a velocity component.
#[inline]
pub(crate) fn knockback_velocity(vel: f64, knock_axis: f64, otbros: f64, factor: f64) -> f64 {
    vel + (knock_axis * otbros) * factor
}

/// Compute squared distance between the vertical centers of two units.
#[inline]
pub(crate) fn center_dist_sq(ax: f64, ay: f64, a_sc_y: f64, bx: f64, by: f64, b_sc_y: f64) -> f64 {
    let dx = bx - ax;
    let dy = ((by - b_sc_y / 2.0) - ay) + a_sc_y / 2.0;
    dx * dx + dy * dy
}

/// Compute quadratic hearing falloff in `[0.0, 4.0]` from effective radius and squared distance.
#[inline]
pub(crate) fn hearing_strength(radius: f64, dist_sq: f64) -> f64 {
    let r2 = radius * radius;
    if r2 > dist_sq {
        (1.0 - dist_sq / r2) * 4.0
    } else {
        0.0
    }
}

#[inline]
fn apply_vulner_table(c: &Runtime, vulner: &V, unit_cls: &V, table: &[(&str, f64)]) -> Result<()> {
    for &(const_name, mult) in table {
        let key = c.text(c.get(unit_cls.clone(), const_name)?);
        let old = get_num(c, vulner, &key)?;
        set_prop(c, vulner, &key, N(old * mult))?;
    }
    Ok(())
}

// @as3 ported fe.unit.Unit.checkTrig | Check whether a unit's spawn trigger and eco flag permit activation.
pub(crate) fn unit_check_trig(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let trig = c.get(me, "trig")?;
    if !c.truth(trig.clone()) {
        return Ok(B(true));
    }
    let world = c.get(c.class("World"), "w")?;
    if c.equal(trig.clone(), s("eco")) {
        let pers = c.get(world.clone(), "pers")?;
        if is_nullish(&pers) || c.equal(c.get(pers, "eco")?, N(0.0)) {
            return Ok(B(false));
        }
    }
    let game = c.get(world, "game")?;
    let triggers = c.get(game, "triggers")?;
    let flag = c.get(triggers, &c.text(trig))?;
    Ok(B(c.equal(flag, N(1.0))))
}

// @as3 ported fe.unit.Unit.setLevel | Adjust unit level and rescale combat stats, armor, and observation.
pub(crate) fn unit_set_level(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let delta = arg_i32(c, args, 0, 0) as f64;
    let mut level = get_num(c, &me, "level")? + delta;
    if level < 0.0 {
        level = 0.0;
    }
    set_prop(c, &me, "level", N(level))?;

    let new_hp = N(scale_by_level(get_num(c, &me, "hp")?, level, 0.11));
    set_prop(c, &me, "maxhp", new_hp.clone())?;
    set_prop(c, &me, "hp", new_hp)?;

    let new_dam = scale_by_level(get_num(c, &me, "dam")?, level, 0.07);
    set_prop(c, &me, "dam", N(new_dam))?;

    let new_rad = scale_by_level(get_num(c, &me, "radDamage")?, level, 0.1);
    set_prop(c, &me, "radDamage", N(new_rad))?;

    set_prop(c, &me, "critCh", N(level * 0.01))?;

    let new_armor = scale_by_level(get_num(c, &me, "armor")?, level, 0.05);
    set_prop(c, &me, "armor", N(new_armor))?;

    let new_marmor = scale_by_level(get_num(c, &me, "marmor")?, level, 0.05);
    set_prop(c, &me, "marmor", N(new_marmor))?;

    let new_skin = scale_by_level(get_num(c, &me, "skin")?, level, 0.05);
    set_prop(c, &me, "skin", N(new_skin))?;

    let new_armor_hp = N(scale_by_level(get_num(c, &me, "armor_hp")?, level, 0.1));
    set_prop(c, &me, "armor_maxhp", new_armor_hp.clone())?;
    set_prop(c, &me, "armor_hp", new_armor_hp)?;

    let new_observ = get_num(c, &me, "observ")? + observ_gain(delta, c.random());
    set_prop(c, &me, "observ", N(new_observ))?;

    let weapon = c.get(me.clone(), "currentWeapon")?;
    if c.truth(weapon.clone()) && c.equal(c.get(weapon.clone(), "tip")?, N(0.0)) {
        let new_w_dam = scale_by_level(get_num(c, &weapon, "damage")?, level, 0.07);
        set_prop(c, &weapon, "damage", N(new_w_dam))?;
    } else {
        let new_skill = scale_by_level(get_num(c, &me, "weaponSkill")?, level, 0.035);
        set_prop(c, &me, "weaponSkill", N(new_skill))?;
    }

    let new_dam_wall = scale_by_level(get_num(c, &me, "damWall")?, level, 0.04);
    set_prop(c, &me, "damWall", N(new_dam_wall))?;
    Ok(U)
}

// @as3 ported fe.unit.Unit.setHeroVulners | Apply base and hero-class-specific damage vulnerability multipliers.
pub(crate) fn unit_set_hero_vulners(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let vulner = c.get(me.clone(), "vulner")?;
    let unit_cls = c.class("Unit");
    apply_vulner_table(c, &vulner, &unit_cls, HERO_BASE_VULNERS)?;

    let hero = c.get(me, "hero")?;
    if c.equal(hero.clone(), N(2.0)) {
        apply_vulner_table(c, &vulner, &unit_cls, HERO_2_VULNERS)?;
    } else if c.equal(hero, N(3.0)) {
        apply_vulner_table(c, &vulner, &unit_cls, HERO_3_VULNERS)?;
    }
    Ok(U)
}

// @as3 ported fe.unit.Unit.isNoResBoss | Return whether boss resurrection is disabled for the current location and difficulty.
pub(crate) fn unit_is_no_res_boss(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let res = (|| -> Result<bool> {
        let world = c.get(c.class("World"), "w")?;
        let game = c.get(world, "game")?;
        let dif = get_num(c, &game, "globalDif")?;
        if dif.is_nan() || dif > 3.0 {
            return Ok(false);
        }
        let loc = c.get(me, "loc")?;
        if !c.truth(loc.clone()) {
            return Ok(false);
        }
        let land = c.get(loc, "land")?;
        let act = c.get(land, "act")?;
        let tip = c.get(act, "tip")?;
        Ok(!c.equal(tip, s("base")))
    })();
    match res {
        Ok(flag) => Ok(B(flag)),
        Err(Flow::Error(_)) => Ok(B(false)),
        Err(other) => Err(other),
    }
}

// @as3 ported fe.unit.Unit.err | Format an error description string with the unit's name.
pub(crate) fn unit_err(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let nazv = c.get(me, "nazv")?;
    Ok(S(format!("Error unit {}", c.text(nazv))))
}

// @as3 ported fe.unit.Unit.control | Default no-op unit control hook.
pub(crate) fn unit_control(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(U)
}

// @as3 ported fe.unit.Unit.emergence | Initialize emergence timer and duration in frames.
pub(crate) fn unit_emergence(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let duration = N(arg_i32(c, args, 0, 30) as f64);
    set_prop(c, &me, "max_emerg", duration.clone())?;
    set_prop(c, &me, "t_emerg", duration)?;
    Ok(U)
}

// @as3 ported fe.unit.Unit.run2 | Advance unit position, bounce off room boundaries, and refresh AABB bounds.
pub(crate) fn unit_run2(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let steps = arg_i32(c, args, 0, 1) as f64;

    let mut x = get_num(c, &me, "X")? + get_num(c, &me, "dx")? / steps;
    set_prop(c, &me, "X", N(x))?;

    let mut y = get_num(c, &me, "Y")? + get_num(c, &me, "dy")? / steps;
    set_prop(c, &me, "Y", N(y))?;

    let sc_x = get_num(c, &me, "scX")?;
    let half_w = sc_x / 2.0;

    if x - half_w < 0.0 {
        let dx = get_num(c, &me, "dx")?;
        let elast = get_num(c, &me, "elast")?;
        x = half_w;
        set_prop(c, &me, "X", N(x))?;
        set_prop(c, &me, "dx", N(bounce_velocity(dx, elast, 1.0)))?;
        set_prop(c, &me, "turnX", N(1.0))?;
    }

    let loc = c.get(me.clone(), "loc")?;
    let lim_x = get_num(c, &loc, "limX")?;
    if x + half_w >= lim_x {
        let dx = get_num(c, &me, "dx")?;
        let elast = get_num(c, &me, "elast")?;
        x = (lim_x - 1.0) - half_w;
        set_prop(c, &me, "X", N(x))?;
        set_prop(c, &me, "dx", N(bounce_velocity(dx, elast, -1.0)))?;
        set_prop(c, &me, "turnX", N(-1.0))?;
    }

    let sc_y = get_num(c, &me, "scY")?;
    let dy = get_num(c, &me, "dy")?;
    let lim_y = get_num(c, &loc, "limY")?;
    let (next_y, _, hit_top, hit_bottom) = resolve_vertical_bounds(y, dy, sc_y, lim_y);
    if hit_top {
        set_prop(c, &me, "Y", N(sc_y - 0.1))?;
        set_prop(c, &me, "dy", N(0.0))?;
        set_prop(c, &me, "turnY", N(1.0))?;
    }
    if hit_bottom {
        set_prop(c, &me, "Y", N(lim_y - 1.0))?;
        set_prop(c, &me, "dy", N(0.0))?;
        set_prop(c, &me, "turnY", N(-1.0))?;
    }
    y = next_y;

    let (x1, y1, x2, y2) = unit_bounds(x, y, sc_x, sc_y);
    set_prop(c, &me, "X1", N(x1))?;
    set_prop(c, &me, "X2", N(x2))?;
    set_prop(c, &me, "Y1", N(y1))?;
    set_prop(c, &me, "Y2", N(y2))?;
    Ok(U)
}

// @as3 ported fe.unit.Unit.sit | Toggle crouching state, swap hitbox dimensions, and update X1/X2/Y1 bounds.
pub(crate) fn unit_sit(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let want_sit = arg_bool(c, args, 0, false);
    if c.equal(c.get(me.clone(), "isSit")?, B(want_sit)) {
        return Ok(U);
    }
    set_prop(c, &me, "isSit", B(want_sit))?;

    let (sc_x, sc_y) = if want_sit {
        (c.get(me.clone(), "sitX")?, c.get(me.clone(), "sitY")?)
    } else {
        (c.get(me.clone(), "stayX")?, c.get(me.clone(), "stayY")?)
    };
    set_prop(c, &me, "scX", sc_x.clone())?;
    set_prop(c, &me, "scY", sc_y.clone())?;

    let x = get_num(c, &me, "X")?;
    let y = get_num(c, &me, "Y")?;
    let (x1, y1, x2, _) = unit_bounds(x, y, c.num(sc_x), c.num(sc_y));
    set_prop(c, &me, "X1", N(x1))?;
    set_prop(c, &me, "X2", N(x2))?;
    set_prop(c, &me, "Y1", N(y1))?;
    Ok(U)
}

// @as3 ported fe.unit.Unit.collisionTile | Test whether a unit collides with a tile given an offset.
pub(crate) fn unit_collision_tile(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let tile = arg(args, 0);
    let off_x = arg_num(c, args, 1, 0.0);
    let off_y = arg_num(c, args, 2, 0.0);

    if !c.truth(tile.clone()) {
        return Ok(N(0.0));
    }
    let phis = c.get(tile.clone(), "phis")?;
    let is_soft =
        c.equal(phis.clone(), N(0.0)) || (get_bool(c, &me, "transT")? && c.equal(phis, N(3.0)));
    if is_soft && !get_bool(c, &tile, "shelf")? {
        return Ok(N(0.0));
    }

    let x1 = get_num(c, &me, "X1")?;
    let y1 = get_num(c, &me, "Y1")?;
    let x2 = get_num(c, &me, "X2")?;
    let y2 = get_num(c, &me, "Y2")?;
    let tx1 = get_num(c, &tile, "phX1")?;
    let ty1 = get_num(c, &tile, "phY1")?;
    let tx2 = get_num(c, &tile, "phX2")?;
    let ty2 = get_num(c, &tile, "phY2")?;
    if !tiles_overlap((x1, y1, x2, y2), (off_x, off_y), (tx1, ty1, tx2, ty2)) {
        return Ok(N(0.0));
    }

    if is_soft {
        let porog = if get_bool(c, &me, "stay")? {
            get_num(c, &me, "porog")?
        } else {
            get_num(c, &me, "porog_jump")?
        };
        let ignored = (y2 - porog) > ty1
            || get_bool(c, &me, "throu")?
            || get_num(c, &me, "t_throw")? > 0.0
            || get_bool(c, &me, "levit")?
            || get_bool(c, &me, "isFly")?
            || !c.equal(c.get(me, "diagon")?, N(0.0));
        if ignored {
            return Ok(N(0.0));
        }
    }

    Ok(N(1.0))
}

// @as3 ported fe.unit.Unit.checkShelf | Find the first supporting box shelf crossed by a vertical step.
pub(crate) fn unit_check_shelf(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let step_y = arg_num(c, args, 0, f64::NAN);
    let offset_y = arg_num(c, args, 1, 0.0);
    let objs = c.get(c.get(me.clone(), "loc")?, "objs")?;
    let mut cached_me: Option<(f64, f64, f64)> = None;

    for key in c.items(objs.clone(), false)? {
        let key_str = c.text(key);
        let candidate = as_instance(c, &c.get(objs.clone(), &key_str)?, "Box");
        if get_bool(c, &candidate, "invis")?
            || !get_bool(c, &candidate, "shelf")?
            || get_bool(c, &candidate, "levit")?
        {
            continue;
        }
        let (me_x1, me_x2, me_y2) = match cached_me {
            Some(bounds) => bounds,
            None => {
                let bounds = (
                    get_num(c, &me, "X1")?,
                    get_num(c, &me, "X2")?,
                    get_num(c, &me, "Y2")?,
                );
                cached_me = Some(bounds);
                bounds
            }
        };
        let box_x1 = get_num(c, &candidate, "X1")?;
        let box_x2 = get_num(c, &candidate, "X2")?;
        let box_y1 = get_num(c, &candidate, "Y1")?;
        if !is_shelf_contact(
            (me_x1, me_x2, me_y2),
            step_y,
            offset_y,
            (box_x1, box_x2, box_y1),
        ) {
            continue;
        }

        let sc_x = get_num(c, &me, "scX")?;
        let (sh_x1, sh_x2) = shelf_overlap_ratios(me_x1, me_x2, sc_x, box_x1, box_x2);
        set_prop(c, &me, "shX2", N(sh_x2))?;
        set_prop(c, &me, "shX1", N(sh_x1))?;
        set_prop(c, &me, "stayMat", c.get(candidate.clone(), "mat")?)?;
        set_prop(c, &me, "stayPhis", N(2.0))?;
        set_prop(c, &me, "stayOsn", candidate.clone())?;

        if !get_bool(c, &candidate, "stay")? {
            let box_dy = get_num(c, &candidate, "dy")?;
            let unit_dy = get_num(c, &me, "dy")?;
            let unit_mass = get_num(c, &me, "massa")?;
            let box_mass = get_num(c, &candidate, "massa")?;
            let next_dy = shelf_dy_impulse(box_dy, unit_dy, unit_mass, box_mass);
            set_prop(c, &candidate, "dy", N(next_dy))?;
            set_prop(c, &candidate, "fixPlav", B(false))?;
        }
        return Ok(N(box_y1));
    }

    Ok(N(0.0))
}

// @as3 ported fe.unit.Unit.otryv | Detach a fixed unit from its anchor.
pub(crate) fn unit_otryv(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    set_prop(c, &me, "fixed", B(false))?;
    Ok(U)
}

// @as3 ported fe.unit.Unit.blit | Copy the requested sprite-sheet frame cell into the unit's visual buffer.
pub(crate) fn unit_blit(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let row = arg_i32(c, args, 0, 0) as f64;
    let col = arg_i32(c, args, 1, 0) as f64;
    let rect = c.get(me.clone(), "blitRect")?;
    set_prop(c, &rect, "x", N(col * get_num(c, &me, "blitX")?))?;
    set_prop(c, &rect, "y", N(row * get_num(c, &me, "blitY")?))?;
    let vis_data = c.get(me.clone(), "visData")?;
    let blit_data = c.get(me.clone(), "blitData")?;
    let blit_point = c.get(me, "blitPoint")?;
    c.call(vis_data, "copyPixels", vec![blit_data, rect, blit_point])?;
    Ok(U)
}

// @as3 ported fe.unit.Unit.animate | Default no-op unit animation hook.
pub(crate) fn unit_animate(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(U)
}

// @as3 ported fe.unit.Unit.sndFall | Default no-op landing sound hook.
pub(crate) fn unit_snd_fall(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(U)
}

// @as3 ported fe.unit.Unit.setVisPos | Sync the visual display object's position and facing scale with the unit.
pub(crate) fn unit_set_vis_pos(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let vis = c.get(me.clone(), "vis")?;
    if c.truth(vis.clone()) {
        set_prop(c, &vis, "x", c.get(me.clone(), "X")?)?;
        set_prop(c, &vis, "y", c.get(me.clone(), "Y")?)?;
        set_prop(c, &vis, "scaleX", c.get(me, "storona")?)?;
    }
    Ok(U)
}

// @as3 ported fe.unit.Unit.setHpbarPos | Position and optionally scale the unit's health bar.
pub(crate) fn unit_set_hpbar_pos(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let hpbar = c.get(me.clone(), "hpbar")?;
    if get_bool(c, &me, "boss")? {
        set_prop(c, &hpbar, "y", N(60.0))?;
        let world = c.get(c.class("World"), "w")?;
        let cam = c.get(world, "cam")?;
        let screen_x = get_num(c, &cam, "screenX")?;
        set_prop(c, &hpbar, "x", N(screen_x / 2.0))?;
    } else {
        let y = hpbar_y(get_num(c, &me, "Y")?, get_num(c, &me, "stayY")?);
        set_prop(c, &hpbar, "y", N(y))?;
        set_prop(c, &hpbar, "x", c.get(me.clone(), "X")?)?;
        let loc = c.get(me, "loc")?;
        if c.truth(loc.clone()) {
            let zoom = c.get(loc, "zoom")?;
            if !c.equal(zoom.clone(), N(1.0)) {
                set_prop(c, &hpbar, "scaleY", zoom.clone())?;
                set_prop(c, &hpbar, "scaleX", zoom)?;
            }
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.Unit.setWeaponPos | Place default weapon and magic anchor points at the unit's center.
pub(crate) fn unit_set_weapon_pos(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let x = c.get(me.clone(), "X")?;
    let aim_y = N(get_num(c, &me, "Y")? - get_num(c, &me, "scY")? * 0.5);
    set_prop(c, &me, "weaponX", x.clone())?;
    set_prop(c, &me, "weaponY", aim_y.clone())?;
    set_prop(c, &me, "magicX", x)?;
    set_prop(c, &me, "magicY", aim_y)?;
    Ok(U)
}

// @as3 ported fe.unit.Unit.setPunchWeaponPos | Position and orient a punch weapon relative to the unit.
pub(crate) fn unit_set_punch_weapon_pos(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let weapon = arg(args, 0);
    let x = get_num(c, &me, "X")?;
    let sc_x = get_num(c, &me, "scX")?;
    let storona = get_num(c, &me, "storona")?;
    let y = get_num(c, &me, "Y")?;
    let sc_y = get_num(c, &me, "scY")?;
    let (wx, wy, rot) = punch_weapon_pose(x, y, sc_x, sc_y, storona);
    set_prop(c, &weapon, "X", N(wx))?;
    set_prop(c, &weapon, "Y", N(wy))?;
    set_prop(c, &weapon, "rot", N(rot))?;
    Ok(U)
}

// @as3 ported fe.unit.Unit.remEffect | Remove all active effects matching the given effect identifier.
pub(crate) fn unit_rem_effect(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let target_id = c.coerce(arg(args, 0), "String");
    for effect in c.items(c.get(me, "effects")?, true)? {
        if !is_nullish(&effect) && c.equal(c.get(effect.clone(), "id")?, target_id.clone()) {
            c.call(effect, "unsetEff", vec![])?;
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.Unit.setSkillParam | Apply XML skill stat and resistance modifiers to the unit.
pub(crate) fn unit_set_skill_param(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let xml = arg(args, 0);
    let lvl = arg_i32(c, args, 1, 0);
    let dop_lvl = arg_i32(c, args, 2, 0);
    if is_nullish(&xml) {
        return Ok(U);
    }

    for sk in c.items(c.get(xml, "sk")?, true)? {
        let has_dop = c.truth(c.call(c.get(sk.clone(), "@dop")?, "length", vec![])?);
        let eff_lvl = if has_dop { dop_lvl } else { lvl };

        let vd_attr = c.get(sk.clone(), "@vd")?;
        let val = if c.truth(c.call(vd_attr.clone(), "length", vec![])?) {
            get_num(c, &sk, "@v0")? + (eff_lvl as f64) * c.num(vd_attr)
        } else {
            let vn_attr = c.call(sk.clone(), "attribute", vec![S(format!("v{eff_lvl}"))])?;
            if c.truth(c.call(vn_attr.clone(), "length", vec![])?) {
                c.num(vn_attr)
            } else {
                get_num(c, &sk, "@v0")?
            }
        };

        let tip = c.get(sk.clone(), "@tip")?;
        if c.equal(tip, s("res")) {
            let vulner = c.get(me.clone(), "vulner")?;
            let key = c.text(c.get(sk, "@id")?);
            let old = get_num(c, &vulner, &key)?;
            set_prop(c, &vulner, &key, N(old - val))?;
            continue;
        }

        let id_val = c.get(sk.clone(), "@id")?;
        if !c.truth(c.call(me.clone(), "hasOwnProperty", vec![id_val.clone()])?) {
            continue;
        }
        let key = c.text(id_val);
        let ref_mode = c.get(sk, "@ref")?;
        if c.equal(ref_mode.clone(), s("add")) {
            let old = get_num(c, &me, &key)?;
            set_prop(c, &me, &key, N(old + val))?;
        } else if c.equal(ref_mode, s("mult")) {
            let old = get_num(c, &me, &key)?;
            set_prop(c, &me, &key, N(old * val))?;
        } else {
            set_prop(c, &me, &key, N(val))?;
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.Unit.dopTest | Default bullet hit acceptance hook.
pub(crate) fn unit_dop_test(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(B(true))
}

// @as3 ported fe.unit.Unit.otbros | Apply randomized knockback velocity from a bullet impulse.
pub(crate) fn unit_otbros(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let bullet = arg(args, 0);
    if get_bool(c, &me, "invulner")? {
        return Ok(U);
    }
    let roll = c.random();
    let factor = knockback_factor(roll, get_num(c, &me, "knocked")?, get_num(c, &me, "massa")?);
    let otbros = get_num(c, &bullet, "otbros")?;
    let next_dx = knockback_velocity(
        get_num(c, &me, "dx")?,
        get_num(c, &bullet, "knockx")?,
        otbros,
        factor,
    );
    set_prop(c, &me, "dx", N(next_dx))?;
    let next_dy = knockback_velocity(
        get_num(c, &me, "dy")?,
        get_num(c, &bullet, "knocky")?,
        otbros,
        factor,
    );
    set_prop(c, &me, "dy", N(next_dy))?;
    Ok(U)
}

// @as3 ported fe.unit.Unit.hack | Default no-op unit hack hook.
pub(crate) fn unit_hack(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(U)
}

// @as3 ported fe.unit.Unit.incStat | Increment the frag counter trigger for this unit's identifier.
pub(crate) fn unit_inc_stat(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let world = c.get(c.class("World"), "w")?;
    let game = c.get(world, "game")?;
    if !c.truth(game.clone()) {
        return Ok(U);
    }
    let triggers = c.get(game, "triggers")?;
    let key = format!("frag_{}", c.text(c.get(me, "id")?));
    let cur = c.num(c.get(triggers.clone(), &key)?);
    let next = if cur > 0.0 { cur + 1.0 } else { 1.0 };
    set_prop(c, &triggers, &key, N(next))?;
    Ok(U)
}

// @as3 ported fe.unit.Unit.isMeet | Check whether another unit is active and present in the same location.
pub(crate) fn unit_is_meet(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let other = arg(args, 0);
    if is_nullish(&other) {
        return Ok(B(false));
    }
    if !c.equal(c.get(me.clone(), "loc")?, c.get(other.clone(), "loc")?) {
        return Ok(B(false));
    }
    if get_bool(c, &other, "disabled")? || get_bool(c, &other, "trigDis")? {
        return Ok(B(false));
    }
    if c.equal(c.get(other.clone(), "sost")?, N(4.0)) {
        return Ok(B(false));
    }
    Ok(B(!c.equal(other, me)))
}

// @as3 ported fe.unit.Unit.listen | Compute how strongly this unit hears noise from another unit.
pub(crate) fn unit_listen(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let other = arg(args, 0);
    let loc = c.get(me.clone(), "loc")?;
    let radius =
        get_num(c, &other, "noise")? * get_num(c, &me, "ear")? * get_num(c, &loc, "earMult")?;
    if radius <= 0.0 {
        return Ok(N(0.0));
    }
    let dist_sq = if get_bool(c, &other, "player")? {
        get_num(c, &me, "rasst2")?
    } else {
        center_dist_sq(
            get_num(c, &me, "X")?,
            get_num(c, &me, "Y")?,
            get_num(c, &me, "scY")?,
            get_num(c, &other, "X")?,
            get_num(c, &other, "Y")?,
            get_num(c, &other, "scY")?,
        )
    };
    Ok(N(hearing_strength(radius, dist_sq)))
}

// @as3 ported fe.unit.Unit.isrnd | Return true with probability equal to the given threshold.
pub(crate) fn unit_isrnd(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let chance = arg_num(c, args, 0, 0.5);
    Ok(B(c.random() < chance))
}

// @as3 ported fe.unit.VirtualUnit.udarUnit | Virtual units never deal direct hits to other units.
pub(crate) fn virtual_unit_udar_unit(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(B(false))
}

// @as3 ported fe.unit.VirtualUnit.udarBox | Virtual units never deal direct hits to boxes.
pub(crate) fn virtual_unit_udar_box(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(N(0.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native::test_util::{
        assert_same_prop, assert_same_result, call_legacy, snapshot_props,
    };
    use std::cell::RefCell;

    thread_local! {
        static HOST_LOG: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }

    fn clear_log() {
        HOST_LOG.with(|log| log.borrow_mut().clear());
    }

    fn take_log() -> Vec<String> {
        HOST_LOG.with(|log| std::mem::take(&mut *log.borrow_mut()))
    }

    fn test_host(c: &Runtime, obj: V, name: &str, args: &[V]) -> Result<V> {
        let class = c.class_name(obj.clone());
        match (class.as_str(), name) {
            (_, "copyPixels") => {
                let rect = args.get(1).cloned().unwrap_or(U);
                let rx = c.num(c.get(rect.clone(), "x").unwrap_or(U));
                let ry = c.num(c.get(rect, "y").unwrap_or(U));
                HOST_LOG.with(|log| {
                    log.borrow_mut()
                        .push(format!("copyPixels:{class}:{rx},{ry}"))
                });
                Ok(U)
            }
            (_, "unsetEff") => {
                let id = c.text(c.get(obj, "id").unwrap_or(U));
                HOST_LOG.with(|log| log.borrow_mut().push(format!("unsetEff:{id}")));
                Ok(U)
            }
            _ => Err(Flow::Unbound(format!("{class}.{name}"))),
        }
    }

    fn pair_runtimes(seed: u64) -> (Runtime, Runtime) {
        (Runtime::new(seed, test_host), Runtime::new(seed, test_host))
    }

    fn init_unit_damage_consts(c: &Runtime) {
        let cls = c.class("Unit");
        for (name, key) in [
            ("D_EMP", "emp"),
            ("D_BALE", "bale"),
            ("D_NECRO", "necro"),
            ("D_ASTRO", "astro"),
            ("D_BUL", "bul"),
            ("D_PHIS", "phis"),
            ("D_BLADE", "blade"),
            ("D_EXPL", "expl"),
            ("D_LASER", "laser"),
            ("D_PLASMA", "plasma"),
            ("D_SPARK", "spark"),
            ("D_FIRE", "fire"),
        ] {
            c.set(cls.clone(), name, s(key)).unwrap();
        }
    }

    fn make_base_unit(c: &Runtime) -> V {
        let u = c.instance("Unit");
        c.set(u.clone(), "X", N(100.0)).unwrap();
        c.set(u.clone(), "Y", N(200.0)).unwrap();
        c.set(u.clone(), "scX", N(40.0)).unwrap();
        c.set(u.clone(), "scY", N(60.0)).unwrap();
        c.set(u.clone(), "X1", N(80.0)).unwrap();
        c.set(u.clone(), "X2", N(120.0)).unwrap();
        c.set(u.clone(), "Y1", N(140.0)).unwrap();
        c.set(u.clone(), "Y2", N(200.0)).unwrap();
        c.set(u.clone(), "dx", N(10.0)).unwrap();
        c.set(u.clone(), "dy", N(5.0)).unwrap();
        c.set(u.clone(), "elast", N(0.5)).unwrap();
        c.set(u.clone(), "storona", N(1.0)).unwrap();
        c.set(u.clone(), "massa", N(2.0)).unwrap();
        u
    }

    #[test]
    fn pure_helpers_behave_as_expected() {
        assert!((scale_by_level(100.0, 2.0, 0.11) - 122.0).abs() < 1e-12);
        assert!((observ_gain(10.0, 0.5) - 6.0).abs() < 1e-12);
        assert!((observ_gain(100.0, 1.0) - 16.5).abs() < 1e-12);
        assert_eq!(
            unit_bounds(50.0, 100.0, 20.0, 30.0),
            (40.0, 70.0, 60.0, 100.0)
        );
        assert_eq!(bounce_velocity(-4.0, 0.5, 1.0), 2.0);
        assert_eq!(bounce_velocity(4.0, 0.5, -1.0), -2.0);
        assert_eq!(
            resolve_vertical_bounds(10.0, -5.0, 20.0, 100.0),
            (19.9, 0.0, true, false)
        );
        assert_eq!(
            resolve_vertical_bounds(120.0, 5.0, 20.0, 100.0),
            (99.0, 0.0, false, true)
        );
        assert!(tiles_overlap(
            (0.0, 0.0, 10.0, 10.0),
            (2.0, 0.0),
            (11.0, 0.0, 20.0, 10.0)
        ));
        assert!(!tiles_overlap(
            (0.0, 0.0, 10.0, 10.0),
            (0.0, 0.0),
            (10.0, 0.0, 20.0, 10.0)
        ));
        assert!(tiles_overlap(
            (0.0, 0.0, f64::NAN, 10.0),
            (0.0, 0.0),
            (10.0, 0.0, 20.0, 10.0)
        ));
        assert!(is_shelf_contact(
            (10.0, 30.0, 50.0),
            10.0,
            0.0,
            (20.0, 40.0, 55.0)
        ));
        assert!(!is_shelf_contact(
            (10.0, 30.0, 50.0),
            4.0,
            0.0,
            (20.0, 40.0, 55.0)
        ));
        assert_eq!(
            shelf_overlap_ratios(10.0, 50.0, 40.0, 20.0, 40.0),
            (0.25, 0.25)
        );
        assert_eq!(
            shelf_overlap_ratios(10.0, 50.0, 40.0, 0.0, 100.0),
            (-0.25, -1.25)
        );
        assert_eq!(
            shelf_overlap_ratios(f64::NAN, 50.0, 40.0, 20.0, 40.0),
            (1.0, 0.25)
        );
        assert!((shelf_dy_impulse(1.0, 6.0, 2.0, 4.0) - 3.0).abs() < 1e-12);
        assert_eq!(hpbar_y(100.0, 40.0), 40.0);
        assert_eq!(hpbar_y(50.0, 40.0), 20.0);
        assert!(hpbar_y(f64::NAN, 40.0).is_nan());
        assert_eq!(
            punch_weapon_pose(10.0, 40.0, 30.0, 20.0, 1.0),
            (20.0, 25.0, 0.0)
        );
        assert_eq!(
            punch_weapon_pose(10.0, 40.0, 30.0, 20.0, -1.0),
            (0.0, 25.0, std::f64::consts::PI)
        );
        assert!((knockback_factor(0.5, 1.0, 1.0) - 1.0).abs() < 1e-12);
        assert_eq!(knockback_factor(1.0, 10.0, 1.0), 3.0);
        assert!(knockback_factor(0.5, f64::NAN, 1.0).is_nan());
        assert_eq!(knockback_velocity(2.0, 3.0, 4.0, 0.5), 8.0);
        assert_eq!(center_dist_sq(0.0, 20.0, 20.0, 3.0, 24.0, 20.0), 25.0);
        assert!((hearing_strength(10.0, 25.0) - 3.0).abs() < 1e-12);
        assert_eq!(hearing_strength(10.0, 100.0), 0.0);
        assert_eq!(hearing_strength(f64::NAN, 10.0), 0.0);
    }

    #[test]
    fn unit_check_trig_matches_legacy() {
        let cases = [
            (U, None, None, 0.0, "empty trig"),
            (s("eco"), None, None, 1.0, "eco with null pers"),
            (s("eco"), Some(0.0), Some(1.0), 1.0, "eco disabled"),
            (
                s("eco"),
                Some(1.0),
                Some(1.0),
                1.0,
                "eco enabled and trigger set",
            ),
            (
                s("eco"),
                Some(1.0),
                Some(0.0),
                0.0,
                "eco enabled but trigger unset",
            ),
            (s("quest_a"), Some(1.0), Some(1.0), 1.0, "normal trigger on"),
            (
                s("quest_a"),
                Some(1.0),
                Some(2.0),
                0.0,
                "normal trigger not 1",
            ),
        ];
        for (trig, eco, trig_val, _, label) in cases {
            let (cn, cl) = pair_runtimes(1);
            let setup = |c: &Runtime| {
                let triggers = c.object(&[]);
                if let Some(tv) = trig_val {
                    c.set(triggers.clone(), &c.text(trig.clone()), N(tv))
                        .unwrap();
                }
                let game = c.object(&[("triggers", triggers)]);
                let pers = match eco {
                    Some(v) => c.object(&[("eco", N(v))]),
                    None => Null,
                };
                let w = c.object(&[("game", game), ("pers", pers)]);
                c.set(c.class("World"), "w", w).unwrap();
                let u = c.instance("Unit");
                c.set(u.clone(), "trig", trig.clone()).unwrap();
                u
            };
            let un = setup(&cn);
            let ul = setup(&cl);
            assert_same_result(
                &unit_check_trig(&cn, un, &[]),
                &call_legacy(&cl, "Unit", "checkTrig", ul, &[]),
                label,
            );
        }
    }

    #[test]
    fn unit_set_level_matches_legacy() {
        let cases = [
            (0.0, vec![N(3.0)], true, 0.0, "melee weapon level up"),
            (
                2.0,
                vec![N(-10.0)],
                true,
                1.0,
                "clamped to zero with ranged weapon",
            ),
            (1.0, vec![], false, 0.0, "default delta without weapon"),
            (0.0, vec![N(50.0)], true, 0.0, "observ delta capped at 15"),
        ];
        for (init_level, args, has_weapon, tip, label) in cases {
            let (cn, cl) = pair_runtimes(42);
            let setup = |c: &Runtime| {
                let u = c.instance("Unit");
                c.set(u.clone(), "level", N(init_level)).unwrap();
                c.set(u.clone(), "hp", N(100.0)).unwrap();
                c.set(u.clone(), "dam", N(20.0)).unwrap();
                c.set(u.clone(), "radDamage", N(10.0)).unwrap();
                c.set(u.clone(), "armor", N(5.0)).unwrap();
                c.set(u.clone(), "marmor", N(4.0)).unwrap();
                c.set(u.clone(), "skin", N(3.0)).unwrap();
                c.set(u.clone(), "armor_hp", N(50.0)).unwrap();
                c.set(u.clone(), "observ", N(10.0)).unwrap();
                c.set(u.clone(), "weaponSkill", N(1.0)).unwrap();
                c.set(u.clone(), "damWall", N(15.0)).unwrap();
                let w = if has_weapon {
                    let wp = c.object(&[("tip", N(tip)), ("damage", N(30.0))]);
                    c.set(u.clone(), "currentWeapon", wp.clone()).unwrap();
                    wp
                } else {
                    c.set(u.clone(), "currentWeapon", Null).unwrap();
                    Null
                };
                (u, w)
            };
            let (un, wn) = setup(&cn);
            let (ul, wl) = setup(&cl);
            assert_same_result(
                &unit_set_level(&cn, un.clone(), &args),
                &call_legacy(&cl, "Unit", "setLevel", ul.clone(), &args),
                label,
            );
            assert_eq!(
                snapshot_props(&cn, &un),
                snapshot_props(&cl, &ul),
                "{label}"
            );
            if has_weapon {
                assert_same_prop(&cn, &wn, &cl, &wl, "damage", label);
            }
        }
    }

    #[test]
    fn unit_set_hero_vulners_matches_legacy() {
        for hero in [0.0, 1.0, 2.0, 3.0] {
            let (cn, cl) = pair_runtimes(1);
            let setup = |c: &Runtime| {
                init_unit_damage_consts(c);
                let vulner = c.object(&[
                    ("emp", N(1.0)),
                    ("bale", N(1.0)),
                    ("necro", N(1.0)),
                    ("astro", N(1.0)),
                    ("bul", N(1.0)),
                    ("phis", N(1.0)),
                    ("blade", N(1.0)),
                    ("expl", N(1.0)),
                    ("laser", N(1.0)),
                    ("plasma", N(1.0)),
                    ("spark", N(1.0)),
                    ("fire", N(1.0)),
                ]);
                let u = c.instance("Unit");
                c.set(u.clone(), "hero", N(hero)).unwrap();
                c.set(u.clone(), "vulner", vulner.clone()).unwrap();
                (u, vulner)
            };
            let (un, vn) = setup(&cn);
            let (ul, vl) = setup(&cl);
            assert_same_result(
                &unit_set_hero_vulners(&cn, un, &[]),
                &call_legacy(&cl, "Unit", "setHeroVulners", ul, &[]),
                "setHeroVulners",
            );
            assert_eq!(snapshot_props(&cn, &vn), snapshot_props(&cl, &vl));
        }
    }

    #[test]
    fn unit_is_no_res_boss_matches_legacy() {
        let cases = [
            (2.0, Some("field"), "dif<=3 non-base"),
            (3.0, Some("base"), "dif<=3 base"),
            (4.0, Some("field"), "dif>3"),
            (2.0, None, "null loc"),
            (f64::NAN, Some("field"), "nan dif"),
        ];
        for (dif, tip, label) in cases {
            let (cn, cl) = pair_runtimes(1);
            let setup = |c: &Runtime| {
                let game = c.object(&[("globalDif", N(dif))]);
                let w = c.object(&[("game", game)]);
                c.set(c.class("World"), "w", w).unwrap();
                let u = c.instance("Unit");
                let loc = match tip {
                    Some(t) => {
                        c.object(&[("land", c.object(&[("act", c.object(&[("tip", s(t))]))]))])
                    }
                    None => Null,
                };
                c.set(u.clone(), "loc", loc).unwrap();
                u
            };
            let un = setup(&cn);
            let ul = setup(&cl);
            assert_same_result(
                &unit_is_no_res_boss(&cn, un, &[]),
                &call_legacy(&cl, "Unit", "isNoResBoss", ul, &[]),
                label,
            );
        }

        // Verify Flow::Error is swallowed and returns false.
        let (cn, cl) = pair_runtimes(1);
        let setup_err = |c: &Runtime| {
            let game = c.object(&[("globalDif", N(1.0))]);
            c.set(c.class("World"), "w", c.object(&[("game", game)]))
                .unwrap();
            let u = c.instance("Unit");
            c.set(u.clone(), "loc", c.object(&[("land", Null)]))
                .unwrap();
            u
        };
        let un = setup_err(&cn);
        let ul = setup_err(&cl);
        assert_same_result(
            &unit_is_no_res_boss(&cn, un, &[]),
            &call_legacy(&cl, "Unit", "isNoResBoss", ul, &[]),
            "error swallowed",
        );
    }

    #[test]
    fn unit_simple_methods_match_legacy() {
        let (cn, cl) = pair_runtimes(7);
        let setup = |c: &Runtime| {
            let u = make_base_unit(c);
            c.set(u.clone(), "nazv", s("Raider")).unwrap();
            c.set(u.clone(), "fixed", B(true)).unwrap();
            u
        };
        let un = setup(&cn);
        let ul = setup(&cl);

        assert_same_result(
            &unit_err(&cn, un.clone(), &[]),
            &call_legacy(&cl, "Unit", "err", ul.clone(), &[]),
            "err",
        );
        assert_same_result(
            &unit_control(&cn, un.clone(), &[]),
            &call_legacy(&cl, "Unit", "control", ul.clone(), &[]),
            "control",
        );
        assert_same_result(
            &unit_animate(&cn, un.clone(), &[]),
            &call_legacy(&cl, "Unit", "animate", ul.clone(), &[]),
            "animate",
        );
        assert_same_result(
            &unit_snd_fall(&cn, un.clone(), &[]),
            &call_legacy(&cl, "Unit", "sndFall", ul.clone(), &[]),
            "sndFall",
        );
        assert_same_result(
            &unit_dop_test(&cn, un.clone(), &[Null]),
            &call_legacy(&cl, "Unit", "dopTest", ul.clone(), &[Null]),
            "dopTest",
        );
        assert_same_result(
            &unit_hack(&cn, un.clone(), &[N(3.0)]),
            &call_legacy(&cl, "Unit", "hack", ul.clone(), &[N(3.0)]),
            "hack",
        );
        assert_same_result(
            &unit_otryv(&cn, un.clone(), &[]),
            &call_legacy(&cl, "Unit", "otryv", ul.clone(), &[]),
            "otryv",
        );
        assert_same_prop(&cn, &un, &cl, &ul, "fixed", "otryv");

        for args in [vec![], vec![N(45.0)]] {
            assert_same_result(
                &unit_emergence(&cn, un.clone(), &args),
                &call_legacy(&cl, "Unit", "emergence", ul.clone(), &args),
                "emergence",
            );
            assert_same_prop(&cn, &un, &cl, &ul, "max_emerg", "emergence");
            assert_same_prop(&cn, &un, &cl, &ul, "t_emerg", "emergence");
        }

        // VirtualUnit stubs
        let vn = cn.instance("VirtualUnit");
        let vl = cl.instance("VirtualUnit");
        assert_same_result(
            &virtual_unit_udar_unit(&cn, vn.clone(), &[Null, N(2.0)]),
            &call_legacy(&cl, "VirtualUnit", "udarUnit", vl.clone(), &[Null, N(2.0)]),
            "VirtualUnit.udarUnit",
        );
        assert_same_result(
            &virtual_unit_udar_box(&cn, vn, &[Null]),
            &call_legacy(&cl, "VirtualUnit", "udarBox", vl, &[Null]),
            "VirtualUnit.udarBox",
        );
    }

    #[test]
    fn unit_run2_matches_legacy() {
        let cases = [
            (100.0, 200.0, 10.0, 5.0, vec![], "normal step default"),
            (15.0, 200.0, -30.0, 0.0, vec![N(2.0)], "bounce left wall"),
            (490.0, 200.0, 30.0, 0.0, vec![N(1.0)], "bounce right wall"),
            (100.0, 50.0, 0.0, -20.0, vec![N(1.0)], "hit ceiling"),
            (100.0, 395.0, 0.0, 20.0, vec![N(1.0)], "hit floor"),
        ];
        for (x, y, dx, dy, args, label) in cases {
            let (cn, cl) = pair_runtimes(1);
            let setup = |c: &Runtime| {
                let u = make_base_unit(c);
                c.set(u.clone(), "X", N(x)).unwrap();
                c.set(u.clone(), "Y", N(y)).unwrap();
                c.set(u.clone(), "dx", N(dx)).unwrap();
                c.set(u.clone(), "dy", N(dy)).unwrap();
                c.set(u.clone(), "turnX", N(0.0)).unwrap();
                c.set(u.clone(), "turnY", N(0.0)).unwrap();
                c.set(
                    u.clone(),
                    "loc",
                    c.object(&[("limX", N(500.0)), ("limY", N(400.0))]),
                )
                .unwrap();
                u
            };
            let un = setup(&cn);
            let ul = setup(&cl);
            assert_same_result(
                &unit_run2(&cn, un.clone(), &args),
                &call_legacy(&cl, "Unit", "run2", ul.clone(), &args),
                label,
            );
            assert_eq!(
                snapshot_props(&cn, &un),
                snapshot_props(&cl, &ul),
                "{label}"
            );
        }
    }

    #[test]
    fn unit_sit_matches_legacy() {
        let cases = [
            (B(false), vec![B(false)], "already standing"),
            (B(false), vec![B(true)], "start sitting"),
            (B(true), vec![B(false)], "stand up"),
            (Null, vec![B(false)], "null isSit differs from false"),
        ];
        for (init_sit, args, label) in cases {
            let (cn, cl) = pair_runtimes(1);
            let setup = |c: &Runtime| {
                let u = make_base_unit(c);
                c.set(u.clone(), "isSit", init_sit.clone()).unwrap();
                c.set(u.clone(), "sitX", N(30.0)).unwrap();
                c.set(u.clone(), "sitY", N(36.0)).unwrap();
                c.set(u.clone(), "stayX", N(40.0)).unwrap();
                c.set(u.clone(), "stayY", N(60.0)).unwrap();
                u
            };
            let un = setup(&cn);
            let ul = setup(&cl);
            assert_same_result(
                &unit_sit(&cn, un.clone(), &args),
                &call_legacy(&cl, "Unit", "sit", ul.clone(), &args),
                label,
            );
            assert_eq!(
                snapshot_props(&cn, &un),
                snapshot_props(&cl, &ul),
                "{label}"
            );
        }
    }

    #[test]
    fn unit_collision_tile_matches_legacy() {
        let cases = [
            (
                false,
                1.0,
                false,
                false,
                true,
                false,
                false,
                N(0.0),
                "null tile",
            ),
            (
                true,
                0.0,
                false,
                false,
                true,
                false,
                false,
                N(0.0),
                "empty tile",
            ),
            (
                true,
                3.0,
                false,
                true,
                true,
                false,
                false,
                N(0.0),
                "transT soft tile",
            ),
            (
                true,
                1.0,
                false,
                false,
                true,
                false,
                false,
                N(0.0),
                "solid overlapping",
            ),
            (
                true,
                0.0,
                true,
                false,
                true,
                false,
                false,
                N(0.0),
                "shelf hit",
            ),
            (
                true,
                0.0,
                true,
                false,
                true,
                true,
                false,
                N(0.0),
                "shelf ignored when throu",
            ),
            (
                true,
                0.0,
                true,
                false,
                true,
                false,
                true,
                N(0.0),
                "shelf ignored when flying",
            ),
            (
                true,
                0.0,
                true,
                false,
                true,
                false,
                false,
                U,
                "shelf ignored when diagon U",
            ),
            (
                true,
                1.0,
                false,
                false,
                false,
                false,
                false,
                N(0.0),
                "non-overlapping",
            ),
        ];
        for (has_tile, phis, shelf, trans_t, overlap, throu, is_fly, diagon, label) in cases {
            let (cn, cl) = pair_runtimes(1);
            let setup = |c: &Runtime| {
                let u = make_base_unit(c);
                c.set(u.clone(), "transT", B(trans_t)).unwrap();
                c.set(u.clone(), "stay", B(true)).unwrap();
                c.set(u.clone(), "porog", N(10.0)).unwrap();
                c.set(u.clone(), "porog_jump", N(5.0)).unwrap();
                c.set(u.clone(), "throu", B(throu)).unwrap();
                c.set(u.clone(), "t_throw", N(0.0)).unwrap();
                c.set(u.clone(), "levit", B(false)).unwrap();
                c.set(u.clone(), "isFly", B(is_fly)).unwrap();
                c.set(u.clone(), "diagon", diagon.clone()).unwrap();
                let tile = if has_tile {
                    let (tx1, ty1, tx2, ty2) = if overlap {
                        (90.0, 195.0, 130.0, 220.0)
                    } else {
                        (200.0, 195.0, 240.0, 220.0)
                    };
                    c.object(&[
                        ("phis", N(phis)),
                        ("shelf", B(shelf)),
                        ("phX1", N(tx1)),
                        ("phY1", N(ty1)),
                        ("phX2", N(tx2)),
                        ("phY2", N(ty2)),
                    ])
                } else {
                    Null
                };
                (u, tile)
            };
            let (un, tn) = setup(&cn);
            let (ul, tl) = setup(&cl);
            assert_same_result(
                &unit_collision_tile(&cn, un, &[tn, N(0.0), N(0.0)]),
                &call_legacy(&cl, "Unit", "collisionTile", ul, &[tl, N(0.0), N(0.0)]),
                label,
            );
        }
    }

    #[test]
    fn unit_check_shelf_matches_legacy() {
        let cases = [
            (
                true,
                false,
                true,
                false,
                205.0,
                N(10.0),
                N(0.0),
                "dynamic shelf hit",
            ),
            (
                true,
                false,
                true,
                true,
                205.0,
                N(10.0),
                N(0.0),
                "static shelf hit",
            ),
            (
                true,
                true,
                true,
                false,
                205.0,
                N(10.0),
                N(0.0),
                "invisible shelf skipped",
            ),
            (
                true,
                false,
                true,
                false,
                205.0,
                N(2.0),
                N(0.0),
                "step too short",
            ),
            (
                false,
                false,
                true,
                false,
                205.0,
                N(10.0),
                N(0.0),
                "non-Box skipped",
            ),
        ];
        for (is_box, invis, shelf, b_stay, by1, step, off, label) in cases {
            let (cn, cl) = pair_runtimes(1);
            let setup = |c: &Runtime| {
                let b = if is_box {
                    c.instance("Box")
                } else {
                    c.instance("Unit")
                };
                c.set(b.clone(), "invis", B(invis)).unwrap();
                c.set(b.clone(), "shelf", B(shelf)).unwrap();
                c.set(b.clone(), "levit", B(false)).unwrap();
                c.set(b.clone(), "stay", B(b_stay)).unwrap();
                c.set(b.clone(), "X1", N(90.0)).unwrap();
                c.set(b.clone(), "X2", N(115.0)).unwrap();
                c.set(b.clone(), "Y1", N(by1)).unwrap();
                c.set(b.clone(), "mat", s("wood")).unwrap();
                c.set(b.clone(), "dy", N(1.0)).unwrap();
                c.set(b.clone(), "massa", N(3.0)).unwrap();
                c.set(b.clone(), "fixPlav", B(true)).unwrap();
                let loc = c.object(&[("objs", c.array(vec![b.clone()]))]);
                let u = make_base_unit(c);
                c.set(u.clone(), "loc", loc).unwrap();
                (u, b)
            };
            let (un, bn) = setup(&cn);
            let (ul, bl) = setup(&cl);
            assert_same_result(
                &unit_check_shelf(&cn, un.clone(), &[step.clone(), off.clone()]),
                &call_legacy(&cl, "Unit", "checkShelf", ul.clone(), &[step, off]),
                label,
            );
            assert_eq!(
                snapshot_props(&cn, &un),
                snapshot_props(&cl, &ul),
                "{label}"
            );
            assert_eq!(
                snapshot_props(&cn, &bn),
                snapshot_props(&cl, &bl),
                "{label}"
            );
        }
    }

    #[test]
    fn unit_visual_and_weapon_positions_match_legacy() {
        let (cn, cl) = pair_runtimes(1);
        let setup_blit = |c: &Runtime| {
            let u = make_base_unit(c);
            let rect = c.object(&[("x", N(0.0)), ("y", N(0.0))]);
            c.set(u.clone(), "blitRect", rect.clone()).unwrap();
            c.set(u.clone(), "blitX", N(32.0)).unwrap();
            c.set(u.clone(), "blitY", N(48.0)).unwrap();
            c.set(u.clone(), "visData", c.instance("BitmapData"))
                .unwrap();
            c.set(u.clone(), "blitData", c.instance("BitmapData"))
                .unwrap();
            c.set(u.clone(), "blitPoint", c.object(&[])).unwrap();
            (u, rect)
        };
        let (un, rn) = setup_blit(&cn);
        let (ul, rl) = setup_blit(&cl);
        clear_log();
        assert_same_result(
            &unit_blit(&cn, un, &[N(2.0), N(3.0)]),
            &Ok(U),
            "blit native",
        );
        let log_n = take_log();
        clear_log();
        assert_same_result(
            &call_legacy(&cl, "Unit", "blit", ul, &[N(2.0), N(3.0)]),
            &Ok(U),
            "blit legacy",
        );
        let log_l = take_log();
        assert_eq!(log_n, log_l);
        assert_eq!(snapshot_props(&cn, &rn), snapshot_props(&cl, &rl));

        // setVisPos
        for has_vis in [false, true] {
            let (cn, cl) = pair_runtimes(1);
            let setup = |c: &Runtime| {
                let u = make_base_unit(c);
                let vis = if has_vis { c.object(&[]) } else { Null };
                c.set(u.clone(), "vis", vis.clone()).unwrap();
                (u, vis)
            };
            let (un, vn) = setup(&cn);
            let (ul, vl) = setup(&cl);
            assert_same_result(
                &unit_set_vis_pos(&cn, un, &[]),
                &call_legacy(&cl, "Unit", "setVisPos", ul, &[]),
                "setVisPos",
            );
            assert_eq!(snapshot_props(&cn, &vn), snapshot_props(&cl, &vl));
        }

        // setHpbarPos
        for (boss, y, zoom) in [
            (true, 200.0, N(1.0)),
            (false, 200.0, N(1.5)),
            (false, 70.0, N(1.0)),
            (false, 200.0, Null),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let setup = |c: &Runtime| {
                let cam = c.object(&[("screenX", N(800.0))]);
                c.set(c.class("World"), "w", c.object(&[("cam", cam)]))
                    .unwrap();
                let u = make_base_unit(c);
                let hpbar = c.object(&[]);
                c.set(u.clone(), "boss", B(boss)).unwrap();
                c.set(u.clone(), "Y", N(y)).unwrap();
                c.set(u.clone(), "stayY", N(60.0)).unwrap();
                c.set(u.clone(), "hpbar", hpbar.clone()).unwrap();
                c.set(u.clone(), "loc", c.object(&[("zoom", zoom.clone())]))
                    .unwrap();
                (u, hpbar)
            };
            let (un, hn) = setup(&cn);
            let (ul, hl) = setup(&cl);
            assert_same_result(
                &unit_set_hpbar_pos(&cn, un, &[]),
                &call_legacy(&cl, "Unit", "setHpbarPos", ul, &[]),
                "setHpbarPos",
            );
            assert_eq!(snapshot_props(&cn, &hn), snapshot_props(&cl, &hl));
        }

        // setWeaponPos & setPunchWeaponPos
        for storona in [1.0, -1.0] {
            let (cn, cl) = pair_runtimes(1);
            let setup = |c: &Runtime| {
                let u = make_base_unit(c);
                c.set(u.clone(), "storona", N(storona)).unwrap();
                let wp = c.instance("WPunch");
                (u, wp)
            };
            let (un, wn) = setup(&cn);
            let (ul, wl) = setup(&cl);
            assert_same_result(
                &unit_set_weapon_pos(&cn, un.clone(), &[N(1.0)]),
                &call_legacy(&cl, "Unit", "setWeaponPos", ul.clone(), &[N(1.0)]),
                "setWeaponPos",
            );
            assert_eq!(snapshot_props(&cn, &un), snapshot_props(&cl, &ul));
            assert_same_result(
                &unit_set_punch_weapon_pos(&cn, un, std::slice::from_ref(&wn)),
                &call_legacy(
                    &cl,
                    "Unit",
                    "setPunchWeaponPos",
                    ul,
                    std::slice::from_ref(&wl),
                ),
                "setPunchWeaponPos",
            );
            assert_eq!(snapshot_props(&cn, &wn), snapshot_props(&cl, &wl));
        }
    }

    #[test]
    fn unit_rem_effect_and_set_skill_param_match_legacy() {
        let (cn, cl) = pair_runtimes(1);
        let setup_eff = |c: &Runtime| {
            let e1 = c.object(&[("id", s("burn"))]);
            let e2 = c.object(&[("id", s("poison"))]);
            let u = c.instance("Unit");
            c.set(u.clone(), "effects", c.array(vec![Null, e1, e2]))
                .unwrap();
            u
        };
        let un = setup_eff(&cn);
        let ul = setup_eff(&cl);
        clear_log();
        assert_same_result(
            &unit_rem_effect(&cn, un, &[s("burn")]),
            &Ok(U),
            "remEffect native",
        );
        let log_n = take_log();
        clear_log();
        assert_same_result(
            &call_legacy(&cl, "Unit", "remEffect", ul, &[s("burn")]),
            &Ok(U),
            "remEffect legacy",
        );
        assert_eq!(log_n, take_log());

        // setSkillParam covering null, res, add, mult, direct set, dop, vd, v<n>, missing prop.
        let xml_text = r#"<root>
            <sk tip="res" id="emp" v0="0.1" vd="0.05"/>
            <sk id="hp" ref="add" v0="10" v2="25"/>
            <sk id="dam" ref="mult" v0="1.2" dop="1" v3="1.5"/>
            <sk id="armor" v0="7"/>
            <sk id="nonexistent" ref="add" v0="99"/>
        </root>"#;
        let (cn, cl) = pair_runtimes(1);
        let setup_sk = |c: &Runtime| {
            let vulner = c.object(&[("emp", N(1.0))]);
            let u = c.instance("Unit");
            c.set(u.clone(), "vulner", vulner.clone()).unwrap();
            c.set(u.clone(), "hp", N(100.0)).unwrap();
            c.set(u.clone(), "dam", N(20.0)).unwrap();
            c.set(u.clone(), "armor", N(2.0)).unwrap();
            let xml = c.xml(xml_text).unwrap();
            (u, vulner, xml)
        };
        let (un, vn, xn) = setup_sk(&cn);
        let (ul, vl, xl) = setup_sk(&cl);
        assert_same_result(
            &unit_set_skill_param(&cn, un.clone(), &[xn, N(2.0), N(3.0)]),
            &call_legacy(
                &cl,
                "Unit",
                "setSkillParam",
                ul.clone(),
                &[xl, N(2.0), N(3.0)],
            ),
            "setSkillParam",
        );
        assert_eq!(snapshot_props(&cn, &un), snapshot_props(&cl, &ul));
        assert_eq!(snapshot_props(&cn, &vn), snapshot_props(&cl, &vl));
        assert_same_result(
            &unit_set_skill_param(&cn, un, &[Null, N(1.0)]),
            &call_legacy(&cl, "Unit", "setSkillParam", ul, &[Null, N(1.0)]),
            "setSkillParam null xml",
        );
    }

    #[test]
    fn unit_otbros_inc_stat_is_meet_listen_isrnd_match_legacy() {
        // otbros
        for (invul, knocked) in [(true, 1.0), (false, 1.0), (false, 10.0)] {
            let (cn, cl) = pair_runtimes(99);
            let setup = |c: &Runtime| {
                let u = make_base_unit(c);
                c.set(u.clone(), "invulner", B(invul)).unwrap();
                c.set(u.clone(), "knocked", N(knocked)).unwrap();
                let b = c.object(&[
                    ("knockx", N(3.0)),
                    ("knocky", N(-2.0)),
                    ("otbros", N(4.0)),
                    ("explRadius", N(0.0)),
                ]);
                (u, b)
            };
            let (un, bn) = setup(&cn);
            let (ul, bl) = setup(&cl);
            assert_same_result(
                &unit_otbros(&cn, un.clone(), &[bn]),
                &call_legacy(&cl, "Unit", "otbros", ul.clone(), &[bl]),
                "otbros",
            );
            assert_eq!(snapshot_props(&cn, &un), snapshot_props(&cl, &ul));
        }

        // incStat
        for (has_game, init_frag) in [(false, None), (true, None), (true, Some(3.0))] {
            let (cn, cl) = pair_runtimes(1);
            let setup = |c: &Runtime| {
                let triggers = c.object(&[]);
                if let Some(v) = init_frag {
                    c.set(triggers.clone(), "frag_raider", N(v)).unwrap();
                }
                let game = if has_game {
                    c.object(&[("triggers", triggers.clone())])
                } else {
                    Null
                };
                c.set(c.class("World"), "w", c.object(&[("game", game)]))
                    .unwrap();
                let u = c.instance("Unit");
                c.set(u.clone(), "id", s("raider")).unwrap();
                (u, triggers)
            };
            let (un, tn) = setup(&cn);
            let (ul, tl) = setup(&cl);
            assert_same_result(
                &unit_inc_stat(&cn, un, &[N(1.0)]),
                &call_legacy(&cl, "Unit", "incStat", ul, &[N(1.0)]),
                "incStat",
            );
            assert_eq!(snapshot_props(&cn, &tn), snapshot_props(&cl, &tl));
        }

        // isMeet
        for (same_loc, disabled, trig_dis, sost, same_obj) in [
            (true, false, false, 1.0, false),
            (false, false, false, 1.0, false),
            (true, true, false, 1.0, false),
            (true, false, true, 1.0, false),
            (true, false, false, 4.0, false),
            (true, false, false, 1.0, true),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let setup = |c: &Runtime| {
                let loc1 = c.object(&[]);
                let loc2 = c.object(&[]);
                let u = c.instance("Unit");
                c.set(u.clone(), "loc", loc1.clone()).unwrap();
                c.set(u.clone(), "disabled", B(false)).unwrap();
                c.set(u.clone(), "trigDis", B(false)).unwrap();
                c.set(u.clone(), "sost", N(1.0)).unwrap();
                let other = if same_obj {
                    u.clone()
                } else {
                    let o = c.instance("Unit");
                    c.set(o.clone(), "loc", if same_loc { loc1 } else { loc2 })
                        .unwrap();
                    c.set(o.clone(), "disabled", B(disabled)).unwrap();
                    c.set(o.clone(), "trigDis", B(trig_dis)).unwrap();
                    c.set(o.clone(), "sost", N(sost)).unwrap();
                    o
                };
                (u, other)
            };
            let (un, on) = setup(&cn);
            let (ul, ol) = setup(&cl);
            assert_same_result(
                &unit_is_meet(&cn, un, &[on]),
                &call_legacy(&cl, "Unit", "isMeet", ul, &[ol]),
                "isMeet",
            );
        }
        let (cn, cl) = pair_runtimes(1);
        assert_same_result(
            &unit_is_meet(&cn, cn.instance("Unit"), &[Null]),
            &call_legacy(&cl, "Unit", "isMeet", cl.instance("Unit"), &[Null]),
            "isMeet null",
        );

        // listen
        for (noise, is_player, other_x, other_y) in [
            (0.0, false, 120.0, 200.0),
            (100.0, true, 0.0, 0.0),
            (100.0, false, 130.0, 210.0),
            (100.0, false, 500.0, 200.0),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let setup = |c: &Runtime| {
                let u = make_base_unit(c);
                c.set(u.clone(), "ear", N(1.0)).unwrap();
                c.set(u.clone(), "rasst2", N(1600.0)).unwrap();
                c.set(u.clone(), "loc", c.object(&[("earMult", N(1.0))]))
                    .unwrap();
                let o = make_base_unit(c);
                c.set(o.clone(), "noise", N(noise)).unwrap();
                c.set(o.clone(), "player", B(is_player)).unwrap();
                c.set(o.clone(), "X", N(other_x)).unwrap();
                c.set(o.clone(), "Y", N(other_y)).unwrap();
                (u, o)
            };
            let (un, on) = setup(&cn);
            let (ul, ol) = setup(&cl);
            assert_same_result(
                &unit_listen(&cn, un, &[on]),
                &call_legacy(&cl, "Unit", "listen", ul, &[ol]),
                "listen",
            );
        }

        // isrnd
        for args in [vec![], vec![N(0.25)], vec![N(1.0)], vec![N(0.0)]] {
            let (cn, cl) = pair_runtimes(12345);
            let un = cn.instance("Unit");
            let ul = cl.instance("Unit");
            assert_same_result(
                &unit_isrnd(&cn, un, &args),
                &call_legacy(&cl, "Unit", "isrnd", ul, &args),
                "isrnd",
            );
        }
    }
}
