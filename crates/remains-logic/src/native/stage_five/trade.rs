use super::*;

// @as3 ported fe.inter.PipPageVend.showBottext | Rust implementation with shared game objects.
pub(super) fn pip_page_vend_show_bottext(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if (c.equal(c.get(me.clone(), "page2")?, N(1.0)) && get_bool(c, &me, "vend")?) {
        c.set(
            c.get(c.get(me.clone(), "vis")?, "bottext")?,
            "htmlText",
            c.bin(
                "+",
                c.bin(
                    "+",
                    c.bin(
                        "+",
                        c.call(c.class("Res"), "pipText", vec![s("caps")])?,
                        s(": "),
                    ),
                    c.call(
                        c.class("PipPage"),
                        "yel",
                        vec![c.get(c.get(me.clone(), "pip")?, "money")?],
                    )?,
                ),
                s(" ("),
            ),
        )?;
        if (get_num(c, &c.get(me.clone(), "vend")?, "kolBou")? > 0.0) {
            {
                let receiver = c.get(c.get(me.clone(), "vis")?, "bottext")?;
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
                                s("-"),
                                c.call(
                                    c.class("PipPage"),
                                    "yel",
                                    vec![N(
                                        (get_num(c, &c.get(me.clone(), "vend")?, "kolBou")?).ceil()
                                    )],
                                )?,
                            ),
                            s("; "),
                        ),
                    ),
                )?;
            }
        }
        {
            let receiver = c.get(c.get(me.clone(), "vis")?, "bottext")?;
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
                                c.call(
                                    c.class("PipPage"),
                                    "yel",
                                    vec![N((get_num(c, &c.get(me.clone(), "pip")?, "money")?
                                        - get_num(c, &c.get(me.clone(), "vend")?, "kolBou")?)
                                    .floor())],
                                )?,
                                s(" "),
                            ),
                            c.call(c.class("Res"), "pipText", vec![s("ost")])?,
                        ),
                        s(")"),
                    ),
                ),
            )?;
        }
    }
    if (c.equal(c.get(me.clone(), "page2")?, N(2.0)) && get_bool(c, &me, "vend")?) {
        c.set(
            c.get(c.get(me.clone(), "vis")?, "bottext")?,
            "htmlText",
            c.bin(
                "+",
                c.bin(
                    "+",
                    c.bin(
                        "+",
                        c.bin(
                            "+",
                            c.bin(
                                "+",
                                c.call(c.class("Res"), "pipText", vec![s("caps")])?,
                                s(": "),
                            ),
                            c.call(
                                c.class("PipPage"),
                                "yel",
                                vec![c.get(c.get(me.clone(), "pip")?, "money")?],
                            )?,
                        ),
                        s(" (+"),
                    ),
                    c.call(
                        c.class("PipPage"),
                        "yel",
                        vec![N(
                            (get_num(c, &c.get(me.clone(), "vend")?, "kolSell")?).floor()
                        )],
                    )?,
                ),
                s(")"),
            ),
        )?;
        if !(get_bool(c, &me, "inbase")?) {
            {
                let receiver = c.get(c.get(me.clone(), "vis")?, "bottext")?;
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
                                    s("   "),
                                    c.call(c.class("Res"), "pipText", vec![s("vcaps")])?,
                                ),
                                s(": "),
                            ),
                            c.call(
                                c.class("PipPage"),
                                "yel",
                                vec![c.get(c.get(me.clone(), "vend")?, "money")?],
                            )?,
                        ),
                    ),
                )?;
            }
        }
    }
    if c.equal(c.get(me.clone(), "page2")?, N(3.0)) {
        c.set(
            c.get(c.get(me.clone(), "vis")?, "bottext")?,
            "htmlText",
            c.bin(
                "+",
                c.bin(
                    "+",
                    c.call(c.class("Res"), "pipText", vec![s("caps")])?,
                    s(": "),
                ),
                c.call(
                    c.class("PipPage"),
                    "yel",
                    vec![c.get(c.get(c.get(me.clone(), "inv")?, "money")?, "kol")?],
                )?,
            ),
        )?;
    }
    Ok(U)
}

// @as3 ported fe.inter.PipPageVend.setStatItem | Rust implementation with shared game objects.
pub(super) fn pip_page_vend_set_stat_item(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let arg_2 = arg(args, 1);
    let mut local_ns = Null;
    let mut local_mp = N(f64::NAN);
    let local_item = arg_1.clone();
    let local_obj = arg_2.clone();
    c.set(
        c.get(local_item.clone(), "id")?,
        "text",
        c.get(local_obj.clone(), "id")?,
    )?;
    c.set(c.get(local_item.clone(), "id")?, "visible", B(false))?;
    c.set(c.get(local_item.clone(), "cat")?, "visible", B(false))?;
    c.set(c.get(local_item.clone(), "rid")?, "visible", B(false))?;
    c.set(c.get(local_item.clone(), "lvl")?, "visible", B(false))?;
    c.set(c.get(local_item.clone(), "ns")?, "visible", B(false))?;
    c.set(c.get(local_item.clone(), "nazv")?, "alpha", N(1.0))?;
    c.set(c.get(local_item.clone(), "price")?, "x", N(504.0))?;
    c.set(c.get(local_item.clone(), "price")?, "width", N(58.0))?;
    match (|| -> Result<()> {
        c.call(
            c.get(local_item.clone(), "trol")?,
            "gotoAndStop",
            vec![c.get(local_obj.clone(), "wtip")?],
        )?;
        Ok(())
    })() {
        Ok(()) => {}
        Err(Flow::Error(_)) => {
            c.call(
                c.get(local_item.clone(), "trol")?,
                "gotoAndStop",
                vec![N(1.0)],
            )?;
        }
        Err(other) => return Err(other),
    }
    if c.equal(c.get(me.clone(), "page2")?, N(1.0)) {
        c.set(c.get(local_item.clone(), "lvl")?, "visible", B(true))?;
        c.call(
            c.get(local_item.clone(), "lvl")?,
            "gotoAndStop",
            vec![c.bin("+", c.get(local_obj.clone(), "barter")?, N(1.0))],
        )?;
        c.set(
            c.get(local_item.clone(), "rid")?,
            "text",
            c.get(local_obj.clone(), "rid")?,
        )?;
        c.set(
            c.get(local_item.clone(), "cat")?,
            "text",
            c.get(local_obj.clone(), "tip")?,
        )?;
        c.set(
            c.get(local_item.clone(), "nazv")?,
            "text",
            c.get(local_obj.clone(), "nazv")?,
        )?;
        if (c.equal(
            c.get(local_obj.clone(), "tip")?,
            c.get(c.class("Item"), "L_WEAPON")?,
        ) || c.equal(
            c.get(local_obj.clone(), "tip")?,
            c.get(c.class("Item"), "L_ARMOR")?,
        )) {
            c.set(
                c.get(local_item.clone(), "hp")?,
                "text",
                c.bin(
                    "+",
                    c.call(
                        c.class("Math"),
                        "round",
                        vec![N(get_num(c, &local_obj, "sost")? * 100.0)],
                    )?,
                    s("%"),
                ),
            )?;
            if c.equal(c.get(local_obj.clone(), "bou")?, N(0.0)) {
                c.set(
                    c.get(local_item.clone(), "kol")?,
                    "text",
                    c.call(c.class("Res"), "pipText", vec![s("est")])?,
                )?;
            } else {
                c.set(
                    c.get(local_item.clone(), "kol")?,
                    "text",
                    c.call(c.class("Res"), "pipText", vec![s("sel")])?,
                )?;
            }
            c.set(
                c.get(local_item.clone(), "price")?,
                "text",
                c.call(
                    c.class("Math"),
                    "round",
                    vec![N(
                        get_num(c, &local_obj, "price")? * get_num(c, &local_obj, "mp")?
                    )],
                )?,
            )?;
        } else {
            local_ns = c.get(local_item.clone(), "ns")?;
            c.set(local_ns.clone(), "visible", B(true))?;
            c.set(
                local_ns.clone(),
                "maximum",
                c.get(local_obj.clone(), "kol")?,
            )?;
            c.set(local_ns.clone(), "value", c.get(local_obj.clone(), "bou")?)?;
            c.set(
                c.get(local_item.clone(), "kol")?,
                "text",
                N(get_num(c, &local_obj, "kol")? - get_num(c, &local_obj, "bou")?),
            )?;
            c.set(
                c.get(local_item.clone(), "hp")?,
                "text",
                if c.equal(c.get(local_obj.clone(), "sost")?, N(0.0)) {
                    s("-")
                } else {
                    c.get(local_obj.clone(), "sost")?
                },
            )?;
            c.set(
                c.get(local_item.clone(), "price")?,
                "text",
                N(c.num(c.call(
                    c.class("Math"),
                    "round",
                    vec![N((get_num(c, &local_obj, "price")?
                        * get_num(c, &local_obj, "mp")?)
                        * 10.0)],
                )?) / 10.0),
            )?;
        }
    }
    if c.equal(c.get(me.clone(), "page2")?, N(2.0)) {
        c.set(
            c.get(local_item.clone(), "cat")?,
            "text",
            c.get(local_obj.clone(), "tip")?,
        )?;
        c.set(
            c.get(local_item.clone(), "rid")?,
            "text",
            c.get(local_obj.clone(), "id")?,
        )?;
        c.set(
            c.get(local_item.clone(), "nazv")?,
            "text",
            c.get(local_obj.clone(), "nazv")?,
        )?;
        c.set(c.get(local_item.clone(), "hp")?, "text", s(""))?;
        c.set(
            c.get(local_item.clone(), "price")?,
            "text",
            N(c.num(c.call(
                c.class("Math"),
                "round",
                vec![N(get_num(c, &local_obj, "price")? * 10.0)],
            )?) / 10.0),
        )?;
        c.set(
            c.get(local_item.clone(), "kol")?,
            "text",
            c.get(local_obj.clone(), "kol")?,
        )?;
        local_ns = c.get(local_item.clone(), "ns")?;
        c.set(local_ns.clone(), "visible", B(true))?;
        c.set(
            local_ns.clone(),
            "maximum",
            c.get(local_obj.clone(), "kol")?,
        )?;
        c.set(local_ns.clone(), "value", c.get(local_obj.clone(), "bou")?)?;
        c.set(
            c.get(local_item.clone(), "kol")?,
            "text",
            N(get_num(c, &local_obj, "kol")? - get_num(c, &local_obj, "bou")?),
        )?;
    }
    if c.equal(c.get(me.clone(), "page2")?, N(3.0)) {
        c.set(
            c.get(local_item.clone(), "cat")?,
            "text",
            c.get(local_obj.clone(), "tip")?,
        )?;
        c.set(
            c.get(local_item.clone(), "nazv")?,
            "text",
            c.get(local_obj.clone(), "nazv")?,
        )?;
        c.set(
            c.get(local_item.clone(), "hp")?,
            "text",
            c.bin(
                "+",
                c.call(
                    c.class("Math"),
                    "round",
                    vec![N((get_num(c, &local_obj, "hp")?
                        / get_num(c, &local_obj, "maxhp")?)
                        * 100.0)],
                )?,
                s("%"),
            ),
        )?;
        local_mp = N(1.0);
        if c.equal(
            c.get(local_obj.clone(), "tip")?,
            c.get(c.class("Item"), "L_ARMOR")?,
        ) {
            local_mp = N(c.num(c.get(c.get(c.get(me.clone(), "gg")?, "pers")?, "priceRepArmor")?));
        }
        c.set(
            c.get(local_item.clone(), "price")?,
            "text",
            N(((((get_num(c, &local_obj, "price")?
                * (get_num(c, &local_obj, "maxhp")? - get_num(c, &local_obj, "hp")?))
                / get_num(c, &local_obj, "maxhp")?)
                * get_num(c, &c.get(me.clone(), "vend")?, "multPrice")?)
                * c.num(local_mp.clone()))
            .ceil()),
        )?;
        c.set(c.get(local_item.clone(), "kol")?, "text", s(""))?;
        if (get_num(c, &local_obj, "variant")? > 0.0) {
            c.set(
                c.get(local_item.clone(), "rid")?,
                "text",
                c.bin(
                    "+",
                    c.bin("+", c.get(local_obj.clone(), "id")?, s("^")),
                    c.get(local_obj.clone(), "variant")?,
                ),
            )?;
        } else {
            c.set(
                c.get(local_item.clone(), "rid")?,
                "text",
                c.get(local_obj.clone(), "id")?,
            )?;
        }
    }
    if c.equal(c.get(me.clone(), "page2")?, N(4.0)) {
        c.set(
            c.get(local_item.clone(), "cat")?,
            "text",
            c.get(local_obj.clone(), "state")?,
        )?;
        c.set(
            c.get(local_item.clone(), "nazv")?,
            "text",
            c.get(local_obj.clone(), "nazv")?,
        )?;
        c.set(c.get(local_item.clone(), "hp")?, "text", s(""))?;
        c.set(c.get(local_item.clone(), "price")?, "text", s(""))?;
        c.set(c.get(local_item.clone(), "price")?, "x", N(400.0))?;
        c.set(c.get(local_item.clone(), "price")?, "width", N(158.0))?;
        if c.equal(c.get(local_obj.clone(), "state")?, N(1.0)) {
            c.set(
                c.get(local_item.clone(), "price")?,
                "text",
                c.call(c.class("Res"), "pipText", vec![s("perform")])?,
            )?;
        }
        if c.equal(c.get(local_obj.clone(), "state")?, N(2.0)) {
            c.set(
                c.get(local_item.clone(), "price")?,
                "text",
                c.call(c.class("Res"), "pipText", vec![s("done")])?,
            )?;
            c.set(c.get(local_item.clone(), "nazv")?, "alpha", N(0.5))?;
        }
        if c.equal(c.get(local_obj.clone(), "state")?, N(3.0)) {
            c.set(
                c.get(local_item.clone(), "price")?,
                "text",
                c.call(c.class("Res"), "pipText", vec![s("surr")])?,
            )?;
        }
        if c.equal(c.get(local_obj.clone(), "state")?, N(4.0)) {
            c.set(
                c.get(local_item.clone(), "price")?,
                "text",
                c.call(c.class("Res"), "pipText", vec![s("progress")])?,
            )?;
        }
        c.set(c.get(local_item.clone(), "kol")?, "text", s(""))?;
    }
    Ok(U)
}

// @as3 ported fe.inter.PipPageVend.selBuy | Rust implementation with shared game objects.
pub(super) fn pip_page_vend_sel_buy(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let mut arg_2 = N(f64::from(to_i32(
        c.num(args.get(1).cloned().unwrap_or(N(1.0))),
    )));
    if get_bool(c, &me, "selall")? {
        c.set(
            c.get(c.get(c.get(me.clone(), "vis")?, "butOk")?, "text")?,
            "text",
            c.call(c.class("Res"), "pipText", vec![s("transaction")])?,
        )?;
    }
    c.set(me.clone(), "selall", B(false))?;
    if (is_nullish(&arg_1) || ((get_num(c, &arg_1, "kol")? - get_num(c, &arg_1, "bou")?) <= 0.0)) {
        return Ok(U);
    }
    if ((c.equal(
        c.get(arg_1.clone(), "tip")?,
        c.get(c.class("Item"), "L_WEAPON")?,
    ) && !is_nullish(&c.get(
        c.get(c.get(me.clone(), "inv")?, "weapons")?,
        &c.text(c.get(arg_1.clone(), "id")?),
    )?)) && c.truth(c.bin(
        ">=",
        c.get(
            c.get(
                c.get(c.get(me.clone(), "inv")?, "weapons")?,
                &c.text(c.get(arg_1.clone(), "id")?),
            )?,
            "variant",
        )?,
        c.get(arg_1.clone(), "variant")?,
    ))) {
        return Ok(U);
    }
    if (c.equal(
        c.get(arg_1.clone(), "tip")?,
        c.get(c.class("Item"), "L_ARMOR")?,
    ) && !is_nullish(&c.get(
        c.get(c.get(me.clone(), "inv")?, "armors")?,
        &c.text(c.get(arg_1.clone(), "id")?),
    )?)) {
        return Ok(U);
    }
    if (c.equal(
        c.get(arg_1.clone(), "tip")?,
        c.get(c.class("Item"), "L_WEAPON")?,
    ) && is_nullish(&c.get(
        c.get(c.get(me.clone(), "inv")?, "weapons")?,
        &c.text(c.get(arg_1.clone(), "id")?),
    )?)) {
        if get_bool(
            c,
            &c.get(c.get(me.clone(), "vend")?, "buys2")?,
            &c.text(c.get(arg_1.clone(), "id")?),
        )? {
            c.call(
                c.get(
                    c.get(c.get(me.clone(), "vend")?, "buys2")?,
                    &c.text(c.get(arg_1.clone(), "id")?),
                )?,
                "checkAuto",
                vec![B(true)],
            )?;
        }
    }
    if (c.equal(
        c.get(arg_1.clone(), "tip")?,
        c.get(c.class("Item"), "L_SPELL")?,
    ) && get_bool(
        c,
        &c.get(c.get(me.clone(), "vend")?, "buys2")?,
        &c.text(c.get(arg_1.clone(), "id")?),
    )?) {
        c.call(
            c.get(
                c.get(c.get(me.clone(), "vend")?, "buys2")?,
                &c.text(c.get(arg_1.clone(), "id")?),
            )?,
            "checkAuto",
            vec![B(true)],
        )?;
    }
    c.set(
        c.get(c.get(me.clone(), "vis")?, "butOk")?,
        "visible",
        B(true),
    )?;
    if c.truth(c.bin(
        "<",
        N(get_num(c, &arg_1, "kol")? - get_num(c, &arg_1, "bou")?),
        arg_2.clone(),
    )) {
        arg_2 = N(f64::from(to_i32(
            c.num(N(get_num(c, &arg_1, "kol")? - get_num(c, &arg_1, "bou")?)),
        )));
    }
    if (c.equal(c.get(me.clone(), "page2")?, N(1.0))
        && c.truth(c.bin(
            ">",
            c.call(
                c.class("Math"),
                "round",
                vec![N((get_num(c, &arg_1, "price")?
                    * get_num(c, &arg_1, "mp")?)
                    * c.num(arg_2.clone()))],
            )?,
            N(get_num(c, &c.get(me.clone(), "pip")?, "money")?
                - get_num(c, &c.get(me.clone(), "vend")?, "kolBou")?),
        )))
    {
        c.global(
            "trace",
            vec![
                c.get(arg_1.clone(), "price")?,
                c.get(arg_1.clone(), "mp")?,
                arg_2.clone(),
                c.get(c.get(me.clone(), "pip")?, "money")?,
                c.get(c.get(me.clone(), "vend")?, "kolBou")?,
            ],
        )?;
        arg_2 = N(f64::from(to_i32(
            c.num(N(((get_num(c, &c.get(me.clone(), "pip")?, "money")?
                - get_num(c, &c.get(me.clone(), "vend")?, "kolBou")?)
                / (get_num(c, &arg_1, "price")? * get_num(c, &arg_1, "mp")?))
            .floor())),
        )));
        c.global("trace", vec![arg_2.clone()])?;
        if (c.num(arg_2.clone()) <= 0.0) {
            c.call(
                c.get(c.get(c.class("World"), "w")?, "gui")?,
                "infoText",
                vec![
                    s("noMoney"),
                    c.call(
                        c.class("Math"),
                        "round",
                        vec![N((get_num(c, &arg_1, "price")?
                            * get_num(c, &arg_1, "mp")?)
                            - (get_num(c, &c.get(me.clone(), "pip")?, "money")?
                                - get_num(c, &c.get(me.clone(), "vend")?, "kolBou")?))],
                    )?,
                ],
            )?;
            return Ok(U);
        }
    }
    {
        let receiver = arg_1.clone();
        let field = "bou";
        let old = c.get(receiver.clone(), field)?;
        c.set(receiver, field, c.bin("+", old, arg_2.clone()))?;
    }
    if c.equal(c.get(me.clone(), "page2")?, N(1.0)) {
        {
            let receiver = c.get(me.clone(), "vend")?;
            let field = "kolBou";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin(
                    "+",
                    old,
                    N((get_num(c, &arg_1, "price")? * get_num(c, &arg_1, "mp")?)
                        * c.num(arg_2.clone())),
                ),
            )?;
        }
    }
    if c.equal(c.get(me.clone(), "page2")?, N(2.0)) {
        {
            let receiver = c.get(me.clone(), "vend")?;
            let field = "kolSell";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin(
                    "+",
                    old,
                    N(get_num(c, &arg_1, "price")? * c.num(arg_2.clone())),
                ),
            )?;
        }
    }
    Ok(U)
}

// @as3 ported fe.inter.PipPageWork.setSubPages | Rust implementation with shared game objects.
pub(super) fn pip_page_work_set_sub_pages(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut local_n = U;
    let mut local_s = c.coerce(Null, "String");
    let mut local_node = U;
    let mut local_ok = N(f64::from(to_i32(c.num(N(0.0)))));
    let mut local_wid = c.coerce(Null, "String");
    let mut local_node1 = U;
    let mut local_weap = Null;
    let mut local_arm = Null;
    let mut local_w = Null;
    let mut local_a = Null;
    if c.equal(c.get(c.get(me.clone(), "pip")?, "workTip")?, s("mworklab")) {
        c.set(c.get(me.clone(), "pip")?, "workTip", s("lab"))?;
    }
    if c.equal(c.get(c.get(me.clone(), "pip")?, "workTip")?, s("mworkexpl")) {
        c.set(c.get(me.clone(), "pip")?, "workTip", s("expl"))?;
    }
    c.set(
        c.get(c.get(me.clone(), "vis")?, "but1")?,
        "visible",
        c.set(
            c.get(c.get(me.clone(), "vis")?, "but2")?,
            "visible",
            c.set(
                c.get(c.get(me.clone(), "vis")?, "but3")?,
                "visible",
                B(true),
            )?,
        )?,
    )?;
    if c.equal(
        c.get(c.get(me.clone(), "pip")?, "workTip")?,
        s("mworkbench"),
    ) {
        c.set(
            c.get(c.get(me.clone(), "vis")?, "but1")?,
            "visible",
            c.set(
                c.get(c.get(me.clone(), "vis")?, "but2")?,
                "visible",
                B(false),
            )?,
        )?;
        c.set(me.clone(), "page2", N(3.0))?;
    } else {
        if ((c.equal(c.get(c.get(me.clone(), "pip")?, "workTip")?, s("stove"))
            || c.equal(c.get(c.get(me.clone(), "pip")?, "workTip")?, s("lab")))
            || c.equal(c.get(c.get(me.clone(), "pip")?, "workTip")?, s("expl")))
        {
            c.set(
                c.get(c.get(me.clone(), "vis")?, "but2")?,
                "visible",
                c.set(
                    c.get(c.get(me.clone(), "vis")?, "but3")?,
                    "visible",
                    B(false),
                )?,
            )?;
            c.set(me.clone(), "page2", N(1.0))?;
        }
    }
    c.set(
        c.get(c.get(me.clone(), "vis")?, "bottext")?,
        "text",
        c.bin(
            "+",
            c.bin(
                "+",
                c.call(c.class("Res"), "pipText", vec![s("caps")])?,
                s(": "),
            ),
            c.get(c.get(me.clone(), "pip")?, "money")?,
        ),
    )?;
    c.set(
        c.get(c.get(me.clone(), "vis")?, "butOk")?,
        "visible",
        B(false),
    )?;
    c.set(
        c.get(c.get(me.clone(), "statHead")?, "cat")?,
        "visible",
        B(false),
    )?;
    c.call(me.clone(), "setIco", vec![])?;
    c.set(me.clone(), "assId", Null)?;
    c.set(
        c.get(c.get(me.clone(), "statHead")?, "rid")?,
        "visible",
        B(false),
    )?;
    c.set(
        c.get(c.get(me.clone(), "statHead")?, "mass")?,
        "text",
        s(""),
    )?;
    c.set(c.get(c.get(me.clone(), "vis")?, "bottext")?, "text", s(""))?;
    if c.equal(c.get(me.clone(), "page2")?, N(1.0)) {
        c.set(me.clone(), "assArr", c.array(vec![]))?;
        c.set(c.get(c.get(me.clone(), "statHead")?, "fav")?, "text", s(""))?;
        c.set(
            c.get(c.get(me.clone(), "statHead")?, "nazv")?,
            "text",
            c.call(c.class("Res"), "pipText", vec![s("work1")])?,
        )?;
        c.set(
            c.get(c.get(me.clone(), "statHead")?, "hp")?,
            "text",
            c.call(c.class("Res"), "pipText", vec![s("iv6")])?,
        )?;
        c.set(
            c.get(c.get(me.clone(), "statHead")?, "ammo")?,
            "text",
            s(""),
        )?;
        c.set(
            c.get(c.get(me.clone(), "statHead")?, "ammotip")?,
            "text",
            s(""),
        )?;
        for item in c.items(c.get(c.get(me.clone(), "inv")?, "items")?, false)? {
            local_s = c.coerce(item, "String");
            if !((c.equal(local_s.clone(), s(""))
                || is_nullish(&c.get(
                    c.get(c.get(me.clone(), "inv")?, "items")?,
                    &c.text(local_s.clone()),
                )?))
                || (get_num(
                    c,
                    &c.get(
                        c.get(c.get(me.clone(), "inv")?, "items")?,
                        &c.text(local_s.clone()),
                    )?,
                    "kol",
                )? <= 0.0))
            {
                local_node = c.get(
                    c.get(
                        c.get(c.get(me.clone(), "inv")?, "items")?,
                        &c.text(local_s.clone()),
                    )?,
                    "xml",
                )?;
                if !is_nullish(&local_node) {
                    if (c.equal(c.get(local_node.clone(), "@tip")?, s("scheme"))
                        && ((c.equal(
                            c.call(c.get(local_node.clone(), "@work")?, "length", vec![])?,
                            N(0.0),
                        ) || c.equal(
                            c.get(local_node.clone(), "@work")?,
                            c.get(c.get(me.clone(), "pip")?, "workTip")?,
                        )) || (c.equal(c.get(local_node.clone(), "@work")?, s("expl"))
                            && c.equal(c.get(c.get(me.clone(), "pip")?, "workTip")?, s("work")))))
                    {
                        local_ok = N(f64::from(to_i32(c.num(N(1.0)))));
                        if ((c.truth(c.call(
                            c.get(local_node.clone(), "@skill")?,
                            "length",
                            vec![],
                        )?) && c.truth(c.call(
                            c.get(local_node.clone(), "@lvl")?,
                            "length",
                            vec![],
                        )?)) && c.truth(c.bin(
                            "<",
                            c.call(
                                c.get(c.get(me.clone(), "gg")?, "pers")?,
                                "getSkillLevel",
                                vec![c.get(local_node.clone(), "@skill")?],
                            )?,
                            c.get(local_node.clone(), "@lvl")?,
                        ))) {
                            local_ok = N(f64::from(to_i32(c.num(N(2.0)))));
                        }
                        local_wid =
                            c.coerce(c.call(local_s.clone(), "substr", vec![N(2.0)])?, "String");
                        if get_bool(
                            c,
                            &c.get(c.get(me.clone(), "inv")?, "weapons")?,
                            &c.text(local_wid.clone()),
                        )? {
                            if (c.equal(
                                c.get(
                                    c.get(
                                        c.get(c.get(me.clone(), "inv")?, "weapons")?,
                                        &c.text(local_wid.clone()),
                                    )?,
                                    "respect",
                                )?,
                                N(3.0),
                            ) || c.equal(
                                c.get(
                                    c.get(
                                        c.get(c.get(me.clone(), "inv")?, "weapons")?,
                                        &c.text(local_wid.clone()),
                                    )?,
                                    "tip",
                                )?,
                                N(4.0),
                            )) {
                                local_n = c.object(&[
                                    ("tip", c.get(c.class("Item"), "L_WEAPON")?),
                                    ("id", local_wid.clone()),
                                    (
                                        "nazv",
                                        c.call(
                                            c.class("Res"),
                                            "txt",
                                            vec![s("w"), local_wid.clone()],
                                        )?,
                                    ),
                                    ("ok", local_ok.clone()),
                                    (
                                        "sort",
                                        c.bin(
                                            "+",
                                            c.get(local_node.clone(), "@skill")?,
                                            c.get(local_node.clone(), "@lvl")?,
                                        ),
                                    ),
                                ]);
                                if (get_bool(
                                    c,
                                    &c.get(c.get(me.clone(), "inv")?, "items")?,
                                    &c.text(local_wid.clone()),
                                )? && (get_num(
                                    c,
                                    &c.get(
                                        c.get(c.get(me.clone(), "inv")?, "items")?,
                                        &c.text(local_wid.clone()),
                                    )?,
                                    "kol",
                                )? > 0.0))
                                {
                                    c.set(
                                        local_n.clone(),
                                        "kol",
                                        c.get(
                                            c.get(
                                                c.get(c.get(me.clone(), "inv")?, "items")?,
                                                &c.text(local_wid.clone()),
                                            )?,
                                            "kol",
                                        )?,
                                    )?;
                                }
                                c.call(c.get(me.clone(), "arr")?, "push", vec![local_n.clone()])?;
                                c.set(
                                    c.get(me.clone(), "assArr")?,
                                    &c.text(c.get(local_n.clone(), "id")?),
                                    local_n.clone(),
                                )?;
                            }
                        } else {
                            if get_bool(
                                c,
                                &c.get(c.get(me.clone(), "inv")?, "armors")?,
                                &c.text(local_wid.clone()),
                            )? {
                                if (get_num(
                                    c,
                                    &c.get(
                                        c.get(c.get(me.clone(), "inv")?, "armors")?,
                                        &c.text(local_wid.clone()),
                                    )?,
                                    "lvl",
                                )? < 0.0)
                                {
                                    local_n = c.object(&[
                                        ("tip", c.get(c.class("Item"), "L_ARMOR")?),
                                        ("id", local_wid.clone()),
                                        (
                                            "nazv",
                                            c.call(
                                                c.class("Res"),
                                                "txt",
                                                vec![s("a"), local_wid.clone()],
                                            )?,
                                        ),
                                        ("ok", local_ok.clone()),
                                        (
                                            "sort",
                                            c.bin(
                                                "+",
                                                c.get(local_node.clone(), "@skill")?,
                                                c.get(local_node.clone(), "@lvl")?,
                                            ),
                                        ),
                                    ]);
                                    c.call(
                                        c.get(me.clone(), "arr")?,
                                        "push",
                                        vec![local_n.clone()],
                                    )?;
                                }
                            } else {
                                local_node1 = c.select(
                                    c.get(c.get(c.class("AllData"), "d")?, "item")?,
                                    |candidate| {
                                        Ok(c.truth(B(c.equal(
                                            c.get(candidate.clone(), "@id")?,
                                            local_wid.clone(),
                                        ))))
                                    },
                                )?;
                                if !c.equal(c.call(local_node1.clone(), "length", vec![])?, N(0.0))
                                {
                                    if !((c.equal(
                                        c.get(local_node1.clone(), "@tip")?,
                                        c.get(c.class("Item"), "L_IMPL")?,
                                    ) || (get_num(c, &local_node1, "@one")? > 0.0))
                                        && (get_num(
                                            c,
                                            &c.get(
                                                c.get(c.get(me.clone(), "inv")?, "items")?,
                                                &c.text(local_wid.clone()),
                                            )?,
                                            "kol",
                                        )? > 0.0))
                                    {
                                        local_n = c.object(&[
                                            (
                                                "tip",
                                                if c.equal(
                                                    c.get(local_node1.clone(), "@tip")?,
                                                    c.get(c.class("Item"), "L_IMPL")?,
                                                ) {
                                                    c.get(c.class("Item"), "L_IMPL")?
                                                } else {
                                                    c.get(c.class("Item"), "L_ITEM")?
                                                },
                                            ),
                                            (
                                                "kol",
                                                c.get(
                                                    c.get(
                                                        c.get(c.get(me.clone(), "inv")?, "items")?,
                                                        &c.text(local_wid.clone()),
                                                    )?,
                                                    "kol",
                                                )?,
                                            ),
                                            ("id", local_wid.clone()),
                                            (
                                                "nazv",
                                                c.call(
                                                    c.class("Res"),
                                                    "txt",
                                                    vec![s("i"), local_wid.clone()],
                                                )?,
                                            ),
                                            ("ok", local_ok.clone()),
                                            (
                                                "sort",
                                                c.bin(
                                                    "+",
                                                    c.get(local_node.clone(), "@skill")?,
                                                    c.get(local_node.clone(), "@lvl")?,
                                                ),
                                            ),
                                        ]);
                                        c.call(
                                            c.get(me.clone(), "arr")?,
                                            "push",
                                            vec![local_n.clone()],
                                        )?;
                                        c.set(
                                            c.get(me.clone(), "assArr")?,
                                            &c.text(c.get(local_n.clone(), "id")?),
                                            local_n.clone(),
                                        )?;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        if get_bool(c, &c.get(me.clone(), "arr")?, "length")? {
            c.call(
                c.get(me.clone(), "arr")?,
                "sortOn",
                vec![c.array(vec![s("ok"), s("sort")])],
            )?;
            c.set(
                c.get(c.get(me.clone(), "vis")?, "emptytext")?,
                "text",
                s(""),
            )?;
            c.set(c.get(me.clone(), "statHead")?, "visible", B(true))?;
        } else {
            c.set(
                c.get(c.get(me.clone(), "vis")?, "emptytext")?,
                "text",
                c.call(c.class("Res"), "pipText", vec![s("emptycreate")])?,
            )?;
            c.set(c.get(me.clone(), "statHead")?, "visible", B(false))?;
        }
    } else {
        if c.equal(c.get(me.clone(), "page2")?, N(2.0)) {
            c.set(c.get(c.get(me.clone(), "statHead")?, "fav")?, "text", s(""))?;
            c.set(
                c.get(c.get(me.clone(), "statHead")?, "nazv")?,
                "text",
                s(""),
            )?;
            c.set(c.get(c.get(me.clone(), "statHead")?, "hp")?, "text", s(""))?;
            c.set(
                c.get(c.get(me.clone(), "statHead")?, "ammo")?,
                "text",
                s(""),
            )?;
            c.set(
                c.get(c.get(me.clone(), "statHead")?, "ammotip")?,
                "text",
                s(""),
            )?;
            if (get_num(c, &c.get(c.get(me.clone(), "gg")?, "pers")?, "maxArmorLvl")? > 0.0) {
                for item in c.items(c.get(c.get(me.clone(), "inv")?, "armors")?, true)? {
                    local_arm = c.coerce(item, "Armor");
                    if (((get_num(c, &local_arm, "lvl")? >= 0.0)
                        && c.truth(c.bin(
                            "<",
                            c.get(local_arm.clone(), "lvl")?,
                            c.get(local_arm.clone(), "maxlvl")?,
                        )))
                        && c.truth(c.bin(
                            "<",
                            c.get(local_arm.clone(), "lvl")?,
                            c.get(c.get(c.get(me.clone(), "gg")?, "pers")?, "maxArmorLvl")?,
                        )))
                    {
                        local_n = c.object(&[
                            ("tip", c.get(c.class("Item"), "L_ARMOR")?),
                            ("id", c.get(local_arm.clone(), "id")?),
                            ("nazv", c.get(local_arm.clone(), "nazv")?),
                            ("lvl", c.get(local_arm.clone(), "lvl")?),
                            (
                                "sort",
                                c.bin("+", s("a"), c.get(local_arm.clone(), "sort")?),
                            ),
                        ]);
                        c.call(c.get(me.clone(), "arr")?, "push", vec![local_n.clone()])?;
                    }
                }
            }
            for item in c.items(c.get(c.get(me.clone(), "inv")?, "weapons")?, true)? {
                local_weap = c.coerce(item, "Weapon");
                if !is_nullish(&local_weap) {
                    if ((c.equal(c.get(local_weap.clone(), "skill")?, N(3.0))
                        && c.equal(c.get(local_weap.clone(), "variant")?, N(0.0)))
                        && !c.equal(c.get(local_weap.clone(), "respect")?, N(3.0)))
                    {
                        local_n = c.object(&[
                            ("tip", c.get(c.class("Item"), "L_WEAPON")?),
                            ("id", c.get(local_weap.clone(), "id")?),
                            ("nazv", c.get(local_weap.clone(), "nazv")?),
                            (
                                "sort",
                                c.bin("+", s("w"), c.get(local_weap.clone(), "nazv")?),
                            ),
                        ]);
                        c.call(c.get(me.clone(), "arr")?, "push", vec![local_n.clone()])?;
                    }
                }
            }
            if get_bool(c, &c.get(me.clone(), "arr")?, "length")? {
                c.call(c.get(me.clone(), "arr")?, "sortOn", vec![s("sort")])?;
                c.set(
                    c.get(c.get(me.clone(), "vis")?, "emptytext")?,
                    "text",
                    s(""),
                )?;
                c.set(c.get(me.clone(), "statHead")?, "visible", B(true))?;
            } else {
                c.set(
                    c.get(c.get(me.clone(), "vis")?, "emptytext")?,
                    "text",
                    c.call(c.class("Res"), "pipText", vec![s("emptyupgrade")])?,
                )?;
                c.set(c.get(me.clone(), "statHead")?, "visible", B(false))?;
            }
        } else {
            if c.equal(c.get(me.clone(), "page2")?, N(3.0)) {
                c.set(me.clone(), "assArr", c.array(vec![]))?;
                c.set(c.get(c.get(me.clone(), "statHead")?, "fav")?, "text", s(""))?;
                c.set(
                    c.get(c.get(me.clone(), "statHead")?, "nazv")?,
                    "text",
                    c.call(c.class("Res"), "pipText", vec![s("ii2")])?,
                )?;
                c.set(
                    c.get(c.get(me.clone(), "statHead")?, "hp")?,
                    "text",
                    c.call(c.class("Res"), "pipText", vec![s("ii3")])?,
                )?;
                c.set(
                    c.get(c.get(me.clone(), "statHead")?, "ammo")?,
                    "text",
                    s(""),
                )?;
                c.set(
                    c.get(c.get(me.clone(), "statHead")?, "ammotip")?,
                    "text",
                    c.call(c.class("Res"), "pipText", vec![s("repairto")])?,
                )?;
                c.call(me.clone(), "setTopText", vec![s("inforepair")])?;
                if (get_bool(
                    c,
                    &c.get(c.get(me.clone(), "inv")?, "items")?,
                    &c.text(s("owl")),
                )? && get_bool(
                    c,
                    &c.get(
                        c.get(c.get(me.clone(), "inv")?, "items")?,
                        &c.text(s("owl")),
                    )?,
                    "kol",
                )?) {
                    c.call(
                        c.get(c.get(c.class("World"), "w")?, "pers")?,
                        "setRoboowl",
                        vec![],
                    )?;
                    if (get_num(
                        c,
                        &c.get(c.get(c.class("World"), "w")?, "pers")?,
                        "owlhpProc",
                    )? < 1.0)
                    {
                        local_n = c.object(&[
                            ("tip", c.get(c.class("Item"), "L_INSTR")?),
                            ("id", s("owl")),
                            (
                                "nazv",
                                c.get(
                                    c.get(
                                        c.get(c.get(me.clone(), "inv")?, "items")?,
                                        &c.text(s("owl")),
                                    )?,
                                    "nazv",
                                )?,
                            ),
                            (
                                "hp",
                                N(get_num(
                                    c,
                                    &c.get(c.get(c.class("World"), "w")?, "pers")?,
                                    "owlhp",
                                )? * get_num(
                                    c,
                                    &c.get(c.get(c.class("World"), "w")?, "pers")?,
                                    "owlhpProc",
                                )?),
                            ),
                            (
                                "maxhp",
                                c.get(c.get(c.get(c.class("World"), "w")?, "pers")?, "owlhp")?,
                            ),
                            (
                                "rep",
                                N(get_num(c, &me, "owlRep")?
                                    / get_num(
                                        c,
                                        &c.get(c.get(c.class("World"), "w")?, "pers")?,
                                        "owlhp",
                                    )?),
                            ),
                        ]);
                        c.call(c.get(me.clone(), "arr")?, "push", vec![local_n.clone()])?;
                        c.set(
                            c.get(me.clone(), "assArr")?,
                            &c.text(c.get(local_n.clone(), "id")?),
                            local_n.clone(),
                        )?;
                    }
                }
                for item in c.items(c.get(c.get(me.clone(), "inv")?, "weapons")?, true)? {
                    local_w = c.coerce(item, "Weapon");
                    if !is_nullish(&local_w) {
                        if (((!c.equal(c.get(local_w.clone(), "tip")?, N(0.0))
                            && !c.equal(c.get(local_w.clone(), "tip")?, N(4.0)))
                            && !c.equal(c.get(local_w.clone(), "respect")?, N(1.0)))
                            && c.truth(c.bin(
                                "<",
                                c.get(local_w.clone(), "hp")?,
                                c.get(local_w.clone(), "maxhp")?,
                            )))
                        {
                            local_n = c.object(&[
                                ("tip", c.get(c.class("Item"), "L_WEAPON")?),
                                ("id", c.get(local_w.clone(), "id")?),
                                ("nazv", c.get(local_w.clone(), "nazv")?),
                                ("hp", c.get(local_w.clone(), "hp")?),
                                ("maxhp", c.get(local_w.clone(), "maxhp")?),
                                ("rep", N(get_num(c, &local_w, "rep_eff")? * 0.25)),
                            ]);
                            c.call(c.get(me.clone(), "arr")?, "push", vec![local_n.clone()])?;
                            c.set(
                                c.get(me.clone(), "assArr")?,
                                &c.text(c.get(local_n.clone(), "id")?),
                                local_n.clone(),
                            )?;
                        }
                    }
                }
                for item in c.items(c.get(c.get(me.clone(), "inv")?, "armors")?, true)? {
                    local_a = c.coerce(item, "Armor");
                    if ((!(get_bool(c, &local_a, "norep")?) && !(get_bool(c, &local_a, "und")?))
                        && c.truth(c.bin(
                            "<",
                            c.get(local_a.clone(), "hp")?,
                            c.get(local_a.clone(), "maxhp")?,
                        )))
                    {
                        local_n = c.object(&[
                            ("tip", c.get(c.class("Item"), "L_ARMOR")?),
                            ("id", c.get(local_a.clone(), "id")?),
                            ("nazv", c.get(local_a.clone(), "nazv")?),
                            ("hp", c.get(local_a.clone(), "hp")?),
                            ("maxhp", c.get(local_a.clone(), "maxhp")?),
                            ("rep", N(1.0 / get_num(c, &local_a, "kolComp")?)),
                        ]);
                        c.call(c.get(me.clone(), "arr")?, "push", vec![local_n.clone()])?;
                        c.set(
                            c.get(me.clone(), "assArr")?,
                            &c.text(c.get(local_n.clone(), "id")?),
                            local_n.clone(),
                        )?;
                    }
                }
                if get_bool(c, &c.get(me.clone(), "arr")?, "length")? {
                    c.set(
                        c.get(c.get(me.clone(), "vis")?, "emptytext")?,
                        "text",
                        s(""),
                    )?;
                    c.set(c.get(me.clone(), "statHead")?, "visible", B(true))?;
                } else {
                    c.set(
                        c.get(c.get(me.clone(), "vis")?, "emptytext")?,
                        "text",
                        c.call(c.class("Res"), "pipText", vec![s("emptyrep")])?,
                    )?;
                    c.set(c.get(me.clone(), "statHead")?, "visible", B(false))?;
                }
            }
        }
    }
    Ok(U)
}

// @as3 ported fe.inter.PipPageWork.showBottext | Rust implementation with shared game objects.
pub(super) fn pip_page_work_show_bottext(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    if get_bool(
        c,
        &c.get(c.get(me.clone(), "inv")?, "items")?,
        &c.text(arg_1.clone()),
    )? {
        c.set(
            c.get(c.get(me.clone(), "vis")?, "bottext")?,
            "htmlText",
            c.bin(
                "+",
                c.bin(
                    "+",
                    c.call(c.class("Res"), "txt", vec![s("i"), arg_1.clone()])?,
                    s(": "),
                ),
                c.call(
                    c.class("PipPage"),
                    "yel",
                    vec![c.get(
                        c.get(
                            c.get(c.get(me.clone(), "inv")?, "items")?,
                            &c.text(arg_1.clone()),
                        )?,
                        "kol",
                    )?],
                )?,
            ),
        )?;
        if (get_bool(c, &c.get(c.get(c.class("World"), "w")?, "loc")?, "base")?
            && (get_num(
                c,
                &c.get(
                    c.get(c.get(me.clone(), "inv")?, "items")?,
                    &c.text(arg_1.clone()),
                )?,
                "vault",
            )? > 0.0))
        {
            {
                let receiver = c.get(c.get(me.clone(), "vis")?, "bottext")?;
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
                                    c.bin(
                                        "+",
                                        s(" (+"),
                                        c.call(
                                            c.class("PipPage"),
                                            "yel",
                                            vec![c.get(
                                                c.get(
                                                    c.get(c.get(me.clone(), "inv")?, "items")?,
                                                    &c.text(arg_1.clone()),
                                                )?,
                                                "vault",
                                            )?],
                                        )?,
                                    ),
                                    s(" "),
                                ),
                                c.call(c.class("Res"), "pipText", vec![s("invault")])?,
                            ),
                            s(")"),
                        ),
                    ),
                )?;
            }
        }
    } else {
        c.set(
            c.get(c.get(me.clone(), "vis")?, "bottext")?,
            "htmlText",
            s(""),
        )?;
    }
    Ok(U)
}

// @as3 ported fe.inter.PipPageWork.checkScheme | Rust implementation with shared game objects.
pub(super) fn pip_page_work_check_scheme(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let mut value_2 = U;
    if ((c.truth(c.call(c.get(arg_1.clone(), "@skill")?, "length", vec![])?)
        && c.truth(c.call(c.get(arg_1.clone(), "@lvl")?, "length", vec![])?))
        && c.truth(c.bin(
            "<",
            c.call(
                c.get(c.get(me.clone(), "gg")?, "pers")?,
                "getSkillLevel",
                vec![c.get(arg_1.clone(), "@skill")?],
            )?,
            c.get(arg_1.clone(), "@lvl")?,
        )))
    {
        c.call(
            c.get(c.get(c.class("World"), "w")?, "gui")?,
            "infoText",
            vec![
                s("needSkill"),
                c.call(
                    c.class("Res"),
                    "txt",
                    vec![s("e"), c.get(arg_1.clone(), "@skill")?],
                )?,
                c.get(arg_1.clone(), "@lvl")?,
            ],
        )?;
        return Ok(B(false));
    }
    for item in c.items(c.get(arg_1.clone(), "craft")?, true)? {
        value_2 = c.coerce(item, "*");
        if (is_nullish(&c.get(
            c.get(c.get(me.clone(), "inv")?, "items")?,
            &c.text(c.get(value_2.clone(), "@id")?),
        )?) || c.truth(c.bin(
            "<",
            c.bin(
                "+",
                c.get(
                    c.get(
                        c.get(c.get(me.clone(), "inv")?, "items")?,
                        &c.text(c.get(value_2.clone(), "@id")?),
                    )?,
                    "kol",
                )?,
                c.get(
                    c.get(
                        c.get(c.get(me.clone(), "inv")?, "items")?,
                        &c.text(c.get(value_2.clone(), "@id")?),
                    )?,
                    "vault",
                )?,
            ),
            c.get(value_2.clone(), "@kol")?,
        ))) {
            c.call(
                c.get(c.get(c.class("World"), "w")?, "gui")?,
                "infoText",
                vec![s("noMaterials")],
            )?;
            return Ok(B(false));
        }
    }
    Ok(B(true))
}
