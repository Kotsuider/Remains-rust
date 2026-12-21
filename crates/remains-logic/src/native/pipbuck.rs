//! Idiomatic, optimized Rust rewrites of PipBuck core methods (`block_20`).

use crate::native::{
    arg, arg_i32, arg_num, as_instance, get_bool, get_num, is_instance, is_nullish, set_prop,
};
use crate::{Flow, Result, Runtime, V, V::*, s};

/// CSS class-to-color mapping applied by `PipPage.setStyle`.
const PIP_STYLES: &[(&str, &str)] = &[
    (".r0", "#00FF99"),
    (".red", "#FF3333"),
    (".yel", "#FFFF33"),
    (".or", "#FF9900"),
    (".pink", "#FC7FED"),
    (".blu", "#00FFFF"),
    (".mass", "#99CCFF"),
    (".dark", "#007E4B"),
    (".light", "#8AFFD0"),
    (".green", "#33FF33"),
    (".purp", "#B466FF"),
];

/// Computed viewport offset and uniform scale for `PipBuck.resizeScreen`.
#[derive(Debug, Clone, Copy, PartialEq)]
struct ScreenLayout {
    x: f64,
    y: f64,
    scale: f64,
}

/// AS3 `Math.round`: rounds half toward `+Infinity`, matching `Runtime::builtin`.
#[inline]
fn as3_round(value: f64) -> f64 {
    (value + 0.5).floor()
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

/// Determine the initial frame (`2.0` active, `1.0` inactive) for a PipBuck tab button.
#[inline]
fn button_frame_for_page(button_index: f64, page: f64) -> f64 {
    if page == button_index { 2.0 } else { 1.0 }
}

/// Return whether button 4 should stay highlighted for sub-pages 6..=9.
#[inline]
fn is_subpage_of_tab4(button_index: f64, page: f64) -> bool {
    button_index == 4.0 && matches!(page, 6.0 | 7.0 | 8.0 | 9.0)
}

/// Compute the PipBuck viewport position and uniform scale for a `(width, height)` screen.
#[inline]
fn compute_screen_layout(width: i32, height: i32, vis_x: f64, vis_y: f64) -> ScreenLayout {
    let w = f64::from(width);
    let h = f64::from(height);
    if width >= 1200 && height >= 800 {
        let (x, y) = if width > 1320 {
            ((w - vis_x) / 2.0 - 60.0, (h - vis_y) / 2.0)
        } else {
            (0.0, 0.0)
        };
        ScreenLayout { x, y, scale: 1.0 }
    } else {
        let sx = w / 1200.0;
        let sy = h / 800.0;
        let scale = if sx < sy { sx } else { sy };
        ScreenLayout {
            x: 0.0,
            y: 0.0,
            scale,
        }
    }
}

/// Format the mass readout HTML shown in a PipBuck right-hand item slot.
fn format_mass_html(current: f64, max: f64) -> String {
    let cls = if current > max { "red" } else { "" };
    let cur_rounded = format_as3_number(as3_round(current));
    let max_rounded = format_as3_number(as3_round(max));
    format!("<span class='mass'><span class = '{cls}'>{cur_rounded}</span> / {max_rounded}</span>")
}

/// Classify a medical/condition level into its PipBuck CSS color class.
#[inline]
fn med_color_class(current: f64, max: f64) -> &'static str {
    if current < max * 0.25 {
        "red"
    } else if current < max * 0.5 {
        "or"
    } else {
        ""
    }
}

/// Wrap text in a PipBuck CSS span tag (note spaces around `=`).
#[inline]
fn wrap_span(class: &str, text: &str) -> String {
    format!("<span class = '{class}'>{text}</span>")
}

/// Replace the first occurrence of `#<index>` with a yellow-highlighted span.
#[inline]
fn replace_var_token(text: &str, index: u8, value: &str) -> String {
    let token = format!("#{index}");
    let replacement = format!("<span class='yel'>{value}</span>");
    text.replacen(&token, &replacement, 1)
}

/// Compute the frame index for a `PipPage` sub-tab button.
#[inline]
fn page_button_frame(is_active: bool, sign: f64) -> f64 {
    if is_active {
        2.0
    } else if sign > 0.0 {
        sign + 2.0
    } else {
        1.0
    }
}

/// Display `me.<text_prop>` inside `me.vishelp.txt.htmlText` and make `vishelp` visible.
fn show_help_text(c: &Runtime, me: V, text_prop: &str) -> Result<V> {
    let vishelp = c.get(me.clone(), "vishelp")?;
    let txt = c.get(vishelp.clone(), "txt")?;
    let content = c.get(me, text_prop)?;
    set_prop(c, &txt, "htmlText", content)?;
    set_prop(c, &vishelp, "visible", B(true))?;
    Ok(U)
}

// @as3 ported fe.inter.PipBuck.setButtons | Highlight the active PipBuck tab button and group pages 6..=9 under tab 4.
pub(crate) fn pipbuck_set_buttons(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let kol_pages = get_num(c, &me, "kolPages")?;
    let mut i = 0.0;
    while i <= kol_pages {
        c.tick()?;
        let vis = c.get(me.clone(), "vis")?;
        let child = c.call(vis, "getChildByName", vec![S(format!("but{i}"))])?;
        let button = as_instance(c, &child, "MovieClip");
        let page_val = c.get(me.clone(), "page")?;
        let page_num = if is_nullish(&page_val) {
            None
        } else {
            Some(c.num(page_val))
        };
        let frame = page_num.map_or(1.0, |p| button_frame_for_page(i, p));
        c.call(button.clone(), "gotoAndStop", vec![N(frame)])?;
        if page_num.is_some_and(|p| is_subpage_of_tab4(i, p)) {
            c.call(button, "gotoAndStop", vec![N(2.0)])?;
        }
        i += 1.0;
    }
    Ok(U)
}

// @as3 ported fe.inter.PipBuck.resizeScreen | Center or scale the PipBuck visual container for the screen size.
pub(crate) fn pipbuck_resize_screen(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let width = arg_i32(c, args, 0, 0);
    let height = arg_i32(c, args, 1, 0);
    let vis = c.get(me.clone(), "vis")?;
    if width >= 1200 && height >= 800 {
        if width > 1320 {
            let vis_x = get_num(c, &me, "visX")?;
            let layout_x = compute_screen_layout(width, height, vis_x, 0.0);
            set_prop(c, &vis, "x", N(layout_x.x))?;
            let vis_y = get_num(c, &me, "visY")?;
            let layout_y = compute_screen_layout(width, height, vis_x, vis_y);
            set_prop(c, &vis, "y", N(layout_y.y))?;
            set_prop(c, &vis, "scaleY", N(layout_y.scale))?;
            set_prop(c, &vis, "scaleX", N(layout_y.scale))?;
        } else {
            let layout = compute_screen_layout(width, height, 0.0, 0.0);
            set_prop(c, &vis, "y", N(layout.y))?;
            set_prop(c, &vis, "x", N(layout.x))?;
            set_prop(c, &vis, "scaleY", N(layout.scale))?;
            set_prop(c, &vis, "scaleX", N(layout.scale))?;
        }
    } else {
        let layout = compute_screen_layout(width, height, 0.0, 0.0);
        set_prop(c, &vis, "y", N(layout.y))?;
        set_prop(c, &vis, "x", N(layout.x))?;
        set_prop(c, &vis, "scaleY", N(layout.scale))?;
        set_prop(c, &vis, "scaleX", N(layout.scale))?;
    }
    Ok(U)
}

// @as3 ported fe.inter.PipBuck.assignKey | Forward hotkey assignment to the inventory page while PipBuck is active.
pub(crate) fn pipbuck_assign_key(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let key = arg_i32(c, args, 0, 0);
    if !get_bool(c, &me, "active")? {
        return Ok(U);
    }
    let current_page = c.get(me, "currentPage")?;
    if is_instance(c, &current_page, "PipPageInv") {
        c.call(current_page, "assignKey", vec![N(f64::from(key))])?;
    }
    Ok(U)
}

// @as3 ported fe.inter.PipBuck.helpShow | Show the PipBuck help tooltip with `helpText`.
pub(crate) fn pipbuck_help_show(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    show_help_text(c, me, "helpText")
}

// @as3 ported fe.inter.PipBuck.helpUnshow | Hide the PipBuck help tooltip.
pub(crate) fn pipbuck_help_unshow(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let vishelp = c.get(me, "vishelp")?;
    set_prop(c, &vishelp, "visible", B(false))?;
    Ok(U)
}

// @as3 ported fe.inter.PipBuck.massShow | Show the PipBuck help tooltip with `massText`.
pub(crate) fn pipbuck_mass_show(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    show_help_text(c, me, "massText")
}

// @as3 ported fe.inter.PipBuck.massUnshow | Hide the PipBuck mass tooltip.
pub(crate) fn pipbuck_mass_unshow(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let vishelp = c.get(me, "vishelp")?;
    set_prop(c, &vishelp, "visible", B(false))?;
    Ok(U)
}

// @as3 ported fe.inter.PipBuck.ritem3 | Update a right-hand PipBuck item slot with rounded current/max mass HTML.
pub(crate) fn pipbuck_ritem3(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let index = arg_i32(c, args, 0, 0);
    let current = arg_num(c, args, 1, f64::NAN);
    let max = arg_num(c, args, 2, f64::NAN);
    let visible = args.get(3).cloned().unwrap_or(B(true));

    let item = c.get(c.get(me, "ritems")?, &index.to_string())?;
    set_prop(c, &item, "visible", visible.clone())?;
    let txt = c.get(item, "txt")?;
    let html = if c.truth(visible) {
        S(format_mass_html(current, max))
    } else {
        s("")
    };
    set_prop(c, &txt, "htmlText", html)?;
    Ok(U)
}

// @as3 ported fe.inter.PipBuck.med | Return the CSS color class for a medical ratio (<25% red, <50% orange).
pub(crate) fn pipbuck_med(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let current = arg_num(c, args, 0, f64::NAN);
    let max = arg_num(c, args, 1, f64::NAN);
    Ok(s(med_color_class(current, max)))
}

// @as3 ported fe.inter.PipBuck.setArmor | Record the equipped armor ID and look up its `hideMane` XML flag.
pub(crate) fn pipbuck_set_armor(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let aid = c.coerce(arg(args, 0), "String");
    set_prop(c, &me, "ArmorId", aid.clone())?;
    let lookup = (|| -> Result<()> {
        let armors = c.get(c.get(c.class("AllData"), "d")?, "armor")?;
        let matched = c.select(armors, |candidate| {
            Ok(c.equal(c.get(candidate, "@id")?, aid.clone()))
        })?;
        let hide = c.get(matched, "@hide")?;
        set_prop(c, &me, "hideMane", hide)?;
        Ok(())
    })();
    match lookup {
        Ok(()) => {}
        Err(Flow::Error(_)) => set_prop(c, &me, "hideMane", N(0.0))?,
        Err(other) => return Err(other),
    }
    Ok(U)
}

// @as3 ported fe.inter.PipPage.setStyle | Build and attach the standard PipBuck CSS StyleSheet to a TextField.
pub(crate) fn pippage_set_style(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let field = arg(args, 0);
    let sheet = c.create("StyleSheet", vec![])?;
    let style = c.create("Object", vec![])?;
    for &(selector, color) in PIP_STYLES {
        set_prop(c, &style, "color", s(color))?;
        c.call(sheet.clone(), "setStyle", vec![s(selector), style.clone()])?;
    }
    set_prop(c, &field, "styleSheet", sheet)?;
    Ok(U)
}

// @as3 ported fe.inter.PipPage.yel | Wrap text in a yellow PipBuck span.
pub(crate) fn pippage_yel(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    Ok(S(wrap_span("yel", &c.text(arg(args, 0)))))
}

// @as3 ported fe.inter.PipPage.red | Wrap text in a red PipBuck span.
pub(crate) fn pippage_red(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    Ok(S(wrap_span("red", &c.text(arg(args, 0)))))
}

// @as3 ported fe.inter.PipPage.pink | Wrap text in a pink PipBuck span.
pub(crate) fn pippage_pink(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    Ok(S(wrap_span("pink", &c.text(arg(args, 0)))))
}

// @as3 ported fe.inter.PipPage.mass | Wrap text in a mass-colored PipBuck span.
pub(crate) fn pippage_mass(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    Ok(S(wrap_span("mass", &c.text(arg(args, 0)))))
}

// @as3 ported fe.inter.PipPage.blue | Wrap text in a blue PipBuck span.
pub(crate) fn pippage_blue(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    Ok(S(wrap_span("blu", &c.text(arg(args, 0)))))
}

// @as3 ported fe.inter.PipPage.addVar | Substitute `#1`..`#5` placeholders with XML `s1`..`s5` attributes in yellow spans.
pub(crate) fn pippage_add_var(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let mut text = c.coerce(arg(args, 0), "String");
    let node = arg(args, 1);
    for i in 1u8..=5 {
        c.tick()?;
        let attr = c.call(node.clone(), "attribute", vec![S(format!("s{i}"))])?;
        if c.truth(c.call(attr.clone(), "length", vec![])?) {
            let value = c.text(attr);
            text = match text {
                S(raw) => S(replace_var_token(&raw, i, &value)),
                other => c.call(
                    other,
                    "replace",
                    vec![
                        S(format!("#{i}")),
                        S(format!("<span class='yel'>{value}</span>")),
                    ],
                )?,
            };
        }
    }
    Ok(c.coerce(text, "String"))
}

// @as3 ported fe.inter.PipPage.setButtons | Update frames for the five sub-page tab buttons using `page2` and `signs`.
pub(crate) fn pippage_set_buttons(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    for i in 1..=5 {
        c.tick()?;
        let vis = c.get(me.clone(), "vis")?;
        let child = c.call(vis, "getChildByName", vec![S(format!("but{i}"))])?;
        let button = as_instance(c, &child, "MovieClip");
        let page2 = c.get(me.clone(), "page2")?;
        let is_active = !is_nullish(&page2) && c.num(page2) == f64::from(i);
        let frame = if is_active {
            N(page_button_frame(true, 0.0))
        } else {
            let signs = c.get(me.clone(), "signs")?;
            let sign_val = c.get(signs, &i.to_string())?;
            match sign_val {
                N(sign) => N(page_button_frame(false, sign)),
                other => {
                    if c.truth(c.bin(">", other.clone(), N(0.0))) {
                        c.bin("+", other, N(2.0))
                    } else {
                        N(1.0)
                    }
                }
            }
        };
        c.call(button, "gotoAndStop", vec![frame])?;
    }
    Ok(U)
}

// @as3 ported fe.inter.PipPage.setSubPages | No-op base hook for PipPage subclasses.
pub(crate) fn pippage_set_sub_pages(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(U)
}

// @as3 ported fe.inter.PipPage.setSigns | Reset the six sub-page notification flags to zero.
pub(crate) fn pippage_set_signs(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    set_prop(c, &me, "signs", c.array(vec![N(0.0); 6]))?;
    Ok(U)
}

// @as3 ported fe.inter.PipPage.setStatItem | No-op base hook for PipPage subclasses.
pub(crate) fn pippage_set_stat_item(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(U)
}

// @as3 ported fe.inter.PipPage.statInfo | No-op base hook for PipPage subclasses.
pub(crate) fn pippage_stat_info(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(U)
}

// @as3 ported fe.inter.PipPage.itemClick | No-op base hook for PipPage subclasses.
pub(crate) fn pippage_item_click(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(U)
}

// @as3 ported fe.inter.PipPage.itemRightClick | No-op base hook for PipPage subclasses.
pub(crate) fn pippage_item_right_click(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(U)
}

// @as3 ported fe.inter.PipPage.checkQuest | Verify quest XML prerequisites for land access, trigger state, and skill level.
pub(crate) fn pippage_check_quest(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let quest = arg(args, 0);

    let land_attr = c.get(quest.clone(), "@land")?;
    if c.truth(c.call(land_attr.clone(), "length", vec![])?) {
        let world = c.get(c.class("World"), "w")?;
        let lands = c.get(c.get(world.clone(), "game")?, "lands")?;
        let land = c.get(lands, &c.text(land_attr))?;
        if is_nullish(&land) {
            return Ok(B(false));
        }
        if !get_bool(c, &land, "access")? && !get_bool(c, &land, "visited")? {
            let level = c.get(c.get(world, "pers")?, "level")?;
            let dif = c.get(land, "dif")?;
            if c.truth(c.bin("<", level, dif)) {
                return Ok(B(false));
            }
        }
    }

    let trigger_attr = c.get(quest.clone(), "@trigger")?;
    if c.truth(c.call(trigger_attr.clone(), "length", vec![])?) {
        let world = c.get(c.class("World"), "w")?;
        let triggers = c.get(c.get(world, "game")?, "triggers")?;
        let value = c.get(triggers, &c.text(trigger_attr))?;
        if !c.equal(value, N(1.0)) {
            return Ok(B(false));
        }
    }

    let skill_attr = c.get(quest.clone(), "@skill")?;
    if c.truth(c.call(skill_attr.clone(), "length", vec![])?) {
        let skilln_attr = c.get(quest, "@skilln")?;
        if c.truth(c.call(skilln_attr.clone(), "length", vec![])?) {
            let world = c.get(c.class("World"), "w")?;
            let skills = c.get(c.get(world, "pers")?, "skills")?;
            let skill_val = c.get(skills, &c.text(skill_attr))?;
            if c.truth(c.bin("<", skill_val, skilln_attr)) {
                return Ok(B(false));
            }
        }
    }

    Ok(B(true))
}

// @as3 ported fe.inter.PipPage.selCat | Highlight the selected category button and resolve `curTip` from `tips[page2][n]`.
pub(crate) fn pippage_sel_cat(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let index = arg_i32(c, args, 0, 0);
    let kol_cats = get_num(c, &me, "kolCats")?;
    let cats = c.get(c.get(me.clone(), "vis")?, "cats")?;
    let mut i = 0.0;
    while i <= kol_cats {
        c.tick()?;
        let fon = c.get(c.get(cats.clone(), &format!("cat{i}"))?, "fon")?;
        c.call(fon, "gotoAndStop", vec![N(1.0)])?;
        i += 1.0;
    }
    let selected_fon = c.get(c.get(cats, &format!("cat{index}"))?, "fon")?;
    c.call(selected_fon, "gotoAndStop", vec![N(2.0)])?;

    let lookup = (|| -> Result<()> {
        let tips = c.get(me.clone(), "tips")?;
        let page2 = c.get(me.clone(), "page2")?;
        let page_tips = c.get(tips, &c.text(page2))?;
        let tip = c.get(page_tips, &index.to_string())?;
        set_prop(c, &me, "curTip", tip)?;
        Ok(())
    })();
    match lookup {
        Ok(()) => {}
        Err(Flow::Error(_)) => set_prop(c, &me, "curTip", s(""))?,
        Err(other) => return Err(other),
    }

    if is_nullish(&c.get(me.clone(), "curTip")?) {
        set_prop(c, &me, "curTip", s(""))?;
    }
    Ok(U)
}

// @as3 ported fe.inter.PipPage.checkCat | Check whether a category matches `curTip` (wildcard empty/null, string, or array).
pub(crate) fn pippage_check_cat(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let target = c.coerce(arg(args, 0), "String");
    let cur_tip = c.get(me, "curTip")?;
    if c.equal(cur_tip.clone(), s(""))
        || is_nullish(&cur_tip)
        || c.equal(cur_tip.clone(), target.clone())
    {
        return Ok(B(true));
    }
    if is_instance(c, &cur_tip, "Array") {
        for item in c.items(cur_tip, true)? {
            if c.equal(item, target.clone()) {
                return Ok(B(true));
            }
        }
    }
    Ok(B(false))
}

// @as3 ported fe.inter.PipPage.scroll | No-op base hook for PipPage subclasses.
pub(crate) fn pippage_scroll(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(U)
}

// @as3 ported fe.inter.PipPage.step | No-op base hook for PipPage subclasses.
pub(crate) fn pippage_step(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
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
        let extra = if name == "setStyle" && args.len() >= 2 {
            let color = c.get(args[1].clone(), "color").unwrap_or(U);
            format!(", color={color:?}")
        } else {
            String::new()
        };
        HOST_LOG.with(|log| {
            log.borrow_mut()
                .push(format!("{}.{name}({args:?}{extra})", c.class_name(obj)));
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

    fn make_mc_with_buttons(c: &Runtime, names: &[&str]) -> (V, Vec<V>) {
        let vis = c.instance("MovieClip");
        let mut buttons = Vec::with_capacity(names.len());
        for &name in names {
            let btn = c.instance("MovieClip");
            c.set(btn.clone(), "name", s(name)).unwrap();
            c.set(btn.clone(), "currentFrame", N(0.0)).unwrap();
            c.call(vis.clone(), "addChild", vec![btn.clone()]).unwrap();
            buttons.push(btn);
        }
        (vis, buttons)
    }

    #[test]
    fn pure_helpers_edge_cases() {
        assert_eq!(as3_round(0.5), 1.0);
        assert_eq!(as3_round(-0.5), 0.0);
        assert_eq!(as3_round(2.4), 2.0);
        assert!(as3_round(f64::NAN).is_nan());

        assert_eq!(format_as3_number(0.0), "0");
        assert_eq!(format_as3_number(-0.0), "0");
        assert_eq!(format_as3_number(f64::INFINITY), "Infinity");
        assert_eq!(format_as3_number(f64::NEG_INFINITY), "-Infinity");
        assert_eq!(format_as3_number(42.0), "42");

        assert_eq!(button_frame_for_page(3.0, 3.0), 2.0);
        assert_eq!(button_frame_for_page(3.0, 2.0), 1.0);
        assert_eq!(button_frame_for_page(3.0, f64::NAN), 1.0);

        assert!(!is_subpage_of_tab4(3.0, 6.0));
        assert!(!is_subpage_of_tab4(4.0, 4.0));
        assert!(!is_subpage_of_tab4(4.0, 5.0));
        assert!(is_subpage_of_tab4(4.0, 6.0));
        assert!(is_subpage_of_tab4(4.0, 9.0));
        assert!(!is_subpage_of_tab4(4.0, 10.0));
        assert!(!is_subpage_of_tab4(4.0, f64::NAN));

        assert_eq!(
            compute_screen_layout(1200, 800, 1000.0, 700.0),
            ScreenLayout {
                x: 0.0,
                y: 0.0,
                scale: 1.0
            }
        );
        assert_eq!(
            compute_screen_layout(1320, 900, 1000.0, 700.0),
            ScreenLayout {
                x: 0.0,
                y: 0.0,
                scale: 1.0
            }
        );
        assert_eq!(
            compute_screen_layout(1520, 900, 1000.0, 700.0),
            ScreenLayout {
                x: 200.0,
                y: 100.0,
                scale: 1.0
            }
        );
        assert_eq!(
            compute_screen_layout(600, 600, 1000.0, 700.0),
            ScreenLayout {
                x: 0.0,
                y: 0.0,
                scale: 0.5
            }
        );
        assert_eq!(
            compute_screen_layout(1200, 400, 1000.0, 700.0),
            ScreenLayout {
                x: 0.0,
                y: 0.0,
                scale: 0.5
            }
        );

        assert_eq!(
            format_mass_html(10.4, 20.0),
            "<span class='mass'><span class = ''>10</span> / 20</span>"
        );
        assert_eq!(
            format_mass_html(20.5, 20.0),
            "<span class='mass'><span class = 'red'>21</span> / 20</span>"
        );
        assert_eq!(
            format_mass_html(f64::NAN, 10.0),
            "<span class='mass'><span class = ''>NaN</span> / 10</span>"
        );

        assert_eq!(med_color_class(24.0, 100.0), "red");
        assert_eq!(med_color_class(25.0, 100.0), "or");
        assert_eq!(med_color_class(49.9, 100.0), "or");
        assert_eq!(med_color_class(50.0, 100.0), "");
        assert_eq!(med_color_class(f64::NAN, 100.0), "");

        assert_eq!(wrap_span("yel", "hi"), "<span class = 'yel'>hi</span>");
        assert_eq!(
            replace_var_token("#1 and #1", 1, "5"),
            "<span class='yel'>5</span> and #1"
        );
        assert_eq!(page_button_frame(true, 3.0), 2.0);
        assert_eq!(page_button_frame(false, 2.0), 4.0);
        assert_eq!(page_button_frame(false, 0.0), 1.0);
        assert_eq!(page_button_frame(false, -1.0), 1.0);
    }

    #[test]
    fn pipbuck_set_buttons_parity() {
        let names = ["but0", "but1", "but2", "but3", "but4", "but5"];
        let pages: &[(&str, V, V)] = &[
            ("page 2", N(5.0), N(2.0)),
            ("subpage 6 highlights but4", N(5.0), N(6.0)),
            ("subpage 9 highlights but4", N(5.0), N(9.0)),
            ("page 4 direct", N(5.0), N(4.0)),
            ("null page does not match 0", N(5.0), Null),
            ("undefined page", N(5.0), U),
            ("string page", N(5.0), s("3")),
            ("empty string matches 0", N(5.0), s("")),
            ("negative kolPages", N(-1.0), N(0.0)),
            ("nan kolPages", N(f64::NAN), N(0.0)),
        ];
        for (label, kol, page) in pages {
            let (c_n, c_l) = new_pair();
            let build = |c: &Runtime| {
                let me = c.instance("PipBuck");
                let (vis, btns) = make_mc_with_buttons(c, &names);
                c.set(me.clone(), "vis", vis).unwrap();
                c.set(me.clone(), "kolPages", kol.clone()).unwrap();
                c.set(me.clone(), "page", page.clone()).unwrap();
                (me, btns)
            };
            let (me_n, btns_n) = build(&c_n);
            let (me_l, btns_l) = build(&c_l);
            let got = pipbuck_set_buttons(&c_n, me_n, &[]);
            let exp = call_legacy(&c_l, "PipBuck", "setButtons", me_l, &[]);
            assert_same_result(&got, &exp, label);
            for (bn, bl) in btns_n.iter().zip(btns_l.iter()) {
                assert_eq!(
                    snapshot_props(&c_n, bn),
                    snapshot_props(&c_l, bl),
                    "{label}"
                );
            }
        }
    }

    #[test]
    fn pipbuck_resize_screen_parity() {
        let cases: &[(&str, Vec<V>)] = &[
            ("exact min", vec![N(1200.0), N(800.0)]),
            ("exact center threshold", vec![N(1320.0), N(900.0)]),
            ("wide centered", vec![N(1600.0), N(1000.0)]),
            ("width limited", vec![N(600.0), N(600.0)]),
            ("height limited", vec![N(1200.0), N(400.0)]),
            ("small both", vec![N(300.0), N(200.0)]),
            ("trunc float args", vec![N(1321.9), N(800.9)]),
            ("missing args", vec![]),
        ];
        for (label, args) in cases {
            let (c_n, c_l) = new_pair();
            let build = |c: &Runtime| {
                let me = c.instance("PipBuck");
                let vis = c.instance("MovieClip");
                c.set(me.clone(), "vis", vis.clone()).unwrap();
                c.set(me.clone(), "visX", N(1000.0)).unwrap();
                c.set(me.clone(), "visY", N(700.0)).unwrap();
                (me, vis)
            };
            let (me_n, vis_n) = build(&c_n);
            let (me_l, vis_l) = build(&c_l);
            let got = pipbuck_resize_screen(&c_n, me_n, args);
            let exp = call_legacy(&c_l, "PipBuck", "resizeScreen", me_l, args);
            assert_same_result(&got, &exp, label);
            assert_eq!(
                snapshot_props(&c_n, &vis_n),
                snapshot_props(&c_l, &vis_l),
                "{label}"
            );
        }
    }

    #[test]
    fn pipbuck_assign_key_parity() {
        let cases: &[(&str, bool, &str, Vec<V>)] = &[
            ("inactive", false, "PipPageInv", vec![N(49.0)]),
            ("active inv page", true, "PipPageInv", vec![N(50.7)]),
            ("active non-inv page", true, "PipPage", vec![N(51.0)]),
            ("active missing key", true, "PipPageInv", vec![]),
        ];
        for (label, active, page_class, args) in cases {
            let (c_n, c_l) = new_recording_pair();
            let build = |c: &Runtime| {
                let me = c.instance("PipBuck");
                let page = c.instance(page_class);
                c.set(me.clone(), "active", B(*active)).unwrap();
                c.set(me.clone(), "currentPage", page).unwrap();
                me
            };
            let me_n = build(&c_n);
            let me_l = build(&c_l);
            take_host_log();
            let got = pipbuck_assign_key(&c_n, me_n, args);
            let log_n = take_host_log();
            let exp = call_legacy(&c_l, "PipBuck", "assignKey", me_l, args);
            let log_l = take_host_log();
            assert_same_result(&got, &exp, label);
            assert_eq!(log_n, log_l, "{label}: host calls mismatch");
        }
    }

    #[test]
    fn pipbuck_tooltips_parity() {
        for (label, method, text_prop, show) in [
            ("helpShow", "helpShow", "helpText", true),
            ("helpUnshow", "helpUnshow", "helpText", false),
            ("massShow", "massShow", "massText", true),
            ("massUnshow", "massUnshow", "massText", false),
        ] {
            let (c_n, c_l) = new_pair();
            let build = |c: &Runtime| {
                let me = c.instance("PipBuck");
                let txt = c.object(&[("htmlText", s("old"))]);
                let vishelp = c.object(&[("txt", txt.clone()), ("visible", B(!show))]);
                c.set(me.clone(), "vishelp", vishelp.clone()).unwrap();
                c.set(me.clone(), text_prop, s("<b>info</b>")).unwrap();
                (me, vishelp, txt)
            };
            let (me_n, vh_n, txt_n) = build(&c_n);
            let (me_l, vh_l, txt_l) = build(&c_l);
            let got = match method {
                "helpShow" => pipbuck_help_show(&c_n, me_n, &[Null]),
                "helpUnshow" => pipbuck_help_unshow(&c_n, me_n, &[Null]),
                "massShow" => pipbuck_mass_show(&c_n, me_n, &[Null]),
                _ => pipbuck_mass_unshow(&c_n, me_n, &[Null]),
            };
            let exp = call_legacy(&c_l, "PipBuck", method, me_l, &[Null]);
            assert_same_result(&got, &exp, label);
            assert_same_prop(&c_n, &vh_n, &c_l, &vh_l, "visible", label);
            assert_same_prop(&c_n, &txt_n, &c_l, &txt_l, "htmlText", label);
        }
    }

    #[test]
    fn pipbuck_ritem3_parity() {
        let cases: &[(&str, Vec<V>)] = &[
            ("default visible normal", vec![N(0.0), N(12.4), N(20.0)]),
            ("overweight red", vec![N(0.0), N(20.6), N(20.0), B(true)]),
            (
                "hidden clears text",
                vec![N(0.0), N(5.0), N(10.0), B(false)],
            ),
            (
                "truthy numeric visible",
                vec![N(0.0), N(1.5), N(2.5), N(1.0)],
            ),
            ("equal not red", vec![N(0.0), N(10.0), N(10.0), B(true)]),
            ("nan values", vec![N(0.0), N(f64::NAN), N(10.0), B(true)]),
            (
                "negative half round",
                vec![N(0.0), N(-0.5), N(10.0), B(true)],
            ),
        ];
        for (label, args) in cases {
            let (c_n, c_l) = new_pair();
            let build = |c: &Runtime| {
                let me = c.instance("PipBuck");
                let txt = c.object(&[("htmlText", s("prev"))]);
                let slot = c.object(&[("txt", txt.clone()), ("visible", B(false))]);
                let ritems = c.array(vec![slot.clone()]);
                c.set(me.clone(), "ritems", ritems).unwrap();
                (me, slot, txt)
            };
            let (me_n, slot_n, txt_n) = build(&c_n);
            let (me_l, slot_l, txt_l) = build(&c_l);
            let got = pipbuck_ritem3(&c_n, me_n, args);
            let exp = call_legacy(&c_l, "PipBuck", "ritem3", me_l, args);
            assert_same_result(&got, &exp, label);
            assert_same_prop(&c_n, &slot_n, &c_l, &slot_l, "visible", label);
            assert_same_prop(&c_n, &txt_n, &c_l, &txt_l, "htmlText", label);
        }
    }

    #[test]
    fn pipbuck_med_parity() {
        let cases: &[(&str, Vec<V>)] = &[
            ("critical red", vec![N(10.0), N(100.0)]),
            ("boundary 25% is or", vec![N(25.0), N(100.0)]),
            ("orange mid", vec![N(49.0), N(100.0)]),
            ("boundary 50% is empty", vec![N(50.0), N(100.0)]),
            ("full", vec![N(100.0), N(100.0)]),
            ("zero max", vec![N(0.0), N(0.0)]),
            ("missing args", vec![]),
            ("string numbers", vec![s("20"), s("100")]),
        ];
        for (label, args) in cases {
            let (c_n, c_l) = new_pair();
            let got = pipbuck_med(&c_n, c_n.instance("PipBuck"), args);
            let exp = call_legacy(&c_l, "PipBuck", "med", c_l.instance("PipBuck"), args);
            assert_same_result(&got, &exp, label);
        }
    }

    #[test]
    fn pipbuck_set_armor_parity() {
        let cases: &[(&str, bool, V)] = &[
            ("matching armor hide=1", true, s("a1")),
            ("matching armor hide=0", true, s("a2")),
            ("no matching armor", true, s("missing")),
            ("null armor id", true, Null),
            ("missing AllData.d catches error", false, s("a1")),
        ];
        for (label, with_data, aid) in cases {
            let (c_n, c_l) = new_pair();
            let build = |c: &Runtime| {
                let me = c.instance("PipBuck");
                if *with_data {
                    let xml = c
                        .xml("<d><armor id='a1' hide='1'/><armor id='a2' hide='0'/></d>")
                        .unwrap();
                    c.set(c.class("AllData"), "d", xml).unwrap();
                } else {
                    c.set(c.class("AllData"), "d", Null).unwrap();
                }
                me
            };
            let me_n = build(&c_n);
            let me_l = build(&c_l);
            let got = pipbuck_set_armor(&c_n, me_n.clone(), std::slice::from_ref(aid));
            let exp = call_legacy(
                &c_l,
                "PipBuck",
                "setArmor",
                me_l.clone(),
                std::slice::from_ref(aid),
            );
            assert_same_result(&got, &exp, label);
            assert_same_prop(&c_n, &me_n, &c_l, &me_l, "ArmorId", label);
            assert_same_prop(&c_n, &me_n, &c_l, &me_l, "hideMane", label);
        }
    }

    #[test]
    fn pippage_set_style_parity() {
        let (c_n, c_l) = new_recording_pair();
        let tf_n = c_n.instance("TextField");
        let tf_l = c_l.instance("TextField");
        take_host_log();
        let got = pippage_set_style(&c_n, c_n.class("PipPage"), std::slice::from_ref(&tf_n));
        let log_n = take_host_log();
        let exp = call_legacy(
            &c_l,
            "PipPage",
            "setStyle",
            c_l.class("PipPage"),
            std::slice::from_ref(&tf_l),
        );
        let log_l = take_host_log();
        assert_same_result(&got, &exp, "setStyle");
        assert_eq!(log_n, log_l);
        let sheet_n = c_n.get(tf_n.clone(), "styleSheet").unwrap();
        let sheet_l = c_l.get(tf_l.clone(), "styleSheet").unwrap();
        for &(selector, color) in PIP_STYLES {
            let entry_n = c_n.get(sheet_n.clone(), selector).unwrap();
            let entry_l = c_l.get(sheet_l.clone(), selector).unwrap();
            assert_eq!(c_n.get(entry_n.clone(), "color").unwrap(), s(color));
            assert_same_prop(&c_n, &entry_n, &c_l, &entry_l, "color", selector);
        }

        // Null target TextField fails identically after constructing StyleSheet.
        let (c_n, c_l) = new_recording_pair();
        let got = pippage_set_style(&c_n, c_n.class("PipPage"), &[Null]);
        let exp = call_legacy(&c_l, "PipPage", "setStyle", c_l.class("PipPage"), &[Null]);
        assert_same_result(&got, &exp, "setStyle null target");
    }

    #[test]
    fn pippage_span_helpers_parity() {
        let inputs: &[V] = &[s("hello"), N(42.5), B(true), Null, U, s("")];
        for (method, func) in [
            ("yel", pippage_yel as crate::Method),
            ("red", pippage_red as crate::Method),
            ("pink", pippage_pink as crate::Method),
            ("mass", pippage_mass as crate::Method),
            ("blue", pippage_blue as crate::Method),
        ] {
            for input in inputs {
                let (c_n, c_l) = new_pair();
                let got = func(&c_n, c_n.class("PipPage"), std::slice::from_ref(input));
                let exp = call_legacy(
                    &c_l,
                    "PipPage",
                    method,
                    c_l.class("PipPage"),
                    std::slice::from_ref(input),
                );
                assert_same_result(&got, &exp, method);
            }
        }
    }

    #[test]
    fn pippage_add_var_parity() {
        let cases: &[(&str, V, &str)] = &[
            (
                "all present and repeated token",
                s("a=#1 b=#2 c=#3 d=#4 e=#5 repeat=#1"),
                "<r s1='10' s2='two' s3='' s5='X'/>",
            ),
            ("no attrs", s("#1 #2 #3 #4 #5"), "<r/>"),
            ("null template with attrs errors", Null, "<r s1='1'/>"),
            ("null template without attrs returns null", Null, "<r/>"),
            ("undefined template without attrs", U, "<r/>"),
        ];
        for (label, text, xml_str) in cases {
            let (c_n, c_l) = new_pair();
            let n_xml = c_n.xml(xml_str).unwrap();
            let l_xml = c_l.xml(xml_str).unwrap();
            let got = pippage_add_var(&c_n, c_n.class("PipPage"), &[text.clone(), n_xml]);
            let exp = call_legacy(
                &c_l,
                "PipPage",
                "addVar",
                c_l.class("PipPage"),
                &[text.clone(), l_xml],
            );
            assert_same_result(&got, &exp, label);
        }

        // Null XML receiver errors identically.
        let (c_n, c_l) = new_pair();
        let got = pippage_add_var(&c_n, c_n.class("PipPage"), &[s("#1"), Null]);
        let exp = call_legacy(
            &c_l,
            "PipPage",
            "addVar",
            c_l.class("PipPage"),
            &[s("#1"), Null],
        );
        assert_same_result(&got, &exp, "null xml");
    }

    #[test]
    fn pippage_set_buttons_parity() {
        let names = ["but1", "but2", "but3", "but4", "but5"];
        let cases: &[(&str, V, Vec<V>)] = &[
            (
                "mixed signs",
                N(2.0),
                vec![N(0.0), N(1.0), N(0.0), N(2.0), N(0.0), N(3.0)],
            ),
            (
                "string sign preserves concat quirk",
                N(1.0),
                vec![N(0.0), N(0.0), s("2"), N(0.0), N(0.0), N(0.0)],
            ),
            (
                "null page2",
                Null,
                vec![N(0.0), N(0.0), N(0.0), N(1.0), N(0.0), N(0.0)],
            ),
        ];
        for (label, page2, signs_vec) in cases {
            let (c_n, c_l) = new_pair();
            let build = |c: &Runtime| {
                let me = c.instance("PipPage");
                let (vis, btns) = make_mc_with_buttons(c, &names);
                c.set(me.clone(), "vis", vis).unwrap();
                c.set(me.clone(), "page2", page2.clone()).unwrap();
                c.set(me.clone(), "signs", c.array(signs_vec.clone()))
                    .unwrap();
                (me, btns)
            };
            let (me_n, btns_n) = build(&c_n);
            let (me_l, btns_l) = build(&c_l);
            let got = pippage_set_buttons(&c_n, me_n, &[]);
            let exp = call_legacy(&c_l, "PipPage", "setButtons", me_l, &[]);
            assert_same_result(&got, &exp, label);
            for (bn, bl) in btns_n.iter().zip(btns_l.iter()) {
                assert_eq!(
                    snapshot_props(&c_n, bn),
                    snapshot_props(&c_l, bl),
                    "{label}"
                );
            }
        }
    }

    #[test]
    fn pippage_set_signs_and_noops_parity() {
        let (c_n, c_l) = new_pair();
        let me_n = c_n.instance("PipPage");
        let me_l = c_l.instance("PipPage");
        let got = pippage_set_signs(&c_n, me_n.clone(), &[]);
        let exp = call_legacy(&c_l, "PipPage", "setSigns", me_l.clone(), &[]);
        assert_same_result(&got, &exp, "setSigns");
        let signs_n = c_n.get(me_n, "signs").unwrap();
        let signs_l = c_l.get(me_l, "signs").unwrap();
        assert_eq!(
            snapshot_props(&c_n, &signs_n),
            snapshot_props(&c_l, &signs_l)
        );

        let noops: &[(&str, crate::Method, Vec<V>)] = &[
            ("setSubPages", pippage_set_sub_pages, vec![]),
            ("setStatItem", pippage_set_stat_item, vec![Null, Null]),
            ("statInfo", pippage_stat_info, vec![Null]),
            ("itemClick", pippage_item_click, vec![Null]),
            ("itemRightClick", pippage_item_right_click, vec![Null]),
            ("scroll", pippage_scroll, vec![N(3.0)]),
            ("step", pippage_step, vec![]),
        ];
        for (method, func, args) in noops {
            let (c_n, c_l) = new_pair();
            let got = func(&c_n, c_n.instance("PipPage"), args);
            let exp = call_legacy(&c_l, "PipPage", method, c_l.instance("PipPage"), args);
            assert_same_result(&got, &exp, method);
        }
    }

    #[test]
    fn pippage_check_quest_parity() {
        let cases: &[(&str, &str)] = &[
            ("no requirements", "<q/>"),
            ("accessible land ok", "<q land='open'/>"),
            ("visited low-level ok", "<q land='seen'/>"),
            ("locked land high level ok", "<q land='hard' />"),
            ("locked land too hard", "<q land='veryhard'/>"),
            ("missing land fails", "<q land='nope'/>"),
            ("trigger == 1 ok", "<q trigger='done'/>"),
            ("trigger != 1 fails", "<q trigger='todo'/>"),
            ("skill met ok", "<q skill='lock' skilln='25'/>"),
            ("skill too low fails", "<q skill='lock' skilln='30'/>"),
            ("skill without skilln ok", "<q skill='lock'/>"),
            (
                "all conditions met",
                "<q land='open' trigger='done' skill='lock' skilln='20'/>",
            ),
            (
                "land ok but trigger fails",
                "<q land='open' trigger='todo' skill='lock' skilln='1'/>",
            ),
        ];
        for (label, xml_str) in cases {
            let (c_n, c_l) = new_pair();
            let build = |c: &Runtime| {
                let lands = c.object(&[
                    (
                        "open",
                        c.object(&[("access", B(true)), ("visited", B(false)), ("dif", N(99.0))]),
                    ),
                    (
                        "seen",
                        c.object(&[("access", B(false)), ("visited", B(true)), ("dif", N(99.0))]),
                    ),
                    (
                        "hard",
                        c.object(&[("access", B(false)), ("visited", B(false)), ("dif", N(5.0))]),
                    ),
                    (
                        "veryhard",
                        c.object(&[("access", B(false)), ("visited", B(false)), ("dif", N(6.0))]),
                    ),
                    ("nope", Null),
                ]);
                let triggers = c.object(&[("done", N(1.0)), ("todo", N(0.0))]);
                let skills = c.object(&[("lock", N(25.0))]);
                let game = c.object(&[("lands", lands), ("triggers", triggers)]);
                let pers = c.object(&[("level", N(5.0)), ("skills", skills)]);
                let w = c.object(&[("game", game), ("pers", pers)]);
                c.set(c.class("World"), "w", w).unwrap();
                c.xml(xml_str).unwrap()
            };
            let q_n = build(&c_n);
            let q_l = build(&c_l);
            let got = pippage_check_quest(&c_n, c_n.instance("PipPage"), &[q_n]);
            let exp = call_legacy(
                &c_l,
                "PipPage",
                "checkQuest",
                c_l.instance("PipPage"),
                &[q_l],
            );
            assert_same_result(&got, &exp, label);
        }
    }

    #[test]
    fn pippage_sel_cat_parity() {
        let cases: &[(&str, V, bool, Vec<V>)] = &[
            ("valid tip", N(1.0), true, vec![N(1.0)]),
            ("null tip normalized to empty", N(1.0), true, vec![N(2.0)]),
            (
                "missing tip table catches error",
                N(1.0),
                false,
                vec![N(0.0)],
            ),
            ("default arg 0", N(1.0), true, vec![]),
            ("negative kolCats", N(-1.0), true, vec![N(0.0)]),
        ];
        for (label, kol_cats, with_tips, args) in cases {
            let (c_n, c_l) = new_pair();
            let build = |c: &Runtime| {
                let me = c.instance("PipPage");
                let fon0 = c.instance("MovieClip");
                let fon1 = c.instance("MovieClip");
                let fon2 = c.instance("MovieClip");
                let cats = c.object(&[
                    ("cat0", c.object(&[("fon", fon0.clone())])),
                    ("cat1", c.object(&[("fon", fon1.clone())])),
                    ("cat2", c.object(&[("fon", fon2.clone())])),
                ]);
                let vis = c.object(&[("cats", cats)]);
                c.set(me.clone(), "vis", vis).unwrap();
                c.set(me.clone(), "kolCats", kol_cats.clone()).unwrap();
                c.set(me.clone(), "page2", N(1.0)).unwrap();
                if *with_tips {
                    let page_tips = c.array(vec![s("all"), s("weapon"), Null]);
                    let tips = c.array(vec![c.array(vec![]), page_tips]);
                    c.set(me.clone(), "tips", tips).unwrap();
                } else {
                    c.set(me.clone(), "tips", Null).unwrap();
                }
                (me, vec![fon0, fon1, fon2])
            };
            let (me_n, fons_n) = build(&c_n);
            let (me_l, fons_l) = build(&c_l);
            let got = pippage_sel_cat(&c_n, me_n.clone(), args);
            let exp = call_legacy(&c_l, "PipPage", "selCat", me_l.clone(), args);
            assert_same_result(&got, &exp, label);
            assert_same_prop(&c_n, &me_n, &c_l, &me_l, "curTip", label);
            for (fn_, fl_) in fons_n.iter().zip(fons_l.iter()) {
                assert_eq!(
                    snapshot_props(&c_n, fn_),
                    snapshot_props(&c_l, fl_),
                    "{label}"
                );
            }
        }
    }

    #[test]
    fn pippage_check_cat_parity() {
        let cases: &[(&str, bool, V, V)] = &[
            ("empty wildcard", false, s(""), s("gun")),
            ("null wildcard", false, Null, s("gun")),
            ("undefined wildcard", false, U, s("gun")),
            ("numeric 0 equals empty string", false, N(0.0), s("gun")),
            ("exact string match", false, s("gun"), s("gun")),
            ("string mismatch", false, s("armor"), s("gun")),
            ("array hit", true, s("med"), s("med")),
            ("array miss", true, s("med"), s("gun")),
            ("null target coerced", false, s("gun"), Null),
        ];
        for (label, is_arr, tip, target) in cases {
            let (c_n, c_l) = new_pair();
            let build = |c: &Runtime| {
                let me = c.instance("PipPage");
                let cur_tip = if *is_arr {
                    c.array(vec![s("food"), tip.clone(), s("misc")])
                } else {
                    tip.clone()
                };
                c.set(me.clone(), "curTip", cur_tip).unwrap();
                me
            };
            let me_n = build(&c_n);
            let me_l = build(&c_l);
            let got = pippage_check_cat(&c_n, me_n, std::slice::from_ref(target));
            let exp = call_legacy(
                &c_l,
                "PipPage",
                "checkCat",
                me_l,
                std::slice::from_ref(target),
            );
            assert_same_result(&got, &exp, label);
        }
    }
}
