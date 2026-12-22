use super::*;

// @as3 ported fe.unit.UnitPet.animate | Rust implementation with shared game objects.
pub(super) fn unit_pet_animate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if (get_num(c, &me, "oduplenie")? > 30.0) {
        c.set(c.get(me.clone(), "vis")?, "alpha", N(0.0))?;
    } else {
        if (get_num(c, &me, "oduplenie")? > 0.0) {
            c.set(
                c.get(me.clone(), "vis")?,
                "alpha",
                N(1.0 - (get_num(c, &me, "oduplenie")? / 30.0)),
            )?;
        } else {
            c.set(c.get(me.clone(), "vis")?, "alpha", N(1.0))?;
        }
    }
    if c.equal(c.get(me.clone(), "id")?, s("moon")) {
        if ((c.equal(c.get(me.clone(), "aiState")?, N(4.0))
            || c.equal(c.get(me.clone(), "aiState")?, N(5.0)))
            || c.equal(c.get(me.clone(), "aiState")?, N(2.0)))
        {
            c.call(
                c.get(c.get(me.clone(), "vis")?, "osn")?,
                "gotoAndStop",
                vec![N(2.0)],
            )?;
            {
                let receiver = c.get(c.get(me.clone(), "vis")?, "osn")?;
                let field = "rotation";
                let old = c.get(receiver.clone(), field)?;
                c.set(receiver, field, c.bin("+", old, N(30.0)))?;
            }
        } else {
            c.call(
                c.get(c.get(me.clone(), "vis")?, "osn")?,
                "gotoAndStop",
                vec![N(1.0)],
            )?;
            {
                let receiver = c.get(c.get(me.clone(), "vis")?, "osn")?;
                let field = "rotation";
                let old = c.get(receiver.clone(), field)?;
                c.set(receiver, field, c.bin("+", old, N(3.0)))?;
            }
        }
    } else {
        if c.equal(c.get(me.clone(), "aiState")?, N(0.0)) {
            c.set(me.clone(), "animState", s("stay"))?;
        } else {
            c.set(me.clone(), "animState", s("fly"))?;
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
    }
    if get_bool(c, &me, "hpbar")? {
        c.set(
            c.get(me.clone(), "hpbar")?,
            "alpha",
            c.get(c.get(me.clone(), "vis")?, "alpha")?,
        )?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitPet.getFlyPoint | Rust implementation with shared game objects.
pub(super) fn unit_pet_get_fly_point(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_3 = Null;
    let value_1 = N(-c.num(N(120.0)));
    let value_2 = N(-c.num(N(80.0)));
    c.set(me.clone(), "flyBox", Null)?;
    c.set(
        me.clone(),
        "flyX",
        c.bin(
            "+",
            c.get(c.get(me.clone(), "gg")?, "X")?,
            N(get_num(c, &c.get(me.clone(), "gg")?, "storona")? * c.num(value_1.clone())),
        ),
    )?;
    c.set(
        me.clone(),
        "flyY",
        c.bin("+", c.get(c.get(me.clone(), "gg")?, "Y")?, value_2.clone()),
    )?;
    if (get_num(c, &me, "flyX")? < 60.0) {
        c.set(me.clone(), "flyX", N(60.0))?;
    }
    if c.truth(c.bin(
        ">",
        c.get(me.clone(), "flyX")?,
        N(get_num(c, &c.get(me.clone(), "loc")?, "limX")? - 60.0),
    )) {
        c.set(
            me.clone(),
            "flyX",
            N(get_num(c, &c.get(me.clone(), "loc")?, "limX")? - 60.0),
        )?;
    }
    if (get_num(c, &me, "flyY")? < 80.0) {
        c.set(me.clone(), "flyY", N(80.0))?;
    }
    if c.truth(c.bin(
        ">",
        c.get(me.clone(), "flyY")?,
        N(get_num(c, &c.get(me.clone(), "loc")?, "limY")? - 40.0),
    )) {
        c.set(
            me.clone(),
            "flyY",
            N(get_num(c, &c.get(me.clone(), "loc")?, "limY")? - 40.0),
        )?;
    }
    if get_bool(c, &me, "optSit")? {
        for item in c.items(c.get(c.get(me.clone(), "loc")?, "objs")?, true)? {
            value_3 = c.coerce(item, "Box");
            if ((((((c.equal(c.get(value_3.clone(), "wall")?, N(0.0))
                && get_bool(c, &value_3, "stay")?)
                && !(get_bool(c, &value_3, "invis")?))
                && c.truth(c.bin(
                    "<",
                    c.get(value_3.clone(), "X1")?,
                    c.get(me.clone(), "flyX")?,
                )))
                && c.truth(c.bin(
                    ">",
                    c.get(value_3.clone(), "X2")?,
                    c.get(me.clone(), "flyX")?,
                )))
                && ((get_num(c, &me, "flyY")? - get_num(c, &value_3, "Y1")?) < 80.0))
                && c.truth(c.bin(
                    ">",
                    N(get_num(c, &me, "flyY")? - get_num(c, &value_3, "Y1")?),
                    N(-c.num(N(40.0))),
                )))
            {
                c.set(me.clone(), "flyY", c.get(value_3.clone(), "Y1")?)?;
                c.set(me.clone(), "flyX", c.get(value_3.clone(), "X")?)?;
                c.set(me.clone(), "flyBox", value_3.clone())?;
                break;
            }
        }
    }
    if !(c.truth(c.call(
        c.get(me.clone(), "loc")?,
        "collisionUnit",
        vec![
            c.get(me.clone(), "flyX")?,
            c.get(me.clone(), "flyY")?,
            c.get(me.clone(), "scX")?,
            c.get(me.clone(), "scY")?,
        ],
    )?)) {
        return Ok(U);
    }
    c.set(
        me.clone(),
        "flyX",
        c.bin(
            "+",
            N((get_num(c, &me, "flyX")? / 40.0).floor() * 40.0),
            N(20.0),
        ),
    )?;
    c.set(
        me.clone(),
        "flyY",
        c.bin(
            "+",
            N((get_num(c, &me, "flyY")? / 40.0).floor() * 40.0),
            N(39.0),
        ),
    )?;
    if c.equal(
        c.get(
            c.call(
                c.get(me.clone(), "loc")?,
                "getAbsTile",
                vec![c.get(me.clone(), "flyX")?, c.get(me.clone(), "flyY")?],
            )?,
            "phis",
        )?,
        N(0.0),
    ) {
        return Ok(U);
    }
    {
        let receiver = me.clone();
        let field = "flyX";
        let old = c.get(receiver.clone(), field)?;
        c.set(
            receiver,
            field,
            c.bin(
                "+",
                old,
                N(40.0 * get_num(c, &c.get(me.clone(), "gg")?, "storona")?),
            ),
        )?;
    }
    {
        let receiver = me.clone();
        let field = "flyY";
        let old = c.get(receiver.clone(), field)?;
        c.set(receiver, field, c.bin("+", old, N(40.0)))?;
    }
    if c.equal(
        c.get(
            c.call(
                c.get(me.clone(), "loc")?,
                "getAbsTile",
                vec![c.get(me.clone(), "flyX")?, c.get(me.clone(), "flyY")?],
            )?,
            "phis",
        )?,
        N(0.0),
    ) {
        return Ok(U);
    }
    {
        let receiver = me.clone();
        let field = "flyY";
        let old = c.get(receiver.clone(), field)?;
        c.set(receiver, field, c.bin("+", old, N(40.0)))?;
    }
    if c.equal(
        c.get(
            c.call(
                c.get(me.clone(), "loc")?,
                "getAbsTile",
                vec![c.get(me.clone(), "flyX")?, c.get(me.clone(), "flyY")?],
            )?,
            "phis",
        )?,
        N(0.0),
    ) {
        return Ok(U);
    }
    {
        let receiver = me.clone();
        let field = "flyX";
        let old = c.get(receiver.clone(), field)?;
        c.set(
            receiver,
            field,
            c.bin(
                "+",
                old,
                N(40.0 * get_num(c, &c.get(me.clone(), "gg")?, "storona")?),
            ),
        )?;
    }
    if c.equal(
        c.get(
            c.call(
                c.get(me.clone(), "loc")?,
                "getAbsTile",
                vec![c.get(me.clone(), "flyX")?, c.get(me.clone(), "flyY")?],
            )?,
            "phis",
        )?,
        N(0.0),
    ) {
        return Ok(U);
    }
    c.set(me.clone(), "flyX", c.get(c.get(me.clone(), "gg")?, "X")?)?;
    c.set(
        me.clone(),
        "flyY",
        N(get_num(c, &c.get(me.clone(), "gg")?, "Y")? - 1.0),
    )?;
    Ok(U)
}

// @as3 ported fe.unit.UnitPet.goto | Rust implementation with shared game objects.
pub(super) fn unit_pet_goto(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(c.num(arg(args, 0)));
    let arg_2 = N(c.num(arg(args, 1)));
    let arg_3 = B(c.truth(args.get(2).cloned().unwrap_or(B(false))));
    if (c.equal(c.get(me.clone(), "sost")?, N(4.0)) || (get_num(c, &me, "oduplenie")? > 0.0)) {
        return Ok(U);
    }
    c.set(me.clone(), "tempUnmat", arg_3.clone())?;
    c.set(me.clone(), "flyBox", Null)?;
    if (!(get_bool(c, &c.get(me.clone(), "loc")?, "base")?)
        && (get_num(
            c,
            &c.call(
                c.get(me.clone(), "loc")?,
                "getAbsTile",
                vec![arg_1.clone(), arg_2.clone()],
            )?,
            "visi",
        )? < 0.5))
    {
        return Ok(U);
    }
    c.set(me.clone(), "flyX", arg_1.clone())?;
    c.set(me.clone(), "flyY", c.bin("+", arg_2.clone(), N(20.0)))?;
    c.set(me.clone(), "aiState", N(3.0))?;
    if get_bool(c, &me, "optTurn")? {
        c.set(
            me.clone(),
            "storona",
            if c.truth(c.bin(">", c.get(me.clone(), "flyX")?, c.get(me.clone(), "X")?)) {
                N(1.0)
            } else {
                N(-c.num(N(1.0)))
            },
        )?;
    }
    c.set(me.clone(), "aiTCh", N(100.0))?;
    Ok(U)
}

// @as3 ported fe.unit.UnitPhoenix.animate | Rust implementation with shared game objects.
pub(super) fn unit_phoenix_animate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if c.equal(c.get(me.clone(), "aiState")?, N(0.0)) {
        c.set(me.clone(), "animState", s("stay"))?;
    } else {
        c.set(me.clone(), "animState", s("fly"))?;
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
