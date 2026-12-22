use super::*;

// @as3 ported fe.unit.Armor.repair | Rust implementation with shared game objects.
pub(super) fn armor_repair(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(c.num(arg(args, 0)))));
    {
        let receiver = me.clone();
        let field = "hp";
        let old = c.get(receiver.clone(), field)?;
        c.set(receiver, field, c.bin("+", old, arg_1.clone()))?;
    }
    if c.truth(c.bin(">", c.get(me.clone(), "hp")?, c.get(me.clone(), "maxhp")?)) {
        c.set(me.clone(), "hp", c.get(me.clone(), "maxhp")?)?;
    }
    c.call(me.clone(), "setArmor", vec![])?;
    Ok(U)
}

// @as3 ported fe.unit.Coord.Coord | Rust implementation with shared game objects.
pub(super) fn coord_coord(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let arg_2 = c.coerce(args.get(1).cloned().unwrap_or(Null), "String");
    c.set(me.clone(), "loc", arg_1.clone())?;
    c.set(me.clone(), "tip", arg_2.clone())?;
    c.set(me.clone(), "tr", N(1.0))?;
    c.set(me.clone(), "t1", N(100.0))?;
    c.set(me.clone(), "t2", N(150.0))?;
    c.call(me.clone(), "rndOpened", vec![])?;
    Ok(U)
}

// @as3 ported fe.unit.Effect.Effect | Rust implementation with shared game objects.
pub(super) fn effect_effect(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "String");
    let arg_2 = args.get(1).cloned().unwrap_or(Null);
    let arg_3 = N(c.num(args.get(2).cloned().unwrap_or(N(0.0))));
    if is_nullish(&arg_2) {
        c.set(
            me.clone(),
            "owner",
            c.get(c.get(c.class("World"), "w")?, "gg")?,
        )?;
    } else {
        c.set(me.clone(), "owner", arg_2.clone())?;
    }
    c.set(
        me.clone(),
        "player",
        c.get(c.get(me.clone(), "owner")?, "player")?,
    )?;
    c.set(me.clone(), "id", arg_1.clone())?;
    c.set(me.clone(), "val", arg_3.clone())?;
    c.call(me.clone(), "getXmlParam", vec![])?;
    Ok(U)
}

// @as3 ported fe.unit.Invent.plus | Rust implementation with shared game objects.
pub(super) fn invent_plus(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let arg_2 = N(f64::from(to_i32(
        c.num(args.get(1).cloned().unwrap_or(N(0.0))),
    )));
    if !c.equal(c.get(arg_1.clone(), "id")?, s("money")) {
        if c.equal(
            c.get(
                c.get(
                    c.get(me.clone(), "items")?,
                    &c.text(c.get(arg_1.clone(), "id")?),
                )?,
                "kol",
            )?,
            N(0.0),
        ) {
            c.set(
                c.get(
                    c.get(me.clone(), "items")?,
                    &c.text(c.get(arg_1.clone(), "id")?),
                )?,
                "nov",
                N(1.0),
            )?;
        } else {
            if c.equal(
                c.get(
                    c.get(
                        c.get(me.clone(), "items")?,
                        &c.text(c.get(arg_1.clone(), "id")?),
                    )?,
                    "nov",
                )?,
                N(0.0),
            ) {
                c.set(
                    c.get(
                        c.get(me.clone(), "items")?,
                        &c.text(c.get(arg_1.clone(), "id")?),
                    )?,
                    "nov",
                    N(2.0),
                )?;
            }
        }
        c.set(
            c.get(
                c.get(me.clone(), "items")?,
                &c.text(c.get(arg_1.clone(), "id")?),
            )?,
            "dat",
            c.call(c.create("Date", vec![])?, "getTime", vec![])?,
        )?;
    }
    if c.equal(arg_2.clone(), N(1.0)) {
        {
            let receiver = c.get(
                c.get(me.clone(), "items")?,
                &c.text(c.get(arg_1.clone(), "id")?),
            )?;
            let field = "kol";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin("+", old, c.get(arg_1.clone(), "bou")?),
            )?;
        }
        c.call(arg_1.clone(), "trade", vec![])?;
    } else {
        {
            let receiver = c.get(
                c.get(me.clone(), "items")?,
                &c.text(c.get(arg_1.clone(), "id")?),
            )?;
            let field = "kol";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin("+", old, c.get(arg_1.clone(), "kol")?),
            )?;
        }
    }
    if (c.equal(
        c.get(arg_1.clone(), "tip")?,
        c.get(c.class("Item"), "L_SCHEME")?,
    ) || c.equal(
        c.get(arg_1.clone(), "tip")?,
        c.get(c.class("Item"), "L_SPELL")?,
    )) {
        c.set(
            c.get(
                c.get(me.clone(), "items")?,
                &c.text(c.get(arg_1.clone(), "id")?),
            )?,
            "kol",
            N(1.0),
        )?;
    }
    Ok(U)
}

// @as3 ported fe.unit.Mine.setLevel | Rust implementation with shared game objects.
pub(super) fn mine_set_level(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(
        c.num(args.first().cloned().unwrap_or(N(0.0))),
    )));
    c.call_super(me.clone(), "Mine", "setLevel", vec![arg_1.clone()])?;
    if (c.num(arg_1.clone()) > 10.0) {
        {
            let receiver = me.clone();
            let field = "damage1";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin(
                    "*",
                    old,
                    c.bin("+", N(1.0), N((c.num(arg_1.clone()) - 10.0) * 0.1)),
                ),
            )?;
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.Mine.activate | Rust implementation with shared game objects.
pub(super) fn mine_activate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.set(c.get(me.clone(), "inter")?, "active", N(0.0))?;
    c.set(me.clone(), "aiState", N(2.0))?;
    c.call(me.clone(), "setVis", vec![B(true)])?;
    c.call(c.get(me.clone(), "vis")?, "play", vec![])?;
    Ok(U)
}

// @as3 ported fe.unit.Spell.cast_kdash | Rust implementation with shared game objects.
pub(super) fn spell_cast_kdash(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if !(get_bool(c, &c.get(c.get(me.clone(), "owner")?, "loc")?, "levitOn")?) {
        return Ok(U);
    }
    let value_1 = N(get_num(c, &me, "cx")? - get_num(c, &c.get(me.clone(), "owner")?, "X")?);
    let value_2 = N(c.num(c.bin(
        "+",
        N(get_num(c, &me, "cy")? - get_num(c, &c.get(me.clone(), "owner")?, "Y")?),
        c.get(c.get(me.clone(), "owner")?, "scY")?,
    )));
    let value_3 = N((c.num(c.bin(
        "+",
        N(c.num(value_1.clone()) * c.num(value_1.clone())),
        N(c.num(value_2.clone()) * c.num(value_2.clone())),
    )))
    .sqrt());
    let value_4 = c.object(&[("x", value_1.clone()), ("y", value_2.clone())]);
    let value_5 = N(get_num(c, &me, "dam")?
        * c.num(c.bin("+", N(1.0), N((get_num(c, &me, "power")? - 1.0) * 0.5))));
    let mut value_6 = N(f64::from(to_i32(c.num(N(15.0)))));
    if c.truth(c.bin(
        ">",
        value_5.clone(),
        N(c.num(value_3.clone()) / c.num(value_6.clone())),
    )) {
        value_6 = N(f64::from(to_i32(c.num(c.bin(
            "+",
            c.call(
                c.class("Math"),
                "round",
                vec![N(c.num(value_3.clone()) / c.num(value_5.clone()))],
            )?,
            N(1.0),
        )))));
    }
    if (c.num(value_6.clone()) < 7.0) {
        value_6 = N(f64::from(to_i32(c.num(N(7.0)))));
    }
    c.call(
        c.get(me.clone(), "owner")?,
        "norma",
        vec![value_4.clone(), value_5.clone()],
    )?;
    c.set(c.get(me.clone(), "owner")?, "isLaz", N(0.0))?;
    c.set(c.get(me.clone(), "owner")?, "levit", N(0.0))?;
    {
        let receiver = c.get(me.clone(), "owner")?;
        let field = "dx";
        let old = c.get(receiver.clone(), field)?;
        c.set(
            receiver,
            field,
            c.bin("+", old, c.get(value_4.clone(), "x")?),
        )?;
    }
    {
        let receiver = c.get(me.clone(), "owner")?;
        let field = "dy";
        let old = c.get(receiver.clone(), field)?;
        c.set(
            receiver,
            field,
            c.bin("+", old, c.get(value_4.clone(), "y")?),
        )?;
    }
    if get_bool(c, &me, "player")? {
        c.set(c.get(me.clone(), "gg")?, "kdash_t", value_6.clone())?;
        c.set(c.get(me.clone(), "gg")?, "t_levitfilter", N(20.0))?;
    }
    Ok(U)
}
