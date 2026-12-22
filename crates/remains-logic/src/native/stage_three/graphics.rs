use super::*;

// @as3 ported fe.graph.Emitter.init | Rust implementation with shared game objects.
pub(super) fn emitter_init(c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    let mut value_1 = Null;
    let mut value_2 = Null;
    c.set(c.class("Emitter"), "arr", c.array(vec![]))?;
    for item in c.items(c.get(c.get(c.class("AllData"), "d")?, "part")?, true)? {
        value_1 = c.coerce(item, "XML");
        value_2 = c.create("Emitter", vec![value_1.clone()])?;
        c.set(
            c.get(c.class("Emitter"), "arr")?,
            &c.text(c.get(value_2.clone(), "id")?),
            value_2.clone(),
        )?;
    }
    Ok(U)
}

// @as3 ported fe.graph.Grafon.Grafon | Rust implementation with shared game objects.
pub(super) fn grafon_grafon(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let mut value_2 = U;
    let mut value_3 = c.coerce(Null, "String");
    c.set(me.clone(), "visual", arg_1.clone())?;
    c.set(me.clone(), "visBack", c.create("Sprite", vec![])?)?;
    c.set(me.clone(), "visBack2", c.create("Sprite", vec![])?)?;
    c.set(me.clone(), "visVoda", c.create("Sprite", vec![])?)?;
    c.set(c.get(me.clone(), "visVoda")?, "alpha", N(0.6))?;
    c.set(me.clone(), "visFront", c.create("Sprite", vec![])?)?;
    c.set(me.clone(), "visLight", c.create("Sprite", vec![])?)?;
    c.set(me.clone(), "visSats", c.create("Sprite", vec![])?)?;
    c.set(c.get(me.clone(), "visSats")?, "visible", B(false))?;
    c.set(
        c.get(me.clone(), "visSats")?,
        "filters",
        c.array(vec![c.create("BlurFilter", vec![N(3.0), N(3.0), N(1.0)])?]),
    )?;
    c.set(me.clone(), "visObjs", c.array(vec![]))?;
    value_2 = N(0.0);
    while c.truth(c.bin("<", value_2.clone(), c.get(me.clone(), "kolObjs")?)) {
        c.tick()?;
        c.call(
            c.get(me.clone(), "visObjs")?,
            "push",
            vec![c.create("Sprite", vec![])?],
        )?;
        value_2 = c.bin("+", value_2.clone(), N(1.0));
    }
    c.call(
        c.get(me.clone(), "visual")?,
        "addChild",
        vec![c.get(me.clone(), "visBack")?],
    )?;
    c.call(
        c.get(me.clone(), "visual")?,
        "addChild",
        vec![c.get(me.clone(), "visBack2")?],
    )?;
    c.call(
        c.get(me.clone(), "visual")?,
        "addChild",
        vec![c.get(c.get(me.clone(), "visObjs")?, &c.text(N(0.0)))?],
    )?;
    c.call(
        c.get(me.clone(), "visual")?,
        "addChild",
        vec![c.get(c.get(me.clone(), "visObjs")?, &c.text(N(1.0)))?],
    )?;
    c.call(
        c.get(me.clone(), "visual")?,
        "addChild",
        vec![c.get(c.get(me.clone(), "visObjs")?, &c.text(N(2.0)))?],
    )?;
    c.call(
        c.get(me.clone(), "visual")?,
        "addChild",
        vec![c.get(me.clone(), "visFront")?],
    )?;
    c.call(
        c.get(me.clone(), "visual")?,
        "addChild",
        vec![c.get(c.get(me.clone(), "visObjs")?, &c.text(N(3.0)))?],
    )?;
    c.call(
        c.get(me.clone(), "visual")?,
        "addChild",
        vec![c.get(me.clone(), "visVoda")?],
    )?;
    c.call(
        c.get(me.clone(), "visual")?,
        "addChild",
        vec![c.get(me.clone(), "visLight")?],
    )?;
    c.call(
        c.get(me.clone(), "visual")?,
        "addChild",
        vec![c.get(c.get(me.clone(), "visObjs")?, &c.text(N(4.0)))?],
    )?;
    c.call(
        c.get(me.clone(), "visual")?,
        "addChild",
        vec![c.get(me.clone(), "visSats")?],
    )?;
    c.call(
        c.get(me.clone(), "visual")?,
        "addChild",
        vec![c.get(c.get(me.clone(), "visObjs")?, &c.text(N(5.0)))?],
    )?;
    c.set(
        c.get(me.clone(), "visLight")?,
        "x",
        N(-c.num(c.get(c.class("Tile"), "tileX")?) / 2.0),
    )?;
    c.set(
        c.get(me.clone(), "visLight")?,
        "y",
        N((-c.num(c.get(c.class("Tile"), "tileY")?) / 2.0)
            - get_num(c, &c.class("Tile"), "tileY")?),
    )?;
    c.set(
        c.get(me.clone(), "visLight")?,
        "scaleX",
        c.get(c.class("Tile"), "tileX")?,
    )?;
    c.set(
        c.get(me.clone(), "visLight")?,
        "scaleY",
        c.get(c.class("Tile"), "tileY")?,
    )?;
    c.set(
        me.clone(),
        "frontBmp",
        c.create(
            "BitmapData",
            vec![
                c.get(me.clone(), "rectX")?,
                c.get(me.clone(), "rectY")?,
                B(true),
                N(0.0),
            ],
        )?,
    )?;
    c.set(
        me.clone(),
        "frontBitmap",
        c.create("Bitmap", vec![c.get(me.clone(), "frontBmp")?])?,
    )?;
    c.call(
        c.get(me.clone(), "visFront")?,
        "addChild",
        vec![c.get(me.clone(), "frontBitmap")?],
    )?;
    c.set(
        me.clone(),
        "backBmp",
        c.create(
            "BitmapData",
            vec![
                c.get(me.clone(), "rectX")?,
                c.get(me.clone(), "rectY")?,
                B(true),
                N(0.0),
            ],
        )?,
    )?;
    c.set(
        me.clone(),
        "backBitmap",
        c.create("Bitmap", vec![c.get(me.clone(), "backBmp")?])?,
    )?;
    c.call(
        c.get(me.clone(), "visBack")?,
        "addChild",
        vec![c.get(me.clone(), "backBitmap")?],
    )?;
    c.set(
        me.clone(),
        "backBmp2",
        c.create(
            "BitmapData",
            vec![
                c.get(me.clone(), "rectX")?,
                c.get(me.clone(), "rectY")?,
                B(true),
                N(0.0),
            ],
        )?,
    )?;
    c.set(
        me.clone(),
        "backBitmap2",
        c.create("Bitmap", vec![c.get(me.clone(), "backBmp2")?])?,
    )?;
    c.call(
        c.get(me.clone(), "visBack2")?,
        "addChild",
        vec![c.get(me.clone(), "backBitmap2")?],
    )?;
    c.set(
        me.clone(),
        "vodaBmp",
        c.create(
            "BitmapData",
            vec![
                c.get(me.clone(), "rectX")?,
                c.get(me.clone(), "rectY")?,
                B(true),
                N(0.0),
            ],
        )?,
    )?;
    c.set(
        me.clone(),
        "vodaBitmap",
        c.create("Bitmap", vec![c.get(me.clone(), "vodaBmp")?])?,
    )?;
    c.call(
        c.get(me.clone(), "visVoda")?,
        "addChild",
        vec![c.get(me.clone(), "vodaBitmap")?],
    )?;
    c.set(
        me.clone(),
        "satsBmp",
        c.create(
            "BitmapData",
            vec![
                c.get(me.clone(), "rectX")?,
                c.get(me.clone(), "rectY")?,
                B(true),
                N(0.0),
            ],
        )?,
    )?;
    c.set(
        me.clone(),
        "satsBitmap",
        c.create(
            "Bitmap",
            vec![c.get(me.clone(), "satsBmp")?, s("auto"), B(true)],
        )?,
    )?;
    c.call(
        c.get(me.clone(), "visSats")?,
        "addChild",
        vec![c.get(me.clone(), "satsBitmap")?],
    )?;
    c.set(
        me.clone(),
        "colorBmp",
        c.create(
            "BitmapData",
            vec![
                c.get(me.clone(), "rectX")?,
                c.get(me.clone(), "rectY")?,
                B(true),
                N(0.0),
            ],
        )?,
    )?;
    c.set(
        me.clone(),
        "shadBmp",
        c.create(
            "BitmapData",
            vec![
                c.get(me.clone(), "rectX")?,
                c.get(me.clone(), "rectY")?,
                B(true),
                N(0.0),
            ],
        )?,
    )?;
    c.set(
        me.clone(),
        "lightBmp",
        c.create(
            "BitmapData",
            vec![
                c.get(me.clone(), "lightX")?,
                c.get(me.clone(), "lightY")?,
                B(true),
                N(4278190080.0),
            ],
        )?,
    )?;
    c.set(
        me.clone(),
        "lightBitmap",
        c.create(
            "Bitmap",
            vec![c.get(me.clone(), "lightBmp")?, s("auto"), B(true)],
        )?,
    )?;
    c.call(
        c.get(me.clone(), "visLight")?,
        "addChild",
        vec![c.get(me.clone(), "lightBitmap")?],
    )?;
    c.set(me.clone(), "ramT", c.create("visBlack", vec![])?)?;
    c.set(me.clone(), "ramB", c.create("visBlack", vec![])?)?;
    c.set(me.clone(), "ramR", c.create("visBlack", vec![])?)?;
    c.set(me.clone(), "ramL", c.create("visBlack", vec![])?)?;
    c.set(
        c.get(me.clone(), "ramT")?,
        "cacheAsBitmap",
        c.set(
            c.get(me.clone(), "ramB")?,
            "cacheAsBitmap",
            c.set(
                c.get(me.clone(), "ramR")?,
                "cacheAsBitmap",
                c.set(c.get(me.clone(), "ramL")?, "cacheAsBitmap", B(true))?,
            )?,
        )?,
    )?;
    c.call(
        c.get(me.clone(), "visual")?,
        "addChild",
        vec![c.get(me.clone(), "ramT")?],
    )?;
    c.call(
        c.get(me.clone(), "visual")?,
        "addChild",
        vec![c.get(me.clone(), "ramB")?],
    )?;
    c.call(
        c.get(me.clone(), "visual")?,
        "addChild",
        vec![c.get(me.clone(), "ramR")?],
    )?;
    c.call(
        c.get(me.clone(), "visual")?,
        "addChild",
        vec![c.get(me.clone(), "ramL")?],
    )?;
    c.set(me.clone(), "grLoaders", c.array(vec![]))?;
    for item in c.items(c.get(c.class("Grafon"), "texUrl")?, false)? {
        value_2 = c.coerce(item, "*");
        value_3 = c.coerce(
            c.get(
                c.get(c.class("Grafon"), "texUrl")?,
                &c.text(value_2.clone()),
            )?,
            "String",
        );
        if c.equal(
            c.get(c.get(c.class("World"), "w")?, "playerMode")?,
            s("PlugIn"),
        ) {
            value_3 = c.coerce(
                c.bin(
                    "+",
                    value_3.clone(),
                    c.bin(
                        "+",
                        s("?u="),
                        c.get(c.get(c.class("World"), "w")?, "fileVersion")?,
                    ),
                ),
                "String",
            );
        }
        c.set(
            c.get(me.clone(), "grLoaders")?,
            &c.text(value_2.clone()),
            c.create(
                "GrLoader",
                vec![value_2.clone(), value_3.clone(), me.clone()],
            )?,
        )?;
    }
    c.call(me.clone(), "createCursors", vec![])?;
    Ok(U)
}

// @as3 ported fe.graph.Grafon.checkLoaded | Rust implementation with shared game objects.
pub(super) fn grafon_check_loaded(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(c.num(arg(args, 0)))));
    let mut value_2 = Null;
    if c.equal(arg_1.clone(), N(0.0)) {
        c.set(me.clone(), "arrFront", c.array(vec![]))?;
        c.set(me.clone(), "arrBack", c.array(vec![]))?;
        for item in c.items(c.get(c.get(c.class("AllData"), "d")?, "mat")?, true)? {
            value_2 = c.coerce(item, "XML");
            if c.equal(
                c.call(c.get(value_2.clone(), "@vid")?, "length", vec![])?,
                N(0.0),
            ) {
                if c.equal(c.get(value_2.clone(), "@ed")?, s("2")) {
                    c.set(
                        c.get(me.clone(), "arrBack")?,
                        &c.text(c.get(value_2.clone(), "@id")?),
                        c.create("Material", vec![value_2.clone()])?,
                    )?;
                } else {
                    c.set(
                        c.get(me.clone(), "arrFront")?,
                        &c.text(c.get(value_2.clone(), "@id")?),
                        c.create("Material", vec![value_2.clone()])?,
                    )?;
                }
            }
        }
    }
    c.set(
        me.clone(),
        "resIsLoad",
        c.bin(
            ">=",
            c.get(c.class("GrLoader"), "kolIsLoad")?,
            c.get(c.class("GrLoader"), "kol")?,
        ),
    )?;
    Ok(U)
}

// @as3 ported fe.graph.Part.setNull | Rust implementation with shared game objects.
pub(super) fn part_set_null(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if get_bool(c, &me, "visData")? {
        c.call(c.get(me.clone(), "visData")?, "dispose", vec![])?;
    }
    c.call(c.get(me.clone(), "loc")?, "remObj", vec![me.clone()])?;
    if (get_num(c, &me, "maxkol")? > 0.0) {
        {
            let receiver = c.get(c.class("Emitter"), "kols")?;
            let field = &c.text(c.get(me.clone(), "maxkol")?);
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("-", old, N(1.0)))?;
        }
    }
    c.delete(c.class("$global"), &c.text(me.clone()))?;
    Ok(U)
}

// @as3 ported fe.graph.Part.initBlit | Rust implementation with shared game objects.
pub(super) fn part_init_blit(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "String");
    let mut value_2 = N(f64::from(to_i32(c.num(N(0.0)))));
    c.set(
        me.clone(),
        "blitData",
        c.call(
            c.get(c.get(c.class("World"), "w")?, "grafon")?,
            "getSpriteList",
            vec![arg_1.clone(), N(1.0)],
        )?,
    )?;
    c.set(
        me.clone(),
        "blitRect",
        c.create(
            "Rectangle",
            vec![
                N(0.0),
                N(0.0),
                c.get(me.clone(), "blitX")?,
                c.get(me.clone(), "blitY")?,
            ],
        )?,
    )?;
    c.set(
        me.clone(),
        "blitPoint",
        c.create("Point", vec![N(0.0), N(0.0)])?,
    )?;
    c.set(me.clone(), "vis", c.create("MovieClip", vec![])?)?;
    c.set(
        me.clone(),
        "visData",
        c.create(
            "BitmapData",
            vec![
                c.get(me.clone(), "blitX")?,
                c.get(me.clone(), "blitY")?,
                B(true),
                N(0.0),
            ],
        )?,
    )?;
    c.set(
        me.clone(),
        "visBmp",
        c.create("Bitmap", vec![c.get(me.clone(), "visData")?])?,
    )?;
    c.call(
        c.get(me.clone(), "vis")?,
        "addChild",
        vec![c.get(me.clone(), "visBmp")?],
    )?;
    c.set(
        c.get(me.clone(), "visBmp")?,
        "x",
        N(-c.num(c.get(me.clone(), "blitX")?) / 2.0),
    )?;
    c.set(
        c.get(me.clone(), "visBmp")?,
        "y",
        N(-c.num(c.get(me.clone(), "blitY")?) / 2.0),
    )?;
    c.set(c.get(me.clone(), "vis")?, "x", c.get(me.clone(), "X")?)?;
    c.set(c.get(me.clone(), "vis")?, "y", c.get(me.clone(), "Y")?)?;
    c.set(
        c.get(me.clone(), "vis")?,
        "rotation",
        c.get(me.clone(), "r")?,
    )?;
    if c.equal(c.get(me.clone(), "isAnim")?, N(0.0)) {
        value_2 = N(f64::from(to_i32(
            c.num(N(((c.random()
                * get_num(c, &c.get(me.clone(), "blitData")?, "width")?)
                / get_num(c, &me, "blitX")?)
            .floor())),
        )));
        c.call(me.clone(), "blit", vec![value_2.clone()])?;
    }
    Ok(U)
}

// @as3 ported fe.inter.Appear.setTransforms | Rust implementation with shared game objects.
pub(super) fn appear_set_transforms(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_1 = U;
    for item in c.items(c.get(me.clone(), "clist")?, true)? {
        value_1 = c.coerce(item, "*");
        c.call(
            me.clone(),
            "colorToTransform",
            vec![
                c.get(me.clone(), &c.text(c.bin("+", s("c"), value_1.clone())))?,
                c.get(
                    c.class("Appear"),
                    &c.text(c.bin("+", s("tr"), value_1.clone())),
                )?,
            ],
        )?;
    }
    Ok(U)
}

// @as3 ported fe.inter.Appear.setColor | Rust implementation with shared game objects.
pub(super) fn appear_set_color(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "String");
    let arg_2 = c.coerce(arg(args, 1), "uint");
    c.set(
        me.clone(),
        &c.text(c.bin("+", s("c"), arg_1.clone())),
        arg_2.clone(),
    )?;
    c.call(
        me.clone(),
        "colorToTransform",
        vec![
            c.get(me.clone(), &c.text(c.bin("+", s("c"), arg_1.clone())))?,
            c.get(
                c.class("Appear"),
                &c.text(c.bin("+", s("tr"), arg_1.clone())),
            )?,
        ],
    )?;
    c.set(
        c.get(
            c.get(me.clone(), "vis")?,
            &c.text(c.bin("+", s("color"), arg_1.clone())),
        )?,
        "selectedColor",
        arg_2.clone(),
    )?;
    c.call(
        c.get(c.get(me.clone(), "vis")?, "pers")?,
        "gotoAndStop",
        vec![N(2.0)],
    )?;
    c.call(
        c.get(c.get(me.clone(), "vis")?, "pers")?,
        "gotoAndStop",
        vec![N(1.0)],
    )?;
    Ok(U)
}
