use super::*;

// @as3 ported fe.weapon.Bullet.sound | Rust implementation with shared game objects.
pub(super) fn bullet_sound(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(c.num(arg(args, 0)))));
    if (get_bool(c, &me, "weap")? && !c.equal(c.get(c.get(me.clone(), "weap")?, "sndHit")?, s("")))
    {
        c.call(
            c.class("Snd"),
            "ps",
            vec![
                c.get(c.get(me.clone(), "weap")?, "sndHit")?,
                c.get(me.clone(), "X")?,
                c.get(me.clone(), "Y")?,
            ],
        )?;
    }
    if ((get_num(c, &me, "tipDecal")? <= 0.0) || (get_num(c, &me, "tipDecal")? > 6.0)) {
        return Ok(U);
    }
    if (get_num(c, &c.class("Snd"), "t_hit")? <= 0.0) {
        if c.equal(arg_1.clone(), N(1.0)) {
            c.call(
                c.class("Snd"),
                "ps",
                vec![
                    s("hit_metal"),
                    c.get(me.clone(), "X")?,
                    c.get(me.clone(), "Y")?,
                    N(0.0),
                    N(0.4),
                ],
            )?;
        }
        if ((c.equal(arg_1.clone(), N(2.0)) || c.equal(arg_1.clone(), N(4.0)))
            || c.equal(arg_1.clone(), N(6.0)))
        {
            c.call(
                c.class("Snd"),
                "ps",
                vec![
                    s("hit_concrete"),
                    c.get(me.clone(), "X")?,
                    c.get(me.clone(), "Y")?,
                    N(0.0),
                    N(0.5),
                ],
            )?;
        }
        if c.equal(arg_1.clone(), N(3.0)) {
            c.call(
                c.class("Snd"),
                "ps",
                vec![
                    s("hit_wood"),
                    c.get(me.clone(), "X")?,
                    c.get(me.clone(), "Y")?,
                    N(0.0),
                    N(0.5),
                ],
            )?;
        }
        if c.equal(arg_1.clone(), N(5.0)) {
            c.call(
                c.class("Snd"),
                "ps",
                vec![
                    s("hit_glass"),
                    c.get(me.clone(), "X")?,
                    c.get(me.clone(), "Y")?,
                    N(0.0),
                    N(0.5),
                ],
            )?;
        }
        if c.equal(arg_1.clone(), N(7.0)) {
            c.call(
                c.class("Snd"),
                "ps",
                vec![
                    s("hit_pole"),
                    c.get(me.clone(), "X")?,
                    c.get(me.clone(), "Y")?,
                    N(0.0),
                    N(0.5),
                ],
            )?;
        }
        if c.equal(arg_1.clone(), N(10.0)) {
            if c.equal(
                c.get(me.clone(), "tipDamage")?,
                c.get(c.class("Unit"), "D_BUL")?,
            ) {
                c.call(
                    c.class("Snd"),
                    "ps",
                    vec![
                        s("hit_bullet"),
                        c.get(me.clone(), "X")?,
                        c.get(me.clone(), "Y")?,
                        N(0.0),
                        N(0.8),
                    ],
                )?;
            } else {
                if c.equal(
                    c.get(me.clone(), "tipDamage")?,
                    c.get(c.class("Unit"), "D_BLADE")?,
                ) {
                    c.call(
                        c.class("Snd"),
                        "ps",
                        vec![
                            s("hit_blade"),
                            c.get(me.clone(), "X")?,
                            c.get(me.clone(), "Y")?,
                            N(0.0),
                            N(0.8),
                        ],
                    )?;
                } else {
                    c.call(
                        c.class("Snd"),
                        "ps",
                        vec![
                            s("hit_flesh"),
                            c.get(me.clone(), "X")?,
                            c.get(me.clone(), "Y")?,
                            N(0.0),
                            N(0.5),
                        ],
                    )?;
                }
            }
        }
        if c.equal(arg_1.clone(), N(11.0)) {
            c.call(
                c.class("Snd"),
                "ps",
                vec![
                    s("hit_water"),
                    c.get(me.clone(), "X")?,
                    c.get(me.clone(), "Y")?,
                    N(0.0),
                    N(0.5),
                ],
            )?;
        }
        if c.equal(arg_1.clone(), N(12.0)) {
            c.call(
                c.class("Snd"),
                "ps",
                vec![
                    s("hit_slime"),
                    c.get(me.clone(), "X")?,
                    c.get(me.clone(), "Y")?,
                    N(0.0),
                    N(0.5),
                ],
            )?;
        }
        c.set(
            c.class("Snd"),
            "t_hit",
            c.bin("+", N(c.random() * 3.0), N(3.0)),
        )?;
    }
    Ok(U)
}

// @as3 ported fe.weapon.Trasser.run | Rust implementation with shared game objects.
pub(super) fn trasser_run(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(
        c.num(args.first().cloned().unwrap_or(N(1.0))),
    )));
    let mut value_2 = Null;
    let mut _value_3 = U;
    if get_bool(c, &me, "vse")? {
        return Ok(U);
    }
    {
        let receiver = me.clone();
        let field = "X";
        let old = c.get(receiver.clone(), field)?;
        c.set(
            receiver,
            field,
            c.bin("+", old, N(get_num(c, &me, "dx")? / c.num(arg_1.clone()))),
        )?;
    }
    if ((get_num(c, &me, "X")? < 0.0)
        || c.truth(c.bin(
            ">=",
            c.get(me.clone(), "X")?,
            N(get_num(c, &c.get(me.clone(), "loc")?, "spaceX")?
                * get_num(c, &c.class("Tile"), "tileX")?),
        )))
    {
        c.set(me.clone(), "vse", B(true))?;
        return Ok(U);
    }
    if (get_num(c, &me, "dx")? < 0.0) {
        value_2 = c.call(
            c.get(me.clone(), "loc")?,
            "getAbsTile",
            vec![c.get(me.clone(), "X")?, c.get(me.clone(), "Y")?],
        )?;
        if ((((c.equal(c.get(value_2.clone(), "phis")?, N(1.0))
            && c.truth(c.bin(
                "<=",
                c.get(me.clone(), "X")?,
                c.get(value_2.clone(), "phX2")?,
            )))
            && c.truth(c.bin(
                ">=",
                c.get(me.clone(), "X")?,
                c.get(value_2.clone(), "phX1")?,
            )))
            && c.truth(c.bin(
                ">=",
                c.get(me.clone(), "Y")?,
                c.get(value_2.clone(), "phY1")?,
            )))
            && c.truth(c.bin(
                "<=",
                c.get(me.clone(), "Y")?,
                c.get(value_2.clone(), "phY2")?,
            )))
        {
            if !(get_bool(c, &me, "is_skok")?) {
                c.set(me.clone(), "vse", B(true))?;
            } else {
                c.set(
                    me.clone(),
                    "X",
                    c.bin("+", c.get(value_2.clone(), "phX2")?, N(1.0)),
                )?;
                c.set(
                    me.clone(),
                    "dx",
                    N((get_num(c, &me, "dx")? * get_num(c, &me, "skok")?).abs()),
                )?;
            }
        }
    }
    if (get_num(c, &me, "dx")? > 0.0) {
        value_2 = c.call(
            c.get(me.clone(), "loc")?,
            "getAbsTile",
            vec![c.get(me.clone(), "X")?, c.get(me.clone(), "Y")?],
        )?;
        if ((((c.equal(c.get(value_2.clone(), "phis")?, N(1.0))
            && c.truth(c.bin(
                ">=",
                c.get(me.clone(), "X")?,
                c.get(value_2.clone(), "phX1")?,
            )))
            && c.truth(c.bin(
                "<=",
                c.get(me.clone(), "X")?,
                c.get(value_2.clone(), "phX2")?,
            )))
            && c.truth(c.bin(
                ">=",
                c.get(me.clone(), "Y")?,
                c.get(value_2.clone(), "phY1")?,
            )))
            && c.truth(c.bin(
                "<=",
                c.get(me.clone(), "Y")?,
                c.get(value_2.clone(), "phY2")?,
            )))
        {
            if !(get_bool(c, &me, "is_skok")?) {
                c.set(me.clone(), "vse", B(true))?;
            } else {
                c.set(me.clone(), "X", N(get_num(c, &value_2, "phX1")? - 1.0))?;
                c.set(
                    me.clone(),
                    "dx",
                    N(-c.num(N((get_num(c, &me, "dx")? * get_num(c, &me, "skok")?).abs()))),
                )?;
            }
        }
    }
    if get_bool(c, &me, "vse")? {
        {
            let receiver = me.clone();
            let field = "Y";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin("+", old, N(get_num(c, &me, "dy")? / c.num(arg_1.clone()))),
            )?;
        }
        return Ok(U);
    }
    if (get_num(c, &me, "dy")? < 0.0) {
        {
            let receiver = me.clone();
            let field = "Y";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin("+", old, N(get_num(c, &me, "dy")? / c.num(arg_1.clone()))),
            )?;
        }
        value_2 = c.call(
            c.get(me.clone(), "loc")?,
            "getAbsTile",
            vec![c.get(me.clone(), "X")?, c.get(me.clone(), "Y")?],
        )?;
        if ((((c.equal(c.get(value_2.clone(), "phis")?, N(1.0))
            && c.truth(c.bin(
                "<=",
                c.get(me.clone(), "Y")?,
                c.get(value_2.clone(), "phY2")?,
            )))
            && c.truth(c.bin(
                ">=",
                c.get(me.clone(), "Y")?,
                c.get(value_2.clone(), "phY1")?,
            )))
            && c.truth(c.bin(
                ">=",
                c.get(me.clone(), "X")?,
                c.get(value_2.clone(), "phX1")?,
            )))
            && c.truth(c.bin(
                "<=",
                c.get(me.clone(), "X")?,
                c.get(value_2.clone(), "phX2")?,
            )))
        {
            if !(get_bool(c, &me, "is_skok")?) {
                c.set(me.clone(), "vse", B(true))?;
            } else {
                c.set(
                    me.clone(),
                    "Y",
                    c.bin("+", c.get(value_2.clone(), "phY2")?, N(1.0)),
                )?;
                c.set(
                    me.clone(),
                    "dy",
                    N((get_num(c, &me, "dy")? * get_num(c, &me, "skok")?).abs()),
                )?;
            }
        }
    }
    _value_3 = N(0.0);
    if (get_num(c, &me, "dy")? > 0.0) {
        {
            let receiver = me.clone();
            let field = "Y";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin("+", old, N(get_num(c, &me, "dy")? / c.num(arg_1.clone()))),
            )?;
        }
        if c.truth(c.bin(
            ">=",
            c.get(me.clone(), "Y")?,
            N(get_num(c, &c.get(me.clone(), "loc")?, "spaceY")?
                * get_num(c, &c.class("Tile"), "tileY")?),
        )) {
            c.set(me.clone(), "vse", B(true))?;
            return Ok(U);
        }
        value_2 = c.call(
            c.get(me.clone(), "loc")?,
            "getAbsTile",
            vec![c.get(me.clone(), "X")?, c.get(me.clone(), "Y")?],
        )?;
        if ((((c.equal(c.get(value_2.clone(), "phis")?, N(1.0))
            && c.truth(c.bin(
                ">=",
                c.get(me.clone(), "Y")?,
                c.get(value_2.clone(), "phY1")?,
            )))
            && c.truth(c.bin(
                "<=",
                c.get(me.clone(), "Y")?,
                c.get(value_2.clone(), "phY2")?,
            )))
            && c.truth(c.bin(
                ">=",
                c.get(me.clone(), "X")?,
                c.get(value_2.clone(), "phX1")?,
            )))
            && c.truth(c.bin(
                "<=",
                c.get(me.clone(), "X")?,
                c.get(value_2.clone(), "phX2")?,
            )))
        {
            c.set(me.clone(), "Y", N(get_num(c, &value_2, "phY1")? - 1.0))?;
            if !(get_bool(c, &me, "is_skok")?) {
                c.set(me.clone(), "vse", B(true))?;
            } else {
                if (get_num(c, &me, "dy")? > 2.0) {
                    c.set(
                        me.clone(),
                        "dy",
                        N(-c.num(N((get_num(c, &me, "dy")? * get_num(c, &me, "skok")?).abs()))),
                    )?;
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
                } else {
                    c.set(me.clone(), "dy", N(0.0))?;
                    c.set(me.clone(), "stay", B(true))?;
                }
            }
        }
    }
    Ok(U)
}

// @as3 ported fe.weapon.WClub.lineCel | Rust implementation with shared game objects.
pub(super) fn w_club_line_cel(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_8 = Null;
    let _value_1 = N(0.0);
    let value_2 = N(c.num(c.get(c.get(me.clone(), "owner")?, "X")?));
    let value_3 = N(get_num(c, &c.get(me.clone(), "owner")?, "Y")?
        - (get_num(c, &c.get(me.clone(), "owner")?, "scY")? * 0.75));
    let value_4 = N(get_num(c, &me, "celX")? - c.num(value_2.clone()));
    let value_5 = N(get_num(c, &me, "celY")? - c.num(value_3.clone()));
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
        c.set(
            me.clone(),
            "celX",
            c.bin(
                "+",
                value_2.clone(),
                N((c.num(value_4.clone()) * c.num(value_7.clone())) / c.num(value_6.clone())),
            ),
        )?;
        c.set(
            me.clone(),
            "celY",
            c.bin(
                "+",
                value_3.clone(),
                N((c.num(value_5.clone()) * c.num(value_7.clone())) / c.num(value_6.clone())),
            ),
        )?;
        value_8 = c.call(
            c.get(c.get(c.class("World"), "w")?, "loc")?,
            "getAbsTile",
            vec![
                N((get_num(c, &me, "celX")?).floor()),
                N((get_num(c, &me, "celY")?).floor()),
            ],
        )?;
        if ((((c.equal(c.get(value_8.clone(), "phis")?, N(1.0))
            && c.truth(c.bin(
                ">=",
                c.get(me.clone(), "celX")?,
                c.get(value_8.clone(), "phX1")?,
            )))
            && c.truth(c.bin(
                "<=",
                c.get(me.clone(), "celX")?,
                c.get(value_8.clone(), "phX2")?,
            )))
            && c.truth(c.bin(
                ">=",
                c.get(me.clone(), "celY")?,
                c.get(value_8.clone(), "phY1")?,
            )))
            && c.truth(c.bin(
                "<=",
                c.get(me.clone(), "celY")?,
                c.get(value_8.clone(), "phY2")?,
            )))
        {
            return Ok(N(f64::from(to_i32(c.num(N(0.0))))));
        }
        value_7 = c.bin("+", value_7.clone(), N(1.0));
    }
    Ok(N(f64::from(to_i32(c.num(N(1.0))))))
}

// @as3 ported fe.weapon.WClub.shoot | Rust implementation with shared game objects.
pub(super) fn w_club_shoot(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_2 = U;
    let mut value_1 = N(1.0);
    if get_bool(c, &me, "owner")? {
        value_1 = c.get(c.get(me.clone(), "owner")?, "weaponSkill")?;
        if get_bool(c, &c.get(me.clone(), "owner")?, "player")? {
            value_1 = c.get(me.clone(), "weaponSkill")?;
        }
    }
    if c.truth(c.bin(
        "<",
        c.get(me.clone(), "hp")?,
        N(get_num(c, &me, "maxhp")? / 2.0),
    )) {
        c.set(
            me.clone(),
            "breaking",
            N(
                (((get_num(c, &me, "maxhp")? - get_num(c, &me, "hp")?)
                    / get_num(c, &me, "maxhp")?)
                    * 2.0)
                    - 1.0,
            ),
        )?;
    } else {
        c.set(me.clone(), "breaking", N(0.0))?;
    }
    c.set(c.get(me.clone(), "b")?, "off", B(false))?;
    c.set(
        c.get(me.clone(), "b")?,
        "loc",
        c.get(c.get(me.clone(), "owner")?, "loc")?,
    )?;
    c.set(
        c.get(me.clone(), "b")?,
        "knockx",
        c.get(me.clone(), "storona")?,
    )?;
    c.set(
        me.clone(),
        "curDam",
        c.call(
            me.clone(),
            "resultDamage",
            vec![c.get(me.clone(), "damage")?, value_1.clone()],
        )?,
    )?;
    c.set(
        c.get(me.clone(), "b")?,
        "damage",
        N(get_num(c, &me, "curDam")? * get_num(c, &me, "ammoDamage")?),
    )?;
    c.set(
        c.get(me.clone(), "b")?,
        "otbros",
        N(get_num(c, &me, "otbros")? * get_num(c, &me, "otbrosMult")?),
    )?;
    c.set(c.get(me.clone(), "b")?, "dist", N(0.0))?;
    c.set(c.get(me.clone(), "b")?, "tilehit", B(false))?;
    c.set(c.get(me.clone(), "b")?, "parr", Null)?;
    c.set(c.get(me.clone(), "b")?, "partEmit", B(true))?;
    if c.equal(c.get(me.clone(), "mtip")?, N(0.0)) {
        c.set(me.clone(), "sin2", c.get(me.clone(), "sin0")?)?;
        c.set(me.clone(), "cos2", c.get(me.clone(), "cos0")?)?;
        value_2 = N(0.0);
        while c.truth(c.bin("<=", value_2.clone(), c.get(me.clone(), "kolvzz")?)) {
            c.tick()?;
            c.set(
                c.get(c.get(me.clone(), "vzz")?, &c.text(value_2.clone()))?,
                "X",
                c.bin(
                    "+",
                    c.get(me.clone(), "X")?,
                    N(get_num(c, &me, "cos2")?
                        * c.num(c.bin(
                            "+",
                            c.get(me.clone(), "mindlina")?,
                            N(c.num(value_2.clone()) * get_num(c, &me, "stepdlina")?),
                        ))),
                ),
            )?;
            c.set(
                c.get(c.get(me.clone(), "vzz")?, &c.text(value_2.clone()))?,
                "Y",
                c.bin(
                    "+",
                    c.get(me.clone(), "Y")?,
                    N(get_num(c, &me, "sin2")?
                        * c.num(c.bin(
                            "+",
                            c.get(me.clone(), "mindlina")?,
                            N(c.num(value_2.clone()) * get_num(c, &me, "stepdlina")?),
                        ))),
                ),
            )?;
            value_2 = c.bin("+", value_2.clone(), N(1.0));
        }
    } else {
        c.set(me.clone(), "cos2", N((get_num(c, &me, "rot")?).cos()))?;
        c.set(me.clone(), "sin2", N((get_num(c, &me, "rot")?).sin()))?;
        c.set(
            c.get(c.get(me.clone(), "vzz")?, &c.text(N(0.0)))?,
            "X",
            c.bin(
                "+",
                c.get(me.clone(), "X")?,
                N(get_num(c, &me, "cos2")?
                    * (get_num(c, &me, "dlina")? - (0.25 * get_num(c, &me, "atDlina")?))),
            ),
        )?;
        c.set(
            c.get(c.get(me.clone(), "vzz")?, &c.text(N(0.0)))?,
            "Y",
            c.bin(
                "+",
                c.get(me.clone(), "Y")?,
                N(get_num(c, &me, "sin2")?
                    * (get_num(c, &me, "dlina")? - (0.25 * get_num(c, &me, "atDlina")?))),
            ),
        )?;
    }
    c.set(
        c.get(me.clone(), "b")?,
        "X",
        c.bin(
            "+",
            c.get(me.clone(), "X")?,
            N(get_num(c, &me, "cos2")? * get_num(c, &me, "dlina")?),
        ),
    )?;
    c.set(
        c.get(me.clone(), "b")?,
        "Y",
        c.bin(
            "+",
            c.get(me.clone(), "Y")?,
            N(get_num(c, &me, "sin2")? * get_num(c, &me, "dlina")?),
        ),
    )?;
    c.set(c.get(me.clone(), "b")?, "inWater", N(0.0))?;
    if (get_num(
        c,
        &c.call(
            c.get(me.clone(), "loc")?,
            "getAbsTile",
            vec![
                c.get(c.get(me.clone(), "b")?, "X")?,
                c.get(c.get(me.clone(), "b")?, "Y")?,
            ],
        )?,
        "water",
    )? > 0.0)
    {
        c.set(c.get(me.clone(), "b")?, "inWater", N(1.0))?;
    }
    if c.equal(c.get(me.clone(), "mtip")?, N(0.0)) {
        c.set(
            c.get(me.clone(), "b")?,
            "tileX",
            N((get_num(c, &c.get(me.clone(), "owner")?, "celX")?
                / get_num(c, &c.class("World"), "tileX")?)
            .floor()),
        )?;
        c.set(
            c.get(me.clone(), "b")?,
            "tileY",
            N((get_num(c, &c.get(me.clone(), "owner")?, "celY")?
                / get_num(c, &c.class("World"), "tileY")?)
            .floor()),
        )?;
    }
    if c.equal(c.get(me.clone(), "mtip")?, N(2.0)) {
        c.set(
            me.clone(),
            "quakeX",
            N(c.random() * get_num(c, &me, "otbros")?),
        )?;
        c.set(
            me.clone(),
            "quakeY",
            N(c.random() * get_num(c, &me, "otbros")?),
        )?;
    }
    if ((get_num(c, &me, "holder")? > 0.0) && (get_num(c, &me, "hold")? > 0.0)) {
        {
            let receiver = me.clone();
            let field = "hold";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin("-", old, c.get(me.clone(), "rashod")?),
            )?;
        }
        if ((get_bool(c, &c.get(me.clone(), "owner")?, "player")?
            && get_bool(c, &c.get(me.clone(), "loc")?, "train")?)
            && !c.equal(c.get(me.clone(), "ammo")?, s("recharg")))
        {
            {
                let receiver = c.get(
                    c.get(c.get(c.get(c.class("World"), "w")?, "invent")?, "items")?,
                    &c.text(c.get(me.clone(), "ammo")?),
                )?;
                let field = "kol";
                let old = c.get(receiver.clone(), field)?;
                c.set(
                    receiver,
                    field,
                    c.bin("+", old, c.get(me.clone(), "rashod")?),
                )?;
            }
        }
    }
    c.set(me.clone(), "t_auto", N(3.0))?;
    c.get(me.clone(), "b")
}

// @as3 ported fe.weapon.WPaint.lineCel | Rust implementation with shared game objects.
pub(super) fn w_paint_line_cel(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_8 = Null;
    let _value_1 = N(0.0);
    let value_2 = N(c.num(c.get(c.get(me.clone(), "owner")?, "X")?));
    let value_3 = N(get_num(c, &c.get(me.clone(), "owner")?, "Y")?
        - (get_num(c, &c.get(me.clone(), "owner")?, "scY")? * 0.75));
    let value_4 = N(get_num(c, &me, "celX")? - c.num(value_2.clone()));
    let value_5 = N(get_num(c, &me, "celY")? - c.num(value_3.clone()));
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
        c.set(
            me.clone(),
            "celX",
            c.bin(
                "+",
                value_2.clone(),
                N((c.num(value_4.clone()) * c.num(value_7.clone())) / c.num(value_6.clone())),
            ),
        )?;
        c.set(
            me.clone(),
            "celY",
            c.bin(
                "+",
                value_3.clone(),
                N((c.num(value_5.clone()) * c.num(value_7.clone())) / c.num(value_6.clone())),
            ),
        )?;
        value_8 = c.call(
            c.get(c.get(c.class("World"), "w")?, "loc")?,
            "getAbsTile",
            vec![
                N((get_num(c, &me, "celX")?).floor()),
                N((get_num(c, &me, "celY")?).floor()),
            ],
        )?;
        if ((((c.equal(c.get(value_8.clone(), "phis")?, N(1.0))
            && c.truth(c.bin(
                ">=",
                c.get(me.clone(), "celX")?,
                c.get(value_8.clone(), "phX1")?,
            )))
            && c.truth(c.bin(
                "<=",
                c.get(me.clone(), "celX")?,
                c.get(value_8.clone(), "phX2")?,
            )))
            && c.truth(c.bin(
                ">=",
                c.get(me.clone(), "celY")?,
                c.get(value_8.clone(), "phY1")?,
            )))
            && c.truth(c.bin(
                "<=",
                c.get(me.clone(), "celY")?,
                c.get(value_8.clone(), "phY2")?,
            )))
        {
            return Ok(N(f64::from(to_i32(c.num(N(0.0))))));
        }
        value_7 = c.bin("+", value_7.clone(), N(1.0));
    }
    Ok(N(f64::from(to_i32(c.num(N(1.0))))))
}

// @as3 ported fe.weapon.WPaint.actions | Rust implementation with shared game objects.
pub(super) fn w_paint_actions(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_2 = U;
    let mut value_3 = U;
    let mut value_1 = N(40.0 * get_num(c, &c.get(me.clone(), "owner")?, "storona")?);
    if get_bool(c, &c.get(me.clone(), "owner")?, "player")? {
        c.set(
            me.clone(),
            "celX",
            c.get(c.get(me.clone(), "owner")?, "celX")?,
        )?;
        c.set(
            me.clone(),
            "celY",
            c.get(c.get(me.clone(), "owner")?, "celY")?,
        )?;
        c.set(
            me.clone(),
            "storona",
            c.get(c.get(me.clone(), "owner")?, "storona")?,
        )?;
        c.set(
            c.get(me.clone(), "del")?,
            "x",
            N(get_num(c, &me, "celX")?
                - c.num(c.bin(
                    "+",
                    c.get(c.get(me.clone(), "owner")?, "X")?,
                    value_1.clone(),
                ))),
        )?;
        c.set(
            c.get(me.clone(), "del")?,
            "y",
            N(get_num(c, &me, "celY")? - get_num(c, &c.get(me.clone(), "owner")?, "weaponY")?),
        )?;
        c.call(
            me.clone(),
            "norma",
            vec![c.get(me.clone(), "del")?, N(600.0)],
        )?;
        value_1 = N(get_num(
            c,
            &c.get(
                c.cast(c.get(me.clone(), "owner")?, "UnitPlayer", false),
                "pers",
            )?,
            "meleeS",
        )? * get_num(c, &c.get(me.clone(), "owner")?, "storona")?);
        value_2 = N(get_num(c, &me, "celX")? - get_num(c, &me, "X")?);
        value_3 = N(get_num(c, &me, "celY")? - get_num(c, &me, "Y")?);
        c.set(
            me.clone(),
            "ready",
            B(c.num(c.bin(
                "+",
                N(c.num(value_2.clone()) * c.num(value_2.clone())),
                N(c.num(value_3.clone()) * c.num(value_3.clone())),
            )) < 100.0),
        )?;
        c.set(
            c.get(me.clone(), "del")?,
            "x",
            N((c.num(c.bin(
                "+",
                c.bin(
                    "+",
                    c.get(c.get(me.clone(), "owner")?, "X")?,
                    value_1.clone(),
                ),
                c.get(c.get(me.clone(), "del")?, "x")?,
            )) - get_num(c, &me, "X")?)
                / 2.0),
        )?;
        c.set(
            c.get(me.clone(), "del")?,
            "y",
            N((c.num(c.bin(
                "+",
                c.get(c.get(me.clone(), "owner")?, "weaponY")?,
                c.get(c.get(me.clone(), "del")?, "y")?,
            )) - get_num(c, &me, "Y")?)
                / 2.0),
        )?;
        if get_bool(c, &c.get(me.clone(), "owner")?, "player")? {
            c.call(
                me.clone(),
                "norma",
                vec![c.get(me.clone(), "del")?, N(20.0)],
            )?;
        }
        c.set(me.clone(), "pX", c.get(me.clone(), "X")?)?;
        c.set(me.clone(), "pY", c.get(me.clone(), "Y")?)?;
        {
            let receiver = me.clone();
            let field = "X";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin("+", old, c.get(c.get(me.clone(), "del")?, "x")?),
            )?;
        }
        {
            let receiver = me.clone();
            let field = "Y";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin("+", old, c.get(c.get(me.clone(), "del")?, "y")?),
            )?;
        }
    }
    Ok(U)
}

// @as3 ported fe.weapon.WPaint.attack | Rust implementation with shared game objects.
pub(super) fn w_paint_attack(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call(
        c.get(c.get(c.class("World"), "w")?, "grafon")?,
        "paint",
        vec![
            c.get(me.clone(), "pX")?,
            c.get(me.clone(), "pY")?,
            c.get(me.clone(), "X")?,
            c.get(me.clone(), "Y")?,
            c.get(c.get(c.get(c.class("World"), "w")?, "ctr")?, "keyRun")?,
        ],
    )?;
    Ok(B(true))
}

// @as3 ported fe.weapon.WThrow.animate | Rust implementation with shared game objects.
pub(super) fn w_throw_animate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call_super(me.clone(), "WThrow", "animate", vec![])?;
    c.set(c.get(me.clone(), "vis")?, "rotation", N(0.0))?;
    c.set(c.get(me.clone(), "vis")?, "scaleX", N(1.0))?;
    if (((get_num(c, &me, "t_attack")? > 0.0) || (get_num(c, &me, "kolAmmo")? <= 0.0))
        || (get_bool(c, &c.get(me.clone(), "owner")?, "player")?
            && (c.num(c.call(
                c.cast(c.get(me.clone(), "owner")?, "UnitPlayer", false),
                "getInvAmmo",
                vec![c.get(me.clone(), "ammo")?],
            )?) <= 0.0)))
    {
        c.set(c.get(me.clone(), "vis")?, "alpha", N(0.0))?;
    } else {
        c.set(c.get(me.clone(), "vis")?, "alpha", N(1.0))?;
    }
    Ok(U)
}

// @as3 ported fe.weapon.Weapon.addVisual | Rust implementation with shared game objects.
pub(super) fn weapon_add_visual(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if get_bool(c, &me, "owner")? {
        c.set(
            me.clone(),
            "loc",
            c.get(c.get(me.clone(), "owner")?, "loc")?,
        )?;
    } else {
        c.set(
            me.clone(),
            "loc",
            c.get(c.get(c.class("World"), "w")?, "loc")?,
        )?;
    }
    c.call_super(me.clone(), "Weapon", "addVisual", vec![])?;
    if ((get_bool(c, &me, "owner")? && !c.equal(c.get(me.clone(), "tip")?, N(5.0)))
        && get_bool(c, &c.get(me.clone(), "owner")?, "cTransform")?)
    {
        c.set(
            c.get(c.get(me.clone(), "vis")?, "transform")?,
            "colorTransform",
            c.get(c.get(me.clone(), "owner")?, "cTransform")?,
        )?;
    }
    Ok(U)
}

// @as3 ported fe.weapon.Weapon.setNull | Rust implementation with shared game objects.
pub(super) fn weapon_set_null(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.set(
        me.clone(),
        "t_attack",
        c.set(me.clone(), "t_reload", N(0.0))?,
    )?;
    if get_bool(c, &me, "owner")? {
        c.set(
            me.clone(),
            "X",
            c.get(c.get(me.clone(), "owner")?, "weaponX")?,
        )?;
        c.set(
            me.clone(),
            "Y",
            c.get(c.get(me.clone(), "owner")?, "weaponY")?,
        )?;
        c.call(me.clone(), "animate", vec![])?;
    }
    Ok(U)
}
