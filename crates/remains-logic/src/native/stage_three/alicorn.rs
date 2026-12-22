use super::*;

// @as3 ported fe.unit.UnitAlicorn.save | Rust implementation with shared game objects.
pub(super) fn unit_alicorn_save(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    saves::extend_save(c, me, "UnitAlicorn", &["tr"])
}

// @as3 ported fe.unit.UnitAlicorn.findBox | Rust implementation with shared game objects.
pub(super) fn unit_alicorn_find_box(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_1 = Null;
    if (get_bool(c, &me, "celUnit")? && c.truth(c.call(me.clone(), "isrnd", vec![N(0.25)])?)) {
        c.call(me.clone(), "upTeleObj", vec![c.get(me.clone(), "celUnit")?])?;
        if c.truth(c.cast(c.get(me.clone(), "teleObj")?, "UnitPlayer", true)) {
            c.set(
                c.cast(c.get(me.clone(), "teleObj")?, "UnitPlayer", false),
                "levitFilter2",
                c.get(me.clone(), "teleFilter")?,
            )?;
            c.set(
                c.cast(c.get(me.clone(), "teleObj")?, "UnitPlayer", false),
                "isLaz",
                N(0.0),
            )?;
        }
        return c.get(me.clone(), "teleObj");
    }
    for item in c.items(c.get(c.get(me.clone(), "loc")?, "objs")?, true)? {
        value_1 = c.coerce(item, "Box");
        if ((((get_bool(c, &value_1, "levitPoss")?
            && c.equal(c.get(value_1.clone(), "wall")?, N(0.0)))
            && c.equal(c.get(value_1.clone(), "levit")?, N(0.0)))
            && (get_num(c, &value_1, "massa")? >= 1.0))
            && c.truth(c.call(me.clone(), "isrnd", vec![N(0.3)])?))
        {
            if c.truth(c.bin(
                "<=",
                c.call(me.clone(), "getRasst2", vec![value_1.clone()])?,
                N(get_num(c, &me, "optDistTele")? * get_num(c, &me, "optDistTele")?),
            )) {
                if c.truth(c.call(
                    c.get(me.clone(), "loc")?,
                    "isLine",
                    vec![
                        c.get(me.clone(), "X")?,
                        N(get_num(c, &me, "Y")? - (get_num(c, &me, "scY")? / 2.0)),
                        c.get(value_1.clone(), "X")?,
                        N(get_num(c, &value_1, "Y")? - (get_num(c, &value_1, "scY")? / 2.0)),
                    ],
                )?) {
                    c.call(me.clone(), "upTeleObj", vec![value_1.clone()])?;
                    return Ok(value_1.clone());
                }
            }
        }
    }
    Ok(Null)
}

// @as3 ported fe.unit.UnitAlicorn.visDetails | Rust implementation with shared game objects.
pub(super) fn unit_alicorn_vis_details(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if is_nullish(&c.get(me.clone(), "hpbar")?) {
        return Ok(U);
    }
    c.call_super(me.clone(), "UnitAlicorn", "visDetails", vec![])?;
    if (get_num(c, &me, "shithp")? > 0.0) {
        c.set(
            c.get(c.get(me.clone(), "hpbar")?, "armor")?,
            "visible",
            B(true),
        )?;
        c.call(
            c.get(c.get(me.clone(), "hpbar")?, "armor")?,
            "gotoAndStop",
            vec![N((c.num(c.bin(
                "+",
                N((1.0 - (get_num(c, &me, "shithp")? / get_num(c, &me, "shitMaxHp")?)) * 20.0),
                N(1.0),
            )))
            .floor())],
        )?;
    } else {
        c.set(
            c.get(c.get(me.clone(), "hpbar")?, "armor")?,
            "visible",
            B(false),
        )?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitBossAlicorn.setWeaponPos | Rust implementation with shared game objects.
pub(super) fn unit_boss_alicorn_set_weapon_pos(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(
        c.num(args.first().cloned().unwrap_or(N(0.0))),
    )));
    let mut local_obj = Null;
    let local_tip = N(f64::from(to_i32(c.num(arg_1.clone()))));
    let mut _local_err = U;
    match (|| -> Result<()> {
        local_obj = c.get(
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
            me.clone(),
            "weaponX",
            c.set(
                me.clone(),
                "magicX",
                c.bin(
                    "+",
                    c.get(me.clone(), "X")?,
                    N(c.num(c.bin(
                        "+",
                        c.get(local_obj.clone(), "x")?,
                        c.get(c.get(me.clone(), "visBmp")?, "x")?,
                    )) * get_num(c, &me, "storona")?),
                ),
            )?,
        )?;
        c.set(
            me.clone(),
            "weaponY",
            c.set(
                me.clone(),
                "magicY",
                c.bin(
                    "+",
                    c.bin("+", c.get(me.clone(), "Y")?, c.get(local_obj.clone(), "y")?),
                    c.get(c.get(me.clone(), "visBmp")?, "y")?,
                ),
            )?,
        )?;
        c.set(me.clone(), "weaponR", c.get(local_obj.clone(), "r")?)?;
        Ok(())
    })() {
        Ok(()) => {}
        Err(Flow::Error(message)) => {
            _local_err = S(message);
            c.call_super(
                me.clone(),
                "UnitBossAlicorn",
                "setWeaponPos",
                vec![local_tip.clone()],
            )?;
        }
        Err(other) => return Err(other),
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitBossAlicorn.findBox | Rust implementation with shared game objects.
pub(super) fn unit_boss_alicorn_find_box(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_1 = Null;
    if (get_bool(c, &me, "celUnit")? && c.truth(c.call(me.clone(), "isrnd", vec![N(0.5)])?)) {
        c.call(me.clone(), "upTeleObj", vec![c.get(me.clone(), "celUnit")?])?;
        if c.truth(c.cast(c.get(me.clone(), "teleObj")?, "UnitPlayer", true)) {
            c.set(
                c.cast(c.get(me.clone(), "teleObj")?, "UnitPlayer", false),
                "levitFilter2",
                c.get(me.clone(), "teleFilter")?,
            )?;
            c.set(
                c.cast(c.get(me.clone(), "teleObj")?, "UnitPlayer", false),
                "isLaz",
                N(0.0),
            )?;
        }
        return c.get(me.clone(), "teleObj");
    }
    for item in c.items(c.get(c.get(me.clone(), "loc")?, "objs")?, true)? {
        value_1 = c.coerce(item, "Box");
        if ((((get_bool(c, &value_1, "levitPoss")?
            && c.equal(c.get(value_1.clone(), "wall")?, N(0.0)))
            && c.equal(c.get(value_1.clone(), "levit")?, N(0.0)))
            && (get_num(c, &value_1, "massa")? >= 1.0))
            && c.truth(c.call(me.clone(), "isrnd", vec![N(0.3)])?))
        {
            if c.truth(c.bin(
                "<=",
                c.call(me.clone(), "getRasst2", vec![value_1.clone()])?,
                N(get_num(c, &me, "optDistTele")? * get_num(c, &me, "optDistTele")?),
            )) {
                if c.truth(c.call(
                    c.get(me.clone(), "loc")?,
                    "isLine",
                    vec![
                        c.get(me.clone(), "X")?,
                        N(get_num(c, &me, "Y")? - (get_num(c, &me, "scY")? / 2.0)),
                        c.get(value_1.clone(), "X")?,
                        N(get_num(c, &value_1, "Y")? - (get_num(c, &value_1, "scY")? / 2.0)),
                    ],
                )?) {
                    c.call(me.clone(), "upTeleObj", vec![value_1.clone()])?;
                    return Ok(value_1.clone());
                }
            }
        }
    }
    Ok(Null)
}
