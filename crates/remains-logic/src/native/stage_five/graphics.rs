use super::*;

// @as3 ported fe.graph.Emitter.emit | Rust implementation with shared game objects.
pub(super) fn emitter_emit(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "String");
    let arg_2 = arg(args, 1);
    let arg_3 = N(c.num(arg(args, 2)));
    let arg_4 = N(c.num(arg(args, 3)));
    let arg_5 = args.get(4).cloned().unwrap_or(Null);
    let value_6 = c.get(c.get(c.class("Emitter"), "arr")?, &c.text(arg_1.clone()))?;
    if c.truth(value_6.clone()) {
        c.call(
            value_6.clone(),
            "cast",
            vec![arg_2.clone(), arg_3.clone(), arg_4.clone(), arg_5.clone()],
        )?;
    } else {
        c.global("trace", vec![c.bin("+", s("Нет частицы "), arg_1.clone())])?;
    }
    Ok(U)
}

// @as3 ported fe.graph.Grafon.drawAllObjs | Rust implementation with shared game objects.
pub(super) fn grafon_draw_all_objs(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let visual = c.get(me.clone(), "visual")?;
    let layers = c.get(me.clone(), "visObjs")?;
    for i in 0..get_num(c, &me, "kolObjs")? as usize {
        c.tick()?;
        let key = i.to_string();
        let old = c.get(layers.clone(), &key)?;
        let index = c.call(visual.clone(), "getChildIndex", vec![old.clone()])?;
        c.call(visual.clone(), "removeChild", vec![old])?;
        let sprite = c.create("Sprite", vec![])?;
        c.set(layers.clone(), &key, sprite.clone())?;
        c.call(visual.clone(), "addChildAt", vec![sprite, index])?;
    }
    let loc = c.get(me, "loc")?;
    let mut object = c.get(loc.clone(), "firstObj")?;
    while c.truth(object.clone()) {
        c.tick()?;
        c.call(object.clone(), "addVisual", vec![])?;
        object = c.get(object, "nobj")?;
    }
    c.call(c.get(loc.clone(), "gg")?, "addVisual", vec![])?;
    for sign in c.items(c.get(loc, "signposts")?, true)? {
        c.call(c.get(layers.clone(), "3")?, "addChild", vec![sign])?;
    }
    Ok(U)
}

// @as3 ported fe.inter.Camera.setZoom | Rust implementation with shared game objects.
pub(super) fn camera_set_zoom(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let request = arg_i32(c, args, 0, -1000);
    let mut mode = get_num(c, &me, "isZoom")? as i32;
    if request == 1000 {
        mode = if mode >= 2 { 0 } else { mode + 1 };
        c.set(me.clone(), "isZoom", N(f64::from(mode)))?;
        let gui = c.get(c.get(c.class("World"), "w")?, "gui")?;
        c.call(gui, "infoText", vec![s(&format!("zoom{mode}"))])?;
    } else if request >= 0 {
        mode = request;
        c.set(me.clone(), "isZoom", N(f64::from(mode)))?;
    }
    let width = get_num(c, &me, "screenX")?;
    let height = get_num(c, &me, "screenY")?;
    let world_width = get_num(c, &me, "maxsx")?;
    let world_height = get_num(c, &me, "maxsy")?;
    let (sx, sy) = (width / world_width, height / world_height);
    let scale = match mode {
        1 => sx.max(sy),
        2 => sx.min(sy),
        _ => 1.,
    };
    let scale = if scale > 0.98 { 1. } else { scale };
    let scene_scale = (width / 1920.).min(height / 1000.);
    let dx = world_width * scale - width;
    let dy = world_height * scale - height;
    for (key, value) in [
        ("scaleV", scale),
        ("scaleS", scene_scale),
        ("maxvx", dx),
        ("maxvy", dy),
    ] {
        c.set(me.clone(), key, N(value))?;
    }
    let world = c.get(me, "w")?;
    let overlay = c.get(c.get(world.clone(), "sats")?, "vis")?;
    for (layer, zoom) in [
        (c.get(world.clone(), "visual")?, scale),
        (overlay, scale),
        (c.get(world, "vscene")?, scene_scale),
    ] {
        c.set(layer.clone(), "scaleX", N(zoom))?;
        c.set(layer, "scaleY", N(zoom))?;
    }
    let graphics = c.get(c.get(c.class("World"), "w")?, "grafon")?;
    // The bottom frame has a larger overlap even when the map fills the viewport.
    for (delta, axis, near, far, overlap) in [
        (dy, "scaleY", "ramT", "ramB", 0.6),
        (dx, "scaleX", "ramL", "ramR", 0.5),
    ] {
        let (a, b) = if delta < 0. {
            (
                delta / 100. / scale - 0.5,
                (5. - delta) / 100. / scale + 0.5,
            )
        } else {
            (-0.5 / scale, overlap / scale)
        };
        c.set(c.get(graphics.clone(), near)?, axis, N(a))?;
        c.set(c.get(graphics.clone(), far)?, axis, N(b))?;
    }
    Ok(U)
}
