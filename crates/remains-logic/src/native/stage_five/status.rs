use super::*;

// @as3 ported fe.inter.PipPageInv.setStatItem | Rust implementation with shared game objects.
pub(super) fn pip_page_inv_set_stat_item(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let arg_2 = arg(args, 1);
    let local_item = arg_1.clone();
    let local_obj = arg_2.clone();
    c.set(
        c.get(local_item.clone(), "id")?,
        "text",
        c.get(local_obj.clone(), "id")?,
    )?;
    c.set(
        c.get(local_item.clone(), "id")?,
        "visible",
        c.set(
            c.get(local_item.clone(), "rid")?,
            "visible",
            c.set(c.get(local_item.clone(), "cat")?, "visible", B(false))?,
        )?,
    )?;
    c.set(local_item.clone(), "alpha", N(1.0))?;
    c.set(c.get(local_item.clone(), "nazv")?, "alpha", N(1.0))?;
    c.set(c.get(local_item.clone(), "mass")?, "text", s(""))?;
    if get_bool(
        c,
        &c.get(c.get(me.clone(), "inv")?, "favIds")?,
        &c.text(c.get(local_obj.clone(), "id")?),
    )? {
        if c.equal(
            c.get(
                c.get(c.get(me.clone(), "inv")?, "favIds")?,
                &c.text(c.get(local_obj.clone(), "id")?),
            )?,
            N(29.0),
        ) {
            c.set(
                c.get(local_item.clone(), "fav")?,
                "text",
                c.call(
                    c.get(c.get(c.class("World"), "w")?, "ctr")?,
                    "retKey",
                    vec![s("keyGrenad")],
                )?,
            )?;
        } else {
            if c.equal(
                c.get(
                    c.get(c.get(me.clone(), "inv")?, "favIds")?,
                    &c.text(c.get(local_obj.clone(), "id")?),
                )?,
                N(30.0),
            ) {
                c.set(
                    c.get(local_item.clone(), "fav")?,
                    "text",
                    c.call(
                        c.get(c.get(c.class("World"), "w")?, "ctr")?,
                        "retKey",
                        vec![s("keyMagic")],
                    )?,
                )?;
            } else {
                if c.truth(c.bin(
                    ">",
                    c.get(
                        c.get(c.get(me.clone(), "inv")?, "favIds")?,
                        &c.text(c.get(local_obj.clone(), "id")?),
                    )?,
                    N(get_num(c, &c.class("World"), "kolHK")? * 2.0),
                )) {
                    c.set(
                        c.get(local_item.clone(), "fav")?,
                        "text",
                        c.call(
                            c.get(c.get(c.class("World"), "w")?, "ctr")?,
                            "retKey",
                            vec![c.bin(
                                "+",
                                s("keySpell"),
                                N(get_num(
                                    c,
                                    &c.get(c.get(me.clone(), "inv")?, "favIds")?,
                                    &c.text(c.get(local_obj.clone(), "id")?),
                                )? - (get_num(c, &c.class("World"), "kolHK")? * 2.0)),
                            )],
                        )?,
                    )?;
                } else {
                    if c.truth(c.bin(
                        ">",
                        c.get(
                            c.get(c.get(me.clone(), "inv")?, "favIds")?,
                            &c.text(c.get(local_obj.clone(), "id")?),
                        )?,
                        c.get(c.class("World"), "kolHK")?,
                    )) {
                        c.set(
                            c.get(local_item.clone(), "fav")?,
                            "text",
                            c.bin(
                                "+",
                                s("^"),
                                c.call(
                                    c.get(c.get(c.class("World"), "w")?, "ctr")?,
                                    "retKey",
                                    vec![c.bin(
                                        "+",
                                        s("keyWeapon"),
                                        N(get_num(
                                            c,
                                            &c.get(c.get(me.clone(), "inv")?, "favIds")?,
                                            &c.text(c.get(local_obj.clone(), "id")?),
                                        )? - get_num(c, &c.class("World"), "kolHK")?),
                                    )],
                                )?,
                            ),
                        )?;
                    } else {
                        c.set(
                            c.get(local_item.clone(), "fav")?,
                            "text",
                            c.call(
                                c.get(c.get(c.class("World"), "w")?, "ctr")?,
                                "retKey",
                                vec![c.bin(
                                    "+",
                                    s("keyWeapon"),
                                    c.get(
                                        c.get(c.get(me.clone(), "inv")?, "favIds")?,
                                        &c.text(c.get(local_obj.clone(), "id")?),
                                    )?,
                                )],
                            )?,
                        )?;
                    }
                }
            }
        }
    } else {
        c.set(c.get(local_item.clone(), "fav")?, "text", s(""))?;
    }
    match (|| -> Result<()> {
        c.call(
            c.get(local_item.clone(), "trol")?,
            "gotoAndStop",
            vec![c.get(local_obj.clone(), "trol")?],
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
        c.set(c.get(local_item.clone(), "ramka")?, "visible", {
            let lhs = {
                let lhs = c.get(c.get(c.get(c.class("World"), "w")?, "gg")?, "newWeapon")?;
                if c.truth(lhs.clone()) {
                    B(c.equal(
                        c.get(
                            c.get(c.get(c.get(c.class("World"), "w")?, "gg")?, "newWeapon")?,
                            "id",
                        )?,
                        c.get(local_obj.clone(), "id")?,
                    ))
                } else {
                    lhs
                }
            };
            if !c.truth(lhs.clone()) {
                {
                    let lhs = c.get(c.get(c.get(c.class("World"), "w")?, "gg")?, "currentSpell")?;
                    if c.truth(lhs.clone()) {
                        B(c.equal(
                            c.get(
                                c.get(c.get(c.get(c.class("World"), "w")?, "gg")?, "currentSpell")?,
                                "id",
                            )?,
                            c.get(local_obj.clone(), "id")?,
                        ))
                    } else {
                        lhs
                    }
                }
            } else {
                lhs
            }
        })?;
        if get_bool(c, &c.get(local_item.clone(), "ramka")?, "visible")? {
            c.set(me.clone(), "selItem", local_item.clone())?;
        }
        c.set(
            c.get(local_item.clone(), "nazv")?,
            "htmlText",
            c.get(local_obj.clone(), "nazv")?,
        )?;
        if (c.equal(c.get(local_obj.clone(), "respect")?, N(0.0))
            && c.equal(c.get(c.get(local_item.clone(), "fav")?, "text")?, s("")))
        {
            c.set(c.get(local_item.clone(), "fav")?, "text", s("☩"))?;
        }
        c.set(
            c.get(local_item.clone(), "hp")?,
            "text",
            if is_nullish(&c.get(local_obj.clone(), "hp")?) {
                s("")
            } else {
                c.get(local_obj.clone(), "hp")?
            },
        )?;
        if !is_nullish(&c.get(local_obj.clone(), "ammo")?) {
            c.set(
                c.get(local_item.clone(), "ammo")?,
                "text",
                c.get(local_obj.clone(), "ammo")?,
            )?;
            c.set(
                c.get(local_item.clone(), "ammotip")?,
                "text",
                c.get(local_obj.clone(), "ammotip")?,
            )?;
        } else {
            c.set(
                c.get(local_item.clone(), "ammo")?,
                "text",
                c.set(c.get(local_item.clone(), "ammotip")?, "text", s(""))?,
            )?;
        }
        if c.equal(c.get(local_obj.clone(), "respect")?, N(1.0)) {
            c.set(local_item.clone(), "alpha", N(0.4))?;
        }
        if c.equal(c.get(local_obj.clone(), "avail")?, B(false)) {
            c.set(c.get(local_item.clone(), "nazv")?, "alpha", N(0.6))?;
        }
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
    } else {
        if c.equal(c.get(me.clone(), "page2")?, N(2.0)) {
            c.set(c.get(local_item.clone(), "ramka")?, "visible", B(false))?;
            if ((((get_bool(c, &c.get(c.class("World"), "w")?, "hardInv")?
                && !(get_bool(c, &c.get(c.get(c.class("World"), "w")?, "loc")?, "base")?))
                && c.equal(c.get(local_obj.clone(), "trol")?, s("armor1")))
                && !c.equal(
                    c.get(c.get(c.get(c.class("World"), "w")?, "gg")?, "prevArmor")?,
                    c.get(local_obj.clone(), "id")?,
                ))
                && c.equal(c.get(local_obj.clone(), "clo")?, N(0.0)))
            {
                c.set(local_item.clone(), "alpha", N(0.4))?;
            }
            if (get_bool(
                c,
                &c.get(c.get(c.class("World"), "w")?, "gg")?,
                "currentArmor",
            )? && c.equal(
                c.get(
                    c.get(c.get(c.get(c.class("World"), "w")?, "gg")?, "currentArmor")?,
                    "id",
                )?,
                c.get(local_obj.clone(), "id")?,
            )) {
                c.set(c.get(local_item.clone(), "ramka")?, "visible", B(true))?;
                c.set(local_item.clone(), "alpha", N(1.0))?;
                c.set(me.clone(), "selItem", local_item.clone())?;
            }
            if (get_bool(
                c,
                &c.get(c.get(c.class("World"), "w")?, "gg")?,
                "currentAmul",
            )? && c.equal(
                c.get(
                    c.get(c.get(c.get(c.class("World"), "w")?, "gg")?, "currentAmul")?,
                    "id",
                )?,
                c.get(local_obj.clone(), "id")?,
            )) {
                c.set(c.get(local_item.clone(), "ramka")?, "visible", B(true))?;
            }
            c.set(
                c.get(local_item.clone(), "nazv")?,
                "text",
                c.get(local_obj.clone(), "nazv")?,
            )?;
            if c.equal(c.get(local_obj.clone(), "trol")?, s("armor3")) {
                c.set(c.get(local_item.clone(), "hp")?, "text", s(""))?;
            } else {
                c.set(
                    c.get(local_item.clone(), "hp")?,
                    "text",
                    c.get(local_obj.clone(), "hp")?,
                )?;
            }
            c.set(c.get(local_item.clone(), "ammo")?, "text", s(""))?;
            c.set(c.get(local_item.clone(), "ammotip")?, "text", s(""))?;
        } else {
            c.set(c.get(local_item.clone(), "ramka")?, "visible", {
                let lhs = c.get(c.get(c.get(c.class("World"), "w")?, "gg")?, "currentSpell")?;
                if c.truth(lhs.clone()) {
                    B(c.equal(
                        c.get(
                            c.get(c.get(c.get(c.class("World"), "w")?, "gg")?, "currentSpell")?,
                            "id",
                        )?,
                        c.get(local_obj.clone(), "id")?,
                    ))
                } else {
                    lhs
                }
            })?;
            c.set(
                c.get(local_item.clone(), "nazv")?,
                "text",
                c.get(local_obj.clone(), "nazv")?,
            )?;
            c.set(
                c.get(local_item.clone(), "hp")?,
                "text",
                c.get(local_obj.clone(), "kol")?,
            )?;
            if (get_bool(c, &c.get(c.class("World"), "w")?, "hardInv")?
                && (get_num(c, &local_obj, "mass")? > 0.0))
            {
                c.set(
                    c.get(local_item.clone(), "mass")?,
                    "text",
                    c.call(
                        c.class("Res"),
                        "numb",
                        vec![N(
                            get_num(c, &local_obj, "kol")? * get_num(c, &local_obj, "mass")?
                        )],
                    )?,
                )?;
            }
            if (get_bool(c, &local_obj, "price")?
                && c.equal(c.get(local_obj.clone(), "tip")?, s("valuables")))
            {
                c.set(
                    c.get(local_item.clone(), "ammo")?,
                    "text",
                    c.get(local_obj.clone(), "price")?,
                )?;
            } else {
                c.set(c.get(local_item.clone(), "ammo")?, "text", s(""))?;
            }
            if c.equal(c.get(c.get(local_item.clone(), "fav")?, "text")?, s("")) {
                if c.equal(
                    c.get(
                        c.get(
                            c.get(c.get(me.clone(), "inv")?, "items")?,
                            &c.text(c.get(local_obj.clone(), "id")?),
                        )?,
                        "nov",
                    )?,
                    N(1.0),
                ) {
                    c.set(c.get(local_item.clone(), "fav")?, "text", s("☩"))?;
                }
                if c.equal(
                    c.get(
                        c.get(
                            c.get(c.get(me.clone(), "inv")?, "items")?,
                            &c.text(c.get(local_obj.clone(), "id")?),
                        )?,
                        "nov",
                    )?,
                    N(2.0),
                ) {
                    c.set(c.get(local_item.clone(), "fav")?, "text", s("+"))?;
                }
            }
            if (get_num(c, &local_obj, "drop")? > 0.0) {
                c.set(
                    c.get(local_item.clone(), "ammotip")?,
                    "text",
                    c.bin(
                        "+",
                        c.bin(
                            "+",
                            c.call(c.class("Res"), "pipText", vec![s("drop")])?,
                            s(": "),
                        ),
                        c.get(local_obj.clone(), "drop")?,
                    ),
                )?;
            } else {
                c.set(
                    c.get(local_item.clone(), "ammotip")?,
                    "text",
                    c.call(c.get(local_obj.clone(), "cat")?, "substring", vec![N(2.0)])?,
                )?;
            }
        }
    }
    Ok(U)
}

// @as3 ported fe.inter.PipPageInv.buttonOk | Rust implementation with shared game objects.
pub(super) fn pip_page_inv_button_ok(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "String");
    c.set(
        c.get(c.get(me.clone(), "vis")?, "butOk")?,
        "visible",
        B(true),
    )?;
    c.set(
        c.get(c.get(c.get(me.clone(), "vis")?, "butOk")?, "text")?,
        "text",
        c.call(c.class("Res"), "pipText", vec![arg_1.clone()])?,
    )?;
    c.set(me.clone(), "actCurrent", arg_1.clone())?;
    Ok(U)
}

// @as3 ported fe.inter.PipPageMed.statInfo | Rust implementation with shared game objects.
pub(super) fn pip_page_med_stat_info(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let mut value_2 = c.coerce(Null, "String");
    if !c.equal(
        c.get(c.get(c.get(arg_1.clone(), "currentTarget")?, "id")?, "text")?,
        s(""),
    ) {
        c.set(
            c.get(c.get(me.clone(), "vis")?, "nazv")?,
            "text",
            c.call(
                c.class("Res"),
                "pipText",
                vec![c.get(c.get(c.get(arg_1.clone(), "currentTarget")?, "id")?, "text")?],
            )?,
        )?;
        value_2 = c.coerce(
            c.call(
                c.class("Res"),
                "txt",
                vec![
                    s("p"),
                    c.get(c.get(c.get(arg_1.clone(), "currentTarget")?, "id")?, "text")?,
                    N(1.0),
                ],
            )?,
            "String",
        );
        c.set(
            c.get(c.get(me.clone(), "vis")?, "info")?,
            "htmlText",
            value_2.clone(),
        )?;
    } else {
        c.set(
            c.get(c.get(me.clone(), "vis")?, "nazv")?,
            "text",
            c.set(c.get(c.get(me.clone(), "vis")?, "info")?, "htmlText", s(""))?,
        )?;
    }
    Ok(U)
}

// @as3 ported fe.inter.PipPageMed.showBottext | Rust implementation with shared game objects.
pub(super) fn pip_page_med_show_bottext(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if c.equal(c.get(c.get(me.clone(), "pip")?, "npcInter")?, s("adoc")) {
        c.set(
            c.get(c.get(me.clone(), "vis")?, "bottext")?,
            "htmlText",
            c.bin(
                "+",
                c.bin(
                    "+",
                    c.call(c.class("Res"), "txt", vec![s("i"), s("gel")])?,
                    s(": "),
                ),
                c.call(
                    c.class("PipPage"),
                    "yel",
                    vec![c.get(c.get(me.clone(), "plata")?, "kol")?],
                )?,
            ),
        )?;
    } else {
        if c.equal(c.get(c.get(me.clone(), "pip")?, "npcInter")?, s("vdoc")) {
            c.set(
                c.get(c.get(me.clone(), "vis")?, "bottext")?,
                "htmlText",
                c.bin(
                    "+",
                    c.bin(
                        "+",
                        c.call(c.class("Res"), "txt", vec![s("i"), s("good")])?,
                        s(": "),
                    ),
                    c.call(
                        c.class("PipPage"),
                        "yel",
                        vec![c.get(c.get(me.clone(), "plata")?, "kol")?],
                    )?,
                ),
            )?;
        } else {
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
                        vec![c.get(c.get(me.clone(), "plata")?, "kol")?],
                    )?,
                ),
            )?;
        }
    }
    Ok(U)
}

// @as3 ported fe.inter.PipPageStat.setStatItem | Rust implementation with shared game objects.
pub(super) fn pip_page_stat_set_stat_item(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let arg_2 = arg(args, 1);
    let mut value_3 = U;
    let mut value_4 = U;
    let mut value_5 = U;
    if !is_nullish(&c.get(arg_2.clone(), "id")?) {
        c.set(
            c.get(arg_1.clone(), "id")?,
            "text",
            c.get(arg_2.clone(), "id")?,
        )?;
    } else {
        c.set(c.get(arg_1.clone(), "id")?, "text", s(""))?;
    }
    if !is_nullish(&c.get(arg_2.clone(), "cat")?) {
        c.set(
            c.get(arg_1.clone(), "cat")?,
            "text",
            c.get(arg_2.clone(), "cat")?,
        )?;
    } else {
        c.set(c.get(arg_1.clone(), "cat")?, "text", s(""))?;
    }
    c.set(c.get(arg_1.clone(), "id")?, "visible", B(false))?;
    c.set(c.get(arg_1.clone(), "cat")?, "visible", B(false))?;
    c.set(c.get(arg_1.clone(), "progress")?, "visible", B(false))?;
    c.set(c.get(arg_1.clone(), "hpbar")?, "visible", B(false))?;
    c.set(c.get(arg_1.clone(), "numb")?, "x", N(335.0))?;
    c.set(
        c.get(arg_1.clone(), "nazv")?,
        "text",
        c.get(arg_2.clone(), "nazv")?,
    )?;
    c.set(
        c.get(arg_1.clone(), "numb")?,
        "text",
        c.get(arg_2.clone(), "lvl")?,
    )?;
    if ((get_bool(c, &arg_2, "maxlvl")? && (get_num(c, &arg_2, "maxlvl")? > 1.0))
        && (get_num(c, &arg_2, "maxlvl")? < 1000.0))
    {
        {
            let receiver = c.get(arg_1.clone(), "numb")?;
            let field = "text";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin(
                    "+",
                    old,
                    c.bin("+", s("/"), c.get(arg_2.clone(), "maxlvl")?),
                ),
            )?;
        }
    }
    c.set(arg_1.clone(), "alpha", N(1.0))?;
    if c.equal(c.get(me.clone(), "page2")?, N(4.0)) {
        c.set(c.get(arg_1.clone(), "numb")?, "x", N(500.0))?;
    }
    if c.equal(c.get(me.clone(), "page2")?, N(2.0)) {
        if (get_num(c, &arg_2, "post")? > 0.0) {
            value_3 = c.call(
                c.get(me.clone(), "pers")?,
                "getPostSkLevel",
                vec![c.get(arg_2.clone(), "lvl")?],
            )?;
            value_4 = N(100.0);
            if c.truth(c.bin(
                "<",
                value_3.clone(),
                c.get(c.get(c.get(me.clone(), "pers")?, "postSkTab")?, "length")?,
            )) {
                value_4 = c.get(
                    c.get(c.get(me.clone(), "pers")?, "postSkTab")?,
                    &c.text(value_3.clone()),
                )?;
            }
            c.set(
                c.get(arg_1.clone(), "numb")?,
                "text",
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
                                    c.bin("+", c.get(arg_2.clone(), "lvl")?, s("  (+")),
                                    N(c.num(value_4.clone()) - get_num(c, &arg_2, "lvl")?),
                                ),
                                s(")\t         "),
                            ),
                            c.call(c.class("Res"), "pipText", vec![s("level")])?,
                        ),
                        s(": "),
                    ),
                    value_3.clone(),
                ),
            )?;
            c.set(c.get(arg_1.clone(), "numb")?, "x", N(215.0))?;
        } else {
            c.set(
                c.get(arg_1.clone(), "numb")?,
                "text",
                c.call(
                    c.get(me.clone(), "pers")?,
                    "getSkLevel",
                    vec![c.get(arg_2.clone(), "lvl")?],
                )?,
            )?;
            value_5 = N(1.0);
            while c.truth(c.bin("<=", value_5.clone(), c.get(me.clone(), "maxSkLvl")?)) {
                c.tick()?;
                if c.truth(c.bin("<=", value_5.clone(), c.get(arg_2.clone(), "minlvl")?)) {
                    c.call(
                        c.get(
                            c.get(arg_1.clone(), "progress")?,
                            &c.text(c.bin("+", s("p"), value_5.clone())),
                        )?,
                        "gotoAndStop",
                        vec![N(2.0)],
                    )?;
                } else {
                    if c.truth(c.bin("<=", value_5.clone(), c.get(arg_2.clone(), "lvl")?)) {
                        c.call(
                            c.get(
                                c.get(arg_1.clone(), "progress")?,
                                &c.text(c.bin("+", s("p"), value_5.clone())),
                            )?,
                            "gotoAndStop",
                            vec![N(3.0)],
                        )?;
                    } else {
                        c.call(
                            c.get(
                                c.get(arg_1.clone(), "progress")?,
                                &c.text(c.bin("+", s("p"), value_5.clone())),
                            )?,
                            "gotoAndStop",
                            vec![N(1.0)],
                        )?;
                    }
                }
                value_5 = c.bin("+", value_5.clone(), N(1.0));
            }
            c.set(c.get(arg_1.clone(), "progress")?, "visible", B(true))?;
            c.set(c.get(arg_1.clone(), "numb")?, "x", N(525.0))?;
        }
    }
    if c.equal(c.get(me.clone(), "page2")?, N(6.0)) {
        if !(get_bool(c, &arg_2, "ok")?) {
            c.set(arg_1.clone(), "alpha", N(0.4))?;
        }
    }
    if !is_nullish(&c.get(arg_2.clone(), "bar")?) {
        c.set(c.get(arg_1.clone(), "hpbar")?, "visible", B(true))?;
        c.set(
            c.get(c.get(arg_1.clone(), "hpbar")?, "bar")?,
            "scaleX",
            c.call(
                c.class("Math"),
                "max",
                vec![N(0.0), c.get(arg_2.clone(), "bar")?],
            )?,
        )?;
    }
    Ok(U)
}

// @as3 ported fe.inter.PipPageStat.selSkill | Rust implementation with shared game objects.
pub(super) fn pip_page_stat_sel_skill(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "String");
    if ((c.truth(c.call(
        c.get(me.clone(), "pers")?,
        "skillIsPost",
        vec![arg_1.clone()],
    )?) && c.truth(c.bin(
        "<",
        c.get(
            c.get(c.get(me.clone(), "skills")?, &c.text(arg_1.clone()))?,
            "lvl",
        )?,
        c.get(c.class("Pers"), "maxPostSkLvl")?,
    ))) || c.truth(c.bin(
        "<",
        c.get(
            c.get(c.get(me.clone(), "skills")?, &c.text(arg_1.clone()))?,
            "lvl",
        )?,
        c.get(me.clone(), "maxSkLvl")?,
    ))) {
        if (get_num(c, &me, "skillPoint")? > 0.0) {
            {
                let receiver = c.get(c.get(me.clone(), "skills")?, &c.text(arg_1.clone()))?;
                let field = "lvl";
                let old = c.get(receiver.clone(), field)?;
                c.set(receiver, field, c.bin("+", old, N(1.0)))?;
            }
            {
                let receiver = me.clone();
                let field = "skillPoint";
                let old = c.get(receiver.clone(), field)?;
                c.set(receiver, field, c.bin("-", old, N(1.0)))?;
            }
            c.set(
                c.get(c.get(me.clone(), "vis")?, "butOk")?,
                "visible",
                B(true),
            )?;
        } else {
            c.call(
                c.get(c.get(c.class("World"), "w")?, "gui")?,
                "infoText",
                vec![s("noSkillPoint")],
            )?;
        }
    }
    Ok(U)
}

// @as3 ported fe.inter.PipPageStat.showBottext | Rust implementation with shared game objects.
pub(super) fn pip_page_stat_show_bottext(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_1 = c.coerce(Null, "String");
    c.set(c.get(c.get(me.clone(), "vis")?, "bottext")?, "text", s(""))?;
    if c.equal(c.get(me.clone(), "page2")?, N(1.0)) {
        c.set(
            c.get(c.get(me.clone(), "vis")?, "bottext")?,
            "htmlText",
            c.bin(
                "+",
                c.bin(
                    "+",
                    c.call(c.class("Res"), "pipText", vec![s("tgame")])?,
                    s(": "),
                ),
                c.call(
                    c.get(c.get(c.class("World"), "w")?, "game")?,
                    "gameTime",
                    vec![],
                )?,
            ),
        )?;
    }
    if c.equal(c.get(me.clone(), "page2")?, N(2.0)) {
        c.set(
            c.get(c.get(me.clone(), "vis")?, "bottext")?,
            "htmlText",
            c.bin(
                "+",
                c.bin(
                    "+",
                    c.call(c.class("Res"), "pipText", vec![s("skillpoint")])?,
                    s(": "),
                ),
                c.call(
                    c.class("PipPage"),
                    "pink",
                    vec![c.get(me.clone(), "skillPoint")?],
                )?,
            ),
        )?;
    }
    if c.equal(c.get(me.clone(), "page2")?, N(3.0)) {
        c.set(
            c.get(c.get(me.clone(), "vis")?, "bottext")?,
            "htmlText",
            c.bin(
                "+",
                c.bin(
                    "+",
                    c.call(c.class("Res"), "pipText", vec![s("perkpoint")])?,
                    s(": "),
                ),
                c.call(
                    c.class("PipPage"),
                    "pink",
                    vec![c.get(me.clone(), "perkPoint")?],
                )?,
            ),
        )?;
    }
    if c.equal(c.get(me.clone(), "page2")?, N(6.0)) {
        if c.equal(c.get(me.clone(), "selectedPerk")?, s("")) {
            c.set(
                c.get(c.get(me.clone(), "vis")?, "bottext")?,
                "htmlText",
                c.call(c.class("Res"), "pipText", vec![s("chooseperk")])?,
            )?;
        } else {
            c.set(
                c.get(c.get(me.clone(), "vis")?, "bottext")?,
                "htmlText",
                c.call(
                    c.class("PipPage"),
                    "pink",
                    vec![c.call(
                        c.class("Res"),
                        "txt",
                        vec![s("e"), c.get(me.clone(), "selectedPerk")?],
                    )?],
                )?,
            )?;
        }
    }
    if (c.equal(c.get(me.clone(), "page2")?, N(5.0))
        && !c.equal(c.get(me.clone(), "infoItemId")?, s("")))
    {
        value_1 = s("");
        if c.equal(c.get(me.clone(), "infoItemId")?, s("hp")) {
            c.set(
                c.get(c.get(me.clone(), "vis")?, "bottext")?,
                "htmlText",
                c.bin(
                    "+",
                    c.bin(
                        "+",
                        c.call(c.class("Res"), "pipText", vec![s("healpotions")])?,
                        s(": "),
                    ),
                    c.call(
                        c.class("PipPage"),
                        "yel",
                        vec![c.bin(
                            "+",
                            c.bin(
                                "+",
                                c.get(
                                    c.get(
                                        c.get(c.get(me.clone(), "inv")?, "items")?,
                                        &c.text(s("pot1")),
                                    )?,
                                    "kol",
                                )?,
                                c.get(
                                    c.get(
                                        c.get(c.get(me.clone(), "inv")?, "items")?,
                                        &c.text(s("pot2")),
                                    )?,
                                    "kol",
                                )?,
                            ),
                            c.get(
                                c.get(
                                    c.get(c.get(me.clone(), "inv")?, "items")?,
                                    &c.text(s("pot3")),
                                )?,
                                "kol",
                            )?,
                        )],
                    )?,
                ),
            )?;
        } else {
            if c.equal(c.get(me.clone(), "infoItemId")?, s("rad")) {
                value_1 = s("antiradin");
            } else {
                if c.equal(c.get(me.clone(), "infoItemId")?, s("cut")) {
                    value_1 = s("pot0");
                } else {
                    if c.equal(c.get(me.clone(), "infoItemId")?, s("poison")) {
                        value_1 = s("antidote");
                    } else {
                        if c.equal(
                            c.call(
                                c.get(me.clone(), "infoItemId")?,
                                "substr",
                                vec![N(0.0), N(9.0)],
                            )?,
                            s("statBlood"),
                        ) {
                            value_1 = s("bloodpak");
                        } else {
                            if c.equal(
                                c.call(
                                    c.get(me.clone(), "infoItemId")?,
                                    "substr",
                                    vec![N(0.0), N(8.0)],
                                )?,
                                s("statMana"),
                            ) {
                                c.set(
                                    c.get(c.get(me.clone(), "vis")?, "bottext")?,
                                    "htmlText",
                                    c.bin(
                                        "+",
                                        c.bin(
                                            "+",
                                            c.call(
                                                c.class("Res"),
                                                "txt",
                                                vec![s("i"), s("potm1")],
                                            )?,
                                            s(": "),
                                        ),
                                        c.call(
                                            c.class("PipPage"),
                                            "yel",
                                            vec![c.bin(
                                                "+",
                                                c.bin(
                                                    "+",
                                                    c.get(
                                                        c.get(
                                                            c.get(
                                                                c.get(me.clone(), "inv")?,
                                                                "items",
                                                            )?,
                                                            &c.text(s("potm1")),
                                                        )?,
                                                        "kol",
                                                    )?,
                                                    c.get(
                                                        c.get(
                                                            c.get(
                                                                c.get(me.clone(), "inv")?,
                                                                "items",
                                                            )?,
                                                            &c.text(s("potm2")),
                                                        )?,
                                                        "kol",
                                                    )?,
                                                ),
                                                c.get(
                                                    c.get(
                                                        c.get(c.get(me.clone(), "inv")?, "items")?,
                                                        &c.text(s("potm3")),
                                                    )?,
                                                    "kol",
                                                )?,
                                            )],
                                        )?,
                                    ),
                                )?;
                            } else {
                                if c.equal(c.get(me.clone(), "infoItemId")?, s("phoenix")) {
                                    value_1 = s("radcookie");
                                } else {
                                    if c.equal(
                                        c.call(
                                            c.get(me.clone(), "infoItemId")?,
                                            "substr",
                                            vec![N(0.0), N(8.0)],
                                        )?,
                                        s("statHead"),
                                    ) {
                                        value_1 = c.coerce(
                                            c.call(
                                                c.get(c.get(me.clone(), "gg")?, "invent")?,
                                                "getMed",
                                                vec![N(1.0)],
                                            )?,
                                            "String",
                                        );
                                        if c.equal(value_1.clone(), s("")) {
                                            c.set(
                                                c.get(c.get(me.clone(), "vis")?, "bottext")?,
                                                "text",
                                                s(""),
                                            )?;
                                        }
                                    } else {
                                        if c.equal(
                                            c.call(
                                                c.get(me.clone(), "infoItemId")?,
                                                "substr",
                                                vec![N(0.0), N(8.0)],
                                            )?,
                                            s("statTors"),
                                        ) {
                                            value_1 = c.coerce(
                                                c.call(
                                                    c.get(c.get(me.clone(), "gg")?, "invent")?,
                                                    "getMed",
                                                    vec![N(2.0)],
                                                )?,
                                                "String",
                                            );
                                            if c.equal(value_1.clone(), s("")) {
                                                c.set(
                                                    c.get(c.get(me.clone(), "vis")?, "bottext")?,
                                                    "text",
                                                    s(""),
                                                )?;
                                            }
                                        } else {
                                            if c.equal(
                                                c.call(
                                                    c.get(me.clone(), "infoItemId")?,
                                                    "substr",
                                                    vec![N(0.0), N(8.0)],
                                                )?,
                                                s("statLegs"),
                                            ) {
                                                value_1 = c.coerce(
                                                    c.call(
                                                        c.get(c.get(me.clone(), "gg")?, "invent")?,
                                                        "getMed",
                                                        vec![N(3.0)],
                                                    )?,
                                                    "String",
                                                );
                                                if c.equal(value_1.clone(), s("")) {
                                                    c.set(
                                                        c.get(
                                                            c.get(me.clone(), "vis")?,
                                                            "bottext",
                                                        )?,
                                                        "text",
                                                        s(""),
                                                    )?;
                                                }
                                            } else {
                                                if c.equal(
                                                    c.call(
                                                        c.get(me.clone(), "infoItemId")?,
                                                        "substr",
                                                        vec![N(0.0), N(5.0)],
                                                    )?,
                                                    s("post_"),
                                                ) {
                                                    value_1 = s("detoxin");
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        if !c.equal(value_1.clone(), s("")) {
            c.set(
                c.get(c.get(me.clone(), "vis")?, "bottext")?,
                "htmlText",
                c.bin(
                    "+",
                    c.bin(
                        "+",
                        c.call(c.class("Res"), "txt", vec![s("i"), value_1.clone()])?,
                        s(": "),
                    ),
                    c.call(
                        c.class("PipPage"),
                        "yel",
                        vec![c.get(
                            c.get(
                                c.get(c.get(me.clone(), "inv")?, "items")?,
                                &c.text(value_1.clone()),
                            )?,
                            "kol",
                        )?],
                    )?,
                ),
            )?;
        }
    }
    Ok(U)
}
