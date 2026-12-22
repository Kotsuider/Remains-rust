use super::*;

// @as3 ported fe.unit.UnitAlicorn.telepat | Rust implementation with shared game objects.
pub(super) fn unit_alicorn_telepat(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_1 = Null;
    for item in c.items(c.get(c.get(me.clone(), "loc")?, "units")?, true)? {
        value_1 = c.coerce(item, "Unit");
        if ((((!c.equal(value_1.clone(), me.clone())
            && c.equal(
                c.get(value_1.clone(), "fraction")?,
                c.get(me.clone(), "fraction")?,
            ))
            && c.equal(c.get(value_1.clone(), "sost")?, N(1.0)))
            && !(get_bool(c, &value_1, "unres")?))
            && is_nullish(&c.get(value_1.clone(), "celUnit")?))
        {
            c.call(
                value_1.clone(),
                "setCel",
                vec![c.get(me.clone(), "celUnit")?],
            )?;
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitAlicorn.castShit | Rust implementation with shared game objects.
pub(super) fn unit_alicorn_cast_shit(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.set(me.clone(), "curA", N(100.0))?;
    c.set(me.clone(), "shithp", c.get(me.clone(), "shitMaxHp")?)?;
    c.set(me.clone(), "t_shit", N(1000.0))?;
    c.call(me.clone(), "visDetails", vec![])?;
    Ok(U)
}

// @as3 ported fe.unit.UnitMWall.control | Rust implementation with shared game objects.
pub(super) fn unit_m_wall_control(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    {
        let receiver = me.clone();
        let field = "hp";
        let old = c.get(receiver.clone(), field)?;
        c.set(receiver, field, c.bin("-", old, N(0.2)))?;
    }
    if (get_num(c, &me, "hp")? < 50.0) {
        c.set(
            c.get(me.clone(), "vis")?,
            "alpha",
            N(get_num(c, &me, "hp")? / 50.0),
        )?;
    }
    if (get_num(c, &me, "hp")? <= 0.0) {
        c.call(me.clone(), "exterminate", vec![])?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitMWall.setNull | Rust implementation with shared game objects.
pub(super) fn unit_m_wall_set_null(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call(me.clone(), "exterminate", vec![])?;
    Ok(U)
}

// @as3 ported fe.unit.UnitNPC.findCel | Rust implementation with shared game objects.
pub(super) fn unit_npc_find_cel(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_2 = Null;
    for item in c.items(c.get(c.get(me.clone(), "loc")?, "units")?, true)? {
        value_2 = c.coerce(item, "Unit");
        if !((((get_bool(c, &value_2, "disabled")? || (get_num(c, &value_2, "sost")? > 1.0))
            || c.equal(
                c.get(value_2.clone(), "fraction")?,
                c.get(me.clone(), "fraction")?,
            ))
            || get_bool(c, &value_2, "doop")?)
            || get_bool(c, &value_2, "invis")?)
        {
            if c.truth(c.call(me.clone(), "look", vec![value_2.clone(), B(true)])?) {
                c.call(me.clone(), "setCel", vec![value_2.clone()])?;
                return Ok(B(true));
            }
        }
    }
    c.set(me.clone(), "celUnit", c.set(me.clone(), "priorUnit", Null)?)?;
    Ok(B(false))
}

// @as3 ported fe.unit.UnitPet.findCel | Rust implementation with shared game objects.
pub(super) fn unit_pet_find_cel(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_2 = Null;
    let mut value_3 = U;
    let mut value_4 = U;
    c.set(me.clone(), "celUnit", Null)?;
    if get_bool(c, &c.get(me.clone(), "gg")?, "invulner")? {
        return Ok(B(c.truth(Null)));
    }
    for item in c.items(c.get(c.get(me.clone(), "loc")?, "units")?, true)? {
        value_2 = c.coerce(item, "Unit");
        if !(((((((get_bool(c, &value_2, "disabled")?
            || (get_num(c, &value_2, "sost")? >= 3.0))
            || c.equal(
                c.get(value_2.clone(), "fraction")?,
                c.get(me.clone(), "fraction")?,
            ))
            || get_bool(c, &value_2, "doop")?)
            || get_bool(c, &value_2, "invis")?)
            || get_bool(c, &value_2, "invulner")?)
            || get_bool(c, &value_2, "noAgro")?)
            || get_bool(c, &value_2, "trigDis")?)
        {
            if !(c.truth(c.cast(value_2.clone(), "UnitTurret", true))
                && (get_num(c, &value_2, "aiState")? <= 1.0))
            {
                value_3 = N(get_num(c, &value_2, "X")? - get_num(c, &me, "X")?);
                value_4 = N(get_num(c, &value_2, "Y")? - get_num(c, &me, "Y")?);
                if c.truth(c.bin(
                    "<=",
                    c.bin(
                        "+",
                        N(c.num(value_3.clone()) * c.num(value_3.clone())),
                        N(c.num(value_4.clone()) * c.num(value_4.clone())),
                    ),
                    N(get_num(c, &me, "rasstVisEn")? * get_num(c, &me, "rasstVisEn")?),
                )) {
                    if !(get_bool(c, &me, "optEnW")? && get_bool(c, &value_2, "isPlav")?) {
                        if !(get_bool(c, &me, "currentWeapon")?
                            && c.truth(c.bin(
                                "<",
                                N(get_num(c, &c.get(me.clone(), "currentWeapon")?, "damage")?
                                    * get_num(
                                        c,
                                        &c.get(value_2.clone(), "vulner")?,
                                        &c.text(c.get(
                                            c.get(me.clone(), "currentWeapon")?,
                                            "tipDamage",
                                        )?),
                                    )?),
                                N(c.num(c.bin(
                                    "+",
                                    c.bin(
                                        "+",
                                        if get_bool(c, &me, "optEnW")? {
                                            c.get(value_2.clone(), "marmor")?
                                        } else {
                                            c.get(value_2.clone(), "armor")?
                                        },
                                        c.get(value_2.clone(), "skin")?,
                                    ),
                                    N(1.0),
                                )) - get_num(c, &c.get(me.clone(), "currentWeapon")?, "pier")?),
                            )))
                        {
                            if c.truth(c.call(me.clone(), "visCelUnit", vec![value_2.clone()])?) {
                                c.call(me.clone(), "setCel", vec![value_2.clone()])?;
                                return Ok(B(true));
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(B(false))
}

// @as3 ported fe.unit.UnitPet.atk | Rust implementation with shared game objects.
pub(super) fn unit_pet_atk(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    c.set(me.clone(), "tempUnmat", B(false))?;
    if c.truth(c.call(me.clone(), "visCelUnit", vec![arg_1.clone()])?) {
        c.call(me.clone(), "setCel", vec![arg_1.clone()])?;
        c.set(me.clone(), "flyBox", Null)?;
        c.set(me.clone(), "aiState", N(2.0))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.VirtualUnit.die | Rust implementation with shared game objects.
pub(super) fn virtual_unit_die(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call(me.clone(), "exterminate", vec![])?;
    Ok(U)
}
