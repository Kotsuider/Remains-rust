//! Adapters for level-one routines otherwise implemented on typed simulation objects.
use super::{arg, arg_num, get_bool, get_num, is_nullish, set_prop};
use crate::{Result, Runtime, V, V::*, s};

pub(super) fn hole(c: &Runtime, tile: V, _: &[V]) -> Result<V> {
    let solid = get_num(c, &tile, "phis")? > 0.0;
    c.set(tile, "phis", N(0.0))?;
    Ok(B(solid))
}

pub(super) fn surface_y(c: &Runtime, tile: V, args: &[V]) -> Result<V> {
    let slope = get_num(c, &tile, "diagon")?;
    let top = get_num(c, &tile, "phY1")?;
    if slope == 0.0 {
        return Ok(N(top));
    }
    let bottom = get_num(c, &tile, "phY2")?;
    let left = get_num(c, &tile, "phX1")?;
    let right = get_num(c, &tile, "phX2")?;
    let x = arg_num(c, args, 0, f64::NAN);
    if x < left {
        return Ok(N(if slope > 0.0 { bottom } else { top }));
    }
    if x > right {
        return Ok(N(if slope > 0.0 { top } else { bottom }));
    }
    let distance = if slope > 0.0 { x - left } else { right - x };
    Ok(N(bottom - (bottom - top) * (distance / (right - left))))
}

pub(super) fn in_form(c: &Runtime, tile: V, args: &[V]) -> Result<V> {
    let form = arg(args, 0);
    if is_nullish(&form) {
        return Ok(U);
    }
    let copy = |from: &str, to: &str| -> Result<()> {
        let v = c.get(form.clone(), from)?;
        if c.truth(v.clone()) {
            set_prop(c, &tile, to, v)?;
        }
        Ok(())
    };
    if get_num(c, &form, "tip")? == 2.0 {
        copy("front", "back")?;
    } else {
        copy("front", "front")?;
        if get_bool(c, &form, "front")? && get_bool(c, &form, "rear")? {
            set_prop(c, &tile, "fRear", B(true))?;
        }
        copy("back", "zad")?;
    }
    if get_num(c, &form, "vid")? > 0.0 {
        let (layer, rear) = if get_num(c, &tile, "vid")? == 0.0 {
            ("vid", "vRear")
        } else {
            ("vid2", "v2Rear")
        };
        copy("vid", layer)?;
        if get_bool(c, &form, "rear")? {
            set_prop(c, &tile, rear, B(true))?;
        }
    }
    for field in ["mat", "hp", "thre", "lurk", "phis", "diagon", "stair"] {
        copy(field, field)?;
    }
    for flag in ["indestruct", "shelf"] {
        if get_bool(c, &form, flag)? {
            set_prop(c, &tile, flag, B(true))?;
        }
    }
    if get_num(c, &tile, "phis")? > 0.0 {
        set_prop(c, &tile, "opac", N(1.0))?;
    }
    Ok(U)
}

pub(super) fn distance_squared(c: &Runtime, obj: V, args: &[V]) -> Result<V> {
    let player = c.get(c.get(c.class("World"), "w")?, "gg")?;
    let provided = arg(args, 0);
    let target = if is_nullish(&provided) {
        player.clone()
    } else {
        provided
    };
    let fraction = if target == player { 0.75 } else { 0.5 };
    let dx = get_num(c, &target, "X")? - get_num(c, &obj, "X")?;
    let dy =
        get_num(c, &target, "Y")? - get_num(c, &target, "scY")? * fraction - get_num(c, &obj, "Y")?
            + get_num(c, &obj, "scY")? / 2.0;
    let mut dist = dx * dx + dy * dy;
    if dist.is_nan() {
        dist = -1.0;
    }
    set_prop(c, &obj, "rasst2", N(dist))?;
    Ok(N(dist))
}

pub(super) fn bullet_hit_default(_: &Runtime, _: V, _: &[V]) -> Result<V> {
    Ok(N(-1.0))
}

pub(super) fn set_coordinates(c: &Runtime, camera: V, args: &[V]) -> Result<V> {
    let display = arg(args, 0);
    let scale = get_num(c, &camera, "scaleV")?;
    for (axis, offset, index) in [("x", "vx", 1), ("y", "vy", 2)] {
        let pos = arg_num(c, args, index, f64::NAN) * scale + get_num(c, &camera, offset)?;
        set_prop(c, &display, axis, N(pos))?;
    }
    Ok(U)
}

pub(super) fn add_note(c: &Runtime, game: V, args: &[V]) -> Result<V> {
    let id = c.coerce(arg(args, 0), "String");
    let key = format!("note_{}", c.text(id.clone()));
    let triggers = c.get(game.clone(), "triggers")?;
    if !get_bool(c, &triggers, &key)? {
        c.set(triggers, &key, N(1.0))?;
        c.call(c.get(game, "notes")?, "push", vec![id])?;
    }
    Ok(U)
}

pub(super) fn command(c: &Runtime, obj: V, args: &[V]) -> Result<V> {
    if c.equal(arg(args, 0), s("show")) {
        let camera = c.get(c.get(c.class("World"), "w")?, "cam")?;
        set_prop(c, &camera, "showOn", B(true))?;
        set_prop(c, &camera, "showX", c.get(obj.clone(), "X")?)?;
        set_prop(c, &camera, "showY", c.get(obj, "Y")?)?;
    }
    Ok(U)
}

pub(super) fn limit_vector(c: &Runtime, _: V, args: &[V]) -> Result<V> {
    let v = arg(args, 0);
    let length = arg_num(c, args, 1, f64::NAN);
    let x = get_num(c, &v, "x")?;
    let y = get_num(c, &v, "y")?;
    let squared = x * x + y * y;
    if squared > length * length {
        let factor = length / squared.sqrt();
        set_prop(c, &v, "x", N(x * factor))?;
        set_prop(c, &v, "y", N(y * factor))?;
    }
    Ok(U)
}

// Obj inherits only field initialization from Pt. The default handlers are empty.
pub(super) fn empty(_: &Runtime, _: V, _: &[V]) -> Result<V> {
    Ok(U)
}
pub(super) fn save(_: &Runtime, _: V, _: &[V]) -> Result<V> {
    Ok(Null)
}

// @as3 ported fe.loc.Location.colorFilter | RGB multipliers for all named presets and the identity fallback.
pub fn color_filter(name: &str) -> [f64; 3] {
    match name {
        "green" => [0.8, 1.16, 0.8],
        "red" => [1.1, 0.9, 0.7],
        "fire" => [1.1, 0.7, 0.5],
        "lab" => [0.9, 1.1, 0.7],
        "black" => [0.5, 0.6, 0.7],
        "blue" => [0.8, 0.8, 1.16],
        "sky" => [0.85, 1.12, 1.12],
        "yellow" => [1.25, 1.2, 0.9],
        "purple" => [1.08, 0.8, 1.12],
        "pink" => [1.1, 0.9, 1.],
        "blood" => [1.08, 0.6, 0.6],
        "blood2" => [1., 0.1, 0.1],
        "dark" => [0.; 3],
        "mf" => [0.5, 0.5, 1.08],
        _ => [1.; 3],
    }
}

pub(super) fn transform(c: &Runtime, _: V, args: &[V]) -> Result<V> {
    let rgb = color_filter(&c.text(arg(args, 0)));
    Ok(c.native("ColorTransform", rgb.map(N).to_vec()))
}
