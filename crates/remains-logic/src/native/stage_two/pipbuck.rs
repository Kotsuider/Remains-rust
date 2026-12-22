use super::*;

// @as3 ported fe.inter.PipBuck.snd | Rust implementation with shared game objects.
pub(super) fn pip_buck_snd(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(c.num(arg(args, 0)))));
    c.call(
        c.class("Snd"),
        "ps",
        vec![
            c.bin("+", s("pip"), arg_1.clone()),
            N(-c.num(N(1000.0))),
            N(-c.num(N(1000.0))),
            N(0.0),
            c.get(me.clone(), "pipVol")?,
        ],
    )?;
    Ok(U)
}

// @as3 ported fe.inter.PipBuck.ritem1 | Rust implementation with shared game objects.
pub(super) fn pip_buck_ritem1(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(c.num(arg(args, 0)))));
    let arg_2 = N(c.num(arg(args, 1)));
    let arg_3 = N(c.num(arg(args, 2)));
    let arg_4 = args.get(3).cloned().unwrap_or(B(true));
    c.set(
        c.get(c.get(me.clone(), "ritems")?, &c.text(arg_1.clone()))?,
        "visible",
        arg_4.clone(),
    )?;
    if c.truth(arg_4.clone()) {
        c.set(
            c.get(
                c.get(c.get(me.clone(), "ritems")?, &c.text(arg_1.clone()))?,
                "txt",
            )?,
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
                                c.bin(
                                    "+",
                                    s("<span class = '"),
                                    c.call(me.clone(), "med", vec![arg_2.clone(), arg_3.clone()])?,
                                ),
                                s("'>"),
                            ),
                            c.call(c.class("Math"), "round", vec![arg_2.clone()])?,
                        ),
                        s("</span>"),
                    ),
                    s(" / "),
                ),
                c.call(c.class("Math"), "round", vec![arg_3.clone()])?,
            ),
        )?;
    } else {
        c.set(
            c.get(
                c.get(c.get(me.clone(), "ritems")?, &c.text(arg_1.clone()))?,
                "txt",
            )?,
            "htmlText",
            s(""),
        )?;
    }
    Ok(U)
}

// @as3 ported fe.inter.PipBuck.ritem2 | Rust implementation with shared game objects.
pub(super) fn pip_buck_ritem2(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(c.num(arg(args, 0)))));
    let arg_2 = N(c.num(arg(args, 1)));
    let arg_3 = N(c.num(arg(args, 2)));
    let arg_4 = args.get(3).cloned().unwrap_or(B(true));
    c.set(
        c.get(c.get(me.clone(), "ritems")?, &c.text(arg_1.clone()))?,
        "visible",
        arg_4.clone(),
    )?;
    if c.truth(arg_4.clone()) {
        c.set(
            c.get(
                c.get(c.get(me.clone(), "ritems")?, &c.text(arg_1.clone()))?,
                "txt",
            )?,
            "htmlText",
            c.bin(
                "+",
                c.bin(
                    "+",
                    c.bin(
                        "+",
                        c.bin(
                            "+",
                            s("<span class = '"),
                            c.call(me.clone(), "med", vec![arg_2.clone(), arg_3.clone()])?,
                        ),
                        s("'>"),
                    ),
                    c.call(
                        c.class("Math"),
                        "round",
                        vec![N((c.num(arg_2.clone()) / c.num(arg_3.clone())) * 100.0)],
                    )?,
                ),
                s("%</span>"),
            ),
        )?;
    } else {
        c.set(
            c.get(
                c.get(c.get(me.clone(), "ritems")?, &c.text(arg_1.clone()))?,
                "txt",
            )?,
            "htmlText",
            s(""),
        )?;
    }
    Ok(U)
}

// @as3 ported fe.inter.PipBuck.step | Rust implementation with shared game objects.
pub(super) fn pip_buck_step(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if get_bool(c, &me, "currentPage")? {
        c.call(c.get(me.clone(), "currentPage")?, "step", vec![])?;
    }
    Ok(U)
}

// @as3 ported fe.inter.PipPage.setStatItems | Rust implementation with shared game objects.
pub(super) fn pip_page_set_stat_items(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(
        c.num(args.first().cloned().unwrap_or(N(-c.num(N(1.0))))),
    )));
    if (c.num(arg_1.clone()) >= 0.0) {
        c.set(me.clone(), "scrl", arg_1.clone())?;
    }
    let mut value_2 = N(0.0);
    while c.truth(c.bin(
        "<",
        value_2.clone(),
        c.get(c.get(me.clone(), "statArr")?, "length")?,
    )) {
        c.tick()?;
        if c.truth(c.bin(
            ">=",
            c.bin("+", value_2.clone(), c.get(me.clone(), "scrl")?),
            c.get(c.get(me.clone(), "arr")?, "length")?,
        )) {
            c.set(
                c.get(c.get(me.clone(), "statArr")?, &c.text(value_2.clone()))?,
                "visible",
                B(false),
            )?;
        } else {
            c.set(
                c.get(c.get(me.clone(), "statArr")?, &c.text(value_2.clone()))?,
                "visible",
                B(true),
            )?;
            c.call(
                me.clone(),
                "setStatItem",
                vec![
                    c.get(c.get(me.clone(), "statArr")?, &c.text(value_2.clone()))?,
                    c.get(
                        c.get(me.clone(), "arr")?,
                        &c.text(c.bin("+", value_2.clone(), c.get(me.clone(), "scrl")?)),
                    )?,
                ],
            )?;
        }
        value_2 = c.bin("+", value_2.clone(), N(1.0));
    }
    Ok(U)
}

// @as3 ported fe.inter.PipPage.setIco | Rust implementation with shared game objects.
pub(super) fn pip_page_set_ico(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(
        c.num(args.first().cloned().unwrap_or(N(0.0))),
    )));
    let arg_2 = c.coerce(args.get(1).cloned().unwrap_or(s("")), "String");
    let mut local_w = Null;
    let mut local_v_weapon = Null;
    let mut local_node = U;
    let mut local_r = N(f64::NAN);
    let mut local_tip = N(f64::from(to_i32(c.num(arg_1.clone()))));
    let mut local_id = c.coerce(arg_2.clone(), "String");
    if (get_bool(c, &me, "infIco")?
        && c.truth(c.call(
            c.get(c.get(me.clone(), "vis")?, "ico")?,
            "contains",
            vec![c.get(me.clone(), "infIco")?],
        )?))
    {
        c.call(
            c.get(c.get(me.clone(), "vis")?, "ico")?,
            "removeChild",
            vec![c.get(me.clone(), "infIco")?],
        )?;
    }
    c.set(
        c.get(c.get(me.clone(), "vis")?, "pers")?,
        "visible",
        c.set(
            c.get(c.get(me.clone(), "vis")?, "skill")?,
            "visible",
            B(false),
        )?,
    )?;
    c.call(
        c.get(c.get(me.clone(), "vis")?, "item")?,
        "gotoAndStop",
        vec![N(1.0)],
    )?;
    c.set(
        c.get(c.get(me.clone(), "vis")?, "info")?,
        "y",
        c.get(c.get(c.get(me.clone(), "vis")?, "ico")?, "y")?,
    )?;
    if c.equal(local_tip.clone(), N(1.0)) {
        local_w = c.get(
            c.get(c.get(me.clone(), "pip")?, "arrWeapon")?,
            &c.text(local_id.clone()),
        )?;
        if c.equal(c.get(local_w.clone(), "tip")?, N(5.0)) {
            local_tip = N(f64::from(to_i32(c.num(N(3.0)))));
            if c.equal(
                c.call(
                    local_id.clone(),
                    "charAt",
                    vec![N(get_num(c, &local_id, "length")? - 2.0)],
                )?,
                s("^"),
            ) {
                local_id = c.coerce(
                    c.call(
                        local_id.clone(),
                        "substr",
                        vec![N(0.0), N(get_num(c, &local_id, "length")? - 2.0)],
                    )?,
                    "String",
                );
            }
        } else {
            local_v_weapon = c.get(local_w.clone(), "vWeapon")?;
            local_node = c.select(
                c.get(c.get(c.class("AllData"), "d")?, "weapon")?,
                |candidate| {
                    Ok(c.truth(B(
                        c.equal(c.get(candidate.clone(), "@id")?, local_id.clone())
                    )))
                },
            )?;
            if c.truth(c.call(local_node.clone(), "length", vec![])?) {
                local_node = c.get(local_node.clone(), &c.text(N(0.0)))?;
                if (c.truth(c.call(c.get(local_node.clone(), "vis")?, "length", vec![])?)
                    && c.truth(c.call(
                        c.get(
                            c.get(c.get(local_node.clone(), "vis")?, &c.text(N(0.0)))?,
                            "@vico",
                        )?,
                        "length",
                        vec![],
                    )?))
                {
                    local_v_weapon = c.call(
                        c.class("Res"),
                        "getClass",
                        vec![
                            c.get(
                                c.get(c.get(local_node.clone(), "vis")?, &c.text(N(0.0)))?,
                                "@vico",
                            )?,
                            Null,
                        ],
                    )?;
                }
            }
            if is_nullish(&local_v_weapon) {
                local_v_weapon = c.call(
                    c.class("Res"),
                    "getClass",
                    vec![c.bin("+", s("vis"), local_id.clone()), Null],
                )?;
            }
            if !is_nullish(&local_v_weapon) {
                c.set(
                    me.clone(),
                    "infIco",
                    c.create(&c.class_name(local_v_weapon.clone()), vec![])?,
                )?;
                c.call(c.get(me.clone(), "infIco")?, "stop", vec![])?;
                if get_bool(c, &c.get(me.clone(), "infIco")?, "lez")? {
                    c.call(c.get(c.get(me.clone(), "infIco")?, "lez")?, "stop", vec![])?;
                }
                local_r = N(1.0);
                if (c.truth(c.call(local_node.clone(), "length", vec![])?)
                    && c.truth(c.call(c.get(local_node.clone(), "vis")?, "length", vec![])?))
                {
                    if c.truth(c.call(
                        c.get(c.get(local_node.clone(), "vis")?, "@icomult")?,
                        "length",
                        vec![],
                    )?) {
                        local_r = N(c.num(c.set(
                            c.get(me.clone(), "infIco")?,
                            "scaleX",
                            c.set(
                                c.get(me.clone(), "infIco")?,
                                "scaleY",
                                c.get(c.get(local_node.clone(), "vis")?, "@icomult")?,
                            )?,
                        )?));
                    }
                }
                c.set(
                    c.get(me.clone(), "infIco")?,
                    "x",
                    N(c.num(c.bin(
                        "+",
                        N(-c.num(c.get(
                            c.call(
                                c.get(me.clone(), "infIco")?,
                                "getRect",
                                vec![c.get(me.clone(), "infIco")?],
                            )?,
                            "left",
                        )?) * c.num(local_r.clone())),
                        N(140.0),
                    )) - (get_num(c, &c.get(me.clone(), "infIco")?, "width")? / 2.0)),
                )?;
                c.set(
                    c.get(me.clone(), "infIco")?,
                    "y",
                    N(-c.num(c.get(
                        c.call(
                            c.get(me.clone(), "infIco")?,
                            "getRect",
                            vec![c.get(me.clone(), "infIco")?],
                        )?,
                        "top",
                    )?)),
                )?;
                c.call(
                    c.get(c.get(me.clone(), "vis")?, "ico")?,
                    "addChild",
                    vec![c.get(me.clone(), "infIco")?],
                )?;
                c.set(
                    c.get(c.get(me.clone(), "vis")?, "info")?,
                    "y",
                    c.bin(
                        "+",
                        c.bin(
                            "+",
                            c.get(c.get(c.get(me.clone(), "vis")?, "ico")?, "y")?,
                            c.get(c.get(c.get(me.clone(), "vis")?, "ico")?, "height")?,
                        ),
                        N(10.0),
                    ),
                )?;
                c.set(
                    c.get(c.get(me.clone(), "infIco")?, "transform")?,
                    "colorTransform",
                    c.get(me.clone(), "itemTrans")?,
                )?;
                c.set(
                    c.get(me.clone(), "infIco")?,
                    "filters",
                    c.array(vec![c.get(me.clone(), "itemFilter")?]),
                )?;
            }
        }
    }
    if c.equal(local_tip.clone(), N(2.0)) {
        c.call(
            c.get(me.clone(), "pip")?,
            "setArmor",
            vec![local_id.clone()],
        )?;
        c.call(
            c.get(c.get(me.clone(), "vis")?, "pers")?,
            "gotoAndStop",
            vec![N(2.0)],
        )?;
        c.call(
            c.get(c.get(me.clone(), "vis")?, "pers")?,
            "gotoAndStop",
            vec![N(1.0)],
        )?;
        c.set(
            c.get(
                c.get(
                    c.get(c.get(c.get(me.clone(), "vis")?, "pers")?, "head")?,
                    "morda",
                )?,
                "magic",
            )?,
            "visible",
            B(false),
        )?;
        c.set(
            c.get(c.get(me.clone(), "vis")?, "pers")?,
            "visible",
            B(true),
        )?;
        c.set(
            c.get(c.get(me.clone(), "vis")?, "info")?,
            "y",
            c.bin(
                "+",
                c.get(c.get(c.get(me.clone(), "vis")?, "pers")?, "y")?,
                N(25.0),
            ),
        )?;
    }
    if c.equal(local_tip.clone(), N(3.0)) {
        c.set(
            c.get(c.get(me.clone(), "vis")?, "item")?,
            "visible",
            B(true),
        )?;
        match (|| -> Result<()> {
            c.call(
                c.get(c.get(me.clone(), "vis")?, "item")?,
                "gotoAndStop",
                vec![local_id.clone()],
            )?;
            c.set(
                c.get(c.get(me.clone(), "vis")?, "info")?,
                "y",
                c.bin(
                    "+",
                    c.bin(
                        "+",
                        c.get(c.get(c.get(me.clone(), "vis")?, "item")?, "y")?,
                        c.get(c.get(c.get(me.clone(), "vis")?, "item")?, "height")?,
                    ),
                    N(25.0),
                ),
            )?;
            Ok(())
        })() {
            Ok(()) => {}
            Err(Flow::Error(_)) => {
                c.call(
                    c.get(c.get(me.clone(), "vis")?, "item")?,
                    "gotoAndStop",
                    vec![N(1.0)],
                )?;
                c.set(
                    c.get(c.get(me.clone(), "vis")?, "item")?,
                    "visible",
                    B(false),
                )?;
                c.set(
                    c.get(c.get(me.clone(), "vis")?, "info")?,
                    "y",
                    c.get(c.get(c.get(me.clone(), "vis")?, "ico")?, "y")?,
                )?;
            }
            Err(other) => return Err(other),
        }
    }
    if c.equal(local_tip.clone(), N(5.0)) {
        c.set(
            c.get(c.get(me.clone(), "vis")?, "skill")?,
            "visible",
            B(true),
        )?;
        match (|| -> Result<()> {
            c.call(
                c.get(c.get(me.clone(), "vis")?, "skill")?,
                "gotoAndStop",
                vec![local_id.clone()],
            )?;
            c.set(
                c.get(c.get(me.clone(), "vis")?, "info")?,
                "y",
                c.bin(
                    "+",
                    c.get(c.get(c.get(me.clone(), "vis")?, "ico")?, "y")?,
                    N(220.0),
                ),
            )?;
            Ok(())
        })() {
            Ok(()) => {}
            Err(Flow::Error(_)) => {
                c.set(
                    c.get(c.get(me.clone(), "vis")?, "skill")?,
                    "visible",
                    B(false),
                )?;
                c.set(
                    c.get(c.get(me.clone(), "vis")?, "info")?,
                    "y",
                    c.get(c.get(c.get(me.clone(), "vis")?, "ico")?, "y")?,
                )?;
            }
            Err(other) => return Err(other),
        }
    }
    Ok(U)
}

// @as3 ported fe.inter.PipPage.initCats | Rust implementation with shared game objects.
pub(super) fn pip_page_init_cats(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_1 = N(0.0);
    while c.truth(c.bin("<=", value_1.clone(), c.get(me.clone(), "kolCats")?)) {
        c.tick()?;
        c.call(
            c.get(
                c.get(c.get(me.clone(), "vis")?, "cats")?,
                &c.text(c.bin("+", s("cat"), value_1.clone())),
            )?,
            "addEventListener",
            vec![
                c.get(c.class("MouseEvent"), "CLICK")?,
                c.get(me.clone(), "selCatEvent")?,
            ],
        )?;
        value_1 = c.bin("+", value_1.clone(), N(1.0));
    }
    c.call(me.clone(), "selCat", vec![])?;
    Ok(U)
}

// @as3 ported fe.inter.PipPage.setCats | Rust implementation with shared game objects.
pub(super) fn pip_page_set_cats(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut local_ntip = U;
    let local_arr = c.get(
        c.get(me.clone(), "tips")?,
        &c.text(c.get(me.clone(), "page2")?),
    )?;
    if is_nullish(&local_arr) {
        c.set(
            c.get(c.get(me.clone(), "vis")?, "cats")?,
            "visible",
            B(false),
        )?;
        return Ok(U);
    }
    c.set(
        c.get(c.get(me.clone(), "vis")?, "cats")?,
        "visible",
        B(true),
    )?;
    let mut local_i = N(0.0);
    let mut first_iteration = true;
    loop {
        if !first_iteration {
            let _ = {
                let old = local_i.clone();
                local_i = c.coerce(c.bin("+", old.clone(), N(1.)), "*");
                old
            };
        }
        first_iteration = false;
        if !c.truth(c.bin("<=", local_i.clone(), c.get(me.clone(), "kolCats")?)) {
            break;
        }
        c.tick()?;
        local_ntip = c.get(local_arr.clone(), &c.text(local_i.clone()))?;
        if !is_nullish(&local_ntip) {
            if c.truth(c.cast(local_ntip.clone(), "Array", true)) {
                local_ntip = c.get(local_ntip.clone(), &c.text(N(0.0)))?;
            }
            c.set(
                c.get(
                    c.get(c.get(me.clone(), "vis")?, "cats")?,
                    &c.text(c.bin("+", s("cat"), local_i.clone())),
                )?,
                "visible",
                B(true),
            )?;
            match (|| -> Result<()> {
                c.call(
                    c.get(
                        c.get(
                            c.get(c.get(me.clone(), "vis")?, "cats")?,
                            &c.text(c.bin("+", s("cat"), local_i.clone())),
                        )?,
                        "ico",
                    )?,
                    "gotoAndStop",
                    vec![local_ntip.clone()],
                )?;
                Ok(())
            })() {
                Ok(()) => {}
                Err(Flow::Error(_)) => {
                    c.call(
                        c.get(
                            c.get(
                                c.get(c.get(me.clone(), "vis")?, "cats")?,
                                &c.text(c.bin("+", s("cat"), local_i.clone())),
                            )?,
                            "ico",
                        )?,
                        "gotoAndStop",
                        vec![N(1.0)],
                    )?;
                }
                Err(other) => return Err(other),
            }
            continue;
        }
        c.set(
            c.get(
                c.get(c.get(me.clone(), "vis")?, "cats")?,
                &c.text(c.bin("+", s("cat"), local_i.clone())),
            )?,
            "visible",
            B(false),
        )?;
    }
    c.call(
        me.clone(),
        "selCat",
        vec![c.get(
            c.get(me.clone(), "cat")?,
            &c.text(c.get(me.clone(), "page2")?),
        )?],
    )?;
    Ok(U)
}

// @as3 ported fe.inter.PipPage.onMouseWheel1 | Rust implementation with shared game objects.
pub(super) fn pip_page_on_mouse_wheel1(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    if get_bool(c, &c.get(c.get(c.class("World"), "w")?, "ctr")?, "setkeyOn")? {
        return Ok(U);
    }
    match (|| -> Result<()> {
        if ((get_bool(c, &c.get(me.clone(), "vis")?, "scText")?
            && get_bool(c, &c.get(c.get(me.clone(), "vis")?, "scText")?, "visible")?)
            && c.truth(c.bin(
                ">",
                c.get(c.get(me.clone(), "vis")?, "mouseX")?,
                c.get(c.get(c.get(me.clone(), "vis")?, "info")?, "x")?,
            )))
        {
            return Err(Flow::Return(c.coerce(U, "void")));
        }
        Ok(())
    })() {
        Ok(()) => {}
        Err(Flow::Error(_)) => {}
        Err(other) => return Err(other),
    }
    c.call(me.clone(), "scroll", vec![c.get(arg_1.clone(), "delta")?])?;
    if !(get_bool(c, &c.get(c.get(me.clone(), "vis")?, "scBar")?, "visible")?) {
        return Ok(U);
    }
    if (get_num(c, &arg_1, "delta")? < 0.0) {
        {
            let receiver = c.get(
                c.cast(c.get(arg_1.clone(), "currentTarget")?, "MovieClip", false),
                "scBar",
            )?;
            let field = "scrollPosition";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("+", old, N(1.0)))?;
        }
    }
    if (get_num(c, &arg_1, "delta")? > 0.0) {
        {
            let receiver = c.get(
                c.cast(c.get(arg_1.clone(), "currentTarget")?, "MovieClip", false),
                "scBar",
            )?;
            let field = "scrollPosition";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("-", old, N(1.0)))?;
        }
    }
    c.call(arg_1.clone(), "stopPropagation", vec![])?;
    Ok(U)
}

// @as3 ported fe.inter.PipPageInfo.onMouseUp | Rust implementation with shared game objects.
pub(super) fn pip_page_info_on_mouse_up(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call(
        c.get(c.get(me.clone(), "visMap")?, "vmap")?,
        "stopDrag",
        vec![],
    )?;
    c.call(me.clone(), "setMapSize", vec![])?;
    Ok(U)
}

// @as3 ported fe.inter.PipPageInfo.funZoomP | Rust implementation with shared game objects.
pub(super) fn pip_page_info_fun_zoom_p(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    {
        let receiver = me.clone();
        let field = "mapScale";
        let old = c.get(receiver.clone(), field)?;
        c.set(receiver, field, c.bin("+", old, N(1.0)))?;
    }
    c.call(
        me.clone(),
        "setMapSize",
        vec![
            N(get_num(c, &c.get(c.get(me.clone(), "visMap")?, "fon")?, "width")? / 2.0),
            N(get_num(c, &c.get(c.get(me.clone(), "visMap")?, "fon")?, "height")? / 2.0),
        ],
    )?;
    Ok(U)
}

// @as3 ported fe.inter.PipPageInfo.funZoomM | Rust implementation with shared game objects.
pub(super) fn pip_page_info_fun_zoom_m(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    {
        let receiver = me.clone();
        let field = "mapScale";
        let old = c.get(receiver.clone(), field)?;
        c.set(receiver, field, c.bin("-", old, N(1.0)))?;
    }
    c.call(
        me.clone(),
        "setMapSize",
        vec![
            N(get_num(c, &c.get(c.get(me.clone(), "visMap")?, "fon")?, "width")? / 2.0),
            N(get_num(c, &c.get(c.get(me.clone(), "visMap")?, "fon")?, "height")? / 2.0),
        ],
    )?;
    Ok(U)
}

// @as3 ported fe.inter.PipPageInfo.scroll | Rust implementation with shared game objects.
pub(super) fn pip_page_info_scroll(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(
        c.num(args.first().cloned().unwrap_or(N(0.0))),
    )));
    if c.equal(c.get(me.clone(), "page2")?, N(1.0)) {
        if (c.num(arg_1.clone()) > 0.0) {
            {
                let receiver = me.clone();
                let field = "mapScale";
                let old = c.get(receiver.clone(), field)?;
                c.set(receiver, field, c.bin("+", old, N(1.0)))?;
            }
        }
        if (c.num(arg_1.clone()) < 0.0) {
            {
                let receiver = me.clone();
                let field = "mapScale";
                let old = c.get(receiver.clone(), field)?;
                c.set(receiver, field, c.bin("-", old, N(1.0)))?;
            }
        }
        c.call(
            me.clone(),
            "setMapSize",
            vec![
                c.get(c.get(me.clone(), "visMap")?, "mouseX")?,
                c.get(c.get(me.clone(), "visMap")?, "mouseY")?,
            ],
        )?;
    }
    Ok(U)
}

// @as3 ported fe.inter.PipPageStat.setSigns | Rust implementation with shared game objects.
pub(super) fn pip_page_stat_set_signs(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call_super(me.clone(), "PipPageStat", "setSigns", vec![])?;
    if (get_num(c, &c.get(me.clone(), "pers")?, "skillPoint")? > 0.0) {
        c.set(c.get(me.clone(), "signs")?, &c.text(N(2.0)), N(1.0))?;
    }
    if (get_num(c, &c.get(me.clone(), "pers")?, "perkPoint")? > 0.0) {
        c.set(c.get(me.clone(), "signs")?, &c.text(N(3.0)), N(1.0))?;
    }
    if (((((get_num(c, &c.get(c.get(me.clone(), "gg")?, "pers")?, "headHP")?
        / get_num(c, &c.get(c.get(me.clone(), "gg")?, "pers")?, "inMaxHP")?)
        < 0.25)
        || ((get_num(c, &c.get(c.get(me.clone(), "gg")?, "pers")?, "torsHP")?
            / get_num(c, &c.get(c.get(me.clone(), "gg")?, "pers")?, "inMaxHP")?)
            < 0.25))
        || ((get_num(c, &c.get(c.get(me.clone(), "gg")?, "pers")?, "legsHP")?
            / get_num(c, &c.get(c.get(me.clone(), "gg")?, "pers")?, "inMaxHP")?)
            < 0.25))
        || ((get_num(c, &c.get(c.get(me.clone(), "gg")?, "pers")?, "bloodHP")?
            / get_num(c, &c.get(c.get(me.clone(), "gg")?, "pers")?, "inMaxHP")?)
            < 0.25))
    {
        c.set(c.get(me.clone(), "signs")?, &c.text(N(5.0)), N(3.0))?;
    } else {
        if (((((get_num(c, &c.get(c.get(me.clone(), "gg")?, "pers")?, "headHP")?
            / get_num(c, &c.get(c.get(me.clone(), "gg")?, "pers")?, "inMaxHP")?)
            < 0.5)
            || ((get_num(c, &c.get(c.get(me.clone(), "gg")?, "pers")?, "torsHP")?
                / get_num(c, &c.get(c.get(me.clone(), "gg")?, "pers")?, "inMaxHP")?)
                < 0.5))
            || ((get_num(c, &c.get(c.get(me.clone(), "gg")?, "pers")?, "legsHP")?
                / get_num(c, &c.get(c.get(me.clone(), "gg")?, "pers")?, "inMaxHP")?)
                < 0.5))
            || ((get_num(c, &c.get(c.get(me.clone(), "gg")?, "pers")?, "bloodHP")?
                / get_num(c, &c.get(c.get(me.clone(), "gg")?, "pers")?, "inMaxHP")?)
                < 0.5))
        {
            c.set(c.get(me.clone(), "signs")?, &c.text(N(5.0)), N(2.0))?;
        }
    }
    Ok(U)
}

// @as3 ported fe.inter.PipPageVault.setStatItem | Rust implementation with shared game objects.
pub(super) fn pip_page_vault_set_stat_item(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let arg_2 = arg(args, 1);
    let local_item = arg_1.clone();
    let local_obj = arg_2.clone();
    c.set(
        c.get(local_item.clone(), "id")?,
        "text",
        c.get(local_obj.clone(), "id")?,
    )?;
    c.set(c.get(local_item.clone(), "id")?, "visible", B(false))?;
    c.set(c.get(local_item.clone(), "cat")?, "visible", B(false))?;
    c.set(c.get(local_item.clone(), "nazv")?, "alpha", N(1.0))?;
    match (|| -> Result<()> {
        c.call(
            c.get(local_item.clone(), "trol")?,
            "gotoAndStop",
            vec![c.get(local_obj.clone(), "tip")?],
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
    c.set(
        c.get(local_item.clone(), "id")?,
        "text",
        c.get(local_obj.clone(), "id")?,
    )?;
    c.set(
        c.get(local_item.clone(), "nazv")?,
        "text",
        c.get(local_obj.clone(), "nazv")?,
    )?;
    c.set(c.get(local_item.clone(), "nazv")?, "alpha", N(1.0))?;
    if c.equal(c.get(local_obj.clone(), "kol")?, N(0.0)) {
        c.set(c.get(local_item.clone(), "nazv")?, "alpha", N(0.5))?;
    }
    c.set(
        c.get(local_item.clone(), "cat")?,
        "text",
        c.get(local_obj.clone(), "tip")?,
    )?;
    c.set(
        c.get(local_item.clone(), "mass")?,
        "text",
        if get_bool(c, &c.get(c.class("World"), "w")?, "hardInv")? {
            c.get(local_obj.clone(), "mass")?
        } else {
            s("")
        },
    )?;
    c.set(
        c.get(local_item.clone(), "mass2")?,
        "text",
        if get_bool(c, &c.get(c.class("World"), "w")?, "hardInv")? {
            c.call(
                c.class("Res"),
                "numb",
                vec![N(
                    get_num(c, &local_obj, "mass")? * get_num(c, &local_obj, "kol")?
                )],
            )?
        } else {
            s("")
        },
    )?;
    c.set(
        c.get(local_item.clone(), "kol")?,
        "text",
        c.get(local_obj.clone(), "kol")?,
    )?;
    c.set(
        c.get(local_item.clone(), "ns")?,
        "maximum",
        c.bin(
            "+",
            c.get(local_obj.clone(), "kol")?,
            c.get(local_obj.clone(), "vault")?,
        ),
    )?;
    c.set(
        c.get(local_item.clone(), "ns")?,
        "value",
        c.get(local_obj.clone(), "vault")?,
    )?;
    Ok(U)
}
