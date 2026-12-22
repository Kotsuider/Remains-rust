use super::*;

// @as3 ported fe.graph.BackObj.BackObj | Rust implementation with shared game objects.
pub(super) fn back_obj_back_obj(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let arg_2 = c.coerce(arg(args, 1), "String");
    let arg_3 = N(c.num(arg(args, 2)));
    let arg_4 = N(c.num(arg(args, 3)));
    let arg_5 = args.get(4).cloned().unwrap_or(Null);
    let local_nloc = arg_1.clone();
    let local_nid = c.coerce(arg_2.clone(), "String");
    let local_nx = N(c.num(arg_3.clone()));
    let local_ny = N(c.num(arg_4.clone()));
    let local_xml = arg_5.clone();
    c.set(me.clone(), "id", local_nid.clone())?;
    c.set(me.clone(), "X", local_nx.clone())?;
    c.set(me.clone(), "Y", local_ny.clone())?;
    let local_node = c.get(
        c.select(
            c.get(c.get(c.class("AllData"), "d")?, "back")?,
            |candidate| {
                Ok(c.truth(B(
                    c.equal(c.get(candidate.clone(), "@id")?, c.get(me.clone(), "id")?)
                )))
            },
        )?,
        &c.text(N(0.0)),
    )?;
    let mut local_wid =
        N(get_num(c, &local_node, "@x2")? * get_num(c, &c.class("World"), "tileX")?);
    if (c.truth(local_xml.clone())
        && c.truth(c.call(c.get(local_xml.clone(), "@w")?, "length", vec![])?))
    {
        local_wid = N(get_num(c, &local_xml, "@w")? * get_num(c, &c.class("World"), "tileX")?);
    }
    if (c.num(local_wid.clone()) <= 0.0) {
        local_wid = c.get(c.class("World"), "tileX")?;
    }
    if (c.truth(local_nloc.clone()) && get_bool(c, &local_nloc, "mirror")?) {
        if (c.equal(c.get(local_node.clone(), "@mirr")?, s("2")) && (c.random() < 0.5)) {
            c.set(
                me.clone(),
                "X",
                N(get_num(c, &local_nloc, "limX")? - get_num(c, &me, "X")?),
            )?;
            c.set(me.clone(), "scX", N(-c.num(N(1.0))))?;
        } else {
            if c.equal(c.get(local_node.clone(), "@mirr")?, s("1")) {
                c.set(
                    me.clone(),
                    "X",
                    N(get_num(c, &local_nloc, "limX")? - get_num(c, &me, "X")?),
                )?;
                c.set(me.clone(), "scX", N(-c.num(N(1.0))))?;
            } else {
                c.set(
                    me.clone(),
                    "X",
                    N((get_num(c, &local_nloc, "limX")? - get_num(c, &me, "X")?)
                        - c.num(local_wid.clone())),
                )?;
            }
        }
    } else {
        if (c.equal(c.get(local_node.clone(), "@mirr")?, s("2")) && (c.random() < 0.5)) {
            c.set(
                me.clone(),
                "X",
                c.bin("+", local_nx.clone(), local_wid.clone()),
            )?;
            c.set(me.clone(), "scX", N(-c.num(N(1.0))))?;
        }
    }
    c.set(
        me.clone(),
        "vis",
        c.call(
            c.get(c.get(c.class("World"), "w")?, "grafon")?,
            "getObj",
            vec![
                c.bin(
                    "+",
                    c.bin(
                        "+",
                        s("back_"),
                        if c.truth(c.call(c.get(local_node.clone(), "@tid")?, "length", vec![])?) {
                            c.get(local_node.clone(), "@tid")?
                        } else {
                            c.get(me.clone(), "id")?
                        },
                    ),
                    s("_t"),
                ),
                c.get(c.class("Grafon"), "numbBack")?,
            ],
        )?,
    )?;
    c.set(
        me.clone(),
        "erase",
        c.call(
            c.get(c.get(c.class("World"), "w")?, "grafon")?,
            "getObj",
            vec![
                c.bin(
                    "+",
                    c.bin(
                        "+",
                        s("back_"),
                        if c.truth(c.call(c.get(local_node.clone(), "@tid")?, "length", vec![])?) {
                            c.get(local_node.clone(), "@tid")?
                        } else {
                            c.get(me.clone(), "id")?
                        },
                    ),
                    s("_e"),
                ),
                c.get(c.class("Grafon"), "numbBack")?,
            ],
        )?,
    )?;
    c.set(
        me.clone(),
        "light",
        c.call(
            c.get(c.get(c.class("World"), "w")?, "grafon")?,
            "getObj",
            vec![
                c.bin(
                    "+",
                    c.bin(
                        "+",
                        s("back_"),
                        if c.truth(c.call(c.get(local_node.clone(), "@tid")?, "length", vec![])?) {
                            c.get(local_node.clone(), "@tid")?
                        } else {
                            c.get(me.clone(), "id")?
                        },
                    ),
                    s("_l"),
                ),
                c.get(c.class("Grafon"), "numbBack")?,
            ],
        )?,
    )?;
    if c.truth(c.call(c.get(local_node.clone(), "@fr")?, "length", vec![])?) {
        c.set(me.clone(), "frame", c.get(local_node.clone(), "@fr")?)?;
    } else {
        if ((get_num(c, &local_nloc, "lightOn")? > 0.0)
            && c.truth(c.call(c.get(local_node.clone(), "@lon")?, "length", vec![])?))
        {
            c.set(me.clone(), "frame", c.get(local_node.clone(), "@lon")?)?;
        } else {
            if ((get_num(c, &local_nloc, "lightOn")? < 0.0)
                && c.truth(c.call(c.get(local_node.clone(), "@loff")?, "length", vec![])?))
            {
                c.set(me.clone(), "frame", c.get(local_node.clone(), "@loff")?)?;
            } else {
                if get_bool(c, &me, "vis")? {
                    c.set(
                        me.clone(),
                        "frame",
                        N((c.num(c.bin(
                            "+",
                            N(c.random() * get_num(c, &c.get(me.clone(), "vis")?, "totalFrames")?),
                            N(1.0),
                        )))
                        .floor()),
                    )?;
                } else {
                    c.set(me.clone(), "frame", N(1.0))?;
                }
            }
        }
    }
    if c.truth(c.call(c.get(local_node.clone(), "@s")?, "length", vec![])?) {
        c.set(me.clone(), "sloy", c.get(local_node.clone(), "@s")?)?;
    }
    if c.truth(c.call(c.get(local_node.clone(), "@blend")?, "length", vec![])?) {
        c.set(me.clone(), "blend", c.get(local_node.clone(), "@blend")?)?;
    }
    if c.truth(c.call(c.get(local_node.clone(), "@alpha")?, "length", vec![])?) {
        c.set(me.clone(), "alpha", c.get(local_node.clone(), "@alpha")?)?;
    }
    if c.truth(c.call(c.get(local_node.clone(), "@er")?, "length", vec![])?) {
        c.set(me.clone(), "er", B(true))?;
    }
    if c.truth(local_xml.clone()) {
        if c.truth(c.call(c.get(local_xml.clone(), "@w")?, "length", vec![])?) {
            c.set(me.clone(), "scX", c.get(local_xml.clone(), "@w")?)?;
        }
        if c.truth(c.call(c.get(local_xml.clone(), "@h")?, "length", vec![])?) {
            c.set(me.clone(), "scY", c.get(local_xml.clone(), "@h")?)?;
        }
        if c.truth(c.call(c.get(local_xml.clone(), "@a")?, "length", vec![])?) {
            c.set(me.clone(), "alpha", c.get(local_xml.clone(), "@a")?)?;
        }
        if c.truth(c.call(c.get(local_xml.clone(), "@fr")?, "length", vec![])?) {
            c.set(me.clone(), "frame", c.get(local_xml.clone(), "@fr")?)?;
        }
        if ((c.truth(c.call(c.get(local_xml.clone(), "@lon")?, "length", vec![])?)
            && (get_num(c, &local_xml, "@lon")? > 1.0))
            && c.truth(c.call(c.get(local_node.clone(), "@lon")?, "length", vec![])?))
        {
            c.set(me.clone(), "frame", c.get(local_node.clone(), "@lon")?)?;
        }
        if ((c.truth(c.call(c.get(local_xml.clone(), "@lon")?, "length", vec![])?)
            && (get_num(c, &local_xml, "@lon")? < 1.0))
            && c.truth(c.call(c.get(local_node.clone(), "@loff")?, "length", vec![])?))
        {
            c.set(me.clone(), "frame", c.get(local_node.clone(), "@loff")?)?;
        }
    }
    if (get_num(c, &me, "frame")? > 0.0) {
        if get_bool(c, &me, "vis")? {
            c.call(
                c.get(me.clone(), "vis")?,
                "gotoAndStop",
                vec![c.get(me.clone(), "frame")?],
            )?;
        }
        if get_bool(c, &me, "erase")? {
            c.call(
                c.get(me.clone(), "erase")?,
                "gotoAndStop",
                vec![c.get(me.clone(), "frame")?],
            )?;
        }
        if get_bool(c, &me, "light")? {
            c.call(
                c.get(me.clone(), "light")?,
                "gotoAndStop",
                vec![c.get(me.clone(), "frame")?],
            )?;
        }
    }
    if c.truth(c.call(c.get(local_node.clone(), "@loff")?, "length", vec![])?) {
        c.set(me.clone(), "frameOff", c.get(local_node.clone(), "@loff")?)?;
    }
    if c.truth(c.call(c.get(local_node.clone(), "@lon")?, "length", vec![])?) {
        c.set(me.clone(), "frameOn", c.get(local_node.clone(), "@lon")?)?;
    }
    Ok(U)
}

// @as3 ported fe.graph.Emitter.Emitter | Rust implementation with shared game objects.
pub(super) fn emitter_emitter(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let mut value_2 = U;
    let mut value_3 = c.coerce(Null, "String");
    for item in c.items(c.call(arg_1.clone(), "attributes", vec![])?, false)? {
        value_2 = c.coerce(item, "*");
        value_3 = c.coerce(
            c.call(
                c.get(
                    c.call(arg_1.clone(), "attributes", vec![])?,
                    &c.text(value_2.clone()),
                )?,
                "name",
                vec![],
            )?,
            "String",
        );
        if c.truth(c.call(me.clone(), "hasOwnProperty", vec![value_3.clone()])?) {
            if c.truth(c.cast(
                c.get(me.clone(), &c.text(value_3.clone()))?,
                "Boolean",
                true,
            )) {
                c.set(me.clone(), &c.text(value_3.clone()), B(true))?;
            } else {
                c.set(
                    me.clone(),
                    &c.text(value_3.clone()),
                    c.get(
                        c.call(arg_1.clone(), "attributes", vec![])?,
                        &c.text(value_2.clone()),
                    )?,
                )?;
            }
        }
    }
    if get_bool(c, &me, "vis")? {
        c.set(
            me.clone(),
            "visClass",
            c.call(c.class("Res"), "getClass", vec![c.get(me.clone(), "vis")?])?,
        )?;
    }
    Ok(U)
}

// @as3 ported fe.graph.Grafon.createCursors | Rust implementation with shared game objects.
pub(super) fn grafon_create_cursors(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call(
        me.clone(),
        "createCursor",
        vec![c.class("visCurArrow"), s("arrow")],
    )?;
    c.call(
        me.clone(),
        "createCursor",
        vec![c.class("visCurTarget"), s("target"), N(13.0), N(13.0)],
    )?;
    c.call(
        me.clone(),
        "createCursor",
        vec![c.class("visCurTarget1"), s("combat"), N(13.0), N(13.0)],
    )?;
    c.call(
        me.clone(),
        "createCursor",
        vec![c.class("visCurTarget2"), s("action"), N(13.0), N(13.0)],
    )?;
    Ok(U)
}

// @as3 ported fe.graph.Grafon.drawFon | Rust implementation with shared game objects.
pub(super) fn grafon_draw_fon(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let mut arg_2 = c.coerce(arg(args, 1), "String");
    if (c.equal(arg_2.clone(), s("")) || is_nullish(&arg_2)) {
        arg_2 = s("fonDefault");
    }
    if (get_bool(c, &me, "visFon")?
        && c.truth(c.call(
            arg_1.clone(),
            "contains",
            vec![c.get(me.clone(), "visFon")?],
        )?))
    {
        c.call(
            arg_1.clone(),
            "removeChild",
            vec![c.get(me.clone(), "visFon")?],
        )?;
    }
    c.set(
        me.clone(),
        "visFon",
        c.call(me.clone(), "getObj", vec![arg_2.clone()])?,
    )?;
    if get_bool(c, &me, "visFon")? {
        c.call(
            arg_1.clone(),
            "addChild",
            vec![c.get(me.clone(), "visFon")?],
        )?;
    }
    Ok(U)
}

// @as3 ported fe.graph.Grafon.drawBackWall | Rust implementation with shared game objects.
pub(super) fn grafon_draw_back_wall(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "String");
    let arg_2 = N(f64::from(to_i32(
        c.num(args.get(1).cloned().unwrap_or(N(0.0))),
    )));
    if c.equal(arg_1.clone(), s("sky")) {
        return Ok(U);
    }
    c.set(me.clone(), "m", c.create("Matrix", vec![])?)?;
    let mut value_3 = c.call(me.clone(), "getObj", vec![arg_1.clone()])?;
    if is_nullish(&value_3) {
        value_3 = c.call(me.clone(), "getObj", vec![s("tBackWall")])?;
    }
    let value_4 = c.create("Sprite", vec![])?;
    c.call(
        c.get(value_4.clone(), "graphics")?,
        "beginBitmapFill",
        vec![value_3.clone()],
    )?;
    if c.equal(arg_2.clone(), N(0.0)) {
        c.call(
            c.get(value_4.clone(), "graphics")?,
            "drawRect",
            vec![
                N(0.0),
                N(0.0),
                N(get_num(c, &me, "kusokX")? * get_num(c, &c.class("Tile"), "tileX")?),
                N(get_num(c, &me, "kusokY")? * get_num(c, &c.class("Tile"), "tileY")?),
            ],
        )?;
    } else {
        if c.equal(arg_2.clone(), N(1.0)) {
            c.call(
                c.get(value_4.clone(), "graphics")?,
                "drawRect",
                vec![
                    N(0.0),
                    N(0.0),
                    N((11.0 * get_num(c, &c.class("Tile"), "tileX")?) - 10.0),
                    N(get_num(c, &me, "kusokY")? * get_num(c, &c.class("Tile"), "tileY")?),
                ],
            )?;
            c.call(
                c.get(value_4.clone(), "graphics")?,
                "drawRect",
                vec![
                    c.bin(
                        "+",
                        N(37.0 * get_num(c, &c.class("Tile"), "tileX")?),
                        N(10.0),
                    ),
                    N(0.0),
                    N(get_num(c, &me, "kusokX")? * get_num(c, &c.class("Tile"), "tileX")?),
                    N(get_num(c, &me, "kusokY")? * get_num(c, &c.class("Tile"), "tileY")?),
                ],
            )?;
        } else {
            if c.equal(arg_2.clone(), N(2.0)) {
                c.call(
                    c.get(value_4.clone(), "graphics")?,
                    "drawRect",
                    vec![
                        N(0.0),
                        c.bin(
                            "+",
                            N(16.0 * get_num(c, &c.class("Tile"), "tileY")?),
                            N(10.0),
                        ),
                        N(get_num(c, &me, "kusokX")? * get_num(c, &c.class("Tile"), "tileX")?),
                        N(get_num(c, &me, "kusokY")? * get_num(c, &c.class("Tile"), "tileY")?),
                    ],
                )?;
            } else {
                if c.equal(arg_2.clone(), N(3.0)) {
                    c.call(
                        c.get(value_4.clone(), "graphics")?,
                        "drawRect",
                        vec![
                            N(0.0),
                            c.bin(
                                "+",
                                N(24.0 * get_num(c, &c.class("Tile"), "tileY")?),
                                N(10.0),
                            ),
                            N(get_num(c, &me, "kusokX")? * get_num(c, &c.class("Tile"), "tileX")?),
                            N(get_num(c, &me, "kusokY")? * get_num(c, &c.class("Tile"), "tileY")?),
                        ],
                    )?;
                }
            }
        }
    }
    c.call(
        c.get(me.clone(), "backBmp")?,
        "draw",
        vec![
            value_4.clone(),
            c.get(me.clone(), "m")?,
            Null,
            Null,
            Null,
            B(false),
        ],
    )?;
    Ok(U)
}

// @as3 ported fe.graph.Grafon.drawKusok | Rust implementation with shared game objects.
pub(super) fn grafon_draw_kusok(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let arg_2 = B(c.truth(arg(args, 1)));
    let arg_3 = B(c.truth(args.get(2).cloned().unwrap_or(B(false))));
    let mut value_4 = Null;
    let mut value_5 = Null;
    let mut value_15 = U;
    if !(get_bool(c, &arg_1, "used")?) {
        return Ok(U);
    }
    if c.equal(c.get(arg_1.clone(), "rear")?, arg_2.clone()) {
        return Ok(U);
    }
    let value_6 = c.create("Sprite", vec![])?;
    let value_7 = c.create("Sprite", vec![])?;
    let value_8 = c.create("Sprite", vec![])?;
    let value_9 = c.create("Sprite", vec![])?;
    let value_10 = c.create("Sprite", vec![])?;
    let value_11 = c.create("Sprite", vec![])?;
    let value_12 = c.create("Sprite", vec![])?;
    if is_nullish(&c.get(arg_1.clone(), "texture")?) {
        c.call(
            c.get(value_7.clone(), "graphics")?,
            "beginFill",
            vec![N(6710886.0)],
        )?;
    } else {
        if (get_bool(c, &c.get(me.clone(), "loc")?, "homeStable")?
            && !is_nullish(&c.get(arg_1.clone(), "alttexture")?))
        {
            c.call(
                c.get(value_7.clone(), "graphics")?,
                "beginBitmapFill",
                vec![c.get(arg_1.clone(), "alttexture")?],
            )?;
        } else {
            c.call(
                c.get(value_7.clone(), "graphics")?,
                "beginBitmapFill",
                vec![c.get(arg_1.clone(), "texture")?],
            )?;
        }
    }
    c.call(
        c.get(value_7.clone(), "graphics")?,
        "drawRect",
        vec![
            N(0.0),
            N(0.0),
            N(get_num(c, &me, "kusokX")? * get_num(c, &c.class("Tile"), "tileX")?),
            N(get_num(c, &me, "kusokY")? * get_num(c, &c.class("Tile"), "tileY")?),
        ],
    )?;
    c.call(value_6.clone(), "addChild", vec![value_7.clone()])?;
    c.call(value_6.clone(), "addChild", vec![value_8.clone()])?;
    if get_bool(c, &arg_1, "border")? {
        c.call(
            c.get(value_9.clone(), "graphics")?,
            "beginBitmapFill",
            vec![c.get(arg_1.clone(), "border")?],
        )?;
        c.call(
            c.get(value_9.clone(), "graphics")?,
            "drawRect",
            vec![
                N(0.0),
                N(0.0),
                N(get_num(c, &me, "kusokX")? * get_num(c, &c.class("Tile"), "tileX")?),
                N(get_num(c, &me, "kusokY")? * get_num(c, &c.class("Tile"), "tileY")?),
            ],
        )?;
        c.call(value_6.clone(), "addChild", vec![value_9.clone()])?;
        c.call(value_6.clone(), "addChild", vec![value_10.clone()])?;
    }
    if get_bool(c, &arg_1, "floor")? {
        c.call(
            c.get(value_11.clone(), "graphics")?,
            "beginBitmapFill",
            vec![c.get(arg_1.clone(), "floor")?],
        )?;
        c.call(
            c.get(value_11.clone(), "graphics")?,
            "drawRect",
            vec![
                N(0.0),
                N(0.0),
                N(get_num(c, &me, "kusokX")? * get_num(c, &c.class("Tile"), "tileX")?),
                N(get_num(c, &me, "kusokY")? * get_num(c, &c.class("Tile"), "tileY")?),
            ],
        )?;
        c.call(value_6.clone(), "addChild", vec![value_11.clone()])?;
        c.call(value_6.clone(), "addChild", vec![value_12.clone()])?;
    }
    let mut value_13 = B(false);
    let mut value_14 = N(0.0);
    while c.truth(c.bin(
        "<",
        value_14.clone(),
        c.get(c.get(me.clone(), "loc")?, "spaceX")?,
    )) {
        c.tick()?;
        value_15 = N(0.0);
        while c.truth(c.bin(
            "<",
            value_15.clone(),
            c.get(c.get(me.clone(), "loc")?, "spaceY")?,
        )) {
            c.tick()?;
            value_4 = c.call(
                c.get(me.clone(), "loc")?,
                "getTile",
                vec![value_14.clone(), value_15.clone()],
            )?;
            if ((c.equal(
                c.get(value_4.clone(), "front")?,
                c.get(arg_1.clone(), "id")?,
            ) && (c.truth(arg_2.clone()) || c.truth(arg_3.clone())))
                || (c.equal(c.get(value_4.clone(), "back")?, c.get(arg_1.clone(), "id")?)
                    && !(c.truth(arg_2.clone()))))
            {
                value_13 = B(true);
                value_5 = c.create(&c.class_name(c.get(arg_1.clone(), "textureMask")?), vec![])?;
                c.call(
                    me.clone(),
                    "setMCT",
                    vec![value_5.clone(), value_4.clone(), arg_2.clone()],
                )?;
                c.set(
                    value_5.clone(),
                    "x",
                    N(c.num(c.bin("+", value_14.clone(), N(0.5)))
                        * get_num(c, &c.class("Tile"), "tileX")?),
                )?;
                c.set(
                    value_5.clone(),
                    "y",
                    N(c.num(c.bin("+", value_15.clone(), N(0.5)))
                        * get_num(c, &c.class("Tile"), "tileY")?),
                )?;
                c.call(value_8.clone(), "addChild", vec![value_5.clone()])?;
                if (get_bool(c, &value_4, "zForm")? && c.truth(arg_2.clone())) {
                    c.set(
                        value_5.clone(),
                        "scaleY",
                        N(
                            ((get_num(c, &value_4, "phY2")? - get_num(c, &value_4, "phY1")?)
                                / get_num(c, &c.class("Tile"), "tileY")?),
                        ),
                    )?;
                    c.set(
                        value_5.clone(),
                        "y",
                        N(c.num(c.bin(
                            "+",
                            c.get(value_4.clone(), "phY2")?,
                            c.get(value_4.clone(), "phY1")?,
                        )) / 2.0),
                    )?;
                }
                if get_bool(c, &arg_1, "borderMask")? {
                    value_5 =
                        c.create(&c.class_name(c.get(arg_1.clone(), "borderMask")?), vec![])?;
                    c.call(
                        me.clone(),
                        "setMCT",
                        vec![value_5.clone(), value_4.clone(), arg_2.clone()],
                    )?;
                    c.set(
                        value_5.clone(),
                        "x",
                        N(c.num(c.bin("+", value_14.clone(), N(0.5)))
                            * get_num(c, &c.class("Tile"), "tileX")?),
                    )?;
                    c.set(
                        value_5.clone(),
                        "y",
                        N(c.num(c.bin("+", value_15.clone(), N(0.5)))
                            * get_num(c, &c.class("Tile"), "tileY")?),
                    )?;
                    c.call(value_10.clone(), "addChild", vec![value_5.clone()])?;
                    if (get_bool(c, &value_4, "zForm")? && c.truth(arg_2.clone())) {
                        c.set(
                            value_5.clone(),
                            "scaleY",
                            N(
                                ((get_num(c, &value_4, "phY2")? - get_num(c, &value_4, "phY1")?)
                                    / get_num(c, &c.class("Tile"), "tileY")?),
                            ),
                        )?;
                        c.set(
                            value_5.clone(),
                            "y",
                            N(c.num(c.bin(
                                "+",
                                c.get(value_4.clone(), "phY2")?,
                                c.get(value_4.clone(), "phY1")?,
                            )) / 2.0),
                        )?;
                    }
                }
                if get_bool(c, &arg_1, "floorMask")? {
                    value_5 =
                        c.create(&c.class_name(c.get(arg_1.clone(), "floorMask")?), vec![])?;
                    if get_bool(c, &value_5, "c1")? {
                        c.call(
                            c.get(value_5.clone(), "c1")?,
                            "gotoAndStop",
                            vec![c.bin("+", c.get(value_4.clone(), "kont1")?, N(1.0))],
                        )?;
                        c.call(
                            c.get(value_5.clone(), "c2")?,
                            "gotoAndStop",
                            vec![c.bin("+", c.get(value_4.clone(), "kont2")?, N(1.0))],
                        )?;
                    }
                    c.call(value_12.clone(), "addChild", vec![value_5.clone()])?;
                    c.set(
                        value_5.clone(),
                        "x",
                        N(c.num(c.bin("+", value_14.clone(), N(0.5)))
                            * get_num(c, &c.class("Tile"), "tileX")?),
                    )?;
                    c.set(
                        value_5.clone(),
                        "y",
                        N(c.num(c.bin(
                            "+",
                            c.bin("+", value_15.clone(), N(0.5)),
                            N(get_num(c, &value_4, "zForm")? / 4.0),
                        )) * get_num(c, &c.class("Tile"), "tileY")?),
                    )?;
                }
            }
            value_15 = c.bin("+", value_15.clone(), N(1.0));
        }
        value_14 = c.bin("+", value_14.clone(), N(1.0));
    }
    if !(c.truth(value_13.clone())) {
        return Ok(U);
    }
    c.set(c.get(me.clone(), "m")?, "tx", N(0.0))?;
    c.set(c.get(me.clone(), "m")?, "ty", N(0.0))?;
    c.set(
        value_7.clone(),
        "cacheAsBitmap",
        c.set(
            value_8.clone(),
            "cacheAsBitmap",
            c.set(
                value_9.clone(),
                "cacheAsBitmap",
                c.set(
                    value_10.clone(),
                    "cacheAsBitmap",
                    c.set(
                        value_11.clone(),
                        "cacheAsBitmap",
                        c.set(value_12.clone(), "cacheAsBitmap", B(true))?,
                    )?,
                )?,
            )?,
        )?,
    )?;
    c.set(value_7.clone(), "mask", value_8.clone())?;
    c.set(value_9.clone(), "mask", value_10.clone())?;
    c.set(value_11.clone(), "mask", value_12.clone())?;
    if get_bool(c, &arg_1, "F")? {
        c.set(value_6.clone(), "filters", c.get(arg_1.clone(), "F")?)?;
    }
    if c.truth(arg_2.clone()) {
        c.call(
            c.get(me.clone(), "frontBmp")?,
            "draw",
            vec![
                value_6.clone(),
                c.get(me.clone(), "m")?,
                Null,
                Null,
                Null,
                B(false),
            ],
        )?;
    } else {
        if c.truth(arg_3.clone()) {
            c.call(
                c.get(me.clone(), "backBmp2")?,
                "draw",
                vec![
                    value_6.clone(),
                    c.get(me.clone(), "m")?,
                    c.get(c.get(me.clone(), "loc")?, "cTransform")?,
                    Null,
                    Null,
                    B(false),
                ],
            )?;
        } else {
            c.call(
                c.get(me.clone(), "backBmp")?,
                "draw",
                vec![
                    value_6.clone(),
                    c.get(me.clone(), "m")?,
                    Null,
                    Null,
                    Null,
                    B(false),
                ],
            )?;
        }
    }
    Ok(U)
}

// @as3 ported fe.graph.Grafon.getSpriteList | Rust implementation with shared game objects.
pub(super) fn grafon_get_sprite_list(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "String");
    let arg_2 = N(f64::from(to_i32(
        c.num(args.get(1).cloned().unwrap_or(N(0.0))),
    )));
    if is_nullish(&c.get(
        c.get(c.class("Grafon"), "spriteLists")?,
        &c.text(arg_1.clone()),
    )?) {
        if (c.num(arg_2.clone()) > 0.0) {
            c.set(
                c.get(c.class("Grafon"), "spriteLists")?,
                &c.text(arg_1.clone()),
                c.call(
                    me.clone(),
                    "getObj",
                    vec![
                        arg_1.clone(),
                        c.bin("+", c.get(c.class("Grafon"), "numbSprite")?, arg_2.clone()),
                    ],
                )?,
            )?;
        } else {
            c.set(
                c.get(c.class("Grafon"), "spriteLists")?,
                &c.text(arg_1.clone()),
                c.call(
                    me.clone(),
                    "getObj",
                    vec![arg_1.clone(), c.get(c.class("Grafon"), "numbSprite")?],
                )?,
            )?;
            if is_nullish(&c.get(
                c.get(c.class("Grafon"), "spriteLists")?,
                &c.text(arg_1.clone()),
            )?) {
                c.set(
                    c.get(c.class("Grafon"), "spriteLists")?,
                    &c.text(arg_1.clone()),
                    c.call(
                        me.clone(),
                        "getObj",
                        vec![
                            arg_1.clone(),
                            c.bin("+", c.get(c.class("Grafon"), "numbSprite")?, N(1.0)),
                        ],
                    )?,
                )?;
            }
        }
    }
    if is_nullish(&c.get(
        c.get(c.class("Grafon"), "spriteLists")?,
        &c.text(arg_1.clone()),
    )?) {
        c.global("trace", vec![s("нет спрайтов"), arg_1.clone()])?;
    }
    c.get(
        c.get(c.class("Grafon"), "spriteLists")?,
        &c.text(arg_1.clone()),
    )
}

// @as3 ported fe.graph.Grafon.drawWater | Rust implementation with shared game objects.
pub(super) fn grafon_draw_water(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let arg_2 = B(c.truth(args.get(1).cloned().unwrap_or(B(true))));
    c.set(me.clone(), "m", c.create("Matrix", vec![])?)?;
    c.set(
        c.get(me.clone(), "m")?,
        "tx",
        N(get_num(c, &arg_1, "X")? * get_num(c, &c.class("Tile"), "tileX")?),
    )?;
    c.set(
        c.get(me.clone(), "m")?,
        "ty",
        N(get_num(c, &arg_1, "Y")? * get_num(c, &c.class("Tile"), "tileY")?),
    )?;
    c.call(
        c.get(me.clone(), "voda")?,
        "gotoAndStop",
        vec![c.bin("+", c.get(c.get(me.clone(), "loc")?, "tipWater")?, N(1.0))],
    )?;
    if (c.equal(
        c.get(
            c.call(
                c.get(me.clone(), "loc")?,
                "getTile",
                vec![
                    c.get(arg_1.clone(), "X")?,
                    N(get_num(c, &arg_1, "Y")? - 1.0),
                ],
            )?,
            "water",
        )?,
        N(0.0),
    ) && c.equal(
        c.get(
            c.call(
                c.get(me.clone(), "loc")?,
                "getTile",
                vec![
                    c.get(arg_1.clone(), "X")?,
                    N(get_num(c, &arg_1, "Y")? - 1.0),
                ],
            )?,
            "phis",
        )?,
        N(0.0),
    )) {
        c.call(
            c.get(c.get(me.clone(), "voda")?, "voda")?,
            "gotoAndStop",
            vec![N(2.0)],
        )?;
    } else {
        c.call(
            c.get(c.get(me.clone(), "voda")?, "voda")?,
            "gotoAndStop",
            vec![N(1.0)],
        )?;
    }
    c.call(
        c.get(me.clone(), "vodaBmp")?,
        "draw",
        vec![
            c.get(me.clone(), "voda")?,
            c.get(me.clone(), "m")?,
            c.get(c.get(me.clone(), "loc")?, "cTransform")?,
            if (get_num(c, &arg_1, "water")? > 0.0) {
                s("normal")
            } else {
                s("erase")
            },
            Null,
            B(false),
        ],
    )?;
    if c.truth(arg_2.clone()) {
        c.call(
            me.clone(),
            "drawWater",
            vec![
                c.call(
                    c.get(me.clone(), "loc")?,
                    "getTile",
                    vec![
                        c.get(arg_1.clone(), "X")?,
                        c.bin("+", c.get(arg_1.clone(), "Y")?, N(1.0)),
                    ],
                )?,
                B(false),
            ],
        )?;
    }
    Ok(U)
}

// @as3 ported fe.graph.Material.Material | Rust implementation with shared game objects.
pub(super) fn material_material(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let local_p = arg_1.clone();
    c.set(me.clone(), "id", c.get(local_p.clone(), "@id")?)?;
    c.set(
        me.clone(),
        "texture",
        c.call(
            c.get(c.get(c.class("World"), "w")?, "grafon")?,
            "getObj",
            vec![
                c.get(c.get(local_p.clone(), "main")?, "@tex")?,
                c.get(c.class("Grafon"), "numbMat")?,
            ],
        )?,
    )?;
    if c.truth(c.call(
        c.get(c.get(local_p.clone(), "main")?, "@alt")?,
        "length",
        vec![],
    )?) {
        c.set(
            me.clone(),
            "alttexture",
            c.call(
                c.get(c.get(c.class("World"), "w")?, "grafon")?,
                "getObj",
                vec![
                    c.get(c.get(local_p.clone(), "main")?, "@alt")?,
                    c.get(c.class("Grafon"), "numbMat")?,
                ],
            )?,
        )?;
    }
    c.set(
        me.clone(),
        "border",
        c.call(
            c.get(c.get(c.class("World"), "w")?, "grafon")?,
            "getObj",
            vec![
                c.get(c.get(local_p.clone(), "border")?, "@tex")?,
                c.get(c.class("Grafon"), "numbMat")?,
            ],
        )?,
    )?;
    c.set(
        me.clone(),
        "floor",
        c.call(
            c.get(c.get(c.class("World"), "w")?, "grafon")?,
            "getObj",
            vec![
                c.get(c.get(local_p.clone(), "floor")?, "@tex")?,
                c.get(c.class("Grafon"), "numbMat")?,
            ],
        )?,
    )?;
    if c.truth(c.call(
        c.get(c.get(local_p.clone(), "main")?, "@mask")?,
        "length",
        vec![],
    )?) {
        match (|| -> Result<()> {
            c.set(
                me.clone(),
                "textureMask",
                c.cast(
                    c.global(
                        "getDefinitionByName",
                        vec![c.get(c.get(local_p.clone(), "main")?, "@mask")?],
                    )?,
                    "Class",
                    false,
                ),
            )?;
            Ok(())
        })() {
            Ok(()) => {}
            Err(Flow::Error(_)) => {
                c.set(me.clone(), "textureMask", c.class("TileMask"))?;
            }
            Err(other) => return Err(other),
        }
    } else {
        c.set(me.clone(), "textureMask", c.class("TileMask"))?;
    }
    match (|| -> Result<()> {
        c.set(
            me.clone(),
            "borderMask",
            c.cast(
                c.global(
                    "getDefinitionByName",
                    vec![c.get(c.get(local_p.clone(), "border")?, "@mask")?],
                )?,
                "Class",
                false,
            ),
        )?;
        Ok(())
    })() {
        Ok(()) => {}
        Err(Flow::Error(_)) => {
            c.set(me.clone(), "borderMask", Null)?;
        }
        Err(other) => return Err(other),
    }
    match (|| -> Result<()> {
        c.set(
            me.clone(),
            "floorMask",
            c.cast(
                c.global(
                    "getDefinitionByName",
                    vec![c.get(c.get(local_p.clone(), "floor")?, "@mask")?],
                )?,
                "Class",
                false,
            ),
        )?;
        Ok(())
    })() {
        Ok(()) => {}
        Err(Flow::Error(_)) => {
            c.set(me.clone(), "floorMask", Null)?;
        }
        Err(other) => return Err(other),
    }
    if c.truth(c.call(c.get(local_p.clone(), "filter")?, "length", vec![])?) {
        c.set(
            me.clone(),
            "F",
            c.get(
                c.get(c.class("Material"), "fils")?,
                &c.text(c.get(c.get(local_p.clone(), "filter")?, "@f")?),
            )?,
        )?;
    }
    if ((get_num(c, &local_p, "@rear")? > 0.0) || c.equal(c.get(local_p.clone(), "@ed")?, s("2"))) {
        c.set(me.clone(), "rear", B(true))?;
    }
    if (get_num(c, &local_p, "@slit")? > 0.0) {
        c.set(me.clone(), "slit", B(true))?;
    }
    Ok(U)
}

// @as3 ported fe.inter.Appear.colorToTransform | Rust implementation with shared game objects.
pub(super) fn appear_color_to_transform(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "uint");
    let arg_2 = arg(args, 1);
    let value_3 = N(f64::from(to_i32(c.num(N(290.0)))));
    let value_4 = N((290.0 - 255.0) / 255.0);
    c.set(c.get(me.clone(), "col")?, "tintMultiplier", N(1.0))?;
    c.set(c.get(me.clone(), "col")?, "tintColor", arg_1.clone())?;
    c.set(
        arg_2.clone(),
        "redMultiplier",
        c.bin(
            "+",
            N(get_num(c, &c.get(me.clone(), "col")?, "redOffset")? / c.num(value_3.clone())),
            value_4.clone(),
        ),
    )?;
    c.set(
        arg_2.clone(),
        "greenMultiplier",
        c.bin(
            "+",
            N(get_num(c, &c.get(me.clone(), "col")?, "greenOffset")? / c.num(value_3.clone())),
            value_4.clone(),
        ),
    )?;
    c.set(
        arg_2.clone(),
        "blueMultiplier",
        c.bin(
            "+",
            N(get_num(c, &c.get(me.clone(), "col")?, "blueOffset")? / c.num(value_3.clone())),
            value_4.clone(),
        ),
    )?;
    c.set(
        c.get(c.get(me.clone(), "vis")?, "slRed")?,
        "value",
        c.get(c.get(me.clone(), "col")?, "redOffset")?,
    )?;
    c.set(
        c.get(c.get(me.clone(), "vis")?, "slGreen")?,
        "value",
        c.get(c.get(me.clone(), "col")?, "greenOffset")?,
    )?;
    c.set(
        c.get(c.get(me.clone(), "vis")?, "slBlue")?,
        "value",
        c.get(c.get(me.clone(), "col")?, "blueOffset")?,
    )?;
    c.call(me.clone(), "setRGB", vec![])?;
    Ok(U)
}
