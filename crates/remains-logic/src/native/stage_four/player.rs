use super::*;

// @as3 ported fe.unit.UnitPlayer.setNull | Rust implementation with shared game objects.
pub(super) fn unit_player_set_null(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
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
    c.call(me.clone(), "setWeaponPos", vec![])?;
    if get_bool(c, &me, "currentWeapon")? {
        c.call(c.get(me.clone(), "currentWeapon")?, "setNull", vec![])?;
    }
    c.call(me.clone(), "dropTeleObj", vec![])?;
    c.set(me.clone(), "actionObj", Null)?;
    c.set(me.clone(), "isLaz", N(0.0))?;
    c.set(me.clone(), "levit", N(0.0))?;
    c.set(
        me.clone(),
        "f_stealth",
        B(get_num(c, &me, "stealthMult")? < 1.0),
    )?;
    c.set(
        me.clone(),
        "f_die",
        c.set(
            me.clone(),
            "f_levit",
            c.set(me.clone(), "f_dash", c.set(me.clone(), "f_inv", B(false))?)?,
        )?,
    )?;
    c.call(me.clone(), "setFilters", vec![])?;
    c.set(c.get(c.get(me.clone(), "vis")?, "osn")?, "alpha", N(1.0))?;
    c.set(
        c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "transform")?,
        "colorTransform",
        c.create("ColorTransform", vec![])?,
    )?;
    Ok(U)
}

// @as3 ported fe.unit.UnitPlayer.addVisual | Rust implementation with shared game objects.
pub(super) fn unit_player_add_visual(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call_super(me.clone(), "UnitPlayer", "addVisual", vec![])?;
    if get_bool(c, &me, "throwWeapon")? {
        c.call(c.get(me.clone(), "throwWeapon")?, "addVisual2", vec![])?;
    }
    if get_bool(c, &me, "magicWeapon")? {
        c.call(c.get(me.clone(), "magicWeapon")?, "addVisual2", vec![])?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitPlayer.controlOff | Rust implementation with shared game objects.
pub(super) fn unit_player_control_off(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call(c.get(me.clone(), "ctr")?, "clearAll", vec![])?;
    c.set(me.clone(), "ggControl", B(false))?;
    c.call(me.clone(), "dropTeleObj", vec![])?;
    c.set(me.clone(), "actionObj", Null)?;
    c.set(me.clone(), "invulner", B(true))?;
    c.set(me.clone(), "isRun", B(false))?;
    c.set(me.clone(), "walk", N(0.0))?;
    if get_bool(c, &me, "currentWeapon")? {
        c.set(
            c.get(c.get(me.clone(), "currentWeapon")?, "vis")?,
            "visible",
            B(false),
        )?;
    }
    c.set(
        c.get(c.get(c.class("World"), "w")?, "pip")?,
        "noAct",
        B(true),
    )?;
    Ok(U)
}

// @as3 ported fe.unit.UnitPlayer.changeWeaponNow | Rust implementation with shared game objects.
pub(super) fn unit_player_change_weapon_now(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(c.num(arg(args, 0)))));
    c.set(me.clone(), "vision", N(1.0))?;
    if c.equal(arg_1.clone(), N(1.0)) {
        if get_bool(c, &me, "currentWeapon")? {
            if (!c.equal(c.get(c.get(me.clone(), "currentWeapon")?, "tip")?, N(5.0))
                || (get_bool(c, &me, "newWeapon")?
                    && c.equal(c.get(c.get(me.clone(), "newWeapon")?, "tip")?, N(5.0))))
            {
                c.call(c.get(me.clone(), "currentWeapon")?, "remVisual", vec![])?;
            }
        }
        c.set(me.clone(), "currentWeapon", Null)?;
        c.set(c.get(me.clone(), "childObjs")?, "0", Null)?;
    }
    if (c.equal(arg_1.clone(), N(2.0)) && is_nullish(&c.get(me.clone(), "currentWeapon")?)) {
        c.set(me.clone(), "currentWeapon", c.get(me.clone(), "newWeapon")?)?;
        c.set(
            c.get(me.clone(), "childObjs")?,
            "0",
            c.get(me.clone(), "currentWeapon")?,
        )?;
        if get_bool(c, &me, "currentWeapon")? {
            if c.equal(
                c.get(c.get(me.clone(), "currentWeapon")?, "respect")?,
                N(0.0),
            ) {
                c.set(c.get(me.clone(), "currentWeapon")?, "respect", N(2.0))?;
            }
            if (c.equal(c.get(c.get(me.clone(), "currentWeapon")?, "tip")?, N(4.0))
                && is_nullish(&c.get(c.get(c.get(me.clone(), "invent")?, "fav")?, "29")?))
            {
                c.set(
                    me.clone(),
                    "throwWeapon",
                    c.get(me.clone(), "currentWeapon")?,
                )?;
            }
            if (c.equal(c.get(c.get(me.clone(), "currentWeapon")?, "tip")?, N(5.0))
                && is_nullish(&c.get(c.get(c.get(me.clone(), "invent")?, "fav")?, "30")?))
            {
                c.set(
                    me.clone(),
                    "magicWeapon",
                    c.get(me.clone(), "currentWeapon")?,
                )?;
            }
            c.call(c.get(me.clone(), "currentWeapon")?, "addVisual", vec![])?;
            c.call(c.get(me.clone(), "currentWeapon")?, "setNull", vec![])?;
            c.call(
                c.get(me.clone(), "currentWeapon")?,
                "setPers",
                vec![me.clone(), c.get(me.clone(), "pers")?],
            )?;
            c.call(me.clone(), "weaponLevit", vec![])?;
        }
    }
    if get_bool(c, &me, "currentWeapon")? {
        c.set(
            me.clone(),
            "vision",
            c.get(c.get(me.clone(), "currentWeapon")?, "visionMult")?,
        )?;
    }
    c.call(
        c.get(c.get(c.class("World"), "w")?, "gui")?,
        "setWeapon",
        vec![],
    )?;
    Ok(U)
}
