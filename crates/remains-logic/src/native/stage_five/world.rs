use super::*;

// @as3 ported fe.loc.Land.newLoc | Rust implementation with shared game objects.
pub(super) fn land_new_loc(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let arg_2 = N(f64::from(to_i32(c.num(arg(args, 1)))));
    let arg_3 = N(f64::from(to_i32(c.num(arg(args, 2)))));
    let arg_4 = N(f64::from(to_i32(
        c.num(args.get(3).cloned().unwrap_or(N(0.0))),
    )));
    let arg_5 = args.get(4).cloned().unwrap_or(Null);
    let value_6 = c.create(
        "Location",
        vec![
            me.clone(),
            c.get(arg_1.clone(), "xml")?,
            c.get(me.clone(), "rnd")?,
            arg_5.clone(),
        ],
    )?;
    let mut value_7 = U;
    c.set(
        value_6.clone(),
        "biom",
        c.get(c.get(me.clone(), "act")?, "biom")?,
    )?;
    c.set(value_6.clone(), "room", arg_1.clone())?;
    c.set(value_6.clone(), "landX", arg_2.clone())?;
    c.set(value_6.clone(), "landY", arg_3.clone())?;
    c.set(value_6.clone(), "landZ", arg_4.clone())?;
    c.set(
        value_6.clone(),
        "id",
        c.bin(
            "+",
            c.bin("+", c.bin("+", s("loc"), arg_2.clone()), s("_")),
            arg_3.clone(),
        ),
    )?;
    if (c.num(arg_4.clone()) > 0.0) {
        {
            let receiver = value_6.clone();
            let field = "id";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin("+", old, c.bin("+", s("_"), arg_4.clone())),
            )?;
        }
    }
    c.set(
        value_6.clone(),
        "unXp",
        c.get(c.get(me.clone(), "act")?, "xp")?,
    )?;
    value_7 = N(0.0);
    if get_bool(c, &me, "rnd")? {
        if c.equal(c.get(c.get(me.clone(), "act")?, "conf")?, N(0.0)) {
            value_7 = N(c.num(arg_3.clone()) / 2.0);
        }
        if c.equal(c.get(c.get(me.clone(), "act")?, "conf")?, N(1.0)) {
            value_7 = N(c.num(arg_3.clone()));
        }
        if c.equal(c.get(c.get(me.clone(), "act")?, "conf")?, N(2.0)) {
            value_7 = N(c.num(arg_3.clone()) * 2.5);
        }
    }
    c.call(
        me.clone(),
        "setLocDif",
        vec![value_6.clone(), value_7.clone()],
    )?;
    c.call(value_6.clone(), "addPlayer", vec![c.get(me.clone(), "gg")?])?;
    Ok(value_6.clone())
}

// @as3 ported fe.loc.Probation.Probation | Rust implementation with shared game objects.
pub(super) fn probation_probation(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let arg_2 = arg(args, 1);
    let mut value_3 = U;
    c.set(me.clone(), "xml", arg_1.clone())?;
    c.set(me.clone(), "loc", arg_2.clone())?;
    c.set(me.clone(), "id", c.get(c.get(me.clone(), "xml")?, "@id")?)?;
    c.set(
        me.clone(),
        "nazv",
        c.call(
            c.class("Res"),
            "txt",
            vec![s("m"), c.get(me.clone(), "id")?],
        )?,
    )?;
    c.set(
        me.clone(),
        "info",
        c.bin(
            "+",
            c.bin(
                "+",
                c.bin(
                    "+",
                    c.bin("+", s("<b>"), c.get(me.clone(), "nazv")?),
                    s("</b><br><br>"),
                ),
                c.call(
                    c.class("Res"),
                    "txt",
                    vec![s("m"), c.get(me.clone(), "id")?, N(1.0)],
                )?,
            ),
            s("<br>"),
        ),
    )?;
    if !c.equal(
        c.call(
            c.class("Res"),
            "txt",
            vec![s("m"), c.get(me.clone(), "id")?, N(3.0)],
        )?,
        s(""),
    ) {
        c.set(
            me.clone(),
            "help",
            c.bin(
                "+",
                c.bin(
                    "+",
                    s("<span class = 'r3'>"),
                    c.call(
                        c.class("Res"),
                        "txt",
                        vec![s("m"), c.get(me.clone(), "id")?, N(3.0)],
                    )?,
                ),
                s("</span>"),
            ),
        )?;
    }
    if !(get_bool(c, &c.get(me.clone(), "loc")?, "levitOn")?) {
        {
            let receiver = me.clone();
            let field = "info";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin(
                    "+",
                    old,
                    c.bin(
                        "+",
                        s("<br>"),
                        c.call(c.class("Res"), "guiText", vec![s("restr_levit")])?,
                    ),
                ),
            )?;
        }
    }
    if !(get_bool(c, &c.get(me.clone(), "loc")?, "portOn")?) {
        {
            let receiver = me.clone();
            let field = "info";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin(
                    "+",
                    old,
                    c.bin(
                        "+",
                        s("<br>"),
                        c.call(c.class("Res"), "guiText", vec![s("restr_port")])?,
                    ),
                ),
            )?;
        }
    }
    if !(get_bool(c, &c.get(me.clone(), "loc")?, "destroyOn")?) {
        {
            let receiver = me.clone();
            let field = "info";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin(
                    "+",
                    old,
                    c.bin(
                        "+",
                        s("<br>"),
                        c.call(c.class("Res"), "guiText", vec![s("restr_des")])?,
                    ),
                ),
            )?;
        }
    }
    if c.truth(c.call(
        c.get(c.get(me.clone(), "xml")?, "@prize")?,
        "length",
        vec![],
    )?) {
        c.set(me.clone(), "prizeActive", B(true))?;
    }
    if c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "@tip")?, "length", vec![])?) {
        c.set(me.clone(), "tip", c.get(c.get(me.clone(), "xml")?, "@tip")?)?;
    }
    if c.truth(c.call(
        c.get(c.get(me.clone(), "xml")?, "@close")?,
        "length",
        vec![],
    )?) {
        c.set(me.clone(), "isClose", B(true))?;
    }
    if !c.equal(c.get(me.clone(), "tip")?, N(2.0)) {
        c.set(c.get(me.clone(), "loc")?, "petOn", B(false))?;
    }
    if c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "scr")?, "length", vec![])?) {
        for item in c.items(c.get(c.get(me.clone(), "xml")?, "scr")?, true)? {
            value_3 = c.coerce(item, "*");
            if c.equal(c.get(value_3.clone(), "@eve")?, s("alarm")) {
                c.set(
                    me.clone(),
                    "alarmScript",
                    c.create(
                        "Script",
                        vec![value_3.clone(), c.get(c.get(me.clone(), "loc")?, "land")?],
                    )?,
                )?;
            }
            if c.equal(c.get(value_3.clone(), "@eve")?, s("out")) {
                c.set(
                    me.clone(),
                    "outScript",
                    c.create(
                        "Script",
                        vec![value_3.clone(), c.get(c.get(me.clone(), "loc")?, "land")?],
                    )?,
                )?;
            }
            if c.equal(c.get(value_3.clone(), "@eve")?, s("in")) {
                c.set(
                    me.clone(),
                    "inScript",
                    c.create(
                        "Script",
                        vec![value_3.clone(), c.get(c.get(me.clone(), "loc")?, "land")?],
                    )?,
                )?;
            }
            if c.equal(c.get(value_3.clone(), "@eve")?, s("close")) {
                c.set(
                    me.clone(),
                    "closeScript",
                    c.create(
                        "Script",
                        vec![value_3.clone(), c.get(c.get(me.clone(), "loc")?, "land")?],
                    )?,
                )?;
            }
        }
    }
    if c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "wave")?, "length", vec![])?) {
        c.set(
            me.clone(),
            "maxwave",
            c.call(c.get(c.get(me.clone(), "xml")?, "wave")?, "length", vec![])?,
        )?;
    }
    Ok(U)
}

// @as3 ported fe.loc.Trap.Trap | Rust implementation with shared game objects.
pub(super) fn trap_trap(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let arg_2 = c.coerce(arg(args, 1), "String");
    let arg_3 = N(f64::from(to_i32(
        c.num(args.get(2).cloned().unwrap_or(N(0.0))),
    )));
    let arg_4 = N(f64::from(to_i32(
        c.num(args.get(3).cloned().unwrap_or(N(0.0))),
    )));
    let mut value_7 = U;
    let mut value_5 = U;
    let mut value_6 = U;
    let mut value_8 = U;
    c.set(me.clone(), "loc", arg_1.clone())?;
    c.set(me.clone(), "sloy", N(0.0))?;
    c.set(me.clone(), "prior", N(1.0))?;
    c.set(me.clone(), "id", arg_2.clone())?;
    c.set(me.clone(), "X", arg_3.clone())?;
    c.set(me.clone(), "Y", arg_4.clone())?;
    value_5 = c.call(
        c.class("Res"),
        "getClass",
        vec![
            c.bin("+", s("vistrap"), c.get(me.clone(), "id")?),
            Null,
            c.class("vistrapspikes"),
        ],
    )?;
    value_6 = c.call(
        c.class("Res"),
        "getClass",
        vec![
            c.bin(
                "+",
                c.bin("+", s("vistrap"), c.get(me.clone(), "id")?),
                s("2"),
            ),
            Null,
            Null,
        ],
    )?;
    c.set(
        me.clone(),
        "vis",
        c.create(&c.class_name(value_5.clone()), vec![])?,
    )?;
    c.set(
        me.clone(),
        "vis2",
        c.create(&c.class_name(value_6.clone()), vec![])?,
    )?;
    value_7 = c.bin(
        "+",
        N((c.random() * get_num(c, &c.get(me.clone(), "vis")?, "totalFrames")?).floor()),
        N(1.0),
    );
    value_8 = c.bin(
        "+",
        N((c.random() * get_num(c, &c.get(me.clone(), "vis")?, "totalFrames")?).floor()),
        N(1.0),
    );
    c.set(me.clone(), "levitPoss", B(false))?;
    c.call(
        c.get(me.clone(), "vis")?,
        "gotoAndStop",
        vec![value_7.clone()],
    )?;
    c.call(
        c.get(me.clone(), "vis2")?,
        "gotoAndStop",
        vec![value_8.clone()],
    )?;
    c.call(me.clone(), "getXmlParam", vec![])?;
    if !(get_bool(c, &me, "anim")?) {
        c.set(c.get(me.clone(), "vis")?, "cacheAsBitmap", B(true))?;
    }
    if (get_bool(c, &me, "vis2")? && !(get_bool(c, &me, "anim")?)) {
        c.set(c.get(me.clone(), "vis2")?, "cacheAsBitmap", B(true))?;
    }
    c.set(
        me.clone(),
        "X1",
        N(get_num(c, &me, "X")? - (get_num(c, &me, "scX")? / 2.0)),
    )?;
    c.set(
        me.clone(),
        "X2",
        c.bin(
            "+",
            c.get(me.clone(), "X")?,
            N(get_num(c, &me, "scX")? / 2.0),
        ),
    )?;
    if get_bool(c, &me, "floor")? {
        c.set(
            me.clone(),
            "Y1",
            N(get_num(c, &me, "Y")? - get_num(c, &me, "scY")?),
        )?;
        c.set(me.clone(), "Y2", c.get(me.clone(), "Y")?)?;
    } else {
        c.set(
            me.clone(),
            "Y1",
            N(get_num(c, &me, "Y")? - get_num(c, &c.class("World"), "tileY")?),
        )?;
        c.set(
            me.clone(),
            "Y2",
            c.bin("+", c.get(me.clone(), "Y1")?, c.get(me.clone(), "scY")?),
        )?;
    }
    c.set(c.get(me.clone(), "vis")?, "x", c.get(me.clone(), "X")?)?;
    c.set(c.get(me.clone(), "vis")?, "y", c.get(me.clone(), "Y")?)?;
    c.set(c.get(me.clone(), "vis2")?, "x", c.get(me.clone(), "X")?)?;
    c.set(c.get(me.clone(), "vis2")?, "y", c.get(me.clone(), "Y")?)?;
    c.set(
        me.clone(),
        "cTransform",
        c.get(c.get(me.clone(), "loc")?, "cTransform")?,
    )?;
    c.call(me.clone(), "bindTile", vec![])?;
    Ok(U)
}

// @as3 ported fe.serv.Interact.update | Rust implementation with shared game objects.
pub(super) fn interact_update(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if (get_bool(c, &me, "userAction")? && !c.equal(c.get(me.clone(), "userAction")?, s(""))) {
        c.set(
            me.clone(),
            "actionText",
            c.call(
                c.class("Res"),
                "guiText",
                vec![c.get(me.clone(), "userAction")?],
            )?,
        )?;
    } else {
        if (get_bool(c, &me, "active")? && (get_num(c, &me, "action")? > 0.0)) {
            if c.equal(c.get(me.clone(), "action")?, N(1.0)) {
                c.set(
                    me.clone(),
                    "actionText",
                    c.call(
                        c.class("Res"),
                        "guiText",
                        vec![if !(get_bool(c, &me, "open")?) {
                            s("open")
                        } else {
                            s("close")
                        }],
                    )?,
                )?;
            }
            if c.equal(c.get(me.clone(), "action")?, N(2.0)) {
                c.set(
                    me.clone(),
                    "actionText",
                    c.call(c.class("Res"), "guiText", vec![s("use")])?,
                )?;
            }
            if c.equal(c.get(me.clone(), "action")?, N(3.0)) {
                c.set(
                    me.clone(),
                    "actionText",
                    c.call(c.class("Res"), "guiText", vec![s("remine")])?,
                )?;
            }
            if c.equal(c.get(me.clone(), "action")?, N(4.0)) {
                c.set(
                    me.clone(),
                    "actionText",
                    c.call(c.class("Res"), "guiText", vec![s("press")])?,
                )?;
            }
            if c.equal(c.get(me.clone(), "action")?, N(5.0)) {
                c.set(
                    me.clone(),
                    "actionText",
                    c.call(c.class("Res"), "guiText", vec![s("shutoff")])?,
                )?;
            }
            if c.equal(c.get(me.clone(), "action")?, N(8.0)) {
                c.set(
                    me.clone(),
                    "actionText",
                    c.call(c.class("Res"), "guiText", vec![s("comein")])?,
                )?;
            }
            if c.equal(c.get(me.clone(), "action")?, N(9.0)) {
                c.set(
                    me.clone(),
                    "actionText",
                    c.call(c.class("Res"), "guiText", vec![s("exit")])?,
                )?;
            }
            if c.equal(c.get(me.clone(), "action")?, N(10.0)) {
                c.set(
                    me.clone(),
                    "actionText",
                    c.call(c.class("Res"), "guiText", vec![s("beginm")])?,
                )?;
            }
            if c.equal(c.get(me.clone(), "action")?, N(11.0)) {
                c.set(
                    me.clone(),
                    "actionText",
                    c.call(c.class("Res"), "guiText", vec![s("return")])?,
                )?;
            }
            if c.equal(c.get(me.clone(), "action")?, N(12.0)) {
                c.set(
                    me.clone(),
                    "actionText",
                    c.call(c.class("Res"), "guiText", vec![s("see")])?,
                )?;
            }
        } else {
            c.set(me.clone(), "actionText", s(""))?;
        }
    }
    if (get_num(c, &me, "mine")? > 0.0) {
        if c.equal(c.get(me.clone(), "mineTip")?, N(6.0)) {
            c.set(
                me.clone(),
                "stateText",
                c.bin(
                    "+",
                    c.bin(
                        "+",
                        s("<span class = 'r2'>"),
                        c.call(c.class("Res"), "guiText", vec![s("signal")])?,
                    ),
                    s("</span>"),
                ),
            )?;
            c.set(
                me.clone(),
                "actionText",
                c.call(c.class("Res"), "guiText", vec![s("shutoff")])?,
            )?;
        } else {
            if c.truth(c.cast(c.get(me.clone(), "owner")?, "Box", true)) {
                c.set(
                    me.clone(),
                    "stateText",
                    c.bin(
                        "+",
                        c.bin(
                            "+",
                            s("<span class = 'warn'>"),
                            c.call(c.class("Res"), "guiText", vec![s("mined")])?,
                        ),
                        s("</span>"),
                    ),
                )?;
            }
            c.set(
                me.clone(),
                "actionText",
                c.call(c.class("Res"), "guiText", vec![s("remine")])?,
            )?;
        }
        c.set(me.clone(), "sndAct", s("rem_act"))?;
    } else {
        if (get_num(c, &me, "lock")? > 0.0) {
            if c.equal(c.get(me.clone(), "lockTip")?, N(0.0)) {
                c.set(
                    me.clone(),
                    "stateText",
                    c.bin(
                        "+",
                        c.bin(
                            "+",
                            s("<span class = 'r2'>"),
                            c.call(c.class("Res"), "guiText", vec![s("lock")])?,
                        ),
                        s("</span>"),
                    ),
                )?;
                c.set(me.clone(), "actionText", s(""))?;
                c.set(me.clone(), "sndAct", s("lock_act"))?;
            }
            if c.equal(c.get(me.clone(), "lockTip")?, N(1.0)) {
                if (get_num(c, &me, "lock")? >= 100.0) {
                    c.set(
                        me.clone(),
                        "stateText",
                        c.bin(
                            "+",
                            c.bin(
                                "+",
                                s("<span class = 'r3'>"),
                                c.call(c.class("Res"), "guiText", vec![s("zhopa")])?,
                            ),
                            s("</span>"),
                        ),
                    )?;
                } else {
                    c.set(
                        me.clone(),
                        "stateText",
                        c.bin(
                            "+",
                            c.bin(
                                "+",
                                s("<span class = 'r2'>"),
                                c.call(c.class("Res"), "guiText", vec![s("lock")])?,
                            ),
                            s("</span>"),
                        ),
                    )?;
                }
                c.set(
                    me.clone(),
                    "actionText",
                    c.call(c.class("Res"), "guiText", vec![s("unlock")])?,
                )?;
                c.set(me.clone(), "sndAct", s("lock_act"))?;
            }
            if c.equal(c.get(me.clone(), "lockTip")?, N(2.0)) {
                if (get_num(c, &me, "lock")? >= 100.0) {
                    c.set(
                        me.clone(),
                        "stateText",
                        c.bin(
                            "+",
                            c.bin(
                                "+",
                                s("<span class = 'r3'>"),
                                c.call(c.class("Res"), "guiText", vec![s("block")])?,
                            ),
                            s("</span>"),
                        ),
                    )?;
                } else {
                    c.set(
                        me.clone(),
                        "stateText",
                        c.bin(
                            "+",
                            c.bin(
                                "+",
                                s("<span class = 'r2'>"),
                                c.call(c.class("Res"), "guiText", vec![s("termlock")])?,
                            ),
                            s("</span>"),
                        ),
                    )?;
                }
                c.set(
                    me.clone(),
                    "actionText",
                    c.call(c.class("Res"), "guiText", vec![s("termunlock")])?,
                )?;
                c.set(me.clone(), "sndAct", s("term_act"))?;
            }
            if c.equal(c.get(me.clone(), "lockTip")?, N(4.0)) {
                c.set(
                    me.clone(),
                    "actionText",
                    c.call(c.class("Res"), "guiText", vec![s("shutoff")])?,
                )?;
                c.set(me.clone(), "sndAct", s("rem_act"))?;
            }
            if c.equal(c.get(me.clone(), "lockTip")?, N(5.0)) {
                c.set(
                    me.clone(),
                    "actionText",
                    c.call(c.class("Res"), "guiText", vec![s("fixup")])?,
                )?;
                c.set(me.clone(), "sndAct", s("rem_act"))?;
            }
        } else {
            if c.equal(c.get(me.clone(), "cont")?, s("empty")) {
                c.set(
                    me.clone(),
                    "stateText",
                    c.bin(
                        "+",
                        c.bin(
                            "+",
                            s("<span class = 'r0'>"),
                            c.call(c.class("Res"), "guiText", vec![s("empty")])?,
                        ),
                        s("</span>"),
                    ),
                )?;
            } else {
                c.set(me.clone(), "stateText", s(""))?;
            }
        }
    }
    Ok(U)
}

// @as3 ported fe.serv.Interact.setDoor | Rust implementation with shared game objects.
pub(super) fn interact_set_door(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if ((get_bool(c, &me, "inited")? && !(get_bool(c, &me, "open")?))
        && c.truth(c.call(
            c.cast(c.get(me.clone(), "owner")?, "Box", false),
            "attDoor",
            vec![],
        )?))
    {
        c.set(me.clone(), "open", B(true))?;
        if (get_num(c, &me, "t_autoClose")? <= 0.0) {
            c.call(
                c.get(c.get(c.class("World"), "w")?, "gui")?,
                "infoText",
                vec![s("noClose"), Null, Null, B(false)],
            )?;
        }
        return Ok(U);
    }
    c.call(
        c.cast(c.get(me.clone(), "owner")?, "Box", false),
        "setDoor",
        vec![c.get(me.clone(), "open")?],
    )?;
    Ok(U)
}

// @as3 ported fe.serv.Item.Item | Rust implementation with shared game objects.
pub(super) fn item_item(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "String");
    let arg_2 = c.coerce(arg(args, 1), "String");
    let arg_3 = N(f64::from(to_i32(
        c.num(args.get(2).cloned().unwrap_or(N(-c.num(N(1.0))))),
    )));
    let arg_4 = N(f64::from(to_i32(
        c.num(args.get(3).cloned().unwrap_or(N(0.0))),
    )));
    let arg_5 = args.get(4).cloned().unwrap_or(Null);
    let mut local_l = Null;
    let mut local_wid = c.coerce(Null, "String");
    let local_ntip = c.coerce(arg_1.clone(), "String");
    let local_nid = c.coerce(arg_2.clone(), "String");
    let local_nkol = N(f64::from(to_i32(c.num(arg_3.clone()))));
    let local_nvar = N(f64::from(to_i32(c.num(arg_4.clone()))));
    let local_nxml = arg_5.clone();
    c.set(me.clone(), "variant", local_nvar.clone())?;
    if (!is_nullish(&local_nid)
        && c.equal(
            c.call(
                local_nid.clone(),
                "charAt",
                vec![N(get_num(c, &local_nid, "length")? - 2.0)],
            )?,
            s("^"),
        ))
    {
        c.set(
            me.clone(),
            "variant",
            N(f64::from(to_i32(c.num(c.call(
                local_nid.clone(),
                "charAt",
                vec![N(get_num(c, &local_nid, "length")? - 1.0)],
            )?)))),
        )?;
        c.set(
            me.clone(),
            "id",
            c.call(
                local_nid.clone(),
                "substr",
                vec![N(0.0), N(get_num(c, &local_nid, "length")? - 2.0)],
            )?,
        )?;
    } else {
        c.set(me.clone(), "id", local_nid.clone())?;
    }
    c.set(me.clone(), "tip", local_ntip.clone())?;
    c.set(me.clone(), "kol", local_nkol.clone())?;
    if (c.equal(c.get(me.clone(), "tip")?, s("")) || is_nullish(&c.get(me.clone(), "tip")?)) {
        c.call(me.clone(), "itemTip", vec![])?;
    }
    if c.equal(c.get(me.clone(), "tip")?, c.get(c.class("Item"), "L_UNIQ")?) {
        c.set(me.clone(), "tip", c.get(c.class("Item"), "L_WEAPON")?)?;
    }
    if is_nullish(&local_nxml) {
        if c.equal(
            c.get(me.clone(), "tip")?,
            c.get(c.class("Item"), "L_ARMOR")?,
        ) {
            local_l = c.select(
                c.get(c.get(c.class("AllData"), "d")?, "armor")?,
                |candidate| {
                    Ok(c.truth(B(
                        c.equal(c.get(candidate.clone(), "@id")?, c.get(me.clone(), "id")?)
                    )))
                },
            )?;
        } else {
            if c.equal(
                c.get(me.clone(), "tip")?,
                c.get(c.class("Item"), "L_WEAPON")?,
            ) {
                local_l = c.select(
                    c.get(c.get(c.class("AllData"), "d")?, "weapon")?,
                    |candidate| {
                        Ok(c.truth(B(
                            c.equal(c.get(candidate.clone(), "@id")?, c.get(me.clone(), "id")?)
                        )))
                    },
                )?;
            } else {
                local_l = c.select(
                    c.get(c.get(c.class("AllData"), "d")?, "item")?,
                    |candidate| {
                        Ok(c.truth(B(
                            c.equal(c.get(candidate.clone(), "@id")?, c.get(me.clone(), "id")?)
                        )))
                    },
                )?;
            }
        }
        if c.truth(c.call(local_l.clone(), "length", vec![])?) {
            c.set(me.clone(), "xml", c.get(local_l.clone(), &c.text(N(0.0)))?)?;
            c.set(
                me.clone(),
                "wtip",
                c.get(c.get(me.clone(), "xml")?, "@tip")?,
            )?;
        }
    } else {
        c.set(me.clone(), "xml", local_nxml.clone())?;
        c.set(
            me.clone(),
            "wtip",
            c.get(c.get(me.clone(), "xml")?, "@tip")?,
        )?;
    }
    if (c.equal(
        c.get(me.clone(), "tip")?,
        c.get(c.class("Item"), "L_ARMOR")?,
    ) || c.equal(
        c.get(me.clone(), "tip")?,
        c.get(c.class("Item"), "L_WEAPON")?,
    )) {
        c.set(me.clone(), "kol", N(1.0))?;
        if ((c.equal(
            c.get(me.clone(), "tip")?,
            c.get(c.class("Item"), "L_ARMOR")?,
        ) && get_bool(c, &me, "xml")?)
            && c.equal(c.get(c.get(me.clone(), "xml")?, "@tip")?, s("3")))
        {
            c.set(me.clone(), "sost", N(1.0))?;
        } else {
            if c.equal(local_nkol.clone(), N(0.0)) {
                c.set(
                    me.clone(),
                    "sost",
                    c.bin("+", N(0.05), N(c.random() * 0.15)),
                )?;
            }
            if c.equal(local_nkol.clone(), N(1.0)) {
                c.set(me.clone(), "sost", c.bin("+", N(0.6), N(c.random() * 0.25)))?;
            }
        }
    }
    if ((get_num(c, &me, "kol")? < 0.0) && get_bool(c, &me, "xml")?) {
        if c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "@kol")?, "length", vec![])?) {
            c.set(me.clone(), "kol", c.get(c.get(me.clone(), "xml")?, "@kol")?)?;
        } else {
            c.set(me.clone(), "kol", N(1.0))?;
        }
    }
    if (c.equal(
        c.get(me.clone(), "tip")?,
        c.get(c.class("Item"), "L_WEAPON")?,
    ) || c.equal(c.get(me.clone(), "tip")?, c.get(c.class("Item"), "L_EXPL")?))
    {
        if c.equal(c.get(me.clone(), "variant")?, N(0.0)) {
            c.set(
                me.clone(),
                "nazv",
                c.call(
                    c.class("Res"),
                    "txt",
                    vec![s("w"), c.get(me.clone(), "id")?],
                )?,
            )?;
        } else {
            if c.truth(c.call(
                c.class("Res"),
                "istxt",
                vec![
                    s("w"),
                    c.bin(
                        "+",
                        c.bin("+", c.get(me.clone(), "id")?, s("^")),
                        c.get(me.clone(), "variant")?,
                    ),
                ],
            )?) {
                c.set(
                    me.clone(),
                    "nazv",
                    c.call(
                        c.class("Res"),
                        "txt",
                        vec![
                            s("w"),
                            c.bin(
                                "+",
                                c.bin("+", c.get(me.clone(), "id")?, s("^")),
                                c.get(me.clone(), "variant")?,
                            ),
                        ],
                    )?,
                )?;
            } else {
                c.set(
                    me.clone(),
                    "nazv",
                    c.bin(
                        "+",
                        c.call(
                            c.class("Res"),
                            "txt",
                            vec![s("w"), c.get(me.clone(), "id")?],
                        )?,
                        s(" - II"),
                    ),
                )?;
            }
        }
        if c.equal(c.get(me.clone(), "tip")?, c.get(c.class("Item"), "L_EXPL")?) {
            c.set(me.clone(), "wtip", s("w5"))?;
        } else {
            c.set(
                me.clone(),
                "wtip",
                c.bin("+", s("w"), c.get(local_l.clone(), "@skill")?),
            )?;
        }
    } else {
        if c.equal(
            c.get(me.clone(), "tip")?,
            c.get(c.class("Item"), "L_ARMOR")?,
        ) {
            c.set(
                me.clone(),
                "nazv",
                c.call(
                    c.class("Res"),
                    "txt",
                    vec![s("a"), c.get(me.clone(), "id")?],
                )?,
            )?;
            if (get_bool(c, &me, "xml")?
                && c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "@tip")?, "length", vec![])?))
            {
                c.set(
                    me.clone(),
                    "wtip",
                    c.bin("+", s("armor"), c.get(c.get(me.clone(), "xml")?, "@tip")?),
                )?;
            } else {
                c.set(me.clone(), "wtip", s("armor1"))?;
            }
        } else {
            if (get_bool(c, &me, "xml")?
                && c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "@base")?, "length", vec![])?))
            {
                c.set(
                    me.clone(),
                    "base",
                    c.get(c.get(me.clone(), "xml")?, "@base")?,
                )?;
                c.set(
                    me.clone(),
                    "nazv",
                    c.call(
                        c.class("Res"),
                        "txt",
                        vec![s("i"), c.get(me.clone(), "base")?],
                    )?,
                )?;
                if c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "@mod")?, "length", vec![])?) {
                    {
                        let receiver = me.clone();
                        let field = "nazv";
                        let old = c.get(receiver.clone(), field)?;
                        c.set(
                            receiver,
                            field,
                            c.bin(
                                "+",
                                old,
                                c.bin(
                                    "+",
                                    c.bin(
                                        "+",
                                        s(" ("),
                                        c.call(
                                            c.class("Res"),
                                            "pipText",
                                            vec![c.bin(
                                                "+",
                                                s("am_"),
                                                c.get(c.get(me.clone(), "xml")?, "@mod")?,
                                            )],
                                        )?,
                                    ),
                                    s(")"),
                                ),
                            ),
                        )?;
                    }
                }
            } else {
                c.set(
                    me.clone(),
                    "nazv",
                    c.call(
                        c.class("Res"),
                        "txt",
                        vec![s("i"), c.get(me.clone(), "id")?],
                    )?,
                )?;
            }
        }
    }
    if ((c.equal(c.get(me.clone(), "tip")?, c.get(c.class("Item"), "L_ITEM")?)
        && get_bool(c, &me, "xml")?)
        && c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "@tip")?, "length", vec![])?))
    {
        c.set(me.clone(), "tip", c.get(c.get(me.clone(), "xml")?, "@tip")?)?;
    }
    if (c.equal(
        c.get(me.clone(), "tip")?,
        c.get(c.class("Item"), "L_SCHEME")?,
    ) && !(c.truth(c.call(
        c.class("Res"),
        "istxt",
        vec![s("i"), c.get(me.clone(), "id")?],
    )?))) {
        local_wid = c.coerce(
            c.call(c.get(me.clone(), "id")?, "substr", vec![N(2.0)])?,
            "String",
        );
        if c.equal(c.get(c.get(me.clone(), "xml")?, "@work")?, s("work")) {
            c.set(
                me.clone(),
                "nazv",
                c.bin(
                    "+",
                    c.bin(
                        "+",
                        c.bin(
                            "+",
                            c.call(c.class("Res"), "pipText", vec![s("scheme1")])?,
                            s(" «"),
                        ),
                        c.call(c.class("Res"), "txt", vec![s("i"), local_wid.clone()])?,
                    ),
                    s("»"),
                ),
            )?;
        } else {
            c.set(
                me.clone(),
                "nazv",
                c.bin(
                    "+",
                    c.bin(
                        "+",
                        c.bin(
                            "+",
                            c.call(c.class("Res"), "pipText", vec![s("recipe")])?,
                            s(" «"),
                        ),
                        c.call(c.class("Res"), "txt", vec![s("i"), local_wid.clone()])?,
                    ),
                    s("»"),
                ),
            )?;
        }
    }
    if (c.equal(c.get(me.clone(), "tip")?, c.get(c.class("Item"), "L_AMMO")?)
        || c.equal(c.get(me.clone(), "tip")?, c.get(c.class("Item"), "L_EXPL")?))
    {
        c.set(me.clone(), "invCat", N(2.0))?;
    }
    if ((((get_bool(c, &me, "xml")? && (get_num(c, &c.get(me.clone(), "xml")?, "@us")? > 0.0))
        && !c.equal(c.get(me.clone(), "tip")?, c.get(c.class("Item"), "L_FOOD")?))
        && !c.equal(c.get(me.clone(), "tip")?, s("eda")))
        && !c.equal(c.get(me.clone(), "tip")?, c.get(c.class("Item"), "L_BOOK")?))
    {
        c.set(me.clone(), "invCat", N(1.0))?;
    }
    if (c.equal(
        c.get(me.clone(), "tip")?,
        c.get(c.class("Item"), "L_WEAPON")?,
    ) && get_bool(c, &me, "xml")?)
    {
        if !c.equal(c.get(c.get(me.clone(), "xml")?, "@tip")?, N(4.0)) {
            c.set(me.clone(), "mass", N(1.0))?;
        }
        if (c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "phis")?, "length", vec![])?)
            && c.truth(c.call(
                c.get(c.get(c.get(me.clone(), "xml")?, "phis")?, "@m")?,
                "length",
                vec![],
            )?))
        {
            c.set(
                me.clone(),
                "mass",
                c.get(c.get(c.get(me.clone(), "xml")?, "phis")?, "@m")?,
            )?;
        }
    }
    if get_bool(c, &me, "xml")? {
        if c.truth(c.call(
            c.get(c.get(me.clone(), "xml")?, "@invcat")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "invCat",
                c.get(c.get(me.clone(), "xml")?, "@invcat")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(me.clone(), "xml")?, "@invis")?,
            "length",
            vec![],
        )?) {
            c.set(me.clone(), "invis", B(true))?;
        }
        if c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "@fc")?, "length", vec![])?) {
            c.set(me.clone(), "fc", c.get(c.get(me.clone(), "xml")?, "@fc")?)?;
        }
        if c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "@mess")?, "length", vec![])?) {
            c.set(
                me.clone(),
                "mess",
                c.get(c.get(me.clone(), "xml")?, "@mess")?,
            )?;
        }
        if c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "@m")?, "length", vec![])?) {
            c.set(me.clone(), "mass", c.get(c.get(me.clone(), "xml")?, "@m")?)?;
        }
    }
    Ok(U)
}

// @as3 ported fe.serv.Item.checkAuto | Rust implementation with shared game objects.
pub(super) fn item_check_auto(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = B(c.truth(args.first().cloned().unwrap_or(B(false))));
    let mut value_3 = U;
    let value_2 = c.get(c.get(c.class("World"), "w")?, "invent")?;
    if c.equal(
        c.get(me.clone(), "tip")?,
        c.get(c.class("Item"), "L_WEAPON")?,
    ) {
        value_3 = c.get(
            c.get(value_2.clone(), "weapons")?,
            &c.text(c.get(me.clone(), "id")?),
        )?;
        if (!is_nullish(&value_3)
            && (get_bool(c, &c.get(c.class("World"), "w")?, "vsWeaponRep")?
                || c.truth(arg_1.clone())))
        {
            if (c.truth(c.bin(
                "<=",
                c.get(value_3.clone(), "hp")?,
                c.get(value_3.clone(), "maxhp")?,
            )) && ((c.equal(c.get(value_3.clone(), "respect")?, N(0.0))
                || c.equal(c.get(value_3.clone(), "respect")?, N(2.0)))
                || !(get_bool(c, &c.get(c.class("World"), "w")?, "hardInv")?)))
            {
                return Ok(B(true));
            }
            if (c.truth(arg_1.clone()) && get_bool(c, &c.get(c.class("World"), "w")?, "hardInv")?) {
                c.set(me.clone(), "shpun", N(2.0))?;
            }
            return Ok(B(false));
        }
        if (is_nullish(&value_3) && get_bool(c, &c.get(c.class("World"), "w")?, "vsWeaponNew")?) {
            if get_bool(c, &c.get(c.class("World"), "w")?, "hardInv")? {
                if c.equal(c.get(me.clone(), "mass")?, N(0.0)) {
                    return Ok(B(true));
                }
                if (get_num(c, &c.get(me.clone(), "xml")?, "@tip")? <= 3.0) {
                    if c.truth(c.bin(
                        "<=",
                        c.get(value_2.clone(), "massW")?,
                        N(
                            (get_num(c, &c.get(c.get(c.class("World"), "w")?, "pers")?, "maxmW")?
                                - get_num(c, &me, "mass")?),
                        ),
                    )) {
                        return Ok(B(true));
                    }
                    if c.truth(arg_1.clone()) {
                        c.call(
                            c.get(c.get(c.class("World"), "w")?, "gui")?,
                            "infoText",
                            vec![s("fullWeap")],
                        )?;
                    }
                    return Ok(B(false));
                }
                if c.equal(c.get(c.get(me.clone(), "xml")?, "@tip")?, N(5.0)) {
                    if c.truth(c.bin(
                        "<=",
                        c.get(value_2.clone(), "massM")?,
                        N(
                            (get_num(c, &c.get(c.get(c.class("World"), "w")?, "pers")?, "maxmM")?
                                - get_num(c, &me, "mass")?),
                        ),
                    )) {
                        return Ok(B(true));
                    }
                    if c.truth(arg_1.clone()) {
                        c.call(
                            c.get(c.get(c.class("World"), "w")?, "gui")?,
                            "infoText",
                            vec![s("fullMagic")],
                        )?;
                    }
                    return Ok(B(false));
                }
                return Ok(B(false));
            }
            return Ok(B(true));
        }
        return Ok(B(false));
    }
    if c.equal(
        c.get(me.clone(), "tip")?,
        c.get(c.class("Item"), "L_SPELL")?,
    ) {
        if c.truth(c.bin(
            ">=",
            c.get(value_2.clone(), "massM")?,
            c.get(c.get(c.get(c.class("World"), "w")?, "pers")?, "maxmM")?,
        )) {
            c.call(
                c.get(c.get(c.class("World"), "w")?, "gui")?,
                "infoText",
                vec![s("fullMagic")],
            )?;
        }
        return Ok(B(true));
    }
    if c.equal(
        c.get(me.clone(), "tip")?,
        c.get(c.class("Item"), "L_ARMOR")?,
    ) {
        return Ok(B(true));
    }
    if c.equal(c.get(me.clone(), "mass")?, N(0.0)) {
        return Ok(B(true));
    }
    if get_bool(c, &c.get(c.class("World"), "w")?, "hardInv")? {
        if c.truth(c.bin(
            ">",
            c.bin(
                "+",
                c.get(
                    c.get(value_2.clone(), "mass")?,
                    &c.text(c.get(me.clone(), "invCat")?),
                )?,
                N(get_num(c, &me, "mass")? * get_num(c, &me, "kol")?),
            ),
            c.get(
                c.get(c.get(c.class("World"), "w")?, "pers")?,
                &c.text(c.bin("+", s("maxm"), c.get(me.clone(), "invCat")?)),
            )?,
        )) {
            return Ok(B(false));
        }
    }
    if (get_bool(c, &c.get(c.class("World"), "w")?, "vsAmmoAll")?
        && c.equal(c.get(me.clone(), "tip")?, c.get(c.class("Item"), "L_AMMO")?))
    {
        return Ok(B(true));
    }
    if ((get_bool(c, &c.get(c.class("World"), "w")?, "vsAmmoTek")? && get_bool(c, &me, "xml")?)
        && c.equal(c.get(me.clone(), "tip")?, c.get(c.class("Item"), "L_AMMO")?))
    {
        for item in c.items(c.get(value_2.clone(), "weapons")?, true)? {
            value_3 = c.coerce(item, "*");
            if ((((get_num(c, &value_3, "tip")? <= 3.0)
                && (c.equal(c.get(value_3.clone(), "respect")?, N(0.0))
                    || c.equal(c.get(value_3.clone(), "respect")?, N(2.0))))
                && !c.equal(c.get(value_3.clone(), "ammoBase")?, s("")))
                && (c.equal(
                    c.get(value_3.clone(), "ammoBase")?,
                    c.get(c.get(me.clone(), "xml")?, "@id")?,
                ) || c.equal(
                    c.get(value_3.clone(), "ammoBase")?,
                    c.get(c.get(me.clone(), "xml")?, "@base")?,
                )))
            {
                return Ok(B(true));
            }
        }
    }
    if (get_bool(c, &c.get(c.class("World"), "w")?, "vsExplAll")?
        && c.equal(c.get(me.clone(), "tip")?, c.get(c.class("Item"), "L_EXPL")?))
    {
        return Ok(B(true));
    }
    if (get_bool(c, &c.get(c.class("World"), "w")?, "vsMedAll")?
        && (c.equal(c.get(me.clone(), "tip")?, c.get(c.class("Item"), "L_MED")?)
            || c.equal(c.get(me.clone(), "tip")?, c.get(c.class("Item"), "L_POT")?)))
    {
        return Ok(B(true));
    }
    if (get_bool(c, &c.get(c.class("World"), "w")?, "vsHimAll")?
        && c.equal(c.get(me.clone(), "tip")?, c.get(c.class("Item"), "L_HIM")?))
    {
        return Ok(B(true));
    }
    if (get_bool(c, &c.get(c.class("World"), "w")?, "vsEqipAll")?
        && c.equal(c.get(me.clone(), "tip")?, s("equip")))
    {
        return Ok(B(true));
    }
    if (get_bool(c, &c.get(c.class("World"), "w")?, "vsStuffAll")?
        && c.equal(c.get(me.clone(), "invCat")?, N(3.0)))
    {
        return Ok(B(true));
    }
    if (get_bool(c, &c.get(c.class("World"), "w")?, "vsVal")?
        && c.equal(c.get(me.clone(), "tip")?, s("valuables")))
    {
        return Ok(B(true));
    }
    if (get_bool(c, &c.get(c.class("World"), "w")?, "vsBook")?
        && (c.equal(c.get(me.clone(), "tip")?, s("book"))
            || c.equal(c.get(me.clone(), "tip")?, s("sphera"))))
    {
        return Ok(B(true));
    }
    if (get_bool(c, &c.get(c.class("World"), "w")?, "vsFood")?
        && (c.equal(c.get(me.clone(), "tip")?, s("food"))
            || c.equal(c.get(me.clone(), "tip")?, s("eda"))))
    {
        return Ok(B(true));
    }
    if (get_bool(c, &c.get(c.class("World"), "w")?, "vsComp")?
        && ((((c.equal(c.get(me.clone(), "tip")?, s("stuff"))
            || c.equal(c.get(me.clone(), "tip")?, s("compa")))
            || c.equal(c.get(me.clone(), "tip")?, s("compw")))
            || c.equal(c.get(me.clone(), "tip")?, s("compe")))
            || c.equal(c.get(me.clone(), "tip")?, s("compm"))))
    {
        return Ok(B(true));
    }
    if (get_bool(c, &c.get(c.class("World"), "w")?, "vsIngr")?
        && c.equal(c.get(me.clone(), "tip")?, s("compp")))
    {
        return Ok(B(true));
    }
    Ok(B(false))
}
