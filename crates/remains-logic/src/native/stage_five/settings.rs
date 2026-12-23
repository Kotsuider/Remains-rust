use super::*;

// @as3 ported fe.inter.PipPageOpt.saveObj | Rust implementation with shared game objects.
pub(super) fn pip_page_opt_save_obj(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let arg_2 = arg(args, 1);
    let value_3 = c.object(&[("id", arg_2.clone())]);
    if (is_nullish(&arg_1) || is_nullish(&c.get(arg_1.clone(), "est")?)) {
        c.set(
            value_3.clone(),
            "nazv",
            c.call(c.class("Res"), "pipText", vec![s("freeslot")])?,
        )?;
        c.set(value_3.clone(), "gg", s(""))?;
        c.set(value_3.clone(), "date", s(""))?;
    } else {
        c.set(
            value_3.clone(),
            "nazv",
            if c.equal(arg_2.clone(), N(0.0)) {
                c.call(c.class("Res"), "pipText", vec![s("autoslot")])?
            } else {
                c.bin(
                    "+",
                    c.bin(
                        "+",
                        c.call(c.class("Res"), "pipText", vec![s("saveslot")])?,
                        s(" "),
                    ),
                    arg_2.clone(),
                )
            },
        )?;
        c.set(
            value_3.clone(),
            "gg",
            if is_nullish(&c.get(c.get(arg_1.clone(), "pers")?, "persName")?) {
                s("-------")
            } else {
                c.get(c.get(arg_1.clone(), "pers")?, "persName")?
            },
        )?;
        c.set(
            value_3.clone(),
            "land",
            c.call(
                c.class("Res"),
                "txt",
                vec![s("m"), c.get(c.get(arg_1.clone(), "game")?, "land")?],
            )?,
        )?;
        c.set(
            value_3.clone(),
            "level",
            if is_nullish(&c.get(c.get(arg_1.clone(), "pers")?, "level")?) {
                s("")
            } else {
                c.get(c.get(arg_1.clone(), "pers")?, "level")?
            },
        )?;
        c.set(
            value_3.clone(),
            "date",
            if is_nullish(&c.get(arg_1.clone(), "date")?) {
                s("-------")
            } else {
                c.call(
                    c.class("Res"),
                    "getDate",
                    vec![c.get(arg_1.clone(), "date")?],
                )?
            },
        )?;
        c.set(
            value_3.clone(),
            "dif",
            c.call(
                c.class("Res"),
                "guiText",
                vec![c.bin("+", s("dif"), c.get(c.get(arg_1.clone(), "game")?, "dif")?)],
            )?,
        )?;
        c.set(value_3.clone(), "app", c.get(arg_1.clone(), "app")?)?;
        c.set(
            value_3.clone(),
            "armor",
            c.get(c.get(arg_1.clone(), "invent")?, "cArmorId")?,
        )?;
        if get_bool(c, &c.get(arg_1.clone(), "pers")?, "dead")? {
            c.set(value_3.clone(), "hard", N(2.0))?;
        } else {
            if get_bool(c, &c.get(arg_1.clone(), "pers")?, "hardcore")? {
                c.set(value_3.clone(), "hard", N(1.0))?;
            }
        }
        if get_bool(c, &arg_1, "hardInv")? {
            c.set(value_3.clone(), "hardInv", N(1.0))?;
        }
        if get_bool(c, &c.get(arg_1.clone(), "pers")?, "rndpump")? {
            c.set(value_3.clone(), "rndpump", N(1.0))?;
        }
        c.set(
            value_3.clone(),
            "time",
            c.call(
                c.class("Res"),
                "gameTime",
                vec![c.get(c.get(arg_1.clone(), "game")?, "t_save")?],
            )?,
        )?;
        c.set(value_3.clone(), "ver", c.get(arg_1.clone(), "ver")?)?;
    }
    Ok(value_3.clone())
}

// @as3 ported fe.inter.PipPageOpt.showSaveInfo | Rust implementation with shared game objects.
pub(super) fn pip_page_opt_show_save_info(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let arg_2 = arg(args, 1);
    c.set(c.get(arg_2.clone(), "info")?, "htmlText", s(""))?;
    if (c.truth(arg_1.clone()) && !c.equal(c.get(arg_1.clone(), "gg")?, s(""))) {
        c.set(
            c.get(arg_2.clone(), "nazv")?,
            "text",
            c.get(arg_1.clone(), "gg")?,
        )?;
        c.call(
            c.get(c.get(c.class("World"), "w")?, "app")?,
            "load",
            vec![c.get(arg_1.clone(), "app")?],
        )?;
        c.call(
            c.get(c.get(c.class("World"), "w")?, "pip")?,
            "setArmor",
            vec![c.get(arg_1.clone(), "armor")?],
        )?;
        c.call(c.get(arg_2.clone(), "pers")?, "gotoAndStop", vec![N(2.0)])?;
        c.call(c.get(arg_2.clone(), "pers")?, "gotoAndStop", vec![N(1.0)])?;
        c.set(
            c.get(
                c.get(c.get(c.get(arg_2.clone(), "pers")?, "head")?, "morda")?,
                "magic",
            )?,
            "visible",
            B(false),
        )?;
        c.set(c.get(arg_2.clone(), "pers")?, "visible", B(true))?;
        c.set(
            c.get(arg_2.clone(), "info")?,
            "y",
            c.bin("+", c.get(c.get(arg_2.clone(), "pers")?, "y")?, N(25.0)),
        )?;
        {
            let receiver = c.get(arg_2.clone(), "info")?;
            let field = "htmlText";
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
                            c.bin(
                                "+",
                                c.call(c.class("Res"), "pipText", vec![s("level")])?,
                                s(": "),
                            ),
                            c.call(
                                c.class("PipPage"),
                                "yel",
                                vec![c.get(arg_1.clone(), "level")?],
                            )?,
                        ),
                        s("\n"),
                    ),
                ),
            )?;
        }
        {
            let receiver = c.get(arg_2.clone(), "info")?;
            let field = "htmlText";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin("+", old, c.bin("+", c.get(arg_1.clone(), "land")?, s("\n"))),
            )?;
        }
        {
            let receiver = c.get(arg_2.clone(), "info")?;
            let field = "htmlText";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("+", old, s("\n")))?;
        }
        {
            let receiver = c.get(arg_2.clone(), "info")?;
            let field = "htmlText";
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
                            c.bin(
                                "+",
                                c.call(c.class("Res"), "pipText", vec![s("diff")])?,
                                s(": "),
                            ),
                            c.call(
                                c.class("PipPage"),
                                "yel",
                                vec![c.get(arg_1.clone(), "dif")?],
                            )?,
                        ),
                        s("\n"),
                    ),
                ),
            )?;
        }
        if c.equal(c.get(arg_1.clone(), "hard")?, N(1.0)) {
            {
                let receiver = c.get(arg_2.clone(), "info")?;
                let field = "htmlText";
                let old = c.get(receiver.clone(), field)?;
                c.set(
                    receiver,
                    field,
                    c.bin(
                        "+",
                        old,
                        c.bin(
                            "+",
                            c.call(c.class("Res"), "guiText", vec![s("opt2")])?,
                            s("\n"),
                        ),
                    ),
                )?;
            }
        }
        if c.equal(c.get(arg_1.clone(), "hard")?, N(2.0)) {
            {
                let receiver = c.get(arg_2.clone(), "info")?;
                let field = "htmlText";
                let old = c.get(receiver.clone(), field)?;
                c.set(
                    receiver,
                    field,
                    c.bin(
                        "+",
                        old,
                        c.bin(
                            "+",
                            c.call(
                                c.class("PipPage"),
                                "red",
                                vec![c.call(c.class("Res"), "pipText", vec![s("dead")])?],
                            )?,
                            s("\n"),
                        ),
                    ),
                )?;
            }
        }
        if c.equal(c.get(arg_1.clone(), "hardInv")?, N(1.0)) {
            {
                let receiver = c.get(arg_2.clone(), "info")?;
                let field = "htmlText";
                let old = c.get(receiver.clone(), field)?;
                c.set(
                    receiver,
                    field,
                    c.bin(
                        "+",
                        old,
                        c.bin(
                            "+",
                            c.call(c.class("Res"), "guiText", vec![s("opt6")])?,
                            s("\n"),
                        ),
                    ),
                )?;
            }
        }
        if c.equal(c.get(arg_1.clone(), "rndpump")?, N(1.0)) {
            {
                let receiver = c.get(arg_2.clone(), "info")?;
                let field = "htmlText";
                let old = c.get(receiver.clone(), field)?;
                c.set(
                    receiver,
                    field,
                    c.bin(
                        "+",
                        old,
                        c.bin(
                            "+",
                            c.call(c.class("Res"), "guiText", vec![s("opt4")])?,
                            s("\n"),
                        ),
                    ),
                )?;
            }
        }
        if get_bool(c, &arg_1, "ver")? {
            {
                let receiver = c.get(arg_2.clone(), "info")?;
                let field = "htmlText";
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
                                c.bin(
                                    "+",
                                    c.call(c.class("Res"), "guiText", vec![s("version")])?,
                                    s(": "),
                                ),
                                c.call(
                                    c.class("PipPage"),
                                    "yel",
                                    vec![c.get(arg_1.clone(), "ver")?],
                                )?,
                            ),
                            s("\n"),
                        ),
                    ),
                )?;
            }
        }
        {
            let receiver = c.get(arg_2.clone(), "info")?;
            let field = "htmlText";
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
                            c.bin(
                                "+",
                                c.call(c.class("Res"), "pipText", vec![s("tgame")])?,
                                s(": "),
                            ),
                            c.call(
                                c.class("PipPage"),
                                "yel",
                                vec![c.get(arg_1.clone(), "time")?],
                            )?,
                        ),
                        s("\n"),
                    ),
                ),
            )?;
        }
        {
            let receiver = c.get(arg_2.clone(), "info")?;
            let field = "htmlText";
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
                            c.bin(
                                "+",
                                c.call(c.class("Res"), "pipText", vec![s("saved")])?,
                                s(": "),
                            ),
                            c.call(
                                c.class("PipPage"),
                                "yel",
                                vec![c.get(arg_1.clone(), "date")?],
                            )?,
                        ),
                        s("\n"),
                    ),
                ),
            )?;
        }
    } else {
        c.set(c.get(arg_2.clone(), "nazv")?, "text", s(""))?;
        c.set(c.get(arg_2.clone(), "pers")?, "visible", B(false))?;
    }
    Ok(U)
}

// @as3 ported fe.inter.PipPageOpt.setStatItem | Rust implementation with shared game objects.
pub(super) fn pip_page_opt_set_stat_item(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let arg_2 = arg(args, 1);
    let mut value_3 = Null;
    let mut value_4 = Null;
    if !is_nullish(&c.get(arg_2.clone(), "id")?) {
        c.set(
            c.get(arg_1.clone(), "id")?,
            "text",
            c.get(arg_2.clone(), "id")?,
        )?;
    } else {
        c.set(c.get(arg_1.clone(), "id")?, "text", s(""))?;
    }
    c.set(c.get(arg_1.clone(), "id")?, "visible", B(false))?;
    c.set(c.get(arg_1.clone(), "scr")?, "visible", B(false))?;
    c.set(c.get(arg_1.clone(), "check")?, "visible", B(false))?;
    c.set(
        c.get(arg_1.clone(), "key1")?,
        "visible",
        c.set(c.get(arg_1.clone(), "key2")?, "visible", B(false))?,
    )?;
    c.set(c.get(arg_1.clone(), "ramka")?, "visible", B(false))?;
    c.set(c.get(arg_1.clone(), "land")?, "text", s(""))?;
    if (c.equal(c.get(me.clone(), "page2")?, N(3.0))
        || c.equal(c.get(me.clone(), "page2")?, N(6.0)))
    {
        c.set(
            c.get(arg_1.clone(), "nazv")?,
            "text",
            c.call(c.class("Res"), "pipText", vec![c.get(arg_2.clone(), "id")?])?,
        )?;
        c.set(c.get(arg_1.clone(), "ggName")?, "text", s(""))?;
        if !is_nullish(&c.get(arg_2.clone(), "numb")?) {
            c.set(
                c.get(arg_1.clone(), "numb")?,
                "text",
                c.get(arg_2.clone(), "numb")?,
            )?;
            value_3 = c.get(arg_1.clone(), "scr")?;
            c.set(value_3.clone(), "visible", B(true))?;
            c.set(value_3.clone(), "minScrollPosition", N(0.0))?;
            c.set(value_3.clone(), "maxScrollPosition", N(100.0))?;
            c.set(
                value_3.clone(),
                "scrollPosition",
                c.get(arg_2.clone(), "numb")?,
            )?;
            if !(c.truth(c.call(
                value_3.clone(),
                "hasEventListener",
                vec![c.get(c.class("ScrollEvent"), "SCROLL")?],
            )?)) {
                c.call(
                    value_3.clone(),
                    "addEventListener",
                    vec![
                        c.get(c.class("ScrollEvent"), "SCROLL")?,
                        c.get(me.clone(), "optScroll")?,
                    ],
                )?;
            }
        } else {
            c.set(c.get(arg_1.clone(), "numb")?, "text", s(""))?;
        }
        if !is_nullish(&c.get(arg_2.clone(), "check")?) {
            c.set(c.get(arg_1.clone(), "check")?, "visible", B(true))?;
            value_4 = c.get(arg_1.clone(), "check")?;
            c.set(value_4.clone(), "selected", c.get(arg_2.clone(), "check")?)?;
            if !(c.truth(c.call(
                value_4.clone(),
                "hasEventListener",
                vec![c.get(c.class("Event"), "CHANGE")?],
            )?)) {
                c.call(
                    value_4.clone(),
                    "addEventListener",
                    vec![
                        c.get(c.class("Event"), "CHANGE")?,
                        c.get(me.clone(), "optCheck")?,
                    ],
                )?;
            }
        }
    }
    if c.equal(c.get(me.clone(), "page2")?, N(4.0)) {
        c.set(
            c.get(arg_1.clone(), "key1")?,
            "visible",
            c.set(c.get(arg_1.clone(), "key2")?, "visible", B(true))?,
        )?;
        c.set(
            c.get(arg_1.clone(), "numb")?,
            "text",
            c.set(c.get(arg_1.clone(), "ggName")?, "text", s(""))?,
        )?;
        c.set(
            c.get(arg_1.clone(), "nazv")?,
            "text",
            c.get(arg_2.clone(), "nazv")?,
        )?;
        c.call(
            me.clone(),
            "setVisKey",
            vec![c.get(arg_2.clone(), "a1")?, c.get(arg_1.clone(), "key1")?],
        )?;
        c.call(
            me.clone(),
            "setVisKey",
            vec![c.get(arg_2.clone(), "a2")?, c.get(arg_1.clone(), "key2")?],
        )?;
    }
    if (c.equal(c.get(me.clone(), "page2")?, N(1.0))
        || c.equal(c.get(me.clone(), "page2")?, N(2.0)))
    {
        c.set(
            c.get(arg_1.clone(), "nazv")?,
            "text",
            c.get(arg_2.clone(), "nazv")?,
        )?;
        c.set(
            c.get(arg_1.clone(), "numb")?,
            "text",
            c.get(arg_2.clone(), "date")?,
        )?;
        c.set(
            c.get(arg_1.clone(), "ggName")?,
            "text",
            c.get(arg_2.clone(), "gg")?,
        )?;
        if get_bool(c, &arg_2, "level")? {
            {
                let receiver = c.get(arg_1.clone(), "ggName")?;
                let field = "text";
                let old = c.get(receiver.clone(), field)?;
                c.set(
                    receiver,
                    field,
                    c.bin(
                        "+",
                        old,
                        if !c.equal(c.get(arg_2.clone(), "level")?, s("")) {
                            c.bin(
                                "+",
                                c.bin("+", s(" ("), c.get(arg_2.clone(), "level")?),
                                s(")"),
                            )
                        } else {
                            s("")
                        },
                    ),
                )?;
            }
        }
        if get_bool(c, &arg_2, "land")? {
            c.set(
                c.get(arg_1.clone(), "land")?,
                "text",
                c.call(
                    c.get(arg_2.clone(), "land")?,
                    "substr",
                    vec![N(0.0), N(18.0)],
                )?,
            )?;
        }
        if c.equal(c.get(arg_2.clone(), "hard")?, N(1.0)) {
            {
                let receiver = c.get(arg_1.clone(), "nazv")?;
                let field = "text";
                let old = c.get(receiver.clone(), field)?;
                c.set(receiver, field, c.bin("+", old, s(" {!}")))?;
            }
        }
        if c.equal(c.get(arg_2.clone(), "hard")?, N(2.0)) {
            {
                let receiver = c.get(arg_1.clone(), "nazv")?;
                let field = "text";
                let old = c.get(receiver.clone(), field)?;
                c.set(receiver, field, c.bin("+", old, s(" [†]")))?;
            }
        }
        if c.equal(c.get(me.clone(), "nSave")?, c.get(arg_2.clone(), "id")?) {
            c.set(c.get(arg_1.clone(), "ramka")?, "visible", B(true))?;
        }
    }
    Ok(U)
}

// @as3 ported fe.inter.PipPageOpt.showSetKey | Rust implementation with shared game objects.
pub(super) fn pip_page_opt_show_set_key(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.set(
        c.get(c.get(me.clone(), "pip")?, "vissetkey")?,
        "visible",
        B(true),
    )?;
    c.set(
        c.get(c.get(c.get(me.clone(), "pip")?, "vissetkey")?, "txt")?,
        "htmlText",
        c.bin(
            "+",
            c.bin(
                "+",
                c.bin(
                    "+",
                    c.bin(
                        "+",
                        c.call(c.class("Res"), "guiText", vec![s("setkeyinfo")])?,
                        s("\n\n<b>"),
                    ),
                    c.call(
                        c.class("Res"),
                        "txt",
                        vec![s("k"), c.get(me.clone(), "setkeyAction")?],
                    )?,
                ),
                s("</b>\n"),
            ),
            c.get(me.clone(), "setkeyCell")?,
        ),
    )?;
    c.call(
        c.get(c.get(c.class("World"), "w")?, "ctr")?,
        "requestKey",
        vec![c.get(me.clone(), "unshowSetKey")?],
    )?;
    Ok(U)
}

// @as3 ported fe.inter.PipPageOpt.completeHandler | Rust implementation with shared game objects.
pub(super) fn pip_page_opt_complete_handler(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_2 = Null;
    match (|| -> Result<()> {
        value_2 = c.call(
            c.get(c.get(me.clone(), "file")?, "data")?,
            "readObject",
            vec![],
        )?;
        if (c.truth(value_2.clone()) && c.equal(c.get(value_2.clone(), "est")?, N(1.0))) {
            c.set(c.get(c.class("World"), "w")?, "comLoad", N(99.0))?;
            c.set(c.get(c.class("World"), "w")?, "loaddata", value_2.clone())?;
            return Err(Flow::Return(c.coerce(U, "void")));
        }
        Ok(())
    })() {
        Ok(()) => {}
        Err(Flow::Error(_)) => {}
        Err(other) => return Err(other),
    }
    c.call(
        c.get(c.get(c.class("World"), "w")?, "gui")?,
        "infoText",
        vec![s("noLoadGame")],
    )?;
    c.global("trace", vec![s("Error load")])?;
    Ok(U)
}
