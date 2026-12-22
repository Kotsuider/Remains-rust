use super::*;

// @as3 ported fe.inter.GUI.showPortCel | Rust implementation with shared game objects.
pub(super) fn gui_show_port_cel(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_1 = U;
    let mut value_2 = U;
    c.set(
        c.get(c.get(me.clone(), "vis")?, "portCel")?,
        "visible",
        B(true),
    )?;
    value_1 = N(c.num(c.call(
        c.class("Math"),
        "round",
        vec![N(get_num(c, &c.get(c.class("World"), "w")?, "celX")?
            / get_num(c, &c.class("World"), "tileX")?)],
    )?) * get_num(c, &c.class("World"), "tileX")?);
    value_2 = N(c.num(c.call(
        c.class("Math"),
        "round",
        vec![N(get_num(c, &c.get(c.class("World"), "w")?, "celY")?
            / get_num(c, &c.class("World"), "tileY")?)],
    )?) * get_num(c, &c.class("World"), "tileY")?);
    c.call(
        c.get(c.get(c.class("World"), "w")?, "cam")?,
        "setKoord",
        vec![
            c.get(c.get(me.clone(), "vis")?, "portCel")?,
            value_1.clone(),
            value_2.clone(),
        ],
    )?;
    if c.truth(c.call(c.get(me.clone(), "gg")?, "checkPort", vec![])?) {
        if c.truth(c.bin(
            "<",
            c.get(c.get(me.clone(), "gg")?, "t_port")?,
            c.get(c.get(c.get(me.clone(), "gg")?, "pers")?, "portTime")?,
        )) {
            c.call(
                c.get(c.get(me.clone(), "vis")?, "portCel")?,
                "gotoAndStop",
                vec![N(1.0)],
            )?;
        } else {
            c.call(
                c.get(c.get(me.clone(), "vis")?, "portCel")?,
                "gotoAndStop",
                vec![N(2.0)],
            )?;
        }
    } else {
        c.call(
            c.get(c.get(me.clone(), "vis")?, "portCel")?,
            "gotoAndStop",
            vec![N(3.0)],
        )?;
    }
    Ok(U)
}

// @as3 ported fe.inter.GUI.messText | Rust implementation with shared game objects.
pub(super) fn gui_mess_text(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "String");
    let arg_2 = c.coerce(args.get(1).cloned().unwrap_or(s("")), "String");
    let arg_3 = B(c.truth(args.get(2).cloned().unwrap_or(B(false))));
    let arg_4 = B(c.truth(args.get(3).cloned().unwrap_or(B(false))));
    let arg_5 = args.get(4).cloned().unwrap_or(N(150.0));
    let mut value_6 = U;
    c.set(me.clone(), "t_mess", arg_5.clone())?;
    value_6 = s("");
    if (!c.equal(arg_1.clone(), s(""))
        && !c.equal(
            c.bin("+", c.bin("+", arg_1.clone(), s("_")), arg_2.clone()),
            c.get(me.clone(), "id_mess")?,
        ))
    {
        if !c.equal(arg_1.clone(), s("")) {
            value_6 = c.coerce(
                c.call(c.class("Res"), "messText", vec![arg_1.clone()])?,
                "String",
            );
        }
        c.set(
            me.clone(),
            "id_mess",
            c.bin("+", c.bin("+", arg_1.clone(), s("_")), arg_2.clone()),
        )?;
    }
    if !c.equal(arg_2.clone(), s("")) {
        value_6 = c.coerce(
            c.bin("+", value_6.clone(), c.bin("+", s(" "), arg_2.clone())),
            "String",
        );
    }
    if !c.equal(value_6.clone(), s("")) {
        if c.truth(arg_4.clone()) {
            {
                let receiver = c.get(c.get(me.clone(), "mess")?, "mess")?;
                let field = "htmlText";
                let old = c.get(receiver.clone(), field)?;
                c.set(
                    receiver,
                    field,
                    c.bin("+", old, c.bin("+", s("<br>"), value_6.clone())),
                )?;
            }
        } else {
            c.set(
                c.get(c.get(me.clone(), "mess")?, "mess")?,
                "htmlText",
                value_6.clone(),
            )?;
        }
        if c.truth(arg_3.clone()) {
            c.set(
                c.get(me.clone(), "mess")?,
                "y",
                N((get_num(c, &me, "screenY")? - 50.0)
                    - get_num(c, &c.get(me.clone(), "mess")?, "height")?),
            )?;
        } else {
            c.set(c.get(me.clone(), "mess")?, "y", N(50.0))?;
        }
    }
    Ok(U)
}

// @as3 ported fe.inter.PipBuck.setRPanel | Rust implementation with shared game objects.
pub(super) fn pip_buck_set_r_panel(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_1 = U;
    let mut value_2 = U;
    if (get_bool(c, &me, "light")? || !(get_bool(c, &me, "active")?)) {
        return Ok(U);
    }
    value_1 = c.get(c.get(c.class("World"), "w")?, "gg")?;
    value_2 = c.get(c.get(c.class("World"), "w")?, "pers")?;
    c.call(
        me.clone(),
        "ritem1",
        vec![
            N(0.0),
            c.get(value_1.clone(), "hp")?,
            c.get(value_1.clone(), "maxhp")?,
        ],
    )?;
    c.call(
        me.clone(),
        "ritem1",
        vec![
            N(1.0),
            c.get(value_2.clone(), "headHP")?,
            c.get(value_2.clone(), "inMaxHP")?,
            B(!(get_bool(
                c,
                &c.get(c.get(c.get(c.class("World"), "w")?, "game")?, "triggers")?,
                &c.text(s("nomed")),
            )?)),
        ],
    )?;
    c.call(
        me.clone(),
        "ritem1",
        vec![
            N(2.0),
            c.get(value_2.clone(), "torsHP")?,
            c.get(value_2.clone(), "inMaxHP")?,
            B(!(get_bool(
                c,
                &c.get(c.get(c.get(c.class("World"), "w")?, "game")?, "triggers")?,
                &c.text(s("nomed")),
            )?)),
        ],
    )?;
    c.call(
        me.clone(),
        "ritem1",
        vec![
            N(3.0),
            c.get(value_2.clone(), "legsHP")?,
            c.get(value_2.clone(), "inMaxHP")?,
            B(!(get_bool(
                c,
                &c.get(c.get(c.get(c.class("World"), "w")?, "game")?, "triggers")?,
                &c.text(s("nomed")),
            )?)),
        ],
    )?;
    c.call(
        me.clone(),
        "ritem1",
        vec![
            N(4.0),
            c.get(value_2.clone(), "bloodHP")?,
            c.get(value_2.clone(), "inMaxHP")?,
            B(!(get_bool(
                c,
                &c.get(c.get(c.get(c.class("World"), "w")?, "game")?, "triggers")?,
                &c.text(s("nomed")),
            )?)),
        ],
    )?;
    c.call(
        me.clone(),
        "ritem1",
        vec![
            N(5.0),
            c.get(value_2.clone(), "manaHP")?,
            c.get(value_2.clone(), "inMaxMana")?,
            B(!(get_bool(
                c,
                &c.get(c.get(c.get(c.class("World"), "w")?, "game")?, "triggers")?,
                &c.text(s("nomed")),
            )?)),
        ],
    )?;
    if get_bool(c, &value_1, "pet")? {
        c.call(
            me.clone(),
            "ritem1",
            vec![
                N(6.0),
                c.get(c.get(value_1.clone(), "pet")?, "hp")?,
                c.get(c.get(value_1.clone(), "pet")?, "maxhp")?,
            ],
        )?;
    } else {
        c.call(me.clone(), "ritem1", vec![N(6.0), N(0.0), N(0.0), B(false)])?;
    }
    if (get_bool(c, &value_1, "currentWeapon")?
        && (get_num(c, &c.get(value_1.clone(), "currentWeapon")?, "tip")? <= 3.0))
    {
        c.call(
            me.clone(),
            "ritem2",
            vec![
                N(7.0),
                c.get(c.get(value_1.clone(), "currentWeapon")?, "hp")?,
                c.get(c.get(value_1.clone(), "currentWeapon")?, "maxhp")?,
            ],
        )?;
    } else {
        c.call(me.clone(), "ritem1", vec![N(7.0), N(0.0), N(0.0), B(false)])?;
    }
    if get_bool(c, &value_1, "currentArmor")? {
        c.call(
            me.clone(),
            "ritem2",
            vec![
                N(8.0),
                c.get(c.get(value_1.clone(), "currentArmor")?, "hp")?,
                c.get(c.get(value_1.clone(), "currentArmor")?, "maxhp")?,
            ],
        )?;
    } else {
        c.call(me.clone(), "ritem1", vec![N(8.0), N(0.0), N(0.0), B(false)])?;
    }
    c.set(
        c.get(c.get(c.get(me.clone(), "ritems")?, &c.text(N(9.0)))?, "txt")?,
        "htmlText",
        c.bin(
            "+",
            c.bin(
                "+",
                s("<span class = 'yel'>"),
                c.get(c.get(c.get(value_1.clone(), "invent")?, "money")?, "kol")?,
            ),
            s("</span>"),
        ),
    )?;
    c.call(
        me.clone(),
        "ritem3",
        vec![
            N(10.0),
            c.get(c.get(me.clone(), "inv")?, "massW")?,
            c.get(value_2.clone(), "maxmW")?,
            c.get(c.get(c.class("World"), "w")?, "hardInv")?,
        ],
    )?;
    c.call(
        me.clone(),
        "ritem3",
        vec![
            N(11.0),
            c.get(c.get(me.clone(), "inv")?, "massM")?,
            c.get(value_2.clone(), "maxmM")?,
            c.get(c.get(c.class("World"), "w")?, "hardInv")?,
        ],
    )?;
    c.call(
        me.clone(),
        "ritem3",
        vec![
            N(12.0),
            c.get(c.get(c.get(me.clone(), "inv")?, "mass")?, &c.text(N(1.0)))?,
            c.get(value_2.clone(), "maxm1")?,
            c.get(c.get(c.class("World"), "w")?, "hardInv")?,
        ],
    )?;
    c.call(
        me.clone(),
        "ritem3",
        vec![
            N(13.0),
            c.get(c.get(c.get(me.clone(), "inv")?, "mass")?, &c.text(N(2.0)))?,
            c.get(value_2.clone(), "maxm2")?,
            c.get(c.get(c.class("World"), "w")?, "hardInv")?,
        ],
    )?;
    c.call(
        me.clone(),
        "ritem3",
        vec![
            N(14.0),
            c.get(c.get(c.get(me.clone(), "inv")?, "mass")?, &c.text(N(3.0)))?,
            c.get(value_2.clone(), "maxm3")?,
            c.get(c.get(c.class("World"), "w")?, "hardInv")?,
        ],
    )?;
    Ok(U)
}

// @as3 ported fe.inter.PipPage.setStatus | Rust implementation with shared game objects.
pub(super) fn pip_page_set_status(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = B(c.truth(args.first().cloned().unwrap_or(B(true))));
    let mut value_2 = U;
    c.set(c.get(me.clone(), "pip")?, "reqKey", B(false))?;
    c.set(c.get(c.get(me.clone(), "statHead")?, "id")?, "text", s(""))?;
    c.set(c.get(me.clone(), "vis")?, "visible", B(true))?;
    c.set(c.get(c.get(me.clone(), "vis")?, "info")?, "text", s(""))?;
    c.set(c.get(c.get(me.clone(), "vis")?, "nazv")?, "text", s(""))?;
    c.set(c.get(c.get(me.clone(), "vis")?, "bottext")?, "text", s(""))?;
    c.set(
        c.get(c.get(me.clone(), "vis")?, "emptytext")?,
        "text",
        s(""),
    )?;
    c.set(me.clone(), "arr", c.array(vec![]))?;
    if c.truth(arg_1.clone()) {
        c.set(me.clone(), "scrl", N(0.0))?;
    }
    if get_bool(c, &c.get(me.clone(), "vis")?, "scText")? {
        c.set(
            c.get(c.get(me.clone(), "vis")?, "scText")?,
            "visible",
            B(false),
        )?;
    }
    c.set(me.clone(), "gg", c.get(c.get(me.clone(), "pip")?, "gg")?)?;
    c.set(me.clone(), "inv", c.get(c.get(me.clone(), "pip")?, "inv")?)?;
    c.set(
        c.get(c.get(c.get(me.clone(), "pip")?, "vis")?, "toptext")?,
        "visible",
        B(false),
    )?;
    c.set(
        c.get(c.get(c.get(me.clone(), "pip")?, "vis")?, "butHelp")?,
        "visible",
        c.set(
            c.get(c.get(c.get(me.clone(), "pip")?, "vis")?, "butMass")?,
            "visible",
            B(false),
        )?,
    )?;
    c.set(
        c.get(c.get(me.clone(), "pip")?, "vishelp")?,
        "visible",
        B(false),
    )?;
    c.call(me.clone(), "setSubPages", vec![])?;
    c.call(
        me.clone(),
        "setStatItems",
        vec![if c.truth(arg_1.clone()) {
            N(0.0)
        } else {
            N(-c.num(N(1.0)))
        }],
    )?;
    value_2 = c.get(c.get(me.clone(), "vis")?, "scBar")?;
    if c.truth(c.bin(
        ">",
        c.get(c.get(me.clone(), "arr")?, "length")?,
        c.get(me.clone(), "maxrows")?,
    )) {
        c.set(value_2.clone(), "visible", B(true))?;
        c.set(value_2.clone(), "minScrollPosition", N(0.0))?;
        c.set(
            value_2.clone(),
            "maxScrollPosition",
            N(get_num(c, &c.get(me.clone(), "arr")?, "length")? - get_num(c, &me, "maxrows")?),
        )?;
        c.set(
            value_2.clone(),
            "scrollPosition",
            c.get(me.clone(), "scrl")?,
        )?;
    } else {
        c.set(value_2.clone(), "visible", B(false))?;
    }
    c.call(me.clone(), "setSigns", vec![])?;
    c.call(me.clone(), "setButtons", vec![])?;
    Ok(U)
}

// @as3 ported fe.inter.PipPage.statScroll | Rust implementation with shared game objects.
pub(super) fn pip_page_stat_scroll(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    c.call(
        me.clone(),
        "setStatItems",
        vec![c.get(arg_1.clone(), "position")?],
    )?;
    Ok(U)
}

// @as3 ported fe.inter.PipPageOpt.unshowSetKey | Rust implementation with shared game objects.
pub(super) fn pip_page_opt_unshow_set_key(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_2 = U;
    let value_1 = c.get(
        c.get(c.get(c.class("World"), "w")?, "ctr")?,
        "setkeyRequest",
    )?;
    c.set(
        c.get(c.get(me.clone(), "pip")?, "vissetkey")?,
        "visible",
        B(false),
    )?;
    if !c.equal(value_1.clone(), N(-c.num(N(1.0)))) {
        for item in c.items(c.get(me.clone(), "arr")?, false)? {
            value_2 = c.coerce(item, "*");
            if !is_nullish(&value_1) {
                if c.equal(
                    c.get(
                        c.get(c.get(me.clone(), "arr")?, &c.text(value_2.clone()))?,
                        "a1",
                    )?,
                    value_1.clone(),
                ) {
                    c.set(
                        c.get(c.get(me.clone(), "arr")?, &c.text(value_2.clone()))?,
                        "a1",
                        Null,
                    )?;
                }
                if c.equal(
                    c.get(
                        c.get(c.get(me.clone(), "arr")?, &c.text(value_2.clone()))?,
                        "a2",
                    )?,
                    value_1.clone(),
                ) {
                    c.set(
                        c.get(c.get(me.clone(), "arr")?, &c.text(value_2.clone()))?,
                        "a2",
                        Null,
                    )?;
                }
            }
            if c.equal(
                c.get(
                    c.get(c.get(me.clone(), "arr")?, &c.text(value_2.clone()))?,
                    "id",
                )?,
                c.get(me.clone(), "setkeyAction")?,
            ) {
                if c.equal(c.get(me.clone(), "setkeyCell")?, N(1.0)) {
                    c.set(
                        c.get(c.get(me.clone(), "arr")?, &c.text(value_2.clone()))?,
                        "a1",
                        value_1.clone(),
                    )?;
                }
                if c.equal(c.get(me.clone(), "setkeyCell")?, N(2.0)) {
                    c.set(
                        c.get(c.get(me.clone(), "arr")?, &c.text(value_2.clone()))?,
                        "a2",
                        value_1.clone(),
                    )?;
                }
            }
        }
        c.call(me.clone(), "setStatItems", vec![])?;
        c.set(
            c.get(c.get(me.clone(), "vis")?, "butOk")?,
            "visible",
            B(true),
        )?;
    }
    Ok(U)
}

// @as3 ported fe.inter.PipPageOpt.optScroll | Rust implementation with shared game objects.
pub(super) fn pip_page_opt_opt_scroll(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let mut value_2 = U;
    c.set(
        c.get(
            c.get(c.get(arg_1.clone(), "currentTarget")?, "parent")?,
            "numb",
        )?,
        "text",
        c.call(
            c.class("Math"),
            "round",
            vec![c.get(arg_1.clone(), "position")?],
        )?,
    )?;
    value_2 = c.get(
        c.get(
            c.get(c.get(arg_1.clone(), "currentTarget")?, "parent")?,
            "id",
        )?,
        "text",
    )?;
    if c.equal(value_2.clone(), s("opt1_1")) {
        c.set(
            c.class("Snd"),
            "globalVol",
            c.call(
                N(get_num(c, &arg_1, "position")? / 100.0),
                "toFixed",
                vec![N(2.0)],
            )?,
        )?;
        c.set(
            c.class("Snd"),
            "onSnd",
            B(get_num(c, &c.class("Snd"), "globalVol")? > 0.0),
        )?;
        c.call(c.class("Snd"), "ps", vec![s("mine_bip"), N(1000.0), N(0.0)])?;
    }
    if c.equal(value_2.clone(), s("opt1_2")) {
        c.set(
            c.class("Snd"),
            "musicVol",
            c.call(
                N(get_num(c, &arg_1, "position")? / 100.0),
                "toFixed",
                vec![N(2.0)],
            )?,
        )?;
        c.set(
            c.class("Snd"),
            "onMusic",
            B(get_num(c, &c.class("Snd"), "musicVol")? > 0.0),
        )?;
        c.call(c.class("Snd"), "updateMusicVol", vec![])?;
    }
    if c.equal(value_2.clone(), s("opt1_3")) {
        c.set(
            c.class("Snd"),
            "stepVol",
            c.call(
                N(get_num(c, &arg_1, "position")? / 100.0),
                "toFixed",
                vec![N(2.0)],
            )?,
        )?;
    }
    c.set(c.get(me.clone(), "pip")?, "isSaveConf", B(true))?;
    Ok(U)
}

// @as3 ported fe.inter.SatsCel.remove | Rust implementation with shared game objects.
pub(super) fn sats_cel_remove(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call(me.clone(), "remVisual", vec![])?;
    Ok(U)
}
