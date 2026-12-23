use super::*;

// @as3 ported fe.inter.PipPage.PipPage | Rust implementation with shared game objects.
pub(super) fn pip_page_pip_page(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let arg_2 = c.coerce(arg(args, 1), "String");
    let mut value_3 = Null;
    let mut value_4 = U;
    c.set(me.clone(), "pip", arg_1.clone())?;
    c.set(me.clone(), "pp", arg_2.clone())?;
    if is_nullish(&c.get(me.clone(), "pageClass")?) {
        c.set(me.clone(), "pageClass", c.class("visPipInv"))?;
    }
    c.set(
        me.clone(),
        "vis",
        c.create(&c.class_name(c.get(me.clone(), "pageClass")?), vec![])?,
    )?;
    c.set(c.get(me.clone(), "vis")?, "x", N(165.0))?;
    c.set(c.get(me.clone(), "vis")?, "y", N(72.0))?;
    c.set(c.get(me.clone(), "vis")?, "visible", B(false))?;
    if get_bool(c, &c.get(me.clone(), "vis")?, "pers")? {
        c.set(
            c.get(c.get(me.clone(), "vis")?, "pers")?,
            "visible",
            B(false),
        )?;
    }
    if get_bool(c, &c.get(me.clone(), "vis")?, "skill")? {
        c.set(
            c.get(c.get(me.clone(), "vis")?, "skill")?,
            "visible",
            B(false),
        )?;
    }
    if get_bool(c, &c.get(me.clone(), "vis")?, "item")? {
        c.set(
            c.get(c.get(me.clone(), "vis")?, "item")?,
            "visible",
            B(false),
        )?;
    }
    c.call(
        c.get(c.get(me.clone(), "pip")?, "vis")?,
        "addChild",
        vec![c.get(me.clone(), "vis")?],
    )?;
    c.call(
        c.get(c.get(me.clone(), "vis")?, "scBar")?,
        "addEventListener",
        vec![
            c.get(c.class("ScrollEvent"), "SCROLL")?,
            c.get(me.clone(), "statScroll")?,
        ],
    )?;
    c.call(
        c.get(me.clone(), "vis")?,
        "addEventListener",
        vec![
            c.get(c.class("MouseEvent"), "MOUSE_WHEEL")?,
            c.get(me.clone(), "onMouseWheel1")?,
        ],
    )?;
    c.set(me.clone(), "statArr", c.array(vec![]))?;
    value_4 = N(-c.num(N(1.0)));
    while c.truth(c.bin("<", value_4.clone(), c.get(me.clone(), "maxrows")?)) {
        c.tick()?;
        value_3 = c.create(&c.class_name(c.get(me.clone(), "itemClass")?), vec![])?;
        c.set(value_3.clone(), "x", N(30.0))?;
        c.set(
            value_3.clone(),
            "y",
            c.bin("+", N(100.0), N(c.num(value_4.clone()) * 30.0)),
        )?;
        if get_bool(c, &value_3, "nazv")? {
            c.call(
                c.class("PipPage"),
                "setStyle",
                vec![c.get(value_3.clone(), "nazv")?],
            )?;
        }
        c.call(c.get(me.clone(), "vis")?, "addChild", vec![value_3.clone()])?;
        if get_bool(c, &value_3, "ramka")? {
            c.set(c.get(value_3.clone(), "ramka")?, "visible", B(false))?;
        }
        if (c.num(value_4.clone()) < 0.0) {
            c.set(c.get(value_3.clone(), "back")?, "visible", B(false))?;
            c.set(me.clone(), "statHead", value_3.clone())?;
        } else {
            if get_bool(c, &me, "isLC")? {
                c.call(
                    value_3.clone(),
                    "addEventListener",
                    vec![
                        c.get(c.class("MouseEvent"), "CLICK")?,
                        c.get(me.clone(), "itemClick")?,
                    ],
                )?;
            }
            if get_bool(c, &me, "isRC")? {
                c.call(
                    value_3.clone(),
                    "addEventListener",
                    vec![
                        c.get(c.class("MouseEvent"), "RIGHT_CLICK")?,
                        c.get(me.clone(), "itemRightClick")?,
                    ],
                )?;
            }
            c.call(
                value_3.clone(),
                "addEventListener",
                vec![
                    c.get(c.class("MouseEvent"), "MOUSE_OVER")?,
                    c.get(me.clone(), "statInfo")?,
                ],
            )?;
            c.call(c.get(me.clone(), "statArr")?, "push", vec![value_3.clone()])?;
        }
        value_4 = c.bin("+", value_4.clone(), N(1.0));
    }
    value_4 = N(1.0);
    while (c.num(value_4.clone()) <= 5.0) {
        c.tick()?;
        value_3 = c.cast(
            c.call(
                c.get(me.clone(), "vis")?,
                "getChildByName",
                vec![c.bin("+", s("but"), value_4.clone())],
            )?,
            "MovieClip",
            false,
        );
        c.call(
            value_3.clone(),
            "addEventListener",
            vec![
                c.get(c.class("MouseEvent"), "CLICK")?,
                c.get(me.clone(), "page2Click")?,
            ],
        )?;
        c.set(
            c.get(value_3.clone(), "text")?,
            "text",
            c.call(
                c.class("Res"),
                "pipText",
                vec![c.bin("+", c.get(me.clone(), "pp")?, value_4.clone())],
            )?,
        )?;
        c.set(c.get(value_3.clone(), "id")?, "text", value_4.clone())?;
        c.set(c.get(value_3.clone(), "id")?, "visible", B(false))?;
        value_4 = c.bin("+", value_4.clone(), N(1.0));
    }
    c.set(
        c.get(c.get(me.clone(), "vis")?, "butOk")?,
        "visible",
        B(false),
    )?;
    c.set(
        c.get(c.get(me.clone(), "vis")?, "butDef")?,
        "visible",
        B(false),
    )?;
    if get_bool(c, &c.get(me.clone(), "vis")?, "cats")? {
        c.set(
            c.get(c.get(me.clone(), "vis")?, "cats")?,
            "visible",
            B(false),
        )?;
    }
    c.call(
        c.class("PipPage"),
        "setStyle",
        vec![c.get(c.get(me.clone(), "vis")?, "info")?],
    )?;
    c.call(
        c.class("PipPage"),
        "setStyle",
        vec![c.get(c.get(me.clone(), "vis")?, "bottext")?],
    )?;
    Ok(U)
}

// @as3 ported fe.inter.PipPage.effStr | Rust implementation with shared game objects.
pub(super) fn pip_page_eff_str(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "String");
    let arg_2 = c.coerce(arg(args, 1), "String");
    let arg_3 = N(f64::from(to_i32(
        c.num(args.get(2).cloned().unwrap_or(N(0.0))),
    )));
    let mut local_dp = U;
    let mut local_lvl = U;
    let mut local_pers = U;
    let mut local_s = c.coerce(Null, "String");
    let mut local_ad = U;
    let mut local_eff = U;
    let mut local_sk = U;
    let mut local_add = U;
    let mut local_req = U;
    let mut local_reqlevel = N(f64::from(to_i32(c.num(N(0.0)))));
    let mut local_s1 = c.coerce(Null, "String");
    let mut local_ok = B(false);
    let local_tip = c.coerce(arg_1.clone(), "String");
    let mut local_id = c.coerce(arg_2.clone(), "String");
    let local_dlvl = N(f64::from(to_i32(c.num(arg_3.clone()))));
    if c.equal(local_tip.clone(), s("item")) {
        local_s = c.coerce(
            c.call(
                c.class("Res"),
                "txt",
                vec![s("i"), local_id.clone(), N(1.0)],
            )?,
            "String",
        );
    } else {
        local_s = c.coerce(
            c.call(
                c.class("Res"),
                "txt",
                vec![s("e"), local_id.clone(), N(1.0)],
            )?,
            "String",
        );
    }
    if c.equal(
        c.call(local_id.clone(), "substr", vec![N(-c.num(N(3.0)))])?,
        s("_ad"),
    ) {
        local_id = c.coerce(
            c.call(
                local_id.clone(),
                "substr",
                vec![N(0.0), N(get_num(c, &local_id, "length")? - 3.0)],
            )?,
            "String",
        );
    }
    local_dp = c.get(c.get(c.class("AllData"), "d")?, &c.text(local_tip.clone()))?;
    if c.equal(c.call(local_dp.clone(), "length", vec![])?, N(0.0)) {
        return Ok(c.coerce(local_s.clone(), "String"));
    }
    local_dp = c.select(local_dp.clone(), |candidate| {
        Ok(c.truth(B(
            c.equal(c.get(candidate.clone(), "@id")?, local_id.clone())
        )))
    })?;
    if c.equal(c.call(local_dp.clone(), "length", vec![])?, N(0.0)) {
        return Ok(c.coerce(local_s.clone(), "String"));
    }
    local_dp = c.get(local_dp.clone(), &c.text(N(0.0)))?;
    local_lvl = N(1.0);
    local_pers = c.get(c.get(c.class("World"), "w")?, "pers")?;
    if c.equal(local_tip.clone(), s("perk")) {
        local_lvl = c.get(
            c.get(local_pers.clone(), "perks")?,
            &c.text(local_id.clone()),
        )?;
        if is_nullish(&local_lvl) {
            local_lvl = N(0.0);
        }
    } else {
        if c.equal(local_tip.clone(), s("skill")) {
            local_lvl = c.call(
                local_pers.clone(),
                "getSkLevel",
                vec![c.get(
                    c.get(local_pers.clone(), "skills")?,
                    &c.text(local_id.clone()),
                )?],
            )?;
        } else {
            if c.equal(c.get(local_dp.clone(), "@him")?, s("2")) {
                local_ad = c.get(
                    c.get(local_pers.clone(), "addictions")?,
                    &c.text(local_id.clone()),
                )?;
                if c.truth(c.bin(">=", local_ad.clone(), c.get(local_pers.clone(), "ad2")?)) {
                    local_lvl = N(2.0);
                }
                if c.truth(c.bin(">=", local_ad.clone(), c.get(local_pers.clone(), "ad3")?)) {
                    local_lvl = N(3.0);
                }
            } else {
                if c.equal(c.get(local_dp.clone(), "@him")?, s("1")) {
                    local_lvl = c.get(local_pers.clone(), "himLevel")?;
                }
            }
        }
    }
    local_lvl = c.bin("+", local_lvl.clone(), local_dlvl.clone());
    if ((c.num(local_lvl.clone()) > 1.0)
        && get_bool(
            c,
            &c.get(local_dp.clone(), "textvar")?,
            &c.text(N(c.num(local_lvl.clone()) - 1.0)),
        )?)
    {
        local_s = c.coerce(
            c.call(
                c.class("PipPage"),
                "addVar",
                vec![
                    local_s.clone(),
                    c.get(
                        c.get(local_dp.clone(), "textvar")?,
                        &c.text(N(c.num(local_lvl.clone()) - 1.0)),
                    )?,
                ],
            )?,
            "String",
        );
    } else {
        if c.truth(c.call(c.get(local_dp.clone(), "textvar")?, "length", vec![])?) {
            local_s = c.coerce(
                c.call(
                    c.class("PipPage"),
                    "addVar",
                    vec![
                        local_s.clone(),
                        c.get(c.get(local_dp.clone(), "textvar")?, &c.text(N(0.0)))?,
                    ],
                )?,
                "String",
            );
        }
    }
    if (c.truth(c.call(c.get(local_dp.clone(), "eff")?, "length", vec![])?)
        && (c.num(local_lvl.clone()) > 0.0))
    {
        local_s = c.coerce(c.bin("+", local_s.clone(), s("<br>")), "String");
        for item in c.items(c.get(local_dp.clone(), "eff")?, true)? {
            local_eff = c.coerce(item, "*");
            local_s = c.coerce(
                c.bin(
                    "+",
                    local_s.clone(),
                    c.bin(
                        "+",
                        c.bin(
                            "+",
                            c.bin(
                                "+",
                                s("<br>"),
                                if c.truth(c.call(
                                    c.get(local_eff.clone(), "@id")?,
                                    "length",
                                    vec![],
                                )?) {
                                    c.call(
                                        c.class("Res"),
                                        "pipText",
                                        vec![c.get(local_eff.clone(), "@id")?],
                                    )?
                                } else {
                                    c.call(c.class("Res"), "pipText", vec![s("refeff")])?
                                },
                            ),
                            s(": "),
                        ),
                        c.call(
                            c.class("PipPage"),
                            "yel",
                            vec![c.call(
                                local_eff.clone(),
                                "attribute",
                                vec![c.bin("+", s("n"), local_lvl.clone())],
                            )?],
                        )?,
                    ),
                ),
                "String",
            );
        }
    }
    if (get_bool(c, &c.get(c.class("World"), "w")?, "hardInv")?
        && c.truth(c.call(c.get(local_dp.clone(), "sk")?, "length", vec![])?))
    {
        local_s = c.coerce(c.bin("+", local_s.clone(), s("<br>")), "String");
        for item in c.items(c.get(local_dp.clone(), "sk")?, true)? {
            local_sk = c.coerce(item, "*");
            if c.equal(c.get(local_sk.clone(), "@tip")?, s("m")) {
                local_add = c.call(c.class("PipPage"), "mass", vec![s("+1")])?;
                if (get_num(c, &local_sk, "@vd")? > 0.0) {
                    local_add = c.bin(
                        "+",
                        c.bin(
                            "+",
                            c.call(
                                c.class("PipPage"),
                                "mass",
                                vec![c.bin("+", s("+"), c.get(local_sk.clone(), "@vd")?)],
                            )?,
                            s(" "),
                        ),
                        c.call(c.class("Res"), "pipText", vec![s("perlevel")])?,
                    );
                }
                if (get_num(c, &local_sk, "@v1")? > 0.0) {
                    local_add = c.call(
                        c.class("PipPage"),
                        "mass",
                        vec![c.bin("+", s("+"), c.get(local_sk.clone(), "@v1")?)],
                    )?;
                }
                local_s = c.coerce(
                    c.bin(
                        "+",
                        local_s.clone(),
                        c.bin(
                            "+",
                            c.bin(
                                "+",
                                c.bin(
                                    "+",
                                    s("<br>"),
                                    c.call(
                                        c.class("Res"),
                                        "pipText",
                                        vec![c.bin(
                                            "+",
                                            s("add_"),
                                            c.get(local_sk.clone(), "@id")?,
                                        )],
                                    )?,
                                ),
                                s(" "),
                            ),
                            local_add.clone(),
                        ),
                    ),
                    "String",
                );
            }
        }
    }
    if c.truth(c.call(c.get(local_dp.clone(), "req")?, "length", vec![])?) {
        local_s = c.coerce(
            c.bin(
                "+",
                local_s.clone(),
                c.bin(
                    "+",
                    s("<br><br>"),
                    c.call(c.class("Res"), "pipText", vec![s("requir")])?,
                ),
            ),
            "String",
        );
        local_lvl = c.bin("-", local_lvl.clone(), N(1.0));
        for item in c.items(c.get(local_dp.clone(), "req")?, true)? {
            local_req = c.coerce(item, "*");
            local_reqlevel = N(f64::from(to_i32(c.num(N(1.0)))));
            if c.truth(c.call(c.get(local_req.clone(), "@lvl")?, "length", vec![])?) {
                local_reqlevel = N(f64::from(to_i32(
                    c.num(N(f64::from(to_i32(get_num(c, &local_req, "@lvl")?)))),
                )));
            }
            if ((c.num(local_lvl.clone()) > 0.0)
                && c.truth(c.call(c.get(local_req.clone(), "@dlvl")?, "length", vec![])?))
            {
                local_reqlevel = N(f64::from(to_i32(c.num(c.bin(
                    "+",
                    local_reqlevel.clone(),
                    N(c.num(local_lvl.clone()) * get_num(c, &local_req, "@dlvl")?),
                )))));
            }
            local_s1 = s("<br>");
            local_ok = B(true);
            if c.equal(c.get(local_req.clone(), "@id")?, s("level")) {
                local_s1 = c.coerce(
                    c.bin(
                        "+",
                        local_s1.clone(),
                        c.call(c.class("Res"), "pipText", vec![s("level")])?,
                    ),
                    "String",
                );
                if c.truth(c.bin(
                    "<",
                    c.get(local_pers.clone(), "level")?,
                    local_reqlevel.clone(),
                )) {
                    local_ok = B(false);
                }
            } else {
                if c.equal(c.get(local_req.clone(), "@id")?, s("guns")) {
                    local_s1 = c.coerce(
                        c.bin(
                            "+",
                            local_s1.clone(),
                            c.bin(
                                "+",
                                c.bin(
                                    "+",
                                    c.bin(
                                        "+",
                                        c.bin(
                                            "+",
                                            c.call(
                                                c.class("Res"),
                                                "txt",
                                                vec![s("e"), s("smallguns")],
                                            )?,
                                            s(" "),
                                        ),
                                        c.call(c.class("Res"), "pipText", vec![s("or")])?,
                                    ),
                                    s(" "),
                                ),
                                c.call(c.class("Res"), "txt", vec![s("e"), s("energy")])?,
                            ),
                        ),
                        "String",
                    );
                    if (c.truth(c.bin(
                        "<",
                        c.call(
                            local_pers.clone(),
                            "getSkLevel",
                            vec![c.get(
                                c.get(local_pers.clone(), "skills")?,
                                &c.text(s("smallguns")),
                            )?],
                        )?,
                        local_reqlevel.clone(),
                    )) && c.truth(c.bin(
                        "<",
                        c.call(
                            local_pers.clone(),
                            "getSkLevel",
                            vec![
                                c.get(c.get(local_pers.clone(), "skills")?, &c.text(s("energy")))?,
                            ],
                        )?,
                        local_reqlevel.clone(),
                    ))) {
                        local_ok = B(false);
                    }
                } else {
                    local_s1 = c.coerce(
                        c.bin(
                            "+",
                            local_s1.clone(),
                            c.call(
                                c.class("Res"),
                                "txt",
                                vec![s("e"), c.get(local_req.clone(), "@id")?],
                            )?,
                        ),
                        "String",
                    );
                    if c.truth(c.bin(
                        "<",
                        c.call(
                            local_pers.clone(),
                            "getSkLevel",
                            vec![c.get(
                                c.get(local_pers.clone(), "skills")?,
                                &c.text(c.get(local_req.clone(), "@id")?),
                            )?],
                        )?,
                        local_reqlevel.clone(),
                    )) {
                        local_ok = B(false);
                    }
                }
            }
            local_s1 = c.coerce(
                c.bin(
                    "+",
                    local_s1.clone(),
                    c.bin("+", s(": "), local_reqlevel.clone()),
                ),
                "String",
            );
            if c.truth(local_ok.clone()) {
                local_s = c.coerce(
                    c.bin(
                        "+",
                        local_s.clone(),
                        c.call(c.class("PipPage"), "yel", vec![local_s1.clone()])?,
                    ),
                    "String",
                );
            } else {
                local_s = c.coerce(
                    c.bin(
                        "+",
                        local_s.clone(),
                        c.call(c.class("PipPage"), "red", vec![local_s1.clone()])?,
                    ),
                    "String",
                );
            }
        }
    }
    Ok(c.coerce(local_s.clone(), "String"))
}

// @as3 ported fe.inter.PipPage.updateLang | Rust implementation with shared game objects.
pub(super) fn pip_page_update_lang(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_2 = U;
    let mut value_1 = N(1.0);
    while (c.num(value_1.clone()) <= 5.0) {
        c.tick()?;
        value_2 = c.cast(
            c.call(
                c.get(me.clone(), "vis")?,
                "getChildByName",
                vec![c.bin("+", s("but"), value_1.clone())],
            )?,
            "MovieClip",
            false,
        );
        c.set(
            c.get(value_2.clone(), "text")?,
            "text",
            c.call(
                c.class("Res"),
                "pipText",
                vec![c.bin("+", c.get(me.clone(), "pp")?, value_1.clone())],
            )?,
        )?;
        value_1 = c.bin("+", value_1.clone(), N(1.0));
    }
    Ok(U)
}

// @as3 ported fe.inter.PipPage.craftInfo | Rust implementation with shared game objects.
pub(super) fn pip_page_craft_info(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "String");
    let mut local_s = c.coerce(Null, "String");
    let mut local_sch = U;
    let mut local_kol = N(f64::from(to_i32(c.num(N(0.0)))));
    let mut local_c = U;
    let local_id = c.coerce(arg_1.clone(), "String");
    local_s = s("\n");
    local_sch = c.select(
        c.get(c.get(c.class("AllData"), "d")?, "item")?,
        |candidate| {
            Ok(c.truth(B(c.equal(
                c.get(candidate.clone(), "@id")?,
                c.bin("+", s("s_"), local_id.clone()),
            ))))
        },
    )?;
    if c.truth(c.call(local_sch.clone(), "length", vec![])?) {
        local_sch = c.get(local_sch.clone(), &c.text(N(0.0)))?;
        local_kol = N(f64::from(to_i32(c.num(N(1.0)))));
        if c.truth(c.call(c.get(local_sch.clone(), "@kol")?, "length", vec![])?) {
            local_kol = N(f64::from(to_i32(
                c.num(N(f64::from(to_i32(get_num(c, &local_sch, "@kol")?)))),
            )));
        }
        if (c.equal(c.get(local_sch.clone(), "@perk")?, s("potmaster"))
            && get_bool(c, &c.get(c.get(me.clone(), "gg")?, "pers")?, "potmaster")?)
        {
            local_kol = N(f64::from(to_i32(c.num(c.bin(
                "*",
                local_kol.clone(),
                N(2.0),
            )))));
        }
        if (c.num(local_kol.clone()) > 1.0) {
            local_s = c.coerce(
                c.bin(
                    "+",
                    local_s.clone(),
                    c.bin(
                        "+",
                        c.bin(
                            "+",
                            c.bin(
                                "+",
                                c.call(c.class("Res"), "pipText", vec![s("crekol")])?,
                                s(": "),
                            ),
                            local_kol.clone(),
                        ),
                        s("\n"),
                    ),
                ),
                "String",
            );
        }
        if (c.truth(c.call(c.get(local_sch.clone(), "@skill")?, "length", vec![])?)
            && c.truth(c.call(c.get(local_sch.clone(), "@lvl")?, "length", vec![])?))
        {
            local_s = c.coerce(
                c.bin(
                    "+",
                    local_s.clone(),
                    c.bin(
                        "+",
                        c.bin(
                            "+",
                            s("\n"),
                            c.call(c.class("Res"), "pipText", vec![s("needskill")])?,
                        ),
                        s(": <span class = '"),
                    ),
                ),
                "String",
            );
            if c.truth(c.bin(
                "<",
                c.call(
                    c.get(c.get(me.clone(), "gg")?, "pers")?,
                    "getSkillLevel",
                    vec![c.get(local_sch.clone(), "@skill")?],
                )?,
                c.get(local_sch.clone(), "@lvl")?,
            )) {
                local_s = c.coerce(c.bin("+", local_s.clone(), s("red")), "String");
            } else {
                local_s = c.coerce(c.bin("+", local_s.clone(), s("pink")), "String");
            }
            local_s = c.coerce(
                c.bin(
                    "+",
                    local_s.clone(),
                    c.bin(
                        "+",
                        c.bin(
                            "+",
                            c.bin(
                                "+",
                                c.bin(
                                    "+",
                                    s("'>"),
                                    c.call(
                                        c.class("Res"),
                                        "txt",
                                        vec![s("e"), c.get(local_sch.clone(), "@skill")?],
                                    )?,
                                ),
                                s(" - "),
                            ),
                            c.get(local_sch.clone(), "@lvl")?,
                        ),
                        s("</span>\n"),
                    ),
                ),
                "String",
            );
        }
        for item in c.items(c.get(local_sch.clone(), "craft")?, true)? {
            local_c = c.coerce(item, "*");
            local_s = c.coerce(
                c.bin(
                    "+",
                    local_s.clone(),
                    c.bin(
                        "+",
                        c.bin(
                            "+",
                            c.bin(
                                "+",
                                c.bin(
                                    "+",
                                    s("\n<span class = 'or'>"),
                                    c.call(
                                        c.class("Res"),
                                        "txt",
                                        vec![s("i"), c.get(local_c.clone(), "@id")?],
                                    )?,
                                ),
                                s(" - "),
                            ),
                            c.get(local_c.clone(), "@kol")?,
                        ),
                        s(" <span "),
                    ),
                ),
                "String",
            );
            if ((!(get_bool(c, &c.get(c.get(c.class("World"), "w")?, "loc")?, "base")?)
                && c.truth(c.bin(
                    ">",
                    c.get(local_c.clone(), "@kol")?,
                    c.get(
                        c.get(
                            c.get(c.get(me.clone(), "inv")?, "items")?,
                            &c.text(c.get(local_c.clone(), "@id")?),
                        )?,
                        "kol",
                    )?,
                )))
                || (get_bool(c, &c.get(c.get(c.class("World"), "w")?, "loc")?, "base")?
                    && c.truth(c.bin(
                        ">",
                        c.get(local_c.clone(), "@kol")?,
                        c.bin(
                            "+",
                            c.get(
                                c.get(
                                    c.get(c.get(me.clone(), "inv")?, "items")?,
                                    &c.text(c.get(local_c.clone(), "@id")?),
                                )?,
                                "kol",
                            )?,
                            c.get(
                                c.get(
                                    c.get(c.get(me.clone(), "inv")?, "items")?,
                                    &c.text(c.get(local_c.clone(), "@id")?),
                                )?,
                                "vault",
                            )?,
                        ),
                    ))))
            {
                local_s = c.coerce(c.bin("+", local_s.clone(), s("class='red'")), "String");
            }
            local_s = c.coerce(
                c.bin(
                    "+",
                    local_s.clone(),
                    c.bin(
                        "+",
                        s(">("),
                        c.get(
                            c.get(
                                c.get(c.get(me.clone(), "inv")?, "items")?,
                                &c.text(c.get(local_c.clone(), "@id")?),
                            )?,
                            "kol",
                        )?,
                    ),
                ),
                "String",
            );
            if (get_bool(c, &c.get(c.get(c.class("World"), "w")?, "loc")?, "base")?
                && (get_num(
                    c,
                    &c.get(
                        c.get(c.get(me.clone(), "inv")?, "items")?,
                        &c.text(c.get(local_c.clone(), "@id")?),
                    )?,
                    "vault",
                )? > 0.0))
            {
                local_s = c.coerce(
                    c.bin(
                        "+",
                        local_s.clone(),
                        c.bin(
                            "+",
                            s(" +"),
                            c.get(
                                c.get(
                                    c.get(c.get(me.clone(), "inv")?, "items")?,
                                    &c.text(c.get(local_c.clone(), "@id")?),
                                )?,
                                "vault",
                            )?,
                        ),
                    ),
                    "String",
                );
            }
            local_s = c.coerce(c.bin("+", local_s.clone(), s(")</span></span>")), "String");
        }
        return Ok(c.coerce(local_s.clone(), "String"));
    }
    Ok(s(""))
}

// @as3 ported fe.inter.PipPage.infoQuest | Rust implementation with shared game objects.
pub(super) fn pip_page_info_quest(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "String");
    let mut value_5 = Null;
    let value_2 = c.get(
        c.get(c.get(c.get(c.class("World"), "w")?, "game")?, "quests")?,
        &c.text(arg_1.clone()),
    )?;
    let mut value_3 = U;
    let mut value_4 = U;
    if is_nullish(&value_2) {
        return Ok(s(""));
    }
    c.set(
        c.get(c.get(me.clone(), "vis")?, "nazv")?,
        "text",
        c.get(value_2.clone(), "nazv")?,
    )?;
    value_3 = c.coerce(c.get(value_2.clone(), "info")?, "String");
    if get_bool(c, &value_2, "empl")? {
        value_3 = c.coerce(
            c.bin(
                "+",
                value_3.clone(),
                c.bin(
                    "+",
                    s("<br><br>"),
                    c.call(
                        c.class("Res"),
                        "txt",
                        vec![s("u"), c.get(value_2.clone(), "empl")?],
                    )?,
                ),
            ),
            "String",
        );
    }
    value_3 = c.coerce(c.bin("+", value_3.clone(), s("\n")), "String");
    value_4 = N(f64::from(to_i32(c.num(N(1.0)))));
    for item in c.items(c.get(value_2.clone(), "subs")?, true)? {
        value_5 = c.coerce(item, "Quest");
        if !(get_bool(c, &value_5, "invis")? && (get_num(c, &value_5, "state")? < 2.0)) {
            value_3 = c.coerce(c.bin("+", value_3.clone(), s("\n")), "String");
            if c.equal(c.get(value_5.clone(), "state")?, N(2.0)) {
                value_3 = c.coerce(
                    c.bin("+", value_3.clone(), s("<span class = 'dark'>")),
                    "String",
                );
            }
            value_3 = c.coerce(
                c.bin(
                    "+",
                    value_3.clone(),
                    c.bin(
                        "+",
                        c.call(
                            c.class("PipPage"),
                            "yel",
                            vec![c.bin("+", value_4.clone(), s("."))],
                        )?,
                        s(" "),
                    ),
                ),
                "String",
            );
            if ((get_bool(c, &value_5, "hidden")? && (get_num(c, &value_5, "state")? < 2.0))
                && (get_num(c, &value_5, "est")? <= 0.0))
            {
                value_3 = c.coerce(c.bin("+", value_3.clone(), s("?????")), "String");
            } else {
                value_3 = c.coerce(
                    c.bin("+", value_3.clone(), c.get(value_5.clone(), "nazv")?),
                    "String",
                );
            }
            if (get_bool(c, &value_5, "collect")?
                && c.equal(c.get(value_5.clone(), "colTip")?, N(0.0)))
            {
                if get_bool(c, &value_5, "give")? {
                    value_3 = c.coerce(
                        c.bin(
                            "+",
                            value_3.clone(),
                            c.bin(
                                "+",
                                c.bin(
                                    "+",
                                    s(" ("),
                                    c.call(
                                        c.class("PipPage"),
                                        "yel",
                                        vec![c.bin(
                                            "+",
                                            c.bin("+", c.get(value_5.clone(), "gived")?, s("/")),
                                            c.get(value_5.clone(), "kol")?,
                                        )],
                                    )?,
                                ),
                                s(")"),
                            ),
                        ),
                        "String",
                    );
                    if ((get_num(c, &value_5, "est")? > 0.0)
                        && (get_num(c, &value_5, "state")? < 2.0))
                    {
                        value_3 = c.coerce(
                            c.bin(
                                "+",
                                value_3.clone(),
                                c.bin(
                                    "+",
                                    c.bin(
                                        "+",
                                        s(" ("),
                                        c.call(
                                            c.class("PipPage"),
                                            "yel",
                                            vec![c.bin(
                                                "+",
                                                s("+"),
                                                c.get(value_5.clone(), "est")?,
                                            )],
                                        )?,
                                    ),
                                    s(")"),
                                ),
                            ),
                            "String",
                        );
                    }
                } else {
                    value_3 = c.coerce(
                        c.bin(
                            "+",
                            value_3.clone(),
                            c.bin(
                                "+",
                                c.bin(
                                    "+",
                                    s(" ("),
                                    c.call(
                                        c.class("PipPage"),
                                        "yel",
                                        vec![c.bin(
                                            "+",
                                            c.bin("+", c.get(value_5.clone(), "est")?, s("/")),
                                            c.get(value_5.clone(), "kol")?,
                                        )],
                                    )?,
                                ),
                                s(")"),
                            ),
                        ),
                        "String",
                    );
                }
            }
            if get_bool(c, &value_5, "nn")? {
                value_3 = c.coerce(
                    c.bin(
                        "+",
                        value_3.clone(),
                        c.bin(
                            "+",
                            c.bin(
                                "+",
                                s(" ("),
                                c.call(c.class("Res"), "pipText", vec![s("nn")])?,
                            ),
                            s(")"),
                        ),
                    ),
                    "String",
                );
            }
            if c.equal(c.get(value_5.clone(), "state")?, N(2.0)) {
                value_3 = c.coerce(c.bin("+", value_3.clone(), s("</span>")), "String");
            }
            value_4 = N(f64::from(to_i32(c.num(c.bin(
                "+",
                value_4.clone(),
                N(1.0),
            )))));
        }
    }
    Ok(c.coerce(value_3.clone(), "String"))
}

// @as3 ported fe.inter.PipPage.factor | Rust implementation with shared game objects.
pub(super) fn pip_page_factor(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "String");
    let mut local_s1 = c.coerce(Null, "String");
    let mut local_xml = U;
    let mut local_obj = U;
    let local_id = c.coerce(arg_1.clone(), "String");
    let mut local_s = s("");
    let mut local_ok = B(false);
    if c.truth(c.cast(
        c.get(
            c.get(c.get(c.get(c.class("World"), "w")?, "pers")?, "factor")?,
            &c.text(local_id.clone()),
        )?,
        "Array",
        true,
    )) {
        local_xml = c.select(
            c.get(c.get(c.class("AllData"), "d")?, "param")?,
            |candidate| Ok(c.truth(B(c.equal(c.get(candidate.clone(), "@v")?, local_id.clone())))),
        )?;
        if c.equal(c.get(local_xml.clone(), "@tip")?, s("4")) {
            local_s = c.coerce(
                c.bin(
                    "+",
                    local_s.clone(),
                    c.bin(
                        "+",
                        c.bin(
                            "+",
                            c.bin(
                                "+",
                                c.bin(
                                    "+",
                                    s("- "),
                                    c.call(c.class("Res"), "pipText", vec![s("begvulner")])?,
                                ),
                                s(": "),
                            ),
                            c.call(c.class("PipPage"), "yel", vec![s("100%")])?,
                        ),
                        s("\n"),
                    ),
                ),
                "String",
            );
        }
        for item in c.items(
            c.get(
                c.get(c.get(c.get(c.class("World"), "w")?, "pers")?, "factor")?,
                &c.text(local_id.clone()),
            )?,
            true,
        )? {
            local_obj = c.coerce(item, "*");
            if c.equal(c.get(local_obj.clone(), "id")?, s("beg")) {
                if (get_num(c, &local_xml, "@nobeg")? <= 0.0) {
                    if c.equal(c.get(local_xml.clone(), "@tip")?, s("0")) {
                        if !c.equal(c.get(local_obj.clone(), "res")?, N(0.0)) {
                            local_s = c.coerce(
                                c.bin(
                                    "+",
                                    local_s.clone(),
                                    c.bin(
                                        "+",
                                        c.bin(
                                            "+",
                                            c.bin(
                                                "+",
                                                c.bin(
                                                    "+",
                                                    s("- "),
                                                    c.call(
                                                        c.class("Res"),
                                                        "pipText",
                                                        vec![s("begval")],
                                                    )?,
                                                ),
                                                s(": "),
                                            ),
                                            c.call(
                                                c.class("PipPage"),
                                                "yel",
                                                vec![c.call(
                                                    c.class("Res"),
                                                    "numb",
                                                    vec![c.get(local_obj.clone(), "res")?],
                                                )?],
                                            )?,
                                        ),
                                        s("\n"),
                                    ),
                                ),
                                "String",
                            );
                        }
                    } else {
                        if c.equal(c.get(local_xml.clone(), "@tip")?, s("3")) {
                            local_s = c.coerce(
                                c.bin(
                                    "+",
                                    local_s.clone(),
                                    c.bin(
                                        "+",
                                        c.bin(
                                            "+",
                                            c.bin(
                                                "+",
                                                c.bin(
                                                    "+",
                                                    s("- "),
                                                    c.call(
                                                        c.class("Res"),
                                                        "pipText",
                                                        vec![s("begvulner")],
                                                    )?,
                                                ),
                                                s(": "),
                                            ),
                                            c.call(
                                                c.class("PipPage"),
                                                "yel",
                                                vec![c.bin(
                                                    "+",
                                                    c.call(
                                                        c.class("Res"),
                                                        "numb",
                                                        vec![N(
                                                            get_num(c, &local_obj, "res")? * 100.0
                                                        )],
                                                    )?,
                                                    s("%"),
                                                )],
                                            )?,
                                        ),
                                        s("\n"),
                                    ),
                                ),
                                "String",
                            );
                        } else {
                            local_s = c.coerce(
                                c.bin(
                                    "+",
                                    local_s.clone(),
                                    c.bin(
                                        "+",
                                        c.bin(
                                            "+",
                                            c.bin(
                                                "+",
                                                c.bin(
                                                    "+",
                                                    s("- "),
                                                    c.call(
                                                        c.class("Res"),
                                                        "pipText",
                                                        vec![s("begval")],
                                                    )?,
                                                ),
                                                s(": "),
                                            ),
                                            c.call(
                                                c.class("PipPage"),
                                                "yel",
                                                vec![c.bin(
                                                    "+",
                                                    c.call(
                                                        c.class("Res"),
                                                        "numb",
                                                        vec![N(
                                                            get_num(c, &local_obj, "res")? * 100.0
                                                        )],
                                                    )?,
                                                    s("%"),
                                                )],
                                            )?,
                                        ),
                                        s("\n"),
                                    ),
                                ),
                                "String",
                            );
                        }
                    }
                }
            } else {
                if !((c.equal(c.get(local_obj.clone(), "ref")?, s("add"))
                    && c.equal(c.get(local_obj.clone(), "val")?, N(0.0)))
                    || (c.equal(c.get(local_obj.clone(), "ref")?, s("mult"))
                        && c.equal(c.get(local_obj.clone(), "val")?, N(1.0))))
                {
                    local_ok = B(true);
                    if !is_nullish(&c.get(local_obj.clone(), "tip")?) {
                        local_s1 = c.coerce(
                            c.call(
                                c.class("Res"),
                                "txt",
                                vec![
                                    c.get(local_obj.clone(), "tip")?,
                                    c.get(local_obj.clone(), "id")?,
                                ],
                            )?,
                            "String",
                        );
                    } else {
                        if c.truth(c.call(
                            c.class("Res"),
                            "istxt",
                            vec![s("e"), c.get(local_obj.clone(), "id")?],
                        )?) {
                            local_s1 = c.coerce(
                                c.call(
                                    c.class("Res"),
                                    "txt",
                                    vec![s("e"), c.get(local_obj.clone(), "id")?],
                                )?,
                                "String",
                            );
                        } else {
                            if c.truth(c.call(
                                c.class("Res"),
                                "istxt",
                                vec![s("i"), c.get(local_obj.clone(), "id")?],
                            )?) {
                                local_s1 = c.coerce(
                                    c.call(
                                        c.class("Res"),
                                        "txt",
                                        vec![s("i"), c.get(local_obj.clone(), "id")?],
                                    )?,
                                    "String",
                                );
                            } else {
                                if c.truth(c.call(
                                    c.class("Res"),
                                    "istxt",
                                    vec![s("a"), c.get(local_obj.clone(), "id")?],
                                )?) {
                                    local_s1 = c.coerce(
                                        c.call(
                                            c.class("Res"),
                                            "txt",
                                            vec![s("a"), c.get(local_obj.clone(), "id")?],
                                        )?,
                                        "String",
                                    );
                                } else {
                                    local_s1 = s("???");
                                }
                            }
                        }
                    }
                    if c.equal(
                        c.call(local_s1.clone(), "substr", vec![N(0.0), N(6.0)])?,
                        s("*eff_f"),
                    ) {
                        local_s1 = c.coerce(
                            c.call(c.class("Res"), "txt", vec![s("e"), s("food")])?,
                            "String",
                        );
                    }
                    local_s = c.coerce(
                        c.bin(
                            "+",
                            local_s.clone(),
                            c.bin("+", c.bin("+", s("- "), local_s1.clone()), s(": ")),
                        ),
                        "String",
                    );
                    if c.equal(c.get(local_obj.clone(), "ref")?, s("add")) {
                        if c.equal(c.get(local_xml.clone(), "@tip")?, s("0")) {
                            local_s = c.coerce(
                                c.bin(
                                    "+",
                                    local_s.clone(),
                                    c.bin(
                                        "+",
                                        c.bin(
                                            "+",
                                            if (get_num(c, &local_obj, "val")? > 0.0) {
                                                s("+")
                                            } else {
                                                s("-")
                                            },
                                            s(" "),
                                        ),
                                        c.call(
                                            c.class("PipPage"),
                                            "yel",
                                            vec![N((get_num(c, &local_obj, "val")?).abs())],
                                        )?,
                                    ),
                                ),
                                "String",
                            );
                            local_s = c.coerce(
                                c.bin(
                                    "+",
                                    local_s.clone(),
                                    c.bin(
                                        "+",
                                        s(" = "),
                                        c.call(
                                            c.class("PipPage"),
                                            "yel",
                                            vec![c.call(
                                                c.class("Res"),
                                                "numb",
                                                vec![c.get(local_obj.clone(), "res")?],
                                            )?],
                                        )?,
                                    ),
                                ),
                                "String",
                            );
                        } else {
                            local_s = c.coerce(
                                c.bin(
                                    "+",
                                    local_s.clone(),
                                    c.bin(
                                        "+",
                                        c.bin(
                                            "+",
                                            if (get_num(c, &local_obj, "val")? > 0.0) {
                                                s("+")
                                            } else {
                                                s("-")
                                            },
                                            s(" "),
                                        ),
                                        c.call(
                                            c.class("PipPage"),
                                            "yel",
                                            vec![c.bin(
                                                "+",
                                                c.call(
                                                    c.class("Res"),
                                                    "numb",
                                                    vec![N((get_num(c, &local_obj, "val")?
                                                            * 100.0)
                                                            .abs())],
                                                )?,
                                                s("%"),
                                            )],
                                        )?,
                                    ),
                                ),
                                "String",
                            );
                            local_s = c.coerce(
                                c.bin(
                                    "+",
                                    local_s.clone(),
                                    c.bin(
                                        "+",
                                        s(" = "),
                                        c.call(
                                            c.class("PipPage"),
                                            "yel",
                                            vec![c.bin(
                                                "+",
                                                c.call(
                                                    c.class("Res"),
                                                    "numb",
                                                    vec![N(get_num(c, &local_obj, "res")? * 100.0)],
                                                )?,
                                                s("%"),
                                            )],
                                        )?,
                                    ),
                                ),
                                "String",
                            );
                        }
                    } else {
                        if c.equal(c.get(local_obj.clone(), "ref")?, s("mult")) {
                            if c.equal(c.get(local_xml.clone(), "@tip")?, s("0")) {
                                local_s = c.coerce(
                                    c.bin(
                                        "+",
                                        local_s.clone(),
                                        c.bin(
                                            "+",
                                            c.bin(
                                                "+",
                                                c.bin(
                                                    "+",
                                                    s("× "),
                                                    c.call(
                                                        c.class("PipPage"),
                                                        "yel",
                                                        vec![c.get(local_obj.clone(), "val")?],
                                                    )?,
                                                ),
                                                s(" = "),
                                            ),
                                            c.call(
                                                c.class("PipPage"),
                                                "yel",
                                                vec![c.call(
                                                    c.class("Res"),
                                                    "numb",
                                                    vec![c.get(local_obj.clone(), "res")?],
                                                )?],
                                            )?,
                                        ),
                                    ),
                                    "String",
                                );
                            } else {
                                if (c.equal(c.get(local_xml.clone(), "@tip")?, s("3"))
                                    || c.equal(c.get(local_xml.clone(), "@tip")?, s("4")))
                                {
                                    local_s = c.coerce(
                                        c.bin(
                                            "+",
                                            local_s.clone(),
                                            c.bin(
                                                "+",
                                                c.bin(
                                                    "+",
                                                    c.bin(
                                                        "+",
                                                        c.bin(
                                                            "+",
                                                            s("× (1 "),
                                                            if (get_num(c, &local_obj, "val")?
                                                                < 1.0)
                                                            {
                                                                s("-")
                                                            } else {
                                                                s("+")
                                                            },
                                                        ),
                                                        s(" "),
                                                    ),
                                                    c.call(
                                                        c.class("PipPage"),
                                                        "yel",
                                                        vec![N((c.num(c.call(
                                                            c.class("Math"),
                                                            "round",
                                                            vec![N(100.0
                                                                - (get_num(
                                                                    c, &local_obj, "val",
                                                                )? * 100.0))],
                                                        )?))
                                                        .abs()
                                                            * 0.01)],
                                                    )?,
                                                ),
                                                s(")"),
                                            ),
                                        ),
                                        "String",
                                    );
                                    local_s = c.coerce(
                                        c.bin(
                                            "+",
                                            local_s.clone(),
                                            c.bin(
                                                "+",
                                                s(" = "),
                                                c.call(
                                                    c.class("PipPage"),
                                                    "yel",
                                                    vec![c.bin(
                                                        "+",
                                                        c.call(
                                                            c.class("Res"),
                                                            "numb",
                                                            vec![N(get_num(c, &local_obj, "res")?
                                                                * 100.0)],
                                                        )?,
                                                        s("%"),
                                                    )],
                                                )?,
                                            ),
                                        ),
                                        "String",
                                    );
                                } else {
                                    local_s = c.coerce(
                                        c.bin(
                                            "+",
                                            local_s.clone(),
                                            c.bin(
                                                "+",
                                                s("× "),
                                                c.call(
                                                    c.class("PipPage"),
                                                    "yel",
                                                    vec![c.get(local_obj.clone(), "val")?],
                                                )?,
                                            ),
                                        ),
                                        "String",
                                    );
                                    local_s = c.coerce(
                                        c.bin(
                                            "+",
                                            local_s.clone(),
                                            c.bin(
                                                "+",
                                                s(" = "),
                                                c.call(
                                                    c.class("PipPage"),
                                                    "yel",
                                                    vec![c.bin(
                                                        "+",
                                                        c.call(
                                                            c.class("Res"),
                                                            "numb",
                                                            vec![N(get_num(c, &local_obj, "res")?
                                                                * 100.0)],
                                                        )?,
                                                        s("%"),
                                                    )],
                                                )?,
                                            ),
                                        ),
                                        "String",
                                    );
                                }
                            }
                        } else {
                            if c.equal(c.get(local_obj.clone(), "ref")?, s("min")) {
                                local_s = c.coerce(
                                    c.bin(
                                        "+",
                                        local_s.clone(),
                                        c.bin(
                                            "+",
                                            s("- "),
                                            c.call(
                                                c.class("PipPage"),
                                                "yel",
                                                vec![c.bin(
                                                    "+",
                                                    c.call(
                                                        c.class("Res"),
                                                        "numb",
                                                        vec![N((get_num(
                                                                c, &local_obj, "val",
                                                            )? * 100.0)
                                                                .abs())],
                                                    )?,
                                                    s("%"),
                                                )],
                                            )?,
                                        ),
                                    ),
                                    "String",
                                );
                                local_s = c.coerce(
                                    c.bin(
                                        "+",
                                        local_s.clone(),
                                        c.bin(
                                            "+",
                                            s(" = "),
                                            c.call(
                                                c.class("PipPage"),
                                                "yel",
                                                vec![c.bin(
                                                    "+",
                                                    c.call(
                                                        c.class("Res"),
                                                        "numb",
                                                        vec![N(
                                                            get_num(c, &local_obj, "res")? * 100.0
                                                        )],
                                                    )?,
                                                    s("%"),
                                                )],
                                            )?,
                                        ),
                                    ),
                                    "String",
                                );
                            } else {
                                if c.equal(c.get(local_xml.clone(), "@tip")?, s("0")) {
                                    local_s = c.coerce(
                                        c.bin(
                                            "+",
                                            local_s.clone(),
                                            c.call(
                                                c.class("PipPage"),
                                                "yel",
                                                vec![c.get(local_obj.clone(), "val")?],
                                            )?,
                                        ),
                                        "String",
                                    );
                                } else {
                                    local_s = c.coerce(
                                        c.bin(
                                            "+",
                                            local_s.clone(),
                                            c.call(
                                                c.class("PipPage"),
                                                "yel",
                                                vec![c.bin(
                                                    "+",
                                                    c.call(
                                                        c.class("Res"),
                                                        "numb",
                                                        vec![N(
                                                            get_num(c, &local_obj, "val")? * 100.0
                                                        )],
                                                    )?,
                                                    s("%"),
                                                )],
                                            )?,
                                        ),
                                        "String",
                                    );
                                }
                            }
                        }
                    }
                    local_s = c.coerce(c.bin("+", local_s.clone(), s("\n")), "String");
                }
            }
        }
        if (c.truth(local_obj.clone())
            && (c.equal(c.get(local_xml.clone(), "@tip")?, s("3"))
                || c.equal(c.get(local_xml.clone(), "@tip")?, s("4"))))
        {
            local_s = c.coerce(
                c.bin(
                    "+",
                    local_s.clone(),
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
                                        s("- "),
                                        c.call(c.class("Res"), "pipText", vec![s("result")])?,
                                    ),
                                    s(": 100% - "),
                                ),
                                c.call(
                                    c.class("PipPage"),
                                    "yel",
                                    vec![c.bin(
                                        "+",
                                        c.call(
                                            c.class("Res"),
                                            "numb",
                                            vec![N(get_num(c, &local_obj, "res")? * 100.0)],
                                        )?,
                                        s("%"),
                                    )],
                                )?,
                            ),
                            s(" = "),
                        ),
                        c.call(
                            c.class("PipPage"),
                            "yel",
                            vec![c.bin(
                                "+",
                                c.call(
                                    c.class("Res"),
                                    "numb",
                                    vec![N((1.0 - get_num(c, &local_obj, "res")?) * 100.0)],
                                )?,
                                s("%"),
                            )],
                        )?,
                    ),
                ),
                "String",
            );
        }
    }
    if c.truth(local_ok.clone()) {
        local_s = c.coerce(
            c.bin(
                "+",
                c.bin(
                    "+",
                    c.call(c.class("Res"), "pipText", vec![s("factor")])?,
                    s(":\n"),
                ),
                local_s.clone(),
            ),
            "String",
        );
        return Ok(c.coerce(local_s.clone(), "String"));
    }
    Ok(s(""))
}

// @as3 ported fe.inter.PipPageInfo.setSubPages | Rust implementation with shared game objects.
pub(super) fn pip_page_info_set_sub_pages(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut local_q = Null;
    let mut local_n = Null;
    let mut local_task = U;
    let mut local_land = Null;
    let mut local_sim = Null;
    let mut local_doparr = Null;
    let mut local_note = c.coerce(Null, "String");
    let mut local_xml = U;
    let mut local_nico = N(f64::from(to_i32(c.num(N(0.0)))));
    let mut local_title = c.coerce(Null, "String");
    let mut local_prev_obj = Null;
    c.set(
        c.get(c.get(me.clone(), "vis")?, "bottext")?,
        "visible",
        B(false),
    )?;
    c.set(
        c.get(c.get(me.clone(), "vis")?, "butOk")?,
        "visible",
        B(false),
    )?;
    c.set(c.get(me.clone(), "statHead")?, "visible", B(false))?;
    c.set(c.get(me.clone(), "visMap")?, "visible", B(false))?;
    c.set(c.get(me.clone(), "visWMap")?, "visible", B(false))?;
    c.set(
        c.get(c.get(me.clone(), "vis")?, "ico")?,
        "visible",
        B(false),
    )?;
    c.set(c.get(c.get(me.clone(), "vis")?, "nazv")?, "x", N(458.0))?;
    c.set(c.get(c.get(me.clone(), "vis")?, "info")?, "x", N(458.0))?;
    c.set(c.get(c.get(me.clone(), "vis")?, "nazv")?, "width", N(413.0))?;
    c.set(c.get(c.get(me.clone(), "vis")?, "info")?, "width", N(458.0))?;
    c.set(
        c.get(c.get(c.get(me.clone(), "pip")?, "vis")?, "butHelp")?,
        "visible",
        B(false),
    )?;
    c.set(me.clone(), "targetLand", s(""))?;
    c.call(me.clone(), "setTopText", vec![])?;
    c.set(
        me.clone(),
        "game",
        c.get(c.get(c.class("World"), "w")?, "game")?,
    )?;
    if c.equal(c.get(me.clone(), "page2")?, N(1.0)) {
        if get_bool(c, &c.get(c.get(c.class("World"), "w")?, "loc")?, "noMap")? {
            c.set(
                c.get(c.get(me.clone(), "vis")?, "emptytext")?,
                "text",
                c.call(c.class("Res"), "pipText", vec![s("emptymap")])?,
            )?;
        } else {
            c.set(
                c.get(c.get(me.clone(), "vis")?, "emptytext")?,
                "text",
                s(""),
            )?;
            c.set(
                c.get(me.clone(), "map")?,
                "bitmapData",
                c.call(
                    c.get(c.get(c.class("World"), "w")?, "land")?,
                    "drawMap",
                    vec![],
                )?,
            )?;
            c.call(me.clone(), "setMapSize", vec![])?;
            c.set(c.get(me.clone(), "visMap")?, "visible", B(true))?;
        }
    } else {
        if c.equal(c.get(me.clone(), "page2")?, N(2.0)) {
            for item in c.items(c.get(c.get(me.clone(), "game")?, "quests")?, true)? {
                local_q = c.coerce(item, "Quest");
                if (get_num(c, &local_q, "state")? > 0.0) {
                    local_n = c.object(&[
                        ("id", c.get(local_q.clone(), "id")?),
                        ("nazv", c.get(local_q.clone(), "nazv")?),
                        ("main", c.get(local_q.clone(), "main")?),
                        (
                            "sort",
                            if get_bool(c, &local_q, "main")? {
                                N(0.0)
                            } else {
                                N(1.0)
                            },
                        ),
                        ("state", c.get(local_q.clone(), "state")?),
                    ]);
                    c.call(c.get(me.clone(), "arr")?, "push", vec![local_n.clone()])?;
                }
            }
            if get_bool(c, &c.get(me.clone(), "arr")?, "length")? {
                c.call(
                    c.get(me.clone(), "arr")?,
                    "sortOn",
                    vec![c.array(vec![s("state"), s("sort"), s("nazv")])],
                )?;
            }
            if (get_bool(c, &c.get(c.class("World"), "w")?, "loc")?
                && get_bool(c, &c.get(c.get(c.class("World"), "w")?, "loc")?, "base")?)
            {
                for item in c.items(
                    c.get(c.get(c.get(c.class("GameData"), "d")?, "vendor")?, "task")?,
                    true,
                )? {
                    local_task = c.coerce(item, "*");
                    if c.truth(c.call(me.clone(), "checkQuest", vec![local_task.clone()])?) {
                        local_q = c.get(
                            c.get(c.get(me.clone(), "game")?, "quests")?,
                            &c.text(c.get(local_task.clone(), "@id")?),
                        )?;
                        if (is_nullish(&local_q)
                            || c.equal(c.get(local_q.clone(), "state")?, N(0.0)))
                        {
                            c.set(
                                c.get(c.get(me.clone(), "vis")?, "butOk")?,
                                "visible",
                                B(true),
                            )?;
                            c.set(
                                c.get(c.get(c.get(me.clone(), "vis")?, "butOk")?, "text")?,
                                "text",
                                c.call(c.class("Res"), "pipText", vec![s("alltask")])?,
                            )?;
                            break;
                        }
                    }
                }
            }
        } else {
            if c.equal(c.get(me.clone(), "page2")?, N(3.0)) {
                c.set(
                    c.get(c.get(me.clone(), "vis")?, "nazv")?,
                    "x",
                    c.set(c.get(c.get(me.clone(), "vis")?, "info")?, "x", N(584.0))?,
                )?;
                c.set(c.get(c.get(me.clone(), "vis")?, "nazv")?, "width", N(287.0))?;
                c.set(c.get(c.get(me.clone(), "vis")?, "info")?, "width", N(332.0))?;
                if get_bool(c, &c.get(me.clone(), "pip")?, "travel")? {
                    c.call(me.clone(), "setTopText", vec![s("infotravel")])?;
                }
                for item in c.items(c.get(c.get(me.clone(), "game")?, "lands")?, true)? {
                    local_land = c.coerce(item, "LandAct");
                    if !(get_bool(c, &local_land, "prob")?) {
                        c.call(local_land.clone(), "calcProbs", vec![])?;
                        local_sim = c.get(
                            c.get(me.clone(), "visWMap")?,
                            &c.text(c.get(local_land.clone(), "id")?),
                        )?;
                        if c.truth(local_sim.clone()) {
                            c.set(local_sim.clone(), "alpha", N(1.0))?;
                            c.call(
                                c.get(local_sim.clone(), "zad")?,
                                "gotoAndStop",
                                vec![N(1.0)],
                            )?;
                            c.call(c.get(local_sim.clone(), "sign")?, "stop", vec![])?;
                            c.set(c.get(local_sim.clone(), "sign")?, "visible", B(false))?;
                            c.set(local_sim.clone(), "visible", B(false))?;
                            if !(c.truth(c.call(
                                local_sim.clone(),
                                "hasEventListener",
                                vec![c.get(c.class("MouseEvent"), "CLICK")?],
                            )?)) {
                                c.call(
                                    local_sim.clone(),
                                    "addEventListener",
                                    vec![
                                        c.get(c.class("MouseEvent"), "CLICK")?,
                                        c.get(me.clone(), "itemClick")?,
                                    ],
                                )?;
                                c.call(
                                    local_sim.clone(),
                                    "addEventListener",
                                    vec![
                                        c.get(c.class("MouseEvent"), "MOUSE_OVER")?,
                                        c.get(me.clone(), "statInfo")?,
                                    ],
                                )?;
                            }
                            match (|| -> Result<()> {
                                c.call(
                                    c.get(local_sim.clone(), "sim")?,
                                    "gotoAndStop",
                                    vec![c.get(local_land.clone(), "id")?],
                                )?;
                                Ok(())
                            })() {
                                Ok(()) => {}
                                Err(Flow::Error(_)) => {
                                    c.call(
                                        c.get(local_sim.clone(), "sim")?,
                                        "gotoAndStop",
                                        vec![N(1.0)],
                                    )?;
                                }
                                Err(other) => return Err(other),
                            }
                            if !(get_bool(c, &local_land, "test")?
                                && !(get_bool(c, &c.get(c.class("World"), "w")?, "testMode")?))
                            {
                                if !(c.truth(c.call(
                                    c.get(me.clone(), "game")?,
                                    "checkTravel",
                                    vec![c.get(local_land.clone(), "id")?],
                                )?)) {
                                    c.set(local_sim.clone(), "alpha", N(0.5))?;
                                }
                                if ((get_bool(c, &c.get(c.class("World"), "w")?, "testMode")?
                                    && !(get_bool(c, &local_land, "visited")?))
                                    && !(get_bool(c, &local_land, "access")?))
                                {
                                    c.set(local_sim.clone(), "alpha", N(0.3))?;
                                }
                                if ((get_bool(c, &c.get(c.class("World"), "w")?, "helpMess")?
                                    && !(get_bool(c, &local_land, "visited")?))
                                    && get_bool(c, &local_land, "access")?)
                                {
                                    c.call(c.get(local_sim.clone(), "sign")?, "play", vec![])?;
                                    c.set(c.get(local_sim.clone(), "sign")?, "visible", B(true))?;
                                }
                                if ((get_bool(c, &c.get(c.class("World"), "w")?, "testMode")?
                                    || get_bool(c, &local_land, "visited")?)
                                    || get_bool(c, &local_land, "access")?)
                                {
                                    c.set(local_sim.clone(), "visible", B(true))?;
                                }
                            }
                        }
                    }
                }
                c.set(
                    c.get(c.get(c.get(me.clone(), "vis")?, "butOk")?, "text")?,
                    "text",
                    c.call(c.class("Res"), "pipText", vec![s("trans")])?,
                )?;
                c.set(c.get(me.clone(), "visWMap")?, "visible", B(true))?;
                c.set(
                    c.get(c.get(c.get(me.clone(), "pip")?, "vis")?, "butHelp")?,
                    "visible",
                    B(true),
                )?;
                c.set(
                    c.get(me.clone(), "pip")?,
                    "helpText",
                    c.call(
                        c.class("Res"),
                        "txt",
                        vec![s("p"), s("helpWorld"), N(0.0), B(true)],
                    )?,
                )?;
            } else {
                if c.equal(c.get(me.clone(), "page2")?, N(4.0)) {
                    local_doparr = c.array(vec![]);
                    for item in c.items(c.get(c.get(me.clone(), "game")?, "notes")?, true)? {
                        local_note = c.coerce(item, "String");
                        local_xml =
                            c.select(c.get(c.get(c.class("Res"), "d")?, "txt")?, |candidate| {
                                Ok(c.truth(B(
                                    c.equal(c.get(candidate.clone(), "@id")?, local_note.clone())
                                )))
                            })?;
                        local_nico = N(f64::from(to_i32(c.num(N(0.0)))));
                        if (c.truth(local_xml.clone()) && (get_num(c, &local_xml, "@imp")? > 0.0)) {
                            local_nico = N(f64::from(to_i32(
                                c.num(N(f64::from(to_i32(get_num(c, &local_xml, "@imp")?)))),
                            )));
                            if c.truth(c.call(
                                c.get(c.get(local_xml.clone(), "n")?, "t")?,
                                "length",
                                vec![],
                            )?) {
                                local_title = c.coerce(
                                    c.get(
                                        c.get(c.get(local_xml.clone(), "n")?, "t")?,
                                        &c.text(N(0.0)),
                                    )?,
                                    "String",
                                );
                            } else {
                                local_title = c.coerce(
                                    c.get(
                                        c.get(c.get(local_xml.clone(), "n")?, "r")?,
                                        &c.text(N(0.0)),
                                    )?,
                                    "String",
                                );
                            }
                            local_title = c.coerce(
                                c.call(
                                    local_title.clone(),
                                    "replaceAll",
                                    vec![
                                        s("&lp"),
                                        c.get(
                                            c.get(c.get(c.class("World"), "w")?, "pers")?,
                                            "persName",
                                        )?,
                                    ],
                                )?,
                                "String",
                            );
                            local_n = c.object(&[
                                ("id", local_note.clone()),
                                ("nazv", local_title.clone()),
                                ("ico", local_nico.clone()),
                            ]);
                            if c.equal(local_nico.clone(), N(3.0)) {
                                c.call(local_doparr.clone(), "push", vec![local_n.clone()])?;
                            } else {
                                c.call(c.get(me.clone(), "arr")?, "push", vec![local_n.clone()])?;
                            }
                        }
                    }
                    c.call(c.get(me.clone(), "arr")?, "reverse", vec![])?;
                    c.set(
                        me.clone(),
                        "arr",
                        c.call(
                            local_doparr.clone(),
                            "concat",
                            vec![c.get(me.clone(), "arr")?],
                        )?,
                    )?;
                } else {
                    if c.equal(c.get(me.clone(), "page2")?, N(5.0)) {
                        if is_nullish(&c.get(c.class("Unit"), "arrIcos")?) {
                            c.call(c.class("Unit"), "initIcos", vec![])?;
                        }
                        local_prev_obj = Null;
                        c.set(c.get(me.clone(), "statHead")?, "visible", B(true))?;
                        c.set(
                            c.get(c.get(me.clone(), "statHead")?, "nazv")?,
                            "text",
                            s(""),
                        )?;
                        c.set(
                            c.get(c.get(me.clone(), "statHead")?, "mq")?,
                            "visible",
                            B(false),
                        )?;
                        c.set(
                            c.get(c.get(me.clone(), "statHead")?, "kol")?,
                            "text",
                            c.call(c.class("Res"), "pipText", vec![s("frag")])?,
                        )?;
                        c.set(c.get(c.get(me.clone(), "vis")?, "ico")?, "visible", B(true))?;
                        for item in
                            c.items(c.get(c.get(c.class("AllData"), "d")?, "unit")?, true)?
                        {
                            local_xml = c.coerce(item, "*");
                            if (c.truth(local_xml.clone())
                                && c.truth(c.call(
                                    c.get(local_xml.clone(), "@cat")?,
                                    "length",
                                    vec![],
                                )?))
                            {
                                local_n = c.object(&[
                                    ("id", c.get(local_xml.clone(), "@id")?),
                                    (
                                        "nazv",
                                        c.call(
                                            c.class("Res"),
                                            "txt",
                                            vec![s("u"), c.get(local_xml.clone(), "@id")?],
                                        )?,
                                    ),
                                    ("cat", c.get(local_xml.clone(), "@cat")?),
                                    ("kol", N(-c.num(N(1.0)))),
                                ]);
                                if (c.equal(c.get(local_xml.clone(), "@cat")?, s("3"))
                                    && (get_num(
                                        c,
                                        &c.get(
                                            c.get(c.get(c.class("World"), "w")?, "game")?,
                                            "triggers",
                                        )?,
                                        &c.text(c.bin(
                                            "+",
                                            s("frag_"),
                                            c.get(local_xml.clone(), "@id")?,
                                        )),
                                    )? >= 0.0))
                                {
                                    c.set(
                                        local_n.clone(),
                                        "kol",
                                        N(f64::from(to_i32(get_num(
                                            c,
                                            &c.get(
                                                c.get(c.get(c.class("World"), "w")?, "game")?,
                                                "triggers",
                                            )?,
                                            &c.text(c.bin(
                                                "+",
                                                s("frag_"),
                                                c.get(local_xml.clone(), "@id")?,
                                            )),
                                        )?))),
                                    )?;
                                }
                                if c.equal(c.get(local_xml.clone(), "@cat")?, s("2")) {
                                    local_prev_obj = local_n.clone();
                                } else {
                                    if c.equal(c.get(local_xml.clone(), "@cat")?, s("3")) {
                                        if (c.truth(local_prev_obj.clone())
                                            && (get_num(c, &local_n, "kol")? >= 0.0))
                                        {
                                            if (get_num(c, &local_prev_obj, "kol")? < 0.0) {
                                                c.set(local_prev_obj.clone(), "kol", N(0.0))?;
                                            }
                                            {
                                                let receiver = local_prev_obj.clone();
                                                let field = "kol";
                                                let old = c.get(receiver.clone(), field)?;
                                                c.set(
                                                    receiver,
                                                    field,
                                                    c.bin("+", old, c.get(local_n.clone(), "kol")?),
                                                )?;
                                            }
                                        }
                                        if c.truth(local_prev_obj.clone()) {
                                            c.set(
                                                local_n.clone(),
                                                "prev",
                                                c.get(local_prev_obj.clone(), "id")?,
                                            )?;
                                        }
                                    }
                                }
                                c.call(c.get(me.clone(), "arr")?, "push", vec![local_n.clone()])?;
                            }
                        }
                        c.set(
                            me.clone(),
                            "arr",
                            c.call(
                                c.get(me.clone(), "arr")?,
                                "filter",
                                vec![c.get(me.clone(), "isKol")?],
                            )?,
                        )?;
                    }
                }
            }
        }
    }
    Ok(U)
}

// @as3 ported fe.inter.PipPageInfo.setStatItem | Rust implementation with shared game objects.
pub(super) fn pip_page_info_set_stat_item(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let arg_2 = arg(args, 1);
    c.set(
        c.get(arg_1.clone(), "id")?,
        "text",
        c.get(arg_2.clone(), "id")?,
    )?;
    c.set(c.get(arg_1.clone(), "id")?, "visible", B(false))?;
    c.set(
        c.get(arg_1.clone(), "nazv")?,
        "text",
        c.get(arg_2.clone(), "nazv")?,
    )?;
    c.set(c.get(arg_1.clone(), "mq")?, "visible", B(false))?;
    c.set(c.get(arg_1.clone(), "ramka")?, "visible", B(false))?;
    c.set(c.get(arg_1.clone(), "nazv")?, "alpha", N(1.0))?;
    c.set(c.get(arg_1.clone(), "kol")?, "text", s(""))?;
    c.set(c.get(arg_1.clone(), "kol")?, "visible", B(false))?;
    if c.equal(c.get(me.clone(), "page2")?, N(2.0)) {
        c.set(c.get(arg_1.clone(), "nazv")?, "x", N(32.0))?;
        c.set(
            c.get(arg_1.clone(), "mq")?,
            "visible",
            c.get(arg_2.clone(), "main")?,
        )?;
        c.call(c.get(arg_1.clone(), "mq")?, "gotoAndStop", vec![N(1.0)])?;
        if c.equal(c.get(arg_2.clone(), "state")?, N(2.0)) {
            c.set(
                c.get(arg_1.clone(), "nazv")?,
                "alpha",
                c.set(c.get(arg_1.clone(), "mq")?, "alpha", N(0.4))?,
            )?;
            {
                let receiver = c.get(arg_1.clone(), "nazv")?;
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
                                s(" ("),
                                c.call(c.class("Res"), "pipText", vec![s("done")])?,
                            ),
                            s(")"),
                        ),
                    ),
                )?;
            }
        } else {
            c.set(
                c.get(arg_1.clone(), "nazv")?,
                "alpha",
                c.set(c.get(arg_1.clone(), "mq")?, "alpha", N(1.0))?,
            )?;
        }
    } else {
        if !c.equal(c.get(me.clone(), "page2")?, N(3.0)) {
            if c.equal(c.get(me.clone(), "page2")?, N(4.0)) {
                c.set(c.get(arg_1.clone(), "nazv")?, "x", N(32.0))?;
                c.set(
                    c.get(arg_1.clone(), "nazv")?,
                    "htmlText",
                    c.call(
                        c.get(arg_2.clone(), "nazv")?,
                        "substr",
                        vec![
                            if c.equal(
                                c.call(c.get(arg_2.clone(), "nazv")?, "charAt", vec![N(0.0)])?,
                                s(" "),
                            ) {
                                N(3.0)
                            } else {
                                N(0.0)
                            },
                            N(60.0),
                        ],
                    )?,
                )?;
                c.set(
                    c.get(arg_1.clone(), "kol")?,
                    "text",
                    c.get(arg_2.clone(), "nazv")?,
                )?;
                c.set(c.get(arg_1.clone(), "mq")?, "visible", B(true))?;
                c.set(c.get(arg_1.clone(), "mq")?, "alpha", N(1.0))?;
                c.call(
                    c.get(arg_1.clone(), "mq")?,
                    "gotoAndStop",
                    vec![c.bin("+", c.get(arg_2.clone(), "ico")?, N(1.0))],
                )?;
            } else {
                if c.equal(c.get(me.clone(), "page2")?, N(5.0)) {
                    c.set(c.get(arg_1.clone(), "nazv")?, "x", N(5.0))?;
                    if c.equal(c.get(arg_2.clone(), "cat")?, s("1")) {
                        c.set(
                            c.get(arg_1.clone(), "nazv")?,
                            "htmlText",
                            c.bin(
                                "+",
                                c.bin("+", s("<b>"), c.get(c.get(arg_1.clone(), "nazv")?, "text")?),
                                s("</b>"),
                            ),
                        )?;
                    }
                    if c.equal(c.get(arg_2.clone(), "cat")?, s("2")) {
                        c.set(
                            c.get(arg_1.clone(), "nazv")?,
                            "htmlText",
                            c.bin(
                                "+",
                                c.bin(
                                    "+",
                                    s("      <b>"),
                                    c.get(c.get(arg_1.clone(), "nazv")?, "text")?,
                                ),
                                s("</b>"),
                            ),
                        )?;
                    }
                    if c.equal(c.get(arg_2.clone(), "cat")?, s("3")) {
                        c.set(
                            c.get(arg_1.clone(), "nazv")?,
                            "htmlText",
                            c.bin(
                                "+",
                                s("            "),
                                c.get(c.get(arg_1.clone(), "nazv")?, "text")?,
                            ),
                        )?;
                    }
                    if (get_num(c, &arg_2, "kol")? > 0.0) {
                        c.set(
                            c.get(arg_1.clone(), "kol")?,
                            "text",
                            c.get(arg_2.clone(), "kol")?,
                        )?;
                    }
                    c.set(c.get(arg_1.clone(), "kol")?, "visible", B(true))?;
                }
            }
        }
    }
    Ok(U)
}

// @as3 ported fe.inter.PipPageInfo.vulner | Rust implementation with shared game objects.
pub(super) fn pip_page_info_vulner(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(c.num(arg(args, 0)))));
    let arg_2 = N(c.num(arg(args, 1)));
    Ok(c.coerce(
        c.bin(
            "+",
            c.bin(
                "+",
                c.call(
                    c.class("PipPage"),
                    "blue",
                    vec![c.call(
                        c.class("Res"),
                        "pipText",
                        vec![c.bin("+", s("tipdam"), arg_1.clone())],
                    )?],
                )?,
                s(": "),
            ),
            c.call(
                c.class("PipPage"),
                "yel",
                vec![c.bin(
                    "+",
                    c.call(
                        c.class("Math"),
                        "round",
                        vec![N((1.0 - c.num(arg_2.clone())) * 100.0)],
                    )?,
                    s("%   "),
                )],
            )?,
        ),
        "String",
    ))
}

// @as3 ported fe.inter.PipPageInfo.itemClick | Rust implementation with shared game objects.
pub(super) fn pip_page_info_item_click(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let mut value_2 = U;
    if get_bool(c, &c.get(me.clone(), "pip")?, "noAct")? {
        c.call(
            c.get(c.get(c.class("World"), "w")?, "gui")?,
            "infoText",
            vec![s("noAct")],
        )?;
        return Ok(U);
    }
    if (c.equal(c.get(me.clone(), "page2")?, N(3.0))
        && (get_bool(c, &c.get(me.clone(), "pip")?, "travel")?
            || get_bool(c, &c.get(c.class("World"), "w")?, "testMode")?))
    {
        if (!c.equal(c.get(me.clone(), "targetLand")?, s(""))
            && get_bool(
                c,
                &c.get(me.clone(), "visWMap")?,
                &c.text(c.get(me.clone(), "targetLand")?),
            )?)
        {
            c.call(
                c.get(
                    c.get(
                        c.get(me.clone(), "visWMap")?,
                        &c.text(c.get(me.clone(), "targetLand")?),
                    )?,
                    "zad",
                )?,
                "gotoAndStop",
                vec![N(1.0)],
            )?;
        }
        value_2 = c.get(c.get(arg_1.clone(), "currentTarget")?, "name")?;
        if c.truth(c.call(
            c.get(me.clone(), "game")?,
            "checkTravel",
            vec![value_2.clone()],
        )?) {
            c.set(me.clone(), "targetLand", value_2.clone())?;
            c.call(me.clone(), "setStatItems", vec![])?;
            c.set(
                c.get(c.get(me.clone(), "vis")?, "butOk")?,
                "visible",
                B(true),
            )?;
            if (!c.equal(c.get(me.clone(), "targetLand")?, s(""))
                && get_bool(
                    c,
                    &c.get(me.clone(), "visWMap")?,
                    &c.text(c.get(me.clone(), "targetLand")?),
                )?)
            {
                c.call(
                    c.get(
                        c.get(
                            c.get(me.clone(), "visWMap")?,
                            &c.text(c.get(me.clone(), "targetLand")?),
                        )?,
                        "zad",
                    )?,
                    "gotoAndStop",
                    vec![N(2.0)],
                )?;
            }
        } else {
            c.set(
                c.get(c.get(me.clone(), "vis")?, "butOk")?,
                "visible",
                B(false),
            )?;
            c.call(
                c.get(c.get(c.class("World"), "w")?, "gui")?,
                "infoText",
                vec![s("noTravel")],
            )?;
        }
        c.call(c.get(me.clone(), "pip")?, "snd", vec![N(1.0)])?;
    }
    Ok(U)
}
