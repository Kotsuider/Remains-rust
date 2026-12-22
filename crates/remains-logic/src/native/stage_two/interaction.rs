use super::*;

// @as3 ported fe.serv.Desintegr.Desintegr | Rust implementation with shared game objects.
pub(super) fn desintegr_desintegr(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let arg_2 = N(f64::from(to_i32(c.num(arg(args, 1)))));
    c.set(me.clone(), "owner", arg_1.clone())?;
    c.set(me.clone(), "burnTip", arg_2.clone())?;
    c.set(
        me.clone(),
        "burnBmp",
        c.create(
            "BitmapData",
            vec![
                c.get(c.get(c.get(me.clone(), "owner")?, "vis")?, "width")?,
                c.get(c.get(c.get(me.clone(), "owner")?, "vis")?, "height")?,
                B(true),
                N(0.0),
            ],
        )?,
    )?;
    let value_3 = c.create("Matrix", vec![])?;
    let value_4 = c.call(
        c.get(c.get(me.clone(), "owner")?, "vis")?,
        "getBounds",
        vec![c.get(c.get(me.clone(), "owner")?, "vis")?],
    )?;
    c.set(
        value_3.clone(),
        "tx",
        N(-c.num(c.get(value_4.clone(), "left")?)),
    )?;
    c.set(
        value_3.clone(),
        "ty",
        N(-c.num(c.get(value_4.clone(), "top")?)),
    )?;
    c.call(
        c.get(me.clone(), "burnBmp")?,
        "draw",
        vec![c.get(c.get(me.clone(), "owner")?, "vis")?, value_3.clone()],
    )?;
    c.set(
        c.get(me.clone(), "owner")?,
        "vis",
        c.create("MovieClip", vec![])?,
    )?;
    c.set(
        me.clone(),
        "burnBm",
        c.create("Bitmap", vec![c.get(me.clone(), "burnBmp")?])?,
    )?;
    c.call(
        c.get(c.get(me.clone(), "owner")?, "vis")?,
        "addChild",
        vec![c.get(me.clone(), "burnBm")?],
    )?;
    c.set(
        c.get(me.clone(), "burnBm")?,
        "x",
        c.get(value_4.clone(), "left")?,
    )?;
    c.set(
        c.get(me.clone(), "burnBm")?,
        "y",
        c.get(value_4.clone(), "top")?,
    )?;
    if c.equal(c.get(me.clone(), "burnTip")?, N(1.0)) {
        c.set(
            me.clone(),
            "burnCt",
            c.create(
                "ColorTransform",
                vec![
                    N(1.0),
                    N(1.0),
                    N(1.0),
                    N(1.0),
                    N(255.0 / get_num(c, &me, "burnTime1")?),
                    N(100.0 / get_num(c, &me, "burnTime1")?),
                    N(0.0),
                    N(0.0),
                ],
            )?,
        )?;
        c.set(me.clone(), "burnPart", s("burn"))?;
        c.set(me.clone(), "burnGlowColor", N(16755200.0))?;
        c.call(
            c.class("Snd"),
            "ps",
            vec![
                s("desintegr_f"),
                c.get(c.get(me.clone(), "owner")?, "X")?,
                c.get(c.get(me.clone(), "owner")?, "Y")?,
            ],
        )?;
    } else {
        if c.equal(c.get(me.clone(), "burnTip")?, N(2.0)) {
            c.set(
                me.clone(),
                "burnCt",
                c.create(
                    "ColorTransform",
                    vec![
                        N(1.0),
                        N(1.0),
                        N(1.0),
                        N(1.0),
                        N(0.0),
                        N(255.0 / get_num(c, &me, "burnTime1")?),
                        N(100.0 / get_num(c, &me, "burnTime1")?),
                        N(0.0),
                    ],
                )?,
            )?;
            c.set(me.clone(), "burnPart", s("plakap"))?;
            c.set(me.clone(), "burnGlowColor", N(65280.0))?;
            c.call(
                c.class("Snd"),
                "ps",
                vec![
                    s("liquid_f"),
                    c.get(c.get(me.clone(), "owner")?, "X")?,
                    c.get(c.get(me.clone(), "owner")?, "Y")?,
                ],
            )?;
        } else {
            if c.equal(c.get(me.clone(), "burnTip")?, N(3.0)) {
                c.set(
                    me.clone(),
                    "burnCt",
                    c.create(
                        "ColorTransform",
                        vec![
                            N(1.0),
                            N(1.0),
                            N(1.0),
                            N(1.0),
                            N(155.0 / get_num(c, &me, "burnTime1")?),
                            N(155.0 / get_num(c, &me, "burnTime1")?),
                            N(255.0 / get_num(c, &me, "burnTime1")?),
                            N(0.0),
                        ],
                    )?,
                )?;
                c.set(me.clone(), "burnPart", s("burn"))?;
                c.set(me.clone(), "burnGlowColor", N(4474111.0))?;
                c.call(
                    c.class("Snd"),
                    "ps",
                    vec![
                        s("desintegr_f"),
                        c.get(c.get(me.clone(), "owner")?, "X")?,
                        c.get(c.get(me.clone(), "owner")?, "Y")?,
                    ],
                )?;
            } else {
                if c.equal(c.get(me.clone(), "burnTip")?, N(4.0)) {
                    c.set(
                        me.clone(),
                        "burnCt",
                        c.create(
                            "ColorTransform",
                            vec![
                                N(1.0),
                                N(1.0),
                                N(1.0),
                                N(1.0),
                                N(100.0 / get_num(c, &me, "burnTime1")?),
                                N(100.0 / get_num(c, &me, "burnTime1")?),
                                N(255.0 / get_num(c, &me, "burnTime1")?),
                                N(0.0),
                            ],
                        )?,
                    )?;
                    c.set(me.clone(), "burnPart", s("krupa"))?;
                    c.set(me.clone(), "burnGlowColor", N(255.0))?;
                    c.call(
                        c.class("Snd"),
                        "ps",
                        vec![
                            s("freezing_f"),
                            c.get(c.get(me.clone(), "owner")?, "X")?,
                            c.get(c.get(me.clone(), "owner")?, "Y")?,
                        ],
                    )?;
                } else {
                    if c.equal(c.get(me.clone(), "burnTip")?, N(5.0)) {
                        c.set(
                            me.clone(),
                            "burnCt",
                            c.create(
                                "ColorTransform",
                                vec![
                                    N(1.0),
                                    N(0.85),
                                    N(0.85),
                                    N(1.0),
                                    N(0.0),
                                    N(0.0),
                                    N(0.0),
                                    N(0.0),
                                ],
                            )?,
                        )?;
                        c.set(me.clone(), "burnPart", s("blood"))?;
                        c.set(me.clone(), "burnGlowColor", N(16711680.0))?;
                    } else {
                        if c.equal(c.get(me.clone(), "burnTip")?, N(6.0)) {
                            c.set(
                                me.clone(),
                                "burnCt",
                                c.create(
                                    "ColorTransform",
                                    vec![
                                        N(0.9),
                                        N(1.0),
                                        N(0.85),
                                        N(1.0),
                                        N(0.0),
                                        N(0.0),
                                        N(0.0),
                                        N(0.0),
                                    ],
                                )?,
                            )?;
                            c.set(me.clone(), "burnPart", s("gblood"))?;
                            c.set(me.clone(), "burnGlowColor", N(6736947.0))?;
                        } else {
                            if c.equal(c.get(me.clone(), "burnTip")?, N(7.0)) {
                                c.set(
                                    me.clone(),
                                    "burnCt",
                                    c.create(
                                        "ColorTransform",
                                        vec![
                                            N(1.0),
                                            N(0.85),
                                            N(0.88),
                                            N(1.0),
                                            N(0.0),
                                            N(0.0),
                                            N(0.0),
                                            N(0.0),
                                        ],
                                    )?,
                                )?;
                                c.set(me.clone(), "burnPart", s("pblood"))?;
                                c.set(me.clone(), "burnGlowColor", N(16738047.0))?;
                            }
                        }
                    }
                }
            }
        }
    }
    c.set(
        me.clone(),
        "burnKolPix",
        N(get_num(c, &c.get(me.clone(), "burnBmp")?, "height")?
            * get_num(c, &c.get(me.clone(), "burnBmp")?, "width")?),
    )?;
    c.set(me.clone(), "burnN", N(1.0))?;
    Ok(U)
}

// @as3 ported fe.serv.Interact.robocellFail | Rust implementation with shared game objects.
pub(super) fn interact_robocell_fail(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call(c.get(me.clone(), "loc")?, "robocellActivate", vec![])?;
    Ok(U)
}

// @as3 ported fe.serv.Interact.needRuna | Rust implementation with shared game objects.
pub(super) fn interact_need_runa(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    if (c.equal(c.get(me.clone(), "mineTip")?, N(6.0)) && (get_num(c, &me, "mine")? > 0.0)) {
        return Ok(N(f64::from(to_i32(c.num(N(1.0))))));
    }
    if (get_bool(c, &me, "noRuna")? || c.equal(c.get(me.clone(), "lock")?, N(0.0))) {
        return Ok(N(f64::from(to_i32(c.num(N(0.0))))));
    }
    if (is_nullish(&c.get(arg_1.clone(), "invent")?) || (get_num(c, &me, "mine")? > 0.0)) {
        return Ok(N(f64::from(to_i32(c.num(N(0.0))))));
    }
    let value_2 = c.call(
        c.get(arg_1.clone(), "pers")?,
        "getLockTip",
        vec![c.get(me.clone(), "lockTip")?],
    )?;
    let value_3 = c.call(
        c.get(arg_1.clone(), "pers")?,
        "getLockMaster",
        vec![c.get(me.clone(), "lockTip")?],
    )?;
    if ((c.equal(c.get(me.clone(), "lockTip")?, N(1.0))
        && (get_num(
            c,
            &c.get(
                c.get(c.get(arg_1.clone(), "invent")?, "items")?,
                &c.text(s("runa")),
            )?,
            "kol",
        )? > 0.0))
        && (((get_num(c, &me, "lock")? - c.num(value_2.clone())) > 1.0)
            || c.truth(c.bin(">", c.get(me.clone(), "lockLevel")?, value_3.clone()))))
    {
        return Ok(N(f64::from(to_i32(c.num(N(1.0))))));
    }
    if ((c.equal(c.get(me.clone(), "lockTip")?, N(2.0))
        && (get_num(
            c,
            &c.get(
                c.get(c.get(arg_1.clone(), "invent")?, "items")?,
                &c.text(s("reboot")),
            )?,
            "kol",
        )? > 0.0))
        && (((get_num(c, &me, "lock")? - c.num(value_2.clone())) > 1.0)
            || c.truth(c.bin(">", c.get(me.clone(), "lockLevel")?, value_3.clone()))))
    {
        return Ok(N(f64::from(to_i32(c.num(N(1.0))))));
    }
    Ok(N(f64::from(to_i32(c.num(N(0.0))))))
}

// @as3 ported fe.serv.Interact.beginAct | Rust implementation with shared game objects.
pub(super) fn interact_begin_act(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if c.equal(c.get(me.clone(), "allact")?, s("comein")) {
        c.call(
            c.get(me.clone(), "owner")?,
            "setVisState",
            vec![s("comein")],
        )?;
    }
    Ok(U)
}

// @as3 ported fe.serv.Interact.sound | Rust implementation with shared game objects.
pub(super) fn interact_sound(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(args.first().cloned().unwrap_or(Null), "String");
    if c.equal(arg_1.clone(), s("move")) {
        c.set(
            me.clone(),
            "moveCh",
            c.call(
                c.class("Snd"),
                "ps",
                vec![
                    s("move"),
                    c.get(me.clone(), "X")?,
                    c.get(me.clone(), "Y")?,
                    N(0.0),
                ],
            )?,
        )?;
    } else {
        if c.equal(arg_1.clone(), s("stop")) {
            if get_bool(c, &me, "moveCh")? {
                c.call(c.get(me.clone(), "moveCh")?, "stop", vec![])?;
            }
            c.set(
                me.clone(),
                "moveCh",
                c.call(
                    c.class("Snd"),
                    "ps",
                    vec![
                        s("move"),
                        c.get(me.clone(), "X")?,
                        c.get(me.clone(), "Y")?,
                        N(5500.0),
                    ],
                )?,
            )?;
        } else {
            if !c.equal(c.get(me.clone(), "sndAct")?, s("")) {
                c.set(
                    c.class("Snd"),
                    "actionCh",
                    c.call(
                        c.class("Snd"),
                        "ps",
                        vec![
                            c.get(me.clone(), "sndAct")?,
                            c.get(me.clone(), "X")?,
                            c.get(me.clone(), "Y")?,
                        ],
                    )?,
                )?;
            }
        }
    }
    Ok(U)
}

// @as3 ported fe.serv.NPC.refresh | Rust implementation with shared game objects.
pub(super) fn npc_refresh(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if c.equal(c.get(me.clone(), "id")?, s("calam")) {
        if (c.equal(c.get(me.clone(), "rep")?, N(0.0)) && get_bool(c, &me, "owner")?) {
            c.call(c.get(me.clone(), "owner")?, "command", vec![s("ai"), s("")])?;
        }
    }
    if c.equal(c.get(me.clone(), "id")?, s("calam2")) {
        c.set(
            me.clone(),
            "hidden",
            B(c.num(c.call(me.clone(), "trig", vec![s("storm")])?) > 0.0),
        )?;
    }
    if c.equal(c.get(me.clone(), "id")?, s("calam3")) {
        c.set(
            me.clone(),
            "hidden",
            B(!c.equal(c.call(me.clone(), "trig", vec![s("storm")])?, N(1.0))),
        )?;
    }
    if c.equal(c.get(me.clone(), "id")?, s("calam4")) {
        c.set(me.clone(), "hidden", {
            let lhs = B(!c.equal(c.call(me.clone(), "trig", vec![s("storm")])?, N(2.0)));
            if c.truth(lhs.clone()) {
                B(!c.equal(c.call(me.clone(), "trig", vec![s("storm")])?, N(3.0)))
            } else {
                lhs
            }
        })?;
    }
    if c.equal(c.get(me.clone(), "id")?, s("calam5")) {
        c.set(
            me.clone(),
            "hidden",
            B(!c.equal(c.call(me.clone(), "trig", vec![s("storm")])?, N(3.0))),
        )?;
    }
    if c.equal(c.get(me.clone(), "id")?, s("steel2")) {
        c.set(
            me.clone(),
            "hidden",
            B(c.num(c.call(me.clone(), "trig", vec![s("mbase_visited")])?) > 0.0),
        )?;
    }
    if c.equal(c.get(me.clone(), "id")?, s("steel")) {
        c.set(
            me.clone(),
            "hidden",
            B(c.equal(c.call(me.clone(), "trig", vec![s("storm")])?, N(5.0))),
        )?;
    }
    if c.equal(c.get(me.clone(), "id")?, s("askari")) {
        c.set(
            me.clone(),
            "hidden",
            B(c.num(c.call(me.clone(), "trig", vec![s("story_ranger")])?) > 0.0),
        )?;
    }
    if c.equal(c.get(me.clone(), "id")?, s("askari2")) {
        c.set(me.clone(), "hidden", {
            let lhs = B(c.num(c.call(me.clone(), "trig", vec![s("story_ranger")])?) <= 0.0);
            if !c.truth(lhs.clone()) {
                B(c.num(c.call(me.clone(), "trig", vec![s("storm")])?) > 0.0)
            } else {
                lhs
            }
        })?;
    }
    if c.equal(c.get(me.clone(), "id")?, s("patient")) {
        c.set(
            me.clone(),
            "zzzGen",
            B(c.equal(c.get(me.clone(), "rep")?, N(2.0))),
        )?;
    }
    if c.equal(c.get(me.clone(), "id")?, s("observer")) {
        c.set(
            me.clone(),
            "hidden",
            B(!c.equal(c.call(me.clone(), "trig", vec![s("observer")])?, N(1.0))),
        )?;
    }
    if c.equal(c.get(me.clone(), "id")?, s("observer2")) {
        c.set(
            me.clone(),
            "hidden",
            B(!c.equal(c.call(me.clone(), "trig", vec![s("storm")])?, N(2.0))),
        )?;
    }
    if c.equal(c.get(me.clone(), "id")?, s("askari3")) {
        c.set(
            me.clone(),
            "hidden",
            B(c.num(c.call(me.clone(), "trig", vec![s("storm")])?) < 2.0),
        )?;
    }
    if c.equal(c.get(me.clone(), "id")?, s("mentor")) {
        c.set(
            me.clone(),
            "hidden",
            B(c.num(c.call(me.clone(), "trig", vec![s("theend")])?) > 0.0),
        )?;
    }
    Ok(U)
}

// @as3 ported fe.serv.Script.Script | Rust implementation with shared game objects.
pub(super) fn script_script(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let arg_2 = args.get(1).cloned().unwrap_or(Null);
    let arg_3 = args.get(2).cloned().unwrap_or(Null);
    let arg_4 = B(c.truth(args.get(3).cloned().unwrap_or(B(false))));
    let mut value_5 = Null;
    c.set(me.clone(), "land", arg_2.clone())?;
    c.set(me.clone(), "owner", arg_3.clone())?;
    c.set(me.clone(), "acts", c.array(vec![]))?;
    if c.truth(c.call(c.get(arg_1.clone(), "@eve")?, "length", vec![])?) {
        c.set(me.clone(), "eve", c.get(arg_1.clone(), "@eve")?)?;
    }
    if c.truth(c.call(c.get(arg_1.clone(), "@act")?, "length", vec![])?) {
        c.call(me.clone(), "analiz", vec![arg_1.clone()])?;
    }
    if c.truth(c.call(c.get(arg_1.clone(), "s")?, "length", vec![])?) {
        for item in c.items(c.get(arg_1.clone(), "s")?, true)? {
            value_5 = c.coerce(item, "XML");
            c.call(me.clone(), "analiz", vec![value_5.clone()])?;
        }
    }
    if c.truth(arg_4.clone()) {
        c.set(me.clone(), "onTimer", B(true))?;
    }
    if (get_bool(c, &me, "land")? && get_bool(c, &me, "onTimer")?) {
        c.call(
            c.get(c.get(me.clone(), "land")?, "scripts")?,
            "push",
            vec![me.clone()],
        )?;
    }
    Ok(U)
}

// @as3 ported fe.serv.Vendor.save | Rust implementation with shared game objects.
pub(super) fn vendor_save(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_2 = Null;
    if is_nullish(&c.get(me.clone(), "id")?) {
        return Ok(Null);
    }
    let value_1 = c.array(vec![]);
    for item in c.items(c.get(me.clone(), "buys")?, true)? {
        value_2 = c.coerce(item, "Item");
        c.call(
            value_1.clone(),
            "push",
            vec![c.call(value_2.clone(), "save", vec![])?],
        )?;
    }
    Ok(value_1.clone())
}
