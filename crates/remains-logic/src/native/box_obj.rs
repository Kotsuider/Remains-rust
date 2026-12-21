//! Rewritten Box and room-object methods (migrated from `generated::block_06`).

use crate::native::{
    arg, arg_num, as_instance, get_bool, get_num, is_instance, is_nullish, set_prop,
};
use crate::{Result, Runtime, V, V::*, s};

/// Test whether two axis-aligned bounding boxes strictly overlap, matching AS3 `NaN` semantics.
///
/// Written in negated separating-axis form so `NaN` comparisons evaluate identically to AS3.
#[inline]
pub(crate) fn aabb_overlaps(a: (f64, f64, f64, f64), b: (f64, f64, f64, f64)) -> bool {
    !(a.0 >= b.2 || a.2 <= b.0 || a.1 >= b.3 || a.3 <= b.1)
}

/// Compute a room `Box` object's bounding rectangle from its bottom-center anchor and size.
#[inline]
pub(crate) fn box_object_bounds(x: f64, y: f64, sc_x: f64, sc_y: f64) -> (f64, f64, f64, f64) {
    let half_w = sc_x / 2.0;
    (x - half_w, y - sc_y, x + half_w, y)
}

/// Compute the next vertical velocity after gravity, or `None` when gravity does not apply.
#[inline]
pub(crate) fn step_gravity(
    dy: f64,
    is_plav: bool,
    is_plav2: bool,
    max_dy: f64,
    ddy: f64,
    ddy_plav: f64,
) -> Option<f64> {
    if !is_plav {
        (dy < max_dy).then_some(dy + ddy)
    } else if is_plav2 {
        Some(dy + ddy * ddy_plav)
    } else {
        None
    }
}

/// Return the velocity damping factor for floating or levitating boxes.
#[inline]
pub(crate) fn drag_factor(is_plav: bool, levit: bool) -> Option<f64> {
    if is_plav {
        Some(0.65)
    } else if levit {
        Some(0.8)
    } else {
        None
    }
}

/// Return the vertical shadow offset for a wall box (`2.0`) or a floor box (`6.0`).
#[inline]
pub(crate) fn shadow_offset_y(is_wall: bool) -> f64 {
    if is_wall { 2.0 } else { 6.0 }
}

/// Test whether a point moving from `y` to `y_plus_step` crosses a shelf's top edge.
///
/// Keeps `!(x < shelf_x1 || x > shelf_x2)` to preserve AS3 `NaN` comparison semantics.
#[inline]
pub(crate) fn is_shelf_hit(
    x: f64,
    y: f64,
    y_plus_step: f64,
    shelf_x1: f64,
    shelf_x2: f64,
    shelf_y1: f64,
) -> bool {
    !(x < shelf_x1 || x > shelf_x2) && y <= shelf_y1 && y_plus_step > shelf_y1
}

/// Test whether a wave probation condition is still incomplete.
#[inline]
pub(crate) fn is_wave_incomplete(nwave: f64, maxwave: f64, kill_en: f64, kol_en: f64) -> bool {
    nwave < maxwave || kill_en < kol_en
}

#[inline]
fn get_vis_objs(c: &Runtime) -> Result<V> {
    let world = c.get(c.class("World"), "w")?;
    let grafon = c.get(world, "grafon")?;
    c.get(grafon, "visObjs")
}

#[inline]
fn attach_visual_with_ct(c: &Runtime, me: &V, vis_objs: &V, layer_key: &str, vis: V) -> Result<()> {
    let layer = c.get(vis_objs.clone(), layer_key)?;
    c.call(layer, "addChild", vec![vis.clone()])?;
    let c_transform = c.get(me.clone(), "cTransform")?;
    if c.truth(c_transform.clone()) {
        let transform = c.get(vis, "transform")?;
        set_prop(c, &transform, "colorTransform", c_transform)?;
    }
    Ok(())
}

#[inline]
fn detach_from_parent(c: &Runtime, me: &V, key: &str) -> Result<()> {
    let child = c.get(me.clone(), key)?;
    if !c.truth(child.clone()) {
        return Ok(());
    }
    let parent = c.get(child.clone(), "parent")?;
    if c.truth(parent.clone()) {
        c.call(parent, "removeChild", vec![child])?;
    }
    Ok(())
}

#[inline]
fn read_bounds(c: &Runtime, obj: &V) -> Result<(f64, f64, f64, f64)> {
    Ok((
        get_num(c, obj, "X1")?,
        get_num(c, obj, "Y1")?,
        get_num(c, obj, "X2")?,
        get_num(c, obj, "Y2")?,
    ))
}

#[inline]
fn is_active_unit(c: &Runtime, unit: &V) -> Result<bool> {
    if is_nullish(unit) {
        return Ok(false);
    }
    // Cast preserves the legacy null-receiver error if a non-Unit sits in `loc.units`.
    let sost = c.get(as_instance(c, unit, "Unit"), "sost")?;
    Ok(is_nullish(&sost) || c.num(sost) != 4.0)
}

#[inline]
fn is_soft_tile_phis(c: &Runtime, phis_val: &V) -> bool {
    if is_nullish(phis_val) {
        return false;
    }
    let phis = c.num(phis_val.clone());
    phis == 0.0 || phis == 3.0
}

#[inline]
fn value_length(c: &Runtime, v: &V) -> Result<f64> {
    match v {
        S(text) => Ok(text.encode_utf16().count() as f64),
        _ => Ok(c.num(c.call(v.clone(), "length", vec![])?)),
    }
}

fn find_shelf(c: &Runtime, me: V, step: V, y_prop: &str, require_wall_zero: bool) -> Result<V> {
    let objs = c.get(c.get(me.clone(), "loc")?, "objs")?;
    let mut cached_me: Option<(f64, f64, f64)> = None;

    for key in c.items(objs.clone(), false)? {
        let key_str = c.text(key);
        let candidate = as_instance(c, &c.get(objs.clone(), &key_str)?, "Box");
        if get_bool(c, &candidate, "invis")?
            || !get_bool(c, &candidate, "stay")?
            || !get_bool(c, &candidate, "shelf")?
        {
            continue;
        }
        if require_wall_zero {
            let wall = c.get(candidate.clone(), "wall")?;
            if is_nullish(&wall) || c.num(wall) != 0.0 {
                continue;
            }
        }
        let (me_x, me_y, me_y_plus_step) = match cached_me {
            Some(vals) => vals,
            None => {
                let x = get_num(c, &me, "X")?;
                let y = get_num(c, &me, y_prop)?;
                let y_next = match &step {
                    N(_) | Null | U | B(_) => y + c.num(step.clone()),
                    _ => c.num(c.bin("+", N(y), step.clone())),
                };
                cached_me = Some((x, y, y_next));
                (x, y, y_next)
            }
        };
        let shelf_x1 = get_num(c, &candidate, "X1")?;
        let shelf_x2 = get_num(c, &candidate, "X2")?;
        let shelf_y1 = get_num(c, &candidate, "Y1")?;
        if is_shelf_hit(me_x, me_y, me_y_plus_step, shelf_x1, shelf_x2, shelf_y1) {
            set_prop(c, &me, "osnova", candidate)?;
            return Ok(N(shelf_y1));
        }
    }
    Ok(N(0.0))
}

// @as3 ported fe.loc.Box.addVisual | Attach box shadow and visual display objects to active room layers.
pub(crate) fn box_add_visual(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if get_bool(c, &me, "invis")? {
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
    let vis_objs = get_vis_objs(c)?;
    let shad = c.get(me.clone(), "shad")?;
    if c.truth(shad.clone()) {
        let layer0 = c.get(vis_objs.clone(), "0")?;
        c.call(layer0, "addChild", vec![shad])?;
    }
    let sloy = c.text(c.get(me.clone(), "sloy")?);
    attach_visual_with_ct(c, &me, &vis_objs, &sloy, vis)?;
    Ok(U)
}

// @as3 ported fe.loc.Box.remVisual | Detach box visual and shadow display objects from their parents.
pub(crate) fn box_rem_visual(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    detach_from_parent(c, &me, "vis")?;
    detach_from_parent(c, &me, "shad")?;
    Ok(U)
}

// @as3 ported fe.loc.Box.attDoor | Check whether units or floor objects block a closing door, activating overlapping mines.
pub(crate) fn box_att_door(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let loc = c.get(me.clone(), "loc")?;
    let me_bounds = read_bounds(c, &me)?;

    for unit in c.items(c.get(loc.clone(), "units")?, true)? {
        if !is_active_unit(c, &unit)? || is_instance(c, &unit, "UnitMWall") {
            continue;
        }
        let unit_bounds = read_bounds(c, &unit)?;
        if !aabb_overlaps(unit_bounds, me_bounds) {
            continue;
        }
        if is_instance(c, &unit, "Mine") {
            set_prop(c, &unit, "fixed", B(true))?;
            c.call(unit, "activate", vec![])?;
        } else {
            let name = c.get(unit, "nazv")?;
            c.global("trace", vec![s("Мешает:"), name])?;
            return Ok(B(true));
        }
    }

    for obj in c.items(c.get(loc, "objs")?, true)? {
        let wall = c.get(as_instance(c, &obj, "Box"), "wall")?;
        if c.num(wall) <= 0.0 {
            let ox = get_num(c, &obj, "X")?;
            let oy = get_num(c, &obj, "Y")?;
            let sc_x = get_num(c, &obj, "scX")?;
            let sc_y = get_num(c, &obj, "scY")?;
            if aabb_overlaps(box_object_bounds(ox, oy, sc_x, sc_y), me_bounds) {
                return Ok(B(true));
            }
        }
    }
    Ok(B(false))
}

// @as3 ported fe.loc.Box.attMoln | Strike every active unit overlapping this electrified box.
pub(crate) fn box_att_moln(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let loc = c.get(me.clone(), "loc")?;
    let me_bounds = read_bounds(c, &me)?;

    for unit in c.items(c.get(loc, "units")?, true)? {
        if !is_active_unit(c, &unit)? {
            continue;
        }
        if aabb_overlaps(read_bounds(c, &unit)?, me_bounds) {
            c.call(unit, "udarBox", vec![me.clone()])?;
        }
    }
    Ok(U)
}

// @as3 ported fe.loc.Box.forces | Apply gravity and water/levitation damping to a box.
pub(crate) fn box_forces(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let levit = get_bool(c, &me, "levit")?;
    let is_plav = get_bool(c, &me, "isPlav")?;
    let mut cached_dy: Option<f64> = None;

    if !levit {
        if !is_plav {
            let dy = get_num(c, &me, "dy")?;
            let world = c.class("World");
            let max_dy = get_num(c, &world, "maxdy")?;
            if dy < max_dy {
                let ddy = get_num(c, &world, "ddy")?;
                if let Some(next_dy) = step_gravity(dy, false, false, max_dy, ddy, 0.0) {
                    cached_dy = Some(c.num(c.set(me.clone(), "dy", N(next_dy))?));
                }
            } else {
                cached_dy = Some(dy);
            }
        } else if get_bool(c, &me, "isPlav2")? {
            let dy = get_num(c, &me, "dy")?;
            let ddy = get_num(c, &c.class("World"), "ddy")?;
            let ddy_plav = get_num(c, &me, "ddyPlav")?;
            if let Some(next_dy) = step_gravity(dy, true, true, 0.0, ddy, ddy_plav) {
                cached_dy = Some(c.num(c.set(me.clone(), "dy", N(next_dy))?));
            }
        }
    }

    if let Some(factor) = drag_factor(is_plav, levit) {
        let dy = match cached_dy {
            Some(v) => v,
            None => get_num(c, &me, "dy")?,
        };
        set_prop(c, &me, "dy", N(dy * factor))?;
        let dx = get_num(c, &me, "dx")?;
        set_prop(c, &me, "dx", N(dx * factor))?;
    }
    Ok(U)
}

// @as3 ported fe.loc.Box.checkShelf | Find the first supporting shelf box crossed by a downward step from Y2.
pub(crate) fn box_check_shelf(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    find_shelf(c, me, arg(args, 0), "Y2", false)
}

// @as3 ported fe.loc.Box.runVis | Synchronize visual and shadow sprite positions with box coordinates.
pub(crate) fn box_run_vis(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let vis = c.get(me.clone(), "vis")?;
    let shad = c.get(me.clone(), "shad")?;
    let x = c.get(me.clone(), "X")?;
    let stored_x = c.set(shad.clone(), "x", x)?;
    set_prop(c, &vis, "x", stored_x)?;
    let y = c.get(me.clone(), "Y")?;
    set_prop(c, &vis, "y", y.clone())?;
    let is_wall = get_bool(c, &me, "wall")?;
    set_prop(c, &shad, "y", N(c.num(y) + shadow_offset_y(is_wall)))?;
    Ok(U)
}

// @as3 ported fe.loc.Box.collisionTile | Test whether a shifted box collides with a solid or shelf tile.
pub(crate) fn box_collision_tile(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let tile = arg(args, 0);
    let dx = arg_num(c, args, 1, 0.0);
    let dy = arg_num(c, args, 2, 0.0);
    if !c.truth(tile.clone()) {
        return Ok(N(0.0));
    }
    let phis_val = c.get(tile.clone(), "phis")?;
    let soft = is_soft_tile_phis(c, &phis_val);
    let is_shelf = if soft {
        get_bool(c, &tile, "shelf")?
    } else {
        false
    };
    if soft && !is_shelf {
        return Ok(N(0.0));
    }
    let me_bounds = read_bounds(c, &me)?;
    let tile_x1 = get_num(c, &tile, "phX1")?;
    let tile_y1 = get_num(c, &tile, "phY1")?;
    let tile_x2 = get_num(c, &tile, "phX2")?;
    let tile_y2 = get_num(c, &tile, "phY2")?;
    let shifted = (
        me_bounds.0 + dx,
        me_bounds.1 + dy,
        me_bounds.2 + dx,
        me_bounds.3 + dy,
    );
    if !aabb_overlaps(shifted, (tile_x1, tile_y1, tile_x2, tile_y2)) {
        return Ok(N(0.0));
    }
    if soft && is_shelf {
        let pass_through =
            me_bounds.3 > tile_y1 || get_bool(c, &me, "levit")? || get_bool(c, &me, "isThrow")?;
        if pass_through {
            return Ok(N(0.0));
        }
    }
    Ok(N(1.0))
}

// @as3 ported fe.loc.CheckPoint.addVisual | Attach checkpoint visual display object when not hidden.
pub(crate) fn check_point_add_visual(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let vis = c.get(me.clone(), "vis")?;
    if c.truth(vis.clone()) && !get_bool(c, &me, "hide")? {
        let vis_objs = get_vis_objs(c)?;
        let sloy = c.text(c.get(me.clone(), "sloy")?);
        attach_visual_with_ct(c, &me, &vis_objs, &sloy, vis)?;
    }
    Ok(U)
}

// @as3 ported fe.loc.Loot.shine | Spawn a hardlight lootShine overlay on the loot visual sprite.
pub(crate) fn loot_shine(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let vis = c.get(me.clone(), "vis")?;
    if c.truth(vis.clone()) {
        let shine = c.create("lootShine", vec![])?;
        set_prop(c, &shine, "blendMode", s("hardlight"))?;
        c.call(vis, "addChild", vec![shine])?;
    }
    Ok(U)
}

// @as3 ported fe.loc.Loot.checkShelf | Find the first supporting non-wall shelf box crossed by a downward step from Y.
pub(crate) fn loot_check_shelf(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    find_shelf(c, me, arg(args, 0), "Y", true)
}

// @as3 ported fe.loc.Probation.checkAllCon | Evaluate all XML box, unit, and wave completion conditions.
pub(crate) fn probation_check_all_con(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let xml = c.get(me.clone(), "xml")?;
    let cons = c.get(xml, "con")?;

    for con in c.items(cons, true)? {
        let tip = c.get(con.clone(), "@tip")?;
        let is_box = c.equal(tip.clone(), s("box")) || value_length(c, &tip)? == 0.0;
        if is_box {
            let uid = c.get(con.clone(), "@uid")?;
            if value_length(c, &uid)? != 0.0 {
                let objs = c.get(c.get(me.clone(), "loc")?, "objs")?;
                for obj in c.items(objs, true)? {
                    if c.equal(c.get(obj.clone(), "uid")?, uid.clone()) {
                        let inter = c.get(obj, "inter")?;
                        if c.truth(inter.clone())
                            && !get_bool(c, &inter, "open")?
                            && !c.equal(c.get(inter, "cont")?, s("empty"))
                        {
                            return Ok(B(false));
                        }
                    }
                }
            }
        } else if c.equal(tip.clone(), s("unit")) {
            let units = c.get(c.get(me.clone(), "loc")?, "units")?;
            let mut cached_uid: Option<(V, bool)> = None;
            let mut cached_qid: Option<(V, bool)> = None;

            for unit in c.items(units, true)? {
                if cached_uid.is_none() {
                    let v = c.get(con.clone(), "@uid")?;
                    let non_empty = value_length(c, &v)? != 0.0;
                    cached_uid = Some((v, non_empty));
                }
                let (uid, has_uid) = cached_uid.as_ref().unwrap();
                let mut matched = *has_uid && c.equal(c.get(unit.clone(), "uid")?, uid.clone());
                if !matched {
                    if cached_qid.is_none() {
                        let v = c.get(con.clone(), "@qid")?;
                        let non_empty = value_length(c, &v)? != 0.0;
                        cached_qid = Some((v, non_empty));
                    }
                    let (qid, has_qid) = cached_qid.as_ref().unwrap();
                    matched = *has_qid && c.equal(c.get(unit.clone(), "questId")?, qid.clone());
                }
                if matched && get_num(c, &unit, "sost")? < 3.0 {
                    return Ok(B(false));
                }
            }
        } else if c.equal(tip, s("wave")) {
            let nwave = get_num(c, &me, "nwave")?;
            let maxwave = get_num(c, &me, "maxwave")?;
            let kill_en = get_num(c, &me, "killEn")?;
            let kol_en = get_num(c, &me, "kolEn")?;
            if is_wave_incomplete(nwave, maxwave, kill_en, kol_en) {
                return Ok(B(false));
            }
        }
    }
    Ok(B(true))
}

// @as3 ported fe.loc.Probation.resetWave | Stop the active wave and disable all wave-spawned units.
pub(crate) fn probation_reset_wave(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    set_prop(c, &me, "onWave", B(false))?;
    let units = c.get(c.get(me, "loc")?, "units")?;
    for unit in c.items(units, true)? {
        if get_bool(c, &unit, "wave")? {
            set_prop(c, &unit, "sost", N(4.0))?;
            set_prop(c, &unit, "disabled", B(true))?;
        }
    }
    Ok(U)
}

// @as3 ported fe.loc.Trap.addVisual | Attach primary and secondary trap visual display objects to room layers.
pub(crate) fn trap_add_visual(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let vis = c.get(me.clone(), "vis")?;
    let mut vis_objs = None;
    if c.truth(vis.clone()) {
        let vo = get_vis_objs(c)?;
        let sloy = c.text(c.get(me.clone(), "sloy")?);
        attach_visual_with_ct(c, &me, &vo, &sloy, vis)?;
        vis_objs = Some(vo);
    }
    let vis2 = c.get(me.clone(), "vis2")?;
    if c.truth(vis2.clone()) {
        let vo = match vis_objs {
            Some(vo) => vo,
            None => get_vis_objs(c)?,
        };
        attach_visual_with_ct(c, &me, &vo, "3", vis2)?;
    }
    Ok(U)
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
        HOST_LOG.with(|log| log.borrow_mut().drain(..).collect())
    }

    fn test_host(c: &Runtime, obj: V, name: &str, args: &[V]) -> Result<V> {
        let class = c.class_name(obj.clone());
        match (class.as_str(), name) {
            ("lootShine", "new") => {
                HOST_LOG.with(|log| log.borrow_mut().push("new:lootShine".into()));
                Ok(c.instance("MovieClip"))
            }
            (_, "activate") => {
                let id = c.text(c.get(obj, "nazv").unwrap_or(U));
                HOST_LOG.with(|log| log.borrow_mut().push(format!("activate:{class}:{id}")));
                Ok(U)
            }
            (_, "udarBox") => {
                let id = c.text(c.get(obj, "nazv").unwrap_or(U));
                let has_box = matches!(args.first(), Some(Id(_)));
                HOST_LOG.with(|log| {
                    log.borrow_mut()
                        .push(format!("udarBox:{class}:{id}:{has_box}"))
                });
                Ok(U)
            }
            _ => Err(crate::Flow::Unbound(format!("{class}.{name}"))),
        }
    }

    fn pair_runtimes(seed: u64) -> (Runtime, Runtime) {
        (Runtime::new(seed, test_host), Runtime::new(seed, test_host))
    }

    fn setup_world_layers(c: &Runtime) -> V {
        let vis_objs = c.array(vec![
            c.object(&[]),
            c.object(&[]),
            c.object(&[]),
            c.object(&[]),
            c.object(&[]),
        ]);
        let grafon = c.object(&[("visObjs", vis_objs.clone())]);
        let w = c.object(&[("grafon", grafon)]);
        c.set(c.class("World"), "w", w).unwrap();
        c.set(c.class("World"), "maxdy", N(12.0)).unwrap();
        c.set(c.class("World"), "ddy", N(0.5)).unwrap();
        vis_objs
    }

    fn make_vis_obj(c: &Runtime) -> (V, V) {
        let transform = c.object(&[]);
        let vis = c.object(&[("transform", transform.clone())]);
        (vis, transform)
    }

    #[test]
    fn pure_helpers_behave_correctly() {
        assert!(aabb_overlaps(
            (0.0, 0.0, 10.0, 10.0),
            (5.0, 5.0, 15.0, 15.0)
        ));
        assert!(!aabb_overlaps(
            (0.0, 0.0, 10.0, 10.0),
            (10.0, 0.0, 20.0, 10.0)
        ));
        assert!(!aabb_overlaps(
            (0.0, 0.0, 10.0, 10.0),
            (0.0, 10.0, 10.0, 20.0)
        ));
        assert!(aabb_overlaps(
            (f64::NAN, 0.0, 10.0, 10.0),
            (5.0, 5.0, 15.0, 15.0)
        ));

        assert_eq!(
            box_object_bounds(100.0, 50.0, 40.0, 30.0),
            (80.0, 20.0, 120.0, 50.0)
        );

        assert_eq!(step_gravity(5.0, false, false, 10.0, 0.5, 0.2), Some(5.5));
        assert_eq!(step_gravity(10.0, false, false, 10.0, 0.5, 0.2), None);
        assert_eq!(step_gravity(f64::NAN, false, false, 10.0, 0.5, 0.2), None);
        assert_eq!(step_gravity(2.0, true, true, 10.0, 0.5, 0.4), Some(2.2));
        assert_eq!(step_gravity(2.0, true, false, 10.0, 0.5, 0.4), None);

        assert_eq!(drag_factor(true, true), Some(0.65));
        assert_eq!(drag_factor(true, false), Some(0.65));
        assert_eq!(drag_factor(false, true), Some(0.8));
        assert_eq!(drag_factor(false, false), None);

        assert_eq!(shadow_offset_y(true), 2.0);
        assert_eq!(shadow_offset_y(false), 6.0);

        assert!(is_shelf_hit(50.0, 95.0, 105.0, 0.0, 100.0, 100.0));
        assert!(is_shelf_hit(0.0, 100.0, 100.1, 0.0, 100.0, 100.0));
        assert!(!is_shelf_hit(50.0, 95.0, 100.0, 0.0, 100.0, 100.0));
        assert!(!is_shelf_hit(50.0, 100.1, 110.0, 0.0, 100.0, 100.0));
        assert!(!is_shelf_hit(-0.1, 95.0, 105.0, 0.0, 100.0, 100.0));
        assert!(is_shelf_hit(f64::NAN, 95.0, 105.0, 0.0, 100.0, 100.0));

        assert!(is_wave_incomplete(1.0, 3.0, 5.0, 5.0));
        assert!(is_wave_incomplete(3.0, 3.0, 4.0, 5.0));
        assert!(!is_wave_incomplete(3.0, 3.0, 5.0, 5.0));
        assert!(!is_wave_incomplete(f64::NAN, 3.0, 5.0, 5.0));
    }

    #[test]
    fn box_add_and_rem_visual_match_legacy() {
        for (invis, has_vis, has_loc, active, has_shad, has_ct, label) in [
            (true, true, true, true, true, true, "invisible box"),
            (false, false, true, true, true, true, "no vis"),
            (false, true, false, true, true, true, "no loc"),
            (false, true, true, false, true, true, "inactive loc"),
            (
                false,
                true,
                true,
                true,
                true,
                true,
                "full attach with shadow and ct",
            ),
            (
                false,
                true,
                true,
                true,
                false,
                false,
                "attach without shadow or ct",
            ),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let make_case = |c: &Runtime| {
                let layers = setup_world_layers(c);
                let (vis, transform) = if has_vis {
                    make_vis_obj(c)
                } else {
                    (Null, Null)
                };
                let shad = if has_shad { c.object(&[]) } else { Null };
                let loc = if has_loc {
                    c.object(&[("active", B(active))])
                } else {
                    Null
                };
                let ct = if has_ct {
                    c.object(&[("redMultiplier", N(0.5))])
                } else {
                    Null
                };
                let b = c.instance("Box");
                c.set(b.clone(), "invis", B(invis)).unwrap();
                c.set(b.clone(), "vis", vis.clone()).unwrap();
                c.set(b.clone(), "shad", shad.clone()).unwrap();
                c.set(b.clone(), "loc", loc).unwrap();
                c.set(b.clone(), "sloy", N(2.0)).unwrap();
                c.set(b.clone(), "cTransform", ct).unwrap();
                (b, layers, vis, shad, transform)
            };
            let (bn, layers_n, vis_n, shad_n, tf_n) = make_case(&cn);
            let (bl, layers_l, vis_l, shad_l, tf_l) = make_case(&cl);

            assert_same_result(
                &box_add_visual(&cn, bn.clone(), &[]),
                &call_legacy(&cl, "Box", "addVisual", bl.clone(), &[]),
                label,
            );
            for idx in ["0", "2"] {
                let ln = cn.get(layers_n.clone(), idx).unwrap();
                let ll = cl.get(layers_l.clone(), idx).unwrap();
                assert_same_prop(
                    &cn,
                    &ln,
                    &cl,
                    &ll,
                    "numChildren",
                    &format!("{label} layer {idx}"),
                );
            }
            if has_vis {
                assert_eq!(
                    snapshot_props(&cn, &tf_n),
                    snapshot_props(&cl, &tf_l),
                    "{label}: tf"
                );
                assert_same_prop(&cn, &vis_n, &cl, &vis_l, "parent", label);
            }
            if has_shad {
                assert_same_prop(&cn, &shad_n, &cl, &shad_l, "parent", label);
            }

            // Test remVisual right after addVisual.
            assert_same_result(
                &box_rem_visual(&cn, bn, &[]),
                &call_legacy(&cl, "Box", "remVisual", bl, &[]),
                &format!("rem {label}"),
            );
            for idx in ["0", "2"] {
                let ln = cn.get(layers_n.clone(), idx).unwrap();
                let ll = cl.get(layers_l.clone(), idx).unwrap();
                assert_same_prop(
                    &cn,
                    &ln,
                    &cl,
                    &ll,
                    "numChildren",
                    &format!("rem {label} layer {idx}"),
                );
            }
            if has_vis {
                assert_same_prop(&cn, &vis_n, &cl, &vis_l, "parent", &format!("rem {label}"));
            }
            if has_shad {
                assert_same_prop(
                    &cn,
                    &shad_n,
                    &cl,
                    &shad_l,
                    "parent",
                    &format!("rem {label}"),
                );
            }
        }
    }

    #[test]
    fn box_att_door_matches_legacy() {
        let cases: &[(&str, bool)] = &[
            ("mine_and_wall_only", false),
            ("blocked_by_unit", false),
            ("blocked_by_obj", false),
            ("clear", false),
            ("non_unit_error", true),
        ];
        for &(label, expect_err) in cases {
            let (cn, cl) = pair_runtimes(1);
            let make_case = |c: &Runtime| {
                let door = c.instance("Box");
                c.set(door.clone(), "X1", N(10.0)).unwrap();
                c.set(door.clone(), "X2", N(50.0)).unwrap();
                c.set(door.clone(), "Y1", N(10.0)).unwrap();
                c.set(door.clone(), "Y2", N(50.0)).unwrap();

                let dead = c.instance("Unit");
                c.set(dead.clone(), "sost", N(4.0)).unwrap();
                c.set(dead.clone(), "X1", N(20.0)).unwrap();
                c.set(dead.clone(), "X2", N(30.0)).unwrap();
                c.set(dead.clone(), "Y1", N(20.0)).unwrap();
                c.set(dead.clone(), "Y2", N(30.0)).unwrap();

                let wall_u = c.instance("UnitMWall");
                c.set(wall_u.clone(), "sost", N(0.0)).unwrap();
                c.set(wall_u.clone(), "X1", N(20.0)).unwrap();
                c.set(wall_u.clone(), "X2", N(30.0)).unwrap();
                c.set(wall_u.clone(), "Y1", N(20.0)).unwrap();
                c.set(wall_u.clone(), "Y2", N(30.0)).unwrap();

                let mine_hit = c.instance("Mine");
                c.set(mine_hit.clone(), "nazv", s("m_hit")).unwrap();
                c.set(mine_hit.clone(), "sost", N(0.0)).unwrap();
                c.set(mine_hit.clone(), "fixed", B(false)).unwrap();
                c.set(mine_hit.clone(), "X1", N(20.0)).unwrap();
                c.set(mine_hit.clone(), "X2", N(30.0)).unwrap();
                c.set(mine_hit.clone(), "Y1", N(20.0)).unwrap();
                c.set(mine_hit.clone(), "Y2", N(30.0)).unwrap();

                let mine_miss = c.instance("Mine");
                c.set(mine_miss.clone(), "nazv", s("m_miss")).unwrap();
                c.set(mine_miss.clone(), "sost", N(0.0)).unwrap();
                c.set(mine_miss.clone(), "fixed", B(false)).unwrap();
                c.set(mine_miss.clone(), "X1", N(50.0)).unwrap();
                c.set(mine_miss.clone(), "X2", N(70.0)).unwrap();
                c.set(mine_miss.clone(), "Y1", N(20.0)).unwrap();
                c.set(mine_miss.clone(), "Y2", N(30.0)).unwrap();

                let mut units = vec![Null, dead, wall_u, mine_hit.clone(), mine_miss.clone()];
                let mut objs = vec![];

                match label {
                    "blocked_by_unit" => {
                        let blocker = c.instance("Unit");
                        c.set(blocker.clone(), "nazv", s("pony")).unwrap();
                        c.set(blocker.clone(), "sost", N(1.0)).unwrap();
                        c.set(blocker.clone(), "X1", N(15.0)).unwrap();
                        c.set(blocker.clone(), "X2", N(25.0)).unwrap();
                        c.set(blocker.clone(), "Y1", N(15.0)).unwrap();
                        c.set(blocker.clone(), "Y2", N(25.0)).unwrap();
                        units.push(blocker);
                    }
                    "blocked_by_obj" => {
                        let wall_box = c.instance("Box");
                        c.set(wall_box.clone(), "wall", N(1.0)).unwrap();
                        c.set(wall_box.clone(), "X", N(30.0)).unwrap();
                        c.set(wall_box.clone(), "Y", N(30.0)).unwrap();
                        c.set(wall_box.clone(), "scX", N(20.0)).unwrap();
                        c.set(wall_box.clone(), "scY", N(20.0)).unwrap();
                        objs.push(wall_box);

                        let floor_box = c.instance("Box");
                        c.set(floor_box.clone(), "wall", N(0.0)).unwrap();
                        c.set(floor_box.clone(), "X", N(10.0)).unwrap();
                        c.set(floor_box.clone(), "Y", N(20.0)).unwrap();
                        c.set(floor_box.clone(), "scX", N(10.0)).unwrap();
                        c.set(floor_box.clone(), "scY", N(10.0)).unwrap();
                        objs.push(floor_box);
                    }
                    "non_unit_error" => {
                        units.push(c.object(&[("sost", N(0.0))]));
                    }
                    _ => {}
                }

                let loc = c.object(&[("units", c.array(units)), ("objs", c.array(objs))]);
                c.set(door.clone(), "loc", loc).unwrap();
                (door, mine_hit, mine_miss)
            };
            let (dn, mh_n, mm_n) = make_case(&cn);
            let (dl, mh_l, mm_l) = make_case(&cl);

            clear_log();
            let got = box_att_door(&cn, dn, &[]);
            let got_log = take_log();
            clear_log();
            let exp = call_legacy(&cl, "Box", "attDoor", dl, &[]);
            let exp_log = take_log();

            assert_same_result(&got, &exp, label);
            assert_eq!(got_log, exp_log, "{label}: host log");
            if !expect_err {
                assert_same_prop(&cn, &mh_n, &cl, &mh_l, "fixed", label);
                assert_same_prop(&cn, &mm_n, &cl, &mm_l, "fixed", label);
            }
        }
    }

    #[test]
    fn box_att_moln_matches_legacy() {
        let (cn, cl) = pair_runtimes(1);
        let make_case = |c: &Runtime| {
            let b = c.instance("Box");
            c.set(b.clone(), "X1", N(0.0)).unwrap();
            c.set(b.clone(), "X2", N(100.0)).unwrap();
            c.set(b.clone(), "Y1", N(0.0)).unwrap();
            c.set(b.clone(), "Y2", N(100.0)).unwrap();

            let u_hit = c.instance("Unit");
            c.set(u_hit.clone(), "nazv", s("hit")).unwrap();
            c.set(u_hit.clone(), "sost", N(0.0)).unwrap();
            c.set(u_hit.clone(), "X1", N(50.0)).unwrap();
            c.set(u_hit.clone(), "X2", N(120.0)).unwrap();
            c.set(u_hit.clone(), "Y1", N(50.0)).unwrap();
            c.set(u_hit.clone(), "Y2", N(120.0)).unwrap();

            let u_dead = c.instance("Unit");
            c.set(u_dead.clone(), "nazv", s("dead")).unwrap();
            c.set(u_dead.clone(), "sost", N(4.0)).unwrap();
            c.set(u_dead.clone(), "X1", N(10.0)).unwrap();
            c.set(u_dead.clone(), "X2", N(20.0)).unwrap();
            c.set(u_dead.clone(), "Y1", N(10.0)).unwrap();
            c.set(u_dead.clone(), "Y2", N(20.0)).unwrap();

            let u_touch = c.instance("Unit");
            c.set(u_touch.clone(), "nazv", s("touch")).unwrap();
            c.set(u_touch.clone(), "sost", N(1.0)).unwrap();
            c.set(u_touch.clone(), "X1", N(100.0)).unwrap();
            c.set(u_touch.clone(), "X2", N(150.0)).unwrap();
            c.set(u_touch.clone(), "Y1", N(10.0)).unwrap();
            c.set(u_touch.clone(), "Y2", N(20.0)).unwrap();

            let u_nan = c.instance("Unit");
            c.set(u_nan.clone(), "nazv", s("nan")).unwrap();
            c.set(u_nan.clone(), "sost", N(1.0)).unwrap();
            c.set(u_nan.clone(), "X1", N(f64::NAN)).unwrap();
            c.set(u_nan.clone(), "X2", N(20.0)).unwrap();
            c.set(u_nan.clone(), "Y1", N(10.0)).unwrap();
            c.set(u_nan.clone(), "Y2", N(20.0)).unwrap();

            let loc = c.object(&[("units", c.array(vec![Null, u_dead, u_hit, u_touch, u_nan]))]);
            c.set(b.clone(), "loc", loc).unwrap();
            b
        };
        let bn = make_case(&cn);
        let bl = make_case(&cl);

        clear_log();
        let got = box_att_moln(&cn, bn, &[]);
        let got_log = take_log();
        clear_log();
        let exp = call_legacy(&cl, "Box", "attMoln", bl, &[]);
        let exp_log = take_log();

        assert_same_result(&got, &exp, "attMoln");
        assert_eq!(got_log, exp_log, "attMoln: host log");
    }

    #[test]
    fn box_forces_matches_legacy() {
        for (levit, is_plav, is_plav2, dx, dy, label) in [
            (false, false, false, 4.0, 5.0, "normal gravity"),
            (false, false, false, 4.0, 12.0, "at maxdy"),
            (false, false, false, 4.0, f64::NAN, "nan dy"),
            (false, true, true, 10.0, 8.0, "floating with gravity"),
            (false, true, false, 10.0, 8.0, "floating no gravity"),
            (true, true, true, 10.0, 8.0, "levit and floating"),
            (true, false, false, 10.0, 8.0, "levit only"),
        ] {
            let (cn, cl) = pair_runtimes(1);
            setup_world_layers(&cn);
            setup_world_layers(&cl);
            let make_box = |c: &Runtime| {
                let b = c.instance("Box");
                c.set(b.clone(), "levit", B(levit)).unwrap();
                c.set(b.clone(), "isPlav", B(is_plav)).unwrap();
                c.set(b.clone(), "isPlav2", B(is_plav2)).unwrap();
                c.set(b.clone(), "ddyPlav", N(0.3)).unwrap();
                c.set(b.clone(), "dx", N(dx)).unwrap();
                c.set(b.clone(), "dy", N(dy)).unwrap();
                b
            };
            let bn = make_box(&cn);
            let bl = make_box(&cl);
            assert_same_result(
                &box_forces(&cn, bn.clone(), &[]),
                &call_legacy(&cl, "Box", "forces", bl.clone(), &[]),
                label,
            );
            assert_same_prop(&cn, &bn, &cl, &bl, "dx", label);
            assert_same_prop(&cn, &bn, &cl, &bl, "dy", label);
        }
    }

    #[test]
    fn box_and_loot_check_shelf_match_legacy() {
        for (x, y, y2, args, label) in [
            (50.0, 80.0, 95.0, vec![N(10.0)], "hits non-wall shelf"),
            (
                50.0,
                95.0,
                105.0,
                vec![N(10.0)],
                "box past shelf, loot hits",
            ),
            (50.0, 80.0, 100.0, vec![N(0.0)], "zero step boundary"),
            (50.0, 80.0, 95.0, vec![s("10")], "string step"),
            (50.0, 80.0, 95.0, vec![], "omitted step"),
            (200.0, 80.0, 95.0, vec![N(20.0)], "outside x range"),
            (f64::NAN, 80.0, 95.0, vec![N(20.0)], "nan x"),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let make_scene = |c: &Runtime| {
                let invis = c.instance("Box");
                c.set(invis.clone(), "invis", B(true)).unwrap();
                c.set(invis.clone(), "stay", B(true)).unwrap();
                c.set(invis.clone(), "shelf", B(true)).unwrap();
                c.set(invis.clone(), "X1", N(0.0)).unwrap();
                c.set(invis.clone(), "X2", N(100.0)).unwrap();
                c.set(invis.clone(), "Y1", N(100.0)).unwrap();

                let wall_shelf = c.instance("Box");
                c.set(wall_shelf.clone(), "stay", B(true)).unwrap();
                c.set(wall_shelf.clone(), "shelf", B(true)).unwrap();
                c.set(wall_shelf.clone(), "wall", N(1.0)).unwrap();
                c.set(wall_shelf.clone(), "X1", N(0.0)).unwrap();
                c.set(wall_shelf.clone(), "X2", N(100.0)).unwrap();
                c.set(wall_shelf.clone(), "Y1", N(102.0)).unwrap();

                let floor_shelf = c.instance("Box");
                c.set(floor_shelf.clone(), "stay", B(true)).unwrap();
                c.set(floor_shelf.clone(), "shelf", B(true)).unwrap();
                c.set(floor_shelf.clone(), "wall", N(0.0)).unwrap();
                c.set(floor_shelf.clone(), "X1", N(0.0)).unwrap();
                c.set(floor_shelf.clone(), "X2", N(100.0)).unwrap();
                c.set(floor_shelf.clone(), "Y1", N(100.0)).unwrap();

                let loc = c.object(&[(
                    "objs",
                    c.array(vec![invis, wall_shelf.clone(), floor_shelf.clone()]),
                )]);

                let b = c.instance("Box");
                c.set(b.clone(), "loc", loc.clone()).unwrap();
                c.set(b.clone(), "X", N(x)).unwrap();
                c.set(b.clone(), "Y", N(y)).unwrap();
                c.set(b.clone(), "Y2", N(y2)).unwrap();

                let l = c.instance("Loot");
                c.set(l.clone(), "loc", loc).unwrap();
                c.set(l.clone(), "X", N(x)).unwrap();
                c.set(l.clone(), "Y", N(y)).unwrap();
                (b, l, wall_shelf, floor_shelf)
            };
            let (bn, ln, _wn, _fn) = make_scene(&cn);
            let (bl, ll, _wl, _fl) = make_scene(&cl);

            assert_same_result(
                &box_check_shelf(&cn, bn.clone(), &args),
                &call_legacy(&cl, "Box", "checkShelf", bl.clone(), &args),
                &format!("box {label}"),
            );
            assert_same_prop(&cn, &bn, &cl, &bl, "osnova", &format!("box {label}"));

            assert_same_result(
                &loot_check_shelf(&cn, ln.clone(), &args),
                &call_legacy(&cl, "Loot", "checkShelf", ll.clone(), &args),
                &format!("loot {label}"),
            );
            assert_same_prop(&cn, &ln, &cl, &ll, "osnova", &format!("loot {label}"));
        }
    }

    #[test]
    fn box_run_vis_matches_legacy() {
        for (wall, label) in [(0.0, "floor box"), (1.0, "wall box")] {
            let (cn, cl) = pair_runtimes(1);
            let make_case = |c: &Runtime| {
                let vis = c.object(&[]);
                let shad = c.object(&[]);
                let b = c.instance("Box");
                c.set(b.clone(), "vis", vis.clone()).unwrap();
                c.set(b.clone(), "shad", shad.clone()).unwrap();
                c.set(b.clone(), "X", N(42.5)).unwrap();
                c.set(b.clone(), "Y", N(88.0)).unwrap();
                c.set(b.clone(), "wall", N(wall)).unwrap();
                (b, vis, shad)
            };
            let (bn, vis_n, shad_n) = make_case(&cn);
            let (bl, vis_l, shad_l) = make_case(&cl);
            assert_same_result(
                &box_run_vis(&cn, bn, &[]),
                &call_legacy(&cl, "Box", "runVis", bl, &[]),
                label,
            );
            assert_eq!(
                snapshot_props(&cn, &vis_n),
                snapshot_props(&cl, &vis_l),
                "{label}: vis"
            );
            assert_eq!(
                snapshot_props(&cn, &shad_n),
                snapshot_props(&cl, &shad_l),
                "{label}: shad"
            );
        }
    }

    #[test]
    fn box_collision_tile_matches_legacy() {
        for (has_tile, phis, shelf, y2, levit, is_throw, args, label) in [
            (
                false,
                N(1.0),
                false,
                10.0,
                false,
                false,
                vec![N(0.0), N(0.0)],
                "null tile",
            ),
            (
                true,
                N(0.0),
                false,
                10.0,
                false,
                false,
                vec![N(0.0), N(0.0)],
                "air phis 0",
            ),
            (
                true,
                N(3.0),
                false,
                10.0,
                false,
                false,
                vec![N(0.0), N(0.0)],
                "soft phis 3",
            ),
            (
                true,
                N(1.0),
                false,
                10.0,
                false,
                false,
                vec![N(0.0), N(0.0)],
                "solid overlap",
            ),
            (
                true,
                N(1.0),
                false,
                10.0,
                false,
                false,
                vec![N(100.0), N(0.0)],
                "solid miss",
            ),
            (
                true,
                N(0.0),
                true,
                18.0,
                false,
                false,
                vec![N(0.0), N(5.0)],
                "shelf lands",
            ),
            (
                true,
                N(3.0),
                true,
                22.0,
                false,
                false,
                vec![N(0.0), N(0.0)],
                "shelf below top",
            ),
            (
                true,
                N(0.0),
                true,
                18.0,
                true,
                false,
                vec![N(0.0), N(5.0)],
                "shelf levit",
            ),
            (
                true,
                N(0.0),
                true,
                18.0,
                false,
                true,
                vec![N(0.0), N(5.0)],
                "shelf thrown",
            ),
            (
                true,
                Null,
                false,
                10.0,
                false,
                false,
                vec![N(0.0), N(0.0)],
                "null phis",
            ),
            (
                true,
                N(1.0),
                false,
                10.0,
                false,
                false,
                vec![],
                "omitted offsets",
            ),
            (
                true,
                N(1.0),
                false,
                10.0,
                false,
                false,
                vec![U, U],
                "undefined offsets",
            ),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let make_case = |c: &Runtime| {
                let b = c.instance("Box");
                c.set(b.clone(), "X1", N(10.0)).unwrap();
                c.set(b.clone(), "X2", N(30.0)).unwrap();
                c.set(b.clone(), "Y1", N(0.0)).unwrap();
                c.set(b.clone(), "Y2", N(y2)).unwrap();
                c.set(b.clone(), "levit", B(levit)).unwrap();
                c.set(b.clone(), "isThrow", B(is_throw)).unwrap();

                let tile = if has_tile {
                    let t = c.instance("Tile");
                    c.set(t.clone(), "phis", phis.clone()).unwrap();
                    c.set(t.clone(), "shelf", B(shelf)).unwrap();
                    c.set(t.clone(), "phX1", N(0.0)).unwrap();
                    c.set(t.clone(), "phX2", N(40.0)).unwrap();
                    c.set(t.clone(), "phY1", N(20.0)).unwrap();
                    c.set(t.clone(), "phY2", N(40.0)).unwrap();
                    t
                } else {
                    Null
                };
                let mut call_args = vec![tile];
                call_args.extend(args.clone());
                (b, call_args)
            };
            let (bn, an) = make_case(&cn);
            let (bl, al) = make_case(&cl);
            assert_same_result(
                &box_collision_tile(&cn, bn, &an),
                &call_legacy(&cl, "Box", "collisionTile", bl, &al),
                label,
            );
        }
    }

    #[test]
    fn check_point_and_trap_add_visual_match_legacy() {
        for (hide, has_vis, has_vis2, has_ct, label) in [
            (false, true, true, true, "visible with ct"),
            (true, true, false, true, "hidden checkpoint"),
            (false, false, true, false, "only vis2"),
            (false, false, false, false, "no visuals"),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let make_cp = |c: &Runtime| {
                let layers = setup_world_layers(c);
                let (vis, tf) = if has_vis {
                    make_vis_obj(c)
                } else {
                    (Null, Null)
                };
                let ct = if has_ct {
                    c.object(&[("a", N(1.0))])
                } else {
                    Null
                };
                let cp = c.instance("CheckPoint");
                c.set(cp.clone(), "vis", vis.clone()).unwrap();
                c.set(cp.clone(), "hide", B(hide)).unwrap();
                c.set(cp.clone(), "sloy", N(1.0)).unwrap();
                c.set(cp.clone(), "cTransform", ct).unwrap();
                (cp, layers, vis, tf)
            };
            let (cpn, ln, vn, tfn) = make_cp(&cn);
            let (cpl, ll, vl, tfl) = make_cp(&cl);
            assert_same_result(
                &check_point_add_visual(&cn, cpn, &[]),
                &call_legacy(&cl, "CheckPoint", "addVisual", cpl, &[]),
                &format!("cp {label}"),
            );
            let lay_n = cn.get(ln, "1").unwrap();
            let lay_l = cl.get(ll, "1").unwrap();
            assert_same_prop(
                &cn,
                &lay_n,
                &cl,
                &lay_l,
                "numChildren",
                &format!("cp {label}"),
            );
            if has_vis {
                assert_same_prop(&cn, &vn, &cl, &vl, "parent", &format!("cp {label}"));
                assert_eq!(
                    snapshot_props(&cn, &tfn),
                    snapshot_props(&cl, &tfl),
                    "cp {label}: tf"
                );
            }

            let (cn, cl) = pair_runtimes(1);
            let make_trap = |c: &Runtime| {
                let layers = setup_world_layers(c);
                let (vis, tf) = if has_vis {
                    make_vis_obj(c)
                } else {
                    (Null, Null)
                };
                let (vis2, tf2) = if has_vis2 {
                    make_vis_obj(c)
                } else {
                    (Null, Null)
                };
                let ct = if has_ct {
                    c.object(&[("b", N(2.0))])
                } else {
                    Null
                };
                let tr = c.instance("Trap");
                c.set(tr.clone(), "vis", vis.clone()).unwrap();
                c.set(tr.clone(), "vis2", vis2.clone()).unwrap();
                c.set(tr.clone(), "sloy", N(2.0)).unwrap();
                c.set(tr.clone(), "cTransform", ct).unwrap();
                (tr, layers, vis, vis2, tf, tf2)
            };
            let (tn, tln, tvn, tv2n, ttfn, ttf2n) = make_trap(&cn);
            let (tl, tll, tvl, tv2l, ttfl, ttf2l) = make_trap(&cl);
            assert_same_result(
                &trap_add_visual(&cn, tn, &[]),
                &call_legacy(&cl, "Trap", "addVisual", tl, &[]),
                &format!("trap {label}"),
            );
            for idx in ["2", "3"] {
                let l_n = cn.get(tln.clone(), idx).unwrap();
                let l_l = cl.get(tll.clone(), idx).unwrap();
                assert_same_prop(
                    &cn,
                    &l_n,
                    &cl,
                    &l_l,
                    "numChildren",
                    &format!("trap {label} {idx}"),
                );
            }
            if has_vis {
                assert_same_prop(&cn, &tvn, &cl, &tvl, "parent", &format!("trap {label} vis"));
                assert_eq!(
                    snapshot_props(&cn, &ttfn),
                    snapshot_props(&cl, &ttfl),
                    "trap {label}: tf"
                );
            }
            if has_vis2 {
                assert_same_prop(
                    &cn,
                    &tv2n,
                    &cl,
                    &tv2l,
                    "parent",
                    &format!("trap {label} vis2"),
                );
                assert_eq!(
                    snapshot_props(&cn, &ttf2n),
                    snapshot_props(&cl, &ttf2l),
                    "trap {label}: tf2"
                );
            }
        }
    }

    #[test]
    fn loot_shine_matches_legacy() {
        for (has_vis, label) in [(false, "null vis"), (true, "with vis")] {
            let (cn, cl) = pair_runtimes(1);
            let make_loot = |c: &Runtime| {
                let vis = if has_vis { c.object(&[]) } else { Null };
                let loot = c.instance("Loot");
                c.set(loot.clone(), "vis", vis.clone()).unwrap();
                (loot, vis)
            };
            let (ln, vn) = make_loot(&cn);
            let (ll, vl) = make_loot(&cl);

            clear_log();
            let got = loot_shine(&cn, ln, &[]);
            let got_log = take_log();
            clear_log();
            let exp = call_legacy(&cl, "Loot", "shine", ll, &[]);
            let exp_log = take_log();

            assert_same_result(&got, &exp, label);
            assert_eq!(got_log, exp_log, "{label}: host log");
            if has_vis {
                assert_same_prop(&cn, &vn, &cl, &vl, "numChildren", label);
                let cn_child = cn.call(vn, "getChildAt", vec![N(0.0)]).unwrap();
                let cl_child = cl.call(vl, "getChildAt", vec![N(0.0)]).unwrap();
                assert_same_prop(&cn, &cn_child, &cl, &cl_child, "blendMode", label);
            }
        }
    }

    #[test]
    fn probation_check_all_con_matches_legacy() {
        let cases = [
            (
                "<p><con tip='box' uid='chest1'/></p>",
                false,
                "closed",
                3.0,
                2.0,
                5.0,
                "closed non-empty box fails",
            ),
            (
                "<p><con tip='box' uid='chest1'/></p>",
                true,
                "closed",
                3.0,
                2.0,
                5.0,
                "open box passes",
            ),
            (
                "<p><con uid='chest1'/></p>",
                false,
                "empty",
                3.0,
                2.0,
                5.0,
                "missing tip empty container passes",
            ),
            (
                "<p><con uid='chest1'/></p>",
                false,
                "full",
                3.0,
                2.0,
                5.0,
                "missing tip closed container fails",
            ),
            (
                "<p><con tip='unit' uid='u1'/></p>",
                true,
                "empty",
                2.0,
                2.0,
                5.0,
                "alive unit by uid fails",
            ),
            (
                "<p><con tip='unit' qid='q7'/></p>",
                true,
                "empty",
                1.0,
                2.0,
                5.0,
                "alive unit by qid fails",
            ),
            (
                "<p><con tip='unit' uid='u1' qid='q7'/></p>",
                true,
                "empty",
                3.0,
                2.0,
                5.0,
                "dead unit passes",
            ),
            (
                "<p><con tip='wave'/></p>",
                true,
                "empty",
                3.0,
                1.0,
                5.0,
                "incomplete wave fails",
            ),
            (
                "<p><con tip='wave'/></p>",
                true,
                "empty",
                3.0,
                2.0,
                4.0,
                "remaining wave enemies fails",
            ),
            (
                "<p><con tip='wave'/><con tip='other'/></p>",
                true,
                "empty",
                3.0,
                2.0,
                5.0,
                "all conditions satisfied",
            ),
        ];

        for (xml_text, box_open, cont, unit_sost, nwave, kill_en, label) in cases {
            let (cn, cl) = pair_runtimes(1);
            let make_prob = |c: &Runtime| {
                let inter = c.object(&[("open", B(box_open)), ("cont", s(cont))]);
                let obj = c.object(&[("uid", s("chest1")), ("inter", inter)]);
                let u1 = c.object(&[
                    ("uid", s("u1")),
                    ("questId", s("q7")),
                    ("sost", N(unit_sost)),
                ]);
                let loc = c.object(&[("objs", c.array(vec![obj])), ("units", c.array(vec![u1]))]);
                let p = c.instance("Probation");
                c.set(p.clone(), "xml", c.xml(xml_text).unwrap()).unwrap();
                c.set(p.clone(), "loc", loc).unwrap();
                c.set(p.clone(), "nwave", N(nwave)).unwrap();
                c.set(p.clone(), "maxwave", N(2.0)).unwrap();
                c.set(p.clone(), "killEn", N(kill_en)).unwrap();
                c.set(p.clone(), "kolEn", N(5.0)).unwrap();
                p
            };
            let pn = make_prob(&cn);
            let pl = make_prob(&cl);
            assert_same_result(
                &probation_check_all_con(&cn, pn, &[]),
                &call_legacy(&cl, "Probation", "checkAllCon", pl, &[]),
                label,
            );
        }
    }

    #[test]
    fn probation_reset_wave_matches_legacy() {
        let (cn, cl) = pair_runtimes(1);
        let make_case = |c: &Runtime| {
            let wave_u = c.instance("Unit");
            c.set(wave_u.clone(), "wave", B(true)).unwrap();
            c.set(wave_u.clone(), "sost", N(1.0)).unwrap();
            c.set(wave_u.clone(), "disabled", B(false)).unwrap();

            let normal_u = c.instance("Unit");
            c.set(normal_u.clone(), "wave", B(false)).unwrap();
            c.set(normal_u.clone(), "sost", N(1.0)).unwrap();
            c.set(normal_u.clone(), "disabled", B(false)).unwrap();

            let loc = c.object(&[("units", c.array(vec![wave_u.clone(), normal_u.clone()]))]);
            let p = c.instance("Probation");
            c.set(p.clone(), "onWave", B(true)).unwrap();
            c.set(p.clone(), "loc", loc).unwrap();
            (p, wave_u, normal_u)
        };
        let (pn, wn, nn) = make_case(&cn);
        let (pl, wl, nl) = make_case(&cl);

        assert_same_result(
            &probation_reset_wave(&cn, pn.clone(), &[]),
            &call_legacy(&cl, "Probation", "resetWave", pl.clone(), &[]),
            "resetWave",
        );
        assert_same_prop(&cn, &pn, &cl, &pl, "onWave", "resetWave");
        for (u_n, u_l, tag) in [(wn, wl, "wave"), (nn, nl, "normal")] {
            assert_same_prop(&cn, &u_n, &cl, &u_l, "sost", tag);
            assert_same_prop(&cn, &u_n, &cl, &u_l, "disabled", tag);
        }
    }
}
