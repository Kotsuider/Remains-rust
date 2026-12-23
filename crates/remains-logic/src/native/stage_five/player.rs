use super::*;

// @as3 ported fe.unit.UnitPlayer.inLoc | Rust implementation with shared game objects.
pub(super) fn unit_player_in_loc(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let mut value_2 = U;
    if get_bool(c, &me, "pet")? {
        if (!(get_bool(c, &arg_1, "petOn")?) && get_bool(c, &c.get(me.clone(), "loc")?, "petOn")?) {
            c.call(
                c.get(c.get(c.class("World"), "w")?, "gui")?,
                "infoText",
                vec![s("noPetFollow")],
            )?;
            c.set(c.get(c.get(me.clone(), "pet")?, "vis")?, "alpha", N(0.0))?;
            if get_bool(c, &c.get(me.clone(), "pet")?, "hpbar")? {
                c.set(
                    c.get(c.get(me.clone(), "pet")?, "hpbar")?,
                    "alpha",
                    c.get(c.get(c.get(me.clone(), "pet")?, "vis")?, "alpha")?,
                )?;
            }
        } else {
            c.set(c.get(me.clone(), "pet")?, "loc", arg_1.clone())?;
        }
        c.set(
            c.get(arg_1.clone(), "units")?,
            &c.text(N(1.0)),
            c.get(me.clone(), "pet")?,
        )?;
        c.set(c.get(c.get(me.clone(), "pet")?, "vis")?, "visible", {
            let lhs = c.get(arg_1.clone(), "petOn")?;
            if c.truth(lhs.clone()) {
                B(get_num(c, &c.get(me.clone(), "pet")?, "sost")? < 3.0)
            } else {
                lhs
            }
        })?;
    } else {
        c.set(
            c.get(arg_1.clone(), "units")?,
            &c.text(N(1.0)),
            c.get(me.clone(), "defpet")?,
        )?;
    }
    c.set(me.clone(), "loc", arg_1.clone())?;
    if get_bool(c, &me, "currentWeapon")? {
        c.set(
            c.get(me.clone(), "currentWeapon")?,
            "loc",
            c.get(me.clone(), "loc")?,
        )?;
    }
    if get_bool(c, &me, "throwWeapon")? {
        c.set(
            c.get(me.clone(), "throwWeapon")?,
            "loc",
            c.get(me.clone(), "loc")?,
        )?;
    }
    if get_bool(c, &me, "magicWeapon")? {
        c.set(
            c.get(me.clone(), "magicWeapon")?,
            "loc",
            c.get(me.clone(), "loc")?,
        )?;
    }
    c.set(
        me.clone(),
        "cTransform",
        c.get(c.get(me.clone(), "loc")?, "cTransform")?,
    )?;
    c.set(me.clone(), "t_nogas", N(90.0))?;
    c.set(
        c.get(c.get(me.clone(), "vis")?, "transform")?,
        "colorTransform",
        c.get(me.clone(), "cTransform")?,
    )?;
    if (get_bool(c, &me, "currentWeapon")?
        && !c.equal(c.get(c.get(me.clone(), "currentWeapon")?, "tip")?, N(5.0)))
    {
        c.set(
            c.get(
                c.get(c.get(me.clone(), "currentWeapon")?, "vis")?,
                "transform",
            )?,
            "colorTransform",
            c.get(me.clone(), "cTransform")?,
        )?;
    }
    if (get_num(c, &c.get(me.clone(), "effects")?, "length")? > 0.0) {
        for item in c.items(c.get(me.clone(), "effects")?, true)? {
            value_2 = c.coerce(item, "*");
            c.call(value_2.clone(), "visEff", vec![])?;
        }
    }
    if (!(get_bool(c, &c.get(me.clone(), "loc")?, "levitOn")?) && get_bool(c, &me, "isFly")?) {
        c.set(me.clone(), "isFly", B(false))?;
    }
    if (get_num(c, &c.get(me.clone(), "loc")?, "electroDam")? > 0.0) {
        c.call(
            c.get(c.get(c.class("World"), "w")?, "gui")?,
            "infoText",
            vec![s("electroOn"), Null, Null, B(true)],
        )?;
        c.set(me.clone(), "isStayDam", N(45.0))?;
    }
    c.set(
        c.get(c.get(me.clone(), "vis")?, "svet")?,
        "visible",
        c.get(c.get(me.clone(), "loc")?, "sky")?,
    )?;
    Ok(U)
}

// @as3 ported fe.unit.UnitPlayer.heal | Rust implementation with shared game objects.
pub(super) fn unit_player_heal(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let mut amount = arg_num(c, args, 0, f64::NAN);
    if amount == 0. {
        return Ok(U);
    }
    let kind = arg_i32(c, args, 1, 0);
    match kind {
        0 => {
            let hp = get_num(c, &me, "hp")?;
            let limit = get_num(c, &me, "maxhp")? - get_num(c, &me, "rad")?;
            let next = if amount > limit - hp {
                amount = limit - hp;
                limit
            } else {
                hp + amount
            };
            c.set(me.clone(), "hp", N(next))?;
        }
        1 => {
            c.set(me.clone(), "healhp", N(get_num(c, &me, "healhp")? + amount))?;
        }
        2..=4 => {
            let field = match kind {
                2 => "rad",
                3 => "cut",
                _ => "poison",
            };
            let next = get_num(c, &me, field)? - amount;
            let clamp = kind != 4 || amount > 0.;
            c.set(
                me.clone(),
                field,
                N(if clamp && next < 0. { 0. } else { next }),
            )?;
        }
        _ => {}
    }
    if arg_bool(c, args, 2, true)
        && amount > 0.5
        && matches!(get_num(c, &me, "sost")?, 1.0 | 2.0)
        && get_bool(c, &me, "showNumbs")?
    {
        let (prefix, frame) = if kind == 2 { ("-", 7.) } else { ("+", 4.) };
        let rounded = c.call(c.class("Math"), "round", vec![N(amount)])?;
        let label = c.object(&[
            ("txt", c.bin("+", s(prefix), rounded)),
            ("frame", N(frame)),
            ("rx", N(20.)),
            ("ry", N(20.)),
        ]);
        let y = get_num(c, &me, "Y")? - get_num(c, &me, "scY")? / 2.;
        c.call(
            c.get(me.clone(), "numbEmit")?,
            "cast",
            vec![c.get(me.clone(), "loc")?, c.get(me, "X")?, N(y), label],
        )?;
    }
    c.call(
        c.get(c.get(c.class("World"), "w")?, "gui")?,
        "setHp",
        vec![],
    )?;
    Ok(U)
}

// @as3 ported fe.unit.UnitPlayer.changePaintWeapon | Rust implementation with shared game objects.
pub(super) fn unit_player_change_paint_weapon(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "String");
    let arg_2 = c.coerce(arg(args, 1), "uint");
    let arg_3 = c.coerce(args.get(2).cloned().unwrap_or(Null), "String");
    c.call(
        c.cast(c.get(me.clone(), "paintWeapon")?, "WPaint", false),
        "setPaint",
        vec![arg_1.clone(), arg_2.clone(), arg_3.clone()],
    )?;
    if (get_bool(c, &me, "sats")?
        && (get_num(c, &c.get(c.get(me.clone(), "sats")?, "que")?, "length")? > 0.0))
    {
        c.call(c.get(me.clone(), "sats")?, "clearAll", vec![])?;
    }
    c.set(me.clone(), "newWeapon", c.get(me.clone(), "paintWeapon")?)?;
    c.set(me.clone(), "work", s("change"))?;
    c.set(
        me.clone(),
        "t_work",
        c.get(me.clone(), "changeWeaponTime1")?,
    )?;
    Ok(U)
}

// @as3 ported fe.unit.UnitPlayer.changeSpell | Rust implementation with shared game objects.
pub(super) fn unit_player_change_spell(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let name = args
        .first()
        .cloned()
        .map_or_else(String::new, |v| c.text(v));
    let spells = c.get(c.get(me.clone(), "invent")?, "spells")?;
    let selected = c.get(spells, &name)?;
    let next = if c.equal(c.get(me.clone(), "currentSpell")?, selected.clone()) {
        Null
    } else {
        selected
    };
    c.set(me, "currentSpell", next.clone())?;
    if arg_bool(c, args, 1, true) && c.truth(next.clone()) {
        let gui = c.get(c.get(c.class("World"), "w")?, "gui")?;
        c.call(gui, "infoText", vec![s("usedSpell"), c.get(next, "nazv")?])?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitPlayer.chSloy | Rust implementation with shared game objects.
pub(super) fn unit_player_ch_sloy(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(c.num(arg(args, 0)))));
    if c.equal(c.get(me.clone(), "sloy")?, arg_1.clone()) {
        return Ok(U);
    }
    c.call(me.clone(), "remVisual", vec![])?;
    c.set(me.clone(), "sloy", arg_1.clone())?;
    c.call(me.clone(), "addVisual", vec![])?;
    Ok(U)
}
