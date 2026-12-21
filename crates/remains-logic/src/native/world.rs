//! Idiomatic, optimized Rust rewrites of `MainMenu` and `World` methods (`block_22`).

use crate::native::{
    arg, arg_bool, arg_i32, arg_num, as_instance, get_bool, get_num, is_instance, is_nullish,
    set_prop,
};
use crate::{Result, Runtime, V, V::*, s};

/// Maximum absolute camera quake offset on either axis.
const QUAKE_LIMIT: f64 = 20.0;

/// Number of difficulty buttons reset and checked by `MainMenu.updNewMode`.
const DIFFICULTY_COUNT: usize = 5;

/// Main menu children updated by `MainMenu.showButtons` in exact chained-assignment order.
const MENU_VISIBILITY_KEYS: &[&str] = &[
    "butAbout",
    "butOpt",
    "butContGame",
    "butLoadGame",
    "butNewGame",
    "lang",
];

/// Clamp a camera quake coordinate into `[-20.0, 20.0]`, preserving `NaN` and `-0.0`.
#[inline]
fn clamp_quake(value: f64) -> f64 {
    value.clamp(-QUAKE_LIMIT, QUAKE_LIMIT)
}

/// Map `newGameDif` to its active button index (`0..=4`), rejecting fractions and `NaN`.
#[inline]
fn difficulty_slot(selected: f64) -> Option<usize> {
    (0..DIFFICULTY_COUNT).find(|&idx| selected == idx as f64)
}

/// Compute the vertical offset of a language selection button from its zero-based slot index.
#[inline]
fn lang_button_y(index: f64) -> f64 {
    -index * 40.0
}

/// Compute the non-combat exit restriction code from the elapsed location time.
#[inline]
fn exit_status_from_loc_time(loc_t: f64) -> f64 {
    if loc_t > 120.0 { 1.0 } else { 0.0 }
}

/// Format an appended `MainMenu.log` entry with its trailing `"; "` delimiter.
#[inline]
fn format_log_line(existing: &str, entry: &str) -> String {
    format!("{existing}{entry}; ")
}

#[inline]
fn add_listener(c: &Runtime, target: &V, event: &V, handler: &V) -> Result<()> {
    c.call(
        target.clone(),
        "addEventListener",
        vec![event.clone(), handler.clone()],
    )?;
    Ok(())
}

#[inline]
fn remove_listener(c: &Runtime, target: &V, event: &V, handler: &V) -> Result<()> {
    c.call(
        target.clone(),
        "removeEventListener",
        vec![event.clone(), handler.clone()],
    )?;
    Ok(())
}

#[inline]
fn has_listener(c: &Runtime, target: &V, event: &V) -> Result<bool> {
    Ok(c.truth(c.call(target.clone(), "hasEventListener", vec![event.clone()])?))
}

#[inline]
fn remove_click_hover_listeners(
    c: &Runtime,
    target: &V,
    click: &V,
    mouse_over: &V,
    click_handler: &V,
    hover_handler: &V,
) -> Result<()> {
    remove_listener(c, target, click, click_handler)?;
    remove_listener(c, target, mouse_over, hover_handler)
}

/// Shared implementation for `MainMenu.funOver` and `MainMenu.funOut`.
#[inline]
fn set_button_fon_state(c: &Runtime, args: &[V], scale_x: f64, alpha: f64) -> Result<V> {
    let event = arg(args, 0);
    let target = as_instance(c, &c.get(event, "currentTarget")?, "MovieClip");
    let fon = c.get(target, "fon")?;
    set_prop(c, &fon, "scaleX", N(scale_x))?;
    set_prop(c, &fon, "alpha", N(alpha))?;
    Ok(U)
}

// @as3 ported fe.MainMenu.mainMenuOn | Attach main menu button/file listeners and mount the menu if needed.
pub(crate) fn main_menu_on(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    set_prop(c, &me, "active", B(true))?;

    let mm = c.get(me.clone(), "mm")?;
    let mouse_event = c.class("MouseEvent");
    let mouse_over = c.get(mouse_event.clone(), "MOUSE_OVER")?;
    let mouse_out = c.get(mouse_event.clone(), "MOUSE_OUT")?;
    let click = c.get(mouse_event.clone(), "CLICK")?;
    let right_click = c.get(mouse_event, "RIGHT_CLICK")?;

    let fun_over = c.get(me.clone(), "funOver")?;
    let fun_out = c.get(me.clone(), "funOut")?;

    let btn_new = c.get(mm.clone(), "butNewGame")?;
    let btn_load = c.get(mm.clone(), "butLoadGame")?;
    let btn_cont = c.get(mm.clone(), "butContGame")?;
    let btn_opt = c.get(mm.clone(), "butOpt")?;
    let btn_about = c.get(mm.clone(), "butAbout")?;

    for btn in [&btn_new, &btn_load, &btn_cont, &btn_opt, &btn_about] {
        add_listener(c, btn, &mouse_over, &fun_over)?;
        add_listener(c, btn, &mouse_out, &fun_out)?;
    }

    for (btn, handler_key) in [
        (&btn_opt, "funOpt"),
        (&btn_new, "funNewGame"),
        (&btn_load, "funLoadGame"),
        (&btn_cont, "funContGame"),
        (&btn_about, "funAbout"),
    ] {
        let handler = c.get(me.clone(), handler_key)?;
        add_listener(c, btn, &click, &handler)?;
    }

    let adv = c.get(mm.clone(), "adv")?;
    add_listener(c, &adv, &click, &c.get(me.clone(), "funAdv")?)?;
    add_listener(c, &adv, &right_click, &c.get(me.clone(), "funAdvR")?)?;

    let main = c.get(me.clone(), "main")?;
    if !c.truth(c.call(main.clone(), "contains", vec![mm.clone()])?) {
        c.call(main, "addChild", vec![mm])?;
    }

    let file = c.get(me.clone(), "file")?;
    let event_cls = c.class("Event");
    let select_ev = c.get(event_cls.clone(), "SELECT")?;
    let complete_ev = c.get(event_cls, "COMPLETE")?;
    add_listener(c, &file, &select_ev, &c.get(me.clone(), "selectHandler")?)?;
    add_listener(c, &file, &complete_ev, &c.get(me, "completeHandler")?)?;
    Ok(U)
}

// @as3 ported fe.MainMenu.funOver | Highlight a main menu button background on hover.
pub(crate) fn main_menu_fun_over(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    set_button_fon_state(c, args, 1.0, 1.5)
}

// @as3 ported fe.MainMenu.funOut | Restore a main menu button background after hover.
pub(crate) fn main_menu_fun_out(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    set_button_fon_state(c, args, 0.7, 1.0)
}

// @as3 ported fe.MainMenu.setLangButtons | Build language selection buttons when multiple languages exist.
pub(crate) fn main_menu_set_lang_buttons(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let buts_lang = c.create("Array", vec![])?;
    set_prop(c, &me, "butsLang", buts_lang.clone())?;

    let world = c.get(me.clone(), "world")?;
    let kol_langs = get_num(c, &world, "kolLangs")?;
    if kol_langs > 1.0 {
        let items = c.items(c.get(c.get(world, "langsXML")?, "lang")?, true)?;
        if !items.is_empty() {
            let mut idx = kol_langs;
            let click = c.get(c.class("MouseEvent"), "CLICK")?;
            let fun_lang = c.get(me.clone(), "funLang")?;
            let lang_container = c.get(c.get(me, "mm")?, "lang")?;

            for item in items {
                idx -= 1.0;
                let btn = as_instance(c, &c.create("butLang", vec![])?, "MovieClip");
                set_prop(c, &buts_lang, &c.text(N(idx)), btn.clone())?;

                let lang_tf = c.get(btn.clone(), "lang")?;
                set_prop(c, &lang_tf, "text", c.get(item.clone(), "0")?)?;
                set_prop(c, &btn, "y", N(lang_button_y(idx)))?;

                let n_tf = c.get(btn.clone(), "n")?;
                set_prop(c, &n_tf, "text", c.get(item, "@id")?)?;
                set_prop(c, &n_tf, "visible", B(false))?;

                add_listener(c, &btn, &click, &fun_lang)?;
                c.call(lang_container.clone(), "addChild", vec![btn])?;
            }
        }
    }
    Ok(U)
}

// @as3 ported fe.MainMenu.setMainButton | Set main button label and toggle fallback text based on glow width.
pub(crate) fn main_menu_set_main_button(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let btn = as_instance(c, &arg(args, 0), "MovieClip");
    let label = c.coerce(arg(args, 1), "String");
    let txt = c.get(btn.clone(), "txt")?;
    let glow = c.get(btn, "glow")?;

    set_prop(c, &txt, "text", label.clone())?;
    set_prop(c, &glow, "text", label)?;
    let show_txt = get_num(c, &glow, "textWidth")? < 1.0;
    set_prop(c, &txt, "visible", B(show_txt))?;
    Ok(U)
}

// @as3 ported fe.MainMenu.setScrollInfo | Show and configure the info scrollbar when text overflows vertically.
pub(crate) fn main_menu_set_scroll_info(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let info = c.get(c.get(me, "mm")?, "info")?;
    let txt = c.get(info.clone(), "txt")?;
    let scroll = c.get(info, "scroll")?;

    if get_num(c, &txt, "height")? < get_num(c, &txt, "textHeight")? {
        set_prop(c, &scroll, "maxScrollPosition", c.get(txt, "maxScrollV")?)?;
        set_prop(c, &scroll, "visible", B(true))?;
    } else {
        set_prop(c, &scroll, "visible", B(false))?;
    }
    Ok(U)
}

// @as3 ported fe.MainMenu.mainLoadOff | Hide the load dialog, detach button/slot listeners, and re-enable animation.
pub(crate) fn main_menu_main_load_off(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let dial_load = c.get(c.get(me.clone(), "mm")?, "dialLoad")?;
    set_prop(c, &dial_load, "visible", B(false))?;

    let mouse_event = c.class("MouseEvent");
    let click = c.get(mouse_event.clone(), "CLICK")?;
    let but_cancel = c.get(dial_load.clone(), "butCancel")?;
    if has_listener(c, &but_cancel, &click)? {
        remove_listener(c, &but_cancel, &click, &c.get(me.clone(), "funLoadCancel")?)?;
        let but_file = c.get(dial_load.clone(), "butFile")?;
        remove_listener(c, &but_file, &click, &c.get(me.clone(), "funLoadFile")?)?;
    }

    let save_kol = get_num(c, &c.get(me.clone(), "world")?, "saveKol")?;
    let mut mouse_over_cache: Option<V> = None;
    let mut fun_load_slot_cache: Option<V> = None;
    let mut fun_over_slot_cache: Option<V> = None;

    let mut i = 0.0;
    while i <= save_kol {
        c.tick()?;
        let slot_key = format!("slot{}", c.text(N(i)));
        let slot = as_instance(c, &c.get(dial_load.clone(), &slot_key)?, "MovieClip");
        if has_listener(c, &slot, &click)? {
            let mouse_over = match &mouse_over_cache {
                Some(v) => v.clone(),
                None => {
                    let v = c.get(mouse_event.clone(), "MOUSE_OVER")?;
                    mouse_over_cache = Some(v.clone());
                    v
                }
            };
            let fun_load_slot = match &fun_load_slot_cache {
                Some(v) => v.clone(),
                None => {
                    let v = c.get(me.clone(), "funLoadSlot")?;
                    fun_load_slot_cache = Some(v.clone());
                    v
                }
            };
            let fun_over_slot = match &fun_over_slot_cache {
                Some(v) => v.clone(),
                None => {
                    let v = c.get(me.clone(), "funOverSlot")?;
                    fun_over_slot_cache = Some(v.clone());
                    v
                }
            };
            remove_click_hover_listeners(
                c,
                &slot,
                &click,
                &mouse_over,
                &fun_load_slot,
                &fun_over_slot,
            )?;
        }
        i += 1.0;
    }

    set_prop(c, &me, "animOn", B(true))?;
    Ok(U)
}

// @as3 ported fe.MainMenu.selectHandler | Trigger loading the selected save file.
pub(crate) fn main_menu_select_handler(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let file = c.get(me, "file")?;
    c.call(file, "load", vec![])?;
    Ok(U)
}

// @as3 ported fe.MainMenu.mainNewOff | Hide the new-game dialog, detach listeners, and re-enable animation.
pub(crate) fn main_menu_main_new_off(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let dial_new = c.get(c.get(me.clone(), "mm")?, "dialNew")?;
    set_prop(c, &dial_new, "visible", B(false))?;

    let mouse_event = c.class("MouseEvent");
    let click = c.get(mouse_event.clone(), "CLICK")?;

    let but_cancel = c.get(dial_new.clone(), "butCancel")?;
    if has_listener(c, &but_cancel, &click)? {
        remove_listener(c, &but_cancel, &click, &c.get(me.clone(), "funNewCancel")?)?;
    }

    let but_ok = c.get(dial_new.clone(), "butOk")?;
    if has_listener(c, &but_ok, &click)? {
        remove_listener(c, &but_ok, &click, &c.get(me.clone(), "funNewOk")?)?;
    }

    // Preserve original AS3 check on `butOk` (rather than `butVid`).
    if has_listener(c, &but_ok, &click)? {
        let but_vid = c.get(dial_new.clone(), "butVid")?;
        remove_listener(c, &but_vid, &click, &c.get(me.clone(), "funNewVid")?)?;

        let kol_difs = get_num(c, &me, "kolDifs")?;
        if 0.0 < kol_difs {
            let mouse_over = c.get(mouse_event, "MOUSE_OVER")?;
            let fun_new_dif = c.get(me.clone(), "funNewDif")?;
            let info_mode = c.get(me.clone(), "infoMode")?;
            let mut i = 0.0;
            while i < kol_difs {
                c.tick()?;
                let dif_key = format!("dif{}", c.text(N(i)));
                let dif = c.get(dial_new.clone(), &dif_key)?;
                remove_click_hover_listeners(
                    c,
                    &dif,
                    &click,
                    &mouse_over,
                    &fun_new_dif,
                    &info_mode,
                )?;
                i += 1.0;
            }
        }
    }

    set_prop(c, &me, "animOn", B(true))?;
    Ok(U)
}

// @as3 ported fe.MainMenu.updNewMode | Highlight the currently selected new-game difficulty button.
pub(crate) fn main_menu_upd_new_mode(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let dial_new = c.get(c.get(me.clone(), "mm")?, "dialNew")?;
    let fons = [
        c.get(c.get(dial_new.clone(), "dif0")?, "fon")?,
        c.get(c.get(dial_new.clone(), "dif1")?, "fon")?,
        c.get(c.get(dial_new.clone(), "dif2")?, "fon")?,
        c.get(c.get(dial_new.clone(), "dif3")?, "fon")?,
        c.get(c.get(dial_new, "dif4")?, "fon")?,
    ];

    for fon in &fons {
        c.call(fon.clone(), "gotoAndStop", vec![N(1.0)])?;
    }

    let selected = get_num(c, &me, "newGameDif")?;
    if let Some(idx) = difficulty_slot(selected) {
        c.call(fons[idx].clone(), "gotoAndStop", vec![N(2.0)])?;
    }
    Ok(U)
}

// @as3 ported fe.MainMenu.infoMode | Copy the hovered difficulty button description into the dialog readout.
pub(crate) fn main_menu_info_mode(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let event = arg(args, 0);
    let mode_info = c.get(c.get(c.get(me, "mm")?, "dialNew")?, "modeinfo")?;
    let text = c.get(c.get(c.get(event, "currentTarget")?, "modeinfo")?, "text")?;
    set_prop(c, &mode_info, "htmlText", text)?;
    Ok(U)
}

// @as3 ported fe.MainMenu.showButtons | Toggle visibility of all primary main menu buttons and language bar.
pub(crate) fn main_menu_show_buttons(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let visible = B(arg_bool(c, args, 0, false));
    let mm = c.get(me, "mm")?;
    for &key in MENU_VISIBILITY_KEYS {
        let child = c.get(mm.clone(), key)?;
        set_prop(c, &child, "visible", visible.clone())?;
    }
    Ok(U)
}

// @as3 ported fe.MainMenu.funAboutOk | Close the about dialog and remove its cancel click listener.
pub(crate) fn main_menu_fun_about_ok(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let dial_about = c.get(c.get(me.clone(), "mm")?, "dialAbout")?;
    set_prop(c, &dial_about, "visible", B(false))?;
    let but_cancel = c.get(dial_about, "butCancel")?;
    let click = c.get(c.class("MouseEvent"), "CLICK")?;
    remove_listener(c, &but_cancel, &click, &c.get(me, "funAboutOk")?)?;
    Ok(U)
}

// @as3 ported fe.MainMenu.log | Append a semicolon-delimited message to the loading log text field.
pub(crate) fn main_menu_log(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let msg = c.coerce(arg(args, 0), "String");
    let loading = c.get(c.get(me, "mm")?, "loading")?;
    let existing = c.text(c.get(loading.clone(), "text")?);
    let updated = format_log_line(&existing, &c.text(msg));
    set_prop(c, &loading, "text", S(updated))?;
    Ok(U)
}

// @as3 ported fe.World.initLangs | Populate available languages from XML and instantiate text loaders.
pub(crate) fn world_init_langs(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    if arg_bool(c, args, 0, false) {
        let defaults = c.global("defaultLanguages", vec![])?;
        set_prop(c, &me, "langsXML", defaults)?;
    }

    let mut selected_lang = c.get(c.class("Capabilities"), "language")?;
    let config_lang = c.get(c.get(c.get(me.clone(), "configObj")?, "data")?, "language")?;
    if !is_nullish(&config_lang) {
        selected_lang = config_lang;
    }
    set_prop(c, &me, "lang", selected_lang)?;

    let langs_xml = c.get(me.clone(), "langsXML")?;
    if c.truth(langs_xml.clone()) {
        let default_attr = c.get(langs_xml.clone(), "@default")?;
        if c.truth(c.call(default_attr.clone(), "length", vec![])?) {
            set_prop(c, &me, "langDef", default_attr)?;
        }
    }

    let langs = c.create("Array", vec![])?;
    set_prop(c, &me, "langs", langs.clone())?;

    let mut kol_langs = get_num(c, &me, "kolLangs")?;
    for item in c.items(c.get(langs_xml, "lang")?, true)? {
        let lang_node = as_instance(c, &item, "XML");
        let off_attr = c.get(lang_node.clone(), "@off")?;
        let enabled =
            c.equal(c.call(off_attr.clone(), "length", vec![])?, N(0.0)) || !c.truth(off_attr);
        if enabled {
            let entry = c.object(&[
                ("file", c.get(lang_node.clone(), "@file")?),
                ("nazv", c.get(lang_node.clone(), "0")?),
            ]);
            let id = c.text(c.get(lang_node, "@id")?);
            set_prop(c, &langs, &id, entry)?;
            kol_langs += 1.0;
            set_prop(c, &me, "kolLangs", N(kol_langs))?;
        }
    }

    let lang_def = c.get(me.clone(), "langDef")?;
    let current_lang = c.get(me.clone(), "lang")?;
    if is_nullish(&c.get(langs.clone(), &c.text(current_lang))?) {
        set_prop(c, &me, "lang", lang_def.clone())?;
    }

    let def_file = c.get(c.get(langs.clone(), &c.text(lang_def.clone()))?, "file")?;
    let tld = c.create("TextLoader", vec![def_file, B(true)])?;
    set_prop(c, &me, "tld", tld.clone())?;

    let final_lang = c.get(me.clone(), "lang")?;
    if !c.equal(final_lang.clone(), lang_def) {
        let lang_file = c.get(c.get(langs, &c.text(final_lang))?, "file")?;
        let tl = c.create("TextLoader", vec![lang_file])?;
        set_prop(c, &me, "tl", tl)?;
    } else {
        set_prop(c, &me, "tl", tld)?;
    }
    Ok(U)
}

// @as3 ported fe.World.textsLoadOk | Apply loaded localization dictionary or fall back to the default language.
pub(crate) fn world_texts_load_ok(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let tl = c.get(me.clone(), "tl")?;
    let res_cls = c.class("Res");

    if get_bool(c, &tl, "loaded")? {
        set_prop(c, &me, "textLoaded", B(true))?;
        set_prop(c, &res_cls, "d", c.get(tl.clone(), "d")?)?;
    }

    if get_bool(c, &tl, "errLoad")? {
        let lang_def = c.get(me.clone(), "langDef")?;
        set_prop(c, &me, "lang", lang_def)?;
        let tld = c.get(me.clone(), "tld")?;
        if get_bool(c, &tld, "loaded")? {
            set_prop(c, &me, "textLoaded", B(true))?;
            set_prop(c, &res_cls, "d", c.get(tld, "d")?)?;
        }
        set_prop(c, &me, "textLoadErr", B(true))?;
    }
    Ok(U)
}

// @as3 ported fe.World.roomsLoadOk | Track loaded room batches and mark all lands ready when complete.
pub(crate) fn world_rooms_load_ok(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if !get_bool(c, &me, "roomsLoad")? {
        set_prop(c, &me, "allLandsLoaded", B(true))?;
        return Ok(U);
    }

    let loaded = get_num(c, &me, "kolLandsLoaded")? + 1.0;
    set_prop(c, &me, "kolLandsLoaded", N(loaded))?;
    if c.equal(c.get(me.clone(), "kolLands")?, N(loaded)) {
        set_prop(c, &me, "allLandsLoaded", B(true))?;
    }
    Ok(U)
}

// @as3 ported fe.World.consolOnOff | Toggle the debug console overlay and focus its input box when opened.
pub(crate) fn world_consol_on_off(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let on_consol = !get_bool(c, &me, "onConsol")?;
    set_prop(c, &me, "onConsol", B(on_consol))?;

    let vis = c.get(c.get(me.clone(), "consol")?, "vis")?;
    set_prop(c, &vis, "visible", B(on_consol))?;
    if on_consol {
        let stage = c.get(me, "swfStage")?;
        let input = c.get(vis, "input")?;
        set_prop(c, &stage, "focus", input)?;
    }
    Ok(U)
}

// @as3 ported fe.World.cur | Update the active mouse cursor accounting for UI overlays and combat state.
pub(crate) fn world_cur(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let requested = args.first().cloned().unwrap_or_else(|| s("arrow"));
    let mut cursor = c.coerce(requested, "String");

    if get_bool(c, &me, "sysCur")? {
        return Ok(U);
    }

    let force_arrow = get_bool(c, &c.get(me.clone(), "pip")?, "active")?
        || get_bool(c, &c.get(me.clone(), "stand")?, "active")?
        || get_num(c, &me, "comLoad")? >= 0.0;
    if force_arrow {
        cursor = s("arrow");
    } else if get_num(c, &me, "t_battle")? > 0.0 {
        cursor = s("combat");
    }

    if !c.equal(cursor.clone(), c.get(me.clone(), "ccur")?) {
        let mouse = c.class("Mouse");
        set_prop(c, &mouse, "cursor", cursor.clone())?;
        c.call(mouse, "show", vec![])?;
        set_prop(c, &me, "ccur", cursor)?;
    }
    Ok(U)
}

// @as3 ported fe.World.quake | Add camera shake offsets clamped to `[-20, 20]` when shaking is enabled.
pub(crate) fn world_quake(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let dx = arg_num(c, args, 0, f64::NAN);
    let dy = arg_num(c, args, 1, f64::NAN);

    if get_bool(c, &c.get(me.clone(), "loc")?, "sky")? {
        return Ok(U);
    }

    if get_bool(c, &me, "quakeCam")? {
        let cam = c.get(me, "cam")?;
        let next_x = clamp_quake(get_num(c, &cam, "quakeX")? + dx);
        let next_y = clamp_quake(get_num(c, &cam, "quakeY")? + dy);
        set_prop(c, &cam, "quakeX", N(next_x))?;
        set_prop(c, &cam, "quakeY", N(next_y))?;
    }
    Ok(U)
}

// @as3 ported fe.World.possiblyOut | Return exit-readiness status (2: blocked, 1: delayed, 0: clear).
pub(crate) fn world_possibly_out(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if get_num(c, &me, "t_battle")? > 0.0 {
        return Ok(N(2.0));
    }

    let loc = c.get(me.clone(), "loc")?;
    if c.truth(loc.clone()) && get_num(c, &loc, "t_alarm")? > 0.0 {
        return Ok(N(2.0));
    }

    let loc_t = get_num(c, &c.get(me, "land")?, "loc_t")?;
    Ok(N(exit_status_from_loc_time(loc_t)))
}

// @as3 ported fe.World.time___metr | Record elapsed timer deltas and optionally trace labeled intervals.
pub(crate) fn world_time_metr(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let label = args.first().cloned().unwrap_or(Null);
    let now = c.global("getTimer", vec![])?;
    set_prop(c, &me, "d2", now.clone())?;

    if !is_nullish(&label) {
        let prev = c.get(me.clone(), "d1")?;
        let delta = c.num(now.clone()) - c.num(prev);
        c.global("trace", vec![N(delta), label])?;
    }

    set_prop(c, &me, "d1", now)?;
    Ok(U)
}

// @as3 ported fe.World.gc | Hint the runtime to pause garbage collection if imminent.
pub(crate) fn world_gc(c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    c.call(
        c.class("System"),
        "pauseForGCIfCollectionImminent",
        vec![N(0.25)],
    )?;
    Ok(U)
}

// @as3 ported fe.World.getLoadScreen | Return the default loading screen index (-1).
pub(crate) fn world_get_load_screen(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(N(-1.0))
}

// @as3 ported fe.World.waitLoadClick | Start animating and show the continue-click prompt on the load screen.
pub(crate) fn world_wait_load_click(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let lmb = c.get(c.get(c.get(me, "vwait")?, "story")?, "lmb")?;
    c.call(lmb.clone(), "play", vec![])?;
    set_prop(c, &lmb, "visible", B(true))?;
    Ok(U)
}

// @as3 ported fe.World.offLoadScreen | Hide the loading overlay, reset its sub-widgets, and clear click request.
pub(crate) fn world_off_load_screen(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let vwait = c.get(me.clone(), "vwait")?;
    set_prop(c, &vwait, "visible", B(false))?;

    let story = c.get(vwait.clone(), "story")?;
    set_prop(c, &story, "visible", B(false))?;

    let skill = c.get(vwait.clone(), "skill")?;
    let progres = c.get(vwait, "progres")?;
    set_prop(c, &progres, "visible", B(true))?;
    set_prop(c, &skill, "visible", B(true))?;

    let lmb = c.get(story, "lmb")?;
    c.call(lmb.clone(), "stop", vec![])?;
    set_prop(c, &lmb, "visible", B(false))?;

    set_prop(c, &me, "clickReq", N(0.0))?;
    Ok(U)
}

// @as3 ported fe.World.getSave | Return the save slot data object if the slot holds a `SharedObject`.
pub(crate) fn world_get_save(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let slot = arg_i32(c, args, 0, 0);
    let save_arr = c.get(me, "saveArr")?;
    let entry = c.get(save_arr, &slot.to_string())?;
    if is_instance(c, &entry, "SharedObject") {
        let data = c.get(entry, "data")?;
        Ok(c.coerce(data, "Object"))
    } else {
        Ok(Null)
    }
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
        let cls = c.class_name(obj);
        HOST_LOG.with(|log| {
            log.borrow_mut().push(format!("{cls}.{name}({args:?})"));
        });
        match (cls.as_str(), name) {
            ("butLang", "new") => {
                let mc = c.instance("MovieClip");
                let lang = c.object(&[("text", s(""))]);
                let n = c.object(&[("text", s("")), ("visible", B(true))]);
                c.set(mc.clone(), "lang", lang)?;
                c.set(mc.clone(), "n", n)?;
                Ok(mc)
            }
            ("TextLoader", "new") => {
                let tl = c.instance("TextLoader");
                c.set(tl.clone(), "file", arg(args, 0))?;
                c.set(tl.clone(), "isDefault", arg(args, 1))?;
                Ok(tl)
            }
            _ => Ok(U),
        }
    }

    fn take_host_log() -> Vec<String> {
        HOST_LOG.with(|log| std::mem::take(&mut *log.borrow_mut()))
    }

    fn new_pair() -> (Runtime, Runtime) {
        (Runtime::default(), Runtime::default())
    }

    fn new_recording_pair() -> (Runtime, Runtime) {
        (
            Runtime::new(7, recording_host),
            Runtime::new(7, recording_host),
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
            let cn = c_n.get(v_n.clone(), key).unwrap();
            let cl = c_l.get(v_l.clone(), key).unwrap();
            assert_eq!(
                snapshot_props(c_n, &cn),
                snapshot_props(c_l, &cl),
                "{label}.{key}: child snapshot mismatch"
            );
        }
    }

    #[test]
    fn pure_helpers_edge_cases() {
        assert_eq!(clamp_quake(0.0), 0.0);
        assert!(clamp_quake(-0.0).is_sign_negative());
        assert_eq!(clamp_quake(20.0), 20.0);
        assert_eq!(clamp_quake(25.5), 20.0);
        assert_eq!(clamp_quake(-20.0), -20.0);
        assert_eq!(clamp_quake(-99.0), -20.0);
        assert!(clamp_quake(f64::NAN).is_nan());

        assert_eq!(difficulty_slot(0.0), Some(0));
        assert_eq!(difficulty_slot(-0.0), Some(0));
        assert_eq!(difficulty_slot(4.0), Some(4));
        assert_eq!(difficulty_slot(5.0), None);
        assert_eq!(difficulty_slot(-1.0), None);
        assert_eq!(difficulty_slot(2.5), None);
        assert_eq!(difficulty_slot(f64::NAN), None);

        assert_eq!(lang_button_y(0.0), -0.0);
        assert_eq!(lang_button_y(2.0), -80.0);
        assert_eq!(lang_button_y(-1.0), 40.0);

        assert_eq!(exit_status_from_loc_time(0.0), 0.0);
        assert_eq!(exit_status_from_loc_time(120.0), 0.0);
        assert_eq!(exit_status_from_loc_time(120.1), 1.0);
        assert_eq!(exit_status_from_loc_time(f64::NAN), 0.0);

        assert_eq!(format_log_line("", "boot"), "boot; ");
        assert_eq!(format_log_line("a; ", "b"), "a; b; ");
        assert_eq!(format_log_line("init", "null"), "initnull; ");
    }

    #[test]
    fn main_menu_on_parity() {
        for already_mounted in [false, true] {
            let (c_n, c_l) = new_recording_pair();
            let build = |c: &Runtime| {
                let me = c.instance("MainMenu");
                let mm = c.instance("MovieClip");
                for key in [
                    "butNewGame",
                    "butLoadGame",
                    "butContGame",
                    "butOpt",
                    "butAbout",
                    "adv",
                ] {
                    c.set(mm.clone(), key, c.instance("MovieClip")).unwrap();
                }
                for key in [
                    "funOver",
                    "funOut",
                    "funOpt",
                    "funNewGame",
                    "funLoadGame",
                    "funContGame",
                    "funAbout",
                    "funAdv",
                    "funAdvR",
                    "selectHandler",
                    "completeHandler",
                ] {
                    c.set(me.clone(), key, s(key)).unwrap();
                }
                let main = c.instance("MovieClip");
                if already_mounted {
                    c.call(main.clone(), "addChild", vec![mm.clone()]).unwrap();
                }
                let file = c.instance("FileReference");
                c.set(me.clone(), "mm", mm.clone()).unwrap();
                c.set(me.clone(), "main", main.clone()).unwrap();
                c.set(me.clone(), "file", file.clone()).unwrap();
                (me, mm, main, file)
            };
            let (me_n, mm_n, main_n, file_n) = build(&c_n);
            let (me_l, mm_l, main_l, file_l) = build(&c_l);
            let label = format!("mainMenuOn mounted={already_mounted}");

            take_host_log();
            let got = main_menu_on(&c_n, me_n.clone(), &[]);
            let log_n = take_host_log();
            let exp = call_legacy(&c_l, "MainMenu", "mainMenuOn", me_l.clone(), &[]);
            let log_l = take_host_log();

            assert_same_result(&got, &exp, &label);
            assert_eq!(log_n, log_l, "{label}: host log");
            assert_same_prop(&c_n, &me_n, &c_l, &me_l, "active", &label);
            assert_same_tree(
                &c_n,
                &mm_n,
                &c_l,
                &mm_l,
                &[
                    "butNewGame",
                    "butLoadGame",
                    "butContGame",
                    "butOpt",
                    "butAbout",
                    "adv",
                ],
                &label,
            );
            assert_eq!(snapshot_props(&c_n, &file_n), snapshot_props(&c_l, &file_l));
            assert_eq!(
                c_n.call(main_n, "contains", vec![mm_n]).unwrap(),
                c_l.call(main_l, "contains", vec![mm_l]).unwrap()
            );
        }
    }

    #[test]
    fn main_menu_fun_over_and_out_parity() {
        for (method, native_fn) in [
            ("funOver", main_menu_fun_over as crate::Method),
            ("funOut", main_menu_fun_out as crate::Method),
        ] {
            let (c_n, c_l) = new_pair();
            let build = |c: &Runtime| {
                let target = c.instance("MovieClip");
                let fon = c.object(&[("scaleX", N(0.5)), ("alpha", N(0.2))]);
                c.set(target.clone(), "fon", fon.clone()).unwrap();
                let ev = c.object(&[("currentTarget", target)]);
                (c.instance("MainMenu"), ev, fon)
            };
            let (me_n, ev_n, fon_n) = build(&c_n);
            let (me_l, ev_l, fon_l) = build(&c_l);
            let got = native_fn(&c_n, me_n, &[ev_n]);
            let exp = call_legacy(&c_l, "MainMenu", method, me_l, &[ev_l]);
            assert_same_result(&got, &exp, method);
            assert_eq!(snapshot_props(&c_n, &fon_n), snapshot_props(&c_l, &fon_l));

            // Non-MovieClip currentTarget casts to null and errors identically.
            let (c_n, c_l) = new_pair();
            let ev_n = c_n.object(&[("currentTarget", c_n.object(&[]))]);
            let ev_l = c_l.object(&[("currentTarget", c_l.object(&[]))]);
            let got = native_fn(&c_n, c_n.instance("MainMenu"), &[ev_n]);
            let exp = call_legacy(&c_l, "MainMenu", method, c_l.instance("MainMenu"), &[ev_l]);
            assert_same_result(&got, &exp, &format!("{method} non-MovieClip"));
        }
    }

    #[test]
    fn main_menu_set_lang_buttons_parity() {
        for (label, kol, xml_src) in [
            (
                "single lang skipped",
                1.0,
                "<all><lang id='ru'>Русский</lang></all>",
            ),
            (
                "two langs",
                2.0,
                "<all><lang id='ru'>Русский</lang><lang id='en'>English</lang></all>",
            ),
            ("zero lang nodes", 2.0, "<all/>"),
            (
                "nan kolLangs",
                f64::NAN,
                "<all><lang id='en'>En</lang></all>",
            ),
        ] {
            let (c_n, c_l) = new_recording_pair();
            let build = |c: &Runtime| {
                let me = c.instance("MainMenu");
                let world =
                    c.object(&[("kolLangs", N(kol)), ("langsXML", c.xml(xml_src).unwrap())]);
                let lang_mc = c.instance("MovieClip");
                let mm = c.object(&[("lang", lang_mc.clone())]);
                c.set(me.clone(), "world", world).unwrap();
                c.set(me.clone(), "mm", mm).unwrap();
                c.set(me.clone(), "funLang", s("onLang")).unwrap();
                (me, lang_mc)
            };
            let (me_n, lc_n) = build(&c_n);
            let (me_l, lc_l) = build(&c_l);

            take_host_log();
            let got = main_menu_set_lang_buttons(&c_n, me_n.clone(), &[]);
            let log_n = take_host_log();
            let exp = call_legacy(&c_l, "MainMenu", "setLangButtons", me_l.clone(), &[]);
            let log_l = take_host_log();

            assert_same_result(&got, &exp, label);
            assert_eq!(log_n, log_l, "{label}: host log");
            let buts_n = c_n.get(me_n, "butsLang").unwrap();
            let buts_l = c_l.get(me_l, "butsLang").unwrap();
            assert_eq!(
                c_n.call(buts_n.clone(), "length", vec![]).unwrap(),
                c_l.call(buts_l.clone(), "length", vec![]).unwrap(),
                "{label}: butsLang length"
            );
            let len = c_n.num(c_n.call(buts_n.clone(), "length", vec![]).unwrap()) as usize;
            for i in 0..len {
                let k = i.to_string();
                let bn = c_n.get(buts_n.clone(), &k).unwrap();
                let bl = c_l.get(buts_l.clone(), &k).unwrap();
                assert_same_prop(&c_n, &bn, &c_l, &bl, "y", &format!("{label}[{i}]"));
                assert_same_prop(&c_n, &bn, &c_l, &bl, "parent", &format!("{label}[{i}]"));
                for child in ["lang", "n"] {
                    let cn = c_n.get(bn.clone(), child).unwrap();
                    let cl = c_l.get(bl.clone(), child).unwrap();
                    assert_eq!(
                        snapshot_props(&c_n, &cn),
                        snapshot_props(&c_l, &cl),
                        "{label}[{i}].{child}: child snapshot mismatch"
                    );
                }
                let ev_n = c_n.get(bn.clone(), "$event:click").unwrap();
                let ev_l = c_l.get(bl.clone(), "$event:click").unwrap();
                assert_eq!(
                    c_n.items(ev_n, true).unwrap().len(),
                    c_l.items(ev_l, true).unwrap().len(),
                    "{label}[{i}].$event:click count"
                );
            }
            assert_eq!(snapshot_props(&c_n, &lc_n), snapshot_props(&c_l, &lc_l));
        }
    }

    #[test]
    fn main_menu_set_main_button_parity() {
        for (label, text_arg, glow_width) in [
            ("narrow glow shows txt", s("Play"), 0.5),
            ("boundary glow 1.0 hides txt", s("Play"), 1.0),
            ("wide glow hides txt", s("Continue"), 42.0),
            ("null label", Null, 0.0),
            ("undef label", U, 5.0),
            ("nan glow width", s("Opt"), f64::NAN),
        ] {
            let (c_n, c_l) = new_pair();
            let build = |c: &Runtime| {
                let btn = c.instance("MovieClip");
                let txt = c.object(&[("text", s("")), ("visible", B(false))]);
                let glow = c.object(&[("text", s("")), ("textWidth", N(glow_width))]);
                c.set(btn.clone(), "txt", txt.clone()).unwrap();
                c.set(btn.clone(), "glow", glow.clone()).unwrap();
                (c.instance("MainMenu"), btn)
            };
            let (me_n, btn_n) = build(&c_n);
            let (me_l, btn_l) = build(&c_l);
            let got = main_menu_set_main_button(&c_n, me_n, &[btn_n.clone(), text_arg.clone()]);
            let exp = call_legacy(
                &c_l,
                "MainMenu",
                "setMainButton",
                me_l,
                &[btn_l.clone(), text_arg],
            );
            assert_same_result(&got, &exp, label);
            assert_same_tree(&c_n, &btn_n, &c_l, &btn_l, &["txt", "glow"], label);
        }
    }

    #[test]
    fn main_menu_set_scroll_info_parity() {
        for (label, height, text_height, max_scroll_v) in [
            ("overflow shows scroll", 100.0, 250.0, 9.0),
            ("exact fit hides scroll", 100.0, 100.0, 4.0),
            ("shorter hides scroll", 200.0, 80.0, 1.0),
            ("nan height hides scroll", f64::NAN, 120.0, 5.0),
        ] {
            let (c_n, c_l) = new_pair();
            let build = |c: &Runtime| {
                let me = c.instance("MainMenu");
                let txt = c.object(&[
                    ("height", N(height)),
                    ("textHeight", N(text_height)),
                    ("maxScrollV", N(max_scroll_v)),
                ]);
                let scroll = c.object(&[("maxScrollPosition", N(-1.0)), ("visible", B(false))]);
                let info = c.object(&[("txt", txt), ("scroll", scroll.clone())]);
                let mm = c.object(&[("info", info)]);
                c.set(me.clone(), "mm", mm).unwrap();
                (me, scroll)
            };
            let (me_n, sc_n) = build(&c_n);
            let (me_l, sc_l) = build(&c_l);
            let got = main_menu_set_scroll_info(&c_n, me_n, &[]);
            let exp = call_legacy(&c_l, "MainMenu", "setScrollInfo", me_l, &[]);
            assert_same_result(&got, &exp, label);
            assert_eq!(snapshot_props(&c_n, &sc_n), snapshot_props(&c_l, &sc_l));
        }
    }

    #[test]
    fn main_menu_main_load_off_parity() {
        for (label, attach_cancel, attach_slot1, save_kol) in [
            ("all listeners attached", true, true, 2.0),
            ("none attached", false, false, 1.0),
            ("only slot1 attached", false, true, 2.0),
            ("negative saveKol", true, false, -1.0),
        ] {
            let (c_n, c_l) = new_pair();
            let build = |c: &Runtime| {
                let me = c.instance("MainMenu");
                c.set(me.clone(), "animOn", B(false)).unwrap();
                c.set(me.clone(), "funLoadCancel", s("lc")).unwrap();
                c.set(me.clone(), "funLoadFile", s("lf")).unwrap();
                c.set(me.clone(), "funLoadSlot", s("ls")).unwrap();
                c.set(me.clone(), "funOverSlot", s("os")).unwrap();
                let dial = c.object(&[("visible", B(true))]);
                let but_cancel = c.instance("MovieClip");
                let but_file = c.instance("MovieClip");
                if attach_cancel {
                    c.call(
                        but_cancel.clone(),
                        "addEventListener",
                        vec![s("click"), s("lc")],
                    )
                    .unwrap();
                    c.call(
                        but_file.clone(),
                        "addEventListener",
                        vec![s("click"), s("lf")],
                    )
                    .unwrap();
                }
                c.set(dial.clone(), "butCancel", but_cancel).unwrap();
                c.set(dial.clone(), "butFile", but_file).unwrap();
                for i in 0..=2 {
                    let slot = c.instance("MovieClip");
                    if attach_slot1 && i == 1 {
                        c.call(slot.clone(), "addEventListener", vec![s("click"), s("ls")])
                            .unwrap();
                        c.call(
                            slot.clone(),
                            "addEventListener",
                            vec![s("mouseOver"), s("os")],
                        )
                        .unwrap();
                    }
                    c.set(dial.clone(), &format!("slot{i}"), slot).unwrap();
                }
                c.set(me.clone(), "mm", c.object(&[("dialLoad", dial.clone())]))
                    .unwrap();
                c.set(me.clone(), "world", c.object(&[("saveKol", N(save_kol))]))
                    .unwrap();
                (me, dial)
            };
            let (me_n, dial_n) = build(&c_n);
            let (me_l, dial_l) = build(&c_l);
            let got = main_menu_main_load_off(&c_n, me_n.clone(), &[]);
            let exp = call_legacy(&c_l, "MainMenu", "mainLoadOff", me_l.clone(), &[]);
            assert_same_result(&got, &exp, label);
            assert_same_prop(&c_n, &me_n, &c_l, &me_l, "animOn", label);
            assert_same_tree(
                &c_n,
                &dial_n,
                &c_l,
                &dial_l,
                &["butCancel", "butFile", "slot0", "slot1", "slot2"],
                label,
            );
        }
    }

    #[test]
    fn main_menu_select_handler_parity() {
        let (c_n, c_l) = new_recording_pair();
        let build = |c: &Runtime| {
            let me = c.instance("MainMenu");
            c.set(me.clone(), "file", c.instance("FileReference"))
                .unwrap();
            me
        };
        let me_n = build(&c_n);
        let me_l = build(&c_l);
        take_host_log();
        let got = main_menu_select_handler(&c_n, me_n, &[Null]);
        let log_n = take_host_log();
        let exp = call_legacy(&c_l, "MainMenu", "selectHandler", me_l, &[Null]);
        let log_l = take_host_log();
        assert_same_result(&got, &exp, "selectHandler");
        assert_eq!(log_n, log_l);
        assert_eq!(log_n, vec!["FileReference.load([])"]);
    }

    #[test]
    fn main_menu_main_new_off_parity() {
        for (label, has_cancel, extra_ok_listener, kol_difs) in [
            ("standard single ok listener", true, false, 3.0),
            ("extra ok listener triggers dif loop", true, true, 2.0),
            ("extra ok listener with zero difs", false, true, 0.0),
            ("no listeners", false, false, 2.0),
        ] {
            let (c_n, c_l) = new_pair();
            let build = |c: &Runtime| {
                let me = c.instance("MainMenu");
                c.set(me.clone(), "animOn", B(false)).unwrap();
                c.set(me.clone(), "kolDifs", N(kol_difs)).unwrap();
                for key in [
                    "funNewCancel",
                    "funNewOk",
                    "funNewVid",
                    "funNewDif",
                    "infoMode",
                ] {
                    c.set(me.clone(), key, s(key)).unwrap();
                }
                let dial = c.object(&[("visible", B(true))]);
                let but_cancel = c.instance("MovieClip");
                let but_ok = c.instance("MovieClip");
                let but_vid = c.instance("MovieClip");
                if has_cancel {
                    c.call(
                        but_cancel.clone(),
                        "addEventListener",
                        vec![s("click"), s("funNewCancel")],
                    )
                    .unwrap();
                }
                c.call(
                    but_ok.clone(),
                    "addEventListener",
                    vec![s("click"), s("funNewOk")],
                )
                .unwrap();
                if extra_ok_listener {
                    c.call(
                        but_ok.clone(),
                        "addEventListener",
                        vec![s("click"), s("other")],
                    )
                    .unwrap();
                }
                c.call(
                    but_vid.clone(),
                    "addEventListener",
                    vec![s("click"), s("funNewVid")],
                )
                .unwrap();
                c.set(dial.clone(), "butCancel", but_cancel).unwrap();
                c.set(dial.clone(), "butOk", but_ok).unwrap();
                c.set(dial.clone(), "butVid", but_vid).unwrap();
                for i in 0..3 {
                    let dif = c.instance("MovieClip");
                    c.call(
                        dif.clone(),
                        "addEventListener",
                        vec![s("click"), s("funNewDif")],
                    )
                    .unwrap();
                    c.call(
                        dif.clone(),
                        "addEventListener",
                        vec![s("mouseOver"), s("infoMode")],
                    )
                    .unwrap();
                    c.set(dial.clone(), &format!("dif{i}"), dif).unwrap();
                }
                c.set(me.clone(), "mm", c.object(&[("dialNew", dial.clone())]))
                    .unwrap();
                (me, dial)
            };
            let (me_n, dial_n) = build(&c_n);
            let (me_l, dial_l) = build(&c_l);
            let got = main_menu_main_new_off(&c_n, me_n.clone(), &[]);
            let exp = call_legacy(&c_l, "MainMenu", "mainNewOff", me_l.clone(), &[]);
            assert_same_result(&got, &exp, label);
            assert_same_prop(&c_n, &me_n, &c_l, &me_l, "animOn", label);
            assert_same_tree(
                &c_n,
                &dial_n,
                &c_l,
                &dial_l,
                &["butCancel", "butOk", "butVid", "dif0", "dif1", "dif2"],
                label,
            );
        }
    }

    #[test]
    fn main_menu_upd_new_mode_parity() {
        for selected in [N(0.0), N(2.0), N(4.0), N(5.0), N(-1.0), N(1.5), N(f64::NAN)] {
            let (c_n, c_l) = new_pair();
            let build = |c: &Runtime| {
                let me = c.instance("MainMenu");
                c.set(me.clone(), "newGameDif", selected.clone()).unwrap();
                let dial = c.object(&[]);
                let mut fons = Vec::new();
                for i in 0..5 {
                    let fon = c.instance("MovieClip");
                    c.set(fon.clone(), "currentFrame", N(9.0)).unwrap();
                    let dif = c.object(&[("fon", fon.clone())]);
                    c.set(dial.clone(), &format!("dif{i}"), dif).unwrap();
                    fons.push(fon);
                }
                c.set(me.clone(), "mm", c.object(&[("dialNew", dial)]))
                    .unwrap();
                (me, fons)
            };
            let (me_n, fons_n) = build(&c_n);
            let (me_l, fons_l) = build(&c_l);
            let label = format!("updNewMode selected={selected:?}");
            let got = main_menu_upd_new_mode(&c_n, me_n, &[]);
            let exp = call_legacy(&c_l, "MainMenu", "updNewMode", me_l, &[]);
            assert_same_result(&got, &exp, &label);
            for i in 0..5 {
                assert_eq!(
                    snapshot_props(&c_n, &fons_n[i]),
                    snapshot_props(&c_l, &fons_l[i]),
                    "{label}: dif{i}"
                );
            }
        }
    }

    #[test]
    fn main_menu_info_mode_parity() {
        let (c_n, c_l) = new_pair();
        let build = |c: &Runtime| {
            let me = c.instance("MainMenu");
            let modeinfo = c.object(&[("htmlText", s("old"))]);
            let dial = c.object(&[("modeinfo", modeinfo.clone())]);
            c.set(me.clone(), "mm", c.object(&[("dialNew", dial)]))
                .unwrap();
            let ev = c.object(&[(
                "currentTarget",
                c.object(&[("modeinfo", c.object(&[("text", s("<b>Hard</b>"))]))]),
            )]);
            (me, ev, modeinfo)
        };
        let (me_n, ev_n, mi_n) = build(&c_n);
        let (me_l, ev_l, mi_l) = build(&c_l);
        let got = main_menu_info_mode(&c_n, me_n, &[ev_n]);
        let exp = call_legacy(&c_l, "MainMenu", "infoMode", me_l, &[ev_l]);
        assert_same_result(&got, &exp, "infoMode");
        assert_eq!(snapshot_props(&c_n, &mi_n), snapshot_props(&c_l, &mi_l));
    }

    #[test]
    fn main_menu_show_buttons_parity() {
        for flag in [B(true), B(false), N(0.0), N(1.0), s("x"), Null, U] {
            let (c_n, c_l) = new_pair();
            let build = |c: &Runtime| {
                let me = c.instance("MainMenu");
                let mm = c.object(&[]);
                for &key in MENU_VISIBILITY_KEYS {
                    c.set(mm.clone(), key, c.object(&[("visible", B(false))]))
                        .unwrap();
                }
                c.set(me.clone(), "mm", mm.clone()).unwrap();
                (me, mm)
            };
            let (me_n, mm_n) = build(&c_n);
            let (me_l, mm_l) = build(&c_l);
            let label = format!("showButtons flag={flag:?}");
            let got = main_menu_show_buttons(&c_n, me_n, std::slice::from_ref(&flag));
            let exp = call_legacy(&c_l, "MainMenu", "showButtons", me_l, &[flag]);
            assert_same_result(&got, &exp, &label);
            assert_same_tree(&c_n, &mm_n, &c_l, &mm_l, MENU_VISIBILITY_KEYS, &label);
        }
    }

    #[test]
    fn main_menu_fun_about_ok_parity() {
        let (c_n, c_l) = new_pair();
        let build = |c: &Runtime| {
            let me = c.instance("MainMenu");
            c.set(me.clone(), "funAboutOk", s("aboutCb")).unwrap();
            let but_cancel = c.instance("MovieClip");
            c.call(
                but_cancel.clone(),
                "addEventListener",
                vec![s("click"), s("aboutCb")],
            )
            .unwrap();
            let dial = c.object(&[("visible", B(true)), ("butCancel", but_cancel)]);
            c.set(me.clone(), "mm", c.object(&[("dialAbout", dial.clone())]))
                .unwrap();
            (me, dial)
        };
        let (me_n, dial_n) = build(&c_n);
        let (me_l, dial_l) = build(&c_l);
        let got = main_menu_fun_about_ok(&c_n, me_n, &[Null]);
        let exp = call_legacy(&c_l, "MainMenu", "funAboutOk", me_l, &[Null]);
        assert_same_result(&got, &exp, "funAboutOk");
        assert_same_tree(&c_n, &dial_n, &c_l, &dial_l, &["butCancel"], "funAboutOk");
    }

    #[test]
    fn main_menu_log_parity() {
        for (label, initial, entry) in [
            ("append normal", s("a; "), s("b")),
            ("empty initial", s(""), s("start")),
            ("null entry", s("x; "), Null),
            ("undef initial", U, s("y")),
            ("numeric entry", s(""), N(42.0)),
        ] {
            let (c_n, c_l) = new_pair();
            let build = |c: &Runtime| {
                let me = c.instance("MainMenu");
                let loading = c.object(&[("text", initial.clone())]);
                c.set(me.clone(), "mm", c.object(&[("loading", loading.clone())]))
                    .unwrap();
                (me, loading)
            };
            let (me_n, ld_n) = build(&c_n);
            let (me_l, ld_l) = build(&c_l);
            let got = main_menu_log(&c_n, me_n, std::slice::from_ref(&entry));
            let exp = call_legacy(&c_l, "MainMenu", "log", me_l, &[entry]);
            assert_same_result(&got, &exp, label);
            assert_same_prop(&c_n, &ld_n, &c_l, &ld_l, "text", label);
        }
    }

    #[test]
    fn world_init_langs_parity() {
        let cases: &[(&str, V, V, &str)] = &[
            (
                "defaults true with matching config",
                B(true),
                s("en"),
                "<all/>",
            ),
            (
                "defaults false with fallback to langDef",
                B(false),
                s("missing"),
                "<all default='ru'><lang id='ru' file='r.xml'>RU</lang><lang id='de' file='d.xml'>DE</lang></all>",
            ),
            (
                "defaults false with off attribute",
                B(false),
                Null,
                "<all default='en'><lang id='en' file='e.xml'>EN</lang><lang id='fr' file='f.xml' off='1'>FR</lang></all>",
            ),
        ];
        for (label, use_defaults, cfg_lang, xml_src) in cases {
            let (c_n, c_l) = new_recording_pair();
            let build = |c: &Runtime| {
                let me = c.instance("World");
                c.set(c.class("Capabilities"), "language", s("ru")).unwrap();
                c.set(
                    me.clone(),
                    "configObj",
                    c.object(&[("data", c.object(&[("language", cfg_lang.clone())]))]),
                )
                .unwrap();
                c.set(me.clone(), "langDef", s("ru")).unwrap();
                c.set(me.clone(), "kolLangs", N(0.0)).unwrap();
                c.set(me.clone(), "langsXML", c.xml(xml_src).unwrap())
                    .unwrap();
                me
            };
            let me_n = build(&c_n);
            let me_l = build(&c_l);
            take_host_log();
            let got = world_init_langs(&c_n, me_n.clone(), std::slice::from_ref(use_defaults));
            let log_n = take_host_log();
            let exp = call_legacy(
                &c_l,
                "World",
                "initLangs",
                me_l.clone(),
                std::slice::from_ref(use_defaults),
            );
            let log_l = take_host_log();

            assert_same_result(&got, &exp, label);
            assert_eq!(log_n, log_l, "{label}: host log");
            assert_same_prop(&c_n, &me_n, &c_l, &me_l, "lang", label);
            assert_same_prop(&c_n, &me_n, &c_l, &me_l, "langDef", label);
            assert_same_prop(&c_n, &me_n, &c_l, &me_l, "kolLangs", label);
            let tld_n = c_n.get(me_n.clone(), "tld").unwrap();
            let tld_l = c_l.get(me_l.clone(), "tld").unwrap();
            assert_eq!(snapshot_props(&c_n, &tld_n), snapshot_props(&c_l, &tld_l));
            let tl_n = c_n.get(me_n.clone(), "tl").unwrap();
            let tl_l = c_l.get(me_l.clone(), "tl").unwrap();
            assert_eq!(snapshot_props(&c_n, &tl_n), snapshot_props(&c_l, &tl_l));
            let langs_n = c_n.get(me_n, "langs").unwrap();
            let langs_l = c_l.get(me_l, "langs").unwrap();
            assert_eq!(
                snapshot_props(&c_n, &langs_n),
                snapshot_props(&c_l, &langs_l),
                "{label}: langs snapshot"
            );
            for (k, _) in snapshot_props(&c_n, &langs_n) {
                let en = c_n.get(langs_n.clone(), &k).unwrap();
                let el = c_l.get(langs_l.clone(), &k).unwrap();
                assert_eq!(
                    snapshot_props(&c_n, &en),
                    snapshot_props(&c_l, &el),
                    "{label}: langs[{k}]"
                );
            }
        }
    }

    #[test]
    fn world_texts_load_ok_parity() {
        for (label, tl_loaded, tl_err, tld_loaded) in [
            ("primary loaded", true, false, false),
            ("error fallback loaded", false, true, true),
            ("error fallback not loaded", false, true, false),
            ("both flags true", true, true, true),
            ("neither ready", false, false, false),
        ] {
            let (c_n, c_l) = new_pair();
            let build = |c: &Runtime| {
                let me = c.instance("World");
                c.set(me.clone(), "lang", s("en")).unwrap();
                c.set(me.clone(), "langDef", s("ru")).unwrap();
                c.set(me.clone(), "textLoaded", B(false)).unwrap();
                c.set(me.clone(), "textLoadErr", B(false)).unwrap();
                c.set(c.class("Res"), "d", s("init")).unwrap();
                c.set(
                    me.clone(),
                    "tl",
                    c.object(&[
                        ("loaded", B(tl_loaded)),
                        ("errLoad", B(tl_err)),
                        ("d", s("tl_dict")),
                    ]),
                )
                .unwrap();
                c.set(
                    me.clone(),
                    "tld",
                    c.object(&[("loaded", B(tld_loaded)), ("d", s("tld_dict"))]),
                )
                .unwrap();
                me
            };
            let me_n = build(&c_n);
            let me_l = build(&c_l);
            let got = world_texts_load_ok(&c_n, me_n.clone(), &[]);
            let exp = call_legacy(&c_l, "World", "textsLoadOk", me_l.clone(), &[]);
            assert_same_result(&got, &exp, label);
            for key in ["lang", "textLoaded", "textLoadErr"] {
                assert_same_prop(&c_n, &me_n, &c_l, &me_l, key, label);
            }
            assert_same_prop(&c_n, &c_n.class("Res"), &c_l, &c_l.class("Res"), "d", label);
        }
    }

    #[test]
    fn world_rooms_load_ok_parity() {
        for (label, rooms_load, kol_lands, loaded) in [
            ("roomsLoad false short-circuits", false, N(5.0), 0.0),
            ("intermediate batch", true, N(3.0), 1.0),
            ("final batch", true, N(3.0), 2.0),
            ("string kolLands match", true, s("2"), 1.0),
            ("nan kolLands", true, N(f64::NAN), 0.0),
        ] {
            let (c_n, c_l) = new_pair();
            let build = |c: &Runtime| {
                let me = c.instance("World");
                c.set(me.clone(), "roomsLoad", B(rooms_load)).unwrap();
                c.set(me.clone(), "kolLands", kol_lands.clone()).unwrap();
                c.set(me.clone(), "kolLandsLoaded", N(loaded)).unwrap();
                c.set(me.clone(), "allLandsLoaded", B(false)).unwrap();
                me
            };
            let me_n = build(&c_n);
            let me_l = build(&c_l);
            let got = world_rooms_load_ok(&c_n, me_n.clone(), &[]);
            let exp = call_legacy(&c_l, "World", "roomsLoadOk", me_l.clone(), &[]);
            assert_same_result(&got, &exp, label);
            assert_same_prop(&c_n, &me_n, &c_l, &me_l, "kolLandsLoaded", label);
            assert_same_prop(&c_n, &me_n, &c_l, &me_l, "allLandsLoaded", label);
        }
    }

    #[test]
    fn world_consol_on_off_parity() {
        for initial in [false, true] {
            let (c_n, c_l) = new_pair();
            let build = |c: &Runtime| {
                let me = c.instance("World");
                let input = c.object(&[("name", s("consoleInput"))]);
                let vis = c.object(&[("visible", B(initial)), ("input", input)]);
                let stage = c.object(&[("focus", Null)]);
                c.set(me.clone(), "onConsol", B(initial)).unwrap();
                c.set(me.clone(), "consol", c.object(&[("vis", vis.clone())]))
                    .unwrap();
                c.set(me.clone(), "swfStage", stage.clone()).unwrap();
                (me, vis, stage)
            };
            let (me_n, vis_n, stage_n) = build(&c_n);
            let (me_l, vis_l, stage_l) = build(&c_l);
            let label = format!("consolOnOff initial={initial}");
            let got = world_consol_on_off(&c_n, me_n.clone(), &[]);
            let exp = call_legacy(&c_l, "World", "consolOnOff", me_l.clone(), &[]);
            assert_same_result(&got, &exp, &label);
            assert_same_prop(&c_n, &me_n, &c_l, &me_l, "onConsol", &label);
            assert_same_prop(&c_n, &vis_n, &c_l, &vis_l, "visible", &label);
            assert_eq!(
                c_n.get(stage_n, "focus").unwrap() != Null,
                c_l.get(stage_l, "focus").unwrap() != Null,
                "{label}: focus set"
            );
        }
    }

    #[test]
    fn world_cur_parity() {
        type CurCase = (&'static str, Vec<V>, bool, bool, bool, f64, f64, V);
        let cases: &[CurCase] = &[
            (
                "sysCur returns early",
                vec![s("aim")],
                true,
                false,
                false,
                -1.0,
                0.0,
                s("old"),
            ),
            (
                "default arg arrow",
                vec![],
                false,
                false,
                false,
                -1.0,
                0.0,
                s("old"),
            ),
            (
                "pip active forces arrow",
                vec![s("aim")],
                false,
                true,
                false,
                -1.0,
                5.0,
                s("old"),
            ),
            (
                "stand active forces arrow",
                vec![s("aim")],
                false,
                false,
                true,
                -1.0,
                5.0,
                s("old"),
            ),
            (
                "comLoad >= 0 forces arrow",
                vec![s("aim")],
                false,
                false,
                false,
                0.0,
                5.0,
                s("old"),
            ),
            (
                "battle forces combat",
                vec![s("aim")],
                false,
                false,
                false,
                -1.0,
                3.0,
                s("old"),
            ),
            (
                "unchanged cursor skips show",
                vec![s("aim")],
                false,
                false,
                false,
                -1.0,
                0.0,
                s("aim"),
            ),
            (
                "null arg",
                vec![Null],
                false,
                false,
                false,
                -1.0,
                0.0,
                s("old"),
            ),
        ];
        for (label, args, sys, pip, stand, com_load, t_battle, ccur) in cases {
            let (c_n, c_l) = new_recording_pair();
            let build = |c: &Runtime| {
                let me = c.instance("World");
                c.set(me.clone(), "sysCur", B(*sys)).unwrap();
                c.set(me.clone(), "pip", c.object(&[("active", B(*pip))]))
                    .unwrap();
                c.set(me.clone(), "stand", c.object(&[("active", B(*stand))]))
                    .unwrap();
                c.set(me.clone(), "comLoad", N(*com_load)).unwrap();
                c.set(me.clone(), "t_battle", N(*t_battle)).unwrap();
                c.set(me.clone(), "ccur", ccur.clone()).unwrap();
                c.set(c.class("Mouse"), "cursor", s("initial")).unwrap();
                me
            };
            let me_n = build(&c_n);
            let me_l = build(&c_l);
            take_host_log();
            let got = world_cur(&c_n, me_n.clone(), args);
            let log_n = take_host_log();
            let exp = call_legacy(&c_l, "World", "cur", me_l.clone(), args);
            let log_l = take_host_log();
            assert_same_result(&got, &exp, label);
            assert_eq!(log_n, log_l, "{label}: host log");
            assert_same_prop(&c_n, &me_n, &c_l, &me_l, "ccur", label);
            assert_same_prop(
                &c_n,
                &c_n.class("Mouse"),
                &c_l,
                &c_l.class("Mouse"),
                "cursor",
                label,
            );
        }
    }

    #[test]
    fn world_quake_parity() {
        for (label, sky, quake_cam, qx, qy, args) in [
            ("sky skips", true, true, 1.0, 1.0, vec![N(5.0), N(5.0)]),
            (
                "disabled skips",
                false,
                false,
                1.0,
                1.0,
                vec![N(5.0), N(5.0)],
            ),
            ("normal add", false, true, 2.0, -3.0, vec![N(4.0), N(-5.0)]),
            (
                "clamp positive",
                false,
                true,
                15.0,
                18.0,
                vec![N(10.0), N(10.0)],
            ),
            (
                "clamp negative",
                false,
                true,
                -15.0,
                -18.0,
                vec![N(-10.0), N(-10.0)],
            ),
            ("missing args produce NaN", false, true, 1.0, 2.0, vec![]),
        ] {
            let (c_n, c_l) = new_pair();
            let build = |c: &Runtime| {
                let me = c.instance("World");
                let cam = c.object(&[("quakeX", N(qx)), ("quakeY", N(qy))]);
                c.set(me.clone(), "loc", c.object(&[("sky", B(sky))]))
                    .unwrap();
                c.set(me.clone(), "quakeCam", B(quake_cam)).unwrap();
                c.set(me.clone(), "cam", cam.clone()).unwrap();
                (me, cam)
            };
            let (me_n, cam_n) = build(&c_n);
            let (me_l, cam_l) = build(&c_l);
            let got = world_quake(&c_n, me_n, &args);
            let exp = call_legacy(&c_l, "World", "quake", me_l, &args);
            assert_same_result(&got, &exp, label);
            assert_same_prop(&c_n, &cam_n, &c_l, &cam_l, "quakeX", label);
            assert_same_prop(&c_n, &cam_n, &c_l, &cam_l, "quakeY", label);
        }
    }

    #[test]
    fn world_possibly_out_parity() {
        for (label, t_battle, has_loc, t_alarm, loc_t) in [
            ("battle blocks", 1.0, false, 0.0, 0.0),
            ("alarm blocks", 0.0, true, 2.0, 0.0),
            ("null loc falls through", 0.0, false, 0.0, 50.0),
            ("loc_t > 120 returns 1", 0.0, true, 0.0, 121.0),
            ("loc_t == 120 returns 0", 0.0, true, 0.0, 120.0),
            ("nan values return 0", f64::NAN, true, f64::NAN, f64::NAN),
        ] {
            let (c_n, c_l) = new_pair();
            let build = |c: &Runtime| {
                let me = c.instance("World");
                c.set(me.clone(), "t_battle", N(t_battle)).unwrap();
                let loc = if has_loc {
                    c.object(&[("t_alarm", N(t_alarm))])
                } else {
                    Null
                };
                c.set(me.clone(), "loc", loc).unwrap();
                c.set(me.clone(), "land", c.object(&[("loc_t", N(loc_t))]))
                    .unwrap();
                me
            };
            let me_n = build(&c_n);
            let me_l = build(&c_l);
            let got = world_possibly_out(&c_n, me_n, &[]);
            let exp = call_legacy(&c_l, "World", "possiblyOut", me_l, &[]);
            assert_same_result(&got, &exp, label);
        }
    }

    #[test]
    fn world_time_metr_parity() {
        for (label, args, d1) in [
            ("omitted label", vec![], 10.0),
            ("null label", vec![Null], 10.0),
            ("undef label", vec![U], 10.0),
            ("with label", vec![s("frame")], 10.0),
        ] {
            let (c_n, c_l) = new_pair();
            let build = |c: &Runtime| {
                let me = c.instance("World");
                c.set(me.clone(), "d1", N(d1)).unwrap();
                c.set(me.clone(), "d2", N(-1.0)).unwrap();
                me
            };
            let me_n = build(&c_n);
            let me_l = build(&c_l);
            let got = world_time_metr(&c_n, me_n.clone(), &args);
            let exp = call_legacy(&c_l, "World", "time___metr", me_l.clone(), &args);
            assert_same_result(&got, &exp, label);
            assert_same_prop(&c_n, &me_n, &c_l, &me_l, "d1", label);
            assert_same_prop(&c_n, &me_n, &c_l, &me_l, "d2", label);
        }
    }

    #[test]
    fn world_gc_and_load_screen_helpers_parity() {
        // World.gc
        let (c_n, c_l) = new_recording_pair();
        take_host_log();
        let got = world_gc(&c_n, c_n.instance("World"), &[]);
        let log_n = take_host_log();
        let exp = call_legacy(&c_l, "World", "gc", c_l.instance("World"), &[]);
        let log_l = take_host_log();
        assert_same_result(&got, &exp, "gc");
        assert_eq!(log_n, log_l);
        assert_eq!(
            log_n,
            vec!["System.pauseForGCIfCollectionImminent([N(0.25)])"]
        );

        // World.getLoadScreen
        let (c_n, c_l) = new_pair();
        let got = world_get_load_screen(&c_n, c_n.instance("World"), &[]);
        let exp = call_legacy(&c_l, "World", "getLoadScreen", c_l.instance("World"), &[]);
        assert_same_result(&got, &exp, "getLoadScreen");

        // World.waitLoadClick
        let (c_n, c_l) = new_recording_pair();
        let build_wait = |c: &Runtime| {
            let me = c.instance("World");
            let lmb = c.instance("MovieClip");
            c.set(lmb.clone(), "visible", B(false)).unwrap();
            let story = c.object(&[("lmb", lmb.clone())]);
            c.set(me.clone(), "vwait", c.object(&[("story", story)]))
                .unwrap();
            (me, lmb)
        };
        let (me_n, lmb_n) = build_wait(&c_n);
        let (me_l, lmb_l) = build_wait(&c_l);
        take_host_log();
        let got = world_wait_load_click(&c_n, me_n, &[]);
        let log_n = take_host_log();
        let exp = call_legacy(&c_l, "World", "waitLoadClick", me_l, &[]);
        let log_l = take_host_log();
        assert_same_result(&got, &exp, "waitLoadClick");
        assert_eq!(log_n, log_l);
        assert_same_prop(&c_n, &lmb_n, &c_l, &lmb_l, "visible", "waitLoadClick");

        // World.offLoadScreen
        let (c_n, c_l) = new_recording_pair();
        let build_off = |c: &Runtime| {
            let me = c.instance("World");
            c.set(me.clone(), "clickReq", N(3.0)).unwrap();
            let lmb = c.instance("MovieClip");
            c.set(lmb.clone(), "visible", B(true)).unwrap();
            let story = c.object(&[("visible", B(true)), ("lmb", lmb.clone())]);
            let skill = c.object(&[("visible", B(false))]);
            let progres = c.object(&[("visible", B(false))]);
            let vwait = c.object(&[
                ("visible", B(true)),
                ("story", story),
                ("skill", skill),
                ("progres", progres),
            ]);
            c.set(me.clone(), "vwait", vwait.clone()).unwrap();
            (me, vwait)
        };
        let (me_n, vw_n) = build_off(&c_n);
        let (me_l, vw_l) = build_off(&c_l);
        take_host_log();
        let got = world_off_load_screen(&c_n, me_n.clone(), &[]);
        let log_n = take_host_log();
        let exp = call_legacy(&c_l, "World", "offLoadScreen", me_l.clone(), &[]);
        let log_l = take_host_log();
        assert_same_result(&got, &exp, "offLoadScreen");
        assert_eq!(log_n, log_l);
        assert_same_prop(&c_n, &me_n, &c_l, &me_l, "clickReq", "offLoadScreen");
        assert_same_tree(
            &c_n,
            &vw_n,
            &c_l,
            &vw_l,
            &["story", "skill", "progres"],
            "offLoadScreen",
        );
        let lmb_n = c_n.get(c_n.get(vw_n, "story").unwrap(), "lmb").unwrap();
        let lmb_l = c_l.get(c_l.get(vw_l, "story").unwrap(), "lmb").unwrap();
        assert_eq!(snapshot_props(&c_n, &lmb_n), snapshot_props(&c_l, &lmb_l));
    }

    #[test]
    fn world_get_save_parity() {
        for (label, args) in [
            ("valid SharedObject slot 0", vec![N(0.0)]),
            ("SharedObject non-object data slot 1", vec![N(1.0)]),
            ("non-SharedObject slot 2", vec![N(2.0)]),
            ("missing slot 9", vec![N(9.0)]),
            ("omitted arg defaults to 0", vec![]),
            ("nan arg defaults to 0", vec![N(f64::NAN)]),
            ("float truncates to 1", vec![N(1.9)]),
        ] {
            let (c_n, c_l) = new_pair();
            let build = |c: &Runtime| {
                let me = c.instance("World");
                let so0 = c.instance("SharedObject");
                let data0 = c.object(&[("hp", N(100.0))]);
                c.set(so0.clone(), "data", data0.clone()).unwrap();
                let so1 = c.instance("SharedObject");
                c.set(so1.clone(), "data", s("not_an_object")).unwrap();
                let other = c.object(&[("data", c.object(&[]))]);
                let arr = c.array(vec![so0, so1, other]);
                c.set(me.clone(), "saveArr", arr).unwrap();
                (me, data0)
            };
            let (me_n, data0_n) = build(&c_n);
            let (me_l, data0_l) = build(&c_l);
            let got = world_get_save(&c_n, me_n, &args);
            let exp = call_legacy(&c_l, "World", "getSave", me_l, &args);
            match (&got, &exp) {
                (Ok(V::Id(_)), Ok(V::Id(_))) => {
                    assert_eq!(
                        snapshot_props(&c_n, got.as_ref().unwrap()),
                        snapshot_props(&c_l, exp.as_ref().unwrap()),
                        "{label}: object snapshot"
                    );
                    assert_eq!(
                        got.as_ref().unwrap() == &data0_n,
                        exp.as_ref().unwrap() == &data0_l,
                        "{label}: identity"
                    );
                }
                _ => assert_same_result(&got, &exp, label),
            }
        }
    }
}
