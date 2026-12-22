use super::*;

// @as3 ported fe.inter.GUI.setItems | Rust implementation with shared game objects.
pub(super) fn gui_set_items(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(
        c.num(args.first().cloned().unwrap_or(N(0.0))),
    )));
    let mut local_ci = c.coerce(Null, "String");
    let local_turn = N(f64::from(to_i32(c.num(arg_1.clone()))));
    let mut _local_err = U;
    if (c.num(local_turn.clone()) < 0.0) {
        c.set(
            c.get(me.clone(), "vitem")?,
            "visible",
            c.set(c.get(me.clone(), "item")?, "visible", B(false))?,
        )?;
        c.call(c.get(me.clone(), "vitem")?, "gotoAndStop", vec![N(1.0)])?;
        c.set(c.get(me.clone(), "item")?, "text", s(""))?;
        return Ok(U);
    }
    if (get_num(c, &c.get(c.get(c.class("World"), "w")?, "invent")?, "cItem")? < 0.0) {
        c.set(
            c.get(me.clone(), "vitem")?,
            "visible",
            c.set(c.get(me.clone(), "item")?, "visible", B(false))?,
        )?;
        c.call(c.get(me.clone(), "vitem")?, "gotoAndStop", vec![N(1.0)])?;
        c.set(c.get(me.clone(), "item")?, "text", s(""))?;
    } else {
        c.set(me.clone(), "t_item", N(200.0))?;
        local_ci = c.coerce(
            c.get(
                c.get(c.get(c.get(c.class("World"), "w")?, "invent")?, "itemsId")?,
                &c.text(c.get(c.get(c.get(c.class("World"), "w")?, "invent")?, "cItem")?),
            )?,
            "String",
        );
        c.set(
            c.get(me.clone(), "vitem")?,
            "visible",
            c.set(
                c.get(me.clone(), "item")?,
                "visible",
                c.get(me.clone(), "active")?,
            )?,
        )?;
        match (|| -> Result<()> {
            c.call(
                c.get(me.clone(), "vitem")?,
                "gotoAndStop",
                vec![local_ci.clone()],
            )?;
            Ok(())
        })() {
            Ok(()) => {}
            Err(Flow::Error(message)) => {
                _local_err = S(message);
                c.call(c.get(me.clone(), "vitem")?, "gotoAndStop", vec![N(1.0)])?;
            }
            Err(other) => return Err(other),
        }
        c.set(
            c.get(me.clone(), "item")?,
            "text",
            c.bin(
                "+",
                c.bin(
                    "+",
                    c.bin(
                        "+",
                        c.call(c.class("Res"), "txt", vec![s("i"), local_ci.clone()])?,
                        s(" ("),
                    ),
                    c.get(
                        c.get(
                            c.get(c.get(c.get(c.class("World"), "w")?, "invent")?, "items")?,
                            &c.text(local_ci.clone()),
                        )?,
                        "kol",
                    )?,
                ),
                s(")"),
            ),
        )?;
    }
    c.call(me.clone(), "setOtstup", vec![])?;
    Ok(U)
}

// @as3 ported fe.inter.GUI.setTopText | Rust implementation with shared game objects.
pub(super) fn gui_set_top_text(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(args.first().cloned().unwrap_or(s("")), "String");
    let mut value_2 = c.coerce(Null, "String");
    let mut value_3 = Null;
    if !c.equal(arg_1.clone(), s("")) {
        c.set(
            c.get(c.get(me.clone(), "vis")?, "toptext")?,
            "visible",
            B(true),
        )?;
        value_2 = c.coerce(
            c.call(
                c.class("Res"),
                "txt",
                vec![s("g"), arg_1.clone(), N(0.0), B(true)],
            )?,
            "String",
        );
        value_3 = s("@");
        c.set(
            c.get(c.get(c.get(me.clone(), "vis")?, "toptext")?, "txt")?,
            "htmlText",
            c.call(
                value_2.clone(),
                "replaceAll",
                vec![value_3.clone(), s("\n")],
            )?,
        )?;
    } else {
        c.set(
            c.get(c.get(me.clone(), "vis")?, "toptext")?,
            "visible",
            B(false),
        )?;
    }
    Ok(U)
}

// @as3 ported fe.inter.GUI.infoText | Rust implementation with shared game objects.
pub(super) fn gui_info_text(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "String");
    let arg_2 = args.get(1).cloned().unwrap_or(N(0.0));
    let arg_3 = args.get(2).cloned().unwrap_or(Null);
    let arg_4 = B(c.truth(args.get(3).cloned().unwrap_or(B(true))));
    let mut value_5 = c.coerce(
        c.call(c.class("Res"), "txt", vec![s("f"), arg_1.clone()])?,
        "String",
    );
    value_5 = c.coerce(
        c.call(
            value_5.clone(),
            "replace",
            vec![
                s("@1"),
                c.bin("+", c.bin("+", s("<b>"), arg_2.clone()), s("</b>")),
            ],
        )?,
        "String",
    );
    if !is_nullish(&arg_3) {
        value_5 = c.coerce(
            c.call(value_5.clone(), "replace", vec![s("@2"), arg_3.clone()])?,
            "String",
        );
    }
    if !c.equal(value_5.clone(), c.get(me.clone(), "prevInfoText")?) {
        c.set(me.clone(), "bulbText", value_5.clone())?;
        {
            let receiver = c.get(me.clone(), "info")?;
            let field = "htmlText";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin(
                    "+",
                    old,
                    c.bin("+", c.get(me.clone(), "bulbText")?, s("<br>")),
                ),
            )?;
        }
        if c.truth(arg_4.clone()) {
            {
                let receiver = c.get(c.class("World"), "w")?;
                let field = "log";
                let old = c.get(receiver.clone(), field)?;
                c.set(
                    receiver,
                    field,
                    c.bin(
                        "+",
                        old,
                        c.bin("+", c.get(me.clone(), "bulbText")?, s("<br>")),
                    ),
                )?;
            }
        }
        {
            let receiver = me.clone();
            let field = "kolStr";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("+", old, N(1.0)))?;
        }
        c.set(me.clone(), "t_info", N(150.0))?;
        if (get_num(c, &me, "kolStr")? > 6.0) {
            c.call(me.clone(), "remStr", vec![])?;
        }
    }
    c.set(me.clone(), "prevInfoText", value_5.clone())?;
    Ok(U)
}

// @as3 ported fe.inter.GUI.infoEffText | Rust implementation with shared game objects.
pub(super) fn gui_info_eff_text(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "String");
    let value_2 = c.coerce(
        c.call(c.class("Res"), "txt", vec![s("e"), arg_1.clone(), N(2.0)])?,
        "String",
    );
    if (is_nullish(&value_2) || c.equal(value_2.clone(), s(""))) {
        return Ok(U);
    }
    {
        let receiver = c.get(me.clone(), "info")?;
        let field = "htmlText";
        let old = c.get(receiver.clone(), field)?;
        c.set(
            receiver,
            field,
            c.bin("+", old, c.bin("+", value_2.clone(), s("<br>"))),
        )?;
    }
    {
        let receiver = me.clone();
        let field = "kolStr";
        let old = c.get(receiver.clone(), field)?;
        c.set(receiver, field, c.bin("+", old, N(1.0)))?;
    }
    c.set(me.clone(), "t_info", N(150.0))?;
    if (get_num(c, &me, "kolStr")? > 6.0) {
        c.call(me.clone(), "remStr", vec![])?;
    }
    Ok(U)
}

// @as3 ported fe.inter.PipBuck.setPage | Rust implementation with shared game objects.
pub(super) fn pip_buck_set_page(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(
        c.num(args.first().cloned().unwrap_or(N(0.0))),
    )));
    let mut value_2 = U;
    if !(get_bool(c, &me, "light")?) {
        c.set(
            me.clone(),
            "gg",
            c.get(c.get(c.class("World"), "w")?, "gg")?,
        )?;
        c.set(
            me.clone(),
            "inv",
            c.get(c.get(c.class("World"), "w")?, "invent")?,
        )?;
        c.set(
            me.clone(),
            "money",
            c.get(c.get(c.get(me.clone(), "inv")?, "money")?, "kol")?,
        )?;
        if get_bool(c, &me, "vendor")? {
            c.set(
                c.get(me.clone(), "vendor")?,
                "multPrice",
                c.get(c.get(c.get(c.class("World"), "w")?, "pers")?, "barterMult")?,
            )?;
        }
    }
    for item in c.items(c.get(me.clone(), "pages")?, false)? {
        value_2 = c.coerce(item, "*");
        if c.truth(c.cast(
            c.get(c.get(me.clone(), "pages")?, &c.text(value_2.clone()))?,
            "PipPage",
            true,
        )) {
            c.set(
                c.get(
                    c.get(c.get(me.clone(), "pages")?, &c.text(value_2.clone()))?,
                    "vis",
                )?,
                "visible",
                B(false),
            )?;
        }
    }
    c.set(
        me.clone(),
        "currentPage",
        c.get(
            c.get(me.clone(), "pages")?,
            &c.text(c.get(me.clone(), "page")?),
        )?,
    )?;
    if c.truth(c.cast(c.get(me.clone(), "currentPage")?, "PipPage", true)) {
        if (c.num(arg_1.clone()) > 0.0) {
            c.set(c.get(me.clone(), "currentPage")?, "page2", arg_1.clone())?;
        }
        c.call(c.get(me.clone(), "currentPage")?, "setStatus", vec![])?;
    }
    if !(get_bool(c, &me, "light")?) {
        c.call(me.clone(), "setRPanel", vec![])?;
    }
    c.set(c.get(me.clone(), "vishelp")?, "visible", B(false))?;
    Ok(U)
}

// @as3 ported fe.inter.PipPage.page2Click | Rust implementation with shared game objects.
pub(super) fn pip_page_page2_click(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    if get_bool(c, &c.get(c.get(c.class("World"), "w")?, "ctr")?, "setkeyOn")? {
        return Ok(U);
    }
    c.set(
        me.clone(),
        "page2",
        N(f64::from(to_i32(get_num(
            c,
            &c.get(c.get(arg_1.clone(), "currentTarget")?, "id")?,
            "text",
        )?))),
    )?;
    c.call(me.clone(), "setStatus", vec![])?;
    c.call(c.get(me.clone(), "pip")?, "snd", vec![N(2.0)])?;
    Ok(U)
}

// @as3 ported fe.inter.PipPage.setTopText | Rust implementation with shared game objects.
pub(super) fn pip_page_set_top_text(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(args.first().cloned().unwrap_or(s("")), "String");
    let mut value_2 = c.coerce(Null, "String");
    let mut value_3 = Null;
    if c.equal(arg_1.clone(), s("")) {
        c.set(
            c.get(c.get(c.get(me.clone(), "pip")?, "vis")?, "toptext")?,
            "visible",
            B(false),
        )?;
    } else {
        c.set(
            c.get(c.get(c.get(me.clone(), "pip")?, "vis")?, "toptext")?,
            "visible",
            B(true),
        )?;
        value_2 = c.coerce(
            c.call(
                c.class("Res"),
                "txt",
                vec![s("p"), arg_1.clone(), N(0.0), B(true)],
            )?,
            "String",
        );
        value_3 = s("@");
        c.set(
            c.get(
                c.get(c.get(c.get(me.clone(), "pip")?, "vis")?, "toptext")?,
                "txt",
            )?,
            "htmlText",
            c.call(
                value_2.clone(),
                "replaceAll",
                vec![value_3.clone(), s("\n")],
            )?,
        )?;
    }
    Ok(U)
}

// @as3 ported fe.inter.PipPage.selCatEvent | Rust implementation with shared game objects.
pub(super) fn pip_page_sel_cat_event(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let value_2 = N(f64::from(to_i32(c.num(N(f64::from(to_i32(c.num(
        c.call(
            c.get(c.get(arg_1.clone(), "currentTarget")?, "name")?,
            "substr",
            vec![N(3.0)],
        )?,
    ))))))));
    c.set(
        c.get(me.clone(), "cat")?,
        &c.text(c.get(me.clone(), "page2")?),
        value_2.clone(),
    )?;
    c.call(me.clone(), "setStatus", vec![])?;
    Ok(U)
}

// @as3 ported fe.inter.PipPageOpt.setStatus | Rust implementation with shared game objects.
pub(super) fn pip_page_opt_set_status(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = B(c.truth(args.first().cloned().unwrap_or(B(true))));
    if get_bool(c, &c.get(me.clone(), "pip")?, "light")? {
        c.set(
            c.get(c.get(me.clone(), "vis")?, "but5")?,
            "visible",
            c.set(
                c.get(c.get(me.clone(), "vis")?, "but1")?,
                "visible",
                c.set(
                    c.get(c.get(me.clone(), "vis")?, "but2")?,
                    "visible",
                    B(false),
                )?,
            )?,
        )?;
        if (c.equal(c.get(me.clone(), "page2")?, N(1.0))
            || c.equal(c.get(me.clone(), "page2")?, N(2.0)))
        {
            c.set(me.clone(), "page2", N(3.0))?;
        }
    } else {
        c.set(
            c.get(c.get(me.clone(), "vis")?, "but5")?,
            "visible",
            c.set(
                c.get(c.get(me.clone(), "vis")?, "but1")?,
                "visible",
                c.set(
                    c.get(c.get(me.clone(), "vis")?, "but2")?,
                    "visible",
                    B(true),
                )?,
            )?,
        )?;
    }
    c.call_super(me.clone(), "PipPageOpt", "setStatus", vec![arg_1.clone()])?;
    Ok(U)
}

// @as3 ported fe.inter.PipPageStat.gotoDef | Rust implementation with shared game objects.
pub(super) fn pip_page_stat_goto_def(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if c.equal(c.get(me.clone(), "page2")?, N(6.0)) {
        c.set(me.clone(), "page2", N(3.0))?;
        c.call(me.clone(), "setStatus", vec![])?;
        c.call(c.get(me.clone(), "pip")?, "snd", vec![N(2.0)])?;
    }
    Ok(U)
}
