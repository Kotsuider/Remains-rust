//! Idiomatic, optimized Rust rewrites of PipBuck page methods (`block_21`).

use crate::native::{arg, arg_num, get_num, is_nullish, set_prop, to_i32};
use crate::{Flow, Result, Runtime, V, V::*, s};

/// AS3 `Math.round`: rounds half toward `+Infinity`, matching `Runtime::builtin`.
#[inline]
fn as3_round(value: f64) -> f64 {
    (value + 0.5).floor()
}

/// Clamp a PipBuck map zoom scale into `[1.0, 6.0]`, preserving `NaN`.
#[inline]
fn clamp_map_scale(scale: f64) -> f64 {
    scale.clamp(1.0, 6.0)
}

/// Rescale a coordinate around `center` from `old_scale` to `new_scale`.
#[inline]
fn rescale_around(pos: f64, center: f64, new_scale: f64, old_scale: f64) -> f64 {
    (pos - center) * new_scale / old_scale + center
}

/// Clamp a vendor buy/sell removal count against `selected` using AS3 `int` truncation.
#[inline]
fn clamp_removal_qty(selected: f64, requested: i32) -> i32 {
    if selected < f64::from(requested) {
        to_i32(selected)
    } else {
        requested
    }
}

/// Format a ratio as an AS3 tenth-of-a-percent string: `Math.round(ratio * 1000) / 10 + "%"`.
#[inline]
fn format_tenth_percent(ratio: f64) -> String {
    let pct = as3_round(ratio * 1000.0) / 10.0;
    if pct == 0.0 {
        "0%".into()
    } else if pct.is_infinite() {
        if pct > 0.0 {
            "Infinity%".into()
        } else {
            "-Infinity%".into()
        }
    } else {
        format!("{pct}%")
    }
}

/// Look up `<tag attr="...">` in `node`, returning `Some(attr_list)` even when the value is `"0"`.
fn find_xml_attr(c: &Runtime, node: &V, tag: &str, attr: &V) -> Result<Option<V>> {
    let child = c.get(node.clone(), tag)?;
    if !c.truth(c.call(child.clone(), "length", vec![])?) {
        return Ok(None);
    }
    let attr_list = c.call(child, "attribute", vec![attr.clone()])?;
    if c.truth(c.call(attr_list.clone(), "length", vec![])?) {
        Ok(Some(attr_list))
    } else {
        Ok(None)
    }
}

// @as3 ported fe.inter.PipPageInfo.isKol | Check whether an item has non-negative quantity or belongs to category "1".
pub(crate) fn info_is_kol(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let item = arg(args, 0);
    let has_kol = c.num(c.get(item.clone(), "kol")?) >= 0.0;
    let matched = has_kol || c.equal(c.get(item, "cat")?, s("1"));
    Ok(B(matched))
}

// @as3 ported fe.inter.PipPageInfo.getParam | Read an XML attribute from a child tag with optional fallback node.
pub(crate) fn info_get_param(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let primary = arg(args, 0);
    let fallback = arg(args, 1);
    let tag = c.text(c.coerce(arg(args, 2), "String"));
    let attr = c.coerce(arg(args, 3), "String");

    if c.equal(c.call(primary.clone(), "length", vec![])?, N(0.0)) {
        return Ok(Null);
    }
    if let Some(found) = find_xml_attr(c, &primary, &tag, &attr)? {
        return Ok(found);
    }
    if is_nullish(&fallback) || c.equal(c.call(fallback.clone(), "length", vec![])?, N(0.0)) {
        return Ok(Null);
    }
    Ok(find_xml_attr(c, &fallback, &tag, &attr)?.unwrap_or(Null))
}

// @as3 ported fe.inter.PipPageInfo.onMouseDown | Start dragging the visible map container.
pub(crate) fn info_on_mouse_down(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let vis_map = c.get(me, "visMap")?;
    let vmap = c.get(vis_map, "vmap")?;
    c.call(vmap, "startDrag", vec![])?;
    Ok(U)
}

// @as3 ported fe.inter.PipPageInfo.funCenter | Center the visible map on the player marker.
pub(crate) fn info_fun_center(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let vis_map = c.get(me.clone(), "visMap")?;
    let vmap = c.get(vis_map.clone(), "vmap")?;
    let fon = c.get(vis_map, "fon")?;
    let width = get_num(c, &fon, "width")?;
    let pl_tag = c.get(me, "plTag")?;
    let tag_x = get_num(c, &pl_tag, "x")?;
    set_prop(c, &vmap, "x", N(width / 2.0 - tag_x))?;

    let height = get_num(c, &fon, "height")?;
    let tag_y = get_num(c, &pl_tag, "y")?;
    set_prop(c, &vmap, "y", N(height / 2.0 - tag_y))?;
    Ok(U)
}

// @as3 ported fe.inter.PipPageInfo.setMapSize | Clamp map scale, rescale map around a pivot, and reposition player marker.
pub(crate) fn info_set_map_size(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let center_x = arg_num(c, args, 0, 350.0);
    let center_y = arg_num(c, args, 1, 285.0);

    let mut map_scale = c.get(me.clone(), "mapScale")?;
    let mut scale_num = c.num(map_scale.clone());
    let clamped = clamp_map_scale(scale_num);
    if !scale_num.is_nan() && clamped != scale_num {
        map_scale = c.set(me.clone(), "mapScale", N(clamped))?;
        scale_num = clamped;
    }

    let map = c.get(me.clone(), "map")?;
    let applied_scale = c.set(map.clone(), "scaleY", map_scale.clone())?;
    set_prop(c, &map, "scaleX", applied_scale)?;

    let vmap = c.get(c.get(me.clone(), "visMap")?, "vmap")?;
    let old_scale = get_num(c, &me, "ms")?;
    let new_x = rescale_around(get_num(c, &vmap, "x")?, center_x, scale_num, old_scale);
    let new_y = rescale_around(get_num(c, &vmap, "y")?, center_y, scale_num, old_scale);
    set_prop(c, &vmap, "x", N(new_x))?;
    set_prop(c, &vmap, "y", N(new_y))?;

    let pl_tag = c.get(me.clone(), "plTag")?;
    let world = c.class("World");
    let land = c.get(c.get(world.clone(), "w")?, "land")?;
    let tag_x = get_num(c, &land, "ggX")? / get_num(c, &world, "tileX")? * scale_num;
    set_prop(c, &pl_tag, "x", N(tag_x))?;
    let tag_y = get_num(c, &land, "ggY")? / get_num(c, &world, "tileY")? * scale_num;
    set_prop(c, &pl_tag, "y", N(tag_y))?;

    set_prop(c, &me, "ms", map_scale)?;
    Ok(U)
}

// @as3 ported fe.inter.PipPageInfo.funWMapClick | Trace the clicked world-map marker's name.
pub(crate) fn info_fun_wmap_click(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let target = c.get(arg(args, 0), "currentTarget")?;
    let name = c.get(target, "name")?;
    c.global("trace", vec![name])?;
    Ok(U)
}

// @as3 ported fe.inter.PipPageInfo.funWMapOver | No-op hover handler for world-map markers.
pub(crate) fn info_fun_wmap_over(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(U)
}

// @as3 ported fe.inter.PipPageInv.step | Advance hover timer and clear new-item marker once it expires.
pub(crate) fn inv_step(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut over_t = c.get(me.clone(), "over_t")?;
    let over_t_num = c.num(over_t.clone());
    if over_t_num > 0.0 {
        over_t = c.set(me.clone(), "over_t", N(over_t_num - 1.0))?;
    }
    if c.num(over_t) != 1.0 {
        return Ok(U);
    }
    let over_item = c.get(me.clone(), "overItem")?;
    if !c.truth(over_item.clone()) {
        return Ok(U);
    }

    let result = (|| -> Result<()> {
        let fav = c.get(over_item, "fav")?;
        let fav_text = c.get(fav.clone(), "text")?;
        if c.equal(fav_text.clone(), s("☩")) || c.equal(fav_text, s("+")) {
            set_prop(c, &fav, "text", s(""))?;
        }
        let inv = c.get(me.clone(), "inv")?;
        let items = c.get(inv, "items")?;
        let over_id = c.text(c.get(me, "overId")?);
        let entry = c.get(items, &over_id)?;
        set_prop(c, &entry, "nov", N(0.0))
    })();
    if let Err(other) = result
        && !matches!(other, Flow::Error(_))
    {
        return Err(other);
    }
    Ok(U)
}

// @as3 ported fe.inter.PipPageMed.setStatItem | Populate a medical list row MovieClip from an entry object.
pub(crate) fn med_set_stat_item(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let clip = arg(args, 0);
    let data = arg(args, 1);

    let data_id = c.get(data.clone(), "id")?;
    let clip_id = c.get(clip.clone(), "id")?;
    let id_text = if is_nullish(&data_id) { s("") } else { data_id };
    set_prop(c, &clip_id, "text", id_text)?;
    set_prop(c, &clip_id, "visible", B(false))?;

    let hpbar = c.get(clip.clone(), "hpbar")?;
    set_prop(c, &hpbar, "visible", B(false))?;

    let nazv = c.get(clip.clone(), "nazv")?;
    set_prop(c, &nazv, "text", c.get(data.clone(), "nazv")?)?;

    let numb = c.get(clip.clone(), "numb")?;
    set_prop(c, &numb, "text", c.get(data.clone(), "lvl")?)?;

    let data_price = c.get(data.clone(), "price")?;
    let clip_price = c.get(clip, "price")?;
    let price_text = if is_nullish(&data_price) {
        s("")
    } else {
        N(as3_round(c.num(data_price)))
    };
    set_prop(c, &clip_price, "text", price_text)?;

    let data_bar = c.get(data, "bar")?;
    if !is_nullish(&data_bar) {
        set_prop(c, &hpbar, "visible", B(true))?;
        let bar = c.get(hpbar, "bar")?;
        set_prop(c, &bar, "scaleX", data_bar)?;
    }
    Ok(U)
}

// @as3 ported fe.inter.PipPageOpt.setVisKey | Display a key binding label or fall back to a key frame.
pub(crate) fn opt_set_vis_key(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let key_code = arg(args, 0);
    let vis = arg(args, 1);

    let txt = c.get(vis.clone(), "txt")?;
    set_prop(c, &txt, "text", s(""))?;
    c.call(vis.clone(), "gotoAndStop", vec![N(1.0)])?;
    if is_nullish(&key_code) {
        return Ok(U);
    }

    let result = (|| -> Result<()> {
        let world = c.class("World");
        let ctr = c.get(c.get(world, "w")?, "ctr")?;
        let key_names = c.get(ctr, "keyNames")?;
        let label = c.get(key_names, &c.text(key_code.clone()))?;
        set_prop(c, &txt, "text", label)
    })();
    match result {
        Ok(()) => {}
        Err(Flow::Error(_)) => {
            c.call(vis, "gotoAndStop", vec![key_code])?;
        }
        Err(other) => return Err(other),
    }
    Ok(U)
}

// @as3 ported fe.inter.PipPageOpt.selectHandler | Trigger loading of the selected options file.
pub(crate) fn opt_select_handler(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let file = c.get(me, "file")?;
    c.call(file, "load", vec![])?;
    Ok(U)
}

// @as3 ported fe.inter.PipPageStat.unselSkill | Decrement a skill's allocated level and refund one skill point.
pub(crate) fn stat_unsel_skill(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let skill_id = c.text(c.coerce(arg(args, 0), "String"));
    let skills = c.get(me.clone(), "skills")?;
    let skill = c.get(skills, &skill_id)?;
    let lvl = c.get(skill.clone(), "lvl")?;
    let min_lvl = c.get(skill.clone(), "minlvl")?;
    if c.truth(c.bin(">", lvl.clone(), min_lvl)) {
        set_prop(c, &skill, "lvl", N(c.num(lvl) - 1.0))?;
        let skill_points = get_num(c, &me, "skillPoint")?;
        set_prop(c, &me, "skillPoint", N(skill_points + 1.0))?;
    }
    Ok(U)
}

// @as3 ported fe.inter.PipPageVault.nsClick | Stop propagation of a vault mouse click event.
pub(crate) fn vault_ns_click(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    c.call(arg(args, 0), "stopPropagation", vec![])?;
    Ok(U)
}

// @as3 ported fe.inter.PipPageVault.checkAmmo | Check whether an ammo item matches any compatible weapon in inventory.
pub(crate) fn vault_check_ammo(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let item = arg(args, 0);
    let mut target_id = c.coerce(c.get(item.clone(), "id")?, "String");
    if c.equal(c.get(item.clone(), "tip")?, s("a")) {
        let xml = c.get(item, "xml")?;
        if c.truth(xml.clone()) {
            let base = c.get(xml, "@base")?;
            if c.truth(c.call(base.clone(), "length", vec![])?) {
                target_id = c.coerce(base, "String");
            }
        }
    }

    let weapons = c.get(c.get(me, "inv")?, "weapons")?;
    for weapon in c.items(weapons, true)? {
        if is_nullish(&weapon) {
            continue;
        }
        let respect = c.get(weapon.clone(), "respect")?;
        if !c.equal(respect.clone(), N(0.0)) && !c.equal(respect, N(2.0)) {
            continue;
        }
        if c.equal(c.get(weapon.clone(), "tip")?, N(4.0))
            && c.equal(target_id.clone(), c.get(weapon.clone(), "id")?)
        {
            return Ok(B(true));
        }
        if c.equal(target_id.clone(), c.get(weapon, "ammoBase")?) {
            return Ok(B(true));
        }
    }
    Ok(B(false))
}

// @as3 ported fe.inter.PipPageVend.unselBuy | Remove selected quantity from a vendor row and adjust total buy/sell price.
pub(crate) fn vend_unsel_buy(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let item = arg(args, 0);
    let requested = to_i32(arg_num(c, args, 1, 1.0));
    if is_nullish(&item) {
        return Ok(U);
    }
    let selected = get_num(c, &item, "bou")?;
    if selected <= 0.0 {
        return Ok(U);
    }

    let qty = clamp_removal_qty(selected, requested);
    set_prop(c, &item, "bou", N(selected - f64::from(qty)))?;

    let page2 = c.get(me.clone(), "page2")?;
    if c.equal(page2.clone(), N(1.0)) {
        let vend = c.get(me, "vend")?;
        let kol_bou = get_num(c, &vend, "kolBou")?;
        let delta = get_num(c, &item, "price")? * get_num(c, &item, "mp")? * f64::from(qty);
        set_prop(c, &vend, "kolBou", N(kol_bou - delta))?;
    } else if c.equal(page2, N(2.0)) {
        let vend = c.get(me, "vend")?;
        let kol_sell = get_num(c, &vend, "kolSell")?;
        let delta = get_num(c, &item, "price")? * f64::from(qty);
        set_prop(c, &vend, "kolSell", N(kol_sell - delta))?;
    }
    Ok(U)
}

// @as3 ported fe.inter.PipPageVend.nsClick | Stop propagation of a vendor mouse click event.
pub(crate) fn vend_ns_click(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    c.call(arg(args, 0), "stopPropagation", vec![])?;
    Ok(U)
}

// @as3 ported fe.inter.PipPageWork.setStatItem | Populate a workbench list row MovieClip according to the active sub-page.
pub(crate) fn work_set_stat_item(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let clip = arg(args, 0);
    let data = arg(args, 1);

    let rid = c.get(clip.clone(), "rid")?;
    set_prop(c, &rid, "visible", B(false))?;

    let clip_id = c.get(clip.clone(), "id")?;
    set_prop(c, &clip_id, "text", c.get(data.clone(), "id")?)?;

    let clip_cat = c.get(clip.clone(), "cat")?;
    set_prop(c, &clip_cat, "text", c.get(data.clone(), "tip")?)?;

    let nazv = c.get(clip.clone(), "nazv")?;
    set_prop(c, &nazv, "text", c.get(data.clone(), "nazv")?)?;

    let cat_visible = c.set(clip_cat, "visible", B(false))?;
    set_prop(c, &clip_id, "visible", cat_visible)?;

    let ramka = c.get(clip.clone(), "ramka")?;
    set_prop(c, &ramka, "visible", B(false))?;

    let mass = c.get(clip.clone(), "mass")?;
    set_prop(c, &mass, "text", s(""))?;

    let fav = c.get(clip.clone(), "fav")?;
    set_prop(c, &fav, "text", s(""))?;

    let clip_hp = c.get(clip.clone(), "hp")?;
    let clip_ammotip = c.get(clip.clone(), "ammotip")?;
    let ammotip_text = c.set(clip_ammotip.clone(), "text", s(""))?;
    set_prop(c, &clip_hp, "text", ammotip_text)?;

    set_prop(c, &clip, "alpha", N(1.0))?;

    let page2 = c.get(me.clone(), "page2")?;
    if c.equal(page2.clone(), N(1.0)) {
        if get_num(c, &data, "ok")? > 1.0 {
            set_prop(c, &clip, "alpha", N(0.5))?;
        }
        let kol = c.get(data, "kol")?;
        if c.num(kol.clone()) > 0.0 {
            set_prop(c, &clip_hp, "text", kol)?;
        }
    } else if c.equal(page2, N(3.0)) {
        let hp_ratio = get_num(c, &data, "hp")? / get_num(c, &data, "maxhp")?;
        set_prop(c, &clip_hp, "text", S(format_tenth_percent(hp_ratio)))?;

        let pers = c.get(c.get(me, "gg")?, "pers")?;
        let rep_ratio = get_num(c, &data, "rep")? * get_num(c, &pers, "repairMult")?;
        set_prop(c, &clip_ammotip, "text", S(format_tenth_percent(rep_ratio)))?;
    }

    let ammo = c.get(clip, "ammo")?;
    set_prop(c, &ammo, "text", s(""))?;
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

    fn recording_host(c: &Runtime, obj: V, name: &str, args: &[V]) -> Result<V> {
        HOST_LOG.with(|log| {
            log.borrow_mut()
                .push(format!("{}.{name}({args:?})", c.class_name(obj)));
        });
        Ok(U)
    }

    fn take_host_log() -> Vec<String> {
        HOST_LOG.with(|log| std::mem::take(&mut *log.borrow_mut()))
    }

    fn new_pair() -> (Runtime, Runtime) {
        (Runtime::default(), Runtime::default())
    }

    fn new_recording_pair() -> (Runtime, Runtime) {
        (
            Runtime::new(1, recording_host),
            Runtime::new(1, recording_host),
        )
    }

    fn assert_same_tree(
        c_n: &Runtime,
        v_n: &V,
        c_l: &Runtime,
        v_l: &V,
        keys: &[&str],
        label: &str,
    ) {
        assert_eq!(
            snapshot_props(c_n, v_n),
            snapshot_props(c_l, v_l),
            "{label}: root snapshot mismatch"
        );
        for &key in keys {
            let child_n = c_n.get(v_n.clone(), key).unwrap();
            let child_l = c_l.get(v_l.clone(), key).unwrap();
            assert_eq!(
                snapshot_props(c_n, &child_n),
                snapshot_props(c_l, &child_l),
                "{label}.{key}: child snapshot mismatch"
            );
        }
    }

    #[test]
    fn pure_helpers_edge_cases() {
        assert_eq!(as3_round(0.5), 1.0);
        assert_eq!(as3_round(2.4), 2.0);
        assert_eq!(as3_round(-0.5), 0.0);
        assert_eq!(as3_round(-1.6), -2.0);
        assert!(as3_round(f64::NAN).is_nan());

        assert_eq!(clamp_map_scale(0.25), 1.0);
        assert_eq!(clamp_map_scale(1.0), 1.0);
        assert_eq!(clamp_map_scale(3.5), 3.5);
        assert_eq!(clamp_map_scale(6.0), 6.0);
        assert_eq!(clamp_map_scale(9.0), 6.0);
        assert!(clamp_map_scale(f64::NAN).is_nan());

        assert_eq!(rescale_around(450.0, 350.0, 4.0, 2.0), 550.0);
        assert_eq!(rescale_around(350.0, 350.0, 6.0, 1.0), 350.0);

        assert_eq!(clamp_removal_qty(3.0, 5), 3);
        assert_eq!(clamp_removal_qty(3.9, 5), 3);
        assert_eq!(clamp_removal_qty(5.0, 2), 2);
        assert_eq!(clamp_removal_qty(3.0, -2), -2);
        assert_eq!(clamp_removal_qty(f64::NAN, 5), 5);

        assert_eq!(format_tenth_percent(0.0), "0%");
        assert_eq!(format_tenth_percent(-0.0), "0%");
        assert_eq!(format_tenth_percent(-0.0001), "0%");
        assert_eq!(format_tenth_percent(0.12345), "12.3%");
        assert_eq!(format_tenth_percent(0.12355), "12.4%");
        assert_eq!(format_tenth_percent(1.0), "100%");
        assert_eq!(format_tenth_percent(f64::INFINITY), "Infinity%");
        assert_eq!(format_tenth_percent(f64::NEG_INFINITY), "-Infinity%");
        assert_eq!(format_tenth_percent(f64::NAN), "NaN%");
    }

    #[test]
    fn info_is_kol_parity() {
        let cases: &[(&str, V, V, V, V)] = &[
            ("zero kol", N(0.0), s("9"), N(0.0), V::U),
            ("positive kol", N(5.0), s("2"), N(1.0), V::U),
            ("neg kol cat 1", N(-1.0), s("1"), N(2.0), V::U),
            ("neg kol cat 2", N(-1.0), s("2"), N(0.0), V::U),
            ("neg kol cat num 1", N(-1.0), N(1.0), N(0.0), V::U),
            ("neg kol cat 01", N(-1.0), s("01"), N(0.0), V::U),
            ("undef kol cat 1", U, s("1"), N(0.0), V::U),
            ("undef kol cat 0", U, s("0"), N(0.0), V::U),
            ("null kol", Null, s("0"), N(0.0), V::U),
            ("nan kol cat 9", N(f64::NAN), s("9"), N(0.0), V::U),
        ];
        for (label, kol, cat, idx, arr) in cases {
            let (c_n, c_l) = new_pair();
            let me_n = c_n.instance("PipPageInfo");
            let me_l = c_l.instance("PipPageInfo");
            let item_n = c_n.object(&[("kol", kol.clone()), ("cat", cat.clone())]);
            let item_l = c_l.object(&[("kol", kol.clone()), ("cat", cat.clone())]);
            let got = info_is_kol(&c_n, me_n, &[item_n, idx.clone(), arr.clone()]);
            let exp = call_legacy(
                &c_l,
                "PipPageInfo",
                "isKol",
                me_l,
                &[item_l, idx.clone(), arr.clone()],
            );
            assert_same_result(&got, &exp, label);
        }

        // Missing receiver must error identically.
        let (c_n, c_l) = new_pair();
        let got = info_is_kol(&c_n, c_n.instance("PipPageInfo"), &[Null]);
        let exp = call_legacy(
            &c_l,
            "PipPageInfo",
            "isKol",
            c_l.instance("PipPageInfo"),
            &[Null],
        );
        assert_same_result(&got, &exp, "null receiver");
    }

    #[test]
    fn info_get_param_parity() {
        let cases: &[(&str, &str, Option<&str>, V, V)] = &[
            (
                "primary zero attr",
                "<i/>",
                Some("<i/>"),
                s("com"),
                s("price"),
            ),
            (
                "primary empty attr",
                "<i/>",
                Some("<i/>"),
                s("com"),
                s("empty"),
            ),
            ("fallback attr", "<i/>", Some("<i/>"), s("com"), s("sell")),
            ("both absent", "<i/>", Some("<i/>"), s("com"), s("nope")),
            ("no fallback", "<i/>", None, s("com"), s("sell")),
            ("null tag", "<i/>", Some("<i/>"), Null, s("price")),
            ("undef attr", "<i/>", Some("<i/>"), s("com"), U),
        ];
        for (label, _, has_fb, tag, attr) in cases {
            let (c_n, c_l) = new_pair();
            let me_n = c_n.instance("PipPageInfo");
            let me_l = c_l.instance("PipPageInfo");
            let p_xml = "<item><com price='0' empty=''/><null null='ok'/></item>";
            let f_xml = "<item><com price='10' sell='5'/><null null='fb'/></item>";
            let p_n = c_n.xml(p_xml).unwrap();
            let p_l = c_l.xml(p_xml).unwrap();
            let f_n = if has_fb.is_some() {
                c_n.xml(f_xml).unwrap()
            } else {
                Null
            };
            let f_l = if has_fb.is_some() {
                c_l.xml(f_xml).unwrap()
            } else {
                Null
            };
            let got = info_get_param(&c_n, me_n, &[p_n, f_n, tag.clone(), attr.clone()]);
            let exp = call_legacy(
                &c_l,
                "PipPageInfo",
                "getParam",
                me_l,
                &[p_l, f_l, tag.clone(), attr.clone()],
            );
            match (&got, &exp) {
                (Ok(a), Ok(b)) => assert_eq!(c_n.text(a.clone()), c_l.text(b.clone()), "{label}"),
                _ => assert_same_result(&got, &exp, label),
            }
            assert_eq!(
                matches!(got, Ok(Null)),
                matches!(exp, Ok(Null)),
                "{label}: nullness mismatch"
            );
        }

        // Empty XMLList primary returns Null even when secondary has the attribute.
        let (c_n, c_l) = new_pair();
        let p_n = c_n.get(c_n.xml("<r/>").unwrap(), "missing").unwrap();
        let p_l = c_l.get(c_l.xml("<r/>").unwrap(), "missing").unwrap();
        let f_n = c_n.xml("<r><com sell='7'/></r>").unwrap();
        let f_l = c_l.xml("<r><com sell='7'/></r>").unwrap();
        let got = info_get_param(
            &c_n,
            c_n.instance("PipPageInfo"),
            &[p_n, f_n, s("com"), s("sell")],
        );
        let exp = call_legacy(
            &c_l,
            "PipPageInfo",
            "getParam",
            c_l.instance("PipPageInfo"),
            &[p_l, f_l, s("com"), s("sell")],
        );
        assert_same_result(&got, &exp, "empty primary XMLList");

        // Primary missing receiver errors identically.
        let (c_n, c_l) = new_pair();
        let got = info_get_param(
            &c_n,
            c_n.instance("PipPageInfo"),
            &[Null, Null, s("com"), s("price")],
        );
        let exp = call_legacy(
            &c_l,
            "PipPageInfo",
            "getParam",
            c_l.instance("PipPageInfo"),
            &[Null, Null, s("com"), s("price")],
        );
        assert_same_result(&got, &exp, "null primary");

        // Primary missing tag, secondary is empty XMLList.
        let (c_n, c_l) = new_pair();
        let p_n = c_n.xml("<r/>").unwrap();
        let p_l = c_l.xml("<r/>").unwrap();
        let f_n = c_n.get(c_n.xml("<r/>").unwrap(), "missing").unwrap();
        let f_l = c_l.get(c_l.xml("<r/>").unwrap(), "missing").unwrap();
        let got = info_get_param(
            &c_n,
            c_n.instance("PipPageInfo"),
            &[p_n, f_n, s("com"), s("sell")],
        );
        let exp = call_legacy(
            &c_l,
            "PipPageInfo",
            "getParam",
            c_l.instance("PipPageInfo"),
            &[p_l, f_l, s("com"), s("sell")],
        );
        assert_same_result(&got, &exp, "empty fallback XMLList");
    }

    #[test]
    fn info_on_mouse_down_parity() {
        let (c_n, c_l) = new_recording_pair();
        let build = |c: &Runtime| {
            let me = c.instance("PipPageInfo");
            let vmap = c.instance("MovieClip");
            let vis = c.object(&[("vmap", vmap)]);
            c.set(me.clone(), "visMap", vis).unwrap();
            me
        };
        let me_n = build(&c_n);
        let me_l = build(&c_l);
        take_host_log();
        let got = info_on_mouse_down(&c_n, me_n, &[Null]);
        let log_n = take_host_log();
        let exp = call_legacy(&c_l, "PipPageInfo", "onMouseDown", me_l, &[Null]);
        let log_l = take_host_log();
        assert_same_result(&got, &exp, "onMouseDown");
        assert_eq!(log_n, log_l);
        assert_eq!(log_n, vec!["MovieClip.startDrag([])"]);
    }

    #[test]
    fn info_fun_center_parity() {
        let (c_n, c_l) = new_pair();
        let build = |c: &Runtime| {
            let me = c.instance("PipPageInfo");
            let vmap = c.object(&[("x", N(0.0)), ("y", N(0.0))]);
            let fon = c.object(&[("width", N(701.0)), ("height", N(570.0))]);
            let vis = c.object(&[("vmap", vmap.clone()), ("fon", fon)]);
            let pl = c.object(&[("x", N(123.5)), ("y", N(-42.0))]);
            c.set(me.clone(), "visMap", vis).unwrap();
            c.set(me.clone(), "plTag", pl).unwrap();
            (me, vmap)
        };
        let (me_n, vmap_n) = build(&c_n);
        let (me_l, vmap_l) = build(&c_l);
        let got = info_fun_center(&c_n, me_n, &[U]);
        let exp = call_legacy(&c_l, "PipPageInfo", "funCenter", me_l, &[U]);
        assert_same_result(&got, &exp, "funCenter");
        assert_same_prop(&c_n, &vmap_n, &c_l, &vmap_l, "x", "vmap");
        assert_same_prop(&c_n, &vmap_n, &c_l, &vmap_l, "y", "vmap");
    }

    #[test]
    fn info_set_map_size_parity() {
        let cases: &[(&str, V, Vec<V>)] = &[
            ("default pivot in range", N(2.0), vec![]),
            ("clamp high", N(12.0), vec![N(400.0), N(200.0)]),
            ("clamp low", N(0.25), vec![N(100.0), N(50.0)]),
            ("nan scale", N(f64::NAN), vec![N(350.0), N(285.0)]),
            ("string scale", s("3"), vec![N(250.0), N(150.0)]),
        ];
        for (label, scale, args) in cases {
            let (c_n, c_l) = new_pair();
            let build = |c: &Runtime| {
                let me = c.instance("PipPageInfo");
                let map = c.object(&[("scaleX", N(1.0)), ("scaleY", N(1.0))]);
                let vmap = c.object(&[("x", N(400.0)), ("y", N(200.0))]);
                let vis = c.object(&[("vmap", vmap.clone())]);
                let pl = c.object(&[("x", N(0.0)), ("y", N(0.0))]);
                let world = c.class("World");
                let land = c.object(&[("ggX", N(160.0)), ("ggY", N(80.0))]);
                let w = c.object(&[("land", land)]);
                c.set(world.clone(), "w", w).unwrap();
                c.set(world.clone(), "tileX", N(32.0)).unwrap();
                c.set(world, "tileY", N(16.0)).unwrap();
                c.set(me.clone(), "mapScale", scale.clone()).unwrap();
                c.set(me.clone(), "ms", N(2.0)).unwrap();
                c.set(me.clone(), "map", map.clone()).unwrap();
                c.set(me.clone(), "visMap", vis).unwrap();
                c.set(me.clone(), "plTag", pl.clone()).unwrap();
                (me, map, vmap, pl)
            };
            let (me_n, map_n, vmap_n, pl_n) = build(&c_n);
            let (me_l, map_l, vmap_l, pl_l) = build(&c_l);
            let got = info_set_map_size(&c_n, me_n.clone(), args);
            let exp = call_legacy(&c_l, "PipPageInfo", "setMapSize", me_l.clone(), args);
            assert_same_result(&got, &exp, label);
            assert_same_prop(&c_n, &me_n, &c_l, &me_l, "mapScale", label);
            assert_same_prop(&c_n, &me_n, &c_l, &me_l, "ms", label);
            assert_eq!(
                snapshot_props(&c_n, &map_n),
                snapshot_props(&c_l, &map_l),
                "{label} map"
            );
            assert_eq!(
                snapshot_props(&c_n, &vmap_n),
                snapshot_props(&c_l, &vmap_l),
                "{label} vmap"
            );
            assert_eq!(
                snapshot_props(&c_n, &pl_n),
                snapshot_props(&c_l, &pl_l),
                "{label} plTag"
            );
        }
    }

    #[test]
    fn info_fun_wmap_click_and_over_parity() {
        let (c_n, c_l) = new_pair();
        let ev_n = c_n.object(&[("currentTarget", c_n.object(&[("name", s("marker_1"))]))]);
        let ev_l = c_l.object(&[("currentTarget", c_l.object(&[("name", s("marker_1"))]))]);
        let got = info_fun_wmap_click(&c_n, c_n.instance("PipPageInfo"), &[ev_n]);
        let exp = call_legacy(
            &c_l,
            "PipPageInfo",
            "funWMapClick",
            c_l.instance("PipPageInfo"),
            &[ev_l],
        );
        assert_same_result(&got, &exp, "funWMapClick ok");

        let got = info_fun_wmap_click(&c_n, c_n.instance("PipPageInfo"), &[Null]);
        let exp = call_legacy(
            &c_l,
            "PipPageInfo",
            "funWMapClick",
            c_l.instance("PipPageInfo"),
            &[Null],
        );
        assert_same_result(&got, &exp, "funWMapClick null event");

        let got = info_fun_wmap_over(&c_n, c_n.instance("PipPageInfo"), &[Null]);
        let exp = call_legacy(
            &c_l,
            "PipPageInfo",
            "funWMapOver",
            c_l.instance("PipPageInfo"),
            &[Null],
        );
        assert_same_result(&got, &exp, "funWMapOver");
    }

    #[test]
    fn inv_step_parity() {
        let cases: &[(&str, f64, &str, bool, bool)] = &[
            ("idle zero", 0.0, "☩", true, true),
            ("tick down no clear", 3.0, "☩", true, true),
            ("expire clears cross", 2.0, "☩", true, true),
            ("expire clears plus", 2.0, "+", true, true),
            ("expire keeps star", 2.0, "★", true, true),
            ("expire no overItem", 2.0, "☩", false, true),
            ("expire swallows missing inv", 2.0, "+", true, false),
        ];
        for &(label, over_t, fav_txt, has_item, has_inv) in cases {
            let (c_n, c_l) = new_pair();
            let build = |c: &Runtime| {
                let me = c.instance("PipPageInv");
                let fav = c.object(&[("text", s(fav_txt))]);
                let item = c.object(&[("fav", fav.clone())]);
                let entry = c.object(&[("nov", N(1.0))]);
                let items = c.object(&[("itm7", entry.clone())]);
                let inv = c.object(&[("items", items)]);
                c.set(me.clone(), "over_t", N(over_t)).unwrap();
                c.set(me.clone(), "overId", s("itm7")).unwrap();
                c.set(me.clone(), "overItem", if has_item { item } else { Null })
                    .unwrap();
                c.set(me.clone(), "inv", if has_inv { inv } else { Null })
                    .unwrap();
                (me, fav, entry)
            };
            let (me_n, fav_n, entry_n) = build(&c_n);
            let (me_l, fav_l, entry_l) = build(&c_l);
            let got = inv_step(&c_n, me_n.clone(), &[]);
            let exp = call_legacy(&c_l, "PipPageInv", "step", me_l.clone(), &[]);
            assert_same_result(&got, &exp, label);
            assert_same_prop(&c_n, &me_n, &c_l, &me_l, "over_t", label);
            assert_eq!(
                snapshot_props(&c_n, &fav_n),
                snapshot_props(&c_l, &fav_l),
                "{label} fav"
            );
            assert_eq!(
                snapshot_props(&c_n, &entry_n),
                snapshot_props(&c_l, &entry_l),
                "{label} entry"
            );
        }

        // Missing fav inside try block still swallows error and leaves nov untouched.
        let (c_n, c_l) = new_pair();
        let build = |c: &Runtime| {
            let me = c.instance("PipPageInv");
            let entry = c.object(&[("nov", N(1.0))]);
            let inv = c.object(&[("items", c.object(&[("1", entry.clone())]))]);
            c.set(me.clone(), "over_t", N(2.0)).unwrap();
            c.set(me.clone(), "overId", N(1.0)).unwrap();
            c.set(me.clone(), "overItem", c.object(&[("fav", Null)]))
                .unwrap();
            c.set(me.clone(), "inv", inv).unwrap();
            (me, entry)
        };
        let (me_n, entry_n) = build(&c_n);
        let (me_l, entry_l) = build(&c_l);
        let got = inv_step(&c_n, me_n, &[]);
        let exp = call_legacy(&c_l, "PipPageInv", "step", me_l, &[]);
        assert_same_result(&got, &exp, "missing fav");
        assert_same_prop(&c_n, &entry_n, &c_l, &entry_l, "nov", "missing fav");
    }

    #[test]
    fn med_set_stat_item_parity() {
        let cases: &[(&str, V, V, V)] = &[
            ("full row", s("rad"), N(12.5), N(0.75)),
            ("null optional fields", Null, Null, Null),
            ("undef optional fields", U, U, U),
            ("zero bar shown", s("hp"), N(0.0), N(0.0)),
            ("negative rounding", s("psy"), N(-1.5), N(0.2)),
        ];
        for (label, id, price, bar) in cases {
            let (c_n, c_l) = new_pair();
            let build = |c: &Runtime| {
                let me = c.instance("PipPageMed");
                let inner_bar = c.object(&[("scaleX", N(1.0))]);
                let hpbar = c.object(&[("visible", B(true)), ("bar", inner_bar.clone())]);
                let clip = c.object(&[
                    ("id", c.object(&[("text", s("old")), ("visible", B(true))])),
                    ("hpbar", hpbar),
                    ("nazv", c.object(&[("text", s(""))])),
                    ("numb", c.object(&[("text", s(""))])),
                    ("price", c.object(&[("text", s("old"))])),
                ]);
                let data = c.object(&[
                    ("id", id.clone()),
                    ("nazv", s("Stimpak")),
                    ("lvl", N(3.0)),
                    ("price", price.clone()),
                    ("bar", bar.clone()),
                ]);
                (me, clip, inner_bar, data)
            };
            let (me_n, clip_n, bar_n, data_n) = build(&c_n);
            let (me_l, clip_l, bar_l, data_l) = build(&c_l);
            let got = med_set_stat_item(&c_n, me_n, &[clip_n.clone(), data_n]);
            let exp = call_legacy(
                &c_l,
                "PipPageMed",
                "setStatItem",
                me_l,
                &[clip_l.clone(), data_l],
            );
            assert_same_result(&got, &exp, label);
            assert_same_tree(
                &c_n,
                &clip_n,
                &c_l,
                &clip_l,
                &["id", "hpbar", "nazv", "numb", "price"],
                label,
            );
            assert_eq!(
                snapshot_props(&c_n, &bar_n),
                snapshot_props(&c_l, &bar_l),
                "{label} inner bar"
            );
        }
    }

    #[test]
    fn opt_set_vis_key_parity() {
        let cases: &[(&str, V, bool)] = &[
            ("mapped key", N(65.0), true),
            ("null key", Null, true),
            ("undef key", U, true),
            ("missing world falls back to gotoAndStop", N(32.0), false),
        ];
        for (label, key, has_world) in cases {
            let (c_n, c_l) = new_pair();
            let build = |c: &Runtime| {
                let me = c.instance("PipPageOpt");
                let txt = c.object(&[("text", s("old"))]);
                let vis = c.object(&[("txt", txt.clone())]);
                let world = c.class("World");
                if *has_world {
                    let key_names = c.object(&[("65", s("A"))]);
                    let ctr = c.object(&[("keyNames", key_names)]);
                    c.set(world, "w", c.object(&[("ctr", ctr)])).unwrap();
                } else {
                    c.set(world, "w", Null).unwrap();
                }
                (me, vis, txt)
            };
            let (me_n, vis_n, txt_n) = build(&c_n);
            let (me_l, vis_l, txt_l) = build(&c_l);
            let got = opt_set_vis_key(&c_n, me_n, &[key.clone(), vis_n.clone()]);
            let exp = call_legacy(
                &c_l,
                "PipPageOpt",
                "setVisKey",
                me_l,
                &[key.clone(), vis_l.clone()],
            );
            assert_same_result(&got, &exp, label);
            assert_eq!(
                snapshot_props(&c_n, &vis_n),
                snapshot_props(&c_l, &vis_l),
                "{label} vis"
            );
            assert_eq!(
                snapshot_props(&c_n, &txt_n),
                snapshot_props(&c_l, &txt_l),
                "{label} txt"
            );
        }
    }

    #[test]
    fn opt_select_handler_parity() {
        let (c_n, c_l) = new_recording_pair();
        let build = |c: &Runtime| {
            let me = c.instance("PipPageOpt");
            c.set(me.clone(), "file", c.object(&[])).unwrap();
            me
        };
        let me_n = build(&c_n);
        let me_l = build(&c_l);
        take_host_log();
        let got = opt_select_handler(&c_n, me_n, &[Null]);
        let log_n = take_host_log();
        let exp = call_legacy(&c_l, "PipPageOpt", "selectHandler", me_l, &[Null]);
        let log_l = take_host_log();
        assert_same_result(&got, &exp, "selectHandler");
        assert_eq!(log_n, log_l);
        assert_eq!(log_n, vec!["Object.load([])"]);
    }

    #[test]
    fn stat_unsel_skill_parity() {
        let cases: &[(&str, V, V)] = &[
            ("above min", N(5.0), N(2.0)),
            ("equal min", N(2.0), N(2.0)),
            ("below min", N(1.0), N(2.0)),
            ("string compare", s("10"), s("2")),
        ];
        for (label, lvl, minlvl) in cases {
            let (c_n, c_l) = new_pair();
            let build = |c: &Runtime| {
                let me = c.instance("PipPageStat");
                let skill = c.object(&[("lvl", lvl.clone()), ("minlvl", minlvl.clone())]);
                let skills = c.object(&[("guns", skill.clone())]);
                c.set(me.clone(), "skills", skills).unwrap();
                c.set(me.clone(), "skillPoint", N(4.0)).unwrap();
                (me, skill)
            };
            let (me_n, skill_n) = build(&c_n);
            let (me_l, skill_l) = build(&c_l);
            let got = stat_unsel_skill(&c_n, me_n.clone(), &[s("guns")]);
            let exp = call_legacy(
                &c_l,
                "PipPageStat",
                "unselSkill",
                me_l.clone(),
                &[s("guns")],
            );
            assert_same_result(&got, &exp, label);
            assert_same_prop(&c_n, &me_n, &c_l, &me_l, "skillPoint", label);
            assert_same_prop(&c_n, &skill_n, &c_l, &skill_l, "lvl", label);
        }
    }

    #[test]
    fn vault_and_vend_ns_click_parity() {
        let (c_n, c_l) = new_pair();
        let ev_n = c_n.object(&[]);
        let ev_l = c_l.object(&[]);
        let got = vault_ns_click(
            &c_n,
            c_n.instance("PipPageVault"),
            std::slice::from_ref(&ev_n),
        );
        let exp = call_legacy(
            &c_l,
            "PipPageVault",
            "nsClick",
            c_l.instance("PipPageVault"),
            std::slice::from_ref(&ev_l),
        );
        assert_same_result(&got, &exp, "vault nsClick");
        assert_same_prop(&c_n, &ev_n, &c_l, &ev_l, "$stopped", "vault nsClick");

        let ev_n2 = c_n.object(&[]);
        let ev_l2 = c_l.object(&[]);
        let got2 = vend_ns_click(
            &c_n,
            c_n.instance("PipPageVend"),
            std::slice::from_ref(&ev_n2),
        );
        let exp2 = call_legacy(
            &c_l,
            "PipPageVend",
            "nsClick",
            c_l.instance("PipPageVend"),
            std::slice::from_ref(&ev_l2),
        );
        assert_same_result(&got2, &exp2, "vend nsClick");
        assert_same_prop(&c_n, &ev_n2, &c_l, &ev_l2, "$stopped", "vend nsClick");

        let got_err = vault_ns_click(&c_n, c_n.instance("PipPageVault"), &[Null]);
        let exp_err = call_legacy(
            &c_l,
            "PipPageVault",
            "nsClick",
            c_l.instance("PipPageVault"),
            &[Null],
        );
        assert_same_result(&got_err, &exp_err, "vault nsClick null");
    }

    #[test]
    fn vault_check_ammo_parity() {
        let cases: &[(&str, &str, &str, Option<&str>)] = &[
            ("ammo base match", "a", "9mm_ap", Some("<i base='9mm'/>")),
            (
                "ammo tip 4 id match",
                "a",
                "frag_ap",
                Some("<i base='frag'/>"),
            ),
            ("ammo no base falls back to id", "a", "9mm", Some("<i/>")),
            ("ammo null xml falls back to id", "a", "9mm", None),
            (
                "non-ammo ignores xml base",
                "w",
                "rocket",
                Some("<i base='9mm'/>"),
            ),
            ("disrespected weapon ignored", "a", "ignored", None),
            ("no match", "a", "laser", Some("<i base='plasma'/>")),
            ("null respect ignored", "a", "null_res", None),
        ];
        for &(label, tip, id, xml_src) in cases {
            let (c_n, c_l) = new_pair();
            let build = |c: &Runtime| {
                let me = c.instance("PipPageVault");
                let w1 = c.object(&[
                    ("respect", N(0.0)),
                    ("tip", N(1.0)),
                    ("id", s("pistol")),
                    ("ammoBase", s("9mm")),
                ]);
                let w2 = c.object(&[
                    ("respect", N(2.0)),
                    ("tip", N(4.0)),
                    ("id", s("frag")),
                    ("ammoBase", s("")),
                ]);
                let w3 = c.object(&[
                    ("respect", N(1.0)),
                    ("tip", N(1.0)),
                    ("id", s("x")),
                    ("ammoBase", s("ignored")),
                ]);
                let w4 = c.object(&[
                    ("respect", Null),
                    ("tip", N(1.0)),
                    ("id", s("y")),
                    ("ammoBase", s("null_res")),
                ]);
                let inv = c.object(&[("weapons", c.array(vec![Null, w1, w2, w3, w4]))]);
                c.set(me.clone(), "inv", inv).unwrap();
                let xml = xml_src.map_or(Null, |src| c.xml(src).unwrap());
                let item = c.object(&[("id", s(id)), ("tip", s(tip)), ("xml", xml)]);
                (me, item)
            };
            let (me_n, item_n) = build(&c_n);
            let (me_l, item_l) = build(&c_l);
            let got = vault_check_ammo(&c_n, me_n, &[item_n]);
            let exp = call_legacy(&c_l, "PipPageVault", "checkAmmo", me_l, &[item_l]);
            assert_same_result(&got, &exp, label);
        }
    }

    #[test]
    fn vend_unsel_buy_parity() {
        let cases: &[(&str, f64, V, Vec<V>)] = &[
            ("buy normal", 1.0, N(4.0), vec![N(2.0)]),
            ("buy default qty", 1.0, N(4.0), vec![]),
            ("buy over-removal", 1.0, N(3.0), vec![N(5.0)]),
            ("buy fractional bou", 1.0, N(3.7), vec![N(5.0)]),
            ("sell normal", 2.0, N(4.0), vec![N(2.0)]),
            ("sell over-removal", 2.0, N(3.0), vec![N(9.0)]),
            ("other page", 3.0, N(3.0), vec![N(2.0)]),
            ("zero bou", 1.0, N(0.0), vec![N(1.0)]),
            ("negative bou", 1.0, N(-2.0), vec![N(1.0)]),
            ("null bou", 1.0, Null, vec![N(1.0)]),
            ("nan bou", 1.0, N(f64::NAN), vec![N(1.0)]),
            ("negative qty", 1.0, N(3.0), vec![N(-2.0)]),
        ];
        for (label, page2, bou, extra) in cases {
            let (c_n, c_l) = new_pair();
            let build = |c: &Runtime| {
                let me = c.instance("PipPageVend");
                let vend = c.object(&[("kolBou", N(100.0)), ("kolSell", N(50.0))]);
                let item = c.object(&[("price", N(10.0)), ("mp", N(1.5)), ("bou", bou.clone())]);
                c.set(me.clone(), "vend", vend.clone()).unwrap();
                c.set(me.clone(), "page2", N(*page2)).unwrap();
                (me, vend, item)
            };
            let (me_n, vend_n, item_n) = build(&c_n);
            let (me_l, vend_l, item_l) = build(&c_l);
            let mut args_n = vec![item_n.clone()];
            args_n.extend(extra.iter().cloned());
            let mut args_l = vec![item_l.clone()];
            args_l.extend(extra.iter().cloned());
            let got = vend_unsel_buy(&c_n, me_n, &args_n);
            let exp = call_legacy(&c_l, "PipPageVend", "unselBuy", me_l, &args_l);
            assert_same_result(&got, &exp, label);
            assert_same_prop(&c_n, &item_n, &c_l, &item_l, "bou", label);
            assert_eq!(
                snapshot_props(&c_n, &vend_n),
                snapshot_props(&c_l, &vend_l),
                "{label} vend"
            );
        }

        // Null item returns undefined without touching vendor.
        let (c_n, c_l) = new_pair();
        let got = vend_unsel_buy(&c_n, c_n.instance("PipPageVend"), &[Null, N(2.0)]);
        let exp = call_legacy(
            &c_l,
            "PipPageVend",
            "unselBuy",
            c_l.instance("PipPageVend"),
            &[Null, N(2.0)],
        );
        assert_same_result(&got, &exp, "null item");
    }

    #[test]
    fn work_set_stat_item_parity() {
        let cases: &[(&str, f64, f64, f64, f64, f64, f64)] = &[
            ("page1 ok>1 kol>0", 1.0, 2.0, 5.0, 10.0, 100.0, 0.5),
            ("page1 ok=1 kol=0", 1.0, 1.0, 0.0, 10.0, 100.0, 0.5),
            ("page2 defaults", 2.0, 5.0, 5.0, 10.0, 100.0, 0.5),
            ("page3 normal", 3.0, 1.0, 0.0, 37.5, 100.0, 0.25),
            ("page3 maxhp zero", 3.0, 1.0, 0.0, 10.0, 0.0, 0.5),
            ("page3 neg zero hp", 3.0, 1.0, 0.0, -0.0, 100.0, 0.0),
            ("page3 tiny neg hp", 3.0, 1.0, 0.0, -1.0, 10_000.0, 0.0),
            ("page3 nan maxhp", 3.0, 1.0, 0.0, 10.0, f64::NAN, 0.5),
            ("page4 defaults", 4.0, 5.0, 5.0, 10.0, 100.0, 0.5),
        ];
        for &(label, page2, ok, kol, hp, maxhp, rep) in cases {
            let (c_n, c_l) = new_pair();
            let build = |c: &Runtime| {
                let me = c.instance("PipPageWork");
                let pers = c.object(&[("repairMult", N(1.2))]);
                let gg = c.object(&[("pers", pers)]);
                c.set(me.clone(), "page2", N(page2)).unwrap();
                c.set(me.clone(), "gg", gg).unwrap();
                let clip = c.object(&[
                    ("rid", c.object(&[("visible", B(true))])),
                    ("id", c.object(&[("text", s("old")), ("visible", B(true))])),
                    ("cat", c.object(&[("text", s("old")), ("visible", B(true))])),
                    ("nazv", c.object(&[("text", s("old"))])),
                    ("ramka", c.object(&[("visible", B(true))])),
                    ("mass", c.object(&[("text", s("old"))])),
                    ("fav", c.object(&[("text", s("old"))])),
                    ("hp", c.object(&[("text", s("old"))])),
                    ("ammotip", c.object(&[("text", s("old"))])),
                    ("ammo", c.object(&[("text", s("old"))])),
                    ("alpha", N(0.25)),
                ]);
                let data = c.object(&[
                    ("id", s("item1")),
                    ("tip", s("w")),
                    ("nazv", s("Rifle")),
                    ("ok", N(ok)),
                    ("kol", N(kol)),
                    ("hp", N(hp)),
                    ("maxhp", N(maxhp)),
                    ("rep", N(rep)),
                ]);
                (me, clip, data)
            };
            let (me_n, clip_n, data_n) = build(&c_n);
            let (me_l, clip_l, data_l) = build(&c_l);
            let got = work_set_stat_item(&c_n, me_n, &[clip_n.clone(), data_n]);
            let exp = call_legacy(
                &c_l,
                "PipPageWork",
                "setStatItem",
                me_l,
                &[clip_l.clone(), data_l],
            );
            assert_same_result(&got, &exp, label);
            assert_same_tree(
                &c_n,
                &clip_n,
                &c_l,
                &clip_l,
                &[
                    "rid", "id", "cat", "nazv", "ramka", "mass", "fav", "hp", "ammotip", "ammo",
                ],
                label,
            );
        }
    }
}
