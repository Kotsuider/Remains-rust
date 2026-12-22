use super::*;

// @as3 ported fe.unit.UnitAlicorn.setLevel | Rust implementation with shared game objects.
pub(super) fn unit_alicorn_set_level(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(
        c.num(args.first().cloned().unwrap_or(N(0.0))),
    )));
    c.call_super(me.clone(), "UnitAlicorn", "setLevel", vec![arg_1.clone()])?;
    {
        let receiver = c.get(me.clone(), "currentWeapon")?;
        let field = "damage";
        let old = c.get(receiver.clone(), field)?;
        c.set(
            receiver,
            field,
            c.bin(
                "*",
                old,
                c.bin("+", N(1.0), N(get_num(c, &me, "level")? * 0.05)),
            ),
        )?;
    }
    {
        let receiver = me.clone();
        let field = "shitMaxHp";
        let old = c.get(receiver.clone(), field)?;
        c.set(
            receiver,
            field,
            c.bin(
                "*",
                old,
                c.bin("+", N(1.0), N(get_num(c, &me, "level")? * 0.1)),
            ),
        )?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitAlicorn.throwTele | Rust implementation with shared game objects.
pub(super) fn unit_alicorn_throw_tele(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_1 = Null;
    let mut value_2 = N(f64::NAN);
    let mut _value_3 = U;
    if get_bool(c, &me, "teleObj")? {
        value_2 = N(c.num(c.get(me.clone(), "throwForce")?));
        if (get_num(c, &c.get(me.clone(), "teleObj")?, "massa")? > 1.0) {
            value_2 = N(get_num(c, &me, "throwForce")?
                / (get_num(c, &c.get(me.clone(), "teleObj")?, "massa")?).sqrt());
        }
        if c.truth(c.cast(c.get(me.clone(), "teleObj")?, "Unit", true)) {
            value_1 = c.object(&[
                ("x", N(100.0 * get_num(c, &me, "storona")?)),
                ("y", N(-c.num(N(30.0)))),
            ]);
        } else {
            value_1 = c.object(&[
                (
                    "x",
                    N(get_num(c, &me, "celX")? - get_num(c, &c.get(me.clone(), "teleObj")?, "X")?),
                ),
                (
                    "y",
                    N((get_num(c, &me, "celY")?
                        - (get_num(c, &c.get(me.clone(), "teleObj")?, "Y")?
                            - (get_num(c, &c.get(me.clone(), "teleObj")?, "scY")? / 2.0)))
                        - ((get_num(c, &me, "celX")?
                            - get_num(c, &c.get(me.clone(), "teleObj")?, "X")?)
                        .abs()
                            / 4.0)),
                ),
            ]);
        }
        if c.truth(c.cast(c.get(me.clone(), "teleObj")?, "UnitPlayer", true)) {
            c.set(
                c.cast(c.get(me.clone(), "teleObj")?, "UnitPlayer", false),
                "damWall",
                N(get_num(c, &me, "dam")? / 2.0),
            )?;
            c.set(
                c.cast(c.get(me.clone(), "teleObj")?, "UnitPlayer", false),
                "t_throw",
                N(30.0),
            )?;
        }
        if c.truth(c.cast(c.get(me.clone(), "teleObj")?, "Box", true)) {
            c.set(
                c.cast(c.get(me.clone(), "teleObj")?, "Box", false),
                "isThrow",
                B(true),
            )?;
        }
        c.call(me.clone(), "norma", vec![value_1.clone(), value_2.clone()])?;
        _value_3 = N(0.0);
        {
            let receiver = c.get(me.clone(), "teleObj")?;
            let field = "dx";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin("+", old, c.get(value_1.clone(), "x")?),
            )?;
        }
        {
            let receiver = c.get(me.clone(), "teleObj")?;
            let field = "dy";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin("+", old, c.get(value_1.clone(), "y")?),
            )?;
        }
        c.call(me.clone(), "dropTeleObj", vec![])?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitAnt.animate | Rust implementation with shared game objects.
pub(super) fn unit_ant_animate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let _value_1 = N(f64::from(to_i32(c.num(N(0.0)))));
    if (get_bool(c, &me, "trup")?
        && (c.equal(c.get(me.clone(), "sost")?, N(2.0))
            || c.equal(c.get(me.clone(), "sost")?, N(3.0))))
    {
        if (get_bool(c, &me, "stay")? && !c.equal(c.get(me.clone(), "animState")?, s("death"))) {
            c.set(me.clone(), "animState", s("die"))?;
        } else {
            c.set(me.clone(), "animState", s("death"))?;
        }
    } else {
        if (get_num(c, &me, "t_punch")? > 0.0) {
            c.set(me.clone(), "animState", s("attack"))?;
            if c.equal(c.get(me.clone(), "t_punch")?, N(15.0)) {
                c.call(
                    c.get(
                        c.get(me.clone(), "anims")?,
                        &c.text(c.get(me.clone(), "animState")?),
                    )?,
                    "restart",
                    vec![],
                )?;
            }
        } else {
            if get_bool(c, &me, "stay")? {
                if c.equal(c.get(me.clone(), "dx")?, N(0.0)) {
                    c.set(me.clone(), "animState", s("stay"))?;
                } else {
                    if ((get_num(c, &me, "dx")? > 5.0)
                        || c.truth(c.bin("<", c.get(me.clone(), "dx")?, N(-c.num(N(5.0))))))
                    {
                        c.set(me.clone(), "animState", s("run"))?;
                    } else {
                        c.set(me.clone(), "animState", s("walk"))?;
                    }
                }
            } else {
                if get_bool(c, &me, "isLaz")? {
                    if ((get_num(c, &me, "dy")? > 1.0)
                        || c.truth(c.bin("<", c.get(me.clone(), "dy")?, N(-c.num(N(1.0))))))
                    {
                        c.set(me.clone(), "animState", s("walk"))?;
                    } else {
                        c.set(me.clone(), "animState", s("stay"))?;
                    }
                } else {
                    if (get_bool(c, &me, "aiPlav")? || get_bool(c, &me, "levit")?) {
                        c.set(me.clone(), "animState", s("plav"))?;
                    } else {
                        c.set(me.clone(), "animState", s("jump"))?;
                    }
                }
            }
        }
    }
    if !c.equal(
        c.get(me.clone(), "animState")?,
        c.get(me.clone(), "animState2")?,
    ) {
        c.call(
            c.get(
                c.get(me.clone(), "anims")?,
                &c.text(c.get(me.clone(), "animState")?),
            )?,
            "restart",
            vec![],
        )?;
        c.set(me.clone(), "animState2", c.get(me.clone(), "animState")?)?;
    }
    if !(get_bool(
        c,
        &c.get(
            c.get(me.clone(), "anims")?,
            &c.text(c.get(me.clone(), "animState")?),
        )?,
        "st",
    )?) {
        c.call(
            me.clone(),
            "blit",
            vec![
                c.get(
                    c.get(
                        c.get(me.clone(), "anims")?,
                        &c.text(c.get(me.clone(), "animState")?),
                    )?,
                    "id",
                )?,
                N((get_num(
                    c,
                    &c.get(
                        c.get(me.clone(), "anims")?,
                        &c.text(c.get(me.clone(), "animState")?),
                    )?,
                    "f",
                )?)
                .floor()),
            ],
        )?;
    }
    c.call(
        c.get(
            c.get(me.clone(), "anims")?,
            &c.text(c.get(me.clone(), "animState")?),
        )?,
        "step",
        vec![],
    )?;
    Ok(U)
}

// @as3 ported fe.unit.UnitAnt.checkStairs | Rust implementation with shared game objects.
pub(super) fn unit_ant_check_stairs(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(
        c.num(args.first().cloned().unwrap_or(N(-c.num(N(1.0))))),
    )));
    let arg_2 = N(f64::from(to_i32(
        c.num(args.get(1).cloned().unwrap_or(N(0.0))),
    )));
    let mut value_3 = U;
    let mut value_4 = U;
    match (|| -> Result<()> {
        value_3 = N((c.num(c.bin("+", c.get(me.clone(), "X")?, arg_2.clone()))
            / get_num(c, &c.class("Tile"), "tileX")?)
        .floor());
        value_4 = N((c.num(c.bin("+", c.get(me.clone(), "Y")?, arg_1.clone()))
            / get_num(c, &c.class("Tile"), "tileY")?)
        .floor());
        if c.truth(c.bin(
            ">=",
            value_4.clone(),
            c.get(c.get(me.clone(), "loc")?, "spaceY")?,
        )) {
            value_4 = N(get_num(c, &c.get(me.clone(), "loc")?, "spaceY")? - 1.0);
        }
        if (get_num(
            c,
            &c.get(
                c.get(
                    c.get(c.get(me.clone(), "loc")?, "space")?,
                    &c.text(value_3.clone()),
                )?,
                &c.text(value_4.clone()),
            )?,
            "phis",
        )? >= 1.0)
        {
            c.set(me.clone(), "isLaz", N(0.0))?;
            return Err(Flow::Return(c.coerce(B(false), "Boolean")));
        }
        if get_bool(
            c,
            &c.cast(
                c.get(
                    c.get(
                        c.get(c.get(me.clone(), "loc")?, "space")?,
                        &c.text(value_3.clone()),
                    )?,
                    &c.text(value_4.clone()),
                )?,
                "Tile",
                false,
            ),
            "stair",
        )? {
            c.set(
                me.clone(),
                "isLaz",
                c.get(
                    c.cast(
                        c.get(
                            c.get(
                                c.get(c.get(me.clone(), "loc")?, "space")?,
                                &c.text(value_3.clone()),
                            )?,
                            &c.text(value_4.clone()),
                        )?,
                        "Tile",
                        false,
                    ),
                    "stair",
                )?,
            )?;
        } else {
            if get_bool(
                c,
                &c.call(
                    c.get(me.clone(), "loc")?,
                    "getTile",
                    vec![
                        c.bin("+", value_3.clone(), c.get(me.clone(), "storona")?),
                        value_4.clone(),
                    ],
                )?,
                "phis",
            )? {
                c.set(me.clone(), "isLaz", c.get(me.clone(), "storona")?)?;
            } else {
                c.set(me.clone(), "isLaz", N(0.0))?;
            }
        }
        if !c.equal(c.get(me.clone(), "isLaz")?, N(0.0)) {
            c.set(me.clone(), "storona", c.get(me.clone(), "isLaz")?)?;
            if c.equal(c.get(me.clone(), "isLaz")?, N(-c.num(N(1.0)))) {
                c.set(
                    me.clone(),
                    "X",
                    c.bin(
                        "+",
                        c.get(
                            c.cast(
                                c.get(
                                    c.get(
                                        c.get(c.get(me.clone(), "loc")?, "space")?,
                                        &c.text(value_3.clone()),
                                    )?,
                                    &c.text(value_4.clone()),
                                )?,
                                "Tile",
                                false,
                            ),
                            "phX1",
                        )?,
                        N(get_num(c, &me, "scX")? / 2.0),
                    ),
                )?;
            } else {
                c.set(
                    me.clone(),
                    "X",
                    N(get_num(
                        c,
                        &c.cast(
                            c.get(
                                c.get(
                                    c.get(c.get(me.clone(), "loc")?, "space")?,
                                    &c.text(value_3.clone()),
                                )?,
                                &c.text(value_4.clone()),
                            )?,
                            "Tile",
                            false,
                        ),
                        "phX2",
                    )? - (get_num(c, &me, "scX")? / 2.0)),
                )?;
            }
            c.set(
                me.clone(),
                "X1",
                N(get_num(c, &me, "X")? - (get_num(c, &me, "scX")? / 2.0)),
            )?;
            c.set(
                me.clone(),
                "X2",
                c.bin(
                    "+",
                    c.get(me.clone(), "X")?,
                    N(get_num(c, &me, "scX")? / 2.0),
                ),
            )?;
            c.set(me.clone(), "stay", B(false))?;
            return Err(Flow::Return(c.coerce(B(true), "Boolean")));
        }
        Ok(())
    })() {
        Ok(()) => {}
        Err(Flow::Error(_)) => {}
        Err(other) => return Err(other),
    }
    c.set(me.clone(), "isLaz", N(0.0))?;
    Ok(B(false))
}

// @as3 ported fe.unit.UnitBloat.otbros | Rust implementation with shared game objects.
pub(super) fn unit_bloat_otbros(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    if ((c.truth(arg_1.clone()) && !c.equal(c.get(arg_1.clone(), "knockx")?, N(0.0)))
        || !c.equal(c.get(arg_1.clone(), "knocky")?, N(0.0)))
    {
        c.set(me.clone(), "isGryz", B(false))?;
    }
    c.call_super(me.clone(), "UnitBloat", "otbros", vec![arg_1.clone()])?;
    Ok(U)
}

// @as3 ported fe.unit.UnitBloat.incStat | Rust implementation with shared game objects.
pub(super) fn unit_bloat_inc_stat(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(
        c.num(args.first().cloned().unwrap_or(N(0.0))),
    )));
    if ((get_num(c, &me, "tr")? >= 7.0) && (get_num(c, &me, "tr")? < 10.0)) {
        return Ok(U);
    }
    c.call_super(me.clone(), "UnitBloat", "incStat", vec![arg_1.clone()])?;
    Ok(U)
}

// @as3 ported fe.unit.UnitEncl.setLevel | Rust implementation with shared game objects.
pub(super) fn unit_encl_set_level(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(
        c.num(args.first().cloned().unwrap_or(N(0.0))),
    )));
    c.call_super(me.clone(), "UnitEncl", "setLevel", vec![arg_1.clone()])?;
    if get_bool(c, &me, "currentWeapon")? {
        {
            let receiver = c.get(me.clone(), "currentWeapon")?;
            let field = "damage";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("*", old, N(1.25)))?;
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitGutsy.setLevel | Rust implementation with shared game objects.
pub(super) fn unit_gutsy_set_level(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(
        c.num(args.first().cloned().unwrap_or(N(0.0))),
    )));
    c.call_super(me.clone(), "UnitGutsy", "setLevel", vec![arg_1.clone()])?;
    if (get_bool(c, &me, "dopWeapon")?
        && c.equal(c.get(c.get(me.clone(), "dopWeapon")?, "tip")?, N(0.0)))
    {
        {
            let receiver = c.get(me.clone(), "dopWeapon")?;
            let field = "damage";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin(
                    "*",
                    old,
                    c.bin("+", N(1.0), N(get_num(c, &me, "level")? * 0.12)),
                ),
            )?;
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitGutsy.animate | Rust implementation with shared game objects.
pub(super) fn unit_gutsy_animate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let _value_1 = N(f64::from(to_i32(c.num(N(0.0)))));
    if c.equal(c.get(me.clone(), "sost")?, N(3.0)) {
        if get_bool(c, &me, "stay")? {
            c.set(me.clone(), "animState", s("die"))?;
        } else {
            c.set(me.clone(), "animState", s("death"))?;
        }
    } else {
        c.set(me.clone(), "animState", s("stay"))?;
    }
    if !c.equal(
        c.get(me.clone(), "animState")?,
        c.get(me.clone(), "animState2")?,
    ) {
        c.call(
            c.get(
                c.get(me.clone(), "anims")?,
                &c.text(c.get(me.clone(), "animState")?),
            )?,
            "restart",
            vec![],
        )?;
        c.set(me.clone(), "animState2", c.get(me.clone(), "animState")?)?;
    }
    if !(get_bool(
        c,
        &c.get(
            c.get(me.clone(), "anims")?,
            &c.text(c.get(me.clone(), "animState")?),
        )?,
        "st",
    )?) {
        c.call(
            me.clone(),
            "blit",
            vec![
                c.get(
                    c.get(
                        c.get(me.clone(), "anims")?,
                        &c.text(c.get(me.clone(), "animState")?),
                    )?,
                    "id",
                )?,
                N((get_num(
                    c,
                    &c.get(
                        c.get(me.clone(), "anims")?,
                        &c.text(c.get(me.clone(), "animState")?),
                    )?,
                    "f",
                )?)
                .floor()),
            ],
        )?;
    }
    c.call(
        c.get(
            c.get(me.clone(), "anims")?,
            &c.text(c.get(me.clone(), "animState")?),
        )?,
        "step",
        vec![],
    )?;
    Ok(U)
}

// @as3 ported fe.unit.UnitHellhound.checkJump | Rust implementation with shared game objects.
pub(super) fn unit_hellhound_check_jump(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if !c.equal(
        c.get(
            c.call(
                c.get(me.clone(), "loc")?,
                "getAbsTile",
                vec![c.get(me.clone(), "X")?, N(get_num(c, &me, "Y")? - 85.0)],
            )?,
            "phis",
        )?,
        N(0.0),
    ) {
        return Ok(B(false));
    }
    if !c.equal(
        c.get(
            c.call(
                c.get(me.clone(), "loc")?,
                "getAbsTile",
                vec![c.get(me.clone(), "X")?, N(get_num(c, &me, "Y")? - 125.0)],
            )?,
            "phis",
        )?,
        N(0.0),
    ) {
        return Ok(B(false));
    }
    if !c.equal(
        c.get(
            c.call(
                c.get(me.clone(), "loc")?,
                "getAbsTile",
                vec![
                    c.bin(
                        "+",
                        c.get(me.clone(), "X")?,
                        N(40.0 * get_num(c, &me, "storona")?),
                    ),
                    N(get_num(c, &me, "Y")? - 85.0),
                ],
            )?,
            "phis",
        )?,
        N(0.0),
    ) {
        return Ok(B(false));
    }
    if !c.equal(
        c.get(
            c.call(
                c.get(me.clone(), "loc")?,
                "getAbsTile",
                vec![
                    c.bin(
                        "+",
                        c.get(me.clone(), "X")?,
                        N(40.0 * get_num(c, &me, "storona")?),
                    ),
                    N(get_num(c, &me, "Y")? - 125.0),
                ],
            )?,
            "phis",
        )?,
        N(0.0),
    ) {
        return Ok(B(false));
    }
    Ok(B(true))
}

// @as3 ported fe.unit.UnitHellhound.checkStairs | Rust implementation with shared game objects.
pub(super) fn unit_hellhound_check_stairs(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(
        c.num(args.first().cloned().unwrap_or(N(-c.num(N(1.0))))),
    )));
    let arg_2 = N(f64::from(to_i32(
        c.num(args.get(1).cloned().unwrap_or(N(0.0))),
    )));
    let mut value_3 = U;
    let mut value_4 = U;
    match (|| -> Result<()> {
        value_3 = N((c.num(c.bin("+", c.get(me.clone(), "X")?, arg_2.clone()))
            / get_num(c, &c.class("Tile"), "tileX")?)
        .floor());
        value_4 = N((c.num(c.bin("+", c.get(me.clone(), "Y")?, arg_1.clone()))
            / get_num(c, &c.class("Tile"), "tileY")?)
        .floor());
        if c.truth(c.bin(
            ">=",
            value_4.clone(),
            c.get(c.get(me.clone(), "loc")?, "spaceY")?,
        )) {
            value_4 = N(get_num(c, &c.get(me.clone(), "loc")?, "spaceY")? - 1.0);
        }
        if (get_num(
            c,
            &c.get(
                c.get(
                    c.get(c.get(me.clone(), "loc")?, "space")?,
                    &c.text(value_3.clone()),
                )?,
                &c.text(value_4.clone()),
            )?,
            "phis",
        )? >= 1.0)
        {
            c.set(me.clone(), "isLaz", N(0.0))?;
            return Err(Flow::Return(c.coerce(B(false), "Boolean")));
        }
        if get_bool(
            c,
            &c.cast(
                c.get(
                    c.get(
                        c.get(c.get(me.clone(), "loc")?, "space")?,
                        &c.text(value_3.clone()),
                    )?,
                    &c.text(value_4.clone()),
                )?,
                "Tile",
                false,
            ),
            "stair",
        )? {
            c.set(
                me.clone(),
                "isLaz",
                c.get(
                    c.cast(
                        c.get(
                            c.get(
                                c.get(c.get(me.clone(), "loc")?, "space")?,
                                &c.text(value_3.clone()),
                            )?,
                            &c.text(value_4.clone()),
                        )?,
                        "Tile",
                        false,
                    ),
                    "stair",
                )?,
            )?;
        } else {
            if get_bool(
                c,
                &c.call(
                    c.get(me.clone(), "loc")?,
                    "getTile",
                    vec![
                        c.bin("+", value_3.clone(), c.get(me.clone(), "storona")?),
                        value_4.clone(),
                    ],
                )?,
                "phis",
            )? {
                c.set(me.clone(), "isLaz", c.get(me.clone(), "storona")?)?;
            } else {
                c.set(me.clone(), "isLaz", N(0.0))?;
            }
        }
        if !c.equal(c.get(me.clone(), "isLaz")?, N(0.0)) {
            c.set(me.clone(), "storona", c.get(me.clone(), "isLaz")?)?;
            if c.equal(c.get(me.clone(), "isLaz")?, N(-c.num(N(1.0)))) {
                c.set(
                    me.clone(),
                    "X",
                    c.bin(
                        "+",
                        c.get(
                            c.cast(
                                c.get(
                                    c.get(
                                        c.get(c.get(me.clone(), "loc")?, "space")?,
                                        &c.text(value_3.clone()),
                                    )?,
                                    &c.text(value_4.clone()),
                                )?,
                                "Tile",
                                false,
                            ),
                            "phX1",
                        )?,
                        N(get_num(c, &me, "scX")? / 2.0),
                    ),
                )?;
            } else {
                c.set(
                    me.clone(),
                    "X",
                    N(get_num(
                        c,
                        &c.cast(
                            c.get(
                                c.get(
                                    c.get(c.get(me.clone(), "loc")?, "space")?,
                                    &c.text(value_3.clone()),
                                )?,
                                &c.text(value_4.clone()),
                            )?,
                            "Tile",
                            false,
                        ),
                        "phX2",
                    )? - (get_num(c, &me, "scX")? / 2.0)),
                )?;
            }
            c.set(
                me.clone(),
                "X1",
                N(get_num(c, &me, "X")? - (get_num(c, &me, "scX")? / 2.0)),
            )?;
            c.set(
                me.clone(),
                "X2",
                c.bin(
                    "+",
                    c.get(me.clone(), "X")?,
                    N(get_num(c, &me, "scX")? / 2.0),
                ),
            )?;
            c.set(me.clone(), "stay", B(false))?;
            return Err(Flow::Return(c.coerce(B(true), "Boolean")));
        }
        Ok(())
    })() {
        Ok(()) => {}
        Err(Flow::Error(_)) => {}
        Err(other) => return Err(other),
    }
    c.set(me.clone(), "isLaz", N(0.0))?;
    Ok(B(false))
}

// @as3 ported fe.unit.UnitMerc.animate | Rust implementation with shared game objects.
pub(super) fn unit_merc_animate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let _value_1 = N(f64::from(to_i32(c.num(N(0.0)))));
    let mut value_2 = B(false);
    if (c.equal(c.get(me.clone(), "sost")?, N(2.0)) || c.equal(c.get(me.clone(), "sost")?, N(3.0)))
    {
        if get_bool(c, &me, "arm")? {
            c.set(c.get(me.clone(), "arm")?, "visible", B(false))?;
        }
        if get_bool(c, &me, "stay")? {
            if !c.equal(c.get(me.clone(), "animState")?, s("fall")) {
                if c.equal(c.get(me.clone(), "animState")?, s("death")) {
                    c.set(me.clone(), "animState", s("fall"))?;
                } else {
                    c.set(me.clone(), "animState", s("die"))?;
                }
            }
        } else {
            c.set(me.clone(), "animState", s("death"))?;
        }
    } else {
        if get_bool(c, &me, "stay")? {
            if c.equal(c.get(me.clone(), "dx")?, N(0.0)) {
                c.set(me.clone(), "animState", s("stay"))?;
            } else {
                c.set(me.clone(), "animState", s("walk"))?;
                if ((get_num(c, &me, "aiNapr")? * get_num(c, &me, "storona")?) < 0.0) {
                    value_2 = B(true);
                }
            }
        } else {
            if ((get_bool(c, &me, "isFly")? || get_bool(c, &me, "aiPlav")?)
                || get_bool(c, &me, "levit")?)
            {
                c.set(me.clone(), "animState", s("fly"))?;
            } else {
                c.set(me.clone(), "animState", s("jump"))?;
                c.call(
                    c.get(
                        c.get(me.clone(), "anims")?,
                        &c.text(c.get(me.clone(), "animState")?),
                    )?,
                    "setStab",
                    vec![N(c.num(c.bin(
                        "+",
                        N(get_num(c, &me, "dy")? * 0.6),
                        N(8.0),
                    )) / 16.0)],
                )?;
            }
        }
    }
    if !c.equal(
        c.get(me.clone(), "animState")?,
        c.get(me.clone(), "animState2")?,
    ) {
        c.call(
            c.get(
                c.get(me.clone(), "anims")?,
                &c.text(c.get(me.clone(), "animState")?),
            )?,
            "restart",
            vec![],
        )?;
        c.set(me.clone(), "animState2", c.get(me.clone(), "animState")?)?;
    }
    if !(get_bool(
        c,
        &c.get(
            c.get(me.clone(), "anims")?,
            &c.text(c.get(me.clone(), "animState")?),
        )?,
        "st",
    )?) {
        if c.truth(value_2.clone()) {
            c.call(
                me.clone(),
                "blit",
                vec![
                    c.get(
                        c.get(
                            c.get(me.clone(), "anims")?,
                            &c.text(c.get(me.clone(), "animState")?),
                        )?,
                        "id",
                    )?,
                    N((get_num(
                        c,
                        &c.get(
                            c.get(me.clone(), "anims")?,
                            &c.text(c.get(me.clone(), "animState")?),
                        )?,
                        "maxf",
                    )? - get_num(
                        c,
                        &c.get(
                            c.get(me.clone(), "anims")?,
                            &c.text(c.get(me.clone(), "animState")?),
                        )?,
                        "f",
                    )?) - 1.0),
                ],
            )?;
        } else {
            c.call(
                me.clone(),
                "blit",
                vec![
                    c.get(
                        c.get(
                            c.get(me.clone(), "anims")?,
                            &c.text(c.get(me.clone(), "animState")?),
                        )?,
                        "id",
                    )?,
                    c.get(
                        c.get(
                            c.get(me.clone(), "anims")?,
                            &c.text(c.get(me.clone(), "animState")?),
                        )?,
                        "f",
                    )?,
                ],
            )?;
        }
    }
    c.call(
        c.get(
            c.get(me.clone(), "anims")?,
            &c.text(c.get(me.clone(), "animState")?),
        )?,
        "step",
        vec![],
    )?;
    let value_3 = c.get(
        c.get(
            c.get(me.clone(), "wPos")?,
            &c.text(c.get(
                c.get(
                    c.get(me.clone(), "anims")?,
                    &c.text(c.get(me.clone(), "animState")?),
                )?,
                "id",
            )?),
        )?,
        &c.text(N((get_num(
            c,
            &c.get(
                c.get(me.clone(), "anims")?,
                &c.text(c.get(me.clone(), "animState")?),
            )?,
            "f",
        )?)
        .floor())),
    )?;
    c.set(
        c.get(me.clone(), "arm")?,
        "x",
        c.bin(
            "+",
            c.get(me.clone(), "X")?,
            N(c.num(c.bin(
                "+",
                c.get(value_3.clone(), "x")?,
                c.get(c.get(me.clone(), "visBmp")?, "x")?,
            )) * get_num(c, &me, "storona")?),
        ),
    )?;
    c.set(
        c.get(me.clone(), "arm")?,
        "y",
        c.bin(
            "+",
            c.bin("+", c.get(me.clone(), "Y")?, c.get(value_3.clone(), "y")?),
            c.get(c.get(me.clone(), "visBmp")?, "y")?,
        ),
    )?;
    Ok(U)
}

// @as3 ported fe.unit.UnitMonstrik.animate | Rust implementation with shared game objects.
pub(super) fn unit_monstrik_animate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let _value_1 = N(f64::from(to_i32(c.num(N(0.0)))));
    if (get_bool(c, &me, "trup")?
        && (c.equal(c.get(me.clone(), "sost")?, N(2.0))
            || c.equal(c.get(me.clone(), "sost")?, N(3.0))))
    {
        if (get_bool(c, &me, "stay")? && !c.equal(c.get(me.clone(), "animState")?, s("death"))) {
            c.set(me.clone(), "animState", s("die"))?;
        } else {
            c.set(me.clone(), "animState", s("death"))?;
        }
    } else {
        if (get_num(c, &me, "t_punch")? > 0.0) {
            c.set(me.clone(), "animState", s("attack"))?;
            if c.equal(c.get(me.clone(), "t_punch")?, N(15.0)) {
                c.call(
                    c.get(
                        c.get(me.clone(), "anims")?,
                        &c.text(c.get(me.clone(), "animState")?),
                    )?,
                    "restart",
                    vec![],
                )?;
            }
        } else {
            if get_bool(c, &me, "stay")? {
                if c.equal(c.get(me.clone(), "dx")?, N(0.0)) {
                    c.set(me.clone(), "animState", s("stay"))?;
                } else {
                    if ((get_num(c, &me, "dx")? > 5.0)
                        || c.truth(c.bin("<", c.get(me.clone(), "dx")?, N(-c.num(N(5.0))))))
                    {
                        c.set(me.clone(), "animState", s("run"))?;
                    } else {
                        c.set(me.clone(), "animState", s("walk"))?;
                    }
                }
            } else {
                if (get_bool(c, &me, "aiPlav")? || get_bool(c, &me, "levit")?) {
                    c.set(me.clone(), "animState", s("plav"))?;
                } else {
                    c.set(me.clone(), "animState", s("jump"))?;
                }
            }
        }
    }
    if !c.equal(
        c.get(me.clone(), "animState")?,
        c.get(me.clone(), "animState2")?,
    ) {
        c.call(
            c.get(
                c.get(me.clone(), "anims")?,
                &c.text(c.get(me.clone(), "animState")?),
            )?,
            "restart",
            vec![],
        )?;
        c.set(me.clone(), "animState2", c.get(me.clone(), "animState")?)?;
    }
    if !(get_bool(
        c,
        &c.get(
            c.get(me.clone(), "anims")?,
            &c.text(c.get(me.clone(), "animState")?),
        )?,
        "st",
    )?) {
        c.call(
            me.clone(),
            "blit",
            vec![
                c.get(
                    c.get(
                        c.get(me.clone(), "anims")?,
                        &c.text(c.get(me.clone(), "animState")?),
                    )?,
                    "id",
                )?,
                N((get_num(
                    c,
                    &c.get(
                        c.get(me.clone(), "anims")?,
                        &c.text(c.get(me.clone(), "animState")?),
                    )?,
                    "f",
                )?)
                .floor()),
            ],
        )?;
    }
    c.call(
        c.get(
            c.get(me.clone(), "anims")?,
            &c.text(c.get(me.clone(), "animState")?),
        )?,
        "step",
        vec![],
    )?;
    Ok(U)
}

// @as3 ported fe.unit.UnitNecros.animate | Rust implementation with shared game objects.
pub(super) fn unit_necros_animate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.set(c.get(me.clone(), "vis")?, "scaleX", N(1.0))?;
    c.call(
        me.clone(),
        "blit",
        vec![
            c.get(
                c.get(
                    c.get(me.clone(), "anims")?,
                    &c.text(c.get(me.clone(), "animState")?),
                )?,
                "id",
            )?,
            N((get_num(
                c,
                &c.get(
                    c.get(me.clone(), "anims")?,
                    &c.text(c.get(me.clone(), "animState")?),
                )?,
                "f",
            )?)
            .floor()),
        ],
    )?;
    c.call(
        c.get(c.get(me.clone(), "anims")?, &c.text(s("stay")))?,
        "step",
        vec![],
    )?;
    Ok(U)
}

// @as3 ported fe.unit.UnitRaider.checkJump | Rust implementation with shared game objects.
pub(super) fn unit_raider_check_jump(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if !c.equal(
        c.get(
            c.call(
                c.get(me.clone(), "loc")?,
                "getAbsTile",
                vec![c.get(me.clone(), "X")?, N(get_num(c, &me, "Y")? - 85.0)],
            )?,
            "phis",
        )?,
        N(0.0),
    ) {
        return Ok(B(false));
    }
    if !c.equal(
        c.get(
            c.call(
                c.get(me.clone(), "loc")?,
                "getAbsTile",
                vec![c.get(me.clone(), "X")?, N(get_num(c, &me, "Y")? - 125.0)],
            )?,
            "phis",
        )?,
        N(0.0),
    ) {
        return Ok(B(false));
    }
    if !c.equal(
        c.get(
            c.call(
                c.get(me.clone(), "loc")?,
                "getAbsTile",
                vec![
                    c.bin(
                        "+",
                        c.get(me.clone(), "X")?,
                        N(40.0 * get_num(c, &me, "storona")?),
                    ),
                    N(get_num(c, &me, "Y")? - 85.0),
                ],
            )?,
            "phis",
        )?,
        N(0.0),
    ) {
        return Ok(B(false));
    }
    if !c.equal(
        c.get(
            c.call(
                c.get(me.clone(), "loc")?,
                "getAbsTile",
                vec![
                    c.bin(
                        "+",
                        c.get(me.clone(), "X")?,
                        N(40.0 * get_num(c, &me, "storona")?),
                    ),
                    N(get_num(c, &me, "Y")? - 125.0),
                ],
            )?,
            "phis",
        )?,
        N(0.0),
    ) {
        return Ok(B(false));
    }
    Ok(B(true))
}

// @as3 ported fe.unit.UnitSentinel.setLevel | Rust implementation with shared game objects.
pub(super) fn unit_sentinel_set_level(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(
        c.num(args.first().cloned().unwrap_or(N(0.0))),
    )));
    c.call_super(me.clone(), "UnitSentinel", "setLevel", vec![arg_1.clone()])?;
    if (get_bool(c, &me, "dopWeapon")?
        && c.equal(c.get(c.get(me.clone(), "dopWeapon")?, "tip")?, N(0.0)))
    {
        {
            let receiver = c.get(me.clone(), "dopWeapon")?;
            let field = "damage";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin(
                    "*",
                    old,
                    c.bin("+", N(1.0), N(get_num(c, &me, "level")? * 0.1)),
                ),
            )?;
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitSlime.setCel | Rust implementation with shared game objects.
pub(super) fn unit_slime_set_cel(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = args.first().cloned().unwrap_or(Null);
    let arg_2 = N(c.num(args.get(1).cloned().unwrap_or(N(-c.num(N(10000.0))))));
    let arg_3 = N(c.num(args.get(2).cloned().unwrap_or(N(-c.num(N(10000.0))))));
    if (c.truth(arg_1.clone()) && c.truth(c.call(me.clone(), "isMeet", vec![arg_1.clone()])?)) {
        c.set(me.clone(), "celX", c.get(arg_1.clone(), "X")?)?;
        c.set(
            me.clone(),
            "celY",
            N(get_num(c, &arg_1, "Y")? - (get_num(c, &arg_1, "scY")? / 2.0)),
        )?;
    } else {
        if (c.truth(c.bin(">", arg_2.clone(), N(-c.num(N(10000.0)))))
            && c.truth(c.bin(">", arg_3.clone(), N(-c.num(N(10000.0))))))
        {
            c.set(me.clone(), "celX", arg_2.clone())?;
            c.set(me.clone(), "celY", arg_3.clone())?;
        } else {
            c.set(me.clone(), "celX", c.get(me.clone(), "X")?)?;
            c.set(
                me.clone(),
                "celY",
                N(get_num(c, &me, "Y")? - (get_num(c, &me, "scY")? / 2.0)),
            )?;
        }
    }
    c.set(
        me.clone(),
        "celDX",
        N(get_num(c, &me, "celX")? - get_num(c, &me, "X")?),
    )?;
    c.set(
        me.clone(),
        "celDY",
        c.bin(
            "+",
            N(get_num(c, &me, "celY")? - get_num(c, &me, "Y")?),
            c.get(me.clone(), "scY")?,
        ),
    )?;
    Ok(U)
}

// @as3 ported fe.unit.UnitThunderHead.animate | Rust implementation with shared game objects.
pub(super) fn unit_thunder_head_animate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if ((get_num(c, &me, "sost")? > 1.0) && (get_num(c, &me, "t_die")? < 150.0)) {
        {
            let receiver = me.clone();
            let field = "t_die";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("+", old, N(1.0)))?;
        }
        c.call(me.clone(), "vzdrzhne", vec![c.get(me.clone(), "t_die")?])?;
    }
    {
        let receiver = me.clone();
        let field = "t_moln";
        let old = c.get(receiver.clone(), field)?;
        c.set(receiver, field, c.bin("-", old, N(1.0)))?;
    }
    if (get_num(c, &me, "t_moln")? <= 0.0) {
        c.set(
            me.clone(),
            "t_moln",
            N((c.num(c.bin("+", N(c.random() * 20.0), N(10.0)))).floor()),
        )?;
        if (c.random() < 0.5) {
            c.set(c.get(me.clone(), "moln1")?, "alpha", N(1.0))?;
            c.set(
                c.get(me.clone(), "moln1")?,
                "x",
                N(
                    (c.num(c.bin("+", c.get(me.clone(), "moln1_x")?, N(c.random() * 300.0)))
                        - 150.0),
                ),
            )?;
            c.set(
                c.get(me.clone(), "moln1")?,
                "y",
                N(c.num(c.bin("+", c.get(me.clone(), "moln_y")?, N(c.random() * 30.0))) - 15.0),
            )?;
            c.set(
                c.get(me.clone(), "moln1")?,
                "rotation",
                N(c.random() * 360.0),
            )?;
            c.set(
                c.get(me.clone(), "moln1")?,
                "scaleX",
                c.set(
                    c.get(me.clone(), "moln1")?,
                    "scaleY",
                    c.bin("+", N(c.random() * 0.3), N(0.7)),
                )?,
            )?;
            c.call(
                c.get(me.clone(), "moln1")?,
                "gotoAndStop",
                vec![N((c.num(c.bin("+", N(c.random() * 3.0), N(1.0)))).floor())],
            )?;
        } else {
            c.set(c.get(me.clone(), "moln2")?, "alpha", N(1.0))?;
            c.set(
                c.get(me.clone(), "moln2")?,
                "x",
                N(
                    (c.num(c.bin("+", c.get(me.clone(), "moln2_x")?, N(c.random() * 300.0)))
                        - 150.0),
                ),
            )?;
            c.set(
                c.get(me.clone(), "moln2")?,
                "y",
                N(c.num(c.bin("+", c.get(me.clone(), "moln_y")?, N(c.random() * 30.0))) - 15.0),
            )?;
            c.set(
                c.get(me.clone(), "moln2")?,
                "rotation",
                N(c.random() * 360.0),
            )?;
            c.set(
                c.get(me.clone(), "moln2")?,
                "scaleX",
                c.set(
                    c.get(me.clone(), "moln2")?,
                    "scaleY",
                    c.bin("+", N(c.random() * 0.3), N(0.7)),
                )?,
            )?;
            c.call(
                c.get(me.clone(), "moln2")?,
                "gotoAndStop",
                vec![N((c.num(c.bin("+", N(c.random() * 3.0), N(1.0)))).floor())],
            )?;
        }
    }
    if (get_num(c, &c.get(me.clone(), "moln1")?, "alpha")? > 0.0) {
        {
            let receiver = c.get(me.clone(), "moln1")?;
            let field = "alpha";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin("-", old, N((c.random() * 0.2) - 0.03)),
            )?;
        }
    }
    if (get_num(c, &c.get(me.clone(), "moln2")?, "alpha")? > 0.0) {
        {
            let receiver = c.get(me.clone(), "moln2")?;
            let field = "alpha";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin("-", old, N((c.random() * 0.2) - 0.03)),
            )?;
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitThunderTurret.run | Rust implementation with shared game objects.
pub(super) fn unit_thunder_turret_run(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if get_bool(c, &me, "head")? {
        c.set(
            me.clone(),
            "X",
            c.bin(
                "+",
                c.get(c.get(me.clone(), "head")?, "X")?,
                c.get(me.clone(), "bindX")?,
            ),
        )?;
        c.set(
            me.clone(),
            "Y",
            c.bin(
                "+",
                c.get(c.get(me.clone(), "head")?, "Y")?,
                c.get(me.clone(), "bindY")?,
            ),
        )?;
    }
    c.set(
        me.clone(),
        "Y1",
        N(get_num(c, &me, "Y")? - get_num(c, &me, "scY")?),
    )?;
    c.set(me.clone(), "Y2", c.get(me.clone(), "Y")?)?;
    c.set(
        me.clone(),
        "X1",
        N(get_num(c, &me, "X")? - (get_num(c, &me, "scX")? / 2.0)),
    )?;
    c.set(
        me.clone(),
        "X2",
        c.bin(
            "+",
            c.get(me.clone(), "X")?,
            N(get_num(c, &me, "scX")? / 2.0),
        ),
    )?;
    c.call(me.clone(), "setVisPos", vec![])?;
    Ok(U)
}

// @as3 ported fe.unit.UnitTransmitter.locout | Rust implementation with shared game objects.
pub(super) fn unit_transmitter_locout(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call_super(me.clone(), "UnitTransmitter", "locout", vec![])?;
    c.set(me.clone(), "upKoef", N(0.0))?;
    Ok(U)
}

// @as3 ported fe.unit.UnitZebra.showThis | Rust implementation with shared game objects.
pub(super) fn unit_zebra_show_this(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_5 = U;
    let mut value_6 = U;
    let mut value_7 = Null;
    let value_1 =
        N(-c.num(N(get_num(c, &me, "X")?
            - get_num(
                c,
                &c.get(c.get(c.class("World"), "w")?, "gg")?,
                "eyeX",
            )?)));
    let value_2 = N(
        -c.num(N((get_num(c, &me, "Y")? - (get_num(c, &me, "scY")? * 0.6))
            - get_num(
                c,
                &c.get(c.get(c.class("World"), "w")?, "gg")?,
                "eyeY",
            )?)),
    );
    if c.truth(c.bin(
        ">",
        c.bin(
            "+",
            N(c.num(value_1.clone()) * c.num(value_1.clone())),
            N(c.num(value_2.clone()) * c.num(value_2.clone())),
        ),
        N(1000.0 * 1000.0),
    )) {
        return Ok(B(false));
    }
    let value_3 = c.bin(
        "+",
        N((c.num(c.call(
            c.class("Math"),
            "max",
            vec![
                N((c.num(value_2.clone())).abs()),
                N((c.num(value_2.clone())).abs()),
            ],
        )?) / get_num(c, &c.class("World"), "maxdelta")?)
        .floor()),
        N(1.0),
    );
    let mut value_4 = N(1.0);
    while c.truth(c.bin("<", value_4.clone(), value_3.clone())) {
        c.tick()?;
        value_5 = c.bin(
            "+",
            c.get(me.clone(), "X")?,
            N((c.num(value_1.clone()) * c.num(value_4.clone())) / c.num(value_3.clone())),
        );
        value_6 = c.bin(
            "+",
            N(get_num(c, &me, "Y")? - (get_num(c, &me, "scY")? * 0.6)),
            N((c.num(value_2.clone()) * c.num(value_4.clone())) / c.num(value_3.clone())),
        );
        value_7 = c.call(
            c.get(c.get(c.class("World"), "w")?, "loc")?,
            "getTile",
            vec![
                N((c.num(value_5.clone()) / get_num(c, &c.class("Tile"), "tileX")?).floor()),
                N((c.num(value_6.clone()) / get_num(c, &c.class("Tile"), "tileY")?).floor()),
            ],
        )?;
        if ((((c.equal(c.get(value_7.clone(), "phis")?, N(1.0))
            && c.truth(c.bin(">=", value_5.clone(), c.get(value_7.clone(), "phX1")?)))
            && c.truth(c.bin("<=", value_5.clone(), c.get(value_7.clone(), "phX2")?)))
            && c.truth(c.bin(">=", value_6.clone(), c.get(value_7.clone(), "phY1")?)))
            && c.truth(c.bin("<=", value_6.clone(), c.get(value_7.clone(), "phY2")?)))
        {
            return Ok(B(false));
        }
        value_4 = c.bin("+", value_4.clone(), N(1.0));
    }
    Ok(B(true))
}

// @as3 ported fe.unit.UnitZombie.setLevel | Rust implementation with shared game objects.
pub(super) fn unit_zombie_set_level(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(
        c.num(args.first().cloned().unwrap_or(N(0.0))),
    )));
    c.call_super(me.clone(), "UnitZombie", "setLevel", vec![arg_1.clone()])?;
    {
        let receiver = me.clone();
        let field = "radMax";
        let old = c.get(receiver.clone(), field)?;
        c.set(
            receiver,
            field,
            c.bin(
                "*",
                old,
                c.bin("+", N(1.0), N(0.05 * get_num(c, &me, "level")?)),
            ),
        )?;
    }
    {
        let receiver = me.clone();
        let field = "radHeal";
        let old = c.get(receiver.clone(), field)?;
        c.set(
            receiver,
            field,
            c.bin(
                "*",
                old,
                c.bin("+", N(1.0), N(get_num(c, &me, "level")? * 0.16)),
            ),
        )?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitZombie.checkJump | Rust implementation with shared game objects.
pub(super) fn unit_zombie_check_jump(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if !c.equal(
        c.get(
            c.call(
                c.get(me.clone(), "loc")?,
                "getAbsTile",
                vec![c.get(me.clone(), "X")?, N(get_num(c, &me, "Y")? - 85.0)],
            )?,
            "phis",
        )?,
        N(0.0),
    ) {
        return Ok(B(false));
    }
    if !c.equal(
        c.get(
            c.call(
                c.get(me.clone(), "loc")?,
                "getAbsTile",
                vec![c.get(me.clone(), "X")?, N(get_num(c, &me, "Y")? - 125.0)],
            )?,
            "phis",
        )?,
        N(0.0),
    ) {
        return Ok(B(false));
    }
    if !c.equal(
        c.get(
            c.call(
                c.get(me.clone(), "loc")?,
                "getAbsTile",
                vec![
                    c.bin(
                        "+",
                        c.get(me.clone(), "X")?,
                        N(40.0 * get_num(c, &me, "storona")?),
                    ),
                    N(get_num(c, &me, "Y")? - 85.0),
                ],
            )?,
            "phis",
        )?,
        N(0.0),
    ) {
        return Ok(B(false));
    }
    if !c.equal(
        c.get(
            c.call(
                c.get(me.clone(), "loc")?,
                "getAbsTile",
                vec![
                    c.bin(
                        "+",
                        c.get(me.clone(), "X")?,
                        N(40.0 * get_num(c, &me, "storona")?),
                    ),
                    N(get_num(c, &me, "Y")? - 125.0),
                ],
            )?,
            "phis",
        )?,
        N(0.0),
    ) {
        return Ok(B(false));
    }
    Ok(B(true))
}

// @as3 ported fe.unit.UnitZombie.findSuper | Rust implementation with shared game objects.
pub(super) fn unit_zombie_find_super(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.set(me.clone(), "superX", N(-c.num(N(1.0))))?;
    let value_1 = N(f64::from(to_i32(c.num(N(
        (get_num(c, &me, "celX")? / get_num(c, &c.class("World"), "tileX")?).floor(),
    )))));
    let value_2 = N(f64::from(to_i32(
        c.num(N((c.num(c.bin("+", c.get(me.clone(), "celY")?, N(40.0)))
            / get_num(c, &c.class("World"), "tileY")?)
        .floor())),
    )));
    if c.equal(c.get(me.clone(), "superSilaTip")?, N(1.0)) {
        c.set(
            me.clone(),
            "superY",
            c.bin(
                "+",
                c.bin(
                    "+",
                    N(c.num(value_2.clone()) * get_num(c, &c.class("World"), "tileY")?),
                    c.get(c.class("World"), "tileY")?,
                ),
                c.get(me.clone(), "scY")?,
            ),
        )?;
    } else {
        if (c.equal(c.get(me.clone(), "superSilaTip")?, N(2.0))
            || c.equal(c.get(me.clone(), "superSilaTip")?, N(7.0)))
        {
            c.set(
                me.clone(),
                "superY",
                c.bin("+", c.get(me.clone(), "celY")?, N(70.0)),
            )?;
        }
    }
    if ((get_num(c, &me, "Y")? - get_num(c, &me, "celY")?) > 120.0) {
        if c.equal(
            c.get(
                c.call(
                    c.get(me.clone(), "loc")?,
                    "getTile",
                    vec![value_1.clone(), value_2.clone()],
                )?,
                "phis",
            )?,
            N(0.0),
        ) {
            if c.equal(
                c.get(
                    c.call(
                        c.get(me.clone(), "loc")?,
                        "getTile",
                        vec![N(c.num(value_1.clone()) - 1.0), value_2.clone()],
                    )?,
                    "phis",
                )?,
                N(0.0),
            ) {
                c.set(
                    me.clone(),
                    "superX",
                    N(c.num(value_1.clone()) * get_num(c, &c.class("World"), "tileX")?),
                )?;
            } else {
                if c.equal(
                    c.get(
                        c.call(
                            c.get(me.clone(), "loc")?,
                            "getTile",
                            vec![c.bin("+", value_1.clone(), N(1.0)), value_2.clone()],
                        )?,
                        "phis",
                    )?,
                    N(0.0),
                ) {
                    c.set(
                        me.clone(),
                        "superX",
                        N(c.num(c.bin("+", value_1.clone(), N(1.0)))
                            * get_num(c, &c.class("World"), "tileX")?),
                    )?;
                }
            }
        }
        if ((get_num(c, &me, "superX")? < 0.0)
            && c.equal(
                c.get(
                    c.call(
                        c.get(me.clone(), "loc")?,
                        "getTile",
                        vec![N(c.num(value_1.clone()) - 2.0), value_2.clone()],
                    )?,
                    "phis",
                )?,
                N(0.0),
            ))
        {
            if c.equal(
                c.get(
                    c.call(
                        c.get(me.clone(), "loc")?,
                        "getTile",
                        vec![N(c.num(value_1.clone()) - 1.0), value_2.clone()],
                    )?,
                    "phis",
                )?,
                N(0.0),
            ) {
                c.set(
                    me.clone(),
                    "superX",
                    N((c.num(value_1.clone()) - 1.0) * get_num(c, &c.class("World"), "tileX")?),
                )?;
            } else {
                if c.equal(
                    c.get(
                        c.call(
                            c.get(me.clone(), "loc")?,
                            "getTile",
                            vec![N(c.num(value_1.clone()) - 3.0), value_2.clone()],
                        )?,
                        "phis",
                    )?,
                    N(0.0),
                ) {
                    c.set(
                        me.clone(),
                        "superX",
                        N(
                            (c.num(value_1.clone()) - 2.0)
                                * get_num(c, &c.class("World"), "tileX")?,
                        ),
                    )?;
                }
            }
        }
        if ((get_num(c, &me, "superX")? < 0.0)
            && c.equal(
                c.get(
                    c.call(
                        c.get(me.clone(), "loc")?,
                        "getTile",
                        vec![c.bin("+", value_1.clone(), N(2.0)), value_2.clone()],
                    )?,
                    "phis",
                )?,
                N(0.0),
            ))
        {
            if c.equal(
                c.get(
                    c.call(
                        c.get(me.clone(), "loc")?,
                        "getTile",
                        vec![c.bin("+", value_1.clone(), N(1.0)), value_2.clone()],
                    )?,
                    "phis",
                )?,
                N(0.0),
            ) {
                c.set(
                    me.clone(),
                    "superX",
                    N(c.num(c.bin("+", value_1.clone(), N(2.0)))
                        * get_num(c, &c.class("World"), "tileX")?),
                )?;
            } else {
                if c.equal(
                    c.get(
                        c.call(
                            c.get(me.clone(), "loc")?,
                            "getTile",
                            vec![c.bin("+", value_1.clone(), N(3.0)), value_2.clone()],
                        )?,
                        "phis",
                    )?,
                    N(0.0),
                ) {
                    c.set(
                        me.clone(),
                        "superX",
                        N(c.num(c.bin("+", value_1.clone(), N(3.0)))
                            * get_num(c, &c.class("World"), "tileX")?),
                    )?;
                }
            }
        }
    } else {
        if c.equal(c.get(me.clone(), "superSilaTip")?, N(1.0)) {
            c.set(me.clone(), "superY", c.get(me.clone(), "celY")?)?;
            c.set(me.clone(), "superX", c.get(me.clone(), "celX")?)?;
        } else {
            if (c.equal(c.get(me.clone(), "superSilaTip")?, N(2.0))
                || c.equal(c.get(me.clone(), "superSilaTip")?, N(7.0)))
            {
                c.set(me.clone(), "superX", c.get(me.clone(), "X")?)?;
                c.set(me.clone(), "superY", c.get(me.clone(), "Y")?)?;
            }
        }
    }
    Ok(U)
}
