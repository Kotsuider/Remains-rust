use super::*;

// @as3 ported fe.inter.GUI.setFavs | Rust implementation with shared game objects.
pub(super) fn gui_set_favs(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut local_mc = Null;
    let mut local_i = N(1.0);
    while c.truth(c.bin(
        "<=",
        local_i.clone(),
        c.bin(
            "+",
            N(get_num(c, &c.class("World"), "kolHK")? * 2.0),
            N(7.0),
        ),
    )) {
        c.tick()?;
        local_mc = c.call(
            c.get(c.get(me.clone(), "vis")?, "fav")?,
            "getChildByName",
            vec![c.bin("+", s("s"), local_i.clone())],
        )?;
        if get_bool(c, &c.get(me.clone(), "arrfav")?, &c.text(local_i.clone()))? {
            c.set(local_mc.clone(), "visible", B(true))?;
            c.set(
                c.get(local_mc.clone(), "nazv")?,
                "text",
                c.get(
                    c.get(c.get(me.clone(), "arrfav")?, &c.text(local_i.clone()))?,
                    "nazv",
                )?,
            )?;
            if !is_nullish(&c.get(
                c.get(c.get(me.clone(), "arrfav")?, &c.text(local_i.clone()))?,
                "ammo",
            )?) {
                c.set(
                    c.get(local_mc.clone(), "ammo")?,
                    "text",
                    c.get(
                        c.get(c.get(me.clone(), "arrfav")?, &c.text(local_i.clone()))?,
                        "ammo",
                    )?,
                )?;
            } else {
                c.set(c.get(local_mc.clone(), "ammo")?, "text", s(""))?;
            }
            if c.truth(c.bin("<=", local_i.clone(), c.get(c.class("World"), "kolHK")?)) {
                c.set(
                    c.get(local_mc.clone(), "fav")?,
                    "text",
                    c.call(
                        c.get(c.get(c.class("World"), "w")?, "ctr")?,
                        "retKey",
                        vec![c.bin(
                            "+",
                            s("keyWeapon"),
                            c.get(
                                c.get(c.get(me.clone(), "arrfav")?, &c.text(local_i.clone()))?,
                                "fav",
                            )?,
                        )],
                    )?,
                )?;
            } else {
                if c.truth(c.bin(
                    "<=",
                    local_i.clone(),
                    c.bin(
                        "+",
                        N(get_num(c, &c.class("World"), "kolHK")? * 2.0),
                        N(4.0),
                    ),
                )) {
                    if c.truth(c.bin(
                        "<=",
                        local_i.clone(),
                        N(get_num(c, &c.class("World"), "kolHK")? * 2.0),
                    )) {
                        c.set(
                            c.get(local_mc.clone(), "fav")?,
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
                                            &c.get(
                                                c.get(me.clone(), "arrfav")?,
                                                &c.text(local_i.clone()),
                                            )?,
                                            "fav",
                                        )? - get_num(c, &c.class("World"), "kolHK")?),
                                    )],
                                )?,
                            ),
                        )?;
                    } else {
                        c.set(
                            c.get(local_mc.clone(), "fav")?,
                            "text",
                            c.call(
                                c.get(c.get(c.class("World"), "w")?, "ctr")?,
                                "retKey",
                                vec![c.bin(
                                    "+",
                                    s("keySpell"),
                                    N(get_num(
                                        c,
                                        &c.get(
                                            c.get(me.clone(), "arrfav")?,
                                            &c.text(local_i.clone()),
                                        )?,
                                        "fav",
                                    )? - (get_num(c, &c.class("World"), "kolHK")? * 2.0)),
                                )],
                            )?,
                        )?;
                    }
                    c.set(
                        local_mc.clone(),
                        "x",
                        N(get_num(c, &me, "screenX")? - 400.0),
                    )?;
                } else {
                    if c.equal(
                        local_i.clone(),
                        c.bin(
                            "+",
                            N(get_num(c, &c.class("World"), "kolHK")? * 2.0),
                            N(5.0),
                        ),
                    ) {
                        c.set(
                            c.get(local_mc.clone(), "fav")?,
                            "text",
                            c.call(
                                c.get(c.get(c.class("World"), "w")?, "ctr")?,
                                "retKey",
                                vec![s("keyGrenad")],
                            )?,
                        )?;
                    } else {
                        if c.equal(
                            local_i.clone(),
                            c.bin(
                                "+",
                                N(get_num(c, &c.class("World"), "kolHK")? * 2.0),
                                N(6.0),
                            ),
                        ) {
                            c.set(
                                c.get(local_mc.clone(), "fav")?,
                                "text",
                                c.call(
                                    c.get(c.get(c.class("World"), "w")?, "ctr")?,
                                    "retKey",
                                    vec![s("keyMagic")],
                                )?,
                            )?;
                        } else {
                            if c.equal(
                                local_i.clone(),
                                c.bin(
                                    "+",
                                    N(get_num(c, &c.class("World"), "kolHK")? * 2.0),
                                    N(7.0),
                                ),
                            ) {
                                c.set(
                                    c.get(local_mc.clone(), "fav")?,
                                    "text",
                                    c.call(
                                        c.get(c.get(c.class("World"), "w")?, "ctr")?,
                                        "retKey",
                                        vec![s("keyDef")],
                                    )?,
                                )?;
                            }
                        }
                    }
                }
            }
            match (|| -> Result<()> {
                c.call(
                    c.get(local_mc.clone(), "trol")?,
                    "gotoAndStop",
                    vec![c.bin(
                        "+",
                        s("w"),
                        c.get(
                            c.get(c.get(me.clone(), "arrfav")?, &c.text(local_i.clone()))?,
                            "skill",
                        )?,
                    )],
                )?;
                Ok(())
            })() {
                Ok(()) => {}
                Err(Flow::Error(_)) => {
                    c.call(
                        c.get(local_mc.clone(), "trol")?,
                        "gotoAndStop",
                        vec![N(1.0)],
                    )?;
                }
                Err(other) => return Err(other),
            }
        } else {
            c.set(local_mc.clone(), "visible", B(false))?;
        }
        local_i = c.bin("+", local_i.clone(), N(1.0));
    }
    Ok(U)
}

// @as3 ported fe.inter.GUI.setSelector | Rust implementation with shared game objects.
pub(super) fn gui_set_selector(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut local_mc = Null;
    if (is_nullish(&c.get(me.clone(), "arr")?)
        || c.equal(c.get(c.get(me.clone(), "arr")?, "length")?, N(0.0)))
    {
        return Ok(U);
    }
    let mut local_n = N(f64::from(to_i32(c.num(N(get_num(c, &me, "wSelN")? - 3.0)))));
    if (c.num(local_n.clone()) < 0.0) {
        local_n = N(f64::from(to_i32(c.num(c.bin(
            "+",
            local_n.clone(),
            c.get(c.get(me.clone(), "arr")?, "length")?,
        )))));
    }
    if (c.num(local_n.clone()) < 0.0) {
        local_n = N(f64::from(to_i32(c.num(c.bin(
            "+",
            local_n.clone(),
            c.get(c.get(me.clone(), "arr")?, "length")?,
        )))));
    }
    let mut local_i = N(1.0);
    while (c.num(local_i.clone()) <= 7.0) {
        c.tick()?;
        local_mc = c.call(
            c.get(c.get(me.clone(), "vis")?, "selector")?,
            "getChildByName",
            vec![c.bin("+", s("s"), local_i.clone())],
        )?;
        if (c.equal(c.get(me.clone(), "selMode")?, N(1.0))
            && (c.equal(local_i.clone(), N(1.0)) || c.equal(local_i.clone(), N(7.0))))
        {
            c.set(local_mc.clone(), "visible", B(false))?;
        } else {
            c.set(local_mc.clone(), "visible", B(true))?;
        }
        c.set(
            c.get(local_mc.clone(), "nazv")?,
            "text",
            c.get(
                c.get(c.get(me.clone(), "arr")?, &c.text(local_n.clone()))?,
                "nazv",
            )?,
        )?;
        if !is_nullish(&c.get(
            c.get(c.get(me.clone(), "arr")?, &c.text(local_n.clone()))?,
            "ammo",
        )?) {
            c.set(
                c.get(local_mc.clone(), "ammo")?,
                "text",
                c.get(
                    c.get(c.get(me.clone(), "arr")?, &c.text(local_n.clone()))?,
                    "ammo",
                )?,
            )?;
        } else {
            c.set(c.get(local_mc.clone(), "ammo")?, "text", s(""))?;
        }
        if (c.truth(c.bin(
            ">",
            c.get(
                c.get(c.get(me.clone(), "arr")?, &c.text(local_n.clone()))?,
                "fav",
            )?,
            c.get(c.class("World"), "kolHK")?,
        )) && c.truth(c.bin(
            "<=",
            c.get(
                c.get(c.get(me.clone(), "arr")?, &c.text(local_n.clone()))?,
                "fav",
            )?,
            N(get_num(c, &c.class("World"), "kolHK")? * 2.0),
        ))) {
            c.set(
                c.get(local_mc.clone(), "fav")?,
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
                                &c.get(c.get(me.clone(), "arr")?, &c.text(local_n.clone()))?,
                                "fav",
                            )? - get_num(c, &c.class("World"), "kolHK")?),
                        )],
                    )?,
                ),
            )?;
        } else {
            if ((get_num(
                c,
                &c.get(c.get(me.clone(), "arr")?, &c.text(local_n.clone()))?,
                "fav",
            )? > 0.0)
                && c.truth(c.bin(
                    "<=",
                    c.get(
                        c.get(c.get(me.clone(), "arr")?, &c.text(local_n.clone()))?,
                        "fav",
                    )?,
                    c.get(c.class("World"), "kolHK")?,
                )))
            {
                c.set(
                    c.get(local_mc.clone(), "fav")?,
                    "text",
                    c.call(
                        c.get(c.get(c.class("World"), "w")?, "ctr")?,
                        "retKey",
                        vec![c.bin(
                            "+",
                            s("keyWeapon"),
                            c.get(
                                c.get(c.get(me.clone(), "arr")?, &c.text(local_n.clone()))?,
                                "fav",
                            )?,
                        )],
                    )?,
                )?;
            } else {
                c.set(c.get(local_mc.clone(), "fav")?, "text", s(""))?;
            }
        }
        match (|| -> Result<()> {
            c.call(
                c.get(local_mc.clone(), "trol")?,
                "gotoAndStop",
                vec![c.bin(
                    "+",
                    s("w"),
                    c.get(
                        c.get(c.get(me.clone(), "arr")?, &c.text(local_n.clone()))?,
                        "skill",
                    )?,
                )],
            )?;
            Ok(())
        })() {
            Ok(()) => {}
            Err(Flow::Error(_)) => {
                c.call(
                    c.get(local_mc.clone(), "trol")?,
                    "gotoAndStop",
                    vec![N(1.0)],
                )?;
            }
            Err(other) => return Err(other),
        }
        local_n = N(f64::from(to_i32(c.num(c.bin(
            "+",
            local_n.clone(),
            N(1.0),
        )))));
        if c.truth(c.bin(
            ">=",
            local_n.clone(),
            c.get(c.get(me.clone(), "arr")?, "length")?,
        )) {
            local_n = N(f64::from(to_i32(c.num(c.bin(
                "-",
                local_n.clone(),
                c.get(c.get(me.clone(), "arr")?, "length")?,
            )))));
        }
        local_i = c.bin("+", local_i.clone(), N(1.0));
    }
    Ok(U)
}

// @as3 ported fe.inter.GUI.setWeapon | Rust implementation with shared game objects.
pub(super) fn gui_set_weapon(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_1 = c.coerce(Null, "String");
    let mut value_2 = Null;
    let mut value_3 = U;
    let mut value_4 = U;
    if get_bool(c, &c.get(me.clone(), "gg")?, "currentWeapon")? {
        value_2 = c.get(c.get(me.clone(), "gg")?, "currentWeapon")?;
        value_3 = c.call(
            c.class("Math"),
            "round",
            vec![N((get_num(c, &value_2, "hp")?
                / get_num(c, &value_2, "maxhp")?)
                * 100.0)],
        )?;
        value_4 = s("");
        if (c.num(value_3.clone()) <= 0.0) {
            value_3 = N(0.0);
            value_4 = N(5.0);
        } else {
            if (c.num(value_3.clone()) < 20.0) {
                value_4 = N(3.0);
            } else {
                if (c.num(value_3.clone()) < 50.0) {
                    value_4 = N(2.0);
                }
            }
        }
        if c.equal(c.call(value_2.clone(), "avail", vec![])?, N(-c.num(N(1.0)))) {
            value_4 = N(5.0);
        }
        value_1 = c.coerce(
            c.bin(
                "+",
                c.bin(
                    "+",
                    c.bin("+", s("<span class = 'r"), value_4.clone()),
                    s("'>"),
                ),
                c.get(value_2.clone(), "nazv")?,
            ),
            "String",
        );
        if (!c.equal(c.get(value_2.clone(), "tip")?, N(0.0))
            && (get_num(c, &value_2, "tip")? < 4.0))
        {
            value_1 = c.coerce(
                c.bin(
                    "+",
                    value_1.clone(),
                    c.bin("+", c.bin("+", s(" ("), value_3.clone()), s("%)")),
                ),
                "String",
            );
        }
        value_1 = c.coerce(c.bin("+", value_1.clone(), s("</span>")), "String");
        c.set(c.get(me.clone(), "weapon")?, "htmlText", value_1.clone())?;
        c.set(
            c.get(c.get(me.clone(), "vis")?, "textWeapon")?,
            "x",
            c.bin(
                "+",
                N(20.0),
                c.get(c.get(me.clone(), "weapon")?, "textWidth")?,
            ),
        )?;
        if (!c.equal(c.get(value_2.clone(), "ammo")?, s(""))
            && !c.equal(c.get(value_2.clone(), "tip")?, N(4.0)))
        {
            c.set(
                c.get(me.clone(), "ammo")?,
                "text",
                c.get(
                    c.get(
                        c.get(c.get(c.get(c.class("World"), "w")?, "invent")?, "items")?,
                        &c.text(c.get(value_2.clone(), "ammo")?),
                    )?,
                    "nazv",
                )?,
            )?;
        } else {
            if c.equal(c.get(value_2.clone(), "id")?, s("paint")) {
                c.set(
                    c.get(me.clone(), "ammo")?,
                    "text",
                    c.get(c.cast(value_2.clone(), "WPaint", false), "paintNazv")?,
                )?;
            } else {
                c.set(c.get(me.clone(), "ammo")?, "text", s(""))?;
            }
        }
    } else {
        c.set(c.get(me.clone(), "ammo")?, "text", s(""))?;
        c.set(c.get(me.clone(), "weapon")?, "htmlText", s(""))?;
    }
    c.call(me.clone(), "setHolder", vec![])?;
    Ok(U)
}

// @as3 ported fe.inter.GUI.setVisibility | Rust implementation with shared game objects.
pub(super) fn gui_set_visibility(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if ((get_bool(c, &c.get(c.get(c.class("World"), "w")?, "pip")?, "active")?
        || !(get_bool(c, &c.get(me.clone(), "gg")?, "showObsInd")?))
        || (get_num(c, &c.get(me.clone(), "gg")?, "obs")? < 3.0))
    {
        c.set(
            c.get(c.get(me.clone(), "vis")?, "visibility")?,
            "visible",
            B(false),
        )?;
    } else {
        c.set(
            c.get(c.get(me.clone(), "vis")?, "visibility")?,
            "visible",
            B(true),
        )?;
        c.call(
            c.get(c.get(me.clone(), "vis")?, "visibility")?,
            "gotoAndStop",
            vec![N((c.num(c.bin(
                "+",
                N((get_num(c, &c.get(me.clone(), "gg")?, "obs")?
                    / get_num(c, &c.get(me.clone(), "gg")?, "maxObs")?)
                    * 40.0),
                N(1.0),
            )))
            .floor())],
        )?;
        c.call(
            c.get(c.get(c.class("World"), "w")?, "cam")?,
            "setKoord",
            vec![
                c.get(c.get(me.clone(), "vis")?, "visibility")?,
                c.get(c.get(me.clone(), "gg")?, "X")?,
                N(get_num(c, &c.get(me.clone(), "gg")?, "Y")? - 80.0),
            ],
        )?;
    }
    Ok(U)
}

// @as3 ported fe.inter.GUI.setMana | Rust implementation with shared game objects.
pub(super) fn gui_set_mana(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if (get_num(c, &c.get(me.clone(), "gg")?, "mana")? < 10.0) {
        c.set(
            c.get(me.clone(), "mana")?,
            "text",
            c.get(me.clone(), "txtMagiaOver")?,
        )?;
    } else {
        if (((get_num(c, &c.get(me.clone(), "gg")?, "mana")? < 995.0)
            || (get_num(c, &c.get(me.clone(), "gg")?, "t_culd")? > 0.0))
            || (get_bool(c, &c.get(me.clone(), "gg")?, "currentSpell")?
                && (get_num(
                    c,
                    &c.get(c.get(me.clone(), "gg")?, "currentSpell")?,
                    "t_culd",
                )? > 0.0)))
        {
            c.set(
                c.get(me.clone(), "mana")?,
                "text",
                c.bin(
                    "+",
                    c.bin(
                        "+",
                        c.bin("+", c.get(me.clone(), "txtMagia")?, s(" ")),
                        c.call(
                            c.class("Math"),
                            "round",
                            vec![N(get_num(c, &c.get(me.clone(), "gg")?, "mana")? / 10.0)],
                        )?,
                    ),
                    s("%"),
                ),
            )?;
        } else {
            c.set(c.get(me.clone(), "mana")?, "text", s(""))?;
        }
    }
    c.set(
        c.get(c.get(c.get(me.clone(), "vis")?, "manaBar")?, "mana")?,
        "scaleX",
        N(
            (get_num(c, &c.get(c.get(me.clone(), "gg")?, "pers")?, "manaHP")?
                / get_num(c, &c.get(c.get(me.clone(), "gg")?, "pers")?, "inMaxMana")?),
        ),
    )?;
    if (get_bool(c, &c.get(me.clone(), "gg")?, "teleObj")?
        && (get_num(c, &c.get(c.get(me.clone(), "gg")?, "teleObj")?, "massa")? > 0.1))
    {
        c.call(
            c.get(me.clone(), "mana")?,
            "appendText",
            vec![c.bin(
                "+",
                c.bin(
                    "+",
                    s(" "),
                    c.call(
                        c.class("Math"),
                        "round",
                        vec![N(get_num(
                            c,
                            &c.get(c.get(me.clone(), "gg")?, "teleObj")?,
                            "massa",
                        )? * 50.0)],
                    )?,
                ),
                s("kg"),
            )],
        )?;
    }
    if c.truth(c.bin(
        "<",
        c.get(c.get(me.clone(), "gg")?, "dmana")?,
        N(-c.num(N(5.0))),
    )) {
        c.call(
            c.get(me.clone(), "mana")?,
            "appendText",
            vec![c.bin(
                "+",
                c.bin("+", s(" ("), c.get(me.clone(), "txtHeavy")?),
                s(")"),
            )],
        )?;
    }
    if (get_num(c, &c.get(me.clone(), "gg")?, "h2o")? < 500.0) {
        if !c.equal(c.get(c.get(me.clone(), "mana")?, "text")?, s("")) {
            {
                let receiver = c.get(me.clone(), "mana")?;
                let field = "text";
                let old = c.get(receiver.clone(), field)?;
                c.set(receiver, field, c.bin("+", old, s("\n")))?;
            }
        }
        if (get_num(c, &c.get(me.clone(), "gg")?, "h2o")? < 10.0) {
            {
                let receiver = c.get(me.clone(), "mana")?;
                let field = "text";
                let old = c.get(receiver.clone(), field)?;
                c.set(
                    receiver,
                    field,
                    c.bin("+", old, c.get(me.clone(), "txtH2oOver")?),
                )?;
            }
        } else {
            {
                let receiver = c.get(me.clone(), "mana")?;
                let field = "text";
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
                                c.bin("+", c.get(me.clone(), "txtH2o")?, s(" ")),
                                c.call(
                                    c.class("Math"),
                                    "round",
                                    vec![N(get_num(c, &c.get(me.clone(), "gg")?, "h2o")? / 10.0)],
                                )?,
                            ),
                            s("%"),
                        ),
                    ),
                )?;
            }
        }
    }
    if ((get_num(c, &c.get(me.clone(), "gg")?, "stam")? < 500.0)
        || (get_bool(c, &c.get(c.class("World"), "w")?, "testBattle")?
            && (get_num(c, &c.get(me.clone(), "gg")?, "stam")? < 980.0)))
    {
        if !c.equal(c.get(c.get(me.clone(), "mana")?, "text")?, s("")) {
            {
                let receiver = c.get(me.clone(), "mana")?;
                let field = "text";
                let old = c.get(receiver.clone(), field)?;
                c.set(receiver, field, c.bin("+", old, s("\n")))?;
            }
        }
        if (get_num(c, &c.get(me.clone(), "gg")?, "stam")? < 10.0) {
            {
                let receiver = c.get(me.clone(), "mana")?;
                let field = "text";
                let old = c.get(receiver.clone(), field)?;
                c.set(
                    receiver,
                    field,
                    c.bin(
                        "+",
                        old,
                        c.bin("+", c.get(me.clone(), "txtStam")?, s(" 0%")),
                    ),
                )?;
            }
        } else {
            {
                let receiver = c.get(me.clone(), "mana")?;
                let field = "text";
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
                                c.bin("+", c.get(me.clone(), "txtStam")?, s(" ")),
                                c.call(
                                    c.class("Math"),
                                    "round",
                                    vec![N(get_num(c, &c.get(me.clone(), "gg")?, "stam")? / 10.0)],
                                )?,
                            ),
                            s("%"),
                        ),
                    ),
                )?;
            }
        }
    }
    if (get_bool(c, &c.get(me.clone(), "gg")?, "currentArmor")?
        && c.truth(c.bin(
            "<",
            c.get(c.get(c.get(me.clone(), "gg")?, "currentArmor")?, "mana")?,
            c.get(c.get(c.get(me.clone(), "gg")?, "currentArmor")?, "maxmana")?,
        )))
    {
        if !c.equal(c.get(c.get(me.clone(), "mana")?, "text")?, s("")) {
            {
                let receiver = c.get(me.clone(), "mana")?;
                let field = "text";
                let old = c.get(receiver.clone(), field)?;
                c.set(receiver, field, c.bin("+", old, s("\n")))?;
            }
        }
        {
            let receiver = c.get(me.clone(), "mana")?;
            let field = "text";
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
                            c.bin("+", c.get(me.clone(), "txtArmorMana")?, s(" ")),
                            c.call(
                                c.class("Math"),
                                "round",
                                vec![N((get_num(
                                    c,
                                    &c.get(c.get(me.clone(), "gg")?, "currentArmor")?,
                                    "mana",
                                )? / get_num(
                                    c,
                                    &c.get(c.get(me.clone(), "gg")?, "currentArmor")?,
                                    "maxmana",
                                )?) * 100.0)],
                            )?,
                        ),
                        s("%"),
                    ),
                ),
            )?;
        }
    }
    if ((get_num(c, &c.get(me.clone(), "gg")?, "t_culd")? > 0.0)
        || (get_bool(c, &c.get(me.clone(), "gg")?, "currentSpell")?
            && (get_num(
                c,
                &c.get(c.get(me.clone(), "gg")?, "currentSpell")?,
                "t_culd",
            )? > 0.0)))
    {
        c.set(c.get(me.clone(), "mana")?, "alpha", N(0.6))?;
    } else {
        c.set(c.get(me.clone(), "mana")?, "alpha", N(1.0))?;
    }
    c.call(me.clone(), "setOtstup", vec![])?;
    Ok(U)
}

// @as3 ported fe.inter.GUI.setPet | Rust implementation with shared game objects.
pub(super) fn gui_set_pet(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if get_bool(c, &c.get(me.clone(), "gg")?, "pet")? {
        c.set(c.get(me.clone(), "pet")?, "visible", B(true))?;
        if (get_num(c, &c.get(c.get(me.clone(), "gg")?, "pet")?, "hp")? > 0.0) {
            c.set(c.get(c.get(me.clone(), "pet")?, "hp")?, "visible", B(true))?;
            c.set(
                c.get(c.get(me.clone(), "pet")?, "hp")?,
                "scaleX",
                N(get_num(c, &c.get(c.get(me.clone(), "gg")?, "pet")?, "hp")?
                    / get_num(c, &c.get(c.get(me.clone(), "gg")?, "pet")?, "maxhp")?),
            )?;
        } else {
            c.set(c.get(c.get(me.clone(), "pet")?, "hp")?, "visible", B(false))?;
        }
        if (get_num(c, &c.get(me.clone(), "gg")?, "noPet")? > 0.0) {
            c.set(
                c.get(c.get(me.clone(), "pet")?, "txt")?,
                "text",
                N((get_num(c, &c.get(me.clone(), "gg")?, "noPet")?
                    / get_num(c, &c.class("World"), "fps")?)
                .floor()),
            )?;
        } else {
            c.set(c.get(c.get(me.clone(), "pet")?, "txt")?, "text", s(""))?;
        }
        c.set(
            c.get(c.get(me.clone(), "pet")?, "ico")?,
            "visible",
            B(c.equal(c.get(c.get(me.clone(), "gg")?, "noPet")?, N(0.0))),
        )?;
    } else {
        c.set(c.get(me.clone(), "pet")?, "visible", B(false))?;
    }
    c.call(me.clone(), "setOtstup", vec![])?;
    Ok(U)
}

// @as3 ported fe.inter.GUI.dif | Rust implementation with shared game objects.
pub(super) fn gui_dif(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(c.num(arg(args, 0)))));
    let arg_2 = N(f64::from(to_i32(c.num(arg(args, 1)))));
    let value_3 = c.call(
        c.get(c.get(c.class("World"), "w")?, "pers")?,
        "getLockTip",
        vec![arg_2.clone()],
    )?;
    let mut value_4 = s("");
    if c.truth(c.bin("<", arg_1.clone(), value_3.clone())) {
        value_4 = c.coerce(c.get(me.clone(), "txtSoft")?, "String");
    } else {
        if c.truth(c.bin(">", arg_1.clone(), c.bin("+", value_3.clone(), N(2.0)))) {
            value_4 = c.coerce(
                c.bin(
                    "+",
                    c.bin(
                        "+",
                        s("<span class = 'warn'>"),
                        c.get(me.clone(), "txtUnreal")?,
                    ),
                    s("</span>"),
                ),
                "String",
            );
        } else {
            if c.truth(c.bin(">", arg_1.clone(), c.bin("+", value_3.clone(), N(1.0)))) {
                value_4 = c.coerce(
                    c.bin(
                        "+",
                        c.bin(
                            "+",
                            s("<span class = 'r3'>"),
                            c.get(me.clone(), "txtVeryHard")?,
                        ),
                        s("</span>"),
                    ),
                    "String",
                );
            } else {
                if c.truth(c.bin(">", arg_1.clone(), value_3.clone())) {
                    value_4 = c.coerce(
                        c.bin(
                            "+",
                            c.bin("+", s("<span class = 'r2'>"), c.get(me.clone(), "txtHard")?),
                            s("</span>"),
                        ),
                        "String",
                    );
                }
            }
        }
    }
    if !c.equal(value_4.clone(), s("")) {
        return Ok(c.coerce(
            c.bin("+", c.bin("+", s("\n ("), value_4.clone()), s(")")),
            "String",
        ));
    }
    Ok(s(""))
}

// @as3 ported fe.inter.GUI.dialText | Rust implementation with shared game objects.
pub(super) fn gui_dial_text(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = args.first().cloned().unwrap_or(Null);
    let arg_2 = N(f64::from(to_i32(
        c.num(args.get(1).cloned().unwrap_or(N(-c.num(N(1.0))))),
    )));
    let arg_3 = B(c.truth(args.get(2).cloned().unwrap_or(B(false))));
    let arg_4 = B(c.truth(args.get(3).cloned().unwrap_or(B(true))));
    let mut local_xml = U;
    let mut local_sar = Null;
    let mut local_sp = c.coerce(Null, "String");
    let local_id = arg_1.clone();
    let local_n = N(f64::from(to_i32(c.num(arg_2.clone()))));
    let _local_down = B(c.truth(arg_3.clone()));
    let local_wait = B(c.truth(arg_4.clone()));
    if is_nullish(&local_id) {
        c.set(
            c.get(me.clone(), "dial")?,
            "visible",
            c.set(c.get(me.clone(), "inform")?, "visible", B(false))?,
        )?;
        c.set(
            c.get(me.clone(), "vis")?,
            "mouseChildren",
            c.set(c.get(me.clone(), "vis")?, "mouseEnabled", B(false))?,
        )?;
        return Ok(B(false));
    }
    if c.truth(c.cast(local_id.clone(), "String", true)) {
        local_xml = c.select(c.get(c.get(c.class("Res"), "d")?, "txt")?, |candidate| {
            Ok(c.truth(B(
                c.equal(c.get(candidate.clone(), "@id")?, local_id.clone())
            )))
        })?;
        if c.equal(c.call(local_xml.clone(), "length", vec![])?, N(0.0)) {
            local_xml = c.select(c.get(c.get(c.class("Res"), "e")?, "txt")?, |candidate| {
                Ok(c.truth(B(
                    c.equal(c.get(candidate.clone(), "@id")?, local_id.clone())
                )))
            })?;
        }
        if c.equal(c.call(local_xml.clone(), "length", vec![])?, N(0.0)) {
            return Ok(B(false));
        }
        local_xml = c.get(c.get(local_xml.clone(), "n")?, &c.text(N(0.0)))?;
        if c.equal(c.call(local_xml.clone(), "length", vec![])?, N(0.0)) {
            return Ok(B(false));
        }
        if (c.num(local_n.clone()) >= 0.0) {
            local_xml = c.get(c.get(local_xml.clone(), "r")?, &c.text(local_n.clone()))?;
            if is_nullish(&local_xml) {
                return Ok(B(false));
            }
        }
        c.call(
            c.get(c.get(c.class("World"), "w")?, "game")?,
            "addNote",
            vec![local_id.clone()],
        )?;
    } else {
        if c.truth(c.cast(local_id.clone(), "XML", true)) {
            local_xml = local_id.clone();
        }
    }
    let mut local_reg = N(f64::from(to_i32(c.num(N(0.0)))));
    if c.truth(c.call(c.get(local_xml.clone(), "@mod")?, "length", vec![])?) {
        local_reg = N(f64::from(to_i32(
            c.num(N(f64::from(to_i32(get_num(c, &local_xml, "@mod")?)))),
        )));
    }
    if c.equal(local_reg.clone(), N(0.0)) {
        c.set(c.get(me.clone(), "dial")?, "visible", B(true))?;
    } else {
        c.set(c.get(me.clone(), "inform")?, "visible", B(true))?;
    }
    let mut local_s = c.coerce(c.call(local_xml.clone(), "toString", vec![])?, "String");
    if (c.truth(local_xml.clone())
        && c.truth(c.call(c.get(local_xml.clone(), "@m")?, "length", vec![])?))
    {
        local_sar = c.call(local_s.clone(), "split", vec![s("|")])?;
        if c.truth(local_sar.clone()) {
            if (get_bool(c, &c.get(c.class("World"), "w")?, "matFilter")?
                && (get_num(c, &local_sar, "length")? > 1.0))
            {
                local_s = c.coerce(c.get(local_sar.clone(), &c.text(N(1.0)))?, "String");
            } else {
                local_s = c.coerce(c.get(local_sar.clone(), &c.text(N(0.0)))?, "String");
            }
        }
    }
    let mut local_i = N(1.0);
    while (c.num(local_i.clone()) <= 5.0) {
        c.tick()?;
        if c.truth(c.call(
            c.call(
                local_xml.clone(),
                "attribute",
                vec![c.bin("+", s("s"), local_i.clone())],
            )?,
            "length",
            vec![],
        )?) {
            local_s = c.coerce(
                c.call(
                    local_s.clone(),
                    "replace",
                    vec![
                        c.bin("+", s("@"), local_i.clone()),
                        c.bin(
                            "+",
                            c.bin(
                                "+",
                                s("<span class='imp'>"),
                                c.call(
                                    c.get(c.get(c.class("World"), "w")?, "ctr")?,
                                    "retKey",
                                    vec![c.call(
                                        local_xml.clone(),
                                        "attribute",
                                        vec![c.bin("+", s("s"), local_i.clone())],
                                    )?],
                                )?,
                            ),
                            s("</span>"),
                        ),
                    ],
                )?,
                "String",
            );
        }
        local_i = c.bin("+", local_i.clone(), N(1.0));
    }
    local_s = c.coerce(
        c.call(
            local_s.clone(),
            "replaceAll",
            vec![s("["), s("<span class='yel'>")],
        )?,
        "String",
    );
    local_s = c.coerce(
        c.call(local_s.clone(), "replaceAll", vec![s("]"), s("</span>")])?,
        "String",
    );
    local_s = c.coerce(
        c.call(local_s.clone(), "stripDialogControls", vec![])?,
        "String",
    );
    local_s = c.coerce(
        c.call(c.class("Res"), "lpName", vec![local_s.clone()])?,
        "String",
    );
    if c.equal(local_reg.clone(), N(0.0)) {
        c.set(c.get(me.clone(), "inform")?, "visible", B(false))?;
        c.call(
            c.get(c.get(me.clone(), "dial")?, "portret")?,
            "gotoAndStop",
            vec![N(1.0)],
        )?;
        if c.truth(c.call(c.get(local_xml.clone(), "@p")?, "length", vec![])?) {
            local_sp = c.coerce(c.get(local_xml.clone(), "@p")?, "String");
            if (c.equal(
                c.call(local_sp.clone(), "substr", vec![N(0.0), N(2.0)])?,
                s("lp"),
            ) && get_bool(c, &c.get(c.class("World"), "w")?, "alicorn")?)
            {
                local_sp = s("lpa");
                local_s = c.coerce(
                    c.bin(
                        "+",
                        c.bin("+", s("<span class='crim'>"), local_s.clone()),
                        s("</span>"),
                    ),
                    "String",
                );
            }
            match (|| -> Result<()> {
                c.call(
                    c.get(c.get(me.clone(), "dial")?, "portret")?,
                    "gotoAndStop",
                    vec![local_sp.clone()],
                )?;
                Ok(())
            })() {
                Ok(()) => {}
                Err(Flow::Error(_)) => {
                    c.call(
                        c.get(c.get(me.clone(), "dial")?, "portret")?,
                        "gotoAndStop",
                        vec![N(1.0)],
                    )?;
                }
                Err(other) => return Err(other),
            }
        }
        if (get_num(c, &local_xml, "@push")? > 0.0) {
            {
                let receiver = c.get(c.get(me.clone(), "dial")?, "txt")?;
                let field = "htmlText";
                let old = c.get(receiver.clone(), field)?;
                c.set(
                    receiver,
                    field,
                    c.bin("+", old, c.bin("+", s("<br>"), local_s.clone())),
                )?;
            }
        } else {
            c.set(
                c.get(c.get(me.clone(), "dial")?, "txt")?,
                "htmlText",
                local_s.clone(),
            )?;
        }
        c.set(
            c.get(c.get(me.clone(), "dial")?, "lmb")?,
            "visible",
            local_wait.clone(),
        )?;
        if c.truth(local_wait.clone()) {
            c.call(c.get(c.get(me.clone(), "dial")?, "lmb")?, "play", vec![])?;
        } else {
            c.call(c.get(c.get(me.clone(), "dial")?, "lmb")?, "stop", vec![])?;
        }
    } else {
        if (c.num(local_reg.clone()) >= 1.0) {
            c.set(c.get(me.clone(), "dial")?, "visible", B(false))?;
            if (get_num(c, &local_xml, "@push")? > 0.0) {
                {
                    let receiver = c.get(c.get(me.clone(), "inform")?, "txt")?;
                    let field = "htmlText";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(
                        receiver,
                        field,
                        c.bin("+", old, c.bin("+", s("<br><br>"), local_s.clone())),
                    )?;
                }
            } else {
                c.set(
                    c.get(c.get(me.clone(), "inform")?, "txt")?,
                    "htmlText",
                    local_s.clone(),
                )?;
            }
            c.set(
                c.get(c.get(me.clone(), "inform")?, "txt")?,
                "scrollV",
                N(0.0),
            )?;
            c.set(
                c.get(c.get(me.clone(), "inform")?, "lmb")?,
                "visible",
                local_wait.clone(),
            )?;
            if c.truth(local_wait.clone()) {
                c.call(c.get(c.get(me.clone(), "inform")?, "lmb")?, "play", vec![])?;
            } else {
                c.call(c.get(c.get(me.clone(), "inform")?, "lmb")?, "stop", vec![])?;
            }
            c.set(
                c.get(c.get(me.clone(), "inform")?, "but0")?,
                "visible",
                B(c.equal(local_reg.clone(), N(2.0))),
            )?;
            if get_bool(c, &c.get(me.clone(), "inform")?, "scText")? {
                c.set(
                    c.get(c.get(me.clone(), "inform")?, "scText")?,
                    "visible",
                    B(false),
                )?;
            }
            if (c.truth(c.bin(
                "<",
                c.get(c.get(c.get(me.clone(), "inform")?, "txt")?, "height")?,
                c.get(c.get(c.get(me.clone(), "inform")?, "txt")?, "textHeight")?,
            )) && get_bool(c, &c.get(me.clone(), "inform")?, "scText")?)
            {
                c.set(
                    c.get(c.get(me.clone(), "inform")?, "scText")?,
                    "maxScrollPosition",
                    c.get(c.get(c.get(me.clone(), "inform")?, "txt")?, "maxScrollV")?,
                )?;
                c.set(
                    c.get(c.get(me.clone(), "inform")?, "scText")?,
                    "visible",
                    B(true),
                )?;
            }
        }
    }
    Ok(B(true))
}

// @as3 ported fe.inter.GUI.impMess | Rust implementation with shared game objects.
pub(super) fn gui_imp_mess(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "String");
    let arg_2 = c.coerce(arg(args, 1), "String");
    let arg_3 = c.coerce(args.get(2).cloned().unwrap_or(s("")), "String");
    let local_ntitle = c.coerce(arg_1.clone(), "String");
    let local_ntext = c.coerce(arg_2.clone(), "String");
    let local_nico = c.coerce(arg_3.clone(), "String");
    c.set(
        c.get(c.get(c.class("World"), "w")?, "ctr")?,
        "active",
        B(false),
    )?;
    c.set(
        c.get(c.get(c.class("World"), "w")?, "ctr")?,
        "keyPressed",
        B(false),
    )?;
    c.call(
        c.get(c.get(me.clone(), "imp")?, "ico")?,
        "gotoAndStop",
        vec![N(1.0)],
    )?;
    if !c.equal(local_nico.clone(), s("")) {
        match (|| -> Result<()> {
            c.call(
                c.get(c.get(me.clone(), "imp")?, "ico")?,
                "gotoAndStop",
                vec![local_nico.clone()],
            )?;
            Ok(())
        })() {
            Ok(()) => {}
            Err(Flow::Error(_)) => {
                c.call(
                    c.get(c.get(me.clone(), "imp")?, "ico")?,
                    "gotoAndStop",
                    vec![N(1.0)],
                )?;
            }
            Err(other) => return Err(other),
        }
    }
    c.set(
        c.get(c.get(me.clone(), "imp")?, "title")?,
        "text",
        local_ntitle.clone(),
    )?;
    c.set(
        c.get(c.get(me.clone(), "imp")?, "txt")?,
        "y",
        c.bin(
            "+",
            c.bin(
                "+",
                c.get(c.get(c.get(me.clone(), "imp")?, "ico")?, "y")?,
                c.get(c.get(c.get(me.clone(), "imp")?, "ico")?, "height")?,
            ),
            N(15.0),
        ),
    )?;
    c.set(
        c.get(c.get(me.clone(), "imp")?, "txt")?,
        "htmlText",
        local_ntext.clone(),
    )?;
    c.set(c.get(me.clone(), "imp")?, "visible", B(true))?;
    c.call(c.class("Snd"), "ps", vec![s("quest")])?;
    c.set(me.clone(), "t_bulb", N(30.0))?;
    c.call(c.get(me.clone(), "gg")?, "stopAnim", vec![])?;
    c.set(me.clone(), "guiPause", B(true))?;
    Ok(U)
}

// @as3 ported fe.inter.GUI.critHP | Rust implementation with shared game objects.
pub(super) fn gui_crit_hp(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call(c.class("Snd"), "ps", vec![s("lowhp")])?;
    if get_bool(c, &c.get(me.clone(), "vis")?, "blood")? {
        c.set(
            c.get(c.get(me.clone(), "vis")?, "blood")?,
            "visible",
            B(true),
        )?;
        c.call(
            c.get(c.get(me.clone(), "vis")?, "blood")?,
            "gotoAndPlay",
            vec![N(1.0)],
        )?;
    }
    Ok(U)
}
