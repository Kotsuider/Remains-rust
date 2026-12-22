//! Rewritten static resource lookup, formatting, and sound helpers (migrated from `generated::block_16`).

use crate::native::{
    arg, arg_bool, arg_i32, arg_num, as_instance, get_bool, get_num, is_instance, is_nullish,
    set_prop, to_i32,
};
use crate::{Flow, Result, Runtime, V, V::*, s};

// ---------------------------------------------------------------------------
// Pure typed helpers
// ---------------------------------------------------------------------------

/// Resolve a `#male|female#` gender marker inside a dialogue line, preserving AS3 edge semantics.
///
/// Matches `Runtime::builtin("indexOf" | "lastIndexOf" | "substring")` exactly, including
/// UTF-16 index math and `"undefined"` when the second alternative is missing.
pub(crate) fn resolve_gender_marker(text: &str, male: bool) -> String {
    let Some(byte_start) = text.find('#') else {
        return text.to_owned();
    };
    let byte_end = text.rfind('#').unwrap_or(byte_start);
    let n1 = text[..byte_start].encode_utf16().count();
    let n2 = text[..byte_end].encode_utf16().count();
    let chars: Vec<char> = text.chars().collect();
    let len = chars.len();
    let (sub_start, sub_end) = {
        let a = (n1 + 1).min(len);
        let b = n2.min(len);
        if a <= b { (a, b) } else { (b, a) }
    };
    let inner: String = chars[sub_start..sub_end].iter().collect();
    let picked = inner
        .split('|')
        .nth(usize::from(!male))
        .unwrap_or("undefined");
    let prefix: String = chars[..n1.min(len)].iter().collect();
    let suffix: String = chars[(n2 + 1).min(len)..].iter().collect();
    format!("{prefix}{picked}{suffix}")
}

/// Replace all `@lp` placeholders with the player character name.
#[inline]
pub(crate) fn replace_lp_name(text: &str, player_name: &str) -> String {
    text.replace("@lp", player_name)
}

/// Format calendar date fields as `YYYY.MM.DD  H:MM` (two spaces before hour, unpadded hour).
#[inline]
pub(crate) fn format_date_parts(
    year: i64,
    month0: i64,
    day: i64,
    hours: i64,
    minutes: i64,
) -> String {
    let month = month0 + 1;
    let m_pad = if month0 >= 9 { "" } else { "0" };
    let d_pad = if day >= 10 { "" } else { "0" };
    let min_pad = if minutes >= 10 { "" } else { "0" };
    format!("{year}.{m_pad}{month}.{d_pad}{day}  {hours}:{min_pad}{minutes}")
}

/// Convert a Unix timestamp in milliseconds to `YYYY.MM.DD  H:MM`, matching `Runtime::create("Date")`.
pub(crate) fn format_timestamp_ms(ms: f64) -> String {
    let dt = (ms / 60_000.0).floor() as i64;
    let days = dt.div_euclid(1440) + 719_468;
    let era = days.div_euclid(146_097);
    let d = days.rem_euclid(146_097);
    let y = (d - d / 1460 + d / 36_524 - d / 146_096) / 365;
    let day_of_year = d - 365 * y - y / 4 + y / 100;
    let m = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * m + 2) / 5 + 1;
    let full_year = y + era * 400 + i64::from(m >= 10);
    let month0 = (m + 2) % 12;
    let hours = dt.div_euclid(60).rem_euclid(24);
    let minutes = dt.rem_euclid(60);
    format_date_parts(full_year, month0, day, hours, minutes)
}

/// Format a number to at most one decimal place using AS3 `Math.round` and `int` truncation.
///
/// Preserves the original AS3 quirk where negative values in `(-1, 0)` drop the minus sign
/// (`Math.ceil(-0.3)` becomes `0`).
pub(crate) fn format_one_decimal(value: f64) -> String {
    let scaled = to_i32((value * 10.0 + 0.5).floor());
    let scaled_f = f64::from(scaled);
    let rem = scaled_f % 10.0;
    if rem == 0.0 {
        let exact = scaled_f / 10.0;
        let normalized = if exact == 0.0 { 0.0 } else { exact };
        return format!("{normalized}");
    }
    let (whole_raw, frac) = if value < 0.0 {
        ((scaled_f / 10.0).ceil(), rem.abs())
    } else {
        ((scaled_f / 10.0).floor(), rem)
    };
    let whole = if whole_raw == 0.0 { 0.0 } else { whole_raw };
    format!("{whole}.{frac}")
}

/// Convert CRLF line endings into HTML `<br>` tags.
#[inline]
pub(crate) fn format_line_breaks(text: &str) -> String {
    text.replace("\r\n", "<br>")
}

/// Format elapsed milliseconds as `H:MM:SS`, matching AS3 `Math.round` and `int` padding quirks.
pub(crate) fn format_game_time(ms: f64) -> String {
    let total_sec = to_i32((ms / 1000.0 + 0.5).floor());
    let sec_f = f64::from(total_sec);
    let hours = to_i32((sec_f / 3600.0).floor());
    let minutes = to_i32(((sec_f - f64::from(hours) * 3600.0) / 60.0).floor());
    let seconds = to_i32(sec_f % 60.0);
    let m_pad = if minutes < 10 { "0" } else { "" };
    let s_pad = if seconds < 10 { "0" } else { "" };
    format!("{hours}:{m_pad}{minutes}:{s_pad}{seconds}")
}

/// Wrap each character of `text` in `<span class='...'>`, cycling through up to 6 color classes.
pub(crate) fn format_rainbow_html(text: &str, colors: &[String]) -> String {
    let utf16_len = text.encode_utf16().count();
    if utf16_len == 0 || colors.is_empty() {
        return String::new();
    }
    let cycle = colors.len().min(6);
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(utf16_len * 28);
    let mut col = 0;
    for i in 0..utf16_len {
        out.push_str("<span class='");
        out.push_str(&colors[col]);
        out.push_str("'>");
        if let Some(&ch) = chars.get(i) {
            out.push(ch);
        }
        out.push_str("</span>");
        col += 1;
        if col >= cycle {
            col = 0;
        }
    }
    out
}

/// Compute fixed-screen stereo pan for `Snd.pan(x)`.
#[inline]
pub(crate) fn compute_pan(x: f64) -> f64 {
    (x - 250.0) / 500.0
}

/// Extract the substring after the last `'/'`, or return the entire string if none exists.
#[inline]
pub(crate) fn basename_after_slash(url: &str) -> String {
    match url.rfind('/') {
        Some(pos) => url[pos + 1..].to_owned(),
        None => url.to_owned(),
    }
}

/// Compute spatial stereo pan for `Snd.ps`, treating `x == -1000.0` as centered (`0.0`).
#[inline]
pub(crate) fn compute_spatial_pan(x: f64, center_x: f64, width_x: f64) -> f64 {
    if x == -1000.0 {
        0.0
    } else {
        (x - center_x) / width_x
    }
}

/// Compute jittered playback volume scaled to `[0.9, 1.0)` of `vol * global_vol`.
#[inline]
pub(crate) fn compute_jittered_volume(vol: f64, global_vol: f64, rand01: f64) -> f64 {
    (vol * global_vol) * (rand01 * 0.1 + 0.9)
}

// ---------------------------------------------------------------------------
// Internal runtime helpers
// ---------------------------------------------------------------------------

#[inline]
fn xml_list_len(c: &Runtime, list: &V) -> Result<f64> {
    Ok(c.num(c.call(list.clone(), "length", vec![])?))
}

#[inline]
fn xml_has_attr_id(c: &Runtime, list: V, id: &V) -> Result<bool> {
    for candidate in c.items(list, true)? {
        if c.equal(c.get(candidate, "@id")?, id.clone()) {
            return Ok(true);
        }
    }
    Ok(false)
}

#[inline]
fn find_xml_by_id(c: &Runtime, list: V, id: &V) -> Result<Option<V>> {
    for candidate in c.items(list, true)? {
        if c.equal(c.get(candidate.clone(), "@id")?, id.clone()) {
            return Ok(Some(candidate));
        }
    }
    Ok(None)
}

#[inline]
fn find_xml_by_id_and_act(c: &Runtime, list: V, id: &V, act: &V) -> Result<Option<V>> {
    for candidate in c.items(list, true)? {
        if c.equal(c.get(candidate.clone(), "@id")?, id.clone())
            && c.equal(c.get(candidate.clone(), "@act")?, act.clone())
        {
            return Ok(Some(candidate));
        }
    }
    Ok(None)
}

#[inline]
fn lookup_class_or_err(c: &Runtime, id: V) -> Result<V> {
    let raw = c.global("getDefinitionByName", vec![id])?;
    Ok(as_instance(c, &raw, "Class"))
}

// ---------------------------------------------------------------------------
// Res static methods
// ---------------------------------------------------------------------------

// @as3 ported fe.Res.istxt | Check whether a text entry with the given type and id exists in `Res.d` or `Res.e`.
pub(crate) fn res_istxt(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let tip = c.coerce(arg(args, 0), "String");
    let id = c.coerce(arg(args, 1), "String");
    let res = c.class("Res");
    let tag = c.text(c.get(c.get(res.clone(), "clob")?, &c.text(tip))?);
    let primary = c.get(c.get(res.clone(), "d")?, &tag)?;
    if xml_has_attr_id(c, primary, &id)? {
        return Ok(B(true));
    }
    let secondary = c.get(c.get(res, "e")?, &tag)?;
    Ok(B(xml_has_attr_id(c, secondary, &id)?))
}

// @as3 ported fe.Res.advText | Return the advice string at the requested index, or `""` if missing.
pub(crate) fn res_adv_text(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let idx = arg_i32(c, args, 0, 0);
    let advice = c.get(c.get(c.get(c.class("Res"), "d")?, "advice")?, "0")?;
    let raw = c.coerce(c.get(c.get(advice, "a")?, &idx.to_string())?, "String");
    if is_nullish(&raw) { Ok(s("")) } else { Ok(raw) }
}

// @as3 ported fe.Res.repText | Pick a random dialogue replica line, apply profanity/gender filters, and substitute `@lp`.
pub(crate) fn res_rep_text(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let id = c.coerce(arg(args, 0), "String");
    let act = c.coerce(arg(args, 1), "String");
    let male = arg_bool(c, args, 2, true);

    let reps = c.get(
        c.get(c.get(c.get(c.class("Res"), "d")?, "replic")?, "0")?,
        "rep",
    )?;
    let Some(group) = find_xml_by_id_and_act(c, reps, &id, &act)? else {
        return Ok(s(""));
    };
    let lines = c.get(group, "r")?;
    let count = xml_list_len(c, &lines)?;
    if count == 0.0 {
        return Ok(s(""));
    }

    let picked_idx = to_i32((c.random() * count).floor());
    let picked_key = picked_idx.to_string();
    let world = c.get(c.class("World"), "w")?;
    if get_bool(c, &world, "matFilter")? {
        let entry = c.get(lines.clone(), &picked_key)?;
        if xml_list_len(c, &c.get(entry, "@m")?)? != 0.0 {
            return Ok(s(""));
        }
    }

    let raw = c.coerce(c.get(lines, &picked_key)?, "String");
    if is_nullish(&raw) {
        return Err(Flow::Error("missing receiver for indexOf".into()));
    }
    let filtered = resolve_gender_marker(&c.text(raw), male);
    let pers_name = c.text(c.get(c.get(world, "pers")?, "persName")?);
    Ok(S(replace_lp_name(&filtered, &pers_name)))
}

// @as3 ported fe.Res.namesArr | Return an array of name strings for the given `<name id="...">` entry, or `null`.
pub(crate) fn res_names_arr(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let id = c.coerce(arg(args, 0), "String");
    let names = c.get(c.get(c.class("Res"), "d")?, "names")?;
    if xml_list_len(c, &names)? == 0.0 {
        return Ok(Null);
    }
    let entries = c.get(c.get(names, "0")?, "name")?;
    let Some(group) = find_xml_by_id(c, entries, &id)? else {
        return Ok(Null);
    };
    let items = c.items(c.get(group, "r")?, true)?;
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        if is_nullish(&item) {
            return Err(Flow::Error("missing receiver for toString".into()));
        }
        out.push(S(c.text(item)));
    }
    Ok(c.array(out))
}

// @as3 ported fe.Res.lpName | Replace all `@lp` tokens with the current player character name.
pub(crate) fn res_lp_name(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let raw = c.coerce(arg(args, 0), "String");
    if is_nullish(&raw) {
        return Err(Flow::Error("missing receiver for replace".into()));
    }
    let pers_name = c.text(c.get(c.get(c.get(c.class("World"), "w")?, "pers")?, "persName")?);
    Ok(S(replace_lp_name(&c.text(raw), &pers_name)))
}

// @as3 ported fe.Res.getDate | Format a millisecond Unix timestamp as `YYYY.MM.DD  H:MM`.
pub(crate) fn res_get_date(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let ms = arg_num(c, args, 0, f64::NAN);
    Ok(S(format_timestamp_ms(
        ms + f64::from(c.local_offset_minutes.get()) * 60_000.0,
    )))
}

// @as3 ported fe.Res.numb | Format a number rounded to one decimal place (omitting `.0`).
pub(crate) fn res_numb(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let value = arg_num(c, args, 0, f64::NAN);
    Ok(S(format_one_decimal(value)))
}

// @as3 ported fe.Res.formatText | Replace CRLF sequences with HTML `<br>` tags.
pub(crate) fn res_format_text(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let raw = c.coerce(arg(args, 0), "String");
    if is_nullish(&raw) {
        return Err(Flow::Error("missing receiver for replace".into()));
    }
    Ok(S(format_line_breaks(&c.text(raw))))
}

// @as3 ported fe.Res.gameTime | Format elapsed milliseconds as `H:MM:SS`.
pub(crate) fn res_game_time(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let ms = arg_num(c, args, 0, f64::NAN);
    Ok(S(format_game_time(ms)))
}

// @as3 ported fe.Res.rainbow | Wrap each character of a string in cycling rainbow `<span>` tags.
pub(crate) fn res_rainbow(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let raw = c.coerce(arg(args, 0), "String");
    if is_nullish(&raw) {
        return Err(Flow::Error("missing receiver for length".into()));
    }
    let text = c.text(raw);
    let utf16_len = text.encode_utf16().count();
    if utf16_len == 0 {
        return Ok(s(""));
    }
    let needed = utf16_len.min(6);
    let palette_arr = c.get(c.class("Res"), "rainbowcol")?;
    let mut colors = Vec::with_capacity(needed);
    for idx in 0..needed {
        colors.push(c.text(c.get(palette_arr.clone(), &idx.to_string())?));
    }
    Ok(S(format_rainbow_html(&text, &colors)))
}

// @as3 ported fe.Res.getVis | Resolve a visual class by name (with fallback) and instantiate it.
pub(crate) fn res_get_vis(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let id = c.coerce(arg(args, 0), "String");
    let default_cls = args.get(1).cloned().unwrap_or(Null);
    let cls = match lookup_class_or_err(c, id) {
        Ok(found) => found,
        Err(Flow::Error(_)) => default_cls,
        Err(other) => return Err(other),
    };
    if c.truth(cls.clone()) {
        c.create(&c.class_name(cls), vec![])
    } else {
        Ok(Null)
    }
}

// @as3 ported fe.Res.getClass | Resolve a class by primary name, optional secondary name, or fallback class.
pub(crate) fn res_get_class(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let id1 = c.coerce(arg(args, 0), "String");
    let id2 = c.coerce(args.get(1).cloned().unwrap_or(Null), "String");
    let default_cls = args.get(2).cloned().unwrap_or(Null);
    match lookup_class_or_err(c, id1) {
        Ok(found) => Ok(found),
        Err(Flow::Error(_)) => {
            if is_nullish(&id2) {
                Ok(default_cls)
            } else {
                match lookup_class_or_err(c, id2) {
                    Ok(found) => Ok(found),
                    Err(Flow::Error(_)) => Ok(default_cls),
                    Err(other) => Err(other),
                }
            }
        }
        Err(other) => Err(other),
    }
}

// ---------------------------------------------------------------------------
// Snd static methods
// ---------------------------------------------------------------------------

// @as3 ported fe.Snd.save | Snapshot sound volume settings into a plain object.
pub(crate) fn snd_save(c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    let snd = c.class("Snd");
    let out = c.create("Object", vec![])?;
    for key in ["globalVol", "stepVol", "musicVol"] {
        let val = c.get(snd.clone(), key)?;
        set_prop(c, &out, key, val)?;
    }
    Ok(out)
}

// @as3 ported fe.Snd.pan | Map an X coordinate to stereo pan around center 250 with span 500.
pub(crate) fn snd_pan(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let x = arg_num(c, args, 0, f64::NAN);
    Ok(N(compute_pan(x)))
}

// @as3 ported fe.Snd.initSnd | Load menu music and external sound resource packs into `Snd`.
pub(crate) fn snd_init_snd(c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    let snd = c.class("Snd");
    if get_bool(c, &snd, "inited")? || !get_bool(c, &snd, "onSnd")? {
        return Ok(U);
    }

    let world = c.get(c.class("World"), "w")?;
    let menu_url = c.bin("+", c.get(world.clone(), "musicPath")?, s("mainmenu.mp3"));
    let menu_req = c.create("URLRequest", vec![menu_url])?;
    let menu_sound = c.create("Sound", vec![menu_req])?;
    let io_error_ev = c.get(c.class("IOErrorEvent"), "IO_ERROR")?;
    let on_io_error = c.get(snd.clone(), "onIOError")?;
    let complete_ev = c.get(c.class("Event"), "COMPLETE")?;

    c.call(
        menu_sound.clone(),
        "addEventListener",
        vec![io_error_ev, on_io_error],
    )?;
    set_prop(
        c,
        &c.get(snd.clone(), "snd")?,
        "mainmenu",
        menu_sound.clone(),
    )?;
    c.call(
        menu_sound,
        "addEventListener",
        vec![complete_ev.clone(), c.get(snd.clone(), "mmLoaded")?],
    )?;

    let res_loaded_cb = c.get(snd.clone(), "resLoaded")?;
    let res_nodes = c.items(c.get(c.get(snd.clone(), "d")?, "res")?, true)?;
    for node in res_nodes {
        let loader = c.create("Loader", vec![])?;
        set_prop(c, &snd, "resSnd", loader)?;
        let res_url = c.bin("+", c.get(world.clone(), "soundPath")?, c.get(node, "@id")?);
        let req = c.create("URLRequest", vec![res_url])?;
        let active_loader = c.get(snd.clone(), "resSnd")?;
        c.call(active_loader.clone(), "load", vec![req])?;
        let info = c.get(active_loader, "contentLoaderInfo")?;
        c.call(
            info,
            "addEventListener",
            vec![complete_ev.clone(), res_loaded_cb.clone()],
        )?;
    }

    set_prop(c, &snd, "shumArr", c.create("Array", vec![])?)?;
    set_prop(c, &snd, "inited", B(true))?;
    Ok(U)
}

// @as3 ported fe.Snd.loadMusic | Start loading all music tracks listed in `Snd.d.music.s`.
pub(crate) fn snd_load_music(c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    let snd = c.class("Snd");
    let tracks = c.items(c.get(c.get(c.get(snd.clone(), "d")?, "music")?, "s")?, true)?;
    if tracks.is_empty() {
        return Ok(U);
    }

    let snd_map = c.get(snd.clone(), "snd")?;
    let world = c.get(c.class("World"), "w")?;
    let io_error_ev = c.get(c.class("IOErrorEvent"), "IO_ERROR")?;
    let on_io_error = c.get(snd.clone(), "onIOError")?;
    let complete_ev = c.get(c.class("Event"), "COMPLETE")?;
    let music_loaded = c.get(snd, "musicLoaded")?;

    for track in tracks {
        let id = c.coerce(c.get(track, "@id")?, "String");
        let mut req = Null;
        let outcome = (|| -> Result<()> {
            let url = c.bin(
                "+",
                c.bin("+", c.get(world.clone(), "musicPath")?, id.clone()),
                s(".mp3"),
            );
            req = c.create("URLRequest", vec![url])?;
            let sound = c.create("Sound", vec![req.clone()])?;
            c.call(
                sound.clone(),
                "addEventListener",
                vec![io_error_ev.clone(), on_io_error.clone()],
            )?;
            c.call(
                sound.clone(),
                "addEventListener",
                vec![complete_ev.clone(), music_loaded.clone()],
            )?;
            set_prop(c, &snd_map, &c.text(id), sound)?;
            let count = c.get(world.clone(), "musicKol")?;
            c.set(world.clone(), "musicKol", c.bin("+", count, N(1.0)))?;
            Ok(())
        })();
        match outcome {
            Ok(()) => {}
            Err(Flow::Error(_)) => {
                let _ = c.global("trace", vec![s("music load err"), c.get(req, "url")?])?;
            }
            Err(other) => return Err(other),
        }
    }
    Ok(U)
}

// @as3 ported fe.Snd.onIOError | Ignore sound IO error events.
pub(crate) fn snd_on_io_error(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(U)
}

// @as3 ported fe.Snd.musicLoaded | Increment loaded music counter and detach load event listeners.
pub(crate) fn snd_music_loaded(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let event = arg(args, 0);
    let world = c.get(c.class("World"), "w")?;
    let loaded = c.get(world.clone(), "musicLoaded")?;
    c.set(world, "musicLoaded", c.bin("+", loaded, N(1.0)))?;

    let snd = c.class("Snd");
    let target = c.get(event, "currentTarget")?;
    c.call(
        target.clone(),
        "removeEventListener",
        vec![
            c.get(c.class("Event"), "COMPLETE")?,
            c.get(snd.clone(), "musicLoaded")?,
        ],
    )?;
    c.call(
        target,
        "removeEventListener",
        vec![
            c.get(c.class("IOErrorEvent"), "IO_ERROR")?,
            c.get(snd, "onIOError")?,
        ],
    )?;
    Ok(U)
}

// @as3 ported fe.Snd.resLoaded | Register loaded SWF sound effects (single or variant arrays) into `Snd.snd`.
pub(crate) fn snd_res_loaded(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let event = arg(args, 0);
    let target = c.get(event, "target")?;
    let url_val = c.coerce(c.get(target.clone(), "url")?, "String");
    if is_nullish(&url_val) {
        return Err(Flow::Error("missing receiver for lastIndexOf".into()));
    }
    let res_name = basename_after_slash(&c.text(url_val));
    let snd = c.class("Snd");
    let res_sounds = c.get(target, "content")?;
    set_prop(c, &snd, "resSounds", res_sounds)?;

    let res_name_val = S(res_name);
    let snd_map = c.get(snd.clone(), "snd")?;
    let all_res = c.items(c.get(c.get(snd.clone(), "d")?, "res")?, true)?;
    for res_node in all_res {
        if !c.equal(c.get(res_node.clone(), "@id")?, res_name_val.clone()) {
            continue;
        }
        for s_node in c.items(c.get(res_node, "s")?, true)? {
            let id = c.get(s_node.clone(), "@id")?;
            let id_key = c.text(id.clone());
            let variants = c.get(s_node, "s")?;
            if xml_list_len(c, &variants)? != 0.0 {
                let bucket = c.create("Array", vec![])?;
                set_prop(c, &snd_map, &id_key, bucket)?;
                for variant in c.items(variants, true)? {
                    let var_id = c.get(variant, "@id")?;
                    let sound = c.call(
                        c.get(snd.clone(), "resSounds")?,
                        "getSnd",
                        vec![var_id.clone()],
                    )?;
                    if !is_nullish(&sound) {
                        let target_arr = c.get(snd_map.clone(), &id_key)?;
                        c.call(target_arr, "push", vec![sound])?;
                    } else {
                        let msg = format!("res sound err {id_key}.{}", c.text(var_id));
                        let _ = c.global("trace", vec![S(msg)])?;
                    }
                }
            } else {
                let sound = c.call(c.get(snd.clone(), "resSounds")?, "getSnd", vec![id])?;
                if !is_nullish(&sound) {
                    set_prop(c, &snd_map, &id_key, sound)?;
                } else {
                    let msg = format!("res sound err {id_key}");
                    let _ = c.global("trace", vec![S(msg)])?;
                }
            }
        }
    }
    Ok(U)
}

// @as3 ported fe.Snd.playMusic | Crossfade to and start playing the named music track if loaded.
pub(crate) fn snd_play_music(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let name = c.coerce(args.first().cloned().unwrap_or(Null), "String");
    let loops = args.get(1).map_or(10_000, |v| to_i32(c.num(v.clone())));
    let snd = c.class("Snd");
    if !get_bool(c, &snd, "inited")? {
        return Ok(U);
    }

    let has_name = !is_nullish(&name);
    let music_ch = c.get(snd.clone(), "musicCh")?;
    if has_name
        && c.truth(music_ch.clone())
        && c.equal(name.clone(), c.get(snd.clone(), "musicName")?)
    {
        return Ok(U);
    }
    if has_name {
        set_prop(c, &snd, "musicName", name)?;
    }

    let transform = c.create(
        "SoundTransform",
        vec![c.get(snd.clone(), "musicVol")?, N(0.0)],
    )?;
    if c.truth(music_ch.clone()) {
        let prev_ch = c.get(snd.clone(), "musicPrevCh")?;
        if c.truth(prev_ch.clone()) || get_num(c, &snd, "t_music")? > 0.0 {
            c.call(prev_ch, "stop", vec![])?;
        }
        set_prop(c, &snd, "musicPrevCh", music_ch)?;
        set_prop(c, &snd, "musicCh", Null)?;
        set_prop(c, &snd, "t_music", N(100.0))?;
    }
    set_prop(c, &snd, "currentMusicPrior", N(0.0))?;

    if get_bool(c, &snd, "onMusic")? {
        let music_name = c.text(c.get(snd.clone(), "musicName")?);
        let track = c.get(c.get(snd.clone(), "snd")?, &music_name)?;
        if c.truth(track.clone()) {
            let bytes_total = c.get(track.clone(), "bytesTotal")?;
            if c.truth(bytes_total.clone())
                && c.equal(c.get(track.clone(), "bytesLoaded")?, bytes_total)
            {
                let channel =
                    c.call(track, "play", vec![N(0.0), N(f64::from(loops)), transform])?;
                set_prop(c, &snd, "musicCh", channel)?;
            }
        }
    }
    Ok(U)
}

// @as3 ported fe.Snd.stopMusic | Stop the currently playing music channel, if any.
pub(crate) fn snd_stop_music(c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    let snd = c.class("Snd");
    if !get_bool(c, &snd, "inited")? {
        return Ok(U);
    }
    let ch = c.get(snd, "musicCh")?;
    if !c.truth(ch.clone()) {
        return Ok(U);
    }
    c.call(ch, "stop", vec![])?;
    Ok(U)
}

// @as3 ported fe.Snd.ps | Play a sound effect (picking a random variant for arrays) with spatial pan and volume jitter.
pub(crate) fn snd_ps(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let id = c.coerce(arg(args, 0), "String");
    let x = arg_num(c, args, 1, -1000.0);
    let _y = arg_num(c, args, 2, -1000.0);
    let start_time = arg_num(c, args, 3, 0.0);
    let vol = arg_num(c, args, 4, 1.0);

    let snd = c.class("Snd");
    if !get_bool(c, &snd, "inited")? || !get_bool(c, &snd, "onSnd")? || get_bool(c, &snd, "off")? {
        return Ok(Null);
    }
    let entry = c.get(c.get(snd.clone(), "snd")?, &c.text(id))?;
    if !c.truth(entry.clone()) {
        return Ok(Null);
    }

    let sound = if is_instance(c, &entry, "Array") {
        let len = c.num(c.get(entry.clone(), "length")?);
        let idx = (c.random() * len).floor();
        c.get(entry, &c.text(N(idx)))?
    } else {
        as_instance(c, &entry, "Sound")
    };

    let bytes_total = c.num(c.get(sound.clone(), "bytesTotal")?);
    if bytes_total > 0.0 && c.num(c.get(sound.clone(), "bytesLoaded")?) >= bytes_total {
        let center_x = get_num(c, &snd, "centrX")?;
        let width_x = get_num(c, &snd, "widthX")?;
        let pan = compute_spatial_pan(x, center_x, width_x);
        let global_vol = get_num(c, &snd, "globalVol")?;
        let final_vol = compute_jittered_volume(vol, global_vol, c.random());
        let transform = c.create("SoundTransform", vec![N(final_vol), N(pan)])?;
        return c.call(sound, "play", vec![N(start_time), N(0.0), transform]);
    }
    Ok(Null)
}

// @as3 ported fe.Snd.pshum | Register or raise the target volume of a looping ambient noise entry in `Snd.shumArr`.
pub(crate) fn snd_pshum(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let id = c.coerce(arg(args, 0), "String");
    let vol = arg_num(c, args, 1, 1.0);
    let snd = c.class("Snd");
    if !get_bool(c, &snd, "inited")? || !get_bool(c, &snd, "onSnd")? || get_bool(c, &snd, "off")? {
        return Ok(Null);
    }
    let key = c.text(id.clone());
    let shum_arr = c.get(snd.clone(), "shumArr")?;
    let existing = c.get(shum_arr.clone(), &key)?;
    if c.truth(existing.clone()) {
        if get_num(c, &existing, "maxVol")? < vol {
            set_prop(c, &existing, "maxVol", N(vol))?;
        }
    } else if c.truth(c.get(c.get(snd, "snd")?, &key)?) {
        let entry = c.create("Object", vec![])?;
        set_prop(c, &entry, "txt", id)?;
        set_prop(c, &entry, "curVol", N(vol))?;
        set_prop(c, &entry, "maxVol", N(vol))?;
        set_prop(c, &entry, "pl", B(false))?;
        set_prop(c, &shum_arr, &key, entry)?;
    }
    Ok(U)
}

// @as3 ported fe.Snd.resetShum | No-op ambient noise reset hook.
pub(crate) fn snd_reset_shum(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(U)
}

// ---------------------------------------------------------------------------
// Parity & unit tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native::test_util::{
        assert_same_prop, assert_same_result, call_legacy, snapshot_props,
    };

    fn log_host_call(c: &Runtime, entry: String) {
        let log = c.class("$Log");
        let calls = match c.get(log.clone(), "calls") {
            Ok(v @ Id(_)) => v,
            _ => {
                let arr = c.array(vec![]);
                let _ = set_prop(c, &log, "calls", arr.clone());
                arr
            }
        };
        let _ = c.call(calls, "push", vec![S(entry)]);
    }

    fn test_host(c: &Runtime, obj: V, name: &str, args: &[V]) -> Result<V> {
        let class = c.class_name(obj.clone());
        match (class.as_str(), name) {
            ("", "getDefinitionByName") => {
                let target = args.first().map(|v| c.text(v.clone())).unwrap_or_default();
                log_host_call(c, format!("getDef:{target}"));
                match target.as_str() {
                    "ValidCls" => Ok(c.class("ValidCls")),
                    "FallbackCls" => Ok(c.class("FallbackCls")),
                    "MovieClip" => Ok(c.class("MovieClip")),
                    "NonClass" => Ok(s("not-a-class")),
                    "UnboundErr" => Err(Flow::Unbound("boom".into())),
                    _ => Err(Flow::Error(format!("missing def {target}"))),
                }
            }
            ("ValidCls" | "FallbackCls" | "Loader" | "Sound", "new") => {
                let arg_str: Vec<String> = args
                    .iter()
                    .map(|a| match a {
                        Id(_) => c
                            .get(a.clone(), "url")
                            .map(|u| format!("{}:{}", c.class_name(a.clone()), c.text(u)))
                            .unwrap_or_else(|_| c.class_name(a.clone())),
                        _ => c.text(a.clone()),
                    })
                    .collect();
                log_host_call(c, format!("new:{class}({})", arg_str.join(",")));
                let inst = c.instance(&class);
                if class == "Loader" {
                    let info = c.instance("LoaderInfo");
                    set_prop(c, &inst, "contentLoaderInfo", info)?;
                }
                if class == "Sound"
                    && let Some(req) = args.first()
                {
                    let url = c.text(c.get(req.clone(), "url")?);
                    if url.contains("bad") {
                        return Err(Flow::Error("bad sound url".into()));
                    }
                    set_prop(c, &inst, "url", S(url))?;
                    set_prop(c, &inst, "bytesTotal", N(100.0))?;
                    set_prop(c, &inst, "bytesLoaded", N(100.0))?;
                }
                Ok(inst)
            }
            ("Loader", "load") => {
                let url = args
                    .first()
                    .and_then(|req| c.get(req.clone(), "url").ok())
                    .map(|v| c.text(v))
                    .unwrap_or_default();
                log_host_call(c, format!("load:{url}"));
                Ok(U)
            }
            ("Sound", "play") => {
                let start = args.first().map(|v| c.num(v.clone())).unwrap_or(0.0);
                let loops = args.get(1).map(|v| c.num(v.clone())).unwrap_or(0.0);
                let (vol, pan) = if let Some(tr) = args.get(2) {
                    (
                        c.num(c.get(tr.clone(), "volume")?),
                        c.num(c.get(tr.clone(), "pan")?),
                    )
                } else {
                    (1.0, 0.0)
                };
                let url = c.get(obj, "url").map(|v| c.text(v)).unwrap_or_default();
                log_host_call(c, format!("play:{url}|{start}|{loops}|{vol:.6}|{pan:.6}"));
                Ok(c.instance("SoundChannel"))
            }
            ("SoundChannel", "stop") => {
                let tag = c.get(obj, "tag").map(|v| c.text(v)).unwrap_or_default();
                log_host_call(c, format!("stop:{tag}"));
                Ok(U)
            }
            ("ResPack", "getSnd") => {
                let key = args.first().map(|v| c.text(v.clone())).unwrap_or_default();
                log_host_call(c, format!("getSnd:{key}"));
                if key.starts_with("missing") {
                    Ok(Null)
                } else {
                    let snd = c.instance("Sound");
                    set_prop(c, &snd, "url", S(key))?;
                    Ok(snd)
                }
            }
            _ => Err(Flow::Unbound(format!("{class}.{name}"))),
        }
    }

    fn test_rt(seed: u64) -> Runtime {
        Runtime::new(seed, test_host)
    }

    fn seed_res(c: &Runtime) {
        let res = c.class("Res");
        let clob = c.object(&[("it", s("item")), ("q", s("quest"))]);
        let d = c
            .xml(
                "<root>\
                <item id='gun'>Pistol</item>\
                <quest id='q1'>Find it</quest>\
                <advice>\
                    <a>Tip zero</a>\
                    <a>Tip one</a>\
                </advice>\
                <replic>\
                    <rep id='npc' act='hi'>\
                        <r>Привет, @lp! #Он|Она# готов, @lp.</r>\
                        <r m='1'>Profane line</r>\
                        <r>Single#marker</r>\
                        <r>NoPipe#only#here</r>\
                    </rep>\
                    <rep id='empty' act='none'/>\
                </replic>\
                <names>\
                    <name id='pony'>\
                        <r>Littlepip</r>\
                        <r>Velvet</r>\
                    </name>\
                    <name id='empty_n'/>\
                </names>\
            </root>",
            )
            .unwrap();
        let e = c
            .xml("<root><item id='gun_en'>English Pistol</item><quest id='q2'>Q2</quest></root>")
            .unwrap();
        let rainbow = c.array(["r", "o", "y", "g", "b", "p"].into_iter().map(s).collect());
        set_prop(c, &res, "clob", clob).unwrap();
        set_prop(c, &res, "d", d).unwrap();
        set_prop(c, &res, "e", e).unwrap();
        set_prop(c, &res, "rainbowcol", rainbow).unwrap();

        let world = c.class("World");
        let pers = c.object(&[("persName", s("Pip"))]);
        let w = c.object(&[
            ("pers", pers),
            ("matFilter", B(false)),
            ("musicPath", s("music/")),
            ("soundPath", s("sound/")),
            ("musicKol", N(0.0)),
            ("musicLoaded", N(0.0)),
        ]);
        set_prop(c, &world, "w", w).unwrap();
    }

    fn seed_snd(c: &Runtime, inited: bool, on_snd: bool, off: bool) {
        seed_res(c);
        let snd = c.class("Snd");
        let d = c
            .xml(
                "<snd>\
                    <res id='fx.swf'>\
                        <s id='click'/>\
                        <s id='step'>\
                            <s id='step1'/>\
                            <s id='missing_step'/>\
                            <s id='step2'/>\
                        </s>\
                        <s id='missing_solo'/>\
                    </res>\
                    <res id='empty.swf'/>\
                    <music>\
                        <s id='theme'/>\
                        <s id='bad_track'/>\
                        <s id='boss'/>\
                    </music>\
                </snd>",
            )
            .unwrap();
        set_prop(c, &snd, "d", d).unwrap();
        set_prop(c, &snd, "snd", c.array(vec![])).unwrap();
        set_prop(c, &snd, "shumArr", c.array(vec![])).unwrap();
        set_prop(c, &snd, "inited", B(inited)).unwrap();
        set_prop(c, &snd, "onSnd", B(on_snd)).unwrap();
        set_prop(c, &snd, "off", B(off)).unwrap();
        set_prop(c, &snd, "onMusic", B(true)).unwrap();
        set_prop(c, &snd, "globalVol", N(0.8)).unwrap();
        set_prop(c, &snd, "stepVol", N(0.5)).unwrap();
        set_prop(c, &snd, "musicVol", N(0.6)).unwrap();
        set_prop(c, &snd, "centrX", N(300.0)).unwrap();
        set_prop(c, &snd, "widthX", N(400.0)).unwrap();
        set_prop(c, &snd, "musicName", s("")).unwrap();
        set_prop(c, &snd, "musicCh", Null).unwrap();
        set_prop(c, &snd, "musicPrevCh", Null).unwrap();
        set_prop(c, &snd, "t_music", N(0.0)).unwrap();
        set_prop(c, &snd, "currentMusicPrior", N(5.0)).unwrap();
    }

    fn make_sound(c: &Runtime, url: &str, loaded: f64, total: f64) -> V {
        let snd = c.instance("Sound");
        set_prop(c, &snd, "url", S(url.into())).unwrap();
        set_prop(c, &snd, "bytesLoaded", N(loaded)).unwrap();
        set_prop(c, &snd, "bytesTotal", N(total)).unwrap();
        snd
    }

    fn assert_same_log(cn: &Runtime, cl: &Runtime, label: &str) {
        let a = cn.get(cn.class("$Log"), "calls").unwrap();
        let b = cl.get(cl.class("$Log"), "calls").unwrap();
        match (&a, &b) {
            (Id(_), Id(_)) => {
                let na: Vec<String> = cn
                    .items(a, true)
                    .unwrap()
                    .into_iter()
                    .map(|v| cn.text(v))
                    .collect();
                let nl: Vec<String> = cl
                    .items(b, true)
                    .unwrap()
                    .into_iter()
                    .map(|v| cl.text(v))
                    .collect();
                assert_eq!(na, nl, "{label}: host call log mismatch");
            }
            _ => assert_eq!(cn.text(a), cl.text(b), "{label}: host call log mismatch"),
        }
    }

    #[test]
    fn pure_helpers() {
        assert_eq!(resolve_gender_marker("no marker", true), "no marker");
        assert_eq!(resolve_gender_marker("a #he|she# b", true), "a he b");
        assert_eq!(resolve_gender_marker("a #he|she# b", false), "a she b");
        assert_eq!(resolve_gender_marker("a#only#b", false), "aundefinedb");
        assert_eq!(resolve_gender_marker("x#y", true), "x#y");
        assert_eq!(resolve_gender_marker("x#y", false), "xundefinedy");

        assert_eq!(replace_lp_name("hi @lp and @lp", "Pip"), "hi Pip and Pip");

        assert_eq!(format_date_parts(2025, 0, 5, 3, 7), "2025.01.05  3:07");
        assert_eq!(format_date_parts(2025, 9, 10, 14, 59), "2025.10.10  14:59");
        assert_eq!(format_timestamp_ms(0.0), "1970.01.01  0:00");
        assert_eq!(format_timestamp_ms(f64::NAN), "1970.01.01  0:00");

        assert_eq!(format_one_decimal(0.0), "0");
        assert_eq!(format_one_decimal(-0.03), "0");
        assert_eq!(format_one_decimal(-0.3), "0.3");
        assert_eq!(format_one_decimal(-1.3), "-1.3");
        assert_eq!(format_one_decimal(2.05), "2.1");
        assert_eq!(format_one_decimal(4.0), "4");
        assert_eq!(format_one_decimal(f64::NAN), "0");

        assert_eq!(format_line_breaks("a\r\nb\r\nc"), "a<br>b<br>c");

        assert_eq!(format_game_time(0.0), "0:00:00");
        assert_eq!(format_game_time(3_661_400.0), "1:01:01");
        assert_eq!(format_game_time(3_661_500.0), "1:01:02");

        let colors = ["r", "o", "y", "g", "b", "p"]
            .into_iter()
            .map(String::from)
            .collect::<Vec<_>>();
        assert_eq!(format_rainbow_html("", &colors), "");
        assert_eq!(
            format_rainbow_html("ab", &colors),
            "<span class='r'>a</span><span class='o'>b</span>"
        );
        assert_eq!(
            format_rainbow_html("abcdefg", &colors),
            "<span class='r'>a</span><span class='o'>b</span><span class='y'>c</span>\
             <span class='g'>d</span><span class='b'>e</span><span class='p'>f</span>\
             <span class='r'>g</span>"
        );

        assert_eq!(compute_pan(250.0), 0.0);
        assert_eq!(compute_pan(0.0), -0.5);
        assert_eq!(compute_pan(750.0), 1.0);

        assert_eq!(basename_after_slash("sound/sub/fx.swf"), "fx.swf");
        assert_eq!(basename_after_slash("fx.swf"), "fx.swf");
        assert_eq!(basename_after_slash("a/b/"), "");

        assert_eq!(compute_spatial_pan(-1000.0, 300.0, 400.0), 0.0);
        assert_eq!(compute_spatial_pan(500.0, 300.0, 400.0), 0.5);

        assert!((compute_jittered_volume(0.5, 0.8, 0.0) - 0.36).abs() < 1e-12);
        assert!((compute_jittered_volume(0.5, 0.8, 0.5) - 0.38).abs() < 1e-12);
    }

    #[test]
    fn parity_res_istxt_and_adv_text() {
        for (tip, id) in [
            (s("it"), s("gun")),
            (s("it"), s("gun_en")),
            (s("q"), s("q2")),
            (s("q"), s("missing")),
            (Null, s("gun")),
            (s("it"), U),
        ] {
            let (cn, cl) = (test_rt(1), test_rt(1));
            seed_res(&cn);
            seed_res(&cl);
            let args = [tip.clone(), id.clone()];
            let got = res_istxt(&cn, cn.class("Res"), &args);
            let exp = call_legacy(&cl, "Res", "istxt", cl.class("Res"), &args);
            assert_same_result(&got, &exp, &format!("istxt({tip:?},{id:?})"));
        }

        for arg0 in [N(0.0), N(1.0), N(9.0), N(-1.0), U, N(f64::NAN)] {
            let (cn, cl) = (test_rt(1), test_rt(1));
            seed_res(&cn);
            seed_res(&cl);
            let args = [arg0.clone()];
            let got = res_adv_text(&cn, cn.class("Res"), &args);
            let exp = call_legacy(&cl, "Res", "advText", cl.class("Res"), &args);
            assert_same_result(&got, &exp, &format!("advText({arg0:?})"));
        }
    }

    #[test]
    fn parity_res_rep_text_names_lp() {
        for seed in 1..=16 {
            for mat in [false, true] {
                for args in [
                    vec![s("npc"), s("hi"), B(true)],
                    vec![s("npc"), s("hi"), B(false)],
                    vec![s("npc"), s("hi")],
                    vec![s("empty"), s("none")],
                    vec![s("missing"), s("hi")],
                ] {
                    let (cn, cl) = (test_rt(seed), test_rt(seed));
                    seed_res(&cn);
                    seed_res(&cl);
                    set_prop(
                        &cn,
                        &cn.get(cn.class("World"), "w").unwrap(),
                        "matFilter",
                        B(mat),
                    )
                    .unwrap();
                    set_prop(
                        &cl,
                        &cl.get(cl.class("World"), "w").unwrap(),
                        "matFilter",
                        B(mat),
                    )
                    .unwrap();
                    let got = res_rep_text(&cn, cn.class("Res"), &args);
                    let exp = call_legacy(&cl, "Res", "repText", cl.class("Res"), &args);
                    assert_same_result(&got, &exp, &format!("repText(s={seed},m={mat},{args:?})"));
                    assert_eq!(cn.random().to_bits(), cl.random().to_bits());
                }
            }
        }

        for id in [s("pony"), s("empty_n"), s("missing"), Null] {
            let (cn, cl) = (test_rt(1), test_rt(1));
            seed_res(&cn);
            seed_res(&cl);
            let args = [id.clone()];
            let got = res_names_arr(&cn, cn.class("Res"), &args).unwrap();
            let exp = call_legacy(&cl, "Res", "namesArr", cl.class("Res"), &args).unwrap();
            assert_eq!(cn.text(got), cl.text(exp), "namesArr({id:?})");
        }

        for text in [s("@lp says hi to @lp"), s("plain"), Null, U] {
            let (cn, cl) = (test_rt(1), test_rt(1));
            seed_res(&cn);
            seed_res(&cl);
            let args = [text.clone()];
            let got = res_lp_name(&cn, cn.class("Res"), &args);
            let exp = call_legacy(&cl, "Res", "lpName", cl.class("Res"), &args);
            assert_same_result(&got, &exp, &format!("lpName({text:?})"));
        }
    }

    #[test]
    fn parity_res_formatting_helpers() {
        let (cn, cl) = (test_rt(1), test_rt(1));
        seed_res(&cn);
        seed_res(&cl);

        for ms in [
            N(0.0),
            N(1_700_000_000_000.0),
            N(-86_400_000.0),
            N(1_735_689_600_000.0),
            N(f64::NAN),
            U,
        ] {
            let args = [ms.clone()];
            assert_same_result(
                &res_get_date(&cn, cn.class("Res"), &args),
                &call_legacy(&cl, "Res", "getDate", cl.class("Res"), &args),
                &format!("getDate({ms:?})"),
            );
        }

        for val in [
            N(0.0),
            N(-0.0),
            N(-0.03),
            N(-0.05),
            N(-0.3),
            N(-0.5),
            N(-1.0),
            N(-1.3),
            N(-1.5),
            N(1.24),
            N(1.25),
            N(2.05),
            N(10.0),
            N(1e10),
            N(-1e10),
            N(-3e8),
            N(f64::NAN),
            N(f64::INFINITY),
            N(f64::NEG_INFINITY),
        ] {
            let args = [val.clone()];
            assert_same_result(
                &res_numb(&cn, cn.class("Res"), &args),
                &call_legacy(&cl, "Res", "numb", cl.class("Res"), &args),
                &format!("numb({val:?})"),
            );
        }

        for text in [s("a\r\nb\r\n"), s("no break"), s(""), Null, U] {
            let args = [text.clone()];
            assert_same_result(
                &res_format_text(&cn, cn.class("Res"), &args),
                &call_legacy(&cl, "Res", "formatText", cl.class("Res"), &args),
                &format!("formatText({text:?})"),
            );
        }

        for ms in [
            N(0.0),
            N(59_400.0),
            N(59_500.0),
            N(3_661_000.0),
            N(36_000_000.0),
            N(-5_000.0),
            N(f64::NAN),
        ] {
            let args = [ms.clone()];
            assert_same_result(
                &res_game_time(&cn, cn.class("Res"), &args),
                &call_legacy(&cl, "Res", "gameTime", cl.class("Res"), &args),
                &format!("gameTime({ms:?})"),
            );
        }

        for text in [
            s(""),
            s("A"),
            s("Привет!"),
            s("1234567890"),
            s("😀x"),
            Null,
            U,
        ] {
            let args = [text.clone()];
            assert_same_result(
                &res_rainbow(&cn, cn.class("Res"), &args),
                &call_legacy(&cl, "Res", "rainbow", cl.class("Res"), &args),
                &format!("rainbow({text:?})"),
            );
        }
    }

    #[test]
    fn parity_res_get_vis_and_get_class() {
        for args in [
            vec![s("ValidCls")],
            vec![s("Missing"), s("FallbackCls")], // second arg is Class, passed directly below
            vec![s("Missing")],
            vec![s("NonClass")],
            vec![s("UnboundErr")],
        ] {
            let (cn, cl) = (test_rt(1), test_rt(1));
            let got = res_get_vis(&cn, cn.class("Res"), &args);
            let exp = call_legacy(&cl, "Res", "getVis", cl.class("Res"), &args);
            match (&got, &exp) {
                (Ok(Id(_)), Ok(Id(_))) => assert_eq!(
                    cn.class_name(got.unwrap()),
                    cl.class_name(exp.unwrap()),
                    "getVis({args:?})"
                ),
                _ => assert_same_result(&got, &exp, &format!("getVis({args:?})")),
            }
            assert_same_log(&cn, &cl, &format!("getVis log {args:?}"));
        }

        // getVis with explicit fallback Class instance.
        {
            let (cn, cl) = (test_rt(1), test_rt(1));
            let got = res_get_vis(
                &cn,
                cn.class("Res"),
                &[s("Missing"), cn.class("FallbackCls")],
            )
            .unwrap();
            let exp = call_legacy(
                &cl,
                "Res",
                "getVis",
                cl.class("Res"),
                &[s("Missing"), cl.class("FallbackCls")],
            )
            .unwrap();
            assert_eq!(cn.class_name(got), cl.class_name(exp));
        }

        for (id1, id2, has_def) in [
            (s("ValidCls"), Null, true),
            (s("Missing"), s("FallbackCls"), true),
            (s("Missing"), s("AlsoMissing"), true),
            (s("Missing"), Null, true),
            (s("NonClass"), s("ValidCls"), true),
            (s("Missing"), Null, false),
            (s("UnboundErr"), s("ValidCls"), true),
        ] {
            let (cn, cl) = (test_rt(1), test_rt(1));
            let def_n = if has_def { cn.class("MovieClip") } else { Null };
            let def_l = if has_def { cl.class("MovieClip") } else { Null };
            let got = res_get_class(&cn, cn.class("Res"), &[id1.clone(), id2.clone(), def_n]);
            let exp = call_legacy(
                &cl,
                "Res",
                "getClass",
                cl.class("Res"),
                &[id1.clone(), id2.clone(), def_l],
            );
            match (&got, &exp) {
                (Ok(Id(_)), Ok(Id(_))) => assert_eq!(
                    cn.class_name(got.unwrap()),
                    cl.class_name(exp.unwrap()),
                    "getClass({id1:?},{id2:?},{has_def})"
                ),
                _ => {
                    assert_same_result(&got, &exp, &format!("getClass({id1:?},{id2:?},{has_def})"))
                }
            }
            assert_same_log(&cn, &cl, &format!("getClass log {id1:?},{id2:?}"));
        }
    }

    #[test]
    fn parity_snd_save_pan_noop() {
        let (cn, cl) = (test_rt(1), test_rt(1));
        seed_snd(&cn, true, true, false);
        seed_snd(&cl, true, true, false);
        let got = snd_save(&cn, cn.class("Snd"), &[]).unwrap();
        let exp = call_legacy(&cl, "Snd", "save", cl.class("Snd"), &[]).unwrap();
        assert_eq!(snapshot_props(&cn, &got), snapshot_props(&cl, &exp));

        for x in [N(0.0), N(250.0), N(750.0), N(f64::NAN), U] {
            let args = [x.clone()];
            assert_same_result(
                &snd_pan(&cn, cn.class("Snd"), &args),
                &call_legacy(&cl, "Snd", "pan", cl.class("Snd"), &args),
                &format!("pan({x:?})"),
            );
        }

        assert_same_result(
            &snd_on_io_error(&cn, cn.class("Snd"), &[Null]),
            &call_legacy(&cl, "Snd", "onIOError", cl.class("Snd"), &[Null]),
            "onIOError",
        );
        assert_same_result(
            &snd_reset_shum(&cn, cn.class("Snd"), &[]),
            &call_legacy(&cl, "Snd", "resetShum", cl.class("Snd"), &[]),
            "resetShum",
        );
    }

    #[test]
    fn parity_snd_init_load_music_and_res_loaded() {
        // initSnd: guard paths + normal init
        for (inited, on_snd) in [(true, true), (false, false), (false, true)] {
            let (cn, cl) = (test_rt(1), test_rt(1));
            seed_snd(&cn, inited, on_snd, false);
            seed_snd(&cl, inited, on_snd, false);
            let got = snd_init_snd(&cn, cn.class("Snd"), &[]);
            let exp = call_legacy(&cl, "Snd", "initSnd", cl.class("Snd"), &[]);
            assert_same_result(&got, &exp, &format!("initSnd({inited},{on_snd})"));
            assert_same_prop(
                &cn,
                &cn.class("Snd"),
                &cl,
                &cl.class("Snd"),
                "inited",
                "initSnd",
            );
            assert_same_log(&cn, &cl, &format!("initSnd log ({inited},{on_snd})"));
        }

        // loadMusic: catches IO/constructor error on bad_track and continues to boss
        {
            let (cn, cl) = (test_rt(1), test_rt(1));
            seed_snd(&cn, true, true, false);
            seed_snd(&cl, true, true, false);
            let got = snd_load_music(&cn, cn.class("Snd"), &[]);
            let exp = call_legacy(&cl, "Snd", "loadMusic", cl.class("Snd"), &[]);
            assert_same_result(&got, &exp, "loadMusic");
            assert_same_log(&cn, &cl, "loadMusic log");
            assert_same_prop(
                &cn,
                &cn.get(cn.class("World"), "w").unwrap(),
                &cl,
                &cl.get(cl.class("World"), "w").unwrap(),
                "musicKol",
                "loadMusic",
            );
        }

        // musicLoaded: increments counter and detaches listeners
        {
            let (cn, cl) = (test_rt(1), test_rt(1));
            seed_snd(&cn, true, true, false);
            seed_snd(&cl, true, true, false);
            let sn = make_sound(&cn, "music/theme.mp3", 10.0, 10.0);
            let sl = make_sound(&cl, "music/theme.mp3", 10.0, 10.0);
            for (c, s_obj) in [(&cn, &sn), (&cl, &sl)] {
                let snd_cls = c.class("Snd");
                c.call(
                    s_obj.clone(),
                    "addEventListener",
                    vec![
                        c.get(c.class("Event"), "COMPLETE").unwrap(),
                        c.get(snd_cls.clone(), "musicLoaded").unwrap(),
                    ],
                )
                .unwrap();
                c.call(
                    s_obj.clone(),
                    "addEventListener",
                    vec![
                        c.get(c.class("IOErrorEvent"), "IO_ERROR").unwrap(),
                        c.get(snd_cls, "onIOError").unwrap(),
                    ],
                )
                .unwrap();
            }
            let ev_n = cn.object(&[("currentTarget", sn.clone())]);
            let ev_l = cl.object(&[("currentTarget", sl.clone())]);
            assert_same_result(
                &snd_music_loaded(&cn, cn.class("Snd"), &[ev_n]),
                &call_legacy(&cl, "Snd", "musicLoaded", cl.class("Snd"), &[ev_l]),
                "musicLoaded",
            );
            assert_same_prop(
                &cn,
                &cn.get(cn.class("World"), "w").unwrap(),
                &cl,
                &cl.get(cl.class("World"), "w").unwrap(),
                "musicLoaded",
                "musicLoaded",
            );
            assert_eq!(
                cn.call(sn, "hasEventListener", vec![s("complete")])
                    .unwrap(),
                cl.call(sl, "hasEventListener", vec![s("complete")])
                    .unwrap()
            );
        }

        // resLoaded: registers solo sound, variant array, handles missing & unmatched URL
        for url in ["https://host/sound/fx.swf", "unknown.swf", ""] {
            let (cn, cl) = (test_rt(1), test_rt(1));
            seed_snd(&cn, true, true, false);
            seed_snd(&cl, true, true, false);
            let tn = cn.object(&[("url", s(url)), ("content", cn.instance("ResPack"))]);
            let tl = cl.object(&[("url", s(url)), ("content", cl.instance("ResPack"))]);
            let en = cn.object(&[("target", tn)]);
            let el = cl.object(&[("target", tl)]);
            assert_same_result(
                &snd_res_loaded(&cn, cn.class("Snd"), &[en]),
                &call_legacy(&cl, "Snd", "resLoaded", cl.class("Snd"), &[el]),
                &format!("resLoaded({url})"),
            );
            assert_same_log(&cn, &cl, &format!("resLoaded log {url}"));
            let step_n = cn
                .get(cn.get(cn.class("Snd"), "snd").unwrap(), "step")
                .unwrap();
            let step_l = cl
                .get(cl.get(cl.class("Snd"), "snd").unwrap(), "step")
                .unwrap();
            if url.ends_with("fx.swf") {
                assert_eq!(
                    cn.get(step_n, "length").unwrap(),
                    cl.get(step_l, "length").unwrap()
                );
            }
        }
    }

    #[test]
    fn parity_snd_play_stop_ps_pshum() {
        // playMusic: normal, duplicate guard, crossfade, prev_ch stop error, not inited, partial load
        for case in 0..6 {
            let (cn, cl) = (test_rt(1), test_rt(1));
            let inited = case != 0;
            seed_snd(&cn, inited, true, false);
            seed_snd(&cl, inited, true, false);
            let args: Vec<V> = match case {
                0 => vec![s("theme")],
                1 => {
                    for c in [&cn, &cl] {
                        let snd = c.class("Snd");
                        let m = make_sound(c, "theme", 100.0, 100.0);
                        set_prop(c, &c.get(snd.clone(), "snd").unwrap(), "theme", m).unwrap();
                    }
                    vec![s("theme"), N(3.0)]
                }
                2 => {
                    for c in [&cn, &cl] {
                        let snd = c.class("Snd");
                        let ch = c.instance("SoundChannel");
                        set_prop(c, &snd, "musicCh", ch).unwrap();
                        set_prop(c, &snd, "musicName", s("theme")).unwrap();
                    }
                    vec![s("theme")]
                }
                3 => {
                    for c in [&cn, &cl] {
                        let snd = c.class("Snd");
                        let cur = c.instance("SoundChannel");
                        let prev = c.instance("SoundChannel");
                        set_prop(c, &prev, "tag", s("prev")).unwrap();
                        set_prop(c, &snd, "musicCh", cur).unwrap();
                        set_prop(c, &snd, "musicPrevCh", prev).unwrap();
                        set_prop(c, &snd, "musicName", s("old")).unwrap();
                        let m = make_sound(c, "new", 100.0, 100.0);
                        set_prop(c, &c.get(snd, "snd").unwrap(), "new", m).unwrap();
                    }
                    vec![s("new")]
                }
                4 => {
                    for c in [&cn, &cl] {
                        let snd = c.class("Snd");
                        set_prop(c, &snd, "musicCh", c.instance("SoundChannel")).unwrap();
                        set_prop(c, &snd, "musicPrevCh", Null).unwrap();
                        set_prop(c, &snd, "t_music", N(5.0)).unwrap();
                    }
                    vec![s("new")]
                }
                _ => {
                    for c in [&cn, &cl] {
                        let snd = c.class("Snd");
                        let m = make_sound(c, "partial", 50.0, 100.0);
                        set_prop(c, &c.get(snd, "snd").unwrap(), "partial", m).unwrap();
                    }
                    vec![s("partial")]
                }
            };
            let got = snd_play_music(&cn, cn.class("Snd"), &args);
            let exp = call_legacy(&cl, "Snd", "playMusic", cl.class("Snd"), &args);
            assert_same_result(&got, &exp, &format!("playMusic case {case}"));
            assert_same_log(&cn, &cl, &format!("playMusic log case {case}"));
            assert_same_prop(
                &cn,
                &cn.class("Snd"),
                &cl,
                &cl.class("Snd"),
                "musicName",
                "playMusic",
            );
            assert_same_prop(
                &cn,
                &cn.class("Snd"),
                &cl,
                &cl.class("Snd"),
                "t_music",
                "playMusic",
            );
            assert_same_prop(
                &cn,
                &cn.class("Snd"),
                &cl,
                &cl.class("Snd"),
                "currentMusicPrior",
                "playMusic",
            );
        }

        // stopMusic
        for (inited, has_ch) in [(false, true), (true, false), (true, true)] {
            let (cn, cl) = (test_rt(1), test_rt(1));
            seed_snd(&cn, inited, true, false);
            seed_snd(&cl, inited, true, false);
            if has_ch {
                for c in [&cn, &cl] {
                    let ch = c.instance("SoundChannel");
                    set_prop(c, &ch, "tag", s("cur")).unwrap();
                    set_prop(c, &c.class("Snd"), "musicCh", ch).unwrap();
                }
            }
            assert_same_result(
                &snd_stop_music(&cn, cn.class("Snd"), &[]),
                &call_legacy(&cl, "Snd", "stopMusic", cl.class("Snd"), &[]),
                &format!("stopMusic({inited},{has_ch})"),
            );
            assert_same_log(&cn, &cl, &format!("stopMusic log ({inited},{has_ch})"));
        }

        // ps: single sound, variant array, unloaded, missing, disabled
        for seed in [7, 42, 99] {
            for args in [
                vec![s("solo")],
                vec![s("solo"), N(500.0), N(0.0), N(25.0), N(0.5)],
                vec![s("arr"), N(100.0), N(0.0), N(0.0), N(1.0)],
                vec![s("unloaded")],
                vec![s("missing")],
            ] {
                let (cn, cl) = (test_rt(seed), test_rt(seed));
                seed_snd(&cn, true, true, false);
                seed_snd(&cl, true, true, false);
                for c in [&cn, &cl] {
                    let map = c.get(c.class("Snd"), "snd").unwrap();
                    set_prop(c, &map, "solo", make_sound(c, "solo", 10.0, 10.0)).unwrap();
                    set_prop(c, &map, "unloaded", make_sound(c, "u", 5.0, 10.0)).unwrap();
                    let arr = c.array(vec![
                        make_sound(c, "a0", 10.0, 10.0),
                        make_sound(c, "a1", 10.0, 10.0),
                        make_sound(c, "a2", 10.0, 10.0),
                    ]);
                    set_prop(c, &map, "arr", arr).unwrap();
                }
                let got = snd_ps(&cn, cn.class("Snd"), &args);
                let exp = call_legacy(&cl, "Snd", "ps", cl.class("Snd"), &args);
                match (&got, &exp) {
                    (Ok(Id(_)), Ok(Id(_))) => {}
                    _ => assert_same_result(&got, &exp, &format!("ps({args:?})")),
                }
                assert_same_log(&cn, &cl, &format!("ps log s={seed} {args:?}"));
                assert_eq!(cn.random().to_bits(), cl.random().to_bits());
            }
        }

        // ps disabled guard
        {
            let (cn, cl) = (test_rt(1), test_rt(1));
            seed_snd(&cn, true, true, true);
            seed_snd(&cl, true, true, true);
            assert_same_result(
                &snd_ps(&cn, cn.class("Snd"), &[s("solo")]),
                &call_legacy(&cl, "Snd", "ps", cl.class("Snd"), &[s("solo")]),
                "ps off",
            );
        }

        // pshum: disabled, new entry, raise maxVol, keep higher maxVol, unknown sound
        {
            let (cn, cl) = (test_rt(1), test_rt(1));
            seed_snd(&cn, true, true, false);
            seed_snd(&cl, true, true, false);
            for c in [&cn, &cl] {
                let map = c.get(c.class("Snd"), "snd").unwrap();
                set_prop(c, &map, "rain", make_sound(c, "rain", 10.0, 10.0)).unwrap();
            }
            for args in [
                vec![s("rain"), N(0.4)],
                vec![s("rain"), N(0.9)],
                vec![s("rain"), N(0.2)],
                vec![s("unknown"), N(1.0)],
            ] {
                assert_same_result(
                    &snd_pshum(&cn, cn.class("Snd"), &args),
                    &call_legacy(&cl, "Snd", "pshum", cl.class("Snd"), &args),
                    &format!("pshum({args:?})"),
                );
            }
            let rn = cn
                .get(cn.get(cn.class("Snd"), "shumArr").unwrap(), "rain")
                .unwrap();
            let rl = cl
                .get(cl.get(cl.class("Snd"), "shumArr").unwrap(), "rain")
                .unwrap();
            assert_eq!(snapshot_props(&cn, &rn), snapshot_props(&cl, &rl));

            // Off guard returns Null
            set_prop(&cn, &cn.class("Snd"), "off", B(true)).unwrap();
            set_prop(&cl, &cl.class("Snd"), "off", B(true)).unwrap();
            assert_same_result(
                &snd_pshum(&cn, cn.class("Snd"), &[s("rain"), N(0.5)]),
                &call_legacy(&cl, "Snd", "pshum", cl.class("Snd"), &[s("rain"), N(0.5)]),
                "pshum off",
            );
        }
    }
}
