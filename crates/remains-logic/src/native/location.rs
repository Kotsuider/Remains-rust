//! Rewritten `Location` methods (migrated from `generated::block_05`).

use crate::native::{
    arg, arg_bool, arg_i32, arg_num, as_instance, get_bool, get_num, is_instance, is_nullish,
    set_prop, to_i32, to_u32,
};
use crate::{Result, Runtime, V, V::*, s};

const GRENADE_SLOTS: [&str; 10] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];

/// Check whether an entity AABB centered horizontally at `x` with bottom edge at `y`
/// overlaps any solid (`phis > 0`) cell in `grid`.
///
/// Mirrors `Location.collisionUnit` directly over `remains_data::Grid` without
/// allocating a `Runtime` or tile objects. `remains_data::CELL` equals `Tile.tileX`/`tileY`.
#[inline]
// @as3 ported fe.loc.Location.collisionUnit | Typed collision grid used by room transitions.
pub fn collision_unit_grid(
    grid: &remains_data::Grid,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) -> bool {
    use remains_data::{CELL, HEIGHT, WIDTH};
    let Some((cx0, cx1, cy0, cy1)) = cell_range(x, y, width, height, CELL, CELL) else {
        return false;
    };
    let min_x = cx0.max(0.0);
    let max_x = cx1.min((WIDTH - 1) as f64);
    let min_y = cy0.max(0.0);
    let max_y = cy1.min((HEIGHT - 1) as f64);
    if min_x > max_x || min_y > max_y {
        return false;
    }
    for cx in (min_x as usize)..=(max_x as usize) {
        for cy in (min_y as usize)..=(max_y as usize) {
            if grid.at(cx, cy).phis > 0 {
                return true;
            }
        }
    }
    false
}

/// Compute inclusive tile-index bounds `(cx0, cx1, cy0, cy1)` for an entity box,
/// returning `None` if either axis is empty or contains `NaN`.
#[inline]
fn cell_range(
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    tile_x: f64,
    tile_y: f64,
) -> Option<(f64, f64, f64, f64)> {
    let cx0 = ((x - width / 2.0) / tile_x).floor();
    let cx1 = ((x + width / 2.0) / tile_x).floor();
    if cx0.is_nan() || cx1.is_nan() || cx0 > cx1 {
        return None;
    }
    let cy0 = ((y - height) / tile_y).floor();
    let cy1 = (y / tile_y).floor();
    if cy0.is_nan() || cy1.is_nan() || cy0 > cy1 {
        return None;
    }
    Some((cx0, cx1, cy0, cy1))
}

/// Match AS3 `Math.min(a, b)` with `NaN` propagation.
#[inline]
fn as3_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.min(b)
    }
}

/// Test a random roll against `min(dif / denom, cap)`.
#[inline]
fn roll_capped(dif: f64, denom: f64, cap: f64, rng: f64) -> bool {
    rng < as3_min(dif / denom, cap)
}

/// Compute a random integer in `[min, max]` (inclusive) using a single RNG sample.
#[inline]
fn rand_range_inclusive(rng: f64, min: i32, max: i32) -> f64 {
    let min_f = min as f64;
    min_f + (rng * ((max as f64 - min_f) + 1.0)).floor()
}

/// Compute `int(Math.floor(rng * span + base))`.
#[inline]
fn rand_int_in(rng: f64, base: f64, span: f64) -> i32 {
    to_i32((rng * span + base).floor())
}

/// Test whether `(land_x + land_y) % 2 == 0`, preserving `NaN -> false`.
#[inline]
fn is_even_land_coords(land_x: f64, land_y: f64) -> bool {
    (land_x + land_y) % 2.0 == 0.0
}

/// Compute the inclusive loop span `(lo, hi)` for `setNoObj` along one axis.
#[inline]
fn set_no_obj_span(start: i32, delta: i32) -> Option<(i32, f64)> {
    if delta > 0 {
        Some((start, start as f64 + delta as f64))
    } else if delta < 0 {
        Some((start.wrapping_add(delta), start as f64))
    } else {
        None
    }
}

/// Compute the contour corner code for `Location.insKontur`.
#[inline]
fn contour_kind(a: bool, b: bool, inner: bool) -> i32 {
    match (a, b) {
        (true, true) => i32::from(!inner),
        (false, true) => 2,
        (true, false) => 3,
        (false, false) => 4,
    }
}

/// Test strict AABB overlap in negated separating-axis form to match AS3 `NaN` semantics.
#[inline]
fn rects_overlap_strict(a: (f64, f64, f64, f64), b: (f64, f64, f64, f64)) -> bool {
    !(a.0 >= b.2 || a.2 <= b.0 || a.1 >= b.3 || a.3 <= b.1)
}

/// Test whether `(dx, dy)` falls strictly inside the squared hearing radius scaled by `ear`.
#[inline]
fn in_hearing_range(dx: f64, dy: f64, radius_sq: f64, ear: f64) -> bool {
    dx * dx + dy * dy < radius_sq * ear * ear
}

/// Compute the alarm scatter span `min(radius / 2, 400)` while preserving `NaN`.
#[inline]
fn alarm_jitter_span(radius: f64) -> f64 {
    let half = radius / 2.0;
    if half > 400.0 { 400.0 } else { half }
}

/// Encode a tile visibility level into the ARGB alpha channel value for `setPixel32`.
#[inline]
fn light_alpha_pixel(visi: f64) -> f64 {
    ((1.0 - visi) * 255.0).floor() * 16_777_216.0
}

/// Format an `f64` coordinate as an AS3 array/object key, matching `Runtime::text(N(n))`.
#[inline]
fn num_key(n: f64) -> String {
    if n == 0.0 {
        "0".into()
    } else if n.is_infinite() {
        if n > 0.0 {
            "Infinity".into()
        } else {
            "-Infinity".into()
        }
    } else {
        n.to_string()
    }
}

/// Short-circuiting bounds check matching `x < 0 || x >= spaceX || y < 0 || y >= spaceY`.
#[inline]
fn is_out_of_bounds(c: &Runtime, me: &V, x: i32, y: i32) -> Result<bool> {
    if x < 0 {
        return Ok(true);
    }
    if x as f64 >= get_num(c, me, "spaceX")? {
        return Ok(true);
    }
    if y < 0 {
        return Ok(true);
    }
    Ok(y as f64 >= get_num(c, me, "spaceY")?)
}

/// Read `me.space[x][y]`.
#[inline]
fn get_tile_raw(c: &Runtime, me: &V, x: i32, y: i32) -> Result<V> {
    let space = c.get(me.clone(), "space")?;
    let col = c.get(space, &x.to_string())?;
    c.get(col, &y.to_string())
}

/// Read `(me.landX + me.landY) % 2 == 0`.
#[inline]
fn is_even_land(c: &Runtime, me: &V) -> Result<bool> {
    Ok(is_even_land_coords(
        get_num(c, me, "landX")?,
        get_num(c, me, "landY")?,
    ))
}

/// Call `tile.mainFrame(border)` when `tile.phis >= 1`.
#[inline]
fn update_border_tile(c: &Runtime, tile: V, border: &V) -> Result<()> {
    if get_num(c, &tile, "phis")? >= 1.0 {
        c.call(tile, "mainFrame", vec![border.clone()])?;
    }
    Ok(())
}

// @as3 ported fe.loc.Location.addPlayer | Register player and default pet on location.
pub(crate) fn location_add_player(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let player = arg(args, 0);
    set_prop(c, &me, "gg", player.clone())?;
    let units = c.get(me, "units")?;
    c.call(units.clone(), "push", vec![player.clone()])?;
    let defpet = c.get(player, "defpet")?;
    c.call(units, "push", vec![defpet])?;
    Ok(U)
}

// @as3 ported fe.loc.Location.addSignPost | Create and place a signpost MovieClip at tile coords.
pub(crate) fn location_add_sign_post(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let x = arg_i32(c, args, 0, 0);
    let y = arg_i32(c, args, 1, 0);
    let rotation = arg_i32(c, args, 2, 0);
    let sign_post = c.create("signPost", vec![])?;
    let tile_cls = c.class("Tile");
    let tile_x = get_num(c, &tile_cls, "tileX")?;
    let tile_y = get_num(c, &tile_cls, "tileY")?;
    set_prop(c, &sign_post, "x", N(x as f64 * tile_x))?;
    set_prop(c, &sign_post, "y", N(y as f64 * tile_y))?;
    set_prop(c, &sign_post, "rotation", N(rotation as f64))?;
    c.call(c.get(me, "signposts")?, "push", vec![sign_post])?;
    Ok(U)
}

// @as3 ported fe.loc.Location.addEnSpawn | Register an enemy spawn point in world or tile coordinates.
pub(crate) fn location_add_en_spawn(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let x = arg_num(c, args, 0, f64::NAN);
    let y = arg_num(c, args, 1, f64::NAN);
    let xml = args.get(2).cloned().unwrap_or(Null);
    let entry = c.create("Object", vec![])?;
    if c.truth(xml.clone()) {
        let raw_size = to_i32(get_num(c, &xml, "@size")?);
        let size = if raw_size <= 0 { 1 } else { raw_size };
        let tile_cls = c.class("Tile");
        let tile_x = get_num(c, &tile_cls, "tileX")?;
        let tile_y = get_num(c, &tile_cls, "tileY")?;
        set_prop(c, &entry, "x", N((x + 0.5 * size as f64) * tile_x))?;
        set_prop(c, &entry, "y", N((y + 1.0) * tile_y - 1.0))?;
    } else {
        set_prop(c, &entry, "x", N(x))?;
        set_prop(c, &entry, "y", N(y))?;
    }
    c.call(c.get(me, "enspawn")?, "push", vec![entry])?;
    Ok(U)
}

// @as3 ported fe.loc.Location.setNoObj | Mark horizontal and vertical tile spans as unplaceable.
pub(crate) fn location_set_no_obj(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let x = arg_i32(c, args, 0, 0);
    let y = arg_i32(c, args, 1, 0);
    let dx = arg_i32(c, args, 2, 0);
    let dy = arg_i32(c, args, 3, 0);

    let mut space_opt: Option<V> = None;
    let mut load_space = || -> Result<V> {
        if let Some(s) = &space_opt {
            return Ok(s.clone());
        }
        let s = c.get(me.clone(), "space")?;
        space_opt = Some(s.clone());
        Ok(s)
    };

    if let Some((mut ix, hi)) = set_no_obj_span(x, dx) {
        let space = load_space()?;
        let y_key = y.to_string();
        while (ix as f64) <= hi {
            c.tick()?;
            let col = c.get(space.clone(), &ix.to_string())?;
            let tile = c.get(col, &y_key)?;
            set_prop(c, &tile, "place", B(false))?;
            ix = ix.wrapping_add(1);
        }
    }

    if let Some((mut iy, hi)) = set_no_obj_span(y, dy) {
        let space = load_space()?;
        let col = c.get(space, &x.to_string())?;
        while (iy as f64) <= hi {
            c.tick()?;
            let tile = c.get(col.clone(), &iy.to_string())?;
            set_prop(c, &tile, "place", B(false))?;
            iy = iy.wrapping_add(1);
        }
    }

    Ok(U)
}

// @as3 ported fe.loc.Location.mainFrame | Update border tiles along all four room edges.
pub(crate) fn location_main_frame(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut border = s("A");
    let land = c.get(me.clone(), "land")?;
    if c.truth(land.clone()) {
        let act = c.get(land, "act")?;
        if c.truth(act.clone()) {
            border = c.coerce(c.get(act, "border")?, "String");
        }
    }

    let space_x = get_num(c, &me, "spaceX")?;
    let mut space_opt: Option<V> = None;
    if space_x > 0.0 {
        let space = c.get(me.clone(), "space")?;
        let space_y = get_num(c, &me, "spaceY")?;
        let bottom_key = num_key(space_y - 1.0);
        let mut x = 0.0_f64;
        while x < space_x {
            c.tick()?;
            let col = c.get(space.clone(), &num_key(x))?;
            update_border_tile(c, c.get(col.clone(), "0")?, &border)?;
            update_border_tile(c, c.get(col, &bottom_key)?, &border)?;
            x += 1.0;
        }
        space_opt = Some(space);
    }

    let space_y = get_num(c, &me, "spaceY")?;
    if space_y > 0.0 {
        let space = match space_opt {
            Some(s) => s,
            None => c.get(me.clone(), "space")?,
        };
        let left_col = c.get(space.clone(), "0")?;
        let right_key = num_key(get_num(c, &me, "spaceX")? - 1.0);
        let right_col = c.get(space, &right_key)?;
        let mut y = 0.0_f64;
        while y < space_y {
            c.tick()?;
            let y_key = num_key(y);
            update_border_tile(c, c.get(left_col.clone(), &y_key)?, &border)?;
            update_border_tile(c, c.get(right_col.clone(), &y_key)?, &border)?;
            y += 1.0;
        }
    }

    Ok(U)
}

// @as3 ported fe.loc.Location.setKolEn | Roll enemy spawn counts for a slot or global spawner.
pub(crate) fn location_set_kol_en(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let slot = arg_i32(c, args, 0, 0);
    let min = arg_i32(c, args, 1, 0);
    let max = arg_i32(c, args, 2, 0);
    let extra = arg_i32(c, args, 3, 0);
    if slot == -1 {
        let count = rand_range_inclusive(c.random(), min, max);
        set_prop(c, &me, "kolEnSpawn", N(count))?;
    } else {
        let kol_en = c.get(me, "kolEn")?;
        let key = slot.to_string();
        let count = rand_range_inclusive(c.random(), min, max);
        set_prop(c, &kol_en, &key, N(count))?;
        if extra > 0 && c.random() < 0.2 {
            let old = get_num(c, &kol_en, &key)?;
            set_prop(c, &kol_en, &key, N(old + extra as f64))?;
        }
    }
    Ok(U)
}

// @as3 ported fe.loc.Location.randomUnit | Pick a random enemy or trap archetype for this location.
pub(crate) fn location_random_unit(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let choice = c.coerce(arg(args, 0), "String");
    let water_only = arg_bool(c, args, 1, false);
    let S(kind) = choice else {
        return Ok(s(""));
    };

    let unit = match kind.as_str() {
        "enl2" => {
            let biom = get_num(c, &me, "biom")?;
            if biom == 10.0 {
                "stabpon"
            } else {
                match get_num(c, &me, "tipEnemy")? {
                    0.0 => "zombie",
                    2.0 => {
                        let dif = get_num(c, &me, "locDifLevel")?;
                        if biom == 2.0 && dif >= 12.0 && roll_capped(dif, 100.0, 0.15, c.random()) {
                            "eqd"
                        } else if dif >= 5.0 && c.random() < 0.1 {
                            "landturret"
                        } else if dif >= 6.0 && roll_capped(dif, 40.0, 0.3, c.random()) {
                            "gutsy"
                        } else if dif >= 2.0 && roll_capped(dif, 10.0, 0.5, c.random()) {
                            "protect"
                        } else {
                            "robot"
                        }
                    }
                    3.0 => "slaver",
                    4.0 => "merc",
                    5.0 => "alicorn",
                    6.0 => "zebra",
                    7.0 => {
                        if c.random() < 0.4 {
                            if c.random() < 0.5 { "gutsy" } else { "protect" }
                        } else {
                            "ranger"
                        }
                    }
                    8.0 => {
                        if c.random() < 0.75 {
                            "zombie"
                        } else {
                            "necros"
                        }
                    }
                    9.0 => {
                        if c.random() < 0.1 {
                            "hellhound"
                        } else if c.random() < 0.07 {
                            "landturret"
                        } else {
                            "encl"
                        }
                    }
                    10.0 => "hellhound",
                    11.0 => {
                        if c.random() < 0.3 {
                            "hellhound"
                        } else {
                            "encl"
                        }
                    }
                    _ => "raider",
                }
            }
        }
        "enl1" => {
            let biom = get_num(c, &me, "biom")?;
            if biom == 10.0 || biom == 11.0 {
                return Ok(s(""));
            }
            if (biom == 1.0 || biom == 5.0) && water_only {
                "fish"
            } else if biom == 5.0 {
                if c.random() < 0.3 { "scorp3" } else { "slime" }
            } else if biom == 6.0 {
                "roller"
            } else {
                let tip = get_num(c, &me, "tipEnemy")?;
                if (tip == 2.0 && get_num(c, &me, "locDifLevel")? >= 4.0)
                    || tip == 7.0
                    || tip == 9.0
                    || tip == 10.0
                {
                    if is_even_land(c, &me)? {
                        "roller"
                    } else {
                        "msp"
                    }
                } else if tip == 0.0 || tip == 5.0 || tip == 6.0 {
                    let dif = get_num(c, &me, "locDifLevel")?;
                    let mut picked = if dif >= 2.0 && roll_capped(dif, 30.0, 0.5, c.random()) {
                        "scorp"
                    } else if is_even_land(c, &me)? {
                        "slime"
                    } else {
                        "ant"
                    };
                    if biom == 1.0 && c.random() < 0.25 {
                        picked = "rat";
                    }
                    picked
                } else {
                    let dif = get_num(c, &me, "locDifLevel")?;
                    if dif >= 2.0 && roll_capped(dif, 30.0, 0.5, c.random()) {
                        "molerat"
                    } else if c.random() < 0.6 {
                        "tarakan"
                    } else {
                        "rat"
                    }
                }
            }
        }
        "enc1" => {
            let biom = get_num(c, &me, "biom")?;
            if biom == 10.0 {
                "turret"
            } else if (biom == 1.0 || biom == 5.0) && water_only {
                "fish"
            } else if biom == 5.0 {
                if is_even_land(c, &me)? {
                    "bloodwing"
                } else {
                    "slime"
                }
            } else if biom == 6.0 || biom == 4.0 {
                "cturret"
            } else {
                let tip = get_num(c, &me, "tipEnemy")?;
                if tip == 0.0 || tip == 5.0 || tip == 6.0 {
                    if biom == 1.0 && c.random() < 0.6 {
                        "slime"
                    } else {
                        "bloodwing"
                    }
                } else {
                    "turret"
                }
            }
        }
        "enf1" => {
            let biom = get_num(c, &me, "biom")?;
            if biom == 10.0 {
                return Ok(s(""));
            }
            if (biom == 1.0 || biom == 5.0) && water_only {
                "fish"
            } else if biom == 5.0 {
                "bloat"
            } else {
                let tip = get_num(c, &me, "tipEnemy")?;
                if tip == 0.0 || tip == 5.0 {
                    "bloat"
                } else if (tip == 1.0 || tip == 3.0 || tip == 4.0 || tip == 6.0)
                    && get_num(c, &me, "locDifLevel")? >= 3.0
                {
                    "vortex"
                } else if tip == 2.0 && get_num(c, &me, "locDifLevel")? >= 3.0 {
                    "spritebot"
                } else if tip == 11.0
                    || tip == 7.0
                    || tip == 9.0
                    || tip == 10.0
                    || (tip == 2.0
                        && get_num(c, &me, "locDifLevel")? > 10.0
                        && roll_capped(get_num(c, &me, "locDifLevel")?, 40.0, 0.5, c.random()))
                {
                    "dron"
                } else {
                    ""
                }
            }
        }
        "lov" => {
            let biom = get_num(c, &me, "biom")?;
            if biom == 10.0 || biom == 11.0 {
                return Ok(s(""));
            }
            if biom == 5.0 {
                "slmine"
            } else {
                let tip = get_num(c, &me, "tipEnemy")?;
                if tip == 0.0 {
                    if is_even_land(c, &me)? {
                        "slmine"
                    } else {
                        "trap"
                    }
                } else if (tip == 1.0 || tip == 3.0 || tip == 4.0 || tip == 6.0)
                    && is_even_land(c, &me)?
                {
                    if get_num(c, &me, "locDifLevel")? >= 10.0 && c.random() < 0.5 {
                        "trridge"
                    } else if c.random() < 0.5 {
                        "trplate"
                    } else {
                        "trcans"
                    }
                } else if ((biom == 2.0 && tip == 2.0) || tip == 7.0 || tip == 9.0)
                    && is_even_land(c, &me)?
                {
                    "trlaser"
                } else {
                    "mine"
                }
            }
        }
        _ => "",
    };

    Ok(s(unit))
}

// @as3 ported fe.loc.Location.randomCid | Pick a random subtype/variant ID for a unit or mine archetype.
pub(crate) fn location_random_cid(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let choice = c.coerce(arg(args, 0), "String");
    let S(kind) = choice else {
        return Ok(Null);
    };

    let cid = match kind.as_str() {
        "raider" => {
            let dif = get_num(c, &me, "locDifLevel")?;
            let span = if dif >= 5.0 {
                9.0
            } else if dif >= 2.0 {
                5.0
            } else {
                2.0
            };
            rand_int_in(c.random(), 1.0, span)
        }
        "slaver" => {
            let dif = get_num(c, &me, "locDifLevel")?;
            let span = if dif >= 18.0 {
                6.0
            } else if dif >= 15.0 {
                5.0
            } else {
                4.0
            };
            rand_int_in(c.random(), 1.0, span)
        }
        "zebra" => {
            let dif = get_num(c, &me, "locDifLevel")?;
            let span = if dif >= 15.0 { 4.0 } else { 2.0 };
            let mut val = rand_int_in(c.random(), 1.0, span);
            if dif >= 25.0 && c.random() < 0.1 {
                val = 5;
            }
            val
        }
        "ranger" => {
            let act = c.get(c.get(me.clone(), "land")?, "act")?;
            if get_num(c, &act, "conf")? == 7.0 {
                rand_int_in(c.random(), 1.0, 3.0)
            } else if get_num(c, &me, "landY")? == 0.0 {
                1
            } else {
                rand_int_in(c.random(), 1.0, 2.0)
            }
        }
        "merc" => {
            let dif = get_num(c, &me, "locDifLevel")?;
            if dif >= 19.0 {
                rand_int_in(c.random(), 1.0, 5.0)
            } else if dif >= 15.0 && c.random() > 0.5 {
                rand_int_in(c.random(), 1.0, 4.0)
            } else {
                rand_int_in(c.random(), 1.0, 2.0)
            }
        }
        "encl" => rand_int_in(c.random(), 1.0, 4.0),
        "protect" | "gutsy" => i32::from(get_num(c, &me, "tipEnemy")? == 7.0),
        "dron" => {
            if get_num(c, &me, "tipEnemy")? == 9.0 {
                rand_int_in(c.random(), 1.0, 4.0).min(3)
            } else {
                rand_int_in(c.random(), 1.0, 2.0)
            }
        }
        "roller" => {
            if get_num(c, &me, "biom")? == 6.0 {
                2
            } else {
                1
            }
        }
        "zombie" => {
            let biom = get_num(c, &me, "biom")?;
            if biom == 5.0 {
                if get_num(c, &me, "locDifLevel")? >= 20.0 && c.random() < 0.1 {
                    9
                } else {
                    rand_int_in(c.random(), 5.0, 4.0)
                }
            } else {
                let dif = get_num(c, &me, "locDifLevel")?;
                if biom >= 1.0 && dif >= 8.0 {
                    rand_int_in(c.random(), 0.0, 7.0)
                } else if dif >= 5.0 {
                    rand_int_in(c.random(), 0.0, 5.0)
                } else if dif >= 2.0 {
                    rand_int_in(c.random(), 0.0, 4.0)
                } else {
                    0
                }
            }
        }
        "alicorn" => rand_int_in(c.random(), 1.0, 3.0),
        "hellhound" => 1,
        "bloat" => {
            if get_num(c, &me, "biom")? == 5.0 {
                rand_int_in(c.random(), 4.0, 3.0)
            } else {
                let dif = get_num(c, &me, "locDifLevel")?;
                if dif >= 10.0 {
                    rand_int_in(c.random(), 0.0, 5.0)
                } else if dif >= 4.0 {
                    rand_int_in(c.random(), 0.0, 4.0)
                } else if dif >= 2.0 {
                    rand_int_in(c.random(), 0.0, 3.0)
                } else {
                    0
                }
            }
        }
        "ant" => {
            let biom = get_num(c, &me, "biom")?;
            let dif = get_num(c, &me, "locDifLevel")?;
            if biom >= 1.0 && dif >= 6.0 {
                rand_int_in(c.random(), 1.0, 3.0)
            } else if dif >= 3.0 {
                rand_int_in(c.random(), 1.0, 2.0)
            } else {
                1
            }
        }
        "fish" => {
            if get_num(c, &me, "biom")? == 5.0 {
                3
            } else {
                rand_int_in(c.random(), 1.0, 2.0)
            }
        }
        "slime" => {
            if get_num(c, &me, "biom")? == 5.0 {
                2
            } else {
                0
            }
        }
        "slmine" => {
            if get_num(c, &me, "biom")? == 5.0 {
                12
            } else {
                10
            }
        }
        "bloodwing" => {
            if get_num(c, &me, "biom")? == 5.0 {
                2
            } else {
                1
            }
        }
        "scorp" => {
            let n = if get_num(c, &me, "locDifLevel")? >= 5.0 {
                rand_int_in(c.random(), 1.0, 2.0)
            } else {
                1
            };
            return Ok(S(format!("scorp{n}")));
        }
        "mine" => {
            let biom = get_num(c, &me, "biom")?;
            if biom == 4.0 {
                return Ok(s("plamine"));
            }
            if biom == 2.0 && roll_capped(get_num(c, &me, "locDifLevel")?, 20.0, 0.4, c.random()) {
                return Ok(s("plamine"));
            }
            if roll_capped(get_num(c, &me, "locDifLevel")?, 20.0, 0.75, c.random()) {
                return Ok(s("mine"));
            }
            return Ok(s("hmine"));
        }
        _ => return Ok(Null),
    };

    Ok(S(cid.to_string()))
}

// @as3 ported fe.loc.Location.resetUnits | Filter location units list to keep only active units.
pub(crate) fn location_reset_units(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let units = c.get(me.clone(), "units")?;
    let is_act = c.get(me.clone(), "isAct")?;
    let filtered = c.call(units, "filter", vec![is_act])?;
    set_prop(c, &me, "units", filtered)?;
    Ok(U)
}

// @as3 ported fe.loc.Location.isAct | Return whether a unit is active (pets always active, else sost < 4).
pub(crate) fn location_is_act(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let unit = arg(args, 0);
    if is_nullish(&unit) {
        return Ok(B(false));
    }
    if is_instance(c, &unit, "UnitPet") {
        return Ok(B(true));
    }
    Ok(B(get_num(c, &unit, "sost")? < 4.0))
}

// @as3 ported fe.loc.Location.getTile | Return the tile at grid indices or fallback sentinel tile.
pub(crate) fn location_get_tile(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let x = arg_i32(c, args, 0, 0);
    let y = arg_i32(c, args, 1, 0);
    if is_out_of_bounds(c, &me, x, y)? {
        return c.get(me, "otstoy");
    }
    let tile = get_tile_raw(c, &me, x, y)?;
    Ok(as_instance(c, &tile, "Tile"))
}

// @as3 ported fe.loc.Location.getAbsTile | Return the tile at world pixel coordinates or fallback tile.
pub(crate) fn location_get_abs_tile(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let x = arg_i32(c, args, 0, 0);
    let y = arg_i32(c, args, 1, 0);
    if x < 0 {
        return c.get(me, "otstoy");
    }
    let tile_cls = c.class("Tile");
    let tile_x = get_num(c, &tile_cls, "tileX")?;
    if x as f64 >= get_num(c, &me, "spaceX")? * tile_x || y < 0 {
        return c.get(me, "otstoy");
    }
    let tile_y = get_num(c, &tile_cls, "tileY")?;
    if y as f64 >= get_num(c, &me, "spaceY")? * tile_y {
        return c.get(me, "otstoy");
    }
    let gx = (x as f64 / tile_x).floor();
    let gy = (y as f64 / tile_y).floor();
    let col = c.get(c.get(me, "space")?, &num_key(gx))?;
    let tile = c.get(col, &num_key(gy))?;
    Ok(as_instance(c, &tile, "Tile"))
}

// @as3 ported fe.loc.Location.collisionUnit | Check whether a unit bounding box intersects any solid tile.
pub(crate) fn location_collision_unit(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let x = arg_num(c, args, 0, f64::NAN);
    let y = arg_num(c, args, 1, f64::NAN);
    let width = arg_num(c, args, 2, 0.0);
    let height = arg_num(c, args, 3, 0.0);
    let tile_cls = c.class("Tile");
    let tile_x = get_num(c, &tile_cls, "tileX")?;
    let cx0 = ((x - width / 2.0) / tile_x).floor();
    let cx1 = ((x + width / 2.0) / tile_x).floor();
    if cx0.is_nan() || cx1.is_nan() || cx0 > cx1 {
        return Ok(B(false));
    }
    let tile_y = get_num(c, &tile_cls, "tileY")?;
    let cy0 = ((y - height) / tile_y).floor();
    let cy1 = (y / tile_y).floor();

    let mut space_opt: Option<V> = None;
    let mut cx = cx0;
    while cx <= cx1 {
        c.tick()?;
        if cy0 <= cy1 {
            let mut col_opt: Option<V> = None;
            let mut cy = cy0;
            while cy <= cy1 {
                c.tick()?;
                if cx >= 0.0
                    && cx < get_num(c, &me, "spaceX")?
                    && cy >= 0.0
                    && cy < get_num(c, &me, "spaceY")?
                {
                    let col = match &col_opt {
                        Some(col) => col.clone(),
                        None => {
                            let space = match &space_opt {
                                Some(s) => s.clone(),
                                None => {
                                    let s = c.get(me.clone(), "space")?;
                                    space_opt = Some(s.clone());
                                    s
                                }
                            };
                            let col = c.get(space, &num_key(cx))?;
                            col_opt = Some(col.clone());
                            col
                        }
                    };
                    let tile = c.get(col, &num_key(cy))?;
                    if get_num(c, &tile, "phis")? > 0.0 {
                        return Ok(B(true));
                    }
                }
                cy += 1.0;
            }
        }
        cx += 1.0;
    }
    Ok(B(false))
}

// @as3 ported fe.loc.Location.insKontur | Classify contour corner orientation code from neighbor flags.
pub(crate) fn location_ins_kontur(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let a = arg_bool(c, args, 0, false);
    let b = arg_bool(c, args, 1, false);
    let inner = arg_bool(c, args, 2, false);
    Ok(N(contour_kind(a, b, inner) as f64))
}

// @as3 ported fe.loc.Location.uslKontur | Test whether a cell is out of bounds, solid wall, or has a door.
pub(crate) fn location_usl_kontur(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let x = arg_i32(c, args, 0, 0);
    let y = arg_i32(c, args, 1, 0);
    if is_out_of_bounds(c, &me, x, y)? {
        return Ok(B(true));
    }
    let tile = get_tile_raw(c, &me, x, y)?;
    Ok(B(
        c.equal(c.get(tile.clone(), "phis")?, N(1.0)) || !c.equal(c.get(tile, "door")?, Null)
    ))
}

// @as3 ported fe.loc.Location.uslPontur | Test whether a cell is out of bounds, has a back wall, or has a shelf.
pub(crate) fn location_usl_pontur(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let x = arg_i32(c, args, 0, 0);
    let y = arg_i32(c, args, 1, 0);
    if is_out_of_bounds(c, &me, x, y)? {
        return Ok(B(true));
    }
    let tile = get_tile_raw(c, &me, x, y)?;
    Ok(B(
        !c.equal(c.get(tile.clone(), "back")?, s("")) || get_num(c, &tile, "shelf")? > 0.0
    ))
}

// @as3 ported fe.loc.Location.uslBontur | Test whether a cell matches back wall filter, is solid, or has a shelf.
pub(crate) fn location_usl_bontur(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let x = arg_i32(c, args, 0, 0);
    let y = arg_i32(c, args, 1, 0);
    let back_filter = c.coerce(args.get(2).cloned().unwrap_or_else(|| s("")), "String");
    let any_back = arg_bool(c, args, 3, false);
    if is_out_of_bounds(c, &me, x, y)? {
        return Ok(B(true));
    }
    let tile = get_tile_raw(c, &me, x, y)?;
    let back = c.get(tile.clone(), "back")?;
    Ok(B(c.equal(back.clone(), back_filter)
        || (any_back && !c.equal(back, s("")))
        || c.equal(c.get(tile.clone(), "phis")?, N(1.0))
        || get_num(c, &tile, "shelf")? > 0.0))
}

// @as3 ported fe.loc.Location.testTile | Test whether a tile is clear of obstacles and living solid units.
pub(crate) fn location_test_tile(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let tile = arg(args, 0);
    if get_num(c, &tile, "phis")? > 0.0
        || !c.equal(c.get(tile.clone(), "stair")?, N(0.0))
        || !c.equal(c.get(tile.clone(), "water")?, N(0.0))
        || get_bool(c, &tile, "door")?
    {
        return Ok(B(false));
    }

    let units = c.items(c.get(me, "units")?, true)?;
    let mut tile_rect: Option<(f64, f64, f64, f64)> = None;
    for unit in units {
        if is_nullish(&unit) {
            continue;
        }
        let as_unit = as_instance(c, &unit, "Unit");
        if c.equal(c.get(as_unit, "sost")?, N(4.0)) || get_bool(c, &unit, "transT")? {
            continue;
        }
        let rect = match tile_rect {
            Some(r) => r,
            None => {
                let tile_cls = c.class("Tile");
                let tile_x = get_num(c, &tile_cls, "tileX")?;
                let tile_y = get_num(c, &tile_cls, "tileY")?;
                let tx = get_num(c, &tile, "X")?;
                let ty = get_num(c, &tile, "Y")?;
                let r = (
                    tx * tile_x,
                    ty * tile_y,
                    (tx + 1.0) * tile_x,
                    (ty + 1.0) * tile_y,
                );
                tile_rect = Some(r);
                r
            }
        };
        let x1 = get_num(c, &unit, "X1")?;
        let x2 = get_num(c, &unit, "X2")?;
        let y1 = get_num(c, &unit, "Y1")?;
        let y2 = get_num(c, &unit, "Y2")?;
        if rects_overlap_strict((x1, y1, x2, y2), rect) {
            return Ok(B(false));
        }
    }
    Ok(B(true))
}

// @as3 ported fe.loc.Location.drawMapObj | Rasterize an object's footprint onto a minimap bitmap.
pub(crate) fn location_draw_map_obj(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let bitmap = arg(args, 0);
    let obj = arg(args, 1);
    let color = N(to_u32(arg_num(c, args, 2, f64::NAN)) as f64);

    let world = c.class("World");
    let land = c.get(me.clone(), "land")?;
    let base_x =
        (get_num(c, &me, "landX")? - get_num(c, &land, "minLocX")?) * get_num(c, &world, "cellsX")?;
    let tile_x = get_num(c, &world, "tileX")?;
    let px0 = base_x + (get_num(c, &obj, "X1")? / tile_x + 0.5).floor();
    let px1 = base_x + (get_num(c, &obj, "X2")? / tile_x - 0.5).floor();
    if px0.is_nan() || px1.is_nan() || px0 > px1 {
        return Ok(U);
    }

    let base_y =
        (get_num(c, &me, "landY")? - get_num(c, &land, "minLocY")?) * get_num(c, &world, "cellsY")?;
    let tile_y = get_num(c, &world, "tileY")?;
    let py0 = base_y + (get_num(c, &obj, "Y1")? / tile_y + 0.4).floor();
    let py1 = base_y + (get_num(c, &obj, "Y2")? / tile_y - 0.5).floor();

    let mut px = px0;
    while px <= px1 {
        c.tick()?;
        let mut py = py0;
        while py <= py1 {
            c.tick()?;
            c.call(
                bitmap.clone(),
                "setPixel",
                vec![N(px), N(py), color.clone()],
            )?;
            py += 1.0;
        }
        px += 1.0;
    }
    Ok(U)
}

// @as3 ported fe.loc.Location.budilo | Alert nearby idle units within hearing range of a noise point.
pub(crate) fn location_budilo(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let x = arg_num(c, args, 0, f64::NAN);
    let y = arg_num(c, args, 1, f64::NAN);
    let radius = arg_num(c, args, 2, 1000.0);
    let exclude = args.get(3).cloned().unwrap_or(Null);

    let ear_mult = get_num(c, &me, "earMult")?;
    let radius_sq = radius * radius * ear_mult * ear_mult;
    let jitter = alarm_jitter_span(radius);

    for unit in c.items(c.get(me, "units")?, true)? {
        if !c.truth(unit.clone())
            || c.equal(unit.clone(), exclude.clone())
            || !c.equal(c.get(unit.clone(), "sost")?, N(1.0))
            || get_bool(c, &unit, "unres")?
        {
            continue;
        }
        let dx = get_num(c, &unit, "X")? - x;
        let dy = get_num(c, &unit, "Y")? - y;
        let ear = get_num(c, &unit, "ear")?;
        if in_hearing_range(dx, dy, radius_sq, ear) {
            let ax = x + (c.random() - 0.5) * jitter;
            let ay = y + (c.random() - 0.5) * jitter;
            c.call(unit, "alarma", vec![N(ax), N(ay)])?;
        }
    }
    Ok(U)
}

// @as3 ported fe.loc.Location.electroCheck | Recompute maximum active electro damage from closed boxes.
pub(crate) fn location_electro_check(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut max_dam = 0.0_f64;
    set_prop(c, &me, "electroDam", N(0.0))?;
    for obj in c.items(c.get(me.clone(), "objs")?, true)? {
        if is_instance(c, &obj, "Box") {
            let dam = get_num(c, &obj, "electroDam")?;
            if dam > max_dam {
                let inter = c.get(obj, "inter")?;
                if !get_bool(c, &inter, "open")? {
                    max_dam = dam;
                }
            }
        }
    }
    if max_dam > 0.0 {
        set_prop(c, &me, "electroDam", N(max_dam))?;
    }
    Ok(U)
}

// @as3 ported fe.loc.Location.robocellActivate | Trigger robot generation on all robocell interactables.
pub(crate) fn location_robocell_activate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    for obj in c.items(c.get(me, "objs")?, true)? {
        let inter = c.get(obj, "inter")?;
        if c.truth(inter.clone()) && c.equal(c.get(inter.clone(), "allact")?, s("robocell")) {
            c.call(inter, "genRobot", vec![])?;
        }
    }
    Ok(U)
}

// @as3 ported fe.loc.Location.lighting2 | Step interior tile visibility and write updated alpha pixels.
pub(crate) fn location_lighting2(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if !get_bool(c, &me, "active")? {
        return Ok(U);
    }
    let relight_t = get_num(c, &me, "relight_t")?;
    set_prop(c, &me, "relight_t", N(relight_t - 1.0))?;

    let space_x = get_num(c, &me, "spaceX")?;
    let mut space_opt: Option<V> = None;
    let mut light_bmp_opt: Option<V> = None;

    let mut x = 1.0_f64;
    while x < space_x {
        c.tick()?;
        let space_y = get_num(c, &me, "spaceY")?;
        let mut col_opt: Option<V> = None;
        let mut y = 1.0_f64;
        while y < space_y {
            c.tick()?;
            let col = match &col_opt {
                Some(col) => col.clone(),
                None => {
                    let space = match &space_opt {
                        Some(s) => s.clone(),
                        None => {
                            let s = c.get(me.clone(), "space")?;
                            space_opt = Some(s.clone());
                            s
                        }
                    };
                    let col = c.get(space, &num_key(x))?;
                    col_opt = Some(col.clone());
                    col
                }
            };
            let tile = c.get(col, &num_key(y))?;
            if !c.equal(c.get(tile.clone(), "visi")?, c.get(tile.clone(), "t_visi")?) {
                let bmp = match &light_bmp_opt {
                    Some(b) => b.clone(),
                    None => {
                        let grafon = c.get(me.clone(), "grafon")?;
                        let b = c.get(grafon, "lightBmp")?;
                        light_bmp_opt = Some(b.clone());
                        b
                    }
                };
                let new_visi = c.num(c.call(tile, "updVisi", vec![])?);
                let pixel = light_alpha_pixel(new_visi);
                c.call(bmp, "setPixel32", vec![N(x), N(y + 1.0), N(pixel)])?;
            }
            y += 1.0;
        }
        x += 1.0;
    }
    Ok(U)
}

// @as3 ported fe.loc.Location.showSign | Toggle visibility on all signposts and store sign_vis state.
pub(crate) fn location_show_sign(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let visible = arg_bool(c, args, 0, false);
    for sign in c.items(c.get(me.clone(), "signposts")?, true)? {
        set_prop(c, &sign, "visible", B(visible))?;
    }
    set_prop(c, &me, "sign_vis", B(visible))?;
    Ok(U)
}

// @as3 ported fe.loc.Location.newGrenade | Store grenade in slot 0 or all empty slots 1..10.
pub(crate) fn location_new_grenade(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let grenade = arg(args, 0);
    let grenades = c.get(me, "grenades")?;
    if is_nullish(&c.get(grenades.clone(), GRENADE_SLOTS[0])?) {
        set_prop(c, &grenades, GRENADE_SLOTS[0], grenade)?;
    } else {
        for &slot in &GRENADE_SLOTS[1..] {
            c.tick()?;
            if is_nullish(&c.get(grenades.clone(), slot)?) {
                set_prop(c, &grenades, slot, grenade.clone())?;
            }
        }
    }
    Ok(U)
}

// @as3 ported fe.loc.Location.remGrenade | Clear grenade from slot 0 or all matching slots 1..10.
pub(crate) fn location_rem_grenade(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let grenade = arg(args, 0);
    let grenades = c.get(me, "grenades")?;
    if c.equal(c.get(grenades.clone(), GRENADE_SLOTS[0])?, grenade.clone()) {
        set_prop(c, &grenades, GRENADE_SLOTS[0], Null)?;
    } else {
        for &slot in &GRENADE_SLOTS[1..] {
            c.tick()?;
            if c.equal(c.get(grenades.clone(), slot)?, grenade.clone()) {
                set_prop(c, &grenades, slot, Null)?;
            }
        }
    }
    Ok(U)
}

// @as3 ported fe.loc.Location.lighting | Raycast tile visibility from an origin point and update `lightBmp`.
pub(crate) fn location_lighting(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    if !get_bool(c, &me, "active")? {
        return Ok(U);
    }
    let mut ox = arg_i32(c, args, 0, -10_000) as f64;
    let mut oy = arg_i32(c, args, 1, -10_000) as f64;
    let mut dist_inner = arg_i32(c, args, 2, -1) as f64;
    let mut dist_outer = arg_i32(c, args, 3, -1) as f64;
    if dist_inner < 0.0 {
        dist_inner = get_num(c, &me, "lDist1")?;
    }
    if dist_outer < 0.0 {
        dist_outer = get_num(c, &me, "lDist2")?;
    }
    if ox == -10_000.0 {
        let gg = c.get(me.clone(), "gg")?;
        ox = get_num(c, &gg, "X")? + get_num(c, &gg, "storona")? * 12.0;
        oy = get_num(c, &gg, "Y1")? + get_num(c, &gg, "stayY")? * 0.247;
    }
    set_prop(c, &me, "relight_t", N(10.0))?;

    let space_x = get_num(c, &me, "spaceX")? as i32;
    let space_y = get_num(c, &me, "spaceY")? as i32;
    let ret_dark = get_bool(c, &me, "retDark")?;
    let opac_water = get_num(c, &me, "opacWater")?;
    let space = c.get(me.clone(), "space")?;
    let tile_cls = c.class("Tile");
    let tile_x = get_num(c, &tile_cls, "tileX")?;
    let tile_y = get_num(c, &tile_cls, "tileY")?;
    let light_bmp = c.get(c.get(me.clone(), "grafon")?, "lightBmp")?;
    let direct_bmp = matches!(light_bmp, Id(id) if {
        let rows = c.rows.borrow();
        rows.get(id).is_some_and(|r| r.class == "BitmapData" && !r.props.contains_key("setPixel32"))
    });
    let outer_sq = dist_outer * dist_outer;
    let span = dist_outer - dist_inner;

    let write_light_px = |cx: i32, cy: i32, tile: &V| -> Result<()> {
        let mut visi = get_num(c, tile, "visi")? + 0.1;
        let t_visi = get_num(c, tile, "t_visi")?;
        if visi > t_visi {
            visi = t_visi;
        }
        set_prop(c, tile, "visi", N(visi))?;
        let pixel = light_alpha_pixel(visi);
        if direct_bmp && let Id(bmp_id) = light_bmp {
            c.write_pixel(bmp_id, cx, cy + 1, pixel as i64 as u32, true);
        } else {
            c.call(
                light_bmp.clone(),
                "setPixel32",
                vec![N(cx as f64), N((cy + 1) as f64), N(pixel)],
            )?;
        }
        Ok(())
    };

    for cx in 1..space_x {
        let col_arr = c.get(space.clone(), &cx.to_string())?;
        for cy in 1..space_y {
            c.tick()?;
            let tile = c.get(col_arr.clone(), &cy.to_string())?;
            let visi = get_num(c, &tile, "visi")?;
            if !ret_dark && visi >= 1.0 {
                continue;
            }
            let dx = cx as f64 * tile_x - ox;
            let mut dy = cy as f64 * tile_y - oy;
            let dist_sq = dx * dx + dy * dy;
            if dist_sq >= outer_sq {
                if ret_dark {
                    let t_visi = get_num(c, &tile, "t_visi")?;
                    if t_visi > 0.0 {
                        set_prop(c, &tile, "t_visi", N((t_visi - 0.025).max(0.0)))?;
                        write_light_px(cx, cy, &tile)?;
                    }
                }
                continue;
            }
            let dist = dist_sq.sqrt();
            let mut target = if dist <= dist_inner {
                1.0
            } else {
                (dist_outer - dist) / span
            };
            if dx.abs() == dy.abs() {
                dy += 1.0;
            }
            let (sx, sy, steps) = if dx.abs() >= dy.abs() {
                let sx = if dx > 0.0 { tile_x } else { -tile_x };
                let sy = if dx > 0.0 {
                    dy / dx * tile_y
                } else {
                    -dy / dx * tile_y
                };
                (sx, sy, (dx / sx) as i32)
            } else {
                let sy = if dy > 0.0 { tile_y } else { -tile_y };
                let sx = if dy > 0.0 {
                    dx / dy * tile_x
                } else {
                    -dx / dy * tile_x
                };
                (sx, sy, (dy / sy) as i32)
            };
            for s in 1..=steps {
                let sample = location_get_abs_tile(
                    c,
                    me.clone(),
                    &[N(ox + s as f64 * sx), N(oy + s as f64 * sy)],
                )?;
                let mut opac = get_num(c, &sample, "opac")?;
                if opac_water > 0.0 && get_num(c, &sample, "water")? > 0.0 && opac_water > opac {
                    opac = opac_water;
                }
                if opac > 0.0 {
                    target -= opac;
                    if target <= 0.0 {
                        target = 0.0;
                        break;
                    }
                }
            }
            let target = target.min(1.0);
            if target > visi + 0.01 {
                set_prop(c, &tile, "t_visi", N(target))?;
                write_light_px(cx, cy, &tile)?;
            } else if ret_dark && target < visi - 0.01 {
                let next = (get_num(c, &tile, "t_visi")? - 0.025).max(target);
                set_prop(c, &tile, "t_visi", N(next))?;
                write_light_px(cx, cy, &tile)?;
            }
        }
    }
    Ok(U)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native::test_util::{
        assert_same_prop, assert_same_result, call_legacy, snapshot_props,
    };

    fn test_host(c: &Runtime, obj: V, name: &str, args: &[V]) -> Result<V> {
        if name == "new" && c.class_name(obj.clone()) == "signPost" {
            return Ok(c.instance("MovieClip"));
        }
        let log = c.get(obj.clone(), "$calls")?;
        let log = if matches!(log, U) {
            let a = c.array(vec![]);
            set_prop(c, &obj, "$calls", a.clone())?;
            a
        } else {
            log
        };
        let args_desc = args
            .iter()
            .map(|v| format!("{v:?}"))
            .collect::<Vec<_>>()
            .join(",");
        c.call(log, "push", vec![S(format!("{name}({args_desc})"))])?;
        Ok(U)
    }

    fn make_pair(seed: u64) -> ((Runtime, V), (Runtime, V)) {
        let cn = Runtime::new(seed, test_host);
        let cl = Runtime::new(seed, test_host);
        let ln = cn.instance("Location");
        let ll = cl.instance("Location");
        for (c, loc) in [(&cn, &ln), (&cl, &ll)] {
            for key in ["units", "objs", "signposts", "enspawn", "kolEn", "grenades"] {
                set_prop(c, loc, key, c.array(vec![])).unwrap();
            }
        }
        ((cn, ln), (cl, ll))
    }

    fn make_grid_loc(c: &Runtime, w: usize, h: usize) -> (V, Vec<Vec<V>>) {
        let loc = c.instance("Location");
        set_prop(c, &loc, "spaceX", N(w as f64)).unwrap();
        set_prop(c, &loc, "spaceY", N(h as f64)).unwrap();
        let mut cols = Vec::with_capacity(w);
        let mut raw_cols = Vec::with_capacity(w);
        for x in 0..w {
            let mut col = Vec::with_capacity(h);
            for y in 0..h {
                let t = c.instance("Tile");
                set_prop(c, &t, "X", N(x as f64)).unwrap();
                set_prop(c, &t, "Y", N(y as f64)).unwrap();
                col.push(t);
            }
            cols.push(c.array(col.clone()));
            raw_cols.push(col);
        }
        set_prop(c, &loc, "space", c.array(cols)).unwrap();
        let otstoy = c.instance("Tile");
        set_prop(c, &otstoy, "tag", s("otstoy")).unwrap();
        set_prop(c, &loc, "otstoy", otstoy).unwrap();
        (loc, raw_cols)
    }

    #[test]
    fn pure_helpers() {
        assert_eq!(
            cell_range(20.0, 20.0, 0.0, 0.0, 40.0, 40.0),
            Some((0.0, 0.0, 0.0, 0.0))
        );
        assert_eq!(cell_range(f64::NAN, 20.0, 10.0, 10.0, 40.0, 40.0), None);
        assert_eq!(
            cell_range(20.0, 20.0, -10.0, 10.0, 40.0, 40.0),
            Some((0.0, 0.0, 0.0, 0.0))
        );
        assert_eq!(cell_range(20.0, 20.0, -100.0, 10.0, 40.0, 40.0), None);
        assert_eq!(cell_range(20.0, 20.0, 10.0, -100.0, 40.0, 40.0), None);

        assert!(as3_min(f64::NAN, 1.0).is_nan());
        assert!(as3_min(1.0, f64::NAN).is_nan());
        assert_eq!(as3_min(0.5, 0.2), 0.2);

        assert!(roll_capped(10.0, 20.0, 0.4, 0.39));
        assert!(!roll_capped(10.0, 20.0, 0.4, 0.4));
        assert!(!roll_capped(f64::NAN, 20.0, 0.4, 0.0));

        assert_eq!(rand_range_inclusive(0.0, 2, 5), 2.0);
        assert_eq!(rand_range_inclusive(0.999, 2, 5), 5.0);
        assert_eq!(rand_int_in(0.5, 1.0, 4.0), 3);

        assert!(is_even_land_coords(1.0, 3.0));
        assert!(!is_even_land_coords(1.0, 2.0));
        assert!(!is_even_land_coords(f64::NAN, 2.0));

        assert_eq!(set_no_obj_span(5, 0), None);
        assert_eq!(set_no_obj_span(5, 3), Some((5, 8.0)));
        assert_eq!(set_no_obj_span(5, -3), Some((2, 5.0)));

        assert_eq!(contour_kind(true, true, true), 0);
        assert_eq!(contour_kind(true, true, false), 1);
        assert_eq!(contour_kind(false, true, false), 2);
        assert_eq!(contour_kind(true, false, false), 3);
        assert_eq!(contour_kind(false, false, false), 4);

        assert!(rects_overlap_strict(
            (0.0, 0.0, 10.0, 10.0),
            (5.0, 5.0, 15.0, 15.0)
        ));
        assert!(!rects_overlap_strict(
            (0.0, 0.0, 10.0, 10.0),
            (10.0, 0.0, 20.0, 10.0)
        ));
        assert!(rects_overlap_strict(
            (f64::NAN, 0.0, 10.0, 10.0),
            (0.0, 0.0, 10.0, 10.0)
        ));

        assert!(in_hearing_range(3.0, 4.0, 36.0, 1.0));
        assert!(!in_hearing_range(3.0, 4.0, 25.0, 1.0));
        assert_eq!(alarm_jitter_span(1000.0), 400.0);
        assert_eq!(alarm_jitter_span(200.0), 100.0);
        assert!(alarm_jitter_span(f64::NAN).is_nan());

        assert_eq!(light_alpha_pixel(0.0), 255.0 * 16_777_216.0);
        assert_eq!(light_alpha_pixel(1.0), 0.0);
        assert_eq!(num_key(-0.0), "0");
        assert_eq!(num_key(f64::INFINITY), "Infinity");
        assert_eq!(num_key(f64::NEG_INFINITY), "-Infinity");
    }

    #[test]
    fn test_collision_unit_grid_matches_runtime() {
        let mut grid = remains_data::Grid::default();
        grid.0[0].phis = 1; // (0, 0)
        grid.0[10].phis = 2; // (10, 0)
        grid.0[remains_data::WIDTH * 5 + 7].phis = 1; // (7, 5)
        grid.0[remains_data::WIDTH * (remains_data::HEIGHT - 1) + (remains_data::WIDTH - 1)].phis =
            1;

        let c = Runtime::new(1, test_host);
        let loc = c.location(&grid).unwrap();

        let cases = [
            (20.0, 20.0, 0.0, 0.0),
            (20.0, 20.0, 10.0, 10.0),
            (60.0, 60.0, 10.0, 10.0),
            (40.0, 20.0, 2.0, 2.0),
            (40.0, 20.0, 0.0, 0.0),
            (420.0, 20.0, 10.0, 10.0),
            (300.0, 220.0, 20.0, 20.0),
            (300.0, 219.0, 20.0, 10.0),
            (-10.0, 20.0, 5.0, 5.0),
            (-1.0, 20.0, 10.0, 10.0),
            (
                remains_data::WIDTH as f64 * remains_data::CELL - 1.0,
                remains_data::HEIGHT as f64 * remains_data::CELL - 1.0,
                4.0,
                4.0,
            ),
            (
                remains_data::WIDTH as f64 * remains_data::CELL + 20.0,
                20.0,
                10.0,
                10.0,
            ),
            (f64::NAN, 20.0, 10.0, 10.0),
            (20.0, f64::NAN, 10.0, 10.0),
            (20.0, 20.0, f64::NAN, 10.0),
            (20.0, 20.0, -20.0, 10.0),
            (20.0, 20.0, 10.0, -20.0),
            (20.0, 20.0, 100.0, 100.0),
        ];

        for (x, y, w, h) in cases {
            let fast = collision_unit_grid(&grid, x, y, w, h);
            let args = [N(x), N(y), N(w), N(h)];
            let native = location_collision_unit(&c, loc.clone(), &args);
            let legacy = call_legacy(&c, "Location", "collisionUnit", loc.clone(), &args);
            assert_same_result(&native, &legacy, "collisionUnit");
            assert_eq!(
                native.unwrap(),
                B(fast),
                "grid mismatch for ({x}, {y}, {w}, {h})"
            );
        }
    }

    #[test]
    fn test_add_player() {
        let ((cn, ln), (cl, ll)) = make_pair(1);
        let pn = cn.instance("UnitPlayer");
        let pet_n = cn.instance("UnitPet");
        set_prop(&cn, &pn, "defpet", pet_n.clone()).unwrap();
        let pl = cl.instance("UnitPlayer");
        let pet_l = cl.instance("UnitPet");
        set_prop(&cl, &pl, "defpet", pet_l.clone()).unwrap();

        let r_n = location_add_player(&cn, ln.clone(), std::slice::from_ref(&pn));
        let r_l = call_legacy(
            &cl,
            "Location",
            "addPlayer",
            ll.clone(),
            std::slice::from_ref(&pl),
        );
        assert_same_result(&r_n, &r_l, "addPlayer");
        assert_same_prop(&cn, &ln, &cl, &ll, "gg", "addPlayer");
        let un = cn.items(cn.get(ln, "units").unwrap(), true).unwrap();
        let ul = cl.items(cl.get(ll, "units").unwrap(), true).unwrap();
        assert_eq!(un, vec![pn, pet_n]);
        assert_eq!(ul, vec![pl, pet_l]);
    }

    #[test]
    fn test_add_sign_post() {
        let ((cn, ln), (cl, ll)) = make_pair(2);
        let args = [N(3.0), N(5.0), N(90.0)];
        let r_n = location_add_sign_post(&cn, ln.clone(), &args);
        let r_l = call_legacy(&cl, "Location", "addSignPost", ll.clone(), &args);
        assert_same_result(&r_n, &r_l, "addSignPost");
        let sn = cn.items(cn.get(ln, "signposts").unwrap(), true).unwrap();
        let sl = cl.items(cl.get(ll, "signposts").unwrap(), true).unwrap();
        assert_eq!(sn.len(), 1);
        assert_eq!(snapshot_props(&cn, &sn[0]), snapshot_props(&cl, &sl[0]));
    }

    #[test]
    fn test_add_en_spawn() {
        let ((cn, ln), (cl, ll)) = make_pair(3);
        let xml_n = cn.xml("<spawn size='0'/>").unwrap();
        let xml_l = cl.xml("<spawn size='0'/>").unwrap();
        let xml2_n = cn.xml("<spawn size='3'/>").unwrap();
        let xml2_l = cl.xml("<spawn size='3'/>").unwrap();

        for (an, al) in [
            (vec![N(10.0), N(20.0)], vec![N(10.0), N(20.0)]),
            (vec![N(2.0), N(4.0), xml_n], vec![N(2.0), N(4.0), xml_l]),
            (vec![N(2.0), N(4.0), xml2_n], vec![N(2.0), N(4.0), xml2_l]),
        ] {
            let rn = location_add_en_spawn(&cn, ln.clone(), &an);
            let rl = call_legacy(&cl, "Location", "addEnSpawn", ll.clone(), &al);
            assert_same_result(&rn, &rl, "addEnSpawn");
        }
        let en = cn.items(cn.get(ln, "enspawn").unwrap(), true).unwrap();
        let el = cl.items(cl.get(ll, "enspawn").unwrap(), true).unwrap();
        assert_eq!(en.len(), 3);
        for (a, b) in en.iter().zip(el.iter()) {
            assert_eq!(snapshot_props(&cn, a), snapshot_props(&cl, b));
        }
    }

    #[test]
    fn test_set_no_obj() {
        let cn = Runtime::new(4, test_host);
        let cl = Runtime::new(4, test_host);
        let (ln, tn) = make_grid_loc(&cn, 6, 6);
        let (ll, tl) = make_grid_loc(&cl, 6, 6);

        for args in [
            [N(1.0), N(1.0), N(2.0), N(2.0)],
            [N(4.0), N(4.0), N(-2.0), N(-2.0)],
            [N(2.0), N(2.0), N(0.0), N(0.0)],
        ] {
            let rn = location_set_no_obj(&cn, ln.clone(), &args);
            let rl = call_legacy(&cl, "Location", "setNoObj", ll.clone(), &args);
            assert_same_result(&rn, &rl, "setNoObj");
        }
        for x in 0..6 {
            for y in 0..6 {
                assert_eq!(
                    snapshot_props(&cn, &tn[x][y]),
                    snapshot_props(&cl, &tl[x][y])
                );
            }
        }
    }

    #[test]
    fn test_main_frame() {
        for has_land in [false, true] {
            let cn = Runtime::new(5, test_host);
            let cl = Runtime::new(5, test_host);
            let (ln, tn) = make_grid_loc(&cn, 3, 3);
            let (ll, tl) = make_grid_loc(&cl, 3, 3);
            for (x, y) in [(0, 0), (1, 0), (2, 2), (0, 1)] {
                set_prop(&cn, &tn[x][y], "phis", N(1.0)).unwrap();
                set_prop(&cl, &tl[x][y], "phis", N(1.0)).unwrap();
            }
            if has_land {
                for (c, loc) in [(&cn, &ln), (&cl, &ll)] {
                    let land = c.object(&[]);
                    let act = c.object(&[("border", s("B"))]);
                    set_prop(c, &land, "act", act).unwrap();
                    set_prop(c, loc, "land", land).unwrap();
                }
            }
            let rn = location_main_frame(&cn, ln.clone(), &[]);
            let rl = call_legacy(&cl, "Location", "mainFrame", ll.clone(), &[]);
            assert_same_result(&rn, &rl, "mainFrame");
            for x in 0..3 {
                for y in 0..3 {
                    assert_eq!(
                        snapshot_props(&cn, &tn[x][y]),
                        snapshot_props(&cl, &tl[x][y])
                    );
                }
            }
        }
    }

    #[test]
    fn test_set_kol_en() {
        let ((cn, ln), (cl, ll)) = make_pair(42);
        for args in [
            vec![N(-1.0), N(2.0), N(5.0)],
            vec![N(0.0), N(1.0), N(3.0), N(2.0)],
            vec![N(1.0), N(0.0), N(4.0), N(1.0)],
            vec![N(2.0), N(3.0), N(3.0), N(0.0)],
        ] {
            let rn = location_set_kol_en(&cn, ln.clone(), &args);
            let rl = call_legacy(&cl, "Location", "setKolEn", ll.clone(), &args);
            assert_same_result(&rn, &rl, "setKolEn");
        }
        assert_same_prop(&cn, &ln, &cl, &ll, "kolEnSpawn", "setKolEn");
        let kn = cn.get(ln, "kolEn").unwrap();
        let kl = cl.get(ll, "kolEn").unwrap();
        assert_eq!(snapshot_props(&cn, &kn), snapshot_props(&cl, &kl));
    }

    #[test]
    fn test_random_unit_and_cid() {
        let kinds = ["enl2", "enl1", "enc1", "enf1", "lov", "unknown"];
        let cid_kinds = [
            "raider",
            "slaver",
            "zebra",
            "ranger",
            "merc",
            "encl",
            "protect",
            "gutsy",
            "dron",
            "roller",
            "zombie",
            "alicorn",
            "hellhound",
            "bloat",
            "ant",
            "fish",
            "slime",
            "slmine",
            "bloodwing",
            "scorp",
            "mine",
            "unknown",
        ];

        for seed in [1u64, 7, 99] {
            for biom in [0.0, 1.0, 2.0, 4.0, 5.0, 6.0, 10.0, 11.0] {
                for tip in [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0] {
                    for dif in [1.0, 3.0, 5.0, 12.0, 20.0, 26.0] {
                        let ((cn, ln), (cl, ll)) = make_pair(seed);
                        for (c, loc) in [(&cn, &ln), (&cl, &ll)] {
                            set_prop(c, loc, "biom", N(biom)).unwrap();
                            set_prop(c, loc, "tipEnemy", N(tip)).unwrap();
                            set_prop(c, loc, "locDifLevel", N(dif)).unwrap();
                            set_prop(c, loc, "landX", N(tip)).unwrap();
                            set_prop(c, loc, "landY", N(biom)).unwrap();
                            let land = c.object(&[]);
                            let act = c.object(&[("conf", N(if tip == 7.0 { 7.0 } else { 0.0 }))]);
                            set_prop(c, &land, "act", act).unwrap();
                            set_prop(c, loc, "land", land).unwrap();
                        }
                        for kind in kinds {
                            for water in [false, true] {
                                let args = [s(kind), B(water)];
                                let rn = location_random_unit(&cn, ln.clone(), &args);
                                let rl =
                                    call_legacy(&cl, "Location", "randomUnit", ll.clone(), &args);
                                assert_same_result(
                                    &rn,
                                    &rl,
                                    &format!("randomUnit({kind},{biom},{tip},{dif},{water})"),
                                );
                            }
                        }
                        for kind in cid_kinds {
                            let args = [s(kind)];
                            let rn = location_random_cid(&cn, ln.clone(), &args);
                            let rl = call_legacy(&cl, "Location", "randomCid", ll.clone(), &args);
                            assert_same_result(
                                &rn,
                                &rl,
                                &format!("randomCid({kind},{biom},{tip},{dif})"),
                            );
                        }
                    }
                }
            }
        }
        let ((cn, ln), (cl, ll)) = make_pair(11);
        assert_same_result(
            &location_random_unit(&cn, ln.clone(), &[Null]),
            &call_legacy(&cl, "Location", "randomUnit", ll.clone(), &[Null]),
            "randomUnit(null)",
        );
        assert_same_result(
            &location_random_cid(&cn, ln, &[U]),
            &call_legacy(&cl, "Location", "randomCid", ll, &[U]),
            "randomCid(undef)",
        );
    }

    #[test]
    fn test_reset_units_and_is_act() {
        let ((cn, ln), (cl, ll)) = make_pair(9);
        for (c, loc) in [(&cn, &ln), (&cl, &ll)] {
            let alive = c.instance("Unit");
            set_prop(c, &alive, "sost", N(1.0)).unwrap();
            let dead = c.instance("Unit");
            set_prop(c, &dead, "sost", N(4.0)).unwrap();
            let pet = c.instance("UnitPet");
            set_prop(c, &pet, "sost", N(9.0)).unwrap();
            assert_same_result(
                &location_is_act(c, loc.clone(), &[Null]),
                &call_legacy(c, "Location", "isAct", loc.clone(), &[Null]),
                "isAct(null)",
            );
            assert_same_result(
                &location_is_act(c, loc.clone(), std::slice::from_ref(&pet)),
                &call_legacy(
                    c,
                    "Location",
                    "isAct",
                    loc.clone(),
                    std::slice::from_ref(&pet),
                ),
                "isAct(pet)",
            );
            assert_same_result(
                &location_is_act(c, loc.clone(), std::slice::from_ref(&alive)),
                &call_legacy(
                    c,
                    "Location",
                    "isAct",
                    loc.clone(),
                    std::slice::from_ref(&alive),
                ),
                "isAct(alive)",
            );
            assert_same_result(
                &location_is_act(c, loc.clone(), std::slice::from_ref(&dead)),
                &call_legacy(
                    c,
                    "Location",
                    "isAct",
                    loc.clone(),
                    std::slice::from_ref(&dead),
                ),
                "isAct(dead)",
            );
            set_prop(c, loc, "units", c.array(vec![Null, alive, dead, pet])).unwrap();
        }
        let rn = location_reset_units(&cn, ln.clone(), &[]);
        let rl = call_legacy(&cl, "Location", "resetUnits", ll.clone(), &[]);
        assert_same_result(&rn, &rl, "resetUnits");
        let un = cn.items(cn.get(ln, "units").unwrap(), true).unwrap();
        let ul = cl.items(cl.get(ll, "units").unwrap(), true).unwrap();
        assert_eq!(un.len(), 2);
        assert_eq!(ul.len(), 2);
        assert_eq!(cn.class_name(un[0].clone()), "Unit");
        assert_eq!(cn.class_name(un[1].clone()), "UnitPet");
    }

    #[test]
    fn test_tile_access_and_contours() {
        let cn = Runtime::new(12, test_host);
        let cl = Runtime::new(12, test_host);
        let (ln, tn) = make_grid_loc(&cn, 4, 4);
        let (ll, tl) = make_grid_loc(&cl, 4, 4);
        for (tiles, c) in [(&tn, &cn), (&tl, &cl)] {
            set_prop(c, &tiles[1][2], "phis", N(1.0)).unwrap();
            set_prop(c, &tiles[1][2], "door", c.object(&[])).unwrap();
            set_prop(c, &tiles[2][1], "back", s("wood")).unwrap();
            set_prop(c, &tiles[2][2], "shelf", N(1.0)).unwrap();
        }

        for args in [
            [N(-1.0), N(0.0)],
            [N(4.0), N(0.0)],
            [N(0.0), N(-1.0)],
            [N(0.0), N(4.0)],
            [N(1.0), N(2.0)],
            [N(2.0), N(1.0)],
            [N(2.0), N(2.0)],
            [N(0.0), N(0.0)],
        ] {
            let tn_res = location_get_tile(&cn, ln.clone(), &args);
            let tl_res = call_legacy(&cl, "Location", "getTile", ll.clone(), &args);
            assert_eq!(
                snapshot_props(&cn, &tn_res.unwrap()),
                snapshot_props(&cl, &tl_res.unwrap())
            );
            assert_same_result(
                &location_usl_kontur(&cn, ln.clone(), &args),
                &call_legacy(&cl, "Location", "uslKontur", ll.clone(), &args),
                "uslKontur",
            );
            assert_same_result(
                &location_usl_pontur(&cn, ln.clone(), &args),
                &call_legacy(&cl, "Location", "uslPontur", ll.clone(), &args),
                "uslPontur",
            );
            for (back, any) in [(s("wood"), false), (s("stone"), true), (Null, true)] {
                let bargs = [args[0].clone(), args[1].clone(), back, B(any)];
                assert_same_result(
                    &location_usl_bontur(&cn, ln.clone(), &bargs),
                    &call_legacy(&cl, "Location", "uslBontur", ll.clone(), &bargs),
                    "uslBontur",
                );
            }
        }

        for args in [
            [N(-1.0), N(10.0)],
            [N(160.0), N(10.0)],
            [N(45.0), N(85.0)],
            [N(0.0), N(159.0)],
        ] {
            let an = location_get_abs_tile(&cn, ln.clone(), &args).unwrap();
            let al = call_legacy(&cl, "Location", "getAbsTile", ll.clone(), &args).unwrap();
            assert_eq!(snapshot_props(&cn, &an), snapshot_props(&cl, &al));
        }

        for a in [false, true] {
            for b in [false, true] {
                for inner in [false, true] {
                    let args = [B(a), B(b), B(inner)];
                    assert_same_result(
                        &location_ins_kontur(&cn, ln.clone(), &args),
                        &call_legacy(&cl, "Location", "insKontur", ll.clone(), &args),
                        "insKontur",
                    );
                }
            }
        }
    }

    #[test]
    fn test_test_tile() {
        let cn = Runtime::new(13, test_host);
        let cl = Runtime::new(13, test_host);
        let (ln, tn) = make_grid_loc(&cn, 3, 3);
        let (ll, tl) = make_grid_loc(&cl, 3, 3);

        for (c, loc, tiles) in [(&cn, &ln, &tn), (&cl, &ll, &tl)] {
            set_prop(c, &tiles[0][0], "phis", N(1.0)).unwrap();
            set_prop(c, &tiles[0][1], "stair", N(1.0)).unwrap();
            set_prop(c, &tiles[0][2], "water", N(1.0)).unwrap();
            set_prop(c, &tiles[1][0], "door", c.object(&[])).unwrap();

            let blocker = c.instance("Unit");
            set_prop(c, &blocker, "sost", N(1.0)).unwrap();
            set_prop(c, &blocker, "transT", B(false)).unwrap();
            set_prop(c, &blocker, "X1", N(45.0)).unwrap();
            set_prop(c, &blocker, "X2", N(75.0)).unwrap();
            set_prop(c, &blocker, "Y1", N(45.0)).unwrap();
            set_prop(c, &blocker, "Y2", N(75.0)).unwrap();

            let ghost = c.instance("Unit");
            set_prop(c, &ghost, "sost", N(1.0)).unwrap();
            set_prop(c, &ghost, "transT", B(true)).unwrap();
            set_prop(c, &ghost, "X1", N(85.0)).unwrap();
            set_prop(c, &ghost, "X2", N(115.0)).unwrap();
            set_prop(c, &ghost, "Y1", N(85.0)).unwrap();
            set_prop(c, &ghost, "Y2", N(115.0)).unwrap();

            set_prop(c, loc, "units", c.array(vec![Null, blocker, ghost])).unwrap();
        }

        for x in 0..3 {
            for y in 0..3 {
                assert_same_result(
                    &location_test_tile(&cn, ln.clone(), &[tn[x][y].clone()]),
                    &call_legacy(&cl, "Location", "testTile", ll.clone(), &[tl[x][y].clone()]),
                    "testTile",
                );
            }
        }
    }

    #[test]
    fn test_draw_map_obj_and_budilo() {
        let ((cn, ln), (cl, ll)) = make_pair(21);
        let bn = cn.bitmap(16, 16, 0).unwrap();
        let bl = cl.bitmap(16, 16, 0).unwrap();
        for (c, loc) in [(&cn, &ln), (&cl, &ll)] {
            let land = c.object(&[("minLocX", N(1.0)), ("minLocY", N(1.0))]);
            set_prop(c, loc, "land", land).unwrap();
            set_prop(c, loc, "landX", N(1.0)).unwrap();
            set_prop(c, loc, "landY", N(1.0)).unwrap();
        }
        let on = cn.object(&[
            ("X1", N(40.0)),
            ("X2", N(200.0)),
            ("Y1", N(40.0)),
            ("Y2", N(160.0)),
        ]);
        let ol = cl.object(&[
            ("X1", N(40.0)),
            ("X2", N(200.0)),
            ("Y1", N(40.0)),
            ("Y2", N(160.0)),
        ]);
        assert_same_result(
            &location_draw_map_obj(&cn, ln.clone(), &[bn.clone(), on, N(0x00ff00ff_u32 as f64)]),
            &call_legacy(
                &cl,
                "Location",
                "drawMapObj",
                ll.clone(),
                &[bl.clone(), ol, N(0x00ff00ff_u32 as f64)],
            ),
            "drawMapObj",
        );
        assert_eq!(cn.pixels(&bn), cl.pixels(&bl));

        // budilo
        for (c, loc) in [(&cn, &ln), (&cl, &ll)] {
            set_prop(c, loc, "earMult", N(1.0)).unwrap();
            let near = c.instance("Unit");
            set_prop(c, &near, "sost", N(1.0)).unwrap();
            set_prop(c, &near, "X", N(110.0)).unwrap();
            set_prop(c, &near, "Y", N(100.0)).unwrap();
            set_prop(c, &near, "ear", N(1.0)).unwrap();
            let far = c.instance("Unit");
            set_prop(c, &far, "sost", N(1.0)).unwrap();
            set_prop(c, &far, "X", N(9999.0)).unwrap();
            set_prop(c, &far, "Y", N(9999.0)).unwrap();
            set_prop(c, &far, "ear", N(1.0)).unwrap();
            set_prop(c, loc, "units", c.array(vec![Null, near, far])).unwrap();
        }
        assert_same_result(
            &location_budilo(&cn, ln.clone(), &[N(100.0), N(100.0), N(500.0)]),
            &call_legacy(
                &cl,
                "Location",
                "budilo",
                ll.clone(),
                &[N(100.0), N(100.0), N(500.0)],
            ),
            "budilo",
        );
        let un = cn.items(cn.get(ln, "units").unwrap(), true).unwrap();
        let ul = cl.items(cl.get(ll, "units").unwrap(), true).unwrap();
        let filter_calls = |props: Vec<(String, String)>| -> Vec<(String, String)> {
            props.into_iter().filter(|(k, _)| k != "$calls").collect()
        };
        assert_eq!(
            filter_calls(snapshot_props(&cn, &un[1])),
            filter_calls(snapshot_props(&cl, &ul[1]))
        );
        assert_eq!(
            filter_calls(snapshot_props(&cn, &un[2])),
            filter_calls(snapshot_props(&cl, &ul[2]))
        );
        let calls_n = cn.get(un[1].clone(), "$calls").unwrap();
        let calls_l = cl.get(ul[1].clone(), "$calls").unwrap();
        assert_eq!(
            cn.items(calls_n, true).unwrap(),
            cl.items(calls_l, true).unwrap()
        );
    }

    #[test]
    fn test_electro_robocell_lighting_sign_grenades() {
        let cn = Runtime::new(33, test_host);
        let cl = Runtime::new(33, test_host);
        let (ln, tn) = make_grid_loc(&cn, 3, 3);
        let (ll, tl) = make_grid_loc(&cl, 3, 3);
        let bmp_n = cn.bitmap(4, 5, 0).unwrap();
        let bmp_l = cl.bitmap(4, 5, 0).unwrap();

        for (c, loc, tiles, bmp) in [(&cn, &ln, &tn, &bmp_n), (&cl, &ll, &tl, &bmp_l)] {
            let b_closed = c.instance("Box");
            set_prop(c, &b_closed, "electroDam", N(15.0)).unwrap();
            let ic = c.object(&[("open", B(false)), ("allact", s("robocell"))]);
            set_prop(c, &b_closed, "inter", ic).unwrap();

            let b_open = c.instance("Box");
            set_prop(c, &b_open, "electroDam", N(50.0)).unwrap();
            let io = c.object(&[("open", B(true)), ("allact", s("other"))]);
            set_prop(c, &b_open, "inter", io).unwrap();

            set_prop(c, loc, "objs", c.array(vec![b_closed, b_open])).unwrap();
            set_prop(c, loc, "active", B(true)).unwrap();
            set_prop(c, loc, "relight_t", N(10.0)).unwrap();
            let grafon = c.object(&[("lightBmp", bmp.clone())]);
            set_prop(c, loc, "grafon", grafon).unwrap();
            set_prop(c, &tiles[1][1], "visi", N(0.0)).unwrap();
            set_prop(c, &tiles[1][1], "t_visi", N(1.0)).unwrap();

            let sp = c.instance("MovieClip");
            set_prop(c, loc, "signposts", c.array(vec![sp])).unwrap();
            set_prop(c, loc, "grenades", c.array(vec![Null; 10])).unwrap();
        }

        assert_same_result(
            &location_electro_check(&cn, ln.clone(), &[]),
            &call_legacy(&cl, "Location", "electroCheck", ll.clone(), &[]),
            "electroCheck",
        );
        assert_same_prop(&cn, &ln, &cl, &ll, "electroDam", "electroCheck");

        assert_same_result(
            &location_robocell_activate(&cn, ln.clone(), &[]),
            &call_legacy(&cl, "Location", "robocellActivate", ll.clone(), &[]),
            "robocellActivate",
        );
        let on0 = cn.items(cn.get(ln.clone(), "objs").unwrap(), true).unwrap()[0].clone();
        let ol0 = cl.items(cl.get(ll.clone(), "objs").unwrap(), true).unwrap()[0].clone();
        assert_eq!(
            snapshot_props(&cn, &cn.get(on0, "inter").unwrap()),
            snapshot_props(&cl, &cl.get(ol0, "inter").unwrap())
        );

        assert_same_result(
            &location_lighting2(&cn, ln.clone(), &[]),
            &call_legacy(&cl, "Location", "lighting2", ll.clone(), &[]),
            "lighting2",
        );
        assert_same_prop(&cn, &ln, &cl, &ll, "relight_t", "lighting2");
        assert_eq!(
            snapshot_props(&cn, &tn[1][1]),
            snapshot_props(&cl, &tl[1][1])
        );
        assert_eq!(cn.pixels(&bmp_n), cl.pixels(&bmp_l));

        assert_same_result(
            &location_show_sign(&cn, ln.clone(), &[B(true)]),
            &call_legacy(&cl, "Location", "showSign", ll.clone(), &[B(true)]),
            "showSign",
        );
        assert_same_prop(&cn, &ln, &cl, &ll, "sign_vis", "showSign");

        let gn1 = cn.instance("Bullet");
        let gl1 = cl.instance("Bullet");
        let gn2 = cn.instance("Bullet");
        let gl2 = cl.instance("Bullet");
        assert_same_result(
            &location_new_grenade(&cn, ln.clone(), std::slice::from_ref(&gn1)),
            &call_legacy(
                &cl,
                "Location",
                "newGrenade",
                ll.clone(),
                std::slice::from_ref(&gl1),
            ),
            "newGrenade(1)",
        );
        assert_same_result(
            &location_new_grenade(&cn, ln.clone(), std::slice::from_ref(&gn2)),
            &call_legacy(
                &cl,
                "Location",
                "newGrenade",
                ll.clone(),
                std::slice::from_ref(&gl2),
            ),
            "newGrenade(2)",
        );
        assert_eq!(
            cn.items(cn.get(ln.clone(), "grenades").unwrap(), true)
                .unwrap()
                .len(),
            cl.items(cl.get(ll.clone(), "grenades").unwrap(), true)
                .unwrap()
                .len()
        );
        assert_same_result(
            &location_rem_grenade(&cn, ln.clone(), &[gn2]),
            &call_legacy(&cl, "Location", "remGrenade", ll.clone(), &[gl2]),
            "remGrenade(2)",
        );
        assert_same_result(
            &location_rem_grenade(&cn, ln.clone(), &[gn1]),
            &call_legacy(&cl, "Location", "remGrenade", ll.clone(), &[gl1]),
            "remGrenade(1)",
        );
        assert_eq!(
            cn.items(cn.get(ln, "grenades").unwrap(), true).unwrap(),
            vec![Null; 10]
        );
        assert_eq!(
            cl.items(cl.get(ll, "grenades").unwrap(), true).unwrap(),
            vec![Null; 10]
        );
    }

    #[test]
    fn test_location_lighting_blocks_behind_wall() {
        let c = Runtime::default();
        let (loc, tiles) = make_grid_loc(&c, 8, 5);
        let tile_cls = c.class("Tile");
        set_prop(&c, &tile_cls, "tileX", N(40.0)).unwrap();
        set_prop(&c, &tile_cls, "tileY", N(40.0)).unwrap();
        let bmp = c.bitmap(9, 8, 0xff00_0000).unwrap();
        let grafon = c.object(&[("lightBmp", bmp.clone())]);
        set_prop(&c, &loc, "active", B(true)).unwrap();
        set_prop(&c, &loc, "lDist1", N(120.0)).unwrap();
        set_prop(&c, &loc, "lDist2", N(400.0)).unwrap();
        set_prop(&c, &loc, "grafon", grafon).unwrap();
        for tile in &tiles[4] {
            set_prop(&c, tile, "opac", N(1.0)).unwrap();
        }
        location_lighting(&c, loc, &[N(80.0), N(80.0)]).unwrap();
        assert!(get_num(&c, &tiles[2][2], "t_visi").unwrap() > 0.9);
        assert!(get_num(&c, &tiles[2][2], "visi").unwrap() > 0.0);
        assert_eq!(get_num(&c, &tiles[6][2], "t_visi").unwrap(), 0.0);
        let px = c.pixels(&bmp).unwrap();
        assert!(px[3 * 9 + 2] < 0xff00_0000);
        assert_eq!(px[3 * 9 + 6], 0xff00_0000);
    }
}
