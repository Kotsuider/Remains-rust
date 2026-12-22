use super::*;

// @as3 ported fe.inter.Sats.clearAll | Rust implementation with shared game objects.
pub(super) fn sats_clear_all(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let queue = c.get(me.clone(), "que")?;
    let count = get_num(c, &queue, "length")? as usize;
    for _ in 0..count {
        c.tick()?;
        remove_front(c, &queue)?;
    }
    c.set(me.clone(), "odv", c.get(me, "od")?)?;
    refresh_points(c)
}

// @as3 ported fe.inter.Sats.act | Rust implementation with shared game objects.
pub(super) fn sats_act(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let queue = c.get(me.clone(), "que")?;
    let shot = c.get(queue.clone(), "0")?;
    let remaining = get_num(c, &me, "od")? - get_num(c, &shot, "cons")?;
    c.set(me.clone(), "od", N(remaining))?;
    refresh_points(c)?;
    let rounds = get_num(c, &shot, "kol")?;
    if rounds > 1. && c.num(c.call(c.get(me, "weapon")?, "status", vec![])?) <= 1. {
        c.set(shot.clone(), "kol", N(rounds - 1.))?;
        c.set(shot, "begined", B(true))?;
    } else {
        remove_front(c, &queue)?;
    }
    Ok(U)
}

// @as3 ported fe.inter.Stand.createWeaponLists | Rust implementation with shared game objects.
pub(super) fn stand_create_weapon_lists(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(c.num(arg(args, 0)))));
    let mut local_weap = U;
    let mut local_item = U;
    let mut local_inf_ico = Null;
    let mut local_r = N(f64::NAN);
    let mut local_v_weapon = Null;
    let local_n = N(f64::from(to_i32(c.num(arg_1.clone()))));
    let local_levels = c.array(vec![N(0.0), N(0.0), N(0.0), N(0.0), N(0.0), N(0.0), N(0.0)]);
    let mut local_stolb = N(f64::from(to_i32(c.num(N(-c.num(N(1.0)))))));
    let mut _local_err = U;
    for item in c.items(
        c.select(
            c.get(c.get(c.class("AllData"), "d")?, "weapon")?,
            |candidate| Ok(c.truth(B(get_num(c, &candidate, "@tip")? > 0.0))),
        )?,
        true,
    )? {
        local_weap = c.coerce(item, "*");
        if (get_num(c, &local_weap, "@nostand")? <= 0.0) {
            if ((((((c.equal(local_n.clone(), N(0.0))
                && c.equal(c.get(local_weap.clone(), "@skill")?, N(1.0)))
                || (c.equal(local_n.clone(), N(1.0))
                    && c.equal(c.get(local_weap.clone(), "@skill")?, N(2.0))))
                || (c.equal(local_n.clone(), N(2.0))
                    && c.equal(c.get(local_weap.clone(), "@skill")?, N(4.0))))
                || (c.equal(local_n.clone(), N(3.0))
                    && c.equal(c.get(local_weap.clone(), "@skill")?, N(5.0))))
                || (c.equal(local_n.clone(), N(4.0))
                    && c.equal(c.get(local_weap.clone(), "@skill")?, N(3.0))))
                || (c.equal(local_n.clone(), N(5.0))
                    && (get_num(c, &local_weap, "@skill")? >= 6.0)))
            {
                local_item = c.create("itemStand", vec![])?;
                if c.equal(c.get(local_weap.clone(), "@tip")?, N(5.0)) {
                    local_stolb = N(f64::from(to_i32(c.num(c.bin(
                        "+",
                        local_stolb.clone(),
                        N(1.0),
                    )))));
                    if c.truth(c.bin(">=", local_stolb.clone(), c.get(me.clone(), "kolLevels")?)) {
                        local_stolb = N(f64::from(to_i32(c.num(N(0.0)))));
                    }
                } else {
                    local_stolb = N(f64::from(to_i32(c.num(N(f64::from(to_i32(get_num(
                        c,
                        &local_weap,
                        "@lvl",
                    )?)))))));
                }
                {
                    let receiver = local_levels.clone();
                    let field = &c.text(local_stolb.clone());
                    let old = c.get(receiver.clone(), field)?;
                    c.set(receiver, field, c.bin("+", old, N(1.0)))?;
                }
                c.set(
                    local_item.clone(),
                    "x",
                    c.bin("+", N(80.0), N(c.num(local_stolb.clone()) * 160.0)),
                )?;
                c.set(
                    local_item.clone(),
                    "y",
                    c.bin(
                        "+",
                        N(40.0),
                        N(get_num(c, &local_levels, &c.text(local_stolb.clone()))? * 100.0),
                    ),
                )?;
                c.set(
                    c.get(local_item.clone(), "id")?,
                    "text",
                    c.get(local_weap.clone(), "@id")?,
                )?;
                c.set(c.get(local_item.clone(), "id")?, "visible", B(false))?;
                c.set(c.get(local_item.clone(), "dop")?, "visible", B(false))?;
                c.call(c.get(local_item.clone(), "goldstar")?, "stop", vec![])?;
                c.set(
                    c.get(local_item.clone(), "nazv")?,
                    "text",
                    c.call(
                        c.class("Res"),
                        "txt",
                        vec![s("w"), c.get(local_weap.clone(), "@id")?],
                    )?,
                )?;
                local_r = N(1.0);
                if c.equal(c.get(local_weap.clone(), "@tip")?, N(5.0)) {
                    local_inf_ico = c.create("itemIco", vec![])?;
                    match (|| -> Result<()> {
                        c.call(
                            local_inf_ico.clone(),
                            "gotoAndStop",
                            vec![c.get(local_weap.clone(), "@id")?],
                        )?;
                        Ok(())
                    })() {
                        Ok(()) => {}
                        Err(Flow::Error(message)) => {
                            _local_err = S(message);
                            c.call(local_inf_ico.clone(), "stop", vec![])?;
                        }
                        Err(other) => return Err(other),
                    }
                    c.set(
                        c.get(local_item.clone(), "goldstar")?,
                        "y",
                        N(-c.num(N(85.0))),
                    )?;
                    c.set(c.get(local_item.clone(), "zad")?, "scaleY", N(1.35))?;
                    c.set(
                        local_item.clone(),
                        "y",
                        c.bin(
                            "+",
                            N(40.0),
                            N(get_num(c, &local_levels, &c.text(local_stolb.clone()))? * 140.0),
                        ),
                    )?;
                    if (get_num(c, &local_weap, "@spell")? > 0.0) {
                        c.set(
                            c.get(local_item.clone(), "nazv")?,
                            "text",
                            c.call(
                                c.class("Res"),
                                "txt",
                                vec![s("i"), c.get(local_weap.clone(), "@id")?],
                            )?,
                        )?;
                    }
                } else {
                    local_v_weapon = Null;
                    if (c.truth(c.call(c.get(local_weap.clone(), "vis")?, "length", vec![])?)
                        && c.truth(c.call(
                            c.get(c.get(c.get(local_weap.clone(), "vis")?, "0")?, "@vico")?,
                            "length",
                            vec![],
                        )?))
                    {
                        local_v_weapon = c.call(
                            c.class("Res"),
                            "getClass",
                            vec![
                                c.get(c.get(c.get(local_weap.clone(), "vis")?, "0")?, "@vico")?,
                                Null,
                            ],
                        )?;
                    }
                    if is_nullish(&local_v_weapon) {
                        local_v_weapon = c.call(
                            c.class("Res"),
                            "getClass",
                            vec![
                                c.bin("+", s("vis"), c.get(local_weap.clone(), "@id")?),
                                Null,
                            ],
                        )?;
                    }
                    if !is_nullish(&local_v_weapon) {
                        local_inf_ico = c.create(&c.class_name(local_v_weapon.clone()), vec![])?;
                    }
                }
                if (c.truth(c.call(c.get(local_weap.clone(), "vis")?, "length", vec![])?)
                    && c.truth(c.call(
                        c.get(c.get(local_weap.clone(), "vis")?, "@icomult")?,
                        "length",
                        vec![],
                    )?))
                {
                    local_r = N(c.num(c.set(
                        local_inf_ico.clone(),
                        "scaleX",
                        c.set(
                            local_inf_ico.clone(),
                            "scaleY",
                            c.get(c.get(local_weap.clone(), "vis")?, "@icomult")?,
                        )?,
                    )?));
                }
                c.set(
                    local_inf_ico.clone(),
                    "x",
                    N((-c.num(c.get(
                        c.call(
                            local_inf_ico.clone(),
                            "getRect",
                            vec![local_inf_ico.clone()],
                        )?,
                        "left",
                    )?) * c.num(local_r.clone()))
                        - (get_num(c, &local_inf_ico, "width")? / 2.0)),
                )?;
                c.set(
                    local_inf_ico.clone(),
                    "y",
                    N(-c.num(c.get(local_inf_ico.clone(), "height")?)
                        - get_num(
                            c,
                            &c.call(
                                local_inf_ico.clone(),
                                "getRect",
                                vec![local_inf_ico.clone()],
                            )?,
                            "top",
                        )?),
                )?;
                c.call(local_inf_ico.clone(), "stop", vec![])?;
                if get_bool(c, &local_inf_ico, "lez")? {
                    c.call(c.get(local_inf_ico.clone(), "lez")?, "stop", vec![])?;
                }
                c.call(
                    c.get(local_item.clone(), "weapon")?,
                    "addChild",
                    vec![local_inf_ico.clone()],
                )?;
                if (c.num(c.call(c.get(local_weap.clone(), "char")?, "length", vec![])?) > 1.0) {
                    if c.truth(c.call(
                        c.class("Res"),
                        "istxt",
                        vec![
                            s("w"),
                            c.bin("+", c.get(local_weap.clone(), "@id")?, s("^1")),
                        ],
                    )?) {
                        c.set(
                            c.get(local_item.clone(), "nazv2")?,
                            "text",
                            c.call(
                                c.class("Res"),
                                "txt",
                                vec![
                                    s("w"),
                                    c.bin("+", c.get(local_weap.clone(), "@id")?, s("^1")),
                                ],
                            )?,
                        )?;
                    } else {
                        c.set(
                            c.get(local_item.clone(), "nazv2")?,
                            "text",
                            c.bin(
                                "+",
                                c.call(
                                    c.class("Res"),
                                    "txt",
                                    vec![s("w"), c.get(local_weap.clone(), "@id")?],
                                )?,
                                c.get(c.class("Weapon"), "variant2")?,
                            ),
                        )?;
                    }
                    c.set(c.get(local_item.clone(), "dop")?, "text", s("1"))?;
                    c.call(
                        c.get(local_item.clone(), "goldstar")?,
                        "gotoAndStop",
                        vec![N(2.0)],
                    )?;
                    local_v_weapon = c.call(
                        c.class("Res"),
                        "getClass",
                        vec![
                            c.bin(
                                "+",
                                c.bin("+", s("vis"), c.get(local_weap.clone(), "@id")?),
                                s("_1"),
                            ),
                            Null,
                        ],
                    )?;
                    if !is_nullish(&local_v_weapon) {
                        local_inf_ico = c.create(&c.class_name(local_v_weapon.clone()), vec![])?;
                        c.set(
                            local_inf_ico.clone(),
                            "x",
                            N((-c.num(c.get(
                                c.call(
                                    local_inf_ico.clone(),
                                    "getRect",
                                    vec![local_inf_ico.clone()],
                                )?,
                                "left",
                            )?) * c.num(local_r.clone()))
                                - (get_num(c, &local_inf_ico, "width")? / 2.0)),
                        )?;
                        c.set(
                            local_inf_ico.clone(),
                            "y",
                            N(-c.num(c.get(local_inf_ico.clone(), "height")?)
                                - get_num(
                                    c,
                                    &c.call(
                                        local_inf_ico.clone(),
                                        "getRect",
                                        vec![local_inf_ico.clone()],
                                    )?,
                                    "top",
                                )?),
                        )?;
                        c.call(local_inf_ico.clone(), "stop", vec![])?;
                        if get_bool(c, &local_inf_ico, "lez")? {
                            c.call(c.get(local_inf_ico.clone(), "lez")?, "stop", vec![])?;
                        }
                        c.call(
                            c.get(local_item.clone(), "weapon2")?,
                            "addChild",
                            vec![local_inf_ico.clone()],
                        )?;
                        c.set(c.get(local_item.clone(), "dop")?, "text", s("2"))?;
                    }
                }
                c.call(
                    c.get(c.get(me.clone(), "pages")?, &c.text(local_n.clone()))?,
                    "addChild",
                    vec![local_item.clone()],
                )?;
                c.set(
                    c.get(me.clone(), "weapons")?,
                    &c.text(c.get(local_weap.clone(), "@id")?),
                    local_item.clone(),
                )?;
            }
        }
    }
    Ok(U)
}

// @as3 ported fe.inter.Stand.createArtList | Rust implementation with shared game objects.
pub(super) fn stand_create_art_list(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(c.num(arg(args, 0)))));
    let mut value_3 = U;
    let mut value_2 = N(0.0);
    while (c.num(value_2.clone()) < 6.0) {
        c.tick()?;
        value_3 = c.create("itemArt", vec![])?;
        c.set(
            value_3.clone(),
            "x",
            c.bin("+", N(80.0), N(c.num(value_2.clone()) * 160.0)),
        )?;
        c.set(value_3.clone(), "y", N(40.0))?;
        c.call(
            c.get(value_3.clone(), "art")?,
            "gotoAndStop",
            vec![c.get(c.get(me.clone(), "ls")?, &c.text(value_2.clone()))?],
        )?;
        c.set(
            c.get(value_3.clone(), "nazv")?,
            "text",
            c.call(
                c.class("Res"),
                "txt",
                vec![
                    s("i"),
                    c.get(c.get(me.clone(), "ls")?, &c.text(value_2.clone()))?,
                ],
            )?,
        )?;
        c.set(
            c.get(value_3.clone(), "id")?,
            "text",
            c.get(c.get(me.clone(), "ls")?, &c.text(value_2.clone()))?,
        )?;
        c.set(c.get(value_3.clone(), "id")?, "visible", B(false))?;
        c.call(
            c.get(c.get(me.clone(), "pages")?, &c.text(arg_1.clone()))?,
            "addChild",
            vec![value_3.clone()],
        )?;
        c.set(
            c.get(me.clone(), "arts")?,
            &c.text(value_2.clone()),
            value_3.clone(),
        )?;
        value_2 = c.bin("+", value_2.clone(), N(1.0));
    }
    Ok(U)
}

// @as3 ported fe.inter.Stand.createArmorList | Rust implementation with shared game objects.
pub(super) fn stand_create_armor_list(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(c.num(arg(args, 0)))));
    let mut value_7 = U;
    let mut value_8 = U;
    let mut value_9 = N(f64::from(to_i32(c.num(N(0.0)))));
    let mut value_10 = N(f64::from(to_i32(c.num(N(0.0)))));
    let mut value_11 = Null;
    let mut value_12 = Null;
    let mut value_13 = Null;
    let mut value_2 = N(f64::from(to_i32(c.num(N(0.0)))));
    let mut value_3 = N(f64::from(to_i32(c.num(N(0.0)))));
    let value_4 = c.create("visBodyStay", vec![])?;
    let value_5 = N(1.5);
    let _value_6 = c.get(c.class("Appear"), "ggArmorId")?;
    let mut _local_err = U;
    c.set(c.class("Appear"), "transp", B(true))?;
    for item in c.items(c.get(c.get(c.class("AllData"), "d")?, "armor")?, true)? {
        value_7 = c.coerce(item, "*");
        if !((c.equal(arg_1.clone(), N(6.0)) && (get_num(c, &value_7, "@tip")? > 1.0))
            || (c.equal(arg_1.clone(), N(7.0))
                && !c.equal(c.get(value_7.clone(), "@tip")?, N(3.0))))
        {
            value_8 = c.create("itemArt", vec![])?;
            c.set(
                value_8.clone(),
                "x",
                c.bin("+", N(80.0), N(c.num(value_2.clone()) * 160.0)),
            )?;
            c.set(value_8.clone(), "y", N(c.num(value_3.clone()) * 180.0))?;
            if (c.num({
                let old = value_2.clone();
                value_2 = c.coerce(c.bin("+", old.clone(), N(1.)), "int");
                value_2.clone()
            }) >= 6.0)
            {
                value_2 = N(f64::from(to_i32(c.num(N(0.0)))));
                value_3 = N(f64::from(to_i32(c.num(c.bin(
                    "+",
                    value_3.clone(),
                    N(1.0),
                )))));
            }
            c.set(
                c.get(value_8.clone(), "id")?,
                "text",
                c.get(value_7.clone(), "@id")?,
            )?;
            c.set(c.get(value_8.clone(), "id")?, "visible", B(false))?;
            c.set(
                c.get(value_8.clone(), "nazv")?,
                "text",
                c.call(
                    c.class("Res"),
                    "txt",
                    vec![s("a"), c.get(value_7.clone(), "@id")?],
                )?,
            )?;
            c.call(
                c.get(c.get(me.clone(), "pages")?, &c.text(arg_1.clone()))?,
                "addChild",
                vec![value_8.clone()],
            )?;
            c.set(
                c.get(me.clone(), "armors")?,
                &c.text(c.get(value_7.clone(), "@id")?),
                value_8.clone(),
            )?;
            if c.equal(arg_1.clone(), N(6.0)) {
                c.set(
                    c.get(c.class("World"), "w")?,
                    "armorWork",
                    c.get(value_7.clone(), "@id")?,
                )?;
                c.call(value_4.clone(), "gotoAndStop", vec![N(2.0)])?;
                c.call(value_4.clone(), "gotoAndStop", vec![N(1.0)])?;
                value_9 = N(f64::from(to_i32(c.num(c.bin(
                    "+",
                    N(get_num(c, &value_4, "width")? * c.num(value_5.clone())),
                    N(2.0),
                )))));
                value_10 = N(f64::from(to_i32(c.num(c.bin(
                    "+",
                    N(get_num(c, &value_4, "height")? * c.num(value_5.clone())),
                    N(2.0),
                )))));
                value_11 = c.create("Matrix", vec![])?;
                c.set(
                    value_11.clone(),
                    "tx",
                    c.bin(
                        "+",
                        N(-c.num(c.get(
                            c.call(value_4.clone(), "getRect", vec![value_4.clone()])?,
                            "left",
                        )?)),
                        N(1.0),
                    ),
                )?;
                c.set(
                    value_11.clone(),
                    "ty",
                    c.bin(
                        "+",
                        N(-c.num(c.get(
                            c.call(value_4.clone(), "getRect", vec![value_4.clone()])?,
                            "top",
                        )?)),
                        N(1.0),
                    ),
                )?;
                c.call(
                    value_11.clone(),
                    "scale",
                    vec![value_5.clone(), value_5.clone()],
                )?;
                match (|| -> Result<()> {
                    c.set(
                        c.get(value_4.clone(), "pip1")?,
                        "visible",
                        c.set(
                            c.get(c.get(value_4.clone(), "sleg1")?, "mark")?,
                            "visible",
                            c.set(
                                c.get(c.get(value_4.clone(), "sleg2")?, "mark")?,
                                "visible",
                                c.set(
                                    c.get(
                                        c.get(c.get(value_4.clone(), "head")?, "morda")?,
                                        "magic",
                                    )?,
                                    "visible",
                                    c.set(
                                        c.get(
                                            c.get(c.get(value_4.clone(), "head")?, "morda")?,
                                            "eye",
                                        )?,
                                        "visible",
                                        B(false),
                                    )?,
                                )?,
                            )?,
                        )?,
                    )?;
                    Ok(())
                })() {
                    Ok(()) => {}
                    Err(Flow::Error(message)) => {
                        _local_err = S(message);
                    }
                    Err(other) => return Err(other),
                }
                value_12 = c.create(
                    "BitmapData",
                    vec![value_9.clone(), value_10.clone(), B(true), N(0.0)],
                )?;
                c.call(
                    value_12.clone(),
                    "draw",
                    vec![value_4.clone(), value_11.clone()],
                )?;
                value_13 = c.create("Bitmap", vec![value_12.clone()])?;
                c.call(
                    c.get(value_8.clone(), "art")?,
                    "addChild",
                    vec![value_13.clone()],
                )?;
                c.set(
                    value_13.clone(),
                    "x",
                    N((-c.num(c.get(value_13.clone(), "width")?) / 2.0) - 10.0),
                )?;
                c.set(value_13.clone(), "y", N(100.0))?;
            } else {
                if c.equal(arg_1.clone(), N(7.0)) {
                    c.call(
                        c.get(value_8.clone(), "art")?,
                        "gotoAndStop",
                        vec![c.get(value_7.clone(), "@id")?],
                    )?;
                    c.set(c.get(value_8.clone(), "art")?, "y", N(100.0))?;
                }
            }
        }
    }
    c.set(c.class("Appear"), "transp", B(false))?;
    c.set(c.get(c.class("World"), "w")?, "armorWork", s(""))?;
    Ok(U)
}

fn remove_front(c: &Runtime, queue: &V) -> Result<()> {
    let shot = c.call(queue.clone(), "shift", vec![])?;
    c.call(shot, "remove", vec![])?;
    Ok(())
}
fn refresh_points(c: &Runtime) -> Result<V> {
    let gui = c.get(c.get(c.class("World"), "w")?, "gui")?;
    c.call(gui, "setOd", vec![])?;
    Ok(U)
}
