//! Idiomatic, optimized Rust rewrites of UI, appearance, SATS, and stand methods (`block_19`).

use crate::native::{
    arg, arg_bool, arg_i32, arg_num, as_instance, get_bool, get_num, is_nullish, set_bools,
    set_prop, to_i32,
};
use crate::{Flow, Result, Runtime, V, V::*, s};

const APPEAR_MAIN_BUTTONS: &[(&str, &str)] = &[
    ("butOk", "buttonOk"),
    ("butCancel", "buttonCancel"),
    ("butDef", "buttonDef"),
];
const APPEAR_SLIDERS: &[&str] = &["slRed", "slGreen", "slBlue"];
const APPEAR_BUTTONS: &[&str] = &["b1Eye", "b2Eye", "b1Hair", "b2Hair"];

const GUI_HP_BAR_GROUP: &[&str] = &["xpBar", "manaBar", "hp", "hpBar"];
const GUI_OFF_GROUP_A: &[&str] = &["textWeapon", "textItem", "xpBar", "manaBar", "hp", "hpBar"];
const GUI_OFF_GROUP_B: &[&str] = &["textMana", "vItem", "hpPet", "odBar"];
const GUI_OFF_GROUP_C: &[&str] = &["eff5", "eff4", "eff3", "eff2", "eff1", "eff0"];

// ---------------------------------------------------------------------------
// Pure typed helpers
// ---------------------------------------------------------------------------

/// Computed HUD element coordinates and scales for `GUI.resizeScreen`.
#[derive(Debug, Clone, Copy, PartialEq)]
struct GuiLayout {
    w: f64,
    h: f64,
    mess_wide: bool,
    mess_x: f64,
    mess_width: f64,
    dial_scale: f64,
    dial_x: f64,
    inform_x: f64,
    imp_x: f64,
    imp_y: f64,
}

/// Computed HP bar scales, label, and low-HP pulse state for `GUI.setHp`.
#[derive(Debug, Clone, PartialEq)]
struct HpDisplay {
    ratio: f64,
    heal_ratio: f64,
    rad_ratio: Option<f64>,
    label: String,
    low_hp: bool,
    ok_hp: bool,
}

/// Computed viewport offset and uniform scale for `Stand.resizeScreen`.
#[derive(Debug, Clone, Copy, PartialEq)]
struct StandLayout {
    x: f64,
    y: f64,
    scale: f64,
    centered: bool,
}

/// AS3 `Math.round`: rounds half toward `+Infinity`, matching `Runtime::builtin`.
#[inline]
fn as3_round(value: f64) -> f64 {
    (value + 0.5).floor()
}

/// AS3 `Math.min` for two numbers, propagating `NaN`.
#[inline]
fn as3_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.min(b)
    }
}

/// Format a number matching `Runtime::text(N(n))` (`-0.0` becomes `"0"`).
#[inline]
fn format_as3_number(n: f64) -> String {
    if n == 0.0 {
        "0".into()
    } else if n.is_infinite() {
        if n > 0.0 { "Infinity" } else { "-Infinity" }.into()
    } else {
        n.to_string()
    }
}

/// Round a numeric value to one decimal place using AS3 rounding rules.
#[inline]
fn round_tenth(value: f64) -> f64 {
    as3_round(value * 10.0) / 10.0
}

/// Format the three RGB offset labels shown in the `Appear` dialog.
#[inline]
fn format_rgb_labels(red: &str, green: &str, blue: &str) -> (String, String, String) {
    (
        format!("R:{red}"),
        format!("G:{green}"),
        format!("B:{blue}"),
    )
}

/// Step a 1-based appearance index by `delta` (`-1` or `+1`) and indicate whether it wrapped.
#[inline]
fn step_appearance_index(current: f64, delta: f64, max_val: f64) -> (i32, bool) {
    let next = to_i32(current + delta);
    let wrapped = if delta < 0.0 {
        f64::from(next) <= 0.0
    } else {
        f64::from(next) > max_val
    };
    (next, wrapped)
}

/// Compute all derived coordinates and scales for `GUI.resizeScreen`.
#[inline]
fn compute_gui_layout(width: i32, height: i32) -> GuiLayout {
    let w = f64::from(width);
    let h = f64::from(height);
    let candidate = w - 275.0 * 2.0;
    let (mess_wide, mess_x, mess_width) = if candidate > 500.0 {
        (true, 275.0, candidate)
    } else {
        (false, (w - 500.0) / 2.0, 500.0)
    };
    let (dial_scale, dial_x) = if w < 1200.0 {
        (w / 1200.0, 0.0)
    } else {
        (1.0, (w - 1200.0) / 2.0)
    };
    let half_w = w / 2.0;
    GuiLayout {
        w,
        h,
        mess_wide,
        mess_x,
        mess_width,
        dial_scale,
        dial_x,
        inform_x: as3_round(half_w),
        imp_x: as3_round(half_w),
        imp_y: as3_round(h / 2.0 - 50.0),
    }
}

/// Determine the warning color suffix (`""`, `"2"`, `"3"`, or `"5"`) for the ammo holder readout.
#[inline]
fn holder_warning_class(
    is_tip4: bool,
    hold: f64,
    holder: f64,
    rashod: f64,
    ammo_count: f64,
) -> &'static str {
    let mut cls = "";
    if !is_tip4 {
        if hold < holder / 4.0 {
            cls = "2";
        }
        if hold < rashod {
            cls = "3";
        }
        if hold + ammo_count < rashod {
            cls = "5";
        }
    }
    cls
}

/// Wrap the formatted ammo holder body in its styled HTML span.
#[inline]
fn format_holder_span(cls: &str, body: &str) -> String {
    format!("<span class = 'r{cls}'>{body}</span>")
}

/// Compute HP bar ratios, ceiling-rounded readout, and low-HP pulse triggers.
#[inline]
fn compute_hp_display(hp: f64, max_hp: f64, heal_hp: f64, rad: f64) -> HpDisplay {
    let ratio = hp / max_hp;
    let heal_ratio = as3_min(1.0, (hp + heal_hp) / max_hp);
    let rad_ratio = if rad <= max_hp {
        Some(rad / max_hp)
    } else {
        None
    };
    let label = format!(
        "{}/{}",
        format_as3_number(hp.ceil()),
        format_as3_number(max_hp.ceil())
    );
    HpDisplay {
        ratio,
        heal_ratio,
        rad_ratio,
        label,
        low_hp: ratio < 0.2,
        ok_hp: ratio >= 0.2,
    }
}

/// Compute normalized XP bar progress for `(xpCur, xpPrev, xpNext)`.
#[inline]
fn compute_xp_ratio(xp_cur: f64, xp_prev: f64, xp_next: f64) -> f64 {
    (xp_cur - xp_prev) / (xp_next - xp_prev)
}

/// Compute vertical positions of `(vitem, textItem)` based on pet HUD visibility.
#[inline]
fn compute_otstup_ys(pet_visible: bool) -> (f64, f64) {
    if pet_visible {
        (100.0, 88.0)
    } else {
        (70.0, 58.0)
    }
}

/// Format the lockpick success chance HTML fragment for `GUI.diflock`.
#[inline]
fn format_diflock_html(prefix: &str, chance: f64) -> String {
    let open = if chance < 0.1 {
        "<span class = 'warn'>"
    } else if chance < 0.3 {
        "<span class = 'r3'>"
    } else if chance < 0.5 {
        "<span class = 'r2'>"
    } else {
        "<span>"
    };
    let pct = format_as3_number(as3_round(chance * 100.0));
    format!("{prefix}: {open}{pct}%</span>")
}

/// Drop the first `<br>`-delimited line matching `host.rs` `search("<br>") + 4` and `substr`.
#[inline]
fn drop_first_br_line(html: &str) -> String {
    let search_pos = html
        .find("<br>")
        .map_or(-1.0, |i| html[..i].encode_utf16().count() as f64);
    let raw_start = search_pos + 4.0;
    let size = html.chars().count();
    let start = (raw_start.max(0.0) as usize).min(size);
    html.chars().skip(start).collect()
}

/// Compute position and uniform scale for `Stand.resizeScreen`.
#[inline]
fn compute_stand_layout(width: i32, height: i32, vis_x: f64, vis_y: f64) -> StandLayout {
    let w = f64::from(width);
    let h = f64::from(height);
    if width >= 1200 && height >= 800 {
        StandLayout {
            x: (w - vis_x) / 2.0,
            y: (h - vis_y) / 2.0,
            scale: 1.0,
            centered: true,
        }
    } else {
        let sx = w / 1200.0;
        let sy = h / 800.0;
        StandLayout {
            x: 0.0,
            y: 0.0,
            scale: if sx < sy { sx } else { sy },
            centered: false,
        }
    }
}

// ---------------------------------------------------------------------------
// Shared runtime helpers
// ---------------------------------------------------------------------------

/// Cycle `vis.pers` frames `2 -> 1` to force the appearance preview to redraw.
#[inline]
fn refresh_appear_preview(c: &Runtime, vis: &V) -> Result<()> {
    let pers = c.get(vis.clone(), "pers")?;
    c.call(pers.clone(), "gotoAndStop", vec![N(2.0)])?;
    c.call(pers, "gotoAndStop", vec![N(1.0)])?;
    Ok(())
}

/// Bind or unbind all `Appear` dialog UI event listeners in exact AS3 order.
fn set_appear_listeners(c: &Runtime, me: &V, vis: &V, remove: bool) -> Result<()> {
    let op = if remove {
        "removeEventListener"
    } else {
        "addEventListener"
    };
    let mouse_click = c.get(c.class("MouseEvent"), "CLICK")?;
    for &(child, handler) in APPEAR_MAIN_BUTTONS {
        c.call(
            c.get(vis.clone(), child)?,
            op,
            vec![mouse_click.clone(), c.get(me.clone(), handler)?],
        )?;
    }

    let items = c.items(c.get(me.clone(), "clist")?, true)?;
    let cp_change = if !items.is_empty() {
        Some(c.get(c.class("ColorPickerEvent"), "CHANGE")?)
    } else {
        None
    };
    if let Some(ref change_ev) = cp_change {
        let open_ev = c.get(c.class("Event"), "OPEN")?;
        let change_handler = c.get(me.clone(), "changeHandler")?;
        let open_handler = c.get(me.clone(), "openHandler")?;
        for item in items {
            let picker = c.get(vis.clone(), &format!("color{}", c.text(item)))?;
            c.call(
                picker.clone(),
                op,
                vec![change_ev.clone(), change_handler.clone()],
            )?;
            c.call(picker, op, vec![open_ev.clone(), open_handler.clone()])?;
        }
    }

    let thumb_drag = c.get(c.class("SliderEvent"), "THUMB_DRAG")?;
    let ch_color = c.get(me.clone(), "chColor")?;
    for &slider in APPEAR_SLIDERS {
        c.call(
            c.get(vis.clone(), slider)?,
            op,
            vec![thumb_drag.clone(), ch_color.clone()],
        )?;
    }

    let change_ev = match cp_change {
        Some(ev) => ev,
        None => c.get(c.class("ColorPickerEvent"), "CHANGE")?,
    };
    c.call(
        c.get(vis.clone(), "checkHair1")?,
        op,
        vec![change_ev, c.get(me.clone(), "changeHair1")?],
    )?;

    let ch_but = c.get(me.clone(), "chBut")?;
    for &button in APPEAR_BUTTONS {
        c.call(
            c.get(vis.clone(), button)?,
            op,
            vec![mouse_click.clone(), ch_but.clone()],
        )?;
    }
    Ok(())
}

/// Set the same property value on multiple named children of `parent` in order.
#[inline]
fn set_children_prop(c: &Runtime, parent: &V, names: &[&str], key: &str, value: &V) -> Result<()> {
    for &name in names {
        set_prop(c, &c.get(parent.clone(), name)?, key, value.clone())?;
    }
    Ok(())
}

/// Display a built-in status effect (`cut`, `poison`, or `shit`) in the given HUD slot.
#[inline]
fn show_status_effect(c: &Runtime, me: &V, slot: &V, value: V, frame: &str) -> Result<()> {
    set_prop(c, me, "effIsVis", B(true))?;
    set_prop(c, slot, "visible", B(true))?;
    set_prop(c, &c.get(slot.clone(), "txt")?, "text", value)?;
    c.call(c.get(slot.clone(), "vis")?, "gotoAndStop", vec![s(frame)])?;
    Ok(())
}

/// Shared hover handler for `Sats.mOver` (`over = true`) and `Sats.mOut` (`over = false`).
fn sats_hover(c: &Runtime, me: V, args: &[V], over: bool) -> Result<V> {
    let event = arg(args, 0);
    if get_bool(c, &me, "active")? && !get_bool(c, &c.get(me.clone(), "weapon")?, "noPerc")? {
        let filters = if over {
            c.array(vec![c.get(me, "fGlow")?])
        } else {
            c.array(vec![])
        };
        let target = as_instance(c, &c.get(event.clone(), "currentTarget")?, "MovieClip");
        set_prop(c, &target, "filters", filters)?;
    }
    if let Err(other) = (|| -> Result<()> {
        let target = c.get(event, "currentTarget")?;
        let parent = as_instance(c, &c.get(target, "parent")?, "MovieClip");
        let child = c.call(parent, "getChildAt", vec![N(1.0)])?;
        let info = c.get(child, "info")?;
        set_prop(c, &info, "visible", B(over))?;
        Ok(())
    })() && !matches!(other, Flow::Error(_))
    {
        return Err(other);
    }
    Ok(U)
}

/// Assign separate cloned filter arrays containing `filters` to both weapon display clips.
#[inline]
fn set_pair_filters(c: &Runtime, a: &V, b: &V, filters: &[V]) -> Result<()> {
    set_prop(c, a, "filters", c.array(filters.to_vec()))?;
    set_prop(c, b, "filters", c.array(filters.to_vec()))?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Appear (6 methods)
// ---------------------------------------------------------------------------

// @as3 ported fe.inter.Appear.funcOn | Register event listeners on all appearance dialog controls.
pub(crate) fn appear_func_on(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let vis = c.get(me.clone(), "vis")?;
    set_appear_listeners(c, &me, &vis, false)?;
    Ok(U)
}

// @as3 ported fe.inter.Appear.funcOff | Remove event listeners from all appearance dialog controls if attached.
pub(crate) fn appear_func_off(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let vis = c.get(me.clone(), "vis")?;
    let click_ev = c.get(c.class("MouseEvent"), "CLICK")?;
    let attached = c.truth(c.call(
        c.get(vis.clone(), "butOk")?,
        "hasEventListener",
        vec![click_ev],
    )?);
    if !attached {
        return Ok(U);
    }
    set_appear_listeners(c, &me, &vis, true)?;
    Ok(U)
}

// @as3 ported fe.inter.Appear.setColors | Sync color pickers and hair checkbox from stored values.
pub(crate) fn appear_set_colors(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let vis = c.get(me.clone(), "vis")?;
    for item in c.items(c.get(me.clone(), "clist")?, true)? {
        let suffix = c.text(item);
        let picker = c.get(vis.clone(), &format!("color{suffix}"))?;
        let color = c.get(me.clone(), &format!("c{suffix}"))?;
        set_prop(c, &picker, "selectedColor", color)?;
    }
    let check_hair1 = c.get(vis, "checkHair1")?;
    let vis_hair1 = c.get(c.class("Appear"), "visHair1")?;
    set_prop(c, &check_hair1, "selected", vis_hair1)?;
    Ok(U)
}

// @as3 ported fe.inter.Appear.setRGB | Update R/G/B offset readout labels from the active color transform.
pub(crate) fn appear_set_rgb(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let vis = c.get(me.clone(), "vis")?;
    let col = c.get(me.clone(), "col")?;
    let red = c.text(c.get(col.clone(), "redOffset")?);
    let green = c.text(c.get(col.clone(), "greenOffset")?);
    let blue = c.text(c.get(col, "blueOffset")?);
    let (r_txt, g_txt, b_txt) = format_rgb_labels(&red, &green, &blue);
    set_prop(c, &c.get(vis.clone(), "nRed")?, "text", S(r_txt))?;
    set_prop(c, &c.get(vis.clone(), "nGreen")?, "text", S(g_txt))?;
    set_prop(c, &c.get(vis, "nBlue")?, "text", S(b_txt))?;
    Ok(U)
}

// @as3 ported fe.inter.Appear.changeHair1 | Toggle hair layer visibility and redraw character preview.
pub(crate) fn appear_change_hair1(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let vis = c.get(me, "vis")?;
    let selected = c.get(c.get(vis.clone(), "checkHair1")?, "selected")?;
    set_prop(c, &c.class("Appear"), "visHair1", selected)?;
    refresh_appear_preview(c, &vis)?;
    Ok(U)
}

// @as3 ported fe.inter.Appear.chBut | Cycle eye or hair style index with wrap-around and redraw preview.
pub(crate) fn appear_ch_but(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let event = arg(args, 0);
    let target = as_instance(c, &c.get(event, "currentTarget")?, "DisplayObject");
    let raw_name = c.get(target, "name")?;
    let name = if is_nullish(&raw_name) {
        None
    } else {
        Some(c.text(raw_name))
    };

    if let Some((field, max_field, delta)) = match name.as_deref() {
        Some("b1Eye") => Some(("fEye", "maxEye", -1.0)),
        Some("b2Eye") => Some(("fEye", "maxEye", 1.0)),
        Some("b1Hair") => Some(("fHair", "maxHair", -1.0)),
        Some("b2Hair") => Some(("fHair", "maxHair", 1.0)),
        _ => None,
    } {
        let appear = c.class("Appear");
        let current = get_num(c, &appear, field)?;
        let max_val = c.get(appear.clone(), max_field)?;
        let (next, wrapped) = step_appearance_index(current, delta, c.num(max_val.clone()));
        set_prop(c, &appear, field, N(f64::from(next)))?;
        if wrapped {
            let wrap_val = if delta < 0.0 { max_val } else { N(1.0) };
            set_prop(c, &appear, field, wrap_val)?;
        }
    }

    let vis = c.get(me, "vis")?;
    refresh_appear_preview(c, &vis)?;
    Ok(U)
}

// ---------------------------------------------------------------------------
// GUI (15 methods)
// ---------------------------------------------------------------------------

// @as3 ported fe.inter.GUI.resizeScreen | Reposition and scale HUD, message box, dialogue, and overlays.
pub(crate) fn gui_resize_screen(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let layout = compute_gui_layout(arg_i32(c, args, 0, 0), arg_i32(c, args, 1, 0));
    set_prop(c, &me, "screenX", N(layout.w))?;
    set_prop(c, &me, "screenY", N(layout.h))?;

    let vis = c.get(me.clone(), "vis")?;
    set_prop(
        c,
        &c.get(vis.clone(), "textWeapon")?,
        "y",
        N(layout.h - 20.0),
    )?;
    set_prop(c, &c.get(vis.clone(), "info")?, "x", N(layout.w - 20.0))?;

    let od_bar = c.get(vis.clone(), "odBar")?;
    set_prop(c, &od_bar, "x", N(layout.w - 10.0))?;
    set_prop(c, &od_bar, "y", N(layout.h - 10.0))?;

    let visibility = c.get(vis.clone(), "visibility")?;
    set_prop(c, &visibility, "x", N(layout.w - 10.0))?;
    set_prop(c, &visibility, "y", N(layout.h - 50.0))?;

    let selector = c.get(vis.clone(), "selector")?;
    set_prop(c, &selector, "x", N(layout.w / 2.0))?;
    set_prop(c, &selector, "y", N(layout.h / 2.0))?;

    let sats = c.get(vis.clone(), "sats")?;
    set_prop(c, &sats, "scaleX", N(layout.w / 100.0))?;
    set_prop(c, &sats, "scaleY", N(layout.h / 100.0))?;

    set_prop(c, &c.get(vis, "hpbarboss")?, "x", N(layout.w / 2.0))?;

    let mess = c.get(me.clone(), "mess")?;
    let mess_inner = c.get(mess.clone(), "mess")?;
    if layout.mess_wide {
        set_prop(c, &mess, "x", N(layout.mess_x))?;
        set_prop(c, &mess_inner, "width", N(layout.mess_width))?;
    } else {
        set_prop(c, &mess_inner, "width", N(layout.mess_width))?;
        set_prop(c, &mess, "x", N(layout.mess_x))?;
    }

    let dial = c.get(me.clone(), "dial")?;
    set_prop(c, &dial, "scaleY", N(layout.dial_scale))?;
    set_prop(c, &dial, "scaleX", N(layout.dial_scale))?;
    set_prop(c, &dial, "x", N(layout.dial_x))?;

    set_prop(c, &c.get(me.clone(), "inform")?, "x", N(layout.inform_x))?;
    let imp = c.get(me, "imp")?;
    set_prop(c, &imp, "x", N(layout.imp_x))?;
    set_prop(c, &imp, "y", N(layout.imp_y))?;
    Ok(U)
}

// @as3 ported fe.inter.GUI.setStatus | Update status indicator visibility unless disabled by nomed trigger.
pub(crate) fn gui_set_status(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let game = c.get(c.get(c.class("World"), "w")?, "game")?;
    if c.truth(game.clone()) && get_bool(c, &c.get(game, "triggers")?, "nomed")? {
        return Ok(U);
    }
    let active = c.get(me.clone(), "active")?;
    set_prop(c, &c.get(c.get(me, "vis")?, "status")?, "visible", active)?;
    Ok(U)
}

// @as3 ported fe.inter.GUI.hpBarOnOff | Toggle visibility of HP, mana, and XP bars respecting active flag.
pub(crate) fn gui_hp_bar_on_off(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let show = arg_bool(c, args, 0, true);
    let visible = if show {
        c.get(me.clone(), "active")?
    } else {
        B(false)
    };
    let vis = c.get(me, "vis")?;
    set_children_prop(c, &vis, GUI_HP_BAR_GROUP, "visible", &visible)?;
    Ok(U)
}

// @as3 ported fe.inter.GUI.allOff | Deactivate the HUD and hide all bar, text, effect, and boss widgets.
pub(crate) fn gui_all_off(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    set_prop(c, &me, "active", B(false))?;
    let vis = c.get(me.clone(), "vis")?;
    let active = c.get(me.clone(), "active")?;
    set_children_prop(c, &vis, GUI_OFF_GROUP_A, "visible", &active)?;
    let active = c.get(me.clone(), "active")?;
    set_children_prop(c, &vis, GUI_OFF_GROUP_B, "visible", &active)?;
    let active = c.get(me.clone(), "active")?;
    set_children_prop(c, &vis, GUI_OFF_GROUP_C, "visible", &active)?;
    let active = c.get(me, "active")?;
    set_prop(c, &c.get(vis, "hpbarboss")?, "visible", active)?;
    Ok(U)
}

// @as3 ported fe.inter.GUI.setHolder | Format the current weapon magazine and reserve ammo HTML readout.
pub(crate) fn gui_set_holder(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let cur_weapon = c.get(c.get(me.clone(), "gg")?, "currentWeapon")?;
    let html = if c.truth(cur_weapon.clone()) {
        let ammo_key = c.get(cur_weapon.clone(), "ammo")?;
        if c.truth(ammo_key.clone()) {
            let items = c.get(c.get(c.get(c.class("World"), "w")?, "invent")?, "items")?;
            let ammo_count = c.get(c.get(items, &c.text(ammo_key))?, "kol")?;
            let is_tip4 = c.equal(c.get(cur_weapon.clone(), "tip")?, N(4.0));
            let hold = c.get(cur_weapon.clone(), "hold")?;
            let holder = c.get(cur_weapon.clone(), "holder")?;
            let rashod = if is_tip4 {
                N(0.0)
            } else {
                c.get(cur_weapon, "rashod")?
            };
            let cls = holder_warning_class(
                is_tip4,
                c.num(hold.clone()),
                c.num(holder.clone()),
                c.num(rashod),
                c.num(ammo_count.clone()),
            );
            let body = if is_tip4 {
                c.text(c.bin("+", ammo_count, hold))
            } else {
                format!(
                    "{}/{} ({})",
                    c.text(hold),
                    c.text(holder),
                    c.text(ammo_count)
                )
            };
            format_holder_span(cls, &body)
        } else {
            String::new()
        }
    } else {
        String::new()
    };
    set_prop(c, &c.get(me, "holder")?, "htmlText", S(html))?;
    Ok(U)
}

// @as3 ported fe.inter.GUI.setOd | Update action-point bar visibility, timer, and current/preview scales.
pub(crate) fn gui_set_od(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let cur_weapon = c.get(c.get(me.clone(), "gg")?, "currentWeapon")?;
    let od_bar = c.get(c.get(me.clone(), "vis")?, "odBar")?;
    let hidden = is_nullish(&cur_weapon) || get_bool(c, &cur_weapon, "noSats")?;
    let visible = if hidden {
        B(false)
    } else {
        c.get(me.clone(), "active")?
    };
    set_prop(c, &od_bar, "visible", visible)?;
    set_prop(c, &me, "t_od", N(200.0))?;

    let sats = c.get(c.get(c.class("World"), "w")?, "sats")?;
    set_prop(
        c,
        &c.get(od_bar.clone(), "bar")?,
        "scaleX",
        N(get_num(c, &sats, "odv")? / 50.0),
    )?;
    set_prop(
        c,
        &c.get(od_bar, "bar2")?,
        "scaleX",
        N(get_num(c, &sats, "od")? / 50.0),
    )?;
    Ok(U)
}

// @as3 ported fe.inter.GUI.setHp | Update HP, heal preview, radiation, low-HP pulse, and drad alpha.
pub(crate) fn gui_set_hp(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let gg = c.get(me.clone(), "gg")?;
    let vis_hp_bar = c.get(c.get(me.clone(), "vis")?, "hpBar")?;
    let hp_clip = c.get(vis_hp_bar.clone(), "hp")?;
    let heal_clip = c.get(vis_hp_bar.clone(), "healhp")?;
    let hp_text = c.get(me, "hp")?;
    let hp = get_num(c, &gg, "hp")?;

    if hp > 0.0 {
        let max_hp = get_num(c, &gg, "maxhp")?;
        let heal_hp = get_num(c, &gg, "healhp")?;
        let rad = get_num(c, &gg, "rad")?;
        let display = compute_hp_display(hp, max_hp, heal_hp, rad);

        set_prop(c, &hp_clip, "scaleX", N(display.ratio))?;
        set_prop(c, &heal_clip, "scaleX", N(display.heal_ratio))?;
        if let Some(rad_ratio) = display.rad_ratio {
            set_prop(
                c,
                &c.get(vis_hp_bar.clone(), "rad")?,
                "scaleX",
                N(rad_ratio),
            )?;
        }
        set_prop(c, &hp_text, "text", S(display.label))?;

        if display.low_hp && c.equal(c.get(hp_clip.clone(), "currentFrame")?, N(1.0)) {
            c.call(hp_clip.clone(), "gotoAndPlay", vec![N(2.0)])?;
        }
        if display.ok_hp && !c.equal(c.get(hp_clip.clone(), "currentFrame")?, N(1.0)) {
            c.call(hp_clip, "gotoAndStop", vec![N(1.0)])?;
        }
    } else {
        set_prop(c, &hp_clip, "scaleX", N(0.0))?;
        set_prop(c, &heal_clip, "scaleX", N(0.0))?;
        set_prop(c, &hp_text, "text", s(""))?;
    }

    let drad = c.get(gg, "drad")?;
    let drad_alpha = if c.num(drad.clone()) > 1.0 {
        N(1.0)
    } else {
        drad
    };
    set_prop(c, &c.get(vis_hp_bar, "drad")?, "alpha", drad_alpha)?;
    Ok(U)
}

// @as3 ported fe.inter.GUI.setXp | Update the XP bar horizontal scale from current level progress.
pub(crate) fn gui_set_xp(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let pers = c.get(c.get(me.clone(), "gg")?, "pers")?;
    let xp_cur = get_num(c, &pers, "xpCur")?;
    let xp_prev = get_num(c, &pers, "xpPrev")?;
    let xp_next = get_num(c, &pers, "xpNext")?;
    let ratio = compute_xp_ratio(xp_cur, xp_prev, xp_next);
    let xp_clip = c.get(c.get(c.get(me, "vis")?, "xpBar")?, "xp")?;
    set_prop(c, &xp_clip, "scaleX", N(ratio))?;
    Ok(U)
}

// @as3 ported fe.inter.GUI.setOtstup | Adjust vertical offsets for item and mana indicators.
pub(crate) fn gui_set_otstup(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let pet_visible = get_bool(c, &c.get(me.clone(), "pet")?, "visible")?;
    let (vitem_y, text_item_y) = compute_otstup_ys(pet_visible);
    let vitem = c.get(me.clone(), "vitem")?;
    let vis = c.get(me, "vis")?;
    let text_item = c.get(vis.clone(), "textItem")?;
    let text_mana = c.get(vis, "textMana")?;

    set_prop(c, &vitem, "y", N(vitem_y))?;
    set_prop(c, &text_item, "y", N(text_item_y))?;

    let mana_y = if get_bool(c, &vitem, "visible")? {
        text_item_y + 35.0
    } else {
        text_item_y
    };
    set_prop(c, &text_mana, "y", N(mana_y))?;
    Ok(U)
}

// @as3 ported fe.inter.GUI.setEffects | Populate HUD status effect slots for cut, poison, shit, and active effects.
pub(crate) fn gui_set_effects(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if !get_bool(c, &me, "active")? {
        return Ok(U);
    }
    if let Err(other) = (|| -> Result<()> {
        set_prop(c, &me, "effIsVis", B(false))?;
        let kol_eff = get_num(c, &me, "kolEff")?;
        if kol_eff.is_nan() || kol_eff <= 0.0 {
            return Ok(());
        }

        let pip = c.get(c.get(c.class("World"), "w")?, "pip")?;
        let gg = c.get(me.clone(), "gg")?;
        let veff = c.get(me.clone(), "veff")?;
        let mut effects_cache: Option<V> = None;

        let mut n: i32 = 0;
        let mut showed_cut = false;
        let mut showed_poison = false;
        let mut showed_shit = false;
        let mut i = 0.0_f64;

        while i < kol_eff {
            c.tick()?;
            let slot = c.get(veff.clone(), &format_as3_number(i))?;
            let alpha = if get_bool(c, &pip, "active")? {
                0.2
            } else {
                1.0
            };
            set_prop(c, &slot, "alpha", N(alpha))?;

            if !showed_cut {
                let cut = get_num(c, &gg, "cut")?;
                showed_cut = true;
                if cut > 0.0 {
                    show_status_effect(c, &me, &slot, N(round_tenth(cut)), "cut")?;
                    i += 1.0;
                    continue;
                }
            }
            if !showed_poison {
                let poison = get_num(c, &gg, "poison")?;
                showed_poison = true;
                if poison > 0.0 {
                    show_status_effect(c, &me, &slot, N(round_tenth(poison)), "poison")?;
                    i += 1.0;
                    continue;
                }
            }
            if !showed_shit {
                let shit = get_num(c, &gg, "shithp")?;
                if shit > 0.0 {
                    show_status_effect(c, &me, &slot, N(shit.ceil()), "shit")?;
                    showed_shit = true;
                    i += 1.0;
                    continue;
                }
            }

            let effects = match &effects_cache {
                Some(cached) => cached.clone(),
                None => {
                    let loaded = c.get(gg.clone(), "effects")?;
                    effects_cache = Some(loaded.clone());
                    loaded
                }
            };
            let eff_len = get_num(c, &effects, "length")?;
            if f64::from(n) < eff_len {
                let eff = c.get(effects, &n.to_string())?;
                if !get_bool(c, &eff, "vse")? {
                    set_prop(c, &me, "effIsVis", B(true))?;
                    set_prop(c, &slot, "visible", B(true))?;
                    let txt = if get_bool(c, &eff, "forever")? {
                        s("∞")
                    } else {
                        N((get_num(c, &eff, "t")? / 30.0).floor())
                    };
                    set_prop(c, &c.get(slot.clone(), "txt")?, "text", txt)?;
                    let slot_vis = c.get(slot, "vis")?;
                    let frame_res = (|| -> Result<()> {
                        let target = if c.equal(c.get(eff.clone(), "tip")?, N(3.0)) {
                            s("food")
                        } else {
                            c.get(eff, "id")?
                        };
                        c.call(slot_vis.clone(), "gotoAndStop", vec![target])?;
                        Ok(())
                    })();
                    if let Err(other) = frame_res {
                        match other {
                            Flow::Error(_) => {
                                c.call(slot_vis, "gotoAndStop", vec![N(1.0)])?;
                            }
                            other => return Err(other),
                        }
                    }
                    n = n.wrapping_add(1);
                    i += 1.0;
                    continue;
                }
            }
            set_prop(c, &slot, "visible", B(false))?;
            i += 1.0;
        }
        Ok(())
    })() && !matches!(other, Flow::Error(_))
    {
        return Err(other);
    }
    Ok(U)
}

// @as3 ported fe.inter.GUI.diflock | Format a lockpick chance percentage with difficulty color span.
pub(crate) fn gui_diflock(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let chance = arg_num(c, args, 0, f64::NAN);
    let prefix = c.text(c.get(me, "txtChance")?);
    Ok(S(format_diflock_html(&prefix, chance)))
}

// @as3 ported fe.inter.GUI.remStr | Remove the oldest line from the info log and decrement line count.
pub(crate) fn gui_rem_str(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let info = c.get(me.clone(), "info")?;
    if get_num(c, &me, "kolStr")? <= 1.0 {
        set_prop(c, &info, "htmlText", s(""))?;
    } else {
        let html = c.get(info.clone(), "htmlText")?;
        let trimmed = match html {
            S(ref text) => S(drop_first_br_line(text)),
            other => {
                let idx = c.call(other.clone(), "search", vec![s("<br>")])?;
                c.call(other, "substr", vec![c.bin("+", idx, N(4.0))])?
            }
        };
        set_prop(c, &info, "htmlText", trimmed)?;
    }
    let kol_str = get_num(c, &me, "kolStr")?;
    if kol_str > 0.0 {
        set_prop(c, &me, "kolStr", N(kol_str - 1.0))?;
    }
    Ok(U)
}

// @as3 ported fe.inter.GUI.hpBarBoss | Show or hide the boss HP bar and update its fill scale.
pub(crate) fn gui_hp_bar_boss(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let ratio = arg_num(c, args, 0, 0.0);
    let boss_bar = c.get(c.get(me, "vis")?, "hpbarboss")?;
    if ratio <= 0.0 {
        set_prop(c, &boss_bar, "visible", B(false))?;
    } else {
        set_prop(c, &boss_bar, "visible", B(true))?;
        set_prop(c, &c.get(boss_bar, "bar")?, "scaleX", N(ratio))?;
    }
    Ok(U)
}

// @as3 ported fe.inter.GUI.scrollClick | Clear controller input flags and stop mouse event propagation.
pub(crate) fn gui_scroll_click(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let event = arg(args, 0);
    let ctr = c.get(c.get(c.class("World"), "w")?, "ctr")?;
    set_bools(c, &ctr, &["active", "keyPressed"], false)?;
    c.call(event, "stopPropagation", vec![])?;
    Ok(U)
}

// @as3 ported fe.inter.GUI.setSats | Toggle SATS overlay visibility respecting GUI active flag.
pub(crate) fn gui_set_sats(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let show = arg_bool(c, args, 0, false);
    let visible = if show {
        c.get(me.clone(), "active")?
    } else {
        B(false)
    };
    set_prop(c, &c.get(c.get(me, "vis")?, "sats")?, "visible", visible)?;
    Ok(U)
}

// ---------------------------------------------------------------------------
// Sats & SatsCel (6 methods)
// ---------------------------------------------------------------------------

// @as3 ported fe.inter.Sats.getReady | Return whether the head of the SATS queue is ready to fire.
pub(crate) fn sats_get_ready(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let que = c.get(me, "que")?;
    if get_num(c, &que, "length")? > 0.0 {
        let first = c.get(que, "0")?;
        let un = c.get(first.clone(), "un")?;
        if is_nullish(&un)
            || get_bool(c, &first, "begined")?
            || get_num(c, &c.get(un, "u")?, "sost")? < 3.0
        {
            return Ok(B(true));
        }
    }
    Ok(B(false))
}

// @as3 ported fe.inter.Sats.drawUnit | Snapshot a unit visual into a tinted clickable bitmap MovieClip.
pub(crate) fn sats_draw_unit(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let unit = arg(args, 0);
    let vis = c.get(unit.clone(), "vis")?;
    let width = c.get(vis.clone(), "width")?;
    let height = c.get(vis.clone(), "height")?;
    let bitmap_data = c.create("BitmapData", vec![width, height, B(true), N(0.0)])?;
    let matrix = c.create("Matrix", vec![])?;
    let bounds = c.call(vis.clone(), "getBounds", vec![vis.clone()])?;
    let left = c.get(bounds.clone(), "left")?;
    let top = c.get(bounds, "top")?;
    set_prop(c, &matrix, "tx", N(-c.num(left.clone())))?;
    set_prop(c, &matrix, "ty", N(-c.num(top.clone())))?;

    let hpbar = c.get(unit, "hpbar")?;
    let hide_hpbar = c.truth(hpbar.clone()) && get_bool(c, &hpbar, "visible")?;
    if hide_hpbar {
        set_prop(c, &hpbar, "visible", B(false))?;
    }
    c.call(
        bitmap_data.clone(),
        "draw",
        vec![vis.clone(), matrix, c.get(me.clone(), "ct")?],
    )?;
    if hide_hpbar {
        set_prop(c, &hpbar, "visible", B(true))?;
    }

    let clip = c.create("MovieClip", vec![])?;
    set_prop(c, &clip, "scaleX", c.get(vis.clone(), "scaleX")?)?;
    set_prop(c, &clip, "scaleY", c.get(vis.clone(), "scaleY")?)?;
    set_prop(c, &clip, "rotation", c.get(vis, "rotation")?)?;

    let bitmap = c.create("Bitmap", vec![bitmap_data])?;
    c.call(clip.clone(), "addChild", vec![bitmap.clone()])?;
    set_prop(c, &bitmap, "x", left)?;
    set_prop(c, &bitmap, "y", top)?;

    let mouse_ev = c.class("MouseEvent");
    c.call(
        clip.clone(),
        "addEventListener",
        vec![
            c.get(mouse_ev.clone(), "MOUSE_OVER")?,
            c.get(me.clone(), "mOver")?,
        ],
    )?;
    c.call(
        clip.clone(),
        "addEventListener",
        vec![c.get(mouse_ev, "MOUSE_OUT")?, c.get(me, "mOut")?],
    )?;
    Ok(clip)
}

// @as3 ported fe.inter.Sats.mOver | Highlight a SATS target clip and reveal its info tooltip on hover.
pub(crate) fn sats_m_over(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    sats_hover(c, me, args, true)
}

// @as3 ported fe.inter.Sats.mOut | Clear SATS target highlight and hide its info tooltip on pointer exit.
pub(crate) fn sats_m_out(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    sats_hover(c, me, args, false)
}

// @as3 ported fe.inter.Sats.offUnits | Remove SATS unit overlays, detach listeners, and hide queue reticles.
pub(crate) fn sats_off_units(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let units = c.get(me.clone(), "units")?;
    if c.truth(units.clone()) && get_bool(c, &units, "length")? {
        for item in c.items(units, true)? {
            if let Err(other) = (|| -> Result<()> {
                let vis = c.get(me.clone(), "vis")?;
                let item_v = c.get(item, "v")?;
                c.call(vis, "removeChild", vec![item_v.clone()])?;
                let mouse_ev = c.class("MouseEvent");
                c.call(
                    item_v.clone(),
                    "removeEventListener",
                    vec![
                        c.get(mouse_ev.clone(), "MOUSE_OVER")?,
                        c.get(me.clone(), "mOver")?,
                    ],
                )?;
                c.call(
                    item_v,
                    "removeEventListener",
                    vec![c.get(mouse_ev, "MOUSE_OUT")?, c.get(me.clone(), "mOut")?],
                )?;
                Ok(())
            })() && !matches!(other, Flow::Error(_))
            {
                return Err(other);
            }
        }
    }
    set_prop(c, &me, "units", c.create("Array", vec![])?)?;
    for item in c.items(c.get(me, "que")?, true)? {
        set_prop(c, &c.get(item, "vis")?, "visible", B(false))?;
    }
    Ok(U)
}

// @as3 ported fe.inter.SatsCel.run | Sync a SATS target reticle to the center of its linked unit.
pub(crate) fn sats_cel_run(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let un = c.get(me.clone(), "un")?;
    if c.truth(un.clone()) {
        let u = c.get(un, "u")?;
        let x = c.get(u.clone(), "X")?;
        let y = N(get_num(c, &u, "Y")? - get_num(c, &u, "scY")? / 2.0);
        set_prop(c, &me, "X", x.clone())?;
        set_prop(c, &me, "Y", y.clone())?;
        let vis = c.get(me, "vis")?;
        set_prop(c, &vis, "x", x)?;
        set_prop(c, &vis, "y", y)?;
    }
    Ok(U)
}

// ---------------------------------------------------------------------------
// Stand (4 methods)
// ---------------------------------------------------------------------------

// @as3 ported fe.inter.Stand.showWeapon | Configure weapon slot visuals, stars, filters, and dim state.
pub(crate) fn stand_show_weapon(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let clip = arg(args, 0);
    let mode = arg_i32(c, args, 1, 0);
    let dim = arg_i32(c, args, 2, 0);

    let weapon = c.get(clip.clone(), "weapon")?;
    let weapon2 = c.get(clip.clone(), "weapon2")?;
    let nazv = c.get(clip.clone(), "nazv")?;
    let nazv2 = c.get(clip.clone(), "nazv2")?;
    let goldstar = c.get(clip.clone(), "goldstar")?;

    match mode {
        0 => {
            let filters = [
                c.get(me.clone(), "clearFilter")?,
                c.get(me.clone(), "glowFilter")?,
            ];
            set_pair_filters(c, &weapon, &weapon2, &filters)?;
            set_prop(c, &nazv2, "visible", B(false))?;
            set_prop(c, &nazv, "visible", B(false))?;
            set_prop(c, &weapon, "visible", B(true))?;
            set_prop(c, &weapon2, "visible", B(false))?;
            set_prop(c, &goldstar, "visible", B(false))?;
        }
        1 => {
            set_prop(c, &nazv, "visible", B(true))?;
            set_prop(c, &nazv2, "visible", B(false))?;
            set_prop(c, &weapon, "visible", B(true))?;
            set_prop(c, &weapon2, "visible", B(false))?;
            set_prop(c, &goldstar, "visible", B(true))?;
        }
        2 => {
            set_prop(c, &nazv, "visible", B(false))?;
            set_prop(c, &nazv2, "visible", B(true))?;
            let is_alt = c.equal(c.get(c.get(clip, "dop")?, "text")?, s("2"));
            set_prop(c, &weapon, "visible", B(!is_alt))?;
            set_prop(c, &weapon2, "visible", B(is_alt))?;
            c.call(goldstar.clone(), "gotoAndStop", vec![N(3.0)])?;
            set_prop(c, &goldstar, "visible", B(true))?;
        }
        _ => {}
    }

    if get_bool(c, &nazv, "visible")? || get_bool(c, &nazv2, "visible")? {
        let item_filter = c.get(me.clone(), "itemFilter")?;
        if dim == 1 {
            set_prop(c, &weapon, "alpha", N(0.5))?;
            set_pair_filters(c, &weapon, &weapon2, &[item_filter])?;
            set_prop(c, &nazv, "alpha", N(0.35))?;
            set_prop(c, &nazv2, "alpha", N(0.35))?;
        } else {
            let glow_filter = c.get(me, "glowFilter")?;
            set_pair_filters(c, &weapon, &weapon2, &[item_filter, glow_filter])?;
            set_prop(c, &nazv, "alpha", N(1.0))?;
            set_prop(c, &nazv2, "alpha", N(1.0))?;
            set_prop(c, &weapon, "alpha", N(1.0))?;
        }
    }
    Ok(U)
}

// @as3 ported fe.inter.Stand.setButtons | Highlight the active stand page tab button.
pub(crate) fn stand_set_buttons(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let kol_pages = get_num(c, &me, "kolPages")?;
    if kol_pages.is_nan() || kol_pages <= 0.0 {
        return Ok(U);
    }
    let buttons = c.get(me.clone(), "buttons")?;
    let page = c.get(me, "page")?;
    let mut i = 0.0_f64;
    while i < kol_pages {
        c.tick()?;
        let btn = as_instance(
            c,
            &c.get(buttons.clone(), &format_as3_number(i))?,
            "MovieClip",
        );
        let frame = if c.equal(page.clone(), N(i)) {
            2.0
        } else {
            1.0
        };
        c.call(btn, "gotoAndStop", vec![N(frame)])?;
        i += 1.0;
    }
    Ok(U)
}

// @as3 ported fe.inter.Stand.itemOut | Hide the stand item info tooltip on pointer exit.
pub(crate) fn stand_item_out(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    set_prop(c, &c.get(me, "info")?, "visible", B(false))?;
    Ok(U)
}

// @as3 ported fe.inter.Stand.resizeScreen | Center or uniformly scale the weapon stand viewport.
pub(crate) fn stand_resize_screen(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let width = arg_i32(c, args, 0, 0);
    let height = arg_i32(c, args, 1, 0);
    let (vis_x, vis_y) = if width >= 1200 && height >= 800 {
        (get_num(c, &me, "visX")?, get_num(c, &me, "visY")?)
    } else {
        (0.0, 0.0)
    };
    let layout = compute_stand_layout(width, height, vis_x, vis_y);
    let vis = c.get(me, "vis")?;
    if layout.centered {
        set_prop(c, &vis, "x", N(layout.x))?;
        set_prop(c, &vis, "y", N(layout.y))?;
    } else {
        set_prop(c, &vis, "y", N(layout.y))?;
        set_prop(c, &vis, "x", N(layout.x))?;
    }
    set_prop(c, &vis, "scaleY", N(layout.scale))?;
    set_prop(c, &vis, "scaleX", N(layout.scale))?;
    Ok(U)
}

// ---------------------------------------------------------------------------
// Differential & unit tests (all 31 methods + pure helpers)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native::test_util::{
        assert_same_prop, assert_same_result, call_legacy, snapshot_props,
    };
    use std::cell::RefCell;

    thread_local! {
        static DRAW_LOG: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }

    fn sats_test_host(c: &Runtime, obj: V, name: &str, args: &[V]) -> Result<V> {
        match name {
            "new" if c.class_name(obj.clone()) == "Bitmap" => Ok(c.instance("Bitmap")),
            "getBounds" => {
                let rect = c.instance("Rectangle");
                c.set(rect.clone(), "left", N(-12.5))?;
                c.set(rect.clone(), "top", N(-24.0))?;
                Ok(rect)
            }
            "draw" => {
                let mat = args.get(1).cloned().unwrap_or(U);
                let tx = c.get(mat.clone(), "tx").unwrap_or(U);
                let ty = c.get(mat, "ty").unwrap_or(U);
                DRAW_LOG.with(|log| {
                    log.borrow_mut()
                        .push(format!("{}.draw(tx={tx:?}, ty={ty:?})", c.class_name(obj)));
                });
                Ok(U)
            }
            _ => Err(Flow::Unbound(format!("{}.{name}", c.class_name(obj)))),
        }
    }

    fn take_draw_log() -> Vec<String> {
        DRAW_LOG.with(|log| std::mem::take(&mut *log.borrow_mut()))
    }

    fn new_pair() -> (Runtime, Runtime) {
        (Runtime::default(), Runtime::default())
    }

    fn make_child(c: &Runtime, parent: &V, name: &str, class: &str) -> V {
        let child = c.instance(class);
        c.set(parent.clone(), name, child.clone()).unwrap();
        child
    }

    fn build_appear(c: &Runtime, clist: &[&str], vis_hair1: bool) -> (V, V) {
        let me = c.instance("Appear");
        let vis = make_child(c, &me, "vis", "MovieClip");
        for &btn in &[
            "butOk",
            "butCancel",
            "butDef",
            "slRed",
            "slGreen",
            "slBlue",
            "checkHair1",
            "b1Eye",
            "b2Eye",
            "b1Hair",
            "b2Hair",
            "pers",
            "nRed",
            "nGreen",
            "nBlue",
        ] {
            make_child(c, &vis, btn, "MovieClip");
        }
        let arr = c.array(clist.iter().map(|&x| s(x)).collect());
        c.set(me.clone(), "clist", arr).unwrap();
        for (i, &suffix) in clist.iter().enumerate() {
            make_child(c, &vis, &format!("color{suffix}"), "ColorPicker");
            c.set(
                me.clone(),
                &format!("c{suffix}"),
                N((i as f64 + 1.0) * 100.0),
            )
            .unwrap();
        }
        for &handler in &[
            "buttonOk",
            "buttonCancel",
            "buttonDef",
            "changeHandler",
            "openHandler",
            "chColor",
            "changeHair1",
            "chBut",
        ] {
            c.set(me.clone(), handler, s(handler)).unwrap();
        }
        let col = make_child(c, &me, "col", "ColorTransform");
        c.set(col.clone(), "redOffset", N(10.0)).unwrap();
        c.set(col.clone(), "greenOffset", N(-20.0)).unwrap();
        c.set(col, "blueOffset", N(0.0)).unwrap();

        let cls = c.class("Appear");
        c.set(cls.clone(), "visHair1", B(vis_hair1)).unwrap();
        c.set(cls.clone(), "fEye", N(1.0)).unwrap();
        c.set(cls.clone(), "maxEye", N(3.0)).unwrap();
        c.set(cls.clone(), "fHair", N(2.0)).unwrap();
        c.set(cls, "maxHair", N(4.0)).unwrap();
        (me, vis)
    }

    fn build_gui(c: &Runtime) -> (V, V, V, V) {
        let world_cls = c.class("World");
        let w = c.instance("World");
        c.set(world_cls, "w", w.clone()).unwrap();
        let game = make_child(c, &w, "game", "Object");
        make_child(c, &game, "triggers", "Object");
        let invent = make_child(c, &w, "invent", "Invent");
        make_child(c, &invent, "items", "Object");
        let sats = make_child(c, &w, "sats", "Sats");
        c.set(sats.clone(), "odv", N(25.0)).unwrap();
        c.set(sats, "od", N(40.0)).unwrap();
        let pip = make_child(c, &w, "pip", "PipBuck");
        c.set(pip, "active", B(false)).unwrap();
        let ctr = make_child(c, &w, "ctr", "Ctr");
        c.set(ctr.clone(), "active", B(true)).unwrap();
        c.set(ctr, "keyPressed", B(true)).unwrap();

        let me = c.instance("GUI");
        c.set(me.clone(), "active", B(true)).unwrap();
        let vis = make_child(c, &me, "vis", "MovieClip");
        for &name in &[
            "textWeapon",
            "textItem",
            "textMana",
            "info",
            "odBar",
            "visibility",
            "selector",
            "sats",
            "hpbarboss",
            "status",
            "hpBar",
            "hp",
            "manaBar",
            "xpBar",
            "hpPet",
            "vItem",
            "eff0",
            "eff1",
            "eff2",
            "eff3",
            "eff4",
            "eff5",
        ] {
            make_child(c, &vis, name, "MovieClip");
        }
        let od_bar = c.get(vis.clone(), "odBar").unwrap();
        make_child(c, &od_bar, "bar", "MovieClip");
        make_child(c, &od_bar, "bar2", "MovieClip");

        let hp_bar = c.get(vis.clone(), "hpBar").unwrap();
        let hp_fill = make_child(c, &hp_bar, "hp", "MovieClip");
        c.set(hp_fill, "currentFrame", N(1.0)).unwrap();
        make_child(c, &hp_bar, "healhp", "MovieClip");
        make_child(c, &hp_bar, "rad", "MovieClip");
        make_child(c, &hp_bar, "drad", "MovieClip");

        let xp_bar = c.get(vis.clone(), "xpBar").unwrap();
        make_child(c, &xp_bar, "xp", "MovieClip");

        let boss = c.get(vis.clone(), "hpbarboss").unwrap();
        make_child(c, &boss, "bar", "MovieClip");

        let mess = make_child(c, &me, "mess", "MovieClip");
        make_child(c, &mess, "mess", "TextField");
        make_child(c, &me, "dial", "MovieClip");
        make_child(c, &me, "inform", "MovieClip");
        make_child(c, &me, "imp", "MovieClip");
        make_child(c, &me, "holder", "TextField");
        make_child(c, &me, "hp", "TextField");
        make_child(c, &me, "pet", "MovieClip");
        make_child(c, &me, "vitem", "MovieClip");
        make_child(c, &me, "info", "TextField");

        let gg = make_child(c, &me, "gg", "UnitPlayer");
        let pers = make_child(c, &gg, "pers", "Pers");
        c.set(pers.clone(), "xpCur", N(150.0)).unwrap();
        c.set(pers.clone(), "xpPrev", N(100.0)).unwrap();
        c.set(pers, "xpNext", N(300.0)).unwrap();
        c.set(gg.clone(), "hp", N(50.0)).unwrap();
        c.set(gg.clone(), "maxhp", N(100.0)).unwrap();
        c.set(gg.clone(), "healhp", N(20.0)).unwrap();
        c.set(gg.clone(), "rad", N(10.0)).unwrap();
        c.set(gg.clone(), "drad", N(0.5)).unwrap();
        c.set(gg.clone(), "cut", N(0.0)).unwrap();
        c.set(gg.clone(), "poison", N(0.0)).unwrap();
        c.set(gg.clone(), "shithp", N(0.0)).unwrap();
        c.set(gg.clone(), "effects", c.array(vec![])).unwrap();

        let veff = c.array(
            (0..6)
                .map(|_| {
                    let slot = c.instance("MovieClip");
                    make_child(c, &slot, "txt", "TextField");
                    make_child(c, &slot, "vis", "MovieClip");
                    slot
                })
                .collect(),
        );
        c.set(me.clone(), "veff", veff).unwrap();
        c.set(me.clone(), "kolEff", N(6.0)).unwrap();
        c.set(me.clone(), "txtChance", s("Chance")).unwrap();

        (me, vis, gg, w)
    }

    fn build_stand(c: &Runtime) -> (V, V) {
        let me = c.instance("Stand");
        let vis = make_child(c, &me, "vis", "MovieClip");
        c.set(me.clone(), "visX", N(1000.0)).unwrap();
        c.set(me.clone(), "visY", N(700.0)).unwrap();
        c.set(me.clone(), "clearFilter", s("clear")).unwrap();
        c.set(me.clone(), "glowFilter", s("glow")).unwrap();
        c.set(me.clone(), "itemFilter", s("item")).unwrap();
        make_child(c, &me, "info", "MovieClip");
        (me, vis)
    }

    fn build_weapon_clip(c: &Runtime, dop_text: &str) -> V {
        let clip = c.instance("MovieClip");
        for &child in &["weapon", "weapon2", "nazv", "nazv2", "goldstar"] {
            make_child(c, &clip, child, "MovieClip");
        }
        let dop = make_child(c, &clip, "dop", "TextField");
        c.set(dop, "text", s(dop_text)).unwrap();
        clip
    }

    #[test]
    fn pure_helpers_edge_cases() {
        assert_eq!(as3_round(0.5), 1.0);
        assert_eq!(as3_round(-0.5), 0.0);
        assert!(as3_round(f64::NAN).is_nan());

        assert_eq!(as3_min(1.0, 2.0), 1.0);
        assert_eq!(as3_min(1.0, 0.4), 0.4);
        assert!(as3_min(1.0, f64::NAN).is_nan());

        assert_eq!(format_as3_number(0.0), "0");
        assert_eq!(format_as3_number(-0.0), "0");
        assert_eq!(format_as3_number(f64::INFINITY), "Infinity");
        assert_eq!(format_as3_number(f64::NEG_INFINITY), "-Infinity");

        assert_eq!(round_tenth(1.25), 1.3);
        assert_eq!(round_tenth(0.0), 0.0);

        assert_eq!(
            format_rgb_labels("1", "-2", "3"),
            ("R:1".into(), "G:-2".into(), "B:3".into())
        );

        assert_eq!(step_appearance_index(1.0, -1.0, 3.0), (0, true));
        assert_eq!(step_appearance_index(3.0, 1.0, 3.0), (4, true));
        assert_eq!(step_appearance_index(2.0, 1.0, 3.0), (3, false));
        assert_eq!(step_appearance_index(f64::NAN, -1.0, 3.0), (0, true));

        let g_small = compute_gui_layout(800, 600);
        assert!(!g_small.mess_wide);
        assert_eq!(g_small.mess_width, 500.0);
        assert_eq!(g_small.mess_x, 150.0);
        assert_eq!(g_small.dial_x, 0.0);
        assert_eq!(g_small.dial_scale, 800.0 / 1200.0);
        assert_eq!(g_small.imp_y, 250.0);

        let g_wide = compute_gui_layout(1400, 900);
        assert!(g_wide.mess_wide);
        assert_eq!(g_wide.mess_x, 275.0);
        assert_eq!(g_wide.mess_width, 850.0);
        assert_eq!(g_wide.dial_scale, 1.0);
        assert_eq!(g_wide.dial_x, 100.0);

        assert_eq!(holder_warning_class(true, 0.0, 10.0, 5.0, 0.0), "");
        assert_eq!(holder_warning_class(false, 10.0, 10.0, 1.0, 10.0), "");
        assert_eq!(holder_warning_class(false, 2.0, 10.0, 1.0, 10.0), "2");
        assert_eq!(holder_warning_class(false, 1.0, 10.0, 2.0, 10.0), "3");
        assert_eq!(holder_warning_class(false, 0.0, 10.0, 2.0, 1.0), "5");
        assert_eq!(
            format_holder_span("3", "1/10 (5)"),
            "<span class = 'r3'>1/10 (5)</span>"
        );

        let hp = compute_hp_display(15.2, 100.0, 95.0, 120.0);
        assert_eq!(hp.heal_ratio, 1.0);
        assert_eq!(hp.rad_ratio, None);
        assert_eq!(hp.label, "16/100");
        assert!(hp.low_hp && !hp.ok_hp);
        let hp_nan = compute_hp_display(10.0, f64::NAN, 0.0, 0.0);
        assert!(!hp_nan.low_hp && !hp_nan.ok_hp);

        assert_eq!(compute_xp_ratio(150.0, 100.0, 300.0), 0.25);
        assert_eq!(compute_otstup_ys(true), (100.0, 88.0));
        assert_eq!(compute_otstup_ys(false), (70.0, 58.0));

        assert_eq!(
            format_diflock_html("Ch", 0.05),
            "Ch: <span class = 'warn'>5%</span>"
        );
        assert_eq!(
            format_diflock_html("Ch", 0.2),
            "Ch: <span class = 'r3'>20%</span>"
        );
        assert_eq!(
            format_diflock_html("Ch", 0.4),
            "Ch: <span class = 'r2'>40%</span>"
        );
        assert_eq!(format_diflock_html("Ch", 0.755), "Ch: <span>76%</span>");
        assert_eq!(format_diflock_html("Ch", f64::NAN), "Ch: <span>NaN%</span>");

        assert_eq!(
            drop_first_br_line("line1<br>line2<br>line3"),
            "line2<br>line3"
        );
        assert_eq!(drop_first_br_line("abcdef"), "def");

        assert!(compute_stand_layout(1200, 800, 1000.0, 700.0).centered);
        let s_small = compute_stand_layout(600, 800, 1000.0, 700.0);
        assert!(!s_small.centered);
        assert_eq!(s_small.scale, 0.5);
    }

    #[test]
    fn appear_methods_match_legacy() {
        // funcOn & funcOff (including empty clist and unattached guard)
        for clist in [vec![], vec!["1", "2"]] {
            let (cn, cl) = new_pair();
            let (mn, vn) = build_appear(&cn, &clist, true);
            let (ml, vl) = build_appear(&cl, &clist, true);

            // funcOff before funcOn should be a no-op
            assert_same_result(
                &appear_func_off(&cn, mn.clone(), &[]),
                &call_legacy(&cl, "Appear", "funcOff", ml.clone(), &[]),
                "Appear.funcOff(guard)",
            );

            assert_same_result(
                &appear_func_on(&cn, mn.clone(), &[]),
                &call_legacy(&cl, "Appear", "funcOn", ml.clone(), &[]),
                "Appear.funcOn",
            );
            for &name in &[
                "butOk",
                "butCancel",
                "butDef",
                "slRed",
                "slGreen",
                "slBlue",
                "checkHair1",
                "b1Eye",
                "b2Eye",
                "b1Hair",
                "b2Hair",
            ] {
                let dn = cn.get(vn.clone(), name).unwrap();
                let dl = cl.get(vl.clone(), name).unwrap();
                assert_eq!(
                    snapshot_props(&cn, &dn),
                    snapshot_props(&cl, &dl),
                    "listener {name}"
                );
            }
            for &suffix in &clist {
                let dn = cn.get(vn.clone(), &format!("color{suffix}")).unwrap();
                let dl = cl.get(vl.clone(), &format!("color{suffix}")).unwrap();
                let keys_n: Vec<String> = snapshot_props(&cn, &dn)
                    .into_iter()
                    .map(|(k, _)| k)
                    .collect();
                let keys_l: Vec<String> = snapshot_props(&cl, &dl)
                    .into_iter()
                    .map(|(k, _)| k)
                    .collect();
                assert_eq!(keys_n, keys_l, "color{suffix} event keys");
                for key in keys_n {
                    let ln = cn.get(dn.clone(), &key).unwrap();
                    let ll = cl.get(dl.clone(), &key).unwrap();
                    assert_eq!(
                        cn.items(ln, true).unwrap().len(),
                        cl.items(ll, true).unwrap().len()
                    );
                }
            }

            assert_same_result(
                &appear_func_off(&cn, mn, &[]),
                &call_legacy(&cl, "Appear", "funcOff", ml, &[]),
                "Appear.funcOff",
            );
            for &name in &["butOk", "slRed", "checkHair1", "b2Hair"] {
                let dn = cn.get(vn.clone(), name).unwrap();
                let dl = cl.get(vl.clone(), name).unwrap();
                assert_eq!(
                    snapshot_props(&cn, &dn),
                    snapshot_props(&cl, &dl),
                    "removed {name}"
                );
            }
        }

        // setColors, setRGB, changeHair1
        let (cn, cl) = new_pair();
        let (mn, vn) = build_appear(&cn, &["Body", "Hair"], true);
        let (ml, vl) = build_appear(&cl, &["Body", "Hair"], true);
        assert_same_result(
            &appear_set_colors(&cn, mn.clone(), &[]),
            &call_legacy(&cl, "Appear", "setColors", ml.clone(), &[]),
            "Appear.setColors",
        );
        for &k in &["colorBody", "colorHair", "checkHair1"] {
            assert_eq!(
                snapshot_props(&cn, &cn.get(vn.clone(), k).unwrap()),
                snapshot_props(&cl, &cl.get(vl.clone(), k).unwrap())
            );
        }

        assert_same_result(
            &appear_set_rgb(&cn, mn.clone(), &[]),
            &call_legacy(&cl, "Appear", "setRGB", ml.clone(), &[]),
            "Appear.setRGB",
        );
        for &k in &["nRed", "nGreen", "nBlue"] {
            assert_same_prop(
                &cn,
                &cn.get(vn.clone(), k).unwrap(),
                &cl,
                &cl.get(vl.clone(), k).unwrap(),
                "text",
                k,
            );
        }

        cn.set(
            cn.get(vn.clone(), "checkHair1").unwrap(),
            "selected",
            B(false),
        )
        .unwrap();
        cl.set(
            cl.get(vl.clone(), "checkHair1").unwrap(),
            "selected",
            B(false),
        )
        .unwrap();
        assert_same_result(
            &appear_change_hair1(&cn, mn.clone(), &[U]),
            &call_legacy(&cl, "Appear", "changeHair1", ml.clone(), &[U]),
            "Appear.changeHair1",
        );
        assert_same_prop(
            &cn,
            &cn.class("Appear"),
            &cl,
            &cl.class("Appear"),
            "visHair1",
            "Appear",
        );
        assert_same_prop(
            &cn,
            &cn.get(vn.clone(), "pers").unwrap(),
            &cl,
            &cl.get(vl.clone(), "pers").unwrap(),
            "currentFrame",
            "pers",
        );

        // chBut: wrap-around on b1Eye, b2Eye, b1Hair, b2Hair, plus unknown/null
        for &btn_name in &[
            "b1Eye", "b2Eye", "b2Eye", "b2Eye", "b1Hair", "b1Hair", "b2Hair", "other",
        ] {
            let make_ev = |c: &Runtime| {
                let ev = c.instance("MouseEvent");
                let target = c.instance("DisplayObject");
                c.set(target.clone(), "name", s(btn_name)).unwrap();
                c.set(ev.clone(), "currentTarget", target).unwrap();
                ev
            };
            let en = make_ev(&cn);
            let el = make_ev(&cl);
            assert_same_result(
                &appear_ch_but(&cn, mn.clone(), &[en]),
                &call_legacy(&cl, "Appear", "chBut", ml.clone(), &[el]),
                btn_name,
            );
            assert_same_prop(
                &cn,
                &cn.class("Appear"),
                &cl,
                &cl.class("Appear"),
                "fEye",
                btn_name,
            );
            assert_same_prop(
                &cn,
                &cn.class("Appear"),
                &cl,
                &cl.class("Appear"),
                "fHair",
                btn_name,
            );
        }
        // Null currentTarget name
        let en = cn.instance("MouseEvent");
        let el = cl.instance("MouseEvent");
        assert_same_result(
            &appear_ch_but(&cn, mn, &[en]),
            &call_legacy(&cl, "Appear", "chBut", ml, &[el]),
            "Appear.chBut(null)",
        );
    }

    #[test]
    fn gui_layout_and_visibility_match_legacy() {
        for (w, h) in [(800, 600), (1050, 720), (1200, 800), (1600, 1000)] {
            let (cn, cl) = new_pair();
            let (mn, vn, _, _) = build_gui(&cn);
            let (ml, vl, _, _) = build_gui(&cl);
            assert_same_result(
                &gui_resize_screen(&cn, mn.clone(), &[N(w as f64), N(h as f64)]),
                &call_legacy(
                    &cl,
                    "GUI",
                    "resizeScreen",
                    ml.clone(),
                    &[N(w as f64), N(h as f64)],
                ),
                "GUI.resizeScreen",
            );
            assert_same_prop(&cn, &mn, &cl, &ml, "screenX", "GUI");
            assert_same_prop(&cn, &mn, &cl, &ml, "screenY", "GUI");
            for &child in &[
                "textWeapon",
                "info",
                "odBar",
                "visibility",
                "selector",
                "sats",
                "hpbarboss",
            ] {
                assert_eq!(
                    snapshot_props(&cn, &cn.get(vn.clone(), child).unwrap()),
                    snapshot_props(&cl, &cl.get(vl.clone(), child).unwrap()),
                    "GUI.resizeScreen.{child}"
                );
            }
            for &child in &["mess", "dial", "inform", "imp"] {
                assert_eq!(
                    snapshot_props(&cn, &cn.get(mn.clone(), child).unwrap()),
                    snapshot_props(&cl, &cl.get(ml.clone(), child).unwrap()),
                    "GUI.resizeScreen.{child}"
                );
            }
        }

        // setStatus with nomed=false and nomed=true
        for nomed in [false, true] {
            let (cn, cl) = new_pair();
            let (mn, vn, _, wn) = build_gui(&cn);
            let (ml, vl, _, wl) = build_gui(&cl);
            for (c, w) in [(&cn, &wn), (&cl, &wl)] {
                let trig = c
                    .get(c.get(w.clone(), "game").unwrap(), "triggers")
                    .unwrap();
                c.set(trig, "nomed", B(nomed)).unwrap();
            }
            assert_same_result(
                &gui_set_status(&cn, mn, &[]),
                &call_legacy(&cl, "GUI", "setStatus", ml, &[]),
                "GUI.setStatus",
            );
            assert_same_prop(
                &cn,
                &cn.get(vn, "status").unwrap(),
                &cl,
                &cl.get(vl, "status").unwrap(),
                "visible",
                "status",
            );
        }

        // hpBarOnOff (default arg, false, true with active=false)
        for (args, active) in [
            (vec![], true),
            (vec![B(false)], true),
            (vec![B(true)], false),
        ] {
            let (cn, cl) = new_pair();
            let (mn, vn, _, _) = build_gui(&cn);
            let (ml, vl, _, _) = build_gui(&cl);
            cn.set(mn.clone(), "active", B(active)).unwrap();
            cl.set(ml.clone(), "active", B(active)).unwrap();
            assert_same_result(
                &gui_hp_bar_on_off(&cn, mn, &args),
                &call_legacy(&cl, "GUI", "hpBarOnOff", ml, &args),
                "GUI.hpBarOnOff",
            );
            for &name in GUI_HP_BAR_GROUP {
                assert_same_prop(
                    &cn,
                    &cn.get(vn.clone(), name).unwrap(),
                    &cl,
                    &cl.get(vl.clone(), name).unwrap(),
                    "visible",
                    name,
                );
            }
        }

        // allOff
        let (cn, cl) = new_pair();
        let (mn, vn, _, _) = build_gui(&cn);
        let (ml, vl, _, _) = build_gui(&cl);
        assert_same_result(
            &gui_all_off(&cn, mn.clone(), &[]),
            &call_legacy(&cl, "GUI", "allOff", ml.clone(), &[]),
            "GUI.allOff",
        );
        assert_same_prop(&cn, &mn, &cl, &ml, "active", "GUI");
        for &name in GUI_OFF_GROUP_A
            .iter()
            .chain(GUI_OFF_GROUP_B)
            .chain(GUI_OFF_GROUP_C)
        {
            assert_same_prop(
                &cn,
                &cn.get(vn.clone(), name).unwrap(),
                &cl,
                &cl.get(vl.clone(), name).unwrap(),
                "visible",
                name,
            );
        }
        assert_same_prop(
            &cn,
            &cn.get(vn, "hpbarboss").unwrap(),
            &cl,
            &cl.get(vl, "hpbarboss").unwrap(),
            "visible",
            "hpbarboss",
        );

        // setOtstup (all 4 combinations of pet/vitem visibility)
        for (pet_vis, vitem_vis) in [(false, false), (false, true), (true, false), (true, true)] {
            let (cn, cl) = new_pair();
            let (mn, vn, _, _) = build_gui(&cn);
            let (ml, vl, _, _) = build_gui(&cl);
            for (c, m) in [(&cn, &mn), (&cl, &ml)] {
                c.set(c.get(m.clone(), "pet").unwrap(), "visible", B(pet_vis))
                    .unwrap();
                c.set(c.get(m.clone(), "vitem").unwrap(), "visible", B(vitem_vis))
                    .unwrap();
            }
            assert_same_result(
                &gui_set_otstup(&cn, mn.clone(), &[]),
                &call_legacy(&cl, "GUI", "setOtstup", ml.clone(), &[]),
                "GUI.setOtstup",
            );
            assert_same_prop(
                &cn,
                &cn.get(mn, "vitem").unwrap(),
                &cl,
                &cl.get(ml, "vitem").unwrap(),
                "y",
                "vitem",
            );
            assert_same_prop(
                &cn,
                &cn.get(vn.clone(), "textItem").unwrap(),
                &cl,
                &cl.get(vl.clone(), "textItem").unwrap(),
                "y",
                "textItem",
            );
            assert_same_prop(
                &cn,
                &cn.get(vn, "textMana").unwrap(),
                &cl,
                &cl.get(vl, "textMana").unwrap(),
                "y",
                "textMana",
            );
        }

        // setSats
        for (arg_v, active) in [(B(true), true), (B(true), false), (B(false), true)] {
            let (cn, cl) = new_pair();
            let (mn, vn, _, _) = build_gui(&cn);
            let (ml, vl, _, _) = build_gui(&cl);
            cn.set(mn.clone(), "active", B(active)).unwrap();
            cl.set(ml.clone(), "active", B(active)).unwrap();
            assert_same_result(
                &gui_set_sats(&cn, mn, std::slice::from_ref(&arg_v)),
                &call_legacy(&cl, "GUI", "setSats", ml, &[arg_v]),
                "GUI.setSats",
            );
            assert_same_prop(
                &cn,
                &cn.get(vn, "sats").unwrap(),
                &cl,
                &cl.get(vl, "sats").unwrap(),
                "visible",
                "sats",
            );
        }

        // scrollClick
        let (cn, cl) = new_pair();
        let (mn, _, _, wn) = build_gui(&cn);
        let (ml, _, _, wl) = build_gui(&cl);
        let en = cn.instance("MouseEvent");
        let el = cl.instance("MouseEvent");
        assert_same_result(
            &gui_scroll_click(&cn, mn, std::slice::from_ref(&en)),
            &call_legacy(&cl, "GUI", "scrollClick", ml, std::slice::from_ref(&el)),
            "GUI.scrollClick",
        );
        assert_eq!(
            snapshot_props(&cn, &cn.get(wn, "ctr").unwrap()),
            snapshot_props(&cl, &cl.get(wl, "ctr").unwrap())
        );
        assert_same_prop(&cn, &en, &cl, &el, "$stopped", "event");
    }

    #[test]
    fn gui_bars_holder_effects_and_text_match_legacy() {
        // setHolder: no weapon, no ammo, normal, tip4, low/empty states
        type BossBarCase = Option<(f64, f64, f64, f64, f64, bool)>;
        let cases: &[BossBarCase] = &[
            None,
            Some((1.0, 5.0, 10.0, 1.0, 20.0, false)),
            Some((1.0, 10.0, 10.0, 1.0, 20.0, true)),
            Some((1.0, 2.0, 10.0, 1.0, 20.0, true)),
            Some((1.0, 1.0, 10.0, 3.0, 20.0, true)),
            Some((1.0, 0.0, 10.0, 3.0, 1.0, true)),
            Some((4.0, 2.0, 0.0, 1.0, 7.0, true)),
        ];
        for case in cases {
            let (cn, cl) = new_pair();
            let (mn, _, ggn, wn) = build_gui(&cn);
            let (ml, _, ggl, wl) = build_gui(&cl);
            if let Some((tip, hold, holder, rashod, kol, has_ammo)) = *case {
                for (c, gg, w) in [(&cn, &ggn, &wn), (&cl, &ggl, &wl)] {
                    let weap = c.instance("Weapon");
                    c.set(weap.clone(), "tip", N(tip)).unwrap();
                    c.set(weap.clone(), "hold", N(hold)).unwrap();
                    c.set(weap.clone(), "holder", N(holder)).unwrap();
                    c.set(weap.clone(), "rashod", N(rashod)).unwrap();
                    if has_ammo {
                        c.set(weap.clone(), "ammo", s("9mm")).unwrap();
                        let items = c.get(c.get(w.clone(), "invent").unwrap(), "items").unwrap();
                        let entry = c.instance("Item");
                        c.set(entry.clone(), "kol", N(kol)).unwrap();
                        c.set(items, "9mm", entry).unwrap();
                    }
                    c.set(gg.clone(), "currentWeapon", weap).unwrap();
                }
            }
            assert_same_result(
                &gui_set_holder(&cn, mn.clone(), &[]),
                &call_legacy(&cl, "GUI", "setHolder", ml.clone(), &[]),
                "GUI.setHolder",
            );
            assert_same_prop(
                &cn,
                &cn.get(mn, "holder").unwrap(),
                &cl,
                &cl.get(ml, "holder").unwrap(),
                "htmlText",
                "holder",
            );
        }

        // setOd
        for setup in [0, 1, 2] {
            let (cn, cl) = new_pair();
            let (mn, vn, ggn, _) = build_gui(&cn);
            let (ml, vl, ggl, _) = build_gui(&cl);
            for (c, gg) in [(&cn, &ggn), (&cl, &ggl)] {
                match setup {
                    0 => {
                        c.set(gg.clone(), "currentWeapon", Null).unwrap();
                    }
                    1 => {
                        let weap = c.instance("Weapon");
                        c.set(weap.clone(), "noSats", B(true)).unwrap();
                        c.set(gg.clone(), "currentWeapon", weap).unwrap();
                    }
                    _ => {
                        let weap = c.instance("Weapon");
                        c.set(weap.clone(), "noSats", B(false)).unwrap();
                        c.set(gg.clone(), "currentWeapon", weap).unwrap();
                    }
                }
            }
            assert_same_result(
                &gui_set_od(&cn, mn.clone(), &[]),
                &call_legacy(&cl, "GUI", "setOd", ml.clone(), &[]),
                "GUI.setOd",
            );
            assert_same_prop(&cn, &mn, &cl, &ml, "t_od", "GUI");
            assert_eq!(
                snapshot_props(&cn, &cn.get(vn, "odBar").unwrap()),
                snapshot_props(&cl, &cl.get(vl, "odBar").unwrap())
            );
        }

        // setHp (healthy, low HP pulse, recovered HP stop, dead, high rad & drad)
        for &(hp, heal, rad, drad, frame) in &[
            (80.0, 10.0, 20.0, 0.4, 1.0),
            (10.0, 5.0, 120.0, 1.8, 1.0),
            (50.0, 80.0, 50.0, 1.0, 5.0),
            (0.0, 10.0, 10.0, 0.0, 1.0),
        ] {
            let (cn, cl) = new_pair();
            let (mn, vn, ggn, _) = build_gui(&cn);
            let (ml, vl, ggl, _) = build_gui(&cl);
            for (c, gg, v) in [(&cn, &ggn, &vn), (&cl, &ggl, &vl)] {
                c.set(gg.clone(), "hp", N(hp)).unwrap();
                c.set(gg.clone(), "healhp", N(heal)).unwrap();
                c.set(gg.clone(), "rad", N(rad)).unwrap();
                c.set(gg.clone(), "drad", N(drad)).unwrap();
                let hp_fill = c.get(c.get(v.clone(), "hpBar").unwrap(), "hp").unwrap();
                c.set(hp_fill, "currentFrame", N(frame)).unwrap();
            }
            assert_same_result(
                &gui_set_hp(&cn, mn.clone(), &[]),
                &call_legacy(&cl, "GUI", "setHp", ml.clone(), &[]),
                "GUI.setHp",
            );
            assert_same_prop(
                &cn,
                &cn.get(mn, "hp").unwrap(),
                &cl,
                &cl.get(ml, "hp").unwrap(),
                "text",
                "hp",
            );
            for &sub in &["hp", "healhp", "rad", "drad"] {
                let dn = cn.get(cn.get(vn.clone(), "hpBar").unwrap(), sub).unwrap();
                let dl = cl.get(cl.get(vl.clone(), "hpBar").unwrap(), sub).unwrap();
                assert_eq!(
                    snapshot_props(&cn, &dn),
                    snapshot_props(&cl, &dl),
                    "hpBar.{sub}"
                );
            }
        }

        // setXp
        let (cn, cl) = new_pair();
        let (mn, vn, _, _) = build_gui(&cn);
        let (ml, vl, _, _) = build_gui(&cl);
        assert_same_result(
            &gui_set_xp(&cn, mn, &[]),
            &call_legacy(&cl, "GUI", "setXp", ml, &[]),
            "GUI.setXp",
        );
        assert_same_prop(
            &cn,
            &cn.get(cn.get(vn, "xpBar").unwrap(), "xp").unwrap(),
            &cl,
            &cl.get(cl.get(vl, "xpBar").unwrap(), "xp").unwrap(),
            "scaleX",
            "xpBar.xp",
        );

        // setEffects: active=false, cut+poison+shit+effects (with pip active=true and food/vse/forever)
        for &(active, pip_active, cut, poison, shit) in &[
            (false, false, 1.0, 2.0, 3.0),
            (true, true, 1.24, 3.66, 2.1),
            (true, false, 0.0, 0.0, 0.0),
        ] {
            let (cn, cl) = new_pair();
            let (mn, _, ggn, wn) = build_gui(&cn);
            let (ml, _, ggl, wl) = build_gui(&cl);
            for (c, m, gg, w) in [(&cn, &mn, &ggn, &wn), (&cl, &ml, &ggl, &wl)] {
                c.set(m.clone(), "active", B(active)).unwrap();
                c.set(c.get(w.clone(), "pip").unwrap(), "active", B(pip_active))
                    .unwrap();
                c.set(gg.clone(), "cut", N(cut)).unwrap();
                c.set(gg.clone(), "poison", N(poison)).unwrap();
                c.set(gg.clone(), "shithp", N(shit)).unwrap();
                let e0 = c.instance("Effect");
                c.set(e0.clone(), "vse", B(false)).unwrap();
                c.set(e0.clone(), "forever", B(false)).unwrap();
                c.set(e0.clone(), "t", N(95.0)).unwrap();
                c.set(e0.clone(), "tip", N(3.0)).unwrap();
                let e1 = c.instance("Effect");
                c.set(e1.clone(), "vse", B(false)).unwrap();
                c.set(e1.clone(), "forever", B(true)).unwrap();
                c.set(e1.clone(), "tip", N(1.0)).unwrap();
                c.set(e1.clone(), "id", s("buff")).unwrap();
                let e2 = c.instance("Effect");
                c.set(e2.clone(), "vse", B(true)).unwrap();
                c.set(gg.clone(), "effects", c.array(vec![e0, e1, e2]))
                    .unwrap();
            }
            assert_same_result(
                &gui_set_effects(&cn, mn.clone(), &[]),
                &call_legacy(&cl, "GUI", "setEffects", ml.clone(), &[]),
                "GUI.setEffects",
            );
            assert_same_prop(&cn, &mn, &cl, &ml, "effIsVis", "GUI");
            let ven = cn.get(mn, "veff").unwrap();
            let vel = cl.get(ml, "veff").unwrap();
            for i in 0..6 {
                let sn = cn.get(ven.clone(), &i.to_string()).unwrap();
                let sl = cl.get(vel.clone(), &i.to_string()).unwrap();
                assert_same_prop(&cn, &sn, &cl, &sl, "visible", &format!("veff[{i}]"));
                assert_same_prop(&cn, &sn, &cl, &sl, "alpha", &format!("veff[{i}]"));
                assert_same_prop(
                    &cn,
                    &cn.get(sn.clone(), "txt").unwrap(),
                    &cl,
                    &cl.get(sl.clone(), "txt").unwrap(),
                    "text",
                    &format!("veff[{i}].txt"),
                );
                assert_same_prop(
                    &cn,
                    &cn.get(sn, "vis").unwrap(),
                    &cl,
                    &cl.get(sl, "vis").unwrap(),
                    "currentFrame",
                    &format!("veff[{i}].vis"),
                );
            }
        }

        // diflock
        for chance in [0.0, 0.09, 0.1, 0.29, 0.3, 0.49, 0.5, 0.996, f64::NAN] {
            let (cn, cl) = new_pair();
            let (mn, _, _, _) = build_gui(&cn);
            let (ml, _, _, _) = build_gui(&cl);
            assert_same_result(
                &gui_diflock(&cn, mn, &[N(chance)]),
                &call_legacy(&cl, "GUI", "diflock", ml, &[N(chance)]),
                "GUI.diflock",
            );
        }

        // remStr
        for &(kol, html) in &[
            (0.0, "a<br>b"),
            (1.0, "only"),
            (3.0, "first<br>second<br>third"),
            (2.0, "nobr"),
        ] {
            let (cn, cl) = new_pair();
            let (mn, _, _, _) = build_gui(&cn);
            let (ml, _, _, _) = build_gui(&cl);
            for (c, m) in [(&cn, &mn), (&cl, &ml)] {
                c.set(m.clone(), "kolStr", N(kol)).unwrap();
                c.set(c.get(m.clone(), "info").unwrap(), "htmlText", s(html))
                    .unwrap();
            }
            assert_same_result(
                &gui_rem_str(&cn, mn.clone(), &[]),
                &call_legacy(&cl, "GUI", "remStr", ml.clone(), &[]),
                "GUI.remStr",
            );
            assert_same_prop(&cn, &mn, &cl, &ml, "kolStr", "GUI");
            assert_same_prop(
                &cn,
                &cn.get(mn, "info").unwrap(),
                &cl,
                &cl.get(ml, "info").unwrap(),
                "htmlText",
                "info",
            );
        }

        // hpBarBoss
        for ratio in [0.0, -0.2, 0.65, f64::NAN] {
            let (cn, cl) = new_pair();
            let (mn, vn, _, _) = build_gui(&cn);
            let (ml, vl, _, _) = build_gui(&cl);
            assert_same_result(
                &gui_hp_bar_boss(&cn, mn, &[N(ratio)]),
                &call_legacy(&cl, "GUI", "hpBarBoss", ml, &[N(ratio)]),
                "GUI.hpBarBoss",
            );
            let bn = cn.get(vn, "hpbarboss").unwrap();
            let bl = cl.get(vl, "hpbarboss").unwrap();
            assert_same_prop(&cn, &bn, &cl, &bl, "visible", "hpbarboss");
            assert_same_prop(
                &cn,
                &cn.get(bn, "bar").unwrap(),
                &cl,
                &cl.get(bl, "bar").unwrap(),
                "scaleX",
                "hpbarboss.bar",
            );
        }
    }

    #[test]
    fn sats_and_stand_methods_match_legacy() {
        // Sats.getReady
        for case in [0, 1, 2, 3, 4] {
            let (cn, cl) = new_pair();
            let mn = cn.instance("Sats");
            let ml = cl.instance("Sats");
            for (c, m) in [(&cn, &mn), (&cl, &ml)] {
                let que = match case {
                    0 => c.array(vec![]),
                    1 => {
                        let slot = c.instance("SatsCel");
                        c.set(slot.clone(), "un", Null).unwrap();
                        c.array(vec![slot])
                    }
                    2 => {
                        let slot = c.instance("SatsCel");
                        let un = c.instance("Object");
                        c.set(slot.clone(), "un", un).unwrap();
                        c.set(slot.clone(), "begined", B(true)).unwrap();
                        c.array(vec![slot])
                    }
                    3 => {
                        let slot = c.instance("SatsCel");
                        let un = c.instance("Object");
                        let u = make_child(c, &un, "u", "Unit");
                        c.set(u, "sost", N(2.0)).unwrap();
                        c.set(slot.clone(), "un", un).unwrap();
                        c.array(vec![slot])
                    }
                    _ => {
                        let slot = c.instance("SatsCel");
                        let un = c.instance("Object");
                        let u = make_child(c, &un, "u", "Unit");
                        c.set(u, "sost", N(3.0)).unwrap();
                        c.set(slot.clone(), "un", un).unwrap();
                        c.array(vec![slot])
                    }
                };
                c.set(m.clone(), "que", que).unwrap();
            }
            assert_same_result(
                &sats_get_ready(&cn, mn, &[]),
                &call_legacy(&cl, "Sats", "getReady", ml, &[]),
                "Sats.getReady",
            );
        }

        // Sats.drawUnit
        let cn = Runtime::new(1, sats_test_host);
        let cl = Runtime::new(1, sats_test_host);
        let build_draw_ctx = |c: &Runtime| {
            let sats = c.instance("Sats");
            c.set(sats.clone(), "ct", s("ct")).unwrap();
            c.set(sats.clone(), "mOver", s("mOver")).unwrap();
            c.set(sats.clone(), "mOut", s("mOut")).unwrap();
            let unit = c.instance("Unit");
            let vis = make_child(c, &unit, "vis", "MovieClip");
            c.set(vis.clone(), "width", N(40.0)).unwrap();
            c.set(vis.clone(), "height", N(60.0)).unwrap();
            c.set(vis.clone(), "scaleX", N(-1.0)).unwrap();
            c.set(vis.clone(), "scaleY", N(1.2)).unwrap();
            c.set(vis, "rotation", N(15.0)).unwrap();
            let hpbar = make_child(c, &unit, "hpbar", "MovieClip");
            c.set(hpbar, "visible", B(true)).unwrap();
            (sats, unit)
        };
        let (sn, un) = build_draw_ctx(&cn);
        let (sl, ul) = build_draw_ctx(&cl);
        take_draw_log();
        let rn = sats_draw_unit(&cn, sn, std::slice::from_ref(&un)).unwrap();
        let log_n = take_draw_log();
        let rl = call_legacy(&cl, "Sats", "drawUnit", sl, std::slice::from_ref(&ul)).unwrap();
        let log_l = take_draw_log();
        assert_eq!(log_n, log_l);
        assert_same_prop(&cn, &rn, &cl, &rl, "scaleX", "drawn");
        assert_same_prop(&cn, &rn, &cl, &rl, "scaleY", "drawn");
        assert_same_prop(&cn, &rn, &cl, &rl, "rotation", "drawn");
        assert_same_prop(
            &cn,
            &cn.get(un, "hpbar").unwrap(),
            &cl,
            &cl.get(ul, "hpbar").unwrap(),
            "visible",
            "hpbar restored",
        );

        // Sats.mOver & Sats.mOut (with active/noPerc and missing-child error swallowing)
        for &(active, no_perc, with_child) in &[
            (true, false, true),
            (true, true, true),
            (false, false, false),
        ] {
            let (cn, cl) = new_pair();
            let setup = |c: &Runtime| {
                let sats = c.instance("Sats");
                c.set(sats.clone(), "active", B(active)).unwrap();
                c.set(sats.clone(), "fGlow", s("glow")).unwrap();
                let weap = make_child(c, &sats, "weapon", "Weapon");
                c.set(weap, "noPerc", B(no_perc)).unwrap();
                let parent = c.instance("MovieClip");
                let target = c.instance("MovieClip");
                c.call(parent.clone(), "addChild", vec![target.clone()])
                    .unwrap();
                c.set(target.clone(), "parent", parent.clone()).unwrap();
                let info = if with_child {
                    let holder = c.instance("MovieClip");
                    let info = make_child(c, &holder, "info", "TextField");
                    c.call(parent, "addChild", vec![holder]).unwrap();
                    Some(info)
                } else {
                    None
                };
                let ev = c.instance("MouseEvent");
                c.set(ev.clone(), "currentTarget", target.clone()).unwrap();
                (sats, ev, target, info)
            };
            let (sn, en, tn, in_) = setup(&cn);
            let (sl, el, tl, il) = setup(&cl);
            assert_same_result(
                &sats_m_over(&cn, sn.clone(), std::slice::from_ref(&en)),
                &call_legacy(&cl, "Sats", "mOver", sl.clone(), std::slice::from_ref(&el)),
                "Sats.mOver",
            );
            assert_same_prop(&cn, &tn, &cl, &tl, "filters", "mOver.filters");
            if let (Some(a), Some(b)) = (&in_, &il) {
                assert_same_prop(&cn, a, &cl, b, "visible", "mOver.info");
            }
            assert_same_result(
                &sats_m_out(&cn, sn, &[en]),
                &call_legacy(&cl, "Sats", "mOut", sl, &[el]),
                "Sats.mOut",
            );
            assert_same_prop(&cn, &tn, &cl, &tl, "filters", "mOut.filters");
            if let (Some(a), Some(b)) = (&in_, &il) {
                assert_same_prop(&cn, a, &cl, b, "visible", "mOut.info");
            }
        }

        // Sats.offUnits
        let (cn, cl) = new_pair();
        let setup_off = |c: &Runtime| {
            let sats = c.instance("Sats");
            let vis = make_child(c, &sats, "vis", "MovieClip");
            c.set(sats.clone(), "mOver", s("mOver")).unwrap();
            c.set(sats.clone(), "mOut", s("mOut")).unwrap();
            let u0 = c.instance("Object");
            let v0 = make_child(c, &u0, "v", "MovieClip");
            c.call(vis, "addChild", vec![v0]).unwrap();
            c.set(sats.clone(), "units", c.array(vec![u0])).unwrap();
            let q0 = c.instance("SatsCel");
            let qv = make_child(c, &q0, "vis", "MovieClip");
            c.set(qv.clone(), "visible", B(true)).unwrap();
            c.set(sats.clone(), "que", c.array(vec![q0])).unwrap();
            (sats, qv)
        };
        let (sn, qn) = setup_off(&cn);
        let (sl, ql) = setup_off(&cl);
        assert_same_result(
            &sats_off_units(&cn, sn.clone(), &[]),
            &call_legacy(&cl, "Sats", "offUnits", sl.clone(), &[]),
            "Sats.offUnits",
        );
        assert_same_prop(
            &cn,
            &cn.get(sn, "units").unwrap(),
            &cl,
            &cl.get(sl, "units").unwrap(),
            "length",
            "units.length",
        );
        assert_same_prop(&cn, &qn, &cl, &ql, "visible", "que[0].vis");

        // SatsCel.run
        for has_un in [false, true] {
            let (cn, cl) = new_pair();
            let setup_cel = |c: &Runtime| {
                let cel = c.instance("SatsCel");
                make_child(c, &cel, "vis", "MovieClip");
                if has_un {
                    let un = make_child(c, &cel, "un", "Object");
                    let u = make_child(c, &un, "u", "Unit");
                    c.set(u.clone(), "X", N(120.0)).unwrap();
                    c.set(u.clone(), "Y", N(300.0)).unwrap();
                    c.set(u, "scY", N(80.0)).unwrap();
                }
                cel
            };
            let mn = setup_cel(&cn);
            let ml = setup_cel(&cl);
            assert_same_result(
                &sats_cel_run(&cn, mn.clone(), &[]),
                &call_legacy(&cl, "SatsCel", "run", ml.clone(), &[]),
                "SatsCel.run",
            );
            assert_same_prop(&cn, &mn, &cl, &ml, "X", "SatsCel");
            assert_same_prop(&cn, &mn, &cl, &ml, "Y", "SatsCel");
            assert_eq!(
                snapshot_props(&cn, &cn.get(mn, "vis").unwrap()),
                snapshot_props(&cl, &cl.get(ml, "vis").unwrap())
            );
        }

        // Stand.showWeapon (modes 0, 1, 2 with dop=1/2, dim=0/1)
        for &(mode, dim, dop) in &[
            (0, 0, "1"),
            (1, 0, "1"),
            (1, 1, "1"),
            (2, 0, "1"),
            (2, 1, "2"),
        ] {
            let (cn, cl) = new_pair();
            let (mn, _) = build_stand(&cn);
            let (ml, _) = build_stand(&cl);
            let clip_n = build_weapon_clip(&cn, dop);
            let clip_l = build_weapon_clip(&cl, dop);
            assert_same_result(
                &stand_show_weapon(&cn, mn, &[clip_n.clone(), N(mode as f64), N(dim as f64)]),
                &call_legacy(
                    &cl,
                    "Stand",
                    "showWeapon",
                    ml,
                    &[clip_l.clone(), N(mode as f64), N(dim as f64)],
                ),
                "Stand.showWeapon",
            );
            for &sub in &["weapon", "weapon2", "nazv", "nazv2", "goldstar"] {
                let dn = cn.get(clip_n.clone(), sub).unwrap();
                let dl = cl.get(clip_l.clone(), sub).unwrap();
                assert_eq!(
                    snapshot_props(&cn, &dn),
                    snapshot_props(&cl, &dl),
                    "Stand.showWeapon.{sub}"
                );
            }
        }

        // Stand.setButtons
        for &(kol, page) in &[(0.0, 0.0), (3.0, 1.0)] {
            let (cn, cl) = new_pair();
            let setup_btn = |c: &Runtime| {
                let (st, _) = build_stand(c);
                c.set(st.clone(), "kolPages", N(kol)).unwrap();
                c.set(st.clone(), "page", N(page)).unwrap();
                let btns = c.array((0..3).map(|_| c.instance("MovieClip")).collect());
                c.set(st.clone(), "buttons", btns.clone()).unwrap();
                (st, btns)
            };
            let (sn, bn) = setup_btn(&cn);
            let (sl, bl) = setup_btn(&cl);
            assert_same_result(
                &stand_set_buttons(&cn, sn, &[]),
                &call_legacy(&cl, "Stand", "setButtons", sl, &[]),
                "Stand.setButtons",
            );
            for i in 0..3 {
                assert_same_prop(
                    &cn,
                    &cn.get(bn.clone(), &i.to_string()).unwrap(),
                    &cl,
                    &cl.get(bl.clone(), &i.to_string()).unwrap(),
                    "currentFrame",
                    &format!("buttons[{i}]"),
                );
            }
        }

        // Stand.itemOut
        let (cn, cl) = new_pair();
        let (mn, _) = build_stand(&cn);
        let (ml, _) = build_stand(&cl);
        cn.set(cn.get(mn.clone(), "info").unwrap(), "visible", B(true))
            .unwrap();
        cl.set(cl.get(ml.clone(), "info").unwrap(), "visible", B(true))
            .unwrap();
        assert_same_result(
            &stand_item_out(&cn, mn.clone(), &[U]),
            &call_legacy(&cl, "Stand", "itemOut", ml.clone(), &[U]),
            "Stand.itemOut",
        );
        assert_same_prop(
            &cn,
            &cn.get(mn, "info").unwrap(),
            &cl,
            &cl.get(ml, "info").unwrap(),
            "visible",
            "info",
        );

        // Stand.resizeScreen
        for (w, h) in [(1400, 900), (1200, 800), (800, 600), (600, 800)] {
            let (cn, cl) = new_pair();
            let (mn, vn) = build_stand(&cn);
            let (ml, vl) = build_stand(&cl);
            assert_same_result(
                &stand_resize_screen(&cn, mn, &[N(w as f64), N(h as f64)]),
                &call_legacy(
                    &cl,
                    "Stand",
                    "resizeScreen",
                    ml,
                    &[N(w as f64), N(h as f64)],
                ),
                "Stand.resizeScreen",
            );
            assert_eq!(snapshot_props(&cn, &vn), snapshot_props(&cl, &vl));
        }
    }
}
