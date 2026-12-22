use super::*;

// @as3 ported fe.loc.Area.setLift | Rust implementation with shared game objects.
pub(super) fn area_set_lift(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_2 = U;
    let mut value_1 = c.get(me.clone(), "bx")?;
    while c.truth(c.bin(
        "<",
        value_1.clone(),
        c.bin("+", c.get(me.clone(), "bx")?, c.get(me.clone(), "rx")?),
    )) {
        c.tick()?;
        value_2 = c.bin(
            "+",
            N(get_num(c, &me, "by")? - get_num(c, &me, "ry")?),
            N(1.0),
        );
        while c.truth(c.bin("<=", value_2.clone(), c.get(me.clone(), "by")?)) {
            c.tick()?;
            c.set(
                c.call(
                    c.get(me.clone(), "loc")?,
                    "getTile",
                    vec![value_1.clone(), value_2.clone()],
                )?,
                "grav",
                if get_bool(c, &me, "enabled")? {
                    c.get(me.clone(), "lift")?
                } else {
                    N(1.0)
                },
            )?;
            value_2 = c.bin("+", value_2.clone(), N(1.0));
        }
        value_1 = c.bin("+", value_1.clone(), N(1.0));
    }
    Ok(U)
}

// @as3 ported fe.loc.Location.setDoor | Rust implementation with shared game objects.
pub(super) fn location_set_door(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(c.num(arg(args, 0)))));
    let arg_2 = N(f64::from(to_i32(
        c.num(args.get(1).cloned().unwrap_or(N(2.0))),
    )));
    let mut value_3 = N(f64::from(to_i32(c.num(N(0.0)))));
    if (c.num(arg_2.clone()) < 2.0) {
        return Ok(U);
    }
    let mut value_4 = B(false);
    if (c.num(arg_1.clone()) > 21.0) {
        return Ok(U);
    }
    if (c.num(arg_1.clone()) >= 17.0) {
        value_3 = N(f64::from(to_i32(c.num(c.bin(
            "+",
            N((c.num(arg_1.clone()) - 17.0) * 9.0),
            N(4.0),
        )))));
        value_4 = B(c.truth({
            let lhs = B(c.truth(c.call(
                c.get(
                    c.get(
                        c.get(me.clone(), "space")?,
                        &c.text(c.bin("+", value_3.clone(), N(1.0))),
                    )?,
                    &c.text(N(0.0)),
                )?,
                "hole",
                vec![],
            )?));
            if !c.truth(lhs.clone()) {
                value_4.clone()
            } else {
                lhs
            }
        }));
        value_4 = B(c.truth({
            let lhs = B(c.truth(c.call(
                c.get(
                    c.get(
                        c.get(me.clone(), "space")?,
                        &c.text(c.bin("+", value_3.clone(), N(2.0))),
                    )?,
                    &c.text(N(0.0)),
                )?,
                "hole",
                vec![],
            )?));
            if !c.truth(lhs.clone()) {
                value_4.clone()
            } else {
                lhs
            }
        }));
        c.call(
            c.get(
                c.get(
                    c.get(me.clone(), "space")?,
                    &c.text(c.bin("+", value_3.clone(), N(1.0))),
                )?,
                &c.text(N(1.0)),
            )?,
            "hole",
            vec![],
        )?;
        c.call(
            c.get(
                c.get(
                    c.get(me.clone(), "space")?,
                    &c.text(c.bin("+", value_3.clone(), N(2.0))),
                )?,
                &c.text(N(1.0)),
            )?,
            "hole",
            vec![],
        )?;
        c.call(
            me.clone(),
            "setNoObj",
            vec![c.bin("+", value_3.clone(), N(1.0)), N(0.0), N(0.0), N(2.0)],
        )?;
        c.call(
            me.clone(),
            "setNoObj",
            vec![c.bin("+", value_3.clone(), N(2.0)), N(0.0), N(0.0), N(2.0)],
        )?;
        if (c.num(arg_2.clone()) > 2.0) {
            value_4 = B(c.truth({
                let lhs = B(c.truth(c.call(
                    c.get(
                        c.get(c.get(me.clone(), "space")?, &c.text(value_3.clone()))?,
                        &c.text(N(0.0)),
                    )?,
                    "hole",
                    vec![],
                )?));
                if !c.truth(lhs.clone()) {
                    value_4.clone()
                } else {
                    lhs
                }
            }));
            value_4 = B(c.truth({
                let lhs = B(c.truth(c.call(
                    c.get(
                        c.get(
                            c.get(me.clone(), "space")?,
                            &c.text(c.bin("+", value_3.clone(), N(3.0))),
                        )?,
                        &c.text(N(0.0)),
                    )?,
                    "hole",
                    vec![],
                )?));
                if !c.truth(lhs.clone()) {
                    value_4.clone()
                } else {
                    lhs
                }
            }));
            c.call(
                c.get(
                    c.get(c.get(me.clone(), "space")?, &c.text(value_3.clone()))?,
                    &c.text(N(1.0)),
                )?,
                "hole",
                vec![],
            )?;
            c.call(
                c.get(
                    c.get(
                        c.get(me.clone(), "space")?,
                        &c.text(c.bin("+", value_3.clone(), N(3.0))),
                    )?,
                    &c.text(N(1.0)),
                )?,
                "hole",
                vec![],
            )?;
            c.call(
                me.clone(),
                "setNoObj",
                vec![value_3.clone(), N(0.0), N(0.0), N(2.0)],
            )?;
            c.call(
                me.clone(),
                "setNoObj",
                vec![c.bin("+", value_3.clone(), N(3.0)), N(0.0), N(0.0), N(2.0)],
            )?;
        }
        if c.truth(value_4.clone()) {
            c.call(
                me.clone(),
                "addSignPost",
                vec![
                    c.bin("+", value_3.clone(), N(2.0)),
                    N(0.0),
                    N(-c.num(N(90.0))),
                ],
            )?;
        }
    } else {
        if (c.num(arg_1.clone()) >= 11.0) {
            value_3 = N(f64::from(to_i32(c.num(c.bin(
                "+",
                N((c.num(arg_1.clone()) - 11.0) * 4.0),
                N(3.0),
            )))));
            value_4 = B(c.truth({
                let lhs = B(c.truth(c.call(
                    c.get(
                        c.get(c.get(me.clone(), "space")?, &c.text(N(0.0)))?,
                        &c.text(value_3.clone()),
                    )?,
                    "hole",
                    vec![],
                )?));
                if !c.truth(lhs.clone()) {
                    value_4.clone()
                } else {
                    lhs
                }
            }));
            value_4 = B(c.truth({
                let lhs = B(c.truth(c.call(
                    c.get(
                        c.get(c.get(me.clone(), "space")?, &c.text(N(0.0)))?,
                        &c.text(N(c.num(value_3.clone()) - 1.0)),
                    )?,
                    "hole",
                    vec![],
                )?));
                if !c.truth(lhs.clone()) {
                    value_4.clone()
                } else {
                    lhs
                }
            }));
            c.call(
                c.get(
                    c.get(c.get(me.clone(), "space")?, &c.text(N(1.0)))?,
                    &c.text(value_3.clone()),
                )?,
                "hole",
                vec![],
            )?;
            c.call(
                c.get(
                    c.get(c.get(me.clone(), "space")?, &c.text(N(1.0)))?,
                    &c.text(N(c.num(value_3.clone()) - 1.0)),
                )?,
                "hole",
                vec![],
            )?;
            c.call(
                me.clone(),
                "setNoObj",
                vec![N(0.0), value_3.clone(), N(5.0), N(0.0)],
            )?;
            c.call(
                me.clone(),
                "setNoObj",
                vec![N(0.0), N(c.num(value_3.clone()) - 1.0), N(5.0), N(0.0)],
            )?;
            if (c.num(arg_2.clone()) > 2.0) {
                value_4 = B(c.truth({
                    let lhs = B(c.truth(c.call(
                        c.get(
                            c.get(c.get(me.clone(), "space")?, &c.text(N(0.0)))?,
                            &c.text(N(c.num(value_3.clone()) - 2.0)),
                        )?,
                        "hole",
                        vec![],
                    )?));
                    if !c.truth(lhs.clone()) {
                        value_4.clone()
                    } else {
                        lhs
                    }
                }));
                c.call(
                    c.get(
                        c.get(c.get(me.clone(), "space")?, &c.text(N(1.0)))?,
                        &c.text(N(c.num(value_3.clone()) - 2.0)),
                    )?,
                    "hole",
                    vec![],
                )?;
            }
            if c.truth(value_4.clone()) {
                c.call(
                    me.clone(),
                    "addSignPost",
                    vec![N(0.0), value_3.clone(), N(180.0)],
                )?;
            }
            c.call(
                me.clone(),
                "addEnSpawn",
                vec![
                    c.get(c.class("Tile"), "tileX")?,
                    N((c.num(c.bin("+", value_3.clone(), N(1.0)))
                        * get_num(c, &c.class("Tile"), "tileY")?)
                        - 1.0),
                ],
            )?;
        } else {
            if (c.num(arg_1.clone()) >= 6.0) {
                value_3 = N(f64::from(to_i32(c.num(c.bin(
                    "+",
                    N((c.num(arg_1.clone()) - 6.0) * 9.0),
                    N(4.0),
                )))));
                value_4 = B(c.truth({
                    let lhs = B(c.truth(c.call(
                        c.get(
                            c.get(
                                c.get(me.clone(), "space")?,
                                &c.text(c.bin("+", value_3.clone(), N(1.0))),
                            )?,
                            &c.text(N(get_num(c, &me, "spaceY")? - 1.0)),
                        )?,
                        "hole",
                        vec![],
                    )?));
                    if !c.truth(lhs.clone()) {
                        value_4.clone()
                    } else {
                        lhs
                    }
                }));
                value_4 = B(c.truth({
                    let lhs = B(c.truth(c.call(
                        c.get(
                            c.get(
                                c.get(me.clone(), "space")?,
                                &c.text(c.bin("+", value_3.clone(), N(2.0))),
                            )?,
                            &c.text(N(get_num(c, &me, "spaceY")? - 1.0)),
                        )?,
                        "hole",
                        vec![],
                    )?));
                    if !c.truth(lhs.clone()) {
                        value_4.clone()
                    } else {
                        lhs
                    }
                }));
                c.call(
                    c.get(
                        c.get(
                            c.get(me.clone(), "space")?,
                            &c.text(c.bin("+", value_3.clone(), N(1.0))),
                        )?,
                        &c.text(N(get_num(c, &me, "spaceY")? - 2.0)),
                    )?,
                    "hole",
                    vec![],
                )?;
                c.call(
                    c.get(
                        c.get(
                            c.get(me.clone(), "space")?,
                            &c.text(c.bin("+", value_3.clone(), N(2.0))),
                        )?,
                        &c.text(N(get_num(c, &me, "spaceY")? - 2.0)),
                    )?,
                    "hole",
                    vec![],
                )?;
                c.call(
                    me.clone(),
                    "setNoObj",
                    vec![
                        c.bin("+", value_3.clone(), N(1.0)),
                        N(get_num(c, &me, "spaceY")? - 1.0),
                        N(0.0),
                        N(-c.num(N(2.0))),
                    ],
                )?;
                c.call(
                    me.clone(),
                    "setNoObj",
                    vec![
                        c.bin("+", value_3.clone(), N(2.0)),
                        N(get_num(c, &me, "spaceY")? - 1.0),
                        N(0.0),
                        N(-c.num(N(2.0))),
                    ],
                )?;
                if (c.num(arg_2.clone()) > 2.0) {
                    value_4 = B(c.truth({
                        let lhs = B(c.truth(c.call(
                            c.get(
                                c.get(c.get(me.clone(), "space")?, &c.text(value_3.clone()))?,
                                &c.text(N(get_num(c, &me, "spaceY")? - 1.0)),
                            )?,
                            "hole",
                            vec![],
                        )?));
                        if !c.truth(lhs.clone()) {
                            value_4.clone()
                        } else {
                            lhs
                        }
                    }));
                    value_4 = B(c.truth({
                        let lhs = B(c.truth(c.call(
                            c.get(
                                c.get(
                                    c.get(me.clone(), "space")?,
                                    &c.text(c.bin("+", value_3.clone(), N(3.0))),
                                )?,
                                &c.text(N(get_num(c, &me, "spaceY")? - 1.0)),
                            )?,
                            "hole",
                            vec![],
                        )?));
                        if !c.truth(lhs.clone()) {
                            value_4.clone()
                        } else {
                            lhs
                        }
                    }));
                    c.call(
                        c.get(
                            c.get(c.get(me.clone(), "space")?, &c.text(value_3.clone()))?,
                            &c.text(N(get_num(c, &me, "spaceY")? - 2.0)),
                        )?,
                        "hole",
                        vec![],
                    )?;
                    c.call(
                        c.get(
                            c.get(
                                c.get(me.clone(), "space")?,
                                &c.text(c.bin("+", value_3.clone(), N(3.0))),
                            )?,
                            &c.text(N(get_num(c, &me, "spaceY")? - 2.0)),
                        )?,
                        "hole",
                        vec![],
                    )?;
                    c.call(
                        me.clone(),
                        "setNoObj",
                        vec![
                            value_3.clone(),
                            N(get_num(c, &me, "spaceY")? - 1.0),
                            N(0.0),
                            N(-c.num(N(2.0))),
                        ],
                    )?;
                    c.call(
                        me.clone(),
                        "setNoObj",
                        vec![
                            c.bin("+", value_3.clone(), N(3.0)),
                            N(get_num(c, &me, "spaceY")? - 1.0),
                            N(0.0),
                            N(-c.num(N(2.0))),
                        ],
                    )?;
                }
                if c.truth(value_4.clone()) {
                    c.call(
                        me.clone(),
                        "addSignPost",
                        vec![
                            c.bin("+", value_3.clone(), N(2.0)),
                            c.get(me.clone(), "spaceY")?,
                            N(90.0),
                        ],
                    )?;
                }
            } else {
                if (c.num(arg_1.clone()) < 0.0) {
                    return Ok(U);
                }
                value_3 = N(f64::from(to_i32(c.num(c.bin(
                    "+",
                    N(c.num(arg_1.clone()) * 4.0),
                    N(3.0),
                )))));
                value_4 = B(c.truth({
                    let lhs = B(c.truth(c.call(
                        c.get(
                            c.get(
                                c.get(me.clone(), "space")?,
                                &c.text(N(get_num(c, &me, "spaceX")? - 1.0)),
                            )?,
                            &c.text(value_3.clone()),
                        )?,
                        "hole",
                        vec![],
                    )?));
                    if !c.truth(lhs.clone()) {
                        value_4.clone()
                    } else {
                        lhs
                    }
                }));
                value_4 = B(c.truth({
                    let lhs = B(c.truth(c.call(
                        c.get(
                            c.get(
                                c.get(me.clone(), "space")?,
                                &c.text(N(get_num(c, &me, "spaceX")? - 1.0)),
                            )?,
                            &c.text(N(c.num(value_3.clone()) - 1.0)),
                        )?,
                        "hole",
                        vec![],
                    )?));
                    if !c.truth(lhs.clone()) {
                        value_4.clone()
                    } else {
                        lhs
                    }
                }));
                c.call(
                    c.get(
                        c.get(
                            c.get(me.clone(), "space")?,
                            &c.text(N(get_num(c, &me, "spaceX")? - 2.0)),
                        )?,
                        &c.text(value_3.clone()),
                    )?,
                    "hole",
                    vec![],
                )?;
                c.call(
                    c.get(
                        c.get(
                            c.get(me.clone(), "space")?,
                            &c.text(N(get_num(c, &me, "spaceX")? - 2.0)),
                        )?,
                        &c.text(N(c.num(value_3.clone()) - 1.0)),
                    )?,
                    "hole",
                    vec![],
                )?;
                c.call(
                    me.clone(),
                    "setNoObj",
                    vec![
                        N(get_num(c, &me, "spaceX")? - 1.0),
                        value_3.clone(),
                        N(-c.num(N(5.0))),
                        N(0.0),
                    ],
                )?;
                c.call(
                    me.clone(),
                    "setNoObj",
                    vec![
                        N(get_num(c, &me, "spaceX")? - 1.0),
                        N(c.num(value_3.clone()) - 1.0),
                        N(-c.num(N(5.0))),
                        N(0.0),
                    ],
                )?;
                if (c.num(arg_2.clone()) > 2.0) {
                    value_4 = B(c.truth({
                        let lhs = B(c.truth(c.call(
                            c.get(
                                c.get(
                                    c.get(me.clone(), "space")?,
                                    &c.text(N(get_num(c, &me, "spaceX")? - 1.0)),
                                )?,
                                &c.text(N(c.num(value_3.clone()) - 2.0)),
                            )?,
                            "hole",
                            vec![],
                        )?));
                        if !c.truth(lhs.clone()) {
                            value_4.clone()
                        } else {
                            lhs
                        }
                    }));
                    c.call(
                        c.get(
                            c.get(
                                c.get(me.clone(), "space")?,
                                &c.text(N(get_num(c, &me, "spaceX")? - 2.0)),
                            )?,
                            &c.text(N(c.num(value_3.clone()) - 2.0)),
                        )?,
                        "hole",
                        vec![],
                    )?;
                }
                if c.truth(value_4.clone()) {
                    c.call(
                        me.clone(),
                        "addSignPost",
                        vec![c.get(me.clone(), "spaceX")?, value_3.clone(), N(0.0)],
                    )?;
                }
                c.call(
                    me.clone(),
                    "addEnSpawn",
                    vec![
                        N((get_num(c, &me, "spaceX")? - 1.0)
                            * get_num(c, &c.class("Tile"), "tileX")?),
                        N((c.num(c.bin("+", value_3.clone(), N(1.0)))
                            * get_num(c, &c.class("Tile"), "tileY")?)
                            - 1.0),
                    ],
                )?;
            }
        }
    }
    Ok(U)
}

// @as3 ported fe.loc.Location.addObj | Rust implementation with shared game objects.
pub(super) fn location_add_obj(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    if get_bool(c, &arg_1, "in_chain")? {
        return Ok(U);
    }
    if !(get_bool(c, &me, "firstObj")?) {
        c.set(me.clone(), "firstObj", arg_1.clone())?;
    } else {
        c.set(c.get(me.clone(), "lastObj")?, "nobj", arg_1.clone())?;
        c.set(arg_1.clone(), "pobj", c.get(me.clone(), "lastObj")?)?;
    }
    c.set(arg_1.clone(), "nobj", Null)?;
    c.set(me.clone(), "lastObj", arg_1.clone())?;
    c.set(arg_1.clone(), "in_chain", B(true))?;
    if get_bool(c, &me, "active")? {
        c.call(arg_1.clone(), "addVisual", vec![])?;
    }
    Ok(U)
}

// @as3 ported fe.loc.Location.remObj | Rust implementation with shared game objects.
pub(super) fn location_rem_obj(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    if !(get_bool(c, &arg_1, "in_chain")?) {
        return Ok(U);
    }
    if get_bool(c, &arg_1, "nobj")? {
        c.set(
            c.get(arg_1.clone(), "nobj")?,
            "pobj",
            c.get(arg_1.clone(), "pobj")?,
        )?;
    } else {
        c.set(me.clone(), "lastObj", c.get(arg_1.clone(), "pobj")?)?;
    }
    if get_bool(c, &arg_1, "pobj")? {
        c.set(
            c.get(arg_1.clone(), "pobj")?,
            "nobj",
            c.get(arg_1.clone(), "nobj")?,
        )?;
    } else {
        c.set(me.clone(), "firstObj", c.get(arg_1.clone(), "nobj")?)?;
    }
    c.set(arg_1.clone(), "in_chain", B(false))?;
    c.set(arg_1.clone(), "nobj", c.set(arg_1.clone(), "pobj", Null)?)?;
    c.call(arg_1.clone(), "remVisual", vec![])?;
    Ok(U)
}

// @as3 ported fe.loc.Location.isLine | Rust implementation with shared game objects.
pub(super) fn location_is_line(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(c.num(arg(args, 0)));
    let arg_2 = N(c.num(arg(args, 1)));
    let arg_3 = N(c.num(arg(args, 2)));
    let arg_4 = N(c.num(arg(args, 3)));
    let arg_5 = args.get(4).cloned().unwrap_or(Null);
    let mut value_10 = Null;
    let value_6 = N(c.num(arg_3.clone()) - c.num(arg_1.clone()));
    let value_7 = N(c.num(arg_4.clone()) - c.num(arg_2.clone()));
    let value_8 = c.bin(
        "+",
        N((c.num(c.call(
            c.class("Math"),
            "max",
            vec![
                N((c.num(value_6.clone())).abs()),
                N((c.num(value_7.clone())).abs()),
            ],
        )?) / get_num(c, &c.class("World"), "maxdelta")?)
        .floor()),
        N(1.0),
    );
    let mut value_9 = N(1.0);
    while c.truth(c.bin("<", value_9.clone(), value_8.clone())) {
        c.tick()?;
        value_10 = c.call(
            c.get(c.get(c.class("World"), "w")?, "loc")?,
            "getAbsTile",
            vec![
                N((c.num(c.bin(
                    "+",
                    arg_1.clone(),
                    N((c.num(value_6.clone()) * c.num(value_9.clone())) / c.num(value_8.clone())),
                )))
                .floor()),
                N((c.num(c.bin(
                    "+",
                    arg_2.clone(),
                    N((c.num(value_7.clone()) * c.num(value_9.clone())) / c.num(value_8.clone())),
                )))
                .floor()),
            ],
        )?;
        if ((((c.equal(c.get(value_10.clone(), "phis")?, N(1.0))
            && c.truth(c.bin(
                ">=",
                c.bin(
                    "+",
                    arg_1.clone(),
                    N(
                        ((c.num(value_6.clone()) * c.num(value_9.clone()))
                            / c.num(value_8.clone())),
                    ),
                ),
                c.get(value_10.clone(), "phX1")?,
            )))
            && c.truth(c.bin(
                "<=",
                c.bin(
                    "+",
                    arg_1.clone(),
                    N(
                        ((c.num(value_6.clone()) * c.num(value_9.clone()))
                            / c.num(value_8.clone())),
                    ),
                ),
                c.get(value_10.clone(), "phX2")?,
            )))
            && c.truth(c.bin(
                ">=",
                c.bin(
                    "+",
                    arg_2.clone(),
                    N(
                        ((c.num(value_7.clone()) * c.num(value_9.clone()))
                            / c.num(value_8.clone())),
                    ),
                ),
                c.get(value_10.clone(), "phY1")?,
            )))
            && c.truth(c.bin(
                "<=",
                c.bin(
                    "+",
                    arg_2.clone(),
                    N(
                        ((c.num(value_7.clone()) * c.num(value_9.clone()))
                            / c.num(value_8.clone())),
                    ),
                ),
                c.get(value_10.clone(), "phY2")?,
            )))
        {
            if (is_nullish(&arg_5) || !c.equal(c.get(value_10.clone(), "door")?, arg_5.clone())) {
                return Ok(B(false));
            }
        }
        value_9 = c.bin("+", value_9.clone(), N(1.0));
    }
    Ok(B(true))
}

// @as3 ported fe.loc.Location.tileKontur | Rust implementation with shared game objects.
pub(super) fn location_tile_kontur(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(c.num(arg(args, 0)))));
    let arg_2 = N(f64::from(to_i32(c.num(arg(args, 1)))));
    let arg_3 = arg(args, 2);
    let mut value_4 = B(false);
    let mut value_5 = B(false);
    let mut value_6 = B(false);
    let mut value_7 = B(false);
    let mut value_8 = B(false);
    let mut value_9 = B(false);
    let mut value_10 = B(false);
    let mut value_11 = B(false);
    let mut value_12 = c.coerce(Null, "String");
    let mut value_13 = B(false);
    if c.equal(c.get(arg_3.clone(), "phis")?, N(1.0)) {
        value_4 = B(c.truth(c.call(
            me.clone(),
            "uslKontur",
            vec![N(c.num(arg_1.clone()) - 1.0), N(c.num(arg_2.clone()) - 1.0)],
        )?));
        value_5 = B(c.truth(c.call(
            me.clone(),
            "uslKontur",
            vec![arg_1.clone(), N(c.num(arg_2.clone()) - 1.0)],
        )?));
        value_6 = B(c.truth(c.call(
            me.clone(),
            "uslKontur",
            vec![
                c.bin("+", arg_1.clone(), N(1.0)),
                N(c.num(arg_2.clone()) - 1.0),
            ],
        )?));
        value_7 = B(c.truth(c.call(
            me.clone(),
            "uslKontur",
            vec![c.bin("+", arg_1.clone(), N(1.0)), arg_2.clone()],
        )?));
        value_8 = B(c.truth(c.call(
            me.clone(),
            "uslKontur",
            vec![
                c.bin("+", arg_1.clone(), N(1.0)),
                c.bin("+", arg_2.clone(), N(1.0)),
            ],
        )?));
        value_9 = B(c.truth(c.call(
            me.clone(),
            "uslKontur",
            vec![arg_1.clone(), c.bin("+", arg_2.clone(), N(1.0))],
        )?));
        value_10 = B(c.truth(c.call(
            me.clone(),
            "uslKontur",
            vec![
                N(c.num(arg_1.clone()) - 1.0),
                c.bin("+", arg_2.clone(), N(1.0)),
            ],
        )?));
        value_11 = B(c.truth(c.call(
            me.clone(),
            "uslKontur",
            vec![N(c.num(arg_1.clone()) - 1.0), arg_2.clone()],
        )?));
        c.set(
            arg_3.clone(),
            "kont1",
            c.call(
                me.clone(),
                "insKontur",
                vec![value_5.clone(), value_11.clone(), value_4.clone()],
            )?,
        )?;
        c.set(
            arg_3.clone(),
            "kont2",
            c.call(
                me.clone(),
                "insKontur",
                vec![value_5.clone(), value_7.clone(), value_6.clone()],
            )?,
        )?;
        c.set(
            arg_3.clone(),
            "kont3",
            c.call(
                me.clone(),
                "insKontur",
                vec![value_9.clone(), value_11.clone(), value_10.clone()],
            )?,
        )?;
        c.set(
            arg_3.clone(),
            "kont4",
            c.call(
                me.clone(),
                "insKontur",
                vec![value_9.clone(), value_7.clone(), value_8.clone()],
            )?,
        )?;
        if !c.equal(value_12.clone(), s("")) {
            if !(c.truth(value_5.clone())) {
                value_5 = B(c.truth(c.call(
                    me.clone(),
                    "uslPontur",
                    vec![arg_1.clone(), N(c.num(arg_2.clone()) - 1.0)],
                )?));
            }
            if !(c.truth(value_7.clone())) {
                value_7 = B(c.truth(c.call(
                    me.clone(),
                    "uslPontur",
                    vec![c.bin("+", arg_1.clone(), N(1.0)), arg_2.clone()],
                )?));
            }
            if !(c.truth(value_9.clone())) {
                value_9 = B(c.truth(c.call(
                    me.clone(),
                    "uslPontur",
                    vec![arg_1.clone(), c.bin("+", arg_2.clone(), N(1.0))],
                )?));
            }
            if !(c.truth(value_11.clone())) {
                value_11 = B(c.truth(c.call(
                    me.clone(),
                    "uslPontur",
                    vec![N(c.num(arg_1.clone()) - 1.0), arg_2.clone()],
                )?));
            }
            c.set(
                arg_3.clone(),
                "pont1",
                c.call(
                    me.clone(),
                    "insKontur",
                    vec![value_5.clone(), value_11.clone(), value_4.clone()],
                )?,
            )?;
            c.set(
                arg_3.clone(),
                "pont2",
                c.call(
                    me.clone(),
                    "insKontur",
                    vec![value_5.clone(), value_7.clone(), value_6.clone()],
                )?,
            )?;
            c.set(
                arg_3.clone(),
                "pont3",
                c.call(
                    me.clone(),
                    "insKontur",
                    vec![value_9.clone(), value_11.clone(), value_10.clone()],
                )?,
            )?;
            c.set(
                arg_3.clone(),
                "pont4",
                c.call(
                    me.clone(),
                    "insKontur",
                    vec![value_9.clone(), value_7.clone(), value_8.clone()],
                )?,
            )?;
        }
    } else {
        value_12 = c.coerce(c.get(arg_3.clone(), "back")?, "String");
        value_13 = B(c.equal(c.get(me.clone(), "backwall")?, s("sky")));
        value_4 = B(c.truth(c.call(
            me.clone(),
            "uslBontur",
            vec![
                N(c.num(arg_1.clone()) - 1.0),
                N(c.num(arg_2.clone()) - 1.0),
                value_12.clone(),
                value_13.clone(),
            ],
        )?));
        value_5 = B(c.truth(c.call(
            me.clone(),
            "uslBontur",
            vec![
                arg_1.clone(),
                N(c.num(arg_2.clone()) - 1.0),
                value_12.clone(),
                value_13.clone(),
            ],
        )?));
        value_6 = B(c.truth(c.call(
            me.clone(),
            "uslBontur",
            vec![
                c.bin("+", arg_1.clone(), N(1.0)),
                N(c.num(arg_2.clone()) - 1.0),
                value_12.clone(),
                value_13.clone(),
            ],
        )?));
        value_7 = B(c.truth(c.call(
            me.clone(),
            "uslBontur",
            vec![
                c.bin("+", arg_1.clone(), N(1.0)),
                arg_2.clone(),
                value_12.clone(),
                value_13.clone(),
            ],
        )?));
        value_8 = B(c.truth(c.call(
            me.clone(),
            "uslBontur",
            vec![
                c.bin("+", arg_1.clone(), N(1.0)),
                c.bin("+", arg_2.clone(), N(1.0)),
                value_12.clone(),
                value_13.clone(),
            ],
        )?));
        value_9 = B(c.truth(c.call(
            me.clone(),
            "uslBontur",
            vec![
                arg_1.clone(),
                c.bin("+", arg_2.clone(), N(1.0)),
                value_12.clone(),
                value_13.clone(),
            ],
        )?));
        value_10 = B(c.truth(c.call(
            me.clone(),
            "uslBontur",
            vec![
                N(c.num(arg_1.clone()) - 1.0),
                c.bin("+", arg_2.clone(), N(1.0)),
                value_12.clone(),
                value_13.clone(),
            ],
        )?));
        value_11 = B(c.truth(c.call(
            me.clone(),
            "uslBontur",
            vec![
                N(c.num(arg_1.clone()) - 1.0),
                arg_2.clone(),
                value_12.clone(),
                value_13.clone(),
            ],
        )?));
        c.set(
            arg_3.clone(),
            "pont1",
            c.call(
                me.clone(),
                "insKontur",
                vec![value_5.clone(), value_11.clone(), value_4.clone()],
            )?,
        )?;
        c.set(
            arg_3.clone(),
            "pont2",
            c.call(
                me.clone(),
                "insKontur",
                vec![value_5.clone(), value_7.clone(), value_6.clone()],
            )?,
        )?;
        c.set(
            arg_3.clone(),
            "pont3",
            c.call(
                me.clone(),
                "insKontur",
                vec![value_9.clone(), value_11.clone(), value_10.clone()],
            )?,
        )?;
        c.set(
            arg_3.clone(),
            "pont4",
            c.call(
                me.clone(),
                "insKontur",
                vec![value_9.clone(), value_7.clone(), value_8.clone()],
            )?,
        )?;
    }
    Ok(U)
}

// @as3 ported fe.loc.Location.drawMap | Rust implementation with shared game objects.
pub(super) fn location_draw_map(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let mut value_4 = Null;
    let mut value_5 = U;
    let mut value_6 = c.coerce(N(0.0), "uint");
    let mut value_7 = Null;
    let mut value_2 = N(1.0);
    let mut value_3 = N(0.0);
    while c.truth(c.bin("<", value_3.clone(), c.get(me.clone(), "spaceX")?)) {
        c.tick()?;
        value_5 = N(0.0);
        while c.truth(c.bin("<", value_5.clone(), c.get(me.clone(), "spaceY")?)) {
            c.tick()?;
            value_6 = c.coerce(N(13091.0), "uint");
            value_7 = c.get(
                c.get(c.get(me.clone(), "space")?, &c.text(value_3.clone()))?,
                &c.text(value_5.clone()),
            )?;
            if get_bool(c, &value_7, "water")? {
                value_6 = c.coerce(N(26367.0), "uint");
            }
            if (get_bool(c, &value_7, "shelf")?
                || !c.equal(c.get(value_7.clone(), "diagon")?, N(0.0)))
            {
                value_6 = c.coerce(N(8079407.0), "uint");
            }
            if !c.equal(c.get(value_7.clone(), "stair")?, N(0.0)) {
                value_6 = c.coerce(N(6710886.0), "uint");
            }
            if c.equal(c.get(value_7.clone(), "phis")?, N(1.0)) {
                if get_bool(c, &value_7, "indestruct")? {
                    value_6 = c.coerce(N(16777215.0), "uint");
                } else {
                    if get_bool(c, &value_7, "door")? {
                        value_6 = c.coerce(N(6525188.0), "uint");
                    } else {
                        if (get_num(c, &value_7, "hp")? < 100.0) {
                            value_6 = c.coerce(N(104794.0), "uint");
                        } else {
                            value_6 = c.coerce(N(65433.0), "uint");
                        }
                    }
                }
            }
            if c.equal(c.get(value_7.clone(), "phis")?, N(2.0)) {
                value_6 = c.coerce(N(104794.0), "uint");
            }
            if !(get_bool(c, &c.get(c.class("World"), "w")?, "drawAllMap")?) {
                value_2 = N(get_num(
                    c,
                    &c.get(
                        c.get(c.get(me.clone(), "space")?, &c.text(value_3.clone()))?,
                        &c.text(value_5.clone()),
                    )?,
                    "visi",
                )?);
                if c.truth(c.bin("<", value_3.clone(), N(get_num(c, &me, "spaceX")? - 1.0))) {
                    if c.truth(c.bin(
                        ">",
                        c.get(
                            c.get(
                                c.get(
                                    c.get(me.clone(), "space")?,
                                    &c.text(c.bin("+", value_3.clone(), N(1.0))),
                                )?,
                                &c.text(value_5.clone()),
                            )?,
                            "visi",
                        )?,
                        value_2.clone(),
                    )) {
                        value_2 = N(get_num(
                            c,
                            &c.get(
                                c.get(
                                    c.get(me.clone(), "space")?,
                                    &c.text(c.bin("+", value_3.clone(), N(1.0))),
                                )?,
                                &c.text(value_5.clone()),
                            )?,
                            "visi",
                        )?);
                    }
                    if c.truth(c.bin("<", value_5.clone(), N(get_num(c, &me, "spaceY")? - 1.0))) {
                        if c.truth(c.bin(
                            ">",
                            c.get(
                                c.get(
                                    c.get(
                                        c.get(me.clone(), "space")?,
                                        &c.text(c.bin("+", value_3.clone(), N(1.0))),
                                    )?,
                                    &c.text(c.bin("+", value_5.clone(), N(1.0))),
                                )?,
                                "visi",
                            )?,
                            value_2.clone(),
                        )) {
                            value_2 = N(get_num(
                                c,
                                &c.get(
                                    c.get(
                                        c.get(me.clone(), "space")?,
                                        &c.text(c.bin("+", value_3.clone(), N(1.0))),
                                    )?,
                                    &c.text(c.bin("+", value_5.clone(), N(1.0))),
                                )?,
                                "visi",
                            )?);
                        }
                    }
                }
                if c.truth(c.bin("<", value_5.clone(), N(get_num(c, &me, "spaceY")? - 1.0))) {
                    if c.truth(c.bin(
                        ">",
                        c.get(
                            c.get(
                                c.get(c.get(me.clone(), "space")?, &c.text(value_3.clone()))?,
                                &c.text(c.bin("+", value_5.clone(), N(1.0))),
                            )?,
                            "visi",
                        )?,
                        value_2.clone(),
                    )) {
                        value_2 = N(get_num(
                            c,
                            &c.get(
                                c.get(c.get(me.clone(), "space")?, &c.text(value_3.clone()))?,
                                &c.text(c.bin("+", value_5.clone(), N(1.0))),
                            )?,
                            "visi",
                        )?);
                    }
                }
            }
            value_6 = c.coerce(
                c.bin(
                    "+",
                    value_6.clone(),
                    N((c.num(value_2.clone()) * 255.0).floor() * 16777216.0),
                ),
                "uint",
            );
            c.call(
                arg_1.clone(),
                "setPixel32",
                vec![
                    c.bin(
                        "+",
                        N((get_num(c, &me, "landX")?
                            - get_num(c, &c.get(me.clone(), "land")?, "minLocX")?)
                            * get_num(c, &c.class("World"), "cellsX")?),
                        value_3.clone(),
                    ),
                    c.bin(
                        "+",
                        N((get_num(c, &me, "landY")?
                            - get_num(c, &c.get(me.clone(), "land")?, "minLocY")?)
                            * get_num(c, &c.class("World"), "cellsY")?),
                        value_5.clone(),
                    ),
                    value_6.clone(),
                ],
            )?;
            value_5 = c.bin("+", value_5.clone(), N(1.0));
        }
        value_3 = c.bin("+", value_3.clone(), N(1.0));
    }
    for item in c.items(c.get(me.clone(), "objs")?, true)? {
        value_4 = c.coerce(item, "Obj");
        if ((get_bool(c, &value_4, "inter")?
            && !c.equal(c.get(c.get(value_4.clone(), "inter")?, "cont")?, s("")))
            && get_bool(c, &c.get(value_4.clone(), "inter")?, "active")?)
        {
            c.call(
                me.clone(),
                "drawMapObj",
                vec![arg_1.clone(), value_4.clone(), N(16763904.0)],
            )?;
        }
        if ((get_bool(c, &value_4, "inter")?
            && !c.equal(c.get(c.get(value_4.clone(), "inter")?, "prob")?, s("")))
            && !is_nullish(&c.get(c.get(value_4.clone(), "inter")?, "prob")?))
        {
            c.call(
                me.clone(),
                "drawMapObj",
                vec![arg_1.clone(), value_4.clone(), N(16711799.0)],
            )?;
        }
    }
    for item in c.items(c.get(me.clone(), "acts")?, true)? {
        value_4 = c.coerce(item, "Obj");
        if c.truth(c.cast(value_4.clone(), "CheckPoint", true)) {
            c.call(
                me.clone(),
                "drawMapObj",
                vec![arg_1.clone(), value_4.clone(), N(16711935.0)],
            )?;
        }
    }
    for item in c.items(c.get(me.clone(), "units")?, true)? {
        value_4 = c.coerce(item, "Obj");
        if get_bool(c, &c.cast(value_4.clone(), "Unit", false), "npc")? {
            c.call(
                me.clone(),
                "drawMapObj",
                vec![arg_1.clone(), value_4.clone(), N(5570815.0)],
            )?;
        }
    }
    Ok(U)
}

// @as3 ported fe.loc.Location.allAct | Rust implementation with shared game objects.
pub(super) fn location_all_act(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let arg_2 = c.coerce(arg(args, 1), "String");
    let arg_3 = c.coerce(args.get(2).cloned().unwrap_or(s("")), "String");
    let mut value_4 = Null;
    for item in c.items(c.get(me.clone(), "objs")?, true)? {
        value_4 = c.coerce(item, "Obj");
        if ((!c.equal(value_4.clone(), arg_1.clone()) && get_bool(c, &value_4, "inter")?)
            && ((c.equal(arg_3.clone(), s("")) || is_nullish(&arg_3))
                || c.equal(
                    c.get(c.get(value_4.clone(), "inter")?, "allid")?,
                    arg_3.clone(),
                )))
        {
            c.call(value_4.clone(), "command", vec![arg_2.clone(), s("13")])?;
        }
    }
    for item in c.items(c.get(me.clone(), "areas")?, true)? {
        value_4 = c.coerce(item, "Obj");
        if (((!c.equal(value_4.clone(), arg_1.clone()) && c.equal(arg_3.clone(), s("")))
            || is_nullish(&arg_3))
            || c.equal(
                c.get(c.cast(value_4.clone(), "Area", false), "allid")?,
                arg_3.clone(),
            ))
        {
            c.call(value_4.clone(), "command", vec![arg_2.clone()])?;
        }
    }
    for item in c.items(c.get(me.clone(), "units")?, true)? {
        value_4 = c.coerce(item, "Obj");
        if ((!c.equal(value_4.clone(), arg_1.clone()) && get_bool(c, &value_4, "inter")?)
            && ((c.equal(arg_3.clone(), s("")) || is_nullish(&arg_3))
                || c.equal(
                    c.get(c.get(value_4.clone(), "inter")?, "allid")?,
                    arg_3.clone(),
                )))
        {
            c.call(value_4.clone(), "command", vec![arg_2.clone()])?;
        }
    }
    Ok(U)
}

// @as3 ported fe.loc.Location.earthQuake | Rust implementation with shared game objects.
pub(super) fn location_earth_quake(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(c.num(arg(args, 0)))));
    if c.truth(c.bin("<", c.get(me.clone(), "quake")?, arg_1.clone())) {
        c.set(me.clone(), "quake", arg_1.clone())?;
        c.call(
            c.get(c.class("World"), "w")?,
            "quake",
            vec![arg_1.clone(), N(c.num(arg_1.clone()) / 4.0)],
        )?;
    }
    Ok(U)
}

// @as3 ported fe.loc.Location.getDist | Rust implementation with shared game objects.
pub(super) fn location_get_dist(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if (get_num(
        c,
        &c.call(
            me.clone(),
            "getTile",
            vec![
                c.call(
                    c.class("Math"),
                    "round",
                    vec![N(get_num(c, &c.get(c.class("World"), "w")?, "celX")?
                        / get_num(c, &c.class("Tile"), "tileX")?)],
                )?,
                c.call(
                    c.class("Math"),
                    "round",
                    vec![N(get_num(c, &c.get(c.class("World"), "w")?, "celY")?
                        / get_num(c, &c.class("Tile"), "tileY")?)],
                )?,
            ],
        )?,
        "visi",
    )? < 0.1)
    {
        c.set(me.clone(), "celObj", Null)?;
    }
    if get_bool(c, &me, "celObj")? {
        c.set(
            me.clone(),
            "celDist",
            c.bin(
                "+",
                N((get_num(c, &c.get(me.clone(), "gg")?, "X")?
                    - get_num(c, &c.get(me.clone(), "celObj")?, "X")?)
                    * (get_num(c, &c.get(me.clone(), "gg")?, "X")?
                        - get_num(c, &c.get(me.clone(), "celObj")?, "X")?)),
                N((get_num(c, &c.get(me.clone(), "gg")?, "Y")?
                    - get_num(c, &c.get(me.clone(), "celObj")?, "Y")?)
                    * (get_num(c, &c.get(me.clone(), "gg")?, "Y")?
                        - get_num(c, &c.get(me.clone(), "celObj")?, "Y")?)),
            ),
        )?;
    } else {
        c.set(me.clone(), "celDist", N(-c.num(N(1.0))))?;
    }
    Ok(U)
}

// @as3 ported fe.loc.Location.saveObjs | Rust implementation with shared game objects.
pub(super) fn location_save_objs(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let mut value_2 = Null;
    for item in c.items(c.get(me.clone(), "saves")?, true)? {
        value_2 = c.coerce(item, "Obj");
        if get_bool(c, &value_2, "code")? {
            c.set(
                arg_1.clone(),
                &c.text(c.get(value_2.clone(), "code")?),
                c.call(value_2.clone(), "save", vec![])?,
            )?;
        }
    }
    Ok(U)
}

// @as3 ported fe.loc.Tile.dec | Rust implementation with shared game objects.
pub(super) fn tile_dec(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "String");
    let arg_2 = B(c.truth(args.get(1).cloned().unwrap_or(B(false))));
    let mut value_4 = U;
    let mut value_5 = c.coerce(Null, "String");
    c.set(
        me.clone(),
        "phis",
        c.set(
            me.clone(),
            "vid",
            c.set(
                me.clone(),
                "vid2",
                c.set(
                    me.clone(),
                    "diagon",
                    c.set(me.clone(), "stair", c.set(me.clone(), "water", N(0.0))?)?,
                )?,
            )?,
        )?,
    )?;
    c.set(
        me.clone(),
        "front",
        c.set(me.clone(), "back", c.set(me.clone(), "zad", s(""))?)?,
    )?;
    c.set(
        me.clone(),
        "shelf",
        c.set(me.clone(), "indestruct", B(false))?,
    )?;
    c.call(me.clone(), "setZForm", vec![N(0.0)])?;
    let mut value_3 = N(f64::from(to_i32(c.num(c.call(
        arg_1.clone(),
        "charCodeAt",
        vec![N(0.0)],
    )?))));
    if ((c.num(value_3.clone()) > 64.0) && !c.equal(value_3.clone(), N(95.0))) {
        c.call(
            me.clone(),
            "inForm",
            vec![c.get(
                c.get(c.class("Form"), "fForms")?,
                &c.text(c.call(arg_1.clone(), "charAt", vec![N(0.0)])?),
            )?],
        )?;
    }
    if (get_num(c, &arg_1, "length")? > 1.0) {
        value_4 = N(1.0);
        while c.truth(c.bin("<", value_4.clone(), c.get(arg_1.clone(), "length")?)) {
            c.tick()?;
            value_3 = N(f64::from(to_i32(c.num(c.call(
                arg_1.clone(),
                "charCodeAt",
                vec![value_4.clone()],
            )?))));
            value_5 = c.coerce(
                c.call(arg_1.clone(), "charAt", vec![value_4.clone()])?,
                "String",
            );
            if c.equal(value_5.clone(), s("*")) {
                c.set(me.clone(), "water", N(1.0))?;
            } else {
                if c.equal(value_5.clone(), s(",")) {
                    c.call(me.clone(), "setZForm", vec![N(1.0)])?;
                } else {
                    if c.equal(value_5.clone(), s(";")) {
                        c.call(me.clone(), "setZForm", vec![N(2.0)])?;
                    } else {
                        if c.equal(value_5.clone(), s(":")) {
                            c.call(me.clone(), "setZForm", vec![N(3.0)])?;
                        } else {
                            if (c.truth(arg_2.clone())
                                && get_bool(
                                    c,
                                    &c.get(
                                        c.get(c.class("Form"), "oForms")?,
                                        &c.text(value_5.clone()),
                                    )?,
                                    "idMirror",
                                )?)
                            {
                                c.call(
                                    me.clone(),
                                    "inForm",
                                    vec![c.get(
                                        c.get(c.class("Form"), "oForms")?,
                                        &c.text(c.get(
                                            c.get(
                                                c.get(c.class("Form"), "oForms")?,
                                                &c.text(value_5.clone()),
                                            )?,
                                            "idMirror",
                                        )?),
                                    )?],
                                )?;
                            } else {
                                c.call(
                                    me.clone(),
                                    "inForm",
                                    vec![c.get(
                                        c.get(c.class("Form"), "oForms")?,
                                        &c.text(value_5.clone()),
                                    )?],
                                )?;
                            }
                        }
                    }
                }
            }
            value_4 = c.bin("+", value_4.clone(), N(1.0));
        }
    }
    if c.equal(c.get(me.clone(), "zForm")?, N(0.0)) {
        if !c.equal(c.get(me.clone(), "zad")?, s("")) {
            c.set(me.clone(), "back", c.get(me.clone(), "zad")?)?;
        }
    }
    Ok(U)
}

// @as3 ported fe.loc.Tile.die | Rust implementation with shared game objects.
pub(super) fn tile_die(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if !c.equal(c.get(me.clone(), "phis")?, N(3.0)) {
        c.set(me.clone(), "front", s(""))?;
    }
    c.set(me.clone(), "phis", N(0.0))?;
    c.set(me.clone(), "opac", N(0.0))?;
    c.set(me.clone(), "vid", c.set(me.clone(), "vid2", N(0.0))?)?;
    c.set(me.clone(), "t_ghost", N(0.0))?;
    if get_bool(c, &me, "trap")? {
        c.call(c.get(me.clone(), "trap")?, "die", vec![])?;
    }
    Ok(U)
}

// @as3 ported fe.loc.Trap.bindTile | Rust implementation with shared game objects.
pub(super) fn trap_bind_tile(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if c.equal(c.get(me.clone(), "spBind")?, N(1.0)) {
        c.set(
            c.call(
                c.get(me.clone(), "loc")?,
                "getAbsTile",
                vec![
                    c.get(me.clone(), "X")?,
                    c.bin("+", c.get(me.clone(), "Y")?, N(10.0)),
                ],
            )?,
            "trap",
            me.clone(),
        )?;
    }
    if c.equal(c.get(me.clone(), "spBind")?, N(2.0)) {
        c.set(
            c.call(
                c.get(me.clone(), "loc")?,
                "getAbsTile",
                vec![c.get(me.clone(), "X")?, N(get_num(c, &me, "Y")? - 50.0)],
            )?,
            "trap",
            me.clone(),
        )?;
    }
    Ok(U)
}
