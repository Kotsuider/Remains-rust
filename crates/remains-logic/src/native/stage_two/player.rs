use super::*;

// @as3 ported fe.unit.UnitPlayer.forces | Rust implementation with shared game objects.
pub(super) fn unit_player_forces(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_1 = U;
    let mut value_2 = Null;
    let mut value_3 = N(f64::NAN);
    c.set(me.clone(), "grav", N(1.0))?;
    if (get_num(c, &me, "kdash_t")? > 0.0) {
        if c.equal(c.get(me.clone(), "kdash_t")?, N(1.0)) {
            {
                let receiver = me.clone();
                let field = "dx";
                let old = c.get(receiver.clone(), field)?;
                c.set(receiver, field, c.bin("*", old, N(0.3)))?;
            }
            {
                let receiver = me.clone();
                let field = "dy";
                let old = c.get(receiver.clone(), field)?;
                c.set(receiver, field, c.bin("*", old, N(0.3)))?;
            }
        }
    } else {
        if !c.equal(c.get(me.clone(), "isLaz")?, N(0.0)) {
            c.set(me.clone(), "dy", N(0.0))?;
            {
                let receiver = me.clone();
                let field = "dx";
                let old = c.get(receiver.clone(), field)?;
                c.set(receiver, field, c.bin("*", old, N(0.8)))?;
            }
        } else {
            if get_bool(c, &me, "levit")? {
                {
                    let receiver = me.clone();
                    let field = "dy";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(receiver, field, c.bin("*", old, N(0.8)))?;
                }
                {
                    let receiver = me.clone();
                    let field = "dx";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(receiver, field, c.bin("*", old, N(0.8)))?;
                }
            } else {
                if get_bool(c, &me, "isFly")? {
                    if get_bool(c, &c.get(me.clone(), "ctr")?, "keyRun")? {
                        {
                            let receiver = me.clone();
                            let field = "dy";
                            let old = c.get(receiver.clone(), field)?;
                            c.set(receiver, field, c.bin("*", old, N(0.96)))?;
                        }
                        {
                            let receiver = me.clone();
                            let field = "dx";
                            let old = c.get(receiver.clone(), field)?;
                            c.set(receiver, field, c.bin("*", old, N(0.96)))?;
                        }
                    } else {
                        if (get_num(c, &me, "t_throw")? <= 0.0) {
                            {
                                let receiver = me.clone();
                                let field = "dy";
                                let old = c.get(receiver.clone(), field)?;
                                c.set(receiver, field, c.bin("*", old, N(0.9)))?;
                            }
                            {
                                let receiver = me.clone();
                                let field = "dx";
                                let old = c.get(receiver.clone(), field)?;
                                c.set(receiver, field, c.bin("*", old, N(0.9)))?;
                            }
                        }
                    }
                    {
                        let receiver = me.clone();
                        let field = "t_fly";
                        let old = c.get(receiver.clone(), field)?;
                        c.set(receiver, field, c.bin("+", old, N(0.1)))?;
                    }
                    if (get_num(c, &c.get(me.clone(), "loc")?, "electroDam")? > 0.0) {
                        {
                            let receiver = me.clone();
                            let field = "dy";
                            let old = c.get(receiver.clone(), field)?;
                            c.set(
                                receiver,
                                field,
                                c.bin("+", old, N((get_num(c, &me, "t_fly")?).sin() * 0.7)),
                            )?;
                        }
                        {
                            let receiver = me.clone();
                            let field = "dx";
                            let old = c.get(receiver.clone(), field)?;
                            c.set(
                                receiver,
                                field,
                                c.bin(
                                    "+",
                                    old,
                                    N((get_num(c, &me, "storona")?
                                        * (get_num(c, &me, "t_fly")?).cos())
                                        * 0.5),
                                ),
                            )?;
                        }
                    } else {
                        {
                            let receiver = me.clone();
                            let field = "dy";
                            let old = c.get(receiver.clone(), field)?;
                            c.set(
                                receiver,
                                field,
                                c.bin("+", old, N((get_num(c, &me, "t_fly")?).sin() / 5.0)),
                            )?;
                        }
                    }
                } else {
                    value_1 = c.get(me.clone(), "brake")?;
                    if (get_bool(c, &me, "inWater")? && !(get_bool(c, &me, "isPlav")?)) {
                        {
                            let receiver = me.clone();
                            let field = "dx";
                            let old = c.get(receiver.clone(), field)?;
                            c.set(receiver, field, c.bin("*", old, N(0.5)))?;
                        }
                    }
                    if get_bool(c, &me, "isPlav")? {
                        {
                            let receiver = me.clone();
                            let field = "dy";
                            let old = c.get(receiver.clone(), field)?;
                            c.set(
                                receiver,
                                field,
                                c.bin(
                                    "+",
                                    old,
                                    N(get_num(c, &c.class("World"), "ddy")?
                                        * get_num(c, &me, "ddyPlav")?),
                                ),
                            )?;
                        }
                        {
                            let receiver = me.clone();
                            let field = "dy";
                            let old = c.get(receiver.clone(), field)?;
                            c.set(receiver, field, c.bin("*", old, N(0.8)))?;
                        }
                    } else {
                        value_2 = c.call(
                            c.get(me.clone(), "loc")?,
                            "getAbsTile",
                            vec![
                                c.get(me.clone(), "X")?,
                                N(get_num(c, &me, "Y")? - (get_num(c, &me, "scY")? / 4.0)),
                            ],
                        )?;
                        if (((get_num(c, &value_2, "grav")? > 0.0)
                            && c.truth(c.bin(
                                "<",
                                c.get(me.clone(), "dy")?,
                                N(get_num(c, &c.get(me.clone(), "loc")?, "maxdy")?
                                    * get_num(c, &value_2, "grav")?),
                            )))
                            || ((get_num(c, &value_2, "grav")? < 0.0)
                                && c.truth(c.bin(
                                    ">",
                                    c.get(me.clone(), "dy")?,
                                    N(get_num(c, &c.get(me.clone(), "loc")?, "maxdy")?
                                        * get_num(c, &value_2, "grav")?),
                                ))))
                        {
                            if c.truth(c.bin(
                                ">",
                                c.get(me.clone(), "dash_t")?,
                                N(get_num(c, &me, "dash_maxt")? - 11.0),
                            )) {
                                {
                                    let receiver = me.clone();
                                    let field = "dy";
                                    let old = c.get(receiver.clone(), field)?;
                                    c.set(
                                        receiver,
                                        field,
                                        c.bin(
                                            "+",
                                            old,
                                            N((get_num(c, &c.class("World"), "ddy")?
                                                * get_num(c, &value_2, "grav")?)
                                                * 0.1),
                                        ),
                                    )?;
                                }
                            } else {
                                {
                                    let receiver = me.clone();
                                    let field = "dy";
                                    let old = c.get(receiver.clone(), field)?;
                                    c.set(
                                        receiver,
                                        field,
                                        c.bin(
                                            "+",
                                            old,
                                            N(get_num(c, &c.class("World"), "ddy")?
                                                * get_num(c, &value_2, "grav")?),
                                        ),
                                    )?;
                                }
                            }
                        }
                        if (get_num(c, &value_2, "grav")? > 0.0) {
                            c.set(me.clone(), "grav", c.get(value_2.clone(), "grav")?)?;
                        } else {
                            c.set(me.clone(), "grav", N(0.0))?;
                        }
                        if (get_num(c, &value_2, "grav")? < 0.0) {
                            {
                                let receiver = me.clone();
                                let field = "dx";
                                let old = c.get(receiver.clone(), field)?;
                                c.set(receiver, field, c.bin("*", old, N(0.8)))?;
                            }
                        }
                    }
                    if get_bool(c, &me, "isSit")? {
                        value_1 = N(0.4 * get_num(c, &me, "brake")?);
                    }
                    if !(get_bool(c, &me, "stay")?) {
                        value_1 = N(0.1 * get_num(c, &me, "brake")?);
                    }
                    if (get_num(c, &me, "walk")? < 0.0) {
                        if c.truth(c.bin(
                            "<",
                            c.get(me.clone(), "dx")?,
                            N(-c.num(c.get(me.clone(), "maxSpeed")?)),
                        )) {
                            {
                                let receiver = me.clone();
                                let field = "dx";
                                let old = c.get(receiver.clone(), field)?;
                                c.set(receiver, field, c.bin("+", old, value_1.clone()))?;
                            }
                        }
                    } else {
                        if (get_num(c, &me, "walk")? > 0.0) {
                            if c.truth(c.bin(
                                ">",
                                c.get(me.clone(), "dx")?,
                                c.get(me.clone(), "maxSpeed")?,
                            )) {
                                {
                                    let receiver = me.clone();
                                    let field = "dx";
                                    let old = c.get(receiver.clone(), field)?;
                                    c.set(receiver, field, c.bin("-", old, value_1.clone()))?;
                                }
                            }
                        } else {
                            if (c.truth(c.bin(
                                ">",
                                c.get(me.clone(), "dx")?,
                                N(-c.num(value_1.clone())),
                            )) && c.truth(c.bin(
                                "<",
                                c.get(me.clone(), "dx")?,
                                value_1.clone(),
                            ))) {
                                c.set(me.clone(), "dx", N(0.0))?;
                            } else {
                                if (get_num(c, &me, "dx")? > 0.0) {
                                    {
                                        let receiver = me.clone();
                                        let field = "dx";
                                        let old = c.get(receiver.clone(), field)?;
                                        c.set(receiver, field, c.bin("-", old, value_1.clone()))?;
                                    }
                                } else {
                                    if (get_num(c, &me, "dx")? < 0.0) {
                                        {
                                            let receiver = me.clone();
                                            let field = "dx";
                                            let old = c.get(receiver.clone(), field)?;
                                            c.set(
                                                receiver,
                                                field,
                                                c.bin("+", old, value_1.clone()),
                                            )?;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if get_bool(c, &me, "stay")? {
                        {
                            let receiver = me.clone();
                            let field = "dx";
                            let old = c.get(receiver.clone(), field)?;
                            c.set(
                                receiver,
                                field,
                                c.bin("*", old, c.get(me.clone(), "tormoz")?),
                            )?;
                        }
                        if (get_bool(c, &c.get(me.clone(), "loc")?, "quake")?
                            && (get_num(c, &me, "massa")? <= 2.0))
                        {
                            value_3 = N(c.num(c.bin(
                                "+",
                                N(1.0),
                                N((2.0 - get_num(c, &me, "massa")?) / 2.0),
                            )) * get_num(c, &c.get(me.clone(), "loc")?, "quake")?);
                            if (c.num(value_3.clone()) > 10.0) {
                                value_3 = N(10.0);
                            }
                            c.set(me.clone(), "dy", N(-c.num(value_3.clone()) * c.random()))?;
                            {
                                let receiver = me.clone();
                                let field = "dx";
                                let old = c.get(receiver.clone(), field)?;
                                c.set(
                                    receiver,
                                    field,
                                    c.bin(
                                        "+",
                                        old,
                                        N(c.num(value_3.clone()) * ((c.random() * 2.0) - 1.0)),
                                    ),
                                )?;
                            }
                        }
                    }
                }
            }
        }
    }
    c.set(me.clone(), "osndx", c.set(me.clone(), "osndy", N(0.0))?)?;
    if get_bool(c, &me, "stayOsn")? {
        if ((((get_num(c, &c.get(me.clone(), "stayOsn")?, "cdx")? > 10.0)
            || c.truth(c.bin(
                "<",
                c.get(c.get(me.clone(), "stayOsn")?, "cdx")?,
                N(-c.num(N(10.0))),
            )))
            || (get_num(c, &c.get(me.clone(), "stayOsn")?, "cdy")? > 10.0))
            || c.truth(c.bin(
                "<",
                c.get(c.get(me.clone(), "stayOsn")?, "cdy")?,
                N(-c.num(N(10.0))),
            )))
        {
            c.set(me.clone(), "stay", B(false))?;
        } else {
            c.set(
                me.clone(),
                "osndx",
                c.get(c.get(me.clone(), "stayOsn")?, "cdx")?,
            )?;
            c.set(
                me.clone(),
                "osndy",
                c.get(c.get(me.clone(), "stayOsn")?, "cdy")?,
            )?;
        }
    }
    c.set(me.clone(), "stayOsn", Null)?;
    if (get_num(c, &me, "isFetter")? > 0.0) {
        c.set(me.clone(), "isLaz", N(0.0))?;
        c.set(
            me.clone(),
            "dfx",
            N(get_num(c, &me, "fetX")? - get_num(c, &me, "X")?),
        )?;
        c.set(
            me.clone(),
            "dfy",
            c.bin(
                "+",
                N(get_num(c, &me, "fetY")? - get_num(c, &me, "Y")?),
                N(30.0),
            ),
        )?;
        c.set(
            me.clone(),
            "rfetter",
            N((c.num(c.bin(
                "+",
                N(get_num(c, &me, "dfx")? * get_num(c, &me, "dfx")?),
                N(get_num(c, &me, "dfy")? * get_num(c, &me, "dfy")?),
            )))
            .sqrt()),
        )?;
        if c.truth(c.bin(
            ">",
            c.get(me.clone(), "rfetter")?,
            N(get_num(c, &me, "isFetter")? * 2.0),
        )) {
            c.set(me.clone(), "fetX", c.get(me.clone(), "X")?)?;
            c.set(me.clone(), "fetY", c.get(me.clone(), "Y")?)?;
            c.set(
                me.clone(),
                "dfx",
                c.set(me.clone(), "dfy", c.set(me.clone(), "rfetter", N(0.0))?)?,
            )?;
        }
        if c.truth(c.bin(
            ">",
            c.get(me.clone(), "rfetter")?,
            N(get_num(c, &me, "isFetter")? * 0.95),
        )) {
            if c.truth(c.bin(
                ">",
                c.get(me.clone(), "rfetter")?,
                c.get(me.clone(), "isFetter")?,
            )) {
                {
                    let receiver = me.clone();
                    let field = "dx";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(
                        receiver,
                        field,
                        c.bin("+", old, N(get_num(c, &me, "dfx")? / 20.0)),
                    )?;
                }
                {
                    let receiver = me.clone();
                    let field = "dy";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(
                        receiver,
                        field,
                        c.bin("+", old, N(get_num(c, &me, "dfy")? / 20.0)),
                    )?;
                }
            } else {
                {
                    let receiver = me.clone();
                    let field = "dx";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(
                        receiver,
                        field,
                        c.bin(
                            "+",
                            old,
                            N((get_num(c, &me, "dfx")? / 20.0)
                                * (((get_num(c, &me, "rfetter")? / get_num(c, &me, "isFetter")?)
                                    * 20.0)
                                    - 19.0)),
                        ),
                    )?;
                }
                {
                    let receiver = me.clone();
                    let field = "dy";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(
                        receiver,
                        field,
                        c.bin(
                            "+",
                            old,
                            N((get_num(c, &me, "dfy")? / 20.0)
                                * (((get_num(c, &me, "rfetter")? / get_num(c, &me, "isFetter")?)
                                    * 20.0)
                                    - 19.0)),
                        ),
                    )?;
                }
            }
        }
    } else {
        c.set(me.clone(), "rfetter", N(0.0))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitPlayer.checkPort | Rust implementation with shared game objects.
pub(super) fn unit_player_check_port(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if c.truth(c.bin(
        "<",
        c.get(me.clone(), "mana")?,
        N(get_num(c, &c.get(me.clone(), "pers")?, "portMana")?
            * get_num(c, &c.get(me.clone(), "pers")?, "allDManaMult")?),
    )) {
        return Ok(B(false));
    }
    if get_bool(c, &c.get(me.clone(), "loc")?, "sky")? {
        return Ok(B(true));
    }
    let value_1 = N(c.num(c.call(
        c.class("Math"),
        "round",
        vec![N(get_num(c, &c.get(c.class("World"), "w")?, "celX")?
            / get_num(c, &c.class("World"), "tileX")?)],
    )?) * get_num(c, &c.class("World"), "tileX")?);
    let value_2 = N((c.num(c.call(
        c.class("Math"),
        "round",
        vec![c.bin(
            "+",
            N(get_num(c, &c.get(c.class("World"), "w")?, "celY")?
                / get_num(c, &c.class("World"), "tileY")?),
            N(1.0),
        )],
    )?) * get_num(c, &c.class("World"), "tileY")?)
        - 1.0);
    let value_3 = c.call(
        c.get(me.clone(), "loc")?,
        "getAbsTile",
        vec![
            c.get(c.get(c.class("World"), "w")?, "celX")?,
            c.get(c.get(c.class("World"), "w")?, "celY")?,
        ],
    )?;
    if ((get_num(c, &value_3, "visi")? >= 0.8)
        && !(c.truth(c.call(
            c.get(me.clone(), "loc")?,
            "collisionUnit",
            vec![
                value_1.clone(),
                value_2.clone(),
                c.get(me.clone(), "stayX")?,
                c.get(me.clone(), "stayY")?,
            ],
        )?)))
    {
        return Ok(B(true));
    }
    Ok(B(false))
}

// @as3 ported fe.unit.UnitPlayer.sit | Rust implementation with shared game objects.
pub(super) fn unit_player_sit(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = B(c.truth(arg(args, 0)));
    if get_bool(c, &me, "rat")? {
        return Ok(U);
    }
    c.call_super(me.clone(), "UnitPlayer", "sit", vec![arg_1.clone()])?;
    Ok(U)
}

// @as3 ported fe.unit.UnitPlayer.lineCel | Rust implementation with shared game objects.
pub(super) fn unit_player_line_cel(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(
        c.num(args.first().cloned().unwrap_or(N(0.0))),
    )));
    let arg_2 = N(f64::from(to_i32(
        c.num(args.get(1).cloned().unwrap_or(N(0.0))),
    )));
    let mut value_8 = U;
    let mut value_9 = U;
    let mut value_10 = Null;
    let _value_3 = N(0.0);
    let value_4 =
        N(c.num(c.bin("+", c.get(me.clone(), "celX")?, arg_1.clone())) - get_num(c, &me, "X")?);
    let value_5 = c.bin(
        "+",
        N(c.num(c.bin("+", c.get(me.clone(), "celY")?, arg_2.clone())) - get_num(c, &me, "Y")?),
        N(get_num(c, &me, "scY")? / 2.0),
    );
    let value_6 = c.bin(
        "+",
        N((c.num(c.call(
            c.class("Math"),
            "max",
            vec![
                N((c.num(value_4.clone())).abs()),
                N((c.num(value_5.clone())).abs()),
            ],
        )?) / get_num(c, &c.class("World"), "maxdelta")?)
        .floor()),
        N(1.0),
    );
    let mut value_7 = N(1.0);
    while c.truth(c.bin("<", value_7.clone(), value_6.clone())) {
        c.tick()?;
        value_8 = c.bin(
            "+",
            c.get(me.clone(), "X")?,
            N((c.num(value_4.clone()) * c.num(value_7.clone())) / c.num(value_6.clone())),
        );
        value_9 = c.bin(
            "+",
            N(get_num(c, &me, "Y")? - (get_num(c, &me, "scY")? / 2.0)),
            N((c.num(value_5.clone()) * c.num(value_7.clone())) / c.num(value_6.clone())),
        );
        value_10 = c.call(
            c.get(c.get(c.class("World"), "w")?, "loc")?,
            "getAbsTile",
            vec![
                N((c.num(value_8.clone())).floor()),
                N((c.num(value_9.clone())).floor()),
            ],
        )?;
        if ((((c.equal(c.get(value_10.clone(), "phis")?, N(1.0))
            && c.truth(c.bin(">=", value_8.clone(), c.get(value_10.clone(), "phX1")?)))
            && c.truth(c.bin("<=", value_8.clone(), c.get(value_10.clone(), "phX2")?)))
            && c.truth(c.bin(">=", value_9.clone(), c.get(value_10.clone(), "phY1")?)))
            && c.truth(c.bin("<=", value_9.clone(), c.get(value_10.clone(), "phY2")?)))
        {
            c.set(me.clone(), "celX", value_8.clone())?;
            c.set(me.clone(), "celY", value_9.clone())?;
            return Ok(N(f64::from(to_i32(c.num(N(0.0))))));
        }
        value_7 = c.bin("+", value_7.clone(), N(1.0));
    }
    Ok(N(f64::from(to_i32(c.num(N(1.0))))))
}

// @as3 ported fe.unit.UnitPlayer.otherVisual | Rust implementation with shared game objects.
pub(super) fn unit_player_other_visual(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if !c.equal(
        c.get(me.clone(), "levit")?,
        c.get(me.clone(), "prev_levit")?,
    ) {
        c.call(me.clone(), "setFilters", vec![])?;
    }
    c.set(me.clone(), "prev_levit", c.get(me.clone(), "levit")?)?;
    if (get_bool(c, &me, "currentWeapon")?
        && (get_num(c, &c.get(me.clone(), "currentWeapon")?, "t_reload")? > 1.0))
    {
        if !(get_bool(c, &c.get(me.clone(), "reloadbar")?, "visible")?) {
            c.set(c.get(me.clone(), "reloadbar")?, "visible", B(true))?;
        }
        c.call(
            c.get(me.clone(), "reloadbar")?,
            "gotoAndStop",
            vec![
                c.bin(
                    "+",
                    N(
                        ((get_num(c, &c.get(me.clone(), "currentWeapon")?, "t_reload")?
                            / (get_num(c, &c.get(me.clone(), "currentWeapon")?, "reload")?
                                * get_num(
                                    c,
                                    &c.get(me.clone(), "currentWeapon")?,
                                    "reloadMult",
                                )?))
                            * 11.0)
                            .floor(),
                    ),
                    N(1.0),
                ),
            ],
        )?;
        c.call(
            c.get(c.get(c.class("World"), "w")?, "gui")?,
            "setHolder",
            vec![],
        )?;
    } else {
        if get_bool(c, &c.get(me.clone(), "reloadbar")?, "visible")? {
            c.set(c.get(me.clone(), "reloadbar")?, "visible", B(false))?;
        }
    }
    c.set(
        me.clone(),
        "hair",
        c.get(
            c.get(
                c.get(
                    c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                    "head",
                )?,
                "morda",
            )?,
            "hair",
        )?,
    )?;
    if get_bool(c, &me, "hair")? {
        if !c.equal(c.get(me.clone(), "hairY")?, N(-c.num(N(1000.0)))) {
            {
                let receiver = me.clone();
                let field = "hairDY";
                let old = c.get(receiver.clone(), field)?;
                c.set(
                    receiver,
                    field,
                    c.bin(
                        "+",
                        old,
                        N(((c.num(c.bin(
                            "+",
                            N(get_num(c, &me, "Y")? / 5.0),
                            N(get_num(
                                c,
                                &c.get(
                                    c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                                    "head",
                                )?,
                                "y",
                            )? * 4.0),
                        )) - get_num(
                            c,
                            &c.get(
                                c.get(
                                    c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                                    "head",
                                )?,
                                "morda",
                            )?,
                            "rotation",
                        )?) - get_num(c, &me, "hairY")?)
                            / 4.0),
                    ),
                )?;
            }
            {
                let receiver = me.clone();
                let field = "hairR";
                let old = c.get(receiver.clone(), field)?;
                c.set(
                    receiver,
                    field,
                    c.bin("+", old, c.get(me.clone(), "hairDY")?),
                )?;
            }
            {
                let receiver = me.clone();
                let field = "hairDY";
                let old = c.get(receiver.clone(), field)?;
                c.set(
                    receiver,
                    field,
                    c.bin("-", old, N(get_num(c, &me, "hairR")? / 4.0)),
                )?;
            }
            {
                let receiver = me.clone();
                let field = "hairDY";
                let old = c.get(receiver.clone(), field)?;
                c.set(receiver, field, c.bin("*", old, N(0.8)))?;
            }
            if (get_num(c, &me, "hairR")? > 8.0) {
                c.set(me.clone(), "hairR", N(8.0))?;
            }
            if c.truth(c.bin("<", c.get(me.clone(), "hairR")?, N(-c.num(N(8.0))))) {
                c.set(me.clone(), "hairR", N(-c.num(N(8.0))))?;
            }
        }
        c.set(
            me.clone(),
            "hairY",
            N(c.num(c.bin(
                "+",
                N(get_num(c, &me, "Y")? / 5.0),
                N(get_num(
                    c,
                    &c.get(
                        c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                        "head",
                    )?,
                    "y",
                )? * 4.0),
            )) - get_num(
                c,
                &c.get(
                    c.get(
                        c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                        "head",
                    )?,
                    "morda",
                )?,
                "rotation",
            )?),
        )?;
        c.set(
            c.get(me.clone(), "hair")?,
            "rotation",
            c.get(me.clone(), "hairR")?,
        )?;
        c.set(
            me.clone(),
            "tail",
            c.get(
                c.get(
                    c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                    "tail",
                )?,
                "h0",
            )?,
        )?;
        if get_bool(c, &me, "tail")? {
            c.set(
                c.get(me.clone(), "tail")?,
                "rotation",
                N(-c.num(c.get(me.clone(), "hairR")?)),
            )?;
        }
        c.set(
            me.clone(),
            "tail",
            c.get(
                c.get(
                    c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                    "tail",
                )?,
                "h1",
            )?,
        )?;
        if get_bool(c, &me, "tail")? {
            c.set(
                c.get(me.clone(), "tail")?,
                "rotation",
                N(-c.num(c.get(me.clone(), "hairR")?)),
            )?;
        }
    }
    if (get_num(c, &c.get(me.clone(), "vis")?, "scaleX")? > 0.0) {
        c.set(
            c.get(
                c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                "pip1",
            )?,
            "visible",
            B(true),
        )?;
        c.set(
            c.get(
                c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                "pip2",
            )?,
            "visible",
            B(false),
        )?;
        if get_bool(
            c,
            &c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
            "frleg3",
        )? {
            c.set(
                c.get(
                    c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                    "pip1",
                )?,
                "x",
                c.get(
                    c.get(
                        c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                        "frleg3",
                    )?,
                    "x",
                )?,
            )?;
            c.set(
                c.get(
                    c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                    "pip1",
                )?,
                "y",
                c.get(
                    c.get(
                        c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                        "frleg3",
                    )?,
                    "y",
                )?,
            )?;
            c.set(
                c.get(
                    c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                    "pip1",
                )?,
                "rotation",
                c.get(
                    c.get(
                        c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                        "frleg3",
                    )?,
                    "rotation",
                )?,
            )?;
        }
    } else {
        c.set(
            c.get(
                c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                "pip2",
            )?,
            "visible",
            B(true),
        )?;
        c.set(
            c.get(
                c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                "pip1",
            )?,
            "visible",
            B(false),
        )?;
        if get_bool(
            c,
            &c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
            "flleg3",
        )? {
            c.set(
                c.get(
                    c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                    "pip2",
                )?,
                "x",
                c.get(
                    c.get(
                        c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                        "flleg3",
                    )?,
                    "x",
                )?,
            )?;
            c.set(
                c.get(
                    c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                    "pip2",
                )?,
                "y",
                c.get(
                    c.get(
                        c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                        "flleg3",
                    )?,
                    "y",
                )?,
            )?;
            c.set(
                c.get(
                    c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                    "pip2",
                )?,
                "rotation",
                c.get(
                    c.get(
                        c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                        "flleg3",
                    )?,
                    "rotation",
                )?,
            )?;
        }
    }
    c.set(
        c.get(
            c.get(
                c.get(
                    c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                    "head",
                )?,
                "morda",
            )?,
            "magic",
        )?,
        "alpha",
        N(get_num(c, &me, "aMC")? / 100.0),
    )?;
    c.set(
        c.get(
            c.get(
                c.get(
                    c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                    "head",
                )?,
                "morda",
            )?,
            "magic",
        )?,
        "visible",
        B(get_num(
            c,
            &c.get(
                c.get(
                    c.get(
                        c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                        "head",
                    )?,
                    "morda",
                )?,
                "magic",
            )?,
            "alpha",
        )? > 0.0),
    )?;
    if get_bool(c, &c.get(me.clone(), "pers")?, "ableFly")? {
        if get_bool(
            c,
            &c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
            "rwing",
        )? {
            c.set(
                c.get(
                    c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                    "rwing",
                )?,
                "visible",
                B(true),
            )?;
        }
        if get_bool(
            c,
            &c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
            "lwing",
        )? {
            c.set(
                c.get(
                    c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                    "lwing",
                )?,
                "visible",
                B(true),
            )?;
        }
        if (get_bool(c, &c.get(c.class("World"), "w")?, "alicorn")?
            || (get_bool(c, &me, "currentArmor")?
                && get_bool(c, &c.get(me.clone(), "currentArmor")?, "ableFly")?))
        {
            match (|| -> Result<()> {
                if !c.equal(
                    c.get(
                        c.get(
                            c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                            "rwing",
                        )?,
                        "currentFrame",
                    )?,
                    N(11.0),
                ) {
                    c.call(
                        c.get(
                            c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                            "rwing",
                        )?,
                        "gotoAndStop",
                        vec![N(11.0)],
                    )?;
                }
                if !c.equal(
                    c.get(
                        c.get(
                            c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                            "lwing",
                        )?,
                        "currentFrame",
                    )?,
                    N(11.0),
                ) {
                    c.call(
                        c.get(
                            c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                            "lwing",
                        )?,
                        "gotoAndStop",
                        vec![N(11.0)],
                    )?;
                }
                c.set(
                    c.get(
                        c.get(
                            c.get(
                                c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                                "rwing",
                            )?,
                            "wing",
                        )?,
                        "wing2",
                    )?,
                    "rotation",
                    N(50.0 - ((get_num(c, &me, "dx")?).abs() * 1.6)),
                )?;
                c.set(
                    c.get(
                        c.get(
                            c.get(
                                c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                                "lwing",
                            )?,
                            "wing",
                        )?,
                        "wing2",
                    )?,
                    "rotation",
                    N(50.0 - ((get_num(c, &me, "dx")?).abs() * 1.2)),
                )?;
                Ok(())
            })() {
                Ok(()) => {}
                Err(Flow::Error(_)) => {}
                Err(other) => return Err(other),
            }
        } else {
            if (((get_bool(c, &me, "isFly")? && !(get_bool(c, &me, "stay")?))
                && !(get_bool(c, &me, "isPlav")?))
                && !(get_bool(c, &me, "isLaz")?))
            {
                if (get_bool(
                    c,
                    &c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                    "rwing",
                )? && c.equal(
                    c.get(
                        c.get(
                            c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                            "rwing",
                        )?,
                        "currentFrame",
                    )?,
                    N(1.0),
                )) {
                    c.call(
                        c.get(
                            c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                            "rwing",
                        )?,
                        "gotoAndPlay",
                        vec![N(2.0)],
                    )?;
                }
                if (get_bool(
                    c,
                    &c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                    "lwing",
                )? && c.equal(
                    c.get(
                        c.get(
                            c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                            "lwing",
                        )?,
                        "currentFrame",
                    )?,
                    N(1.0),
                )) {
                    c.call(
                        c.get(
                            c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                            "lwing",
                        )?,
                        "gotoAndPlay",
                        vec![N(2.0)],
                    )?;
                }
            } else {
                if get_bool(
                    c,
                    &c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                    "rwing",
                )? {
                    c.call(
                        c.get(
                            c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                            "rwing",
                        )?,
                        "gotoAndStop",
                        vec![N(1.0)],
                    )?;
                }
                if get_bool(
                    c,
                    &c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                    "lwing",
                )? {
                    c.call(
                        c.get(
                            c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                            "lwing",
                        )?,
                        "gotoAndStop",
                        vec![N(1.0)],
                    )?;
                }
            }
        }
    } else {
        if get_bool(
            c,
            &c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
            "rwing",
        )? {
            c.set(
                c.get(
                    c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                    "rwing",
                )?,
                "visible",
                B(false),
            )?;
        }
        if get_bool(
            c,
            &c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
            "lwing",
        )? {
            c.set(
                c.get(
                    c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                    "lwing",
                )?,
                "visible",
                B(false),
            )?;
        }
    }
    if ((get_bool(c, &c.get(me.clone(), "vis")?, "shit")?
        && !(get_bool(c, &c.get(c.get(me.clone(), "vis")?, "shit")?, "visible")?))
        && (get_num(c, &me, "shithp")? > 0.0))
    {
        c.set(
            c.get(c.get(me.clone(), "vis")?, "shit")?,
            "visible",
            B(true),
        )?;
        c.call(
            c.get(c.get(me.clone(), "vis")?, "shit")?,
            "gotoAndPlay",
            vec![N(1.0)],
        )?;
    }
    if ((get_bool(c, &c.get(me.clone(), "vis")?, "shit")?
        && get_bool(c, &c.get(c.get(me.clone(), "vis")?, "shit")?, "visible")?)
        && (get_num(c, &me, "shithp")? <= 0.0))
    {
        c.set(
            c.get(c.get(me.clone(), "vis")?, "shit")?,
            "visible",
            B(false),
        )?;
        c.call(
            c.get(c.get(me.clone(), "vis")?, "shit")?,
            "gotoAndStop",
            vec![N(1.0)],
        )?;
    }
    if (get_num(c, &me, "isFetter")? > 0.0) {
        c.set(
            me.clone(),
            "dfx",
            N(get_num(c, &me, "fetX")? - get_num(c, &me, "X")?),
        )?;
        c.set(
            me.clone(),
            "dfy",
            c.bin(
                "+",
                N(get_num(c, &me, "fetY")? - get_num(c, &me, "Y")?),
                N(30.0),
            ),
        )?;
        c.set(
            me.clone(),
            "rfetter",
            N((c.num(c.bin(
                "+",
                N(get_num(c, &me, "dfx")? * get_num(c, &me, "dfx")?),
                N(get_num(c, &me, "dfy")? * get_num(c, &me, "dfy")?),
            )))
            .sqrt()),
        )?;
        c.set(
            c.get(c.get(me.clone(), "vis")?, "fetter")?,
            "visible",
            B(true),
        )?;
        c.set(
            c.get(c.get(me.clone(), "vis")?, "fetter")?,
            "scaleX",
            N(get_num(c, &me, "rfetter")? / 100.0),
        )?;
        c.set(
            c.get(c.get(me.clone(), "vis")?, "fetter")?,
            "rotation",
            N(((get_num(c, &me, "dfy")?)
                .atan2(get_num(c, &me, "dfx")? * get_num(c, &me, "storona")?)
                / std::f64::consts::PI)
                * 180.0),
        )?;
    } else {
        c.set(
            c.get(c.get(me.clone(), "vis")?, "fetter")?,
            "visible",
            B(false),
        )?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitPlayer.visDetails | Rust implementation with shared game objects.
pub(super) fn unit_player_vis_details(c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    c.call(
        c.get(c.get(c.class("World"), "w")?, "gui")?,
        "setHp",
        vec![],
    )?;
    Ok(U)
}

// @as3 ported fe.unit.UnitPon.setWeaponPos | Rust implementation with shared game objects.
pub(super) fn unit_pon_set_weapon_pos(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let x = get_num(c, &me, "X")?;
    let y = get_num(c, &me, "Y")?;
    let height = get_num(c, &me, "scY")?;
    let (mut weapon_x, height_factor) = if get_num(c, &me, "weaponKrep")? == 0.0 {
        let facing = get_num(c, &me, "storona")?;
        let target = get_num(c, &me, "celX")?;
        let ahead = (facing > 0.0 && target > get_num(c, &me, "X2")?)
            || (facing < 0.0 && target < get_num(c, &me, "X1")?);
        let offset = if ahead && !get_bool(c, &me, "isLaz")? {
            get_num(c, &me, "scX")? * facing
        } else {
            0.0
        };
        (
            x + offset,
            if super::super::arg_i32(c, args, 0, 0) == 1 {
                0.4
            } else {
                0.7
            },
        )
    } else {
        (x, 0.5)
    };
    if get_num(c, &me, "weaponKrep")? == 0.0 {
        let world = c.class("World");
        // The obstacle probe uses the previous pose's vertical anchor.
        let col = (weapon_x + get_num(c, &me, "storona")? * 15.0) / get_num(c, &world, "tileX")?;
        let row = get_num(c, &me, "weaponY")? / get_num(c, &world, "tileY")?;
        let tile = c.call(
            c.get(me.clone(), "loc")?,
            "getTile",
            vec![N(col.floor()), N(row.floor())],
        )?;
        if get_num(c, &tile, "phis")? == 1.0 {
            weapon_x = x;
        }
    }
    c.set(me.clone(), "weaponX", N(weapon_x))?;
    c.set(me, "weaponY", N(y - height * height_factor))?;
    Ok(U)
}

// @as3 ported fe.unit.UnitPon.sndStep | Rust implementation with shared game objects.
pub(super) fn unit_pon_snd_step(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(c.num(arg(args, 0)))));
    let arg_2 = N(f64::from(to_i32(
        c.num(args.get(1).cloned().unwrap_or(N(0.0))),
    )));
    let mut value_3 = N(f64::from(to_i32(c.num(N(0.0)))));
    let mut value_4 = N(f64::from(to_i32(c.num(N(0.0)))));
    if (is_nullish(&c.get(me.clone(), "loc")?)
        || !(get_bool(c, &c.get(me.clone(), "loc")?, "active")?))
    {
        return Ok(U);
    }
    let mut value_5 = s("footstep");
    if c.equal(c.get(me.clone(), "mat")?, N(1.0)) {
        value_5 = s("metalstep");
    }
    if c.equal(arg_2.clone(), N(0.0)) {
        value_4 = N(f64::from(to_i32(c.num(c.bin(
            "+",
            N((c.random() * 4.0).floor()),
            N(1.0),
        )))));
    } else {
        if c.equal(arg_2.clone(), N(1.0)) {
            value_3 = N(f64::from(to_i32(c.num(N(c.num(arg_1.clone()) % 16.0)))));
            if c.equal(value_3.clone(), N(5.0)) {
                value_4 = N(f64::from(to_i32(c.num(N(1.0)))));
            } else {
                if c.equal(value_3.clone(), N(7.0)) {
                    value_4 = N(f64::from(to_i32(c.num(N(4.0)))));
                } else {
                    if c.equal(value_3.clone(), N(13.0)) {
                        value_4 = N(f64::from(to_i32(c.num(N(2.0)))));
                    } else {
                        if !c.equal(value_3.clone(), N(15.0)) {
                            return Ok(U);
                        }
                        value_4 = N(f64::from(to_i32(c.num(N(3.0)))));
                    }
                }
            }
        } else {
            if c.equal(arg_2.clone(), N(2.0)) {
                value_3 = N(f64::from(to_i32(c.num(N(c.num(arg_1.clone()) % 8.0)))));
                if c.equal(value_3.clone(), N(1.0)) {
                    value_4 = N(f64::from(to_i32(c.num(N(4.0)))));
                } else {
                    if c.equal(value_3.clone(), N(2.0)) {
                        value_4 = N(f64::from(to_i32(c.num(N(1.0)))));
                    } else {
                        if c.equal(value_3.clone(), N(5.0)) {
                            value_4 = N(f64::from(to_i32(c.num(N(2.0)))));
                        } else {
                            if !c.equal(value_3.clone(), N(6.0)) {
                                return Ok(U);
                            }
                            value_4 = N(f64::from(to_i32(c.num(N(3.0)))));
                        }
                    }
                }
            } else {
                if c.equal(arg_2.clone(), N(3.0)) {
                    value_3 = N(f64::from(to_i32(c.num(N(c.num(arg_1.clone()) % 14.0)))));
                    if c.equal(value_3.clone(), N(4.0)) {
                        value_4 = N(f64::from(to_i32(c.num(N(4.0)))));
                    } else {
                        if c.equal(value_3.clone(), N(6.0)) {
                            value_4 = N(f64::from(to_i32(c.num(N(1.0)))));
                        } else {
                            if c.equal(value_3.clone(), N(10.0)) {
                                value_4 = N(f64::from(to_i32(c.num(N(2.0)))));
                            } else {
                                if !c.equal(value_3.clone(), N(12.0)) {
                                    return Ok(U);
                                }
                                value_4 = N(f64::from(to_i32(c.num(N(3.0)))));
                            }
                        }
                    }
                    c.call(
                        c.class("Snd"),
                        "ps",
                        vec![
                            c.bin("+", s("lazstep"), value_4.clone()),
                            c.get(me.clone(), "X")?,
                            c.get(me.clone(), "Y")?,
                            N(0.0),
                            N(((get_num(c, &me, "footstepVol")? * 2.0)
                                - get_num(c, &me, "volMinus")?)
                                * get_num(c, &c.class("Snd"), "stepVol")?),
                        ],
                    )?;
                    return Ok(U);
                }
                if c.equal(arg_2.clone(), N(4.0)) {
                    value_3 = N(f64::from(to_i32(c.num(N(c.num(arg_1.clone()) % 24.0)))));
                    if c.equal(value_3.clone(), N(4.0)) {
                        value_4 = N(f64::from(to_i32(c.num(N(4.0)))));
                    } else {
                        if c.equal(value_3.clone(), N(9.0)) {
                            value_4 = N(f64::from(to_i32(c.num(N(1.0)))));
                        } else {
                            if c.equal(value_3.clone(), N(16.0)) {
                                value_4 = N(f64::from(to_i32(c.num(N(2.0)))));
                            } else {
                                if !c.equal(value_3.clone(), N(21.0)) {
                                    return Ok(U);
                                }
                                value_4 = N(f64::from(to_i32(c.num(N(3.0)))));
                            }
                        }
                    }
                }
            }
        }
    }
    let value_6 = if c.truth(c.call(me.clone(), "isrnd", vec![])?) {
        s("a")
    } else {
        s("")
    };
    if c.equal(c.get(me.clone(), "stayMat")?, N(1.0)) {
        value_5 = s("metalstep");
    }
    c.call(
        c.class("Snd"),
        "ps",
        vec![
            c.bin(
                "+",
                c.bin("+", value_5.clone(), value_4.clone()),
                value_6.clone(),
            ),
            c.get(me.clone(), "X")?,
            c.get(me.clone(), "Y")?,
            N(0.0),
            N(
                ((get_num(c, &me, "footstepVol")? - get_num(c, &me, "volMinus")?)
                    * get_num(c, &c.class("Snd"), "stepVol")?),
            ),
        ],
    )?;
    Ok(U)
}

// @as3 ported fe.unit.UnitPon.sndFall | Rust implementation with shared game objects.
pub(super) fn unit_pon_snd_fall(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_2 = N(f64::from(to_i32(c.num(N(0.0)))));
    if (is_nullish(&c.get(me.clone(), "loc")?)
        || !(get_bool(c, &c.get(me.clone(), "loc")?, "active")?))
    {
        return Ok(U);
    }
    let value_1 = if c.truth(c.call(me.clone(), "isrnd", vec![])?) {
        s("a")
    } else {
        s("")
    };
    let mut value_3 = s("footstep");
    if c.equal(c.get(me.clone(), "stayMat")?, N(1.0)) {
        value_3 = s("metalstep");
    }
    value_2 = N(f64::from(to_i32(c.num(c.bin(
        "+",
        N((c.random() * 4.0).floor()),
        N(1.0),
    )))));
    c.call(
        c.class("Snd"),
        "ps",
        vec![
            c.bin(
                "+",
                c.bin("+", value_3.clone(), value_2.clone()),
                value_1.clone(),
            ),
            c.get(me.clone(), "X")?,
            c.get(me.clone(), "Y")?,
            N(0.0),
            N(get_num(c, &me, "footstepVol")? - get_num(c, &me, "volMinus")?),
        ],
    )?;
    value_2 = N(f64::from(to_i32(c.num(c.bin(
        "+",
        N((c.random() * 4.0).floor()),
        N(1.0),
    )))));
    c.call(
        c.class("Snd"),
        "ps",
        vec![
            c.bin(
                "+",
                c.bin("+", value_3.clone(), value_2.clone()),
                value_1.clone(),
            ),
            c.get(me.clone(), "X")?,
            c.get(me.clone(), "Y")?,
            N(0.0),
            N(get_num(c, &me, "footstepVol")? - get_num(c, &me, "volMinus")?),
        ],
    )?;
    Ok(U)
}
