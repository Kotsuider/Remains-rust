//! Rewritten graphics, display, background-object, and particle methods (migrated from `generated::block_17`).

use crate::native::{arg, arg_bool, arg_i32, arg_num, get_bool, get_num, set_prop, to_i32};
use crate::{Result, Runtime, V, V::*, s};

const SPEC_COLOR_MATRICES: [[f64; 20]; 6] = [
    [
        2.0, -0.9, -0.1, 0.0, 0.0, -0.4, 1.5, -0.1, 0.0, 0.0, -0.4, -0.9, 2.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 1.0, 0.0,
    ],
    [
        -0.574, 1.43, 0.144, 0.0, 0.0, 0.426, 0.43, 0.144, 0.0, 0.0, 0.426, 1.43, -0.856, 0.0, 0.0,
        0.0, 0.0, 0.0, 1.0, 0.0,
    ],
    [
        0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -0.2, 0.0, 100.0, 0.0, 0.0,
        0.0, 1.0, 0.0,
    ],
    [
        0.0, -0.5, -0.5, 0.0, 255.0, -0.5, 0.0, -0.5, 0.0, 255.0, -0.5, -0.5, 0.0, 0.0, 255.0, 0.0,
        0.0, 0.0, 1.0, 0.0,
    ],
    [
        3.4, 6.7, 0.9, 0.0, -635.0, 3.4, 6.75, 0.9, 0.0, -635.0, 3.4, 6.7, 0.9, 0.0, -635.0, 0.0,
        0.0, 0.0, 1.0, 0.0,
    ],
    [
        0.33, 0.33, 0.33, 0.0, 0.0, 0.33, 0.33, 0.33, 0.0, 0.0, 0.33, 0.33, 0.33, 0.0, 0.0, 0.0,
        0.0, 0.0, 1.0, 0.0,
    ],
];

/// Compute AS3 `Math.min` preserving `NaN` propagation.
#[inline]
fn as3_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.min(b)
    }
}

/// Coerce an optional AS3 argument to `String`, preserving `Null` for `null`/`undefined`.
#[inline]
fn arg_string(c: &Runtime, args: &[V], idx: usize, omitted_default: Option<&str>) -> V {
    match args.get(idx) {
        None => omitted_default.map_or(Null, s),
        Some(Null | U) => Null,
        Some(v) => S(c.text(v.clone())),
    }
}

/// Draw a 1-based random frame number in `1..=total_frames`.
#[inline]
fn random_frame(c: &Runtime, total_frames: f64) -> f64 {
    (c.random() * total_frames + 1.0).floor()
}

/// Compute horizontal/vertical wave drift step for wave index `i`.
#[inline]
pub(crate) fn wave_step(spd: f64, index: i32) -> f64 {
    spd + (index as f64) / 2.0
}

/// Compute the pistol idle bobbing deltas `(dx, dy_sub)` for animation tick `t_anim`.
#[inline]
pub(crate) fn pistol_bob_deltas(t_anim: f64) -> (f64, f64) {
    let phase = t_anim / 100.0;
    (phase.sin() * 2.0, (phase.cos() - 1.0) * 8.0)
}

/// Compute the secondary magic ring rotation in degrees for animation tick `t_anim`.
#[inline]
pub(crate) fn magic_ring_rotation(t_anim: f64) -> f64 {
    90.0 + t_anim * 0.67
}

/// Compute lightning scale factor from its vertical spawn position `y`.
#[inline]
pub(crate) fn lightning_scale(y: f64) -> f64 {
    1.0 - y / 800.0
}

/// Compute flickering lightning alpha from a uniform random sample and timer `t_groza`.
#[inline]
pub(crate) fn lightning_alpha(rand: f64, t_groza: f64) -> f64 {
    as3_min(1.0, (rand * 0.5 + t_groza / 12.0) + 0.7)
}

/// Compute aspect-preserving cover dimensions `(width, height)` for a background image.
#[inline]
pub(crate) fn fit_background_size(
    stage_w: f64,
    stage_h: f64,
    cur_w: f64,
    cur_h: f64,
) -> (f64, f64) {
    let aspect = cur_w / cur_h;
    if stage_w >= stage_h * aspect {
        (stage_w, stage_w / aspect)
    } else {
        (stage_h * aspect, stage_h)
    }
}

/// Compute the packed ARGB light-map pixel value (alpha channel only) for tile visibility `visi`.
#[inline]
pub(crate) fn light_pixel_value(visi: f64) -> f64 {
    ((1.0 - visi) * 255.0).floor() * 16_777_216.0
}

/// Compute the padded even scratch-buffer dimension for a decal using AS3 `Math.round` semantics.
#[inline]
pub(crate) fn decal_buffer_size(dim: f64) -> f64 {
    (dim / 2.0 + 2.0 + 0.5).floor() * 2.0
}

/// Compute the clamped decal blit coordinate and negative-edge compensation offset `(dst, offset)`.
#[inline]
pub(crate) fn decal_blit_offset(center: f64, size: f64) -> (f64, f64) {
    let edge = center - size / 2.0;
    let offset = if edge < 0.0 { -edge } else { 0.0 };
    (edge + offset, offset)
}

/// Compute brush stroke step count, per-step delta, and padded bounding box `(steps, dx, dy, left, right, top, bottom)`.
#[inline]
pub(crate) fn paint_stroke_params(
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
) -> (i32, f64, f64, i32, i32, i32, i32) {
    let fdx = x2 as f64 - x1 as f64;
    let fdy = y2 as f64 - y1 as f64;
    let dist = (fdx * fdx + fdy * fdy).sqrt();
    let steps = to_i32((dist / 3.0).ceil());
    let step_x = fdx / steps as f64;
    let step_y = fdy / steps as f64;
    let (left, right) = if x1 < x2 {
        (to_i32(x1 as f64 - 25.0), to_i32(x2 as f64 + 25.0))
    } else {
        (to_i32(x2 as f64 - 25.0), to_i32(x1 as f64 + 25.0))
    };
    let (top, bottom) = if y1 < y2 {
        (to_i32(y1 as f64 - 25.0), to_i32(y2 as f64 + 25.0))
    } else {
        (to_i32(y2 as f64 - 25.0), to_i32(y1 as f64 + 25.0))
    };
    (steps, step_x, step_y, left, right, top, bottom)
}

/// Return the 4x5 color transform matrix for a `Grafon.specEffect` preset id (`1..=6`).
#[inline]
pub(crate) fn spec_color_matrix(effect_id: f64) -> Option<&'static [f64; 20]> {
    match effect_id {
        1.0 => Some(&SPEC_COLOR_MATRICES[0]),
        2.0 => Some(&SPEC_COLOR_MATRICES[1]),
        3.0 => Some(&SPEC_COLOR_MATRICES[2]),
        4.0 => Some(&SPEC_COLOR_MATRICES[3]),
        5.0 => Some(&SPEC_COLOR_MATRICES[4]),
        6.0 => Some(&SPEC_COLOR_MATRICES[5]),
        _ => None,
    }
}

/// Compute the horizontal sprite-sheet offset for a particle blit frame.
#[inline]
pub(crate) fn blit_offset_x(frame: i32, blit_x: f64) -> f64 {
    frame as f64 * blit_x
}

// @as3 ported fe.graph.BackObj.onoff | Switch background object frame across visual, erase, and light layers.
pub(crate) fn back_obj_onoff(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let mode = arg_i32(c, args, 0, 0);
    if mode > 0 {
        let frame_on = c.get(me.clone(), "frameOn")?;
        if c.truth(frame_on.clone()) {
            set_prop(c, &me, "frame", frame_on)?;
        }
    }
    if mode < 0 {
        let frame_off = c.get(me.clone(), "frameOff")?;
        if c.truth(frame_off.clone()) {
            set_prop(c, &me, "frame", frame_off)?;
        }
    }
    let frame = c.get(me.clone(), "frame")?;
    if c.num(frame.clone()) > 0.0 {
        for layer_key in ["vis", "erase", "light"] {
            let clip = c.get(me.clone(), layer_key)?;
            if c.truth(clip.clone()) {
                c.call(clip, "gotoAndStop", vec![frame.clone()])?;
            }
        }
    }
    Ok(U)
}

// @as3 ported fe.graph.Displ.anim | Advance menu displacement waves, blink timer, weapon bob, rings, and lightning.
pub(crate) fn displ_anim(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let t_anim = get_num(c, &me, "t_anim")? + 1.0;
    set_prop(c, &me, "t_anim", N(t_anim))?;
    let t_klip = get_num(c, &me, "t_klip")? - 1.0;
    set_prop(c, &me, "t_klip", N(t_klip))?;

    if t_klip <= 0.0 {
        let eye = c.get(c.get(me.clone(), "mm")?, "eye")?;
        c.call(eye, "play", vec![])?;
        let next_klip = (c.random() * 110.0 + 60.0).floor();
        set_prop(c, &me, "t_klip", N(next_klip))?;
    }

    let wav_kol = get_num(c, &me, "wavKol")?;
    if 0.0 < wav_kol {
        let wav_arr = c.get(me.clone(), "wavArr")?;
        let spd = get_num(c, &me, "spd")?;
        let dis_x_val = c.get(me.clone(), "disX")?;
        let dis_x = c.num(dis_x_val.clone());
        let dis_y = get_num(c, &me, "disY")?;
        let mut i: i32 = 0;
        while (i as f64) < wav_kol {
            c.tick()?;
            let wave = c.get(wav_arr.clone(), &i.to_string())?;
            let step = wave_step(spd, i);
            let wx = get_num(c, &wave, "x")? - step;
            set_prop(c, &wave, "x", N(wx))?;
            let wy = get_num(c, &wave, "y")? + step * 0.3;
            set_prop(c, &wave, "y", N(wy))?;
            if wx < -dis_x * 2.0 {
                set_prop(c, &wave, "x", dis_x_val.clone())?;
                set_prop(c, &wave, "scaleX", N(c.random() + 2.0))?;
                set_prop(c, &wave, "scaleY", N(3.0))?;
                set_prop(c, &wave, "alpha", N(c.random() * 0.5 + 0.5))?;
            }
            if wy > dis_y {
                set_prop(c, &wave, "y", N(-dis_y))?;
            }
            i = i.wrapping_add(1);
        }
    }

    let displ_bmpd = c.get(me.clone(), "displBmpd")?;
    let displ_stamp = c.get(me.clone(), "displStamp")?;
    let displ_matrix = c.get(me.clone(), "displMatrix")?;
    c.call(displ_bmpd, "draw", vec![displ_stamp, displ_matrix])?;

    let mm = c.get(me.clone(), "mm")?;
    let filter1 = c.get(me.clone(), "displFilter1")?;
    let displ1 = c.get(mm.clone(), "displ1")?;
    set_prop(c, &displ1, "filters", c.array(vec![filter1]))?;
    let filter2 = c.get(me.clone(), "displFilter2")?;
    let displ2 = c.get(mm.clone(), "displ2")?;
    set_prop(c, &displ2, "filters", c.array(vec![filter2]))?;

    let pistol = c.get(mm.clone(), "pistol")?;
    let p_x = get_num(c, &me, "p_x")?;
    let p_y = get_num(c, &me, "p_y")?;
    let (bob_x, bob_y_sub) = pistol_bob_deltas(t_anim);
    set_prop(c, &pistol, "x", N(p_x + bob_x))?;
    set_prop(c, &pistol, "y", N(p_y - bob_y_sub))?;

    let krug1 = c.get(c.get(pistol.clone(), "magic")?, "krug")?;
    set_prop(c, &krug1, "rotation", N(t_anim))?;
    let ring_rot = magic_ring_rotation(t_anim);
    let krug2 = c.get(c.get(pistol, "magic2")?, "krug")?;
    set_prop(c, &krug2, "rotation", N(ring_rot))?;
    let horn_krug = c.get(c.get(c.get(mm, "horn")?, "magic")?, "krug")?;
    set_prop(c, &horn_krug, "rotation", N(ring_rot))?;

    let gr = c.get(me.clone(), "gr")?;
    if c.truth(gr.clone()) {
        let mut t_groza = get_num(c, &me, "t_groza")? - 1.0;
        set_prop(c, &me, "t_groza", N(t_groza))?;
        if t_groza == 0.0 {
            set_prop(c, &gr, "x", N(c.random() * 1800.0))?;
            let gy = c.random() * 350.0;
            set_prop(c, &gr, "y", N(gy))?;
            let scale = lightning_scale(gy);
            set_prop(c, &gr, "scaleY", N(scale))?;
            set_prop(c, &gr, "scaleX", N(scale))?;
            let moln = c.get(c.get(gr.clone(), "moln")?, "moln")?;
            set_prop(c, &moln, "rotation", N(c.random() * 360.0))?;
            let total = get_num(c, &moln, "totalFrames")?;
            c.call(moln, "gotoAndStop", vec![N(random_frame(c, total))])?;
            set_prop(c, &gr, "alpha", N(1.0))?;
            set_prop(c, &gr, "visible", B(true))?;
            let tuchi = c.get(gr.clone(), "tuchi")?;
            set_prop(c, &tuchi, "x", N(-200.0 - c.random() * 400.0))?;
            set_prop(c, &tuchi, "y", N(-200.0 - c.random() * 300.0))?;
        } else if t_groza < 0.0 {
            set_prop(c, &gr, "alpha", N(lightning_alpha(c.random(), t_groza)))?;
            if t_groza < -6.0 && c.random() < 0.1 {
                t_groza = -100.0;
                set_prop(c, &me, "t_groza", N(t_groza))?;
            }
        }
        if t_groza < -30.0 {
            let next_groza = (c.random() * 200.0 + 100.0).floor();
            set_prop(c, &me, "t_groza", N(next_groza))?;
            set_prop(c, &gr, "visible", B(false))?;
        }
    }
    Ok(U)
}

// @as3 ported fe.graph.Grafon.allProgress | Average progressLoad across all registered graphics loaders.
pub(crate) fn grafon_all_progress(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut total = 0.0;
    set_prop(c, &me, "progressLoad", N(0.0))?;
    let gr_loaders = c.get(me.clone(), "grLoaders")?;
    for key in c.items(gr_loaders.clone(), false)? {
        let loader = c.get(gr_loaders.clone(), &c.text(key))?;
        total += get_num(c, &loader, "progressLoad")?;
        set_prop(c, &me, "progressLoad", N(total))?;
    }
    let kol = get_num(c, &c.class("GrLoader"), "kol")?;
    set_prop(c, &me, "progressLoad", N(total / kol))?;
    Ok(U)
}

// @as3 ported fe.graph.Grafon.createCursor | Instantiate a cursor bitmap class and register it with Mouse.
pub(crate) fn grafon_create_cursor(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let cursor_class = arg(args, 0);
    let cursor_name = arg_string(c, args, 1, None);
    let hot_x = arg_i32(c, args, 2, 0);
    let hot_y = arg_i32(c, args, 3, 0);

    let data = c.create("Array", vec![])?;
    let bitmap = c.create(&c.class_name(cursor_class), vec![])?;
    c.call(data.clone(), "push", vec![bitmap])?;

    let cursor_data = c.create("MouseCursorData", vec![])?;
    set_prop(c, &cursor_data, "data", data)?;
    let hot_spot = c.create("Point", vec![N(hot_x as f64), N(hot_y as f64)])?;
    set_prop(c, &cursor_data, "hotSpot", hot_spot)?;

    c.call(
        c.class("Mouse"),
        "registerCursor",
        vec![cursor_name, cursor_data],
    )?;
    Ok(U)
}

// @as3 ported fe.graph.Grafon.getObj | Look up a resource object by name from the specified graphics loader.
pub(crate) fn grafon_get_obj(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let name = arg_string(c, args, 0, None);
    let loader_idx = arg_i32(c, args, 1, 0);
    let gr_loaders = c.get(me, "grLoaders")?;
    let loader = c.get(gr_loaders, &loader_idx.to_string())?;
    let res = c.get(loader, "res")?;
    c.call(res, "getObj", vec![name])
}

// @as3 ported fe.graph.Grafon.setFonSize | Position and scale the background display object to cover the viewport.
pub(crate) fn grafon_set_fon_size(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let stage_w = arg_num(c, args, 0, f64::NAN);
    let stage_h = arg_num(c, args, 1, f64::NAN);
    let vis_fon = c.get(me.clone(), "visFon")?;
    if !c.truth(vis_fon.clone()) {
        return Ok(U);
    }

    let rect_x_val = c.get(me.clone(), "rectX")?;
    let fits_inside = if stage_w > c.num(rect_x_val.clone()) {
        let rect_y_val = c.get(me.clone(), "rectY")?;
        if stage_h > c.num(rect_y_val.clone()) {
            Some(rect_y_val)
        } else {
            None
        }
    } else {
        None
    };

    if let Some(rect_y_val) = fits_inside {
        let visual = c.get(me, "visual")?;
        set_prop(c, &vis_fon, "x", c.get(visual.clone(), "x")?)?;
        set_prop(c, &vis_fon, "y", c.get(visual, "y")?)?;
        set_prop(c, &vis_fon, "width", rect_x_val)?;
        set_prop(c, &vis_fon, "height", rect_y_val)?;
    } else {
        let cur_w = get_num(c, &vis_fon, "width")?;
        let cur_h = get_num(c, &vis_fon, "height")?;
        let (new_w, new_h) = fit_background_size(stage_w, stage_h, cur_w, cur_h);
        set_prop(c, &vis_fon, "y", N(0.0))?;
        set_prop(c, &vis_fon, "x", N(0.0))?;
        if stage_w >= stage_h * (cur_w / cur_h) {
            set_prop(c, &vis_fon, "width", N(new_w))?;
            set_prop(c, &vis_fon, "height", N(new_h))?;
        } else {
            set_prop(c, &vis_fon, "height", N(new_h))?;
            set_prop(c, &vis_fon, "width", N(new_w))?;
        }
    }
    Ok(U)
}

// @as3 ported fe.graph.Grafon.warShadow | Toggle light layer color transform and blend mode for infravision.
pub(crate) fn grafon_war_shadow(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let infravis = get_bool(
        c,
        &c.get(c.get(c.class("World"), "w")?, "pers")?,
        "infravis",
    )?;
    let vis_light = c.get(me.clone(), "visLight")?;
    let transform = c.get(vis_light.clone(), "transform")?;
    if infravis {
        set_prop(
            c,
            &transform,
            "colorTransform",
            c.get(me, "infraTransform")?,
        )?;
        set_prop(c, &vis_light, "blendMode", s("multiply"))?;
    } else {
        set_prop(c, &transform, "colorTransform", c.get(me, "defTransform")?)?;
        set_prop(c, &vis_light, "blendMode", s("normal"))?;
    }
    Ok(U)
}

// @as3 ported fe.graph.Grafon.setLight | Rasterize per-tile visibility alpha into the light BitmapData.
pub(crate) fn grafon_set_light(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let light_bmp = c.get(me.clone(), "lightBmp")?;
    c.call(light_bmp.clone(), "lock", vec![])?;

    let plain_bmp_id = match &light_bmp {
        Id(id) => {
            let rows = c.rows.borrow();
            rows.get(*id)
                .filter(|r| r.class == "BitmapData" && !r.props.contains_key("setPixel32"))
                .map(|_| *id)
        }
        _ => None,
    };

    let loc = c.get(me, "loc")?;
    let space_x = get_num(c, &loc, "spaceX")?;
    if 1.0 < space_x {
        let space_y = get_num(c, &loc, "spaceY")?;
        if 1.0 < space_y {
            let space = c.get(loc, "space")?;
            let mut x = 1.0_f64;
            while x < space_x {
                c.tick()?;
                let col = c.get(space.clone(), &x.to_string())?;
                let px = x as i32;
                let mut y = 1.0_f64;
                while y < space_y {
                    c.tick()?;
                    let tile = c.get(col.clone(), &y.to_string())?;
                    let pixel = light_pixel_value(get_num(c, &tile, "visi")?);
                    if let Some(id) = plain_bmp_id {
                        c.write_pixel(id, px, (y + 1.0) as i32, pixel as i64 as u32, true);
                    } else {
                        c.call(
                            light_bmp.clone(),
                            "setPixel32",
                            vec![N(x), N(y + 1.0), N(pixel)],
                        )?;
                    }
                    y += 1.0;
                }
                x += 1.0;
            }
        }
    }

    c.call(light_bmp, "unlock", vec![])?;
    Ok(U)
}

// @as3 ported fe.graph.Grafon.setMCT | Set the four corner sub-clip frames from tile kont or pont indices.
pub(crate) fn grafon_set_mct(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let mc = arg(args, 0);
    let tile = arg(args, 1);
    let use_kont = arg_bool(c, args, 2, false);
    if c.truth(c.get(mc.clone(), "c1")?) {
        let pairs = if use_kont {
            [
                ("c1", "kont1"),
                ("c2", "kont2"),
                ("c3", "kont3"),
                ("c4", "kont4"),
            ]
        } else {
            [
                ("c1", "pont1"),
                ("c2", "pont2"),
                ("c3", "pont3"),
                ("c4", "pont4"),
            ]
        };
        for (clip_key, tile_key) in pairs {
            let clip = c.get(mc.clone(), clip_key)?;
            let frame = get_num(c, &tile, tile_key)? + 1.0;
            c.call(clip, "gotoAndStop", vec![N(frame)])?;
        }
    }
    Ok(U)
}

// @as3 ported fe.graph.Grafon.drawSats | Clear satsBmp and snapshot the current visual container into it.
pub(crate) fn grafon_draw_sats(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let sats_bmp = c.get(me.clone(), "satsBmp")?;
    let rect = c.get(sats_bmp.clone(), "rect")?;
    c.call(sats_bmp.clone(), "fillRect", vec![rect, N(0.0)])?;
    let visual = c.get(me, "visual")?;
    let matrix = c.create("Matrix", vec![])?;
    c.call(sats_bmp, "draw", vec![visual, matrix])?;
    Ok(U)
}

// @as3 ported fe.graph.Grafon.onSats | Toggle visibility between cached sats bitmap and live object layer 2.
pub(crate) fn grafon_on_sats(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let enabled = arg_bool(c, args, 0, false);
    set_prop(c, &c.get(me.clone(), "visSats")?, "visible", B(enabled))?;
    let layer2 = c.get(c.get(me, "visObjs")?, "2")?;
    set_prop(c, &layer2, "visible", B(!enabled))?;
    Ok(U)
}

// @as3 ported fe.graph.Grafon.decal | Stamp an erase and/or color decal onto frontBmp while preserving alpha.
pub(crate) fn grafon_decal(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let erase_cls = arg(args, 0);
    let draw_cls = arg(args, 1);
    let x = arg_num(c, args, 2, f64::NAN);
    let y = arg_num(c, args, 3, f64::NAN);
    let scale = arg_num(c, args, 4, 1.0);
    let rotation = arg_num(c, args, 5, 0.0);
    let blend_mode = arg_string(c, args, 6, Some("normal"));

    let matrix = c.create("Matrix", vec![])?;
    set_prop(c, &me, "m", matrix.clone())?;
    if scale != 1.0 {
        c.call(matrix.clone(), "scale", vec![N(scale), N(scale)])?;
    }
    if rotation != 0.0 {
        c.call(matrix.clone(), "rotate", vec![N(rotation)])?;
    }
    set_prop(c, &matrix, "tx", N(x))?;
    set_prop(c, &matrix, "ty", N(y))?;

    if c.truth(erase_cls.clone()) {
        let erase_mc = c.create(&c.class_name(erase_cls), vec![])?;
        let total = get_num(c, &erase_mc, "totalFrames")?;
        if total > 1.0 {
            c.call(
                erase_mc.clone(),
                "gotoAndStop",
                vec![N(random_frame(c, total))],
            )?;
        }
        let front_bmp = c.get(me.clone(), "frontBmp")?;
        c.call(
            front_bmp,
            "draw",
            vec![erase_mc, matrix.clone(), Null, s("erase"), Null, B(true)],
        )?;
    }

    if c.truth(draw_cls.clone()) {
        let draw_mc = c.create(&c.class_name(draw_cls), vec![])?;
        let total = get_num(c, &draw_mc, "totalFrames")?;
        if total > 1.0 {
            c.call(
                draw_mc.clone(),
                "gotoAndStop",
                vec![N(random_frame(c, total))],
            )?;
        }
        set_prop(c, &draw_mc, "scaleY", N(scale))?;
        set_prop(c, &draw_mc, "scaleX", N(scale))?;
        set_prop(c, &draw_mc, "rotation", N(rotation))?;

        let buf_w = decal_buffer_size(get_num(c, &draw_mc, "width")?);
        let buf_h = decal_buffer_size(get_num(c, &draw_mc, "height")?);
        let scratch = c.create("BitmapData", vec![N(buf_w), N(buf_h), B(false), N(0.0)])?;

        let (dst_x, ox) = decal_blit_offset(x, buf_w);
        let (dst_y, oy) = decal_blit_offset(y, buf_h);
        // Preserves original AS3 rectangle arguments (passes right/bottom coordinates as width/height).
        let copy_rect = c.create(
            "Rectangle",
            vec![
                N(dst_x),
                N(dst_y),
                N(x + buf_w / 2.0 + ox),
                N(y + buf_h / 2.0 + oy),
            ],
        )?;
        let zero_pt = c.create("Point", vec![N(0.0), N(0.0)])?;
        let front_bmp = c.get(me, "frontBmp")?;
        let channel_cls = c.class("BitmapDataChannel");
        let alpha_ch = c.get(channel_cls.clone(), "ALPHA")?;
        let green_ch = c.get(channel_cls, "GREEN")?;

        c.call(
            scratch.clone(),
            "copyChannel",
            vec![
                front_bmp.clone(),
                copy_rect,
                zero_pt,
                alpha_ch.clone(),
                green_ch.clone(),
            ],
        )?;

        let color_tx = if matches!(&blend_mode, S(mode) if mode == "normal") {
            c.get(c.get(c.get(c.class("World"), "w")?, "loc")?, "cTransform")?
        } else {
            Null
        };
        c.call(
            front_bmp.clone(),
            "draw",
            vec![draw_mc, matrix, color_tx, blend_mode, Null, B(true)],
        )?;

        let restore_rect = c.create("Rectangle", vec![N(0.0), N(0.0), N(buf_w), N(buf_h)])?;
        let restore_pt = c.create("Point", vec![N(dst_x), N(dst_y)])?;
        c.call(
            front_bmp,
            "copyChannel",
            vec![scratch, restore_rect, restore_pt, green_ch, alpha_ch],
        )?;
    }
    Ok(U)
}

// @as3 ported fe.graph.Grafon.gwall | Draw a ground-wall tile clip onto frontBmp at the given tile grid position.
pub(crate) fn grafon_gwall(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let tile_gx = arg_i32(c, args, 0, 0);
    let tile_gy = arg_i32(c, args, 1, 0);
    let matrix = c.create("Matrix", vec![])?;
    let tile_cls = c.class("Tile");
    let tile_x = get_num(c, &tile_cls, "tileX")?;
    let tile_y = get_num(c, &tile_cls, "tileY")?;
    set_prop(c, &matrix, "tx", N(tile_gx as f64 * tile_x))?;
    set_prop(c, &matrix, "ty", N(tile_gy as f64 * tile_y))?;
    let wall = c.create("tileGwall", vec![])?;
    let front_bmp = c.get(me, "frontBmp")?;
    c.call(front_bmp, "draw", vec![wall, matrix])?;
    Ok(U)
}

// @as3 ported fe.graph.Grafon.paint | Stamp a brush stroke onto backBmp while preserving the region's alpha channel.
pub(crate) fn grafon_paint(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let x1 = arg_i32(c, args, 0, 0);
    let y1 = arg_i32(c, args, 1, 0);
    let x2 = arg_i32(c, args, 2, 0);
    let y2 = arg_i32(c, args, 3, 0);
    let use_pa = arg_bool(c, args, 4, false);

    let brush = c.get(me.clone(), if use_pa { "pa" } else { "pb" })?;
    let (steps, step_x, step_y, left, right, top, bottom) = paint_stroke_params(x1, y1, x2, y2);

    let br_point = c.get(me.clone(), "brPoint")?;
    let br_rect = c.get(me.clone(), "brRect")?;
    set_prop(c, &br_point, "x", N(0.0))?;
    set_prop(c, &br_point, "y", N(0.0))?;
    set_prop(c, &br_rect, "left", N(left as f64))?;
    set_prop(c, &br_rect, "right", N(right as f64))?;
    set_prop(c, &br_rect, "top", N(top as f64))?;
    set_prop(c, &br_rect, "bottom", N(bottom as f64))?;

    let br_data = c.get(me.clone(), "brData")?;
    let back_bmp = c.get(me.clone(), "backBmp")?;
    let channel_cls = c.class("BitmapDataChannel");
    let alpha_ch = c.get(channel_cls.clone(), "ALPHA")?;
    let green_ch = c.get(channel_cls, "GREEN")?;
    c.call(
        br_data.clone(),
        "copyChannel",
        vec![
            back_bmp.clone(),
            br_rect.clone(),
            br_point.clone(),
            alpha_ch.clone(),
            green_ch.clone(),
        ],
    )?;

    if steps >= 1 {
        let pm = c.get(me.clone(), "pm")?;
        let br_trans = c.get(me, "brTrans")?;
        let mut i = 1.0_f64;
        while i <= steps as f64 {
            c.tick()?;
            set_prop(c, &pm, "tx", N(x1 as f64 + step_x * i))?;
            set_prop(c, &pm, "ty", N(y1 as f64 + step_y * i))?;
            c.call(
                back_bmp.clone(),
                "draw",
                vec![
                    brush.clone(),
                    pm.clone(),
                    br_trans.clone(),
                    s("normal"),
                    Null,
                    B(false),
                ],
            )?;
            i += 1.0;
        }
    }

    set_prop(c, &br_point, "x", N(left as f64))?;
    set_prop(c, &br_point, "y", N(top as f64))?;
    set_prop(c, &br_rect, "left", N(0.0))?;
    set_prop(c, &br_rect, "right", N(right as f64 - left as f64))?;
    set_prop(c, &br_rect, "top", N(0.0))?;
    set_prop(c, &br_rect, "bottom", N(bottom as f64 - top as f64))?;
    c.call(
        back_bmp,
        "copyChannel",
        vec![br_data, br_rect, br_point, green_ch, alpha_ch],
    )?;
    Ok(U)
}

// @as3 ported fe.graph.Grafon.specEffect | Apply or clear screen-space color-matrix and blur filters.
pub(crate) fn grafon_spec_effect(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let effect_id = arg_num(c, args, 0, 0.0);
    if effect_id == 0.0 {
        set_prop(c, &c.get(me.clone(), "visual")?, "filters", c.array(vec![]))?;
        set_prop(c, &c.get(me, "visFon")?, "filters", c.array(vec![]))?;
    } else if let Some(matrix) = spec_color_matrix(effect_id) {
        let filter = c.create(
            "ColorMatrixFilter",
            vec![c.array(matrix.iter().copied().map(N).collect())],
        )?;
        set_prop(c, &c.get(me, "visual")?, "filters", c.array(vec![filter]))?;
    } else if effect_id > 100.0 {
        let blur = effect_id - 100.0;
        let vis_blur = c.create("BlurFilter", vec![N(blur), N(blur)])?;
        set_prop(
            c,
            &c.get(me.clone(), "visual")?,
            "filters",
            c.array(vec![vis_blur]),
        )?;
        let fon_blur = c.create("BlurFilter", vec![N(blur), N(blur)])?;
        set_prop(c, &c.get(me, "visFon")?, "filters", c.array(vec![fon_blur]))?;
    }
    Ok(U)
}

// @as3 ported fe.graph.Part.Part | Empty constructor for Part display objects.
pub(crate) fn part_ctor(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(U)
}

// @as3 ported fe.graph.Part.blit | Copy the requested horizontal frame strip from blitData into visData.
pub(crate) fn part_blit(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let frame = arg_i32(c, args, 0, 0);
    let blit_rect = c.get(me.clone(), "blitRect")?;
    let blit_x = get_num(c, &me, "blitX")?;
    set_prop(c, &blit_rect, "x", N(blit_offset_x(frame, blit_x)))?;
    set_prop(c, &blit_rect, "y", N(0.0))?;
    let vis_data = c.get(me.clone(), "visData")?;
    let blit_data = c.get(me.clone(), "blitData")?;
    let blit_point = c.get(me, "blitPoint")?;
    c.call(
        vis_data,
        "copyPixels",
        vec![blit_data, blit_rect, blit_point],
    )?;
    Ok(U)
}

// @as3 ported fe.graph.Part.initVis | Instantiate a Part MovieClip, pick its frame/playback mode, and apply transform.
pub(crate) fn part_init_vis(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let frame = arg_i32(c, args, 0, 0);
    let v_class = c.get(me.clone(), "vClass")?;
    if c.truth(v_class.clone()) {
        let vis = c.create(&c.class_name(v_class), vec![])?;
        set_prop(c, &me, "vis", vis.clone())?;
        if frame == 0 {
            let total = get_num(c, &vis, "totalFrames")?;
            c.call(vis.clone(), "gotoAndStop", vec![N(random_frame(c, total))])?;
        } else {
            c.call(vis.clone(), "gotoAndStop", vec![N(frame as f64)])?;
        }
        let is_anim = get_num(c, &me, "isAnim")?;
        if is_anim == 0.0 {
            set_prop(c, &vis, "cacheAsBitmap", B(true))?;
        } else if is_anim == 2.0 {
            let total = get_num(c, &vis, "totalFrames")?;
            c.call(vis.clone(), "gotoAndPlay", vec![N(random_frame(c, total))])?;
        } else {
            c.call(vis.clone(), "gotoAndPlay", vec![N(frame as f64 + 1.0)])?;
        }
        set_prop(c, &vis, "x", c.get(me.clone(), "X")?)?;
        set_prop(c, &vis, "y", c.get(me.clone(), "Y")?)?;
        set_prop(c, &vis, "rotation", c.get(me, "r")?)?;
        return Ok(U);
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
        static CALL_LOG: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }

    fn clear_log() {
        CALL_LOG.with(|log| log.borrow_mut().clear());
    }

    fn take_log() -> Vec<String> {
        CALL_LOG.with(|log| log.borrow_mut().drain(..).collect())
    }

    fn fmt_val(c: &Runtime, v: &V) -> String {
        match v {
            Null => "null".into(),
            U => "undef".into(),
            B(b) => b.to_string(),
            N(n) => format!("{n:.6}"),
            S(st) => format!("\"{st}\""),
            Id(_) => c.class_name(v.clone()),
            _ => format!("{v:?}"),
        }
    }

    fn test_host(c: &Runtime, obj: V, name: &str, args: &[V]) -> Result<V> {
        let class = c.class_name(obj.clone());
        let formatted_args: Vec<String> = args.iter().map(|v| fmt_val(c, v)).collect();
        let entry = format!("{class}.{name}({})", formatted_args.join(","));

        if name == "new" {
            CALL_LOG.with(|log| log.borrow_mut().push(entry));
            let inst = c.instance(&class);
            if matches!(class.as_str(), "EraseClip" | "DrawClip" | "PartClip") {
                c.set(inst.clone(), "totalFrames", N(4.0))?;
                c.set(inst.clone(), "width", N(10.0))?;
                c.set(inst.clone(), "height", N(8.0))?;
            }
            return Ok(inst);
        }

        match (class.as_str(), name) {
            ("ResLoader", "getObj") => {
                CALL_LOG.with(|log| log.borrow_mut().push(entry));
                Ok(S(format!("obj:{}", c.text(arg(args, 0)))))
            }
            ("Mouse", "registerCursor") => {
                let cursor_data = arg(args, 1);
                let hs = c.get(cursor_data, "hotSpot")?;
                let hx = get_num(c, &hs, "x")?;
                let hy = get_num(c, &hs, "y")?;
                CALL_LOG.with(|log| {
                    log.borrow_mut().push(format!(
                        "Mouse.registerCursor({},{hx},{hy})",
                        fmt_val(c, &arg(args, 0))
                    ))
                });
                Ok(U)
            }
            ("BitmapData", "copyChannel") => {
                let rect = arg(args, 1);
                let pt = arg(args, 2);
                let rect_str = format!(
                    "[{},{},{},{};l={},r={},t={},b={}]",
                    fmt_val(c, &c.get(rect.clone(), "x")?),
                    fmt_val(c, &c.get(rect.clone(), "y")?),
                    fmt_val(c, &c.get(rect.clone(), "width")?),
                    fmt_val(c, &c.get(rect.clone(), "height")?),
                    fmt_val(c, &c.get(rect.clone(), "left")?),
                    fmt_val(c, &c.get(rect.clone(), "right")?),
                    fmt_val(c, &c.get(rect.clone(), "top")?),
                    fmt_val(c, &c.get(rect, "bottom")?),
                );
                let pt_str = format!(
                    "({},{})",
                    fmt_val(c, &c.get(pt.clone(), "x")?),
                    fmt_val(c, &c.get(pt, "y")?),
                );
                CALL_LOG.with(|log| {
                    log.borrow_mut().push(format!(
                        "BitmapData.copyChannel({rect_str},{pt_str},{},{})",
                        fmt_val(c, &arg(args, 3)),
                        fmt_val(c, &arg(args, 4)),
                    ))
                });
                Ok(U)
            }
            ("BitmapData", "draw") => {
                let mat = arg(args, 1);
                let tx = fmt_val(c, &c.get(mat.clone(), "tx")?);
                let ty = fmt_val(c, &c.get(mat.clone(), "ty")?);
                let a = fmt_val(c, &c.get(mat.clone(), "a")?);
                let d = fmt_val(c, &c.get(mat, "d")?);
                CALL_LOG.with(|log| {
                    log.borrow_mut().push(format!(
                        "BitmapData.draw({};m=({a},{d},{tx},{ty});ct={};bm={};sm={})",
                        fmt_val(c, &arg(args, 0)),
                        fmt_val(c, &arg(args, 2)),
                        fmt_val(c, &arg(args, 3)),
                        fmt_val(c, &arg(args, 5)),
                    ))
                });
                Ok(U)
            }
            ("BitmapData", "fillRect" | "copyPixels") => {
                CALL_LOG.with(|log| log.borrow_mut().push(entry));
                Ok(U)
            }
            ("Matrix", "scale" | "rotate") => {
                CALL_LOG.with(|log| log.borrow_mut().push(entry));
                Ok(U)
            }
            (_, "gotoAndStop" | "gotoAndPlay" | "play") => {
                CALL_LOG.with(|log| log.borrow_mut().push(entry));
                Ok(U)
            }
            _ => Err(crate::Flow::Unbound(format!("{class}.{name}"))),
        }
    }

    fn pair_runtimes(seed: u64) -> (Runtime, Runtime) {
        (Runtime::new(seed, test_host), Runtime::new(seed, test_host))
    }

    fn filter_snapshot(c: &Runtime, obj: &V) -> Vec<String> {
        let filters = c.get(obj.clone(), "filters").unwrap();
        c.items(filters, true)
            .unwrap()
            .into_iter()
            .map(|f| {
                let cls = c.class_name(f.clone());
                match cls.as_str() {
                    "ColorMatrixFilter" => {
                        let m = c.get(f, "matrix").unwrap();
                        let vals: Vec<String> = c
                            .items(m, true)
                            .unwrap()
                            .into_iter()
                            .map(|v| format!("{:.4}", c.num(v)))
                            .collect();
                        format!("ColorMatrixFilter([{}])", vals.join(","))
                    }
                    "BlurFilter" => format!(
                        "BlurFilter({},{})",
                        c.num(c.get(f.clone(), "blurX").unwrap()),
                        c.num(c.get(f, "blurY").unwrap())
                    ),
                    _ => cls,
                }
            })
            .collect()
    }

    #[test]
    fn pure_helpers_match_expected_math() {
        assert_eq!(wave_step(2.0, 0), 2.0);
        assert_eq!(wave_step(2.0, 3), 3.5);
        assert_eq!(pistol_bob_deltas(0.0), (0.0, 0.0));
        assert_eq!(magic_ring_rotation(100.0), 157.0);
        assert_eq!(lightning_scale(400.0), 0.5);
        assert_eq!(lightning_alpha(1.0, 0.0), 1.0);
        assert!(lightning_alpha(f64::NAN, 0.0).is_nan());
        assert_eq!(
            fit_background_size(1000.0, 500.0, 200.0, 200.0),
            (1000.0, 1000.0)
        );
        assert_eq!(
            fit_background_size(400.0, 600.0, 200.0, 100.0),
            (1200.0, 600.0)
        );
        assert_eq!(light_pixel_value(0.0), 4_278_190_080.0);
        assert_eq!(light_pixel_value(0.5), 127.0 * 16_777_216.0);
        assert_eq!(light_pixel_value(1.0), 0.0);
        assert_eq!(decal_buffer_size(10.0), 14.0);
        assert_eq!(decal_buffer_size(-5.0), 0.0); // round(-0.5) == 0 in AS3
        assert_eq!(decal_blit_offset(5.0, 20.0), (0.0, 5.0));
        assert_eq!(decal_blit_offset(50.0, 20.0), (40.0, 0.0));
        let (steps, dx, dy, l, r, t, b) = paint_stroke_params(10, 20, 10, 20);
        assert_eq!((steps, l, r, t, b), (0, -15, 35, -5, 45));
        assert!(dx.is_nan() && dy.is_nan());
        assert_eq!(spec_color_matrix(0.0), None);
        assert_eq!(spec_color_matrix(5.0).unwrap()[6], 6.75);
        assert_eq!(spec_color_matrix(7.0), None);
        assert_eq!(blit_offset_x(4, 32.0), 128.0);
    }

    #[test]
    fn back_obj_onoff_matches_legacy() {
        for (mode, frame_on, frame_off, init_frame, has_layers) in [
            (1, 2, 3, 1, (true, true, true)),
            (-1, 2, 3, 1, (true, false, true)),
            (0, 2, 3, 0, (true, true, true)),
            (1, 0, 0, 4, (false, false, false)),
            (-1, 5, 0, 2, (false, true, false)),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let setup = |c: &Runtime| {
                let obj = c.instance("BackObj");
                c.set(obj.clone(), "frameOn", N(frame_on as f64)).unwrap();
                c.set(obj.clone(), "frameOff", N(frame_off as f64)).unwrap();
                c.set(obj.clone(), "frame", N(init_frame as f64)).unwrap();
                c.set(
                    obj.clone(),
                    "vis",
                    if has_layers.0 {
                        c.instance("MovieClip")
                    } else {
                        Null
                    },
                )
                .unwrap();
                c.set(
                    obj.clone(),
                    "erase",
                    if has_layers.1 {
                        c.instance("MovieClip")
                    } else {
                        Null
                    },
                )
                .unwrap();
                c.set(
                    obj.clone(),
                    "light",
                    if has_layers.2 {
                        c.instance("MovieClip")
                    } else {
                        Null
                    },
                )
                .unwrap();
                obj
            };
            let on = setup(&cn);
            let ol = setup(&cl);
            let args = [N(mode as f64)];
            clear_log();
            let rn = back_obj_onoff(&cn, on.clone(), &args);
            let ln = take_log();
            clear_log();
            let rl = call_legacy(&cl, "BackObj", "onoff", ol.clone(), &args);
            let ll = take_log();
            assert_same_result(&rn, &rl, "BackObj.onoff");
            assert_eq!(ln, ll, "BackObj.onoff log");
            assert_same_prop(&cn, &on, &cl, &ol, "frame", "BackObj.onoff");
        }
    }

    #[test]
    fn displ_anim_matches_legacy() {
        for (t_klip, t_groza, has_gr, wav_kol, label) in [
            (1.0, 1.0, true, 2, "blink and lightning trigger"),
            (5.0, -5.0, true, 2, "lightning flicker"),
            (5.0, -30.0, true, 1, "lightning reset"),
            (5.0, 10.0, false, 0, "no lightning no waves"),
            (5.0, -8.0, true, 2, "lightning early abort check"),
        ] {
            let (cn, cl) = pair_runtimes(42);
            let setup = |c: &Runtime| {
                let d = c.instance("Displ");
                c.set(d.clone(), "t_anim", N(12.0)).unwrap();
                c.set(d.clone(), "t_klip", N(t_klip)).unwrap();
                c.set(d.clone(), "t_groza", N(t_groza)).unwrap();
                c.set(d.clone(), "spd", N(3.0)).unwrap();
                c.set(d.clone(), "disX", N(10.0)).unwrap();
                c.set(d.clone(), "disY", N(10.0)).unwrap();
                c.set(d.clone(), "p_x", N(100.0)).unwrap();
                c.set(d.clone(), "p_y", N(200.0)).unwrap();
                c.set(d.clone(), "wavKol", N(wav_kol as f64)).unwrap();

                let mut waves = Vec::new();
                for i in 0..wav_kol {
                    let w = c.instance("MovieClip");
                    c.set(w.clone(), "x", N(if i == 0 { -18.0 } else { 5.0 }))
                        .unwrap();
                    c.set(w.clone(), "y", N(if i == 0 { 9.5 } else { 2.0 }))
                        .unwrap();
                    c.set(w.clone(), "scaleX", N(1.0)).unwrap();
                    c.set(w.clone(), "scaleY", N(1.0)).unwrap();
                    c.set(w.clone(), "alpha", N(1.0)).unwrap();
                    waves.push(w);
                }
                c.set(d.clone(), "wavArr", c.array(waves.clone())).unwrap();
                c.set(d.clone(), "displBmpd", c.bitmap(4, 4, 0).unwrap())
                    .unwrap();
                c.set(d.clone(), "displStamp", c.instance("MovieClip"))
                    .unwrap();
                c.set(
                    d.clone(),
                    "displMatrix",
                    c.create("Matrix", vec![]).unwrap(),
                )
                .unwrap();
                c.set(d.clone(), "displFilter1", c.object(&[("id", N(1.0))]))
                    .unwrap();
                c.set(d.clone(), "displFilter2", c.object(&[("id", N(2.0))]))
                    .unwrap();

                let k1 = c.instance("MovieClip");
                let k2 = c.instance("MovieClip");
                let kh = c.instance("MovieClip");
                let pistol = c.object(&[
                    ("magic", c.object(&[("krug", k1.clone())])),
                    ("magic2", c.object(&[("krug", k2.clone())])),
                ]);
                let mm = c.object(&[
                    ("eye", c.instance("MovieClip")),
                    ("displ1", c.instance("MovieClip")),
                    ("displ2", c.instance("MovieClip")),
                    ("pistol", pistol.clone()),
                    (
                        "horn",
                        c.object(&[("magic", c.object(&[("krug", kh.clone())]))]),
                    ),
                ]);
                c.set(d.clone(), "mm", mm).unwrap();

                let gr = if has_gr {
                    let moln = c.instance("MovieClip");
                    c.set(moln.clone(), "totalFrames", N(6.0)).unwrap();
                    let tuchi = c.instance("MovieClip");
                    let g = c.object(&[
                        ("moln", c.object(&[("moln", moln)])),
                        ("tuchi", tuchi),
                        ("visible", B(false)),
                    ]);
                    c.set(d.clone(), "gr", g.clone()).unwrap();
                    Some(g)
                } else {
                    c.set(d.clone(), "gr", Null).unwrap();
                    None
                };
                (d, waves, pistol, k1, k2, kh, gr)
            };
            let (dn, wn, pn, k1n, k2n, khn, gn) = setup(&cn);
            let (dl, wl, pl, k1l, k2l, khl, gl) = setup(&cl);

            clear_log();
            let rn = displ_anim(&cn, dn.clone(), &[]);
            let ln = take_log();
            clear_log();
            let rl = call_legacy(&cl, "Displ", "anim", dl.clone(), &[]);
            let ll = take_log();
            assert_same_result(&rn, &rl, label);
            assert_eq!(ln, ll, "{label}: log");
            assert_eq!(
                snapshot_props(&cn, &dn),
                snapshot_props(&cl, &dl),
                "{label}: Displ props"
            );
            assert_eq!(
                snapshot_props(&cn, &pn),
                snapshot_props(&cl, &pl),
                "{label}: pistol props"
            );
            assert_eq!(
                snapshot_props(&cn, &k1n),
                snapshot_props(&cl, &k1l),
                "{label}: krug1"
            );
            assert_eq!(
                snapshot_props(&cn, &k2n),
                snapshot_props(&cl, &k2l),
                "{label}: krug2"
            );
            assert_eq!(
                snapshot_props(&cn, &khn),
                snapshot_props(&cl, &khl),
                "{label}: horn krug"
            );
            for (a, b) in wn.iter().zip(wl.iter()) {
                assert_eq!(
                    snapshot_props(&cn, a),
                    snapshot_props(&cl, b),
                    "{label}: wave"
                );
            }
            if let (Some(ga), Some(gb)) = (gn, gl) {
                assert_eq!(
                    snapshot_props(&cn, &ga),
                    snapshot_props(&cl, &gb),
                    "{label}: gr"
                );
            }
        }
    }

    #[test]
    fn grafon_simple_methods_match_legacy() {
        // allProgress
        let (cn, cl) = pair_runtimes(1);
        let setup_prog = |c: &Runtime| {
            c.set(c.class("GrLoader"), "kol", N(4.0)).unwrap();
            let loaders = c.array(vec![
                c.object(&[("progressLoad", N(0.25))]),
                c.object(&[("progressLoad", N(0.75))]),
                c.object(&[("progressLoad", N(1.0))]),
                c.object(&[("progressLoad", N(0.5))]),
            ]);
            let g = c.instance("Grafon");
            c.set(g.clone(), "grLoaders", loaders).unwrap();
            g
        };
        let gn = setup_prog(&cn);
        let gl = setup_prog(&cl);
        assert_same_result(
            &grafon_all_progress(&cn, gn.clone(), &[]),
            &call_legacy(&cl, "Grafon", "allProgress", gl.clone(), &[]),
            "Grafon.allProgress",
        );
        assert_same_prop(&cn, &gn, &cl, &gl, "progressLoad", "Grafon.allProgress");

        // createCursor
        let (cn, cl) = pair_runtimes(1);
        let gn = cn.instance("Grafon");
        let gl = cl.instance("Grafon");
        let args_n = [cn.class("CursorBmp"), s("aim"), N(5.0), N(7.0)];
        let args_l = [cl.class("CursorBmp"), s("aim"), N(5.0), N(7.0)];
        clear_log();
        let rn = grafon_create_cursor(&cn, gn, &args_n);
        let ln = take_log();
        clear_log();
        let rl = call_legacy(&cl, "Grafon", "createCursor", gl, &args_l);
        let ll = take_log();
        assert_same_result(&rn, &rl, "Grafon.createCursor");
        assert_eq!(ln, ll, "Grafon.createCursor log");

        // getObj
        let (cn, cl) = pair_runtimes(1);
        let setup_get = |c: &Runtime| {
            let loaders = c.array(vec![
                c.object(&[("res", c.instance("ResLoader"))]),
                c.object(&[("res", c.instance("ResLoader"))]),
            ]);
            let g = c.instance("Grafon");
            c.set(g.clone(), "grLoaders", loaders).unwrap();
            g
        };
        let gn = setup_get(&cn);
        let gl = setup_get(&cl);
        let args = [s("hero"), N(1.0)];
        assert_same_result(
            &grafon_get_obj(&cn, gn, &args),
            &call_legacy(&cl, "Grafon", "getObj", gl, &args),
            "Grafon.getObj",
        );

        // warShadow
        for infra in [true, false] {
            let (cn, cl) = pair_runtimes(1);
            let setup = |c: &Runtime| {
                let pers = c.object(&[("infravis", B(infra))]);
                c.set(c.class("World"), "w", c.object(&[("pers", pers)]))
                    .unwrap();
                let transform = c.object(&[]);
                let vis_light = c.object(&[("transform", transform.clone())]);
                let g = c.instance("Grafon");
                c.set(g.clone(), "visLight", vis_light.clone()).unwrap();
                c.set(g.clone(), "infraTransform", c.object(&[("k", s("infra"))]))
                    .unwrap();
                c.set(g.clone(), "defTransform", c.object(&[("k", s("def"))]))
                    .unwrap();
                (g, vis_light, transform)
            };
            let (gn, vn, tn) = setup(&cn);
            let (gl, vl, tl) = setup(&cl);
            assert_same_result(
                &grafon_war_shadow(&cn, gn, &[]),
                &call_legacy(&cl, "Grafon", "warShadow", gl, &[]),
                "Grafon.warShadow",
            );
            assert_same_prop(&cn, &vn, &cl, &vl, "blendMode", "warShadow");
            assert_eq!(
                snapshot_props(&cn, &tn),
                snapshot_props(&cl, &tl),
                "warShadow transform"
            );
        }

        // setMCT
        for (has_c1, use_kont) in [(true, true), (true, false), (false, true)] {
            let (cn, cl) = pair_runtimes(1);
            let setup = |c: &Runtime| {
                let mc = c.object(&[
                    (
                        "c1",
                        if has_c1 {
                            c.instance("MovieClip")
                        } else {
                            Null
                        },
                    ),
                    ("c2", c.instance("MovieClip")),
                    ("c3", c.instance("MovieClip")),
                    ("c4", c.instance("MovieClip")),
                ]);
                let tile = c.object(&[
                    ("kont1", N(1.0)),
                    ("kont2", N(2.0)),
                    ("kont3", N(3.0)),
                    ("kont4", N(4.0)),
                    ("pont1", N(5.0)),
                    ("pont2", N(6.0)),
                    ("pont3", N(7.0)),
                    ("pont4", N(8.0)),
                ]);
                (c.instance("Grafon"), mc, tile)
            };
            let (gn, mn, tn) = setup(&cn);
            let (gl, ml, tl) = setup(&cl);
            clear_log();
            let rn = grafon_set_mct(&cn, gn, &[mn, tn, B(use_kont)]);
            let ln = take_log();
            clear_log();
            let rl = call_legacy(&cl, "Grafon", "setMCT", gl, &[ml, tl, B(use_kont)]);
            let ll = take_log();
            assert_same_result(&rn, &rl, "Grafon.setMCT");
            assert_eq!(ln, ll, "Grafon.setMCT log");
        }

        // drawSats
        let (cn, cl) = pair_runtimes(1);
        let setup_sats = |c: &Runtime| {
            let g = c.instance("Grafon");
            c.set(g.clone(), "satsBmp", c.bitmap(4, 4, 0).unwrap())
                .unwrap();
            c.set(g.clone(), "visual", c.instance("MovieClip")).unwrap();
            g
        };
        let gn = setup_sats(&cn);
        let gl = setup_sats(&cl);
        clear_log();
        let rn = grafon_draw_sats(&cn, gn, &[]);
        let ln = take_log();
        clear_log();
        let rl = call_legacy(&cl, "Grafon", "drawSats", gl, &[]);
        let ll = take_log();
        assert_same_result(&rn, &rl, "Grafon.drawSats");
        assert_eq!(ln, ll, "Grafon.drawSats log");

        // onSats
        for on in [true, false] {
            let (cn, cl) = pair_runtimes(1);
            let setup = |c: &Runtime| {
                let vis_sats = c.object(&[]);
                let layer2 = c.object(&[]);
                let vis_objs = c.array(vec![c.object(&[]), c.object(&[]), layer2.clone()]);
                let g = c.instance("Grafon");
                c.set(g.clone(), "visSats", vis_sats.clone()).unwrap();
                c.set(g.clone(), "visObjs", vis_objs).unwrap();
                (g, vis_sats, layer2)
            };
            let (gn, sn, l2n) = setup(&cn);
            let (gl, sl, l2l) = setup(&cl);
            assert_same_result(
                &grafon_on_sats(&cn, gn, &[B(on)]),
                &call_legacy(&cl, "Grafon", "onSats", gl, &[B(on)]),
                "Grafon.onSats",
            );
            assert_same_prop(&cn, &sn, &cl, &sl, "visible", "onSats visSats");
            assert_same_prop(&cn, &l2n, &cl, &l2l, "visible", "onSats layer2");
        }
    }

    #[test]
    fn grafon_set_fon_size_matches_legacy() {
        for (has_fon, sw, sh, rx, ry, cw, ch) in [
            (false, 800.0, 600.0, 640.0, 480.0, 400.0, 300.0),
            (true, 800.0, 600.0, 640.0, 480.0, 400.0, 300.0),
            (true, 500.0, 600.0, 640.0, 480.0, 800.0, 400.0),
            (true, 1000.0, 300.0, 1200.0, 800.0, 400.0, 400.0),
            (true, f64::NAN, 300.0, 640.0, 480.0, 400.0, 400.0),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let setup = |c: &Runtime| {
                let fon = if has_fon {
                    let o = c.object(&[("width", N(cw)), ("height", N(ch))]);
                    Some(o)
                } else {
                    None
                };
                let g = c.instance("Grafon");
                c.set(g.clone(), "visFon", fon.clone().unwrap_or(Null))
                    .unwrap();
                c.set(g.clone(), "rectX", N(rx)).unwrap();
                c.set(g.clone(), "rectY", N(ry)).unwrap();
                c.set(
                    g.clone(),
                    "visual",
                    c.object(&[("x", N(11.0)), ("y", N(22.0))]),
                )
                .unwrap();
                (g, fon)
            };
            let (gn, fn_) = setup(&cn);
            let (gl, fl) = setup(&cl);
            let args = [N(sw), N(sh)];
            assert_same_result(
                &grafon_set_fon_size(&cn, gn, &args),
                &call_legacy(&cl, "Grafon", "setFonSize", gl, &args),
                "Grafon.setFonSize",
            );
            if let (Some(a), Some(b)) = (fn_, fl) {
                assert_eq!(
                    snapshot_props(&cn, &a),
                    snapshot_props(&cl, &b),
                    "visFon props"
                );
            }
        }
    }

    #[test]
    fn grafon_set_light_matches_legacy_pixels() {
        let (cn, cl) = pair_runtimes(1);
        let setup = |c: &Runtime| {
            let bmp = c.bitmap(5, 6, 0x11223344).unwrap();
            let space_cols = vec![
                c.array(vec![]), // x = 0 unused
                c.array(vec![
                    c.object(&[("visi", N(0.2))]),
                    c.object(&[("visi", N(0.0))]),
                    c.object(&[("visi", N(0.5))]),
                    c.object(&[("visi", N(1.0))]),
                ]),
                c.array(vec![
                    c.object(&[("visi", N(0.9))]),
                    c.object(&[("visi", N(0.25))]),
                    c.object(&[("visi", N(-0.2))]),
                    c.object(&[("visi", N(1.5))]),
                ]),
                c.array(vec![
                    c.object(&[("visi", N(0.1))]),
                    c.object(&[("visi", N(f64::NAN))]),
                    c.object(&[("visi", N(0.75))]),
                    c.object(&[("visi", N(0.3))]),
                ]),
            ];
            let loc = c.object(&[
                ("spaceX", N(4.0)),
                ("spaceY", N(4.0)),
                ("space", c.array(space_cols)),
            ]);
            let g = c.instance("Grafon");
            c.set(g.clone(), "lightBmp", bmp.clone()).unwrap();
            c.set(g.clone(), "loc", loc).unwrap();
            (g, bmp)
        };
        let (gn, bn) = setup(&cn);
        let (gl, bl) = setup(&cl);
        assert_same_result(
            &grafon_set_light(&cn, gn, &[]),
            &call_legacy(&cl, "Grafon", "setLight", gl, &[]),
            "Grafon.setLight",
        );
        let pn = cn.pixels(&bn).unwrap();
        let pl = cl.pixels(&bl).unwrap();
        assert_eq!(pn, pl, "setLight pixels must match legacy bit-for-bit");
        assert_eq!(pn[2 * 5 + 1], 0xFF00_0000); // (1, 1+1) visi=0.0
        assert_eq!(pn[3 * 5 + 1], 0x7F00_0000); // (1, 2+1) visi=0.5
        assert_eq!(pn[4 * 5 + 1], 0x0000_0000); // (1, 3+1) visi=1.0
        assert_same_prop(&cn, &bn, &cl, &bl, "locked", "setLight unlocked");
    }

    #[test]
    fn grafon_decal_and_gwall_and_paint_match_legacy() {
        // decal
        for (has_erase, has_draw, x, y, scale, rot, blend) in [
            (true, true, 2.0, 1.0, 1.5, 45.0, s("normal")),
            (false, true, 50.0, 60.0, 1.0, 0.0, s("add")),
            (true, false, 10.0, 20.0, 1.0, 15.0, Null),
        ] {
            let (cn, cl) = pair_runtimes(7);
            let setup = |c: &Runtime| {
                let loc = c.object(&[("cTransform", c.object(&[("tag", s("ct"))]))]);
                c.set(c.class("World"), "w", c.object(&[("loc", loc)]))
                    .unwrap();
                let g = c.instance("Grafon");
                c.set(g.clone(), "frontBmp", c.bitmap(8, 8, 0).unwrap())
                    .unwrap();
                g
            };
            let gn = setup(&cn);
            let gl = setup(&cl);
            let args_n = [
                if has_erase {
                    cn.class("EraseClip")
                } else {
                    Null
                },
                if has_draw { cn.class("DrawClip") } else { Null },
                N(x),
                N(y),
                N(scale),
                N(rot),
                blend.clone(),
            ];
            let args_l = [
                if has_erase {
                    cl.class("EraseClip")
                } else {
                    Null
                },
                if has_draw { cl.class("DrawClip") } else { Null },
                N(x),
                N(y),
                N(scale),
                N(rot),
                blend,
            ];
            clear_log();
            let rn = grafon_decal(&cn, gn.clone(), &args_n);
            let ln = take_log();
            clear_log();
            let rl = call_legacy(&cl, "Grafon", "decal", gl.clone(), &args_l);
            let ll = take_log();
            assert_same_result(&rn, &rl, "Grafon.decal");
            assert_eq!(ln, ll, "Grafon.decal log");
            let mn = cn.get(gn, "m").unwrap();
            let ml = cl.get(gl, "m").unwrap();
            assert_eq!(
                snapshot_props(&cn, &mn),
                snapshot_props(&cl, &ml),
                "decal matrix"
            );
        }

        // gwall
        let (cn, cl) = pair_runtimes(1);
        let setup_gw = |c: &Runtime| {
            let t = c.class("Tile");
            c.set(t.clone(), "tileX", N(32.0)).unwrap();
            c.set(t, "tileY", N(24.0)).unwrap();
            let g = c.instance("Grafon");
            c.set(g.clone(), "frontBmp", c.bitmap(4, 4, 0).unwrap())
                .unwrap();
            g
        };
        let gn = setup_gw(&cn);
        let gl = setup_gw(&cl);
        clear_log();
        let rn = grafon_gwall(&cn, gn, &[N(3.0), N(5.0)]);
        let ln = take_log();
        clear_log();
        let rl = call_legacy(&cl, "Grafon", "gwall", gl, &[N(3.0), N(5.0)]);
        let ll = take_log();
        assert_same_result(&rn, &rl, "Grafon.gwall");
        assert_eq!(ln, ll, "Grafon.gwall log");

        // paint
        for (x1, y1, x2, y2, use_pa) in [
            (0.0, 0.0, 6.0, 8.0, true),
            (20.0, 15.0, 5.0, 3.0, false),
            (10.0, 10.0, 10.0, 10.0, true),
        ] {
            let (cn, cl) = pair_runtimes(1);
            let setup_p = |c: &Runtime| {
                let g = c.instance("Grafon");
                c.set(g.clone(), "pa", c.instance("BrushA")).unwrap();
                c.set(g.clone(), "pb", c.instance("BrushB")).unwrap();
                c.set(g.clone(), "brPoint", c.create("Point", vec![]).unwrap())
                    .unwrap();
                c.set(g.clone(), "brRect", c.create("Rectangle", vec![]).unwrap())
                    .unwrap();
                c.set(g.clone(), "brData", c.bitmap(8, 8, 0).unwrap())
                    .unwrap();
                c.set(g.clone(), "backBmp", c.bitmap(8, 8, 0).unwrap())
                    .unwrap();
                c.set(g.clone(), "pm", c.create("Matrix", vec![]).unwrap())
                    .unwrap();
                c.set(
                    g.clone(),
                    "brTrans",
                    c.create("ColorTransform", vec![]).unwrap(),
                )
                .unwrap();
                g
            };
            let gn = setup_p(&cn);
            let gl = setup_p(&cl);
            let args = [N(x1), N(y1), N(x2), N(y2), B(use_pa)];
            clear_log();
            let rn = grafon_paint(&cn, gn.clone(), &args);
            let ln = take_log();
            clear_log();
            let rl = call_legacy(&cl, "Grafon", "paint", gl.clone(), &args);
            let ll = take_log();
            assert_same_result(&rn, &rl, "Grafon.paint");
            assert_eq!(ln, ll, "Grafon.paint log");
            for key in ["brPoint", "brRect", "pm"] {
                let a = cn.get(gn.clone(), key).unwrap();
                let b = cl.get(gl.clone(), key).unwrap();
                assert_eq!(
                    snapshot_props(&cn, &a),
                    snapshot_props(&cl, &b),
                    "paint.{key}"
                );
            }
        }
    }

    #[test]
    fn grafon_spec_effect_matches_legacy() {
        for effect in [
            0.0,
            1.0,
            2.0,
            3.0,
            4.0,
            5.0,
            6.0,
            50.0,
            100.0,
            108.0,
            f64::NAN,
        ] {
            let (cn, cl) = pair_runtimes(1);
            let setup = |c: &Runtime| {
                let visual = c.object(&[("filters", c.array(vec![]))]);
                let vis_fon = c.object(&[("filters", c.array(vec![]))]);
                let g = c.instance("Grafon");
                c.set(g.clone(), "visual", visual.clone()).unwrap();
                c.set(g.clone(), "visFon", vis_fon.clone()).unwrap();
                (g, visual, vis_fon)
            };
            let (gn, vn, fn_) = setup(&cn);
            let (gl, vl, fl) = setup(&cl);
            let args = [N(effect)];
            assert_same_result(
                &grafon_spec_effect(&cn, gn, &args),
                &call_legacy(&cl, "Grafon", "specEffect", gl, &args),
                &format!("specEffect({effect})"),
            );
            assert_eq!(
                filter_snapshot(&cn, &vn),
                filter_snapshot(&cl, &vl),
                "visual filters {effect}"
            );
            assert_eq!(
                filter_snapshot(&cn, &fn_),
                filter_snapshot(&cl, &fl),
                "visFon filters {effect}"
            );
        }
    }

    #[test]
    fn part_methods_match_legacy() {
        // Part constructor
        let (cn, cl) = pair_runtimes(1);
        assert_same_result(
            &part_ctor(&cn, cn.instance("Part"), &[]),
            &call_legacy(&cl, "Part", "Part", cl.instance("Part"), &[]),
            "Part.Part",
        );

        // Part.blit
        let (cn, cl) = pair_runtimes(1);
        let setup_blit = |c: &Runtime| {
            let rect = c
                .create("Rectangle", vec![N(0.0), N(5.0), N(16.0), N(16.0)])
                .unwrap();
            let p = c.instance("Part");
            c.set(p.clone(), "blitRect", rect.clone()).unwrap();
            c.set(p.clone(), "blitX", N(16.0)).unwrap();
            c.set(p.clone(), "visData", c.bitmap(4, 4, 0).unwrap())
                .unwrap();
            c.set(p.clone(), "blitData", c.bitmap(8, 4, 0).unwrap())
                .unwrap();
            c.set(p.clone(), "blitPoint", c.create("Point", vec![]).unwrap())
                .unwrap();
            (p, rect)
        };
        let (pn, rn_) = setup_blit(&cn);
        let (pl, rl_) = setup_blit(&cl);
        clear_log();
        let res_n = part_blit(&cn, pn, &[N(3.0)]);
        let ln = take_log();
        clear_log();
        let res_l = call_legacy(&cl, "Part", "blit", pl, &[N(3.0)]);
        let ll = take_log();
        assert_same_result(&res_n, &res_l, "Part.blit");
        assert_eq!(ln, ll, "Part.blit log");
        assert_eq!(
            snapshot_props(&cn, &rn_),
            snapshot_props(&cl, &rl_),
            "Part.blit rect"
        );

        // Part.initVis
        for (has_class, frame, is_anim) in [
            (false, 0.0, 0.0),
            (true, 0.0, 0.0),
            (true, 2.0, 0.0),
            (true, 0.0, 2.0),
            (true, 3.0, 1.0),
        ] {
            let (cn, cl) = pair_runtimes(99);
            let setup = |c: &Runtime| {
                let p = c.instance("Part");
                c.set(
                    p.clone(),
                    "vClass",
                    if has_class { c.class("PartClip") } else { Null },
                )
                .unwrap();
                c.set(p.clone(), "isAnim", N(is_anim)).unwrap();
                c.set(p.clone(), "X", N(15.0)).unwrap();
                c.set(p.clone(), "Y", N(25.0)).unwrap();
                c.set(p.clone(), "r", N(90.0)).unwrap();
                p
            };
            let pn = setup(&cn);
            let pl = setup(&cl);
            clear_log();
            let res_n = part_init_vis(&cn, pn.clone(), &[N(frame)]);
            let ln = take_log();
            clear_log();
            let res_l = call_legacy(&cl, "Part", "initVis", pl.clone(), &[N(frame)]);
            let ll = take_log();
            assert_same_result(&res_n, &res_l, "Part.initVis");
            assert_eq!(ln, ll, "Part.initVis log");
            if has_class {
                let vn = cn.get(pn, "vis").unwrap();
                let vl = cl.get(pl, "vis").unwrap();
                assert_eq!(
                    snapshot_props(&cn, &vn),
                    snapshot_props(&cl, &vl),
                    "Part.initVis vis"
                );
            }
        }
    }
}
