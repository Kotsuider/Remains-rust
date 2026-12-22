use super::*;

// @as3 ported fe.weapon.Bullet.setNull | Rust implementation with shared game objects.
pub(super) fn bullet_set_null(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call(c.get(me.clone(), "loc")?, "remObj", vec![me.clone()])?;
    Ok(U)
}

// @as3 ported fe.weapon.Bullet.err | Rust implementation with shared game objects.
pub(super) fn bullet_err(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if get_bool(c, &me, "loc")? {
        c.call(c.get(me.clone(), "loc")?, "remObj", vec![me.clone()])?;
    }
    Ok(c.coerce(
        c.bin(
            "+",
            c.bin(
                "+",
                c.bin(
                    "+",
                    s("Error bullet "),
                    if get_bool(c, &me, "owner")? {
                        c.get(c.get(me.clone(), "owner")?, "nazv")?
                    } else {
                        s("???")
                    },
                ),
                s(" "),
            ),
            if get_bool(c, &me, "weap")? {
                c.get(c.get(me.clone(), "weap")?, "nazv")?
            } else {
                s("???")
            },
        ),
        "String",
    ))
}

// @as3 ported fe.weapon.MagSymbol.setNull | Rust implementation with shared game objects.
pub(super) fn mag_symbol_set_null(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call(c.get(me.clone(), "loc")?, "remObj", vec![me.clone()])?;
    Ok(U)
}

// @as3 ported fe.weapon.MagSymbol.err | Rust implementation with shared game objects.
pub(super) fn mag_symbol_err(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if get_bool(c, &me, "loc")? {
        c.call(c.get(me.clone(), "loc")?, "remObj", vec![me.clone()])?;
    }
    Ok(c.coerce(Null, "String"))
}

// @as3 ported fe.weapon.Trasser.trass | Rust implementation with shared game objects.
pub(super) fn trasser_trass(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let mut value_3 = U;
    let mut value_4 = U;
    let mut value_2 = U;
    c.set(me.clone(), "sled", c.array(vec![]))?;
    c.set(me.clone(), "X", c.get(me.clone(), "begx")?)?;
    c.set(me.clone(), "Y", c.get(me.clone(), "begy")?)?;
    c.set(me.clone(), "dx", c.get(me.clone(), "begdx")?)?;
    c.set(me.clone(), "dy", c.get(me.clone(), "begdy")?)?;
    c.set(me.clone(), "vse", c.set(me.clone(), "stay", B(false))?)?;
    c.call(arg_1.clone(), "clear", vec![])?;
    c.call(arg_1.clone(), "lineStyle", vec![N(5.0), N(65433.0), N(0.5)])?;
    c.call(
        arg_1.clone(),
        "moveTo",
        vec![c.get(me.clone(), "X")?, c.get(me.clone(), "Y")?],
    )?;
    value_2 = N(0.0);
    while c.truth(c.bin("<", value_2.clone(), c.get(me.clone(), "liv")?)) {
        c.tick()?;
        {
            let receiver = me.clone();
            let field = "dy";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("+", old, c.get(me.clone(), "ddy")?))?;
        }
        {
            let receiver = me.clone();
            let field = "dx";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("+", old, c.get(me.clone(), "ddx")?))?;
        }
        if get_bool(c, &me, "stay")? {
            if (get_num(c, &me, "dx")? > 1.0) {
                {
                    let receiver = me.clone();
                    let field = "dx";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(
                        receiver,
                        field,
                        c.bin("-", old, c.get(me.clone(), "brake")?),
                    )?;
                }
            } else {
                if c.truth(c.bin("<", c.get(me.clone(), "dx")?, N(-c.num(N(1.0))))) {
                    {
                        let receiver = me.clone();
                        let field = "dx";
                        let old = c.get(receiver.clone(), field)?;
                        c.set(
                            receiver,
                            field,
                            c.bin("+", old, c.get(me.clone(), "brake")?),
                        )?;
                    }
                } else {
                    c.set(me.clone(), "dx", N(0.0))?;
                }
            }
        }
        if (c.truth(c.bin(
            "<",
            N((get_num(c, &me, "dx")?).abs()),
            c.get(c.class("World"), "maxdelta")?,
        )) && c.truth(c.bin(
            "<",
            N((get_num(c, &me, "dy")?).abs()),
            c.get(c.class("World"), "maxdelta")?,
        ))) {
            c.call(me.clone(), "run", vec![])?;
        } else {
            value_3 = c.bin(
                "+",
                N((c.num(c.call(
                    c.class("Math"),
                    "max",
                    vec![
                        N((get_num(c, &me, "dx")?).abs()),
                        N((get_num(c, &me, "dy")?).abs()),
                    ],
                )?) / get_num(c, &c.class("World"), "maxdelta")?)
                .floor()),
                N(1.0),
            );
            value_4 = N(0.0);
            while (c.truth(c.bin("<", value_4.clone(), value_3.clone()))
                && !(get_bool(c, &me, "vse")?))
            {
                c.tick()?;
                c.call(me.clone(), "run", vec![value_3.clone()])?;
                value_4 = c.bin("+", value_4.clone(), N(1.0));
            }
        }
        c.call(
            arg_1.clone(),
            "lineTo",
            vec![c.get(me.clone(), "X")?, c.get(me.clone(), "Y")?],
        )?;
        c.call(
            c.get(me.clone(), "sled")?,
            "push",
            vec![c.object(&[
                ("x", c.get(me.clone(), "X")?),
                ("y", c.get(me.clone(), "Y")?),
            ])],
        )?;
        if get_bool(c, &me, "vse")? {
            break;
        }
        value_2 = c.bin("+", value_2.clone(), N(1.0));
    }
    Ok(U)
}

// @as3 ported fe.weapon.WClub.addVisual | Rust implementation with shared game objects.
pub(super) fn w_club_add_visual(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call_super(me.clone(), "WClub", "addVisual", vec![])?;
    if get_bool(c, &me, "visvzz")? {
        c.call(
            c.get(
                c.get(c.get(c.get(c.class("World"), "w")?, "grafon")?, "visObjs")?,
                &c.text(c.get(me.clone(), "sloy")?),
            )?,
            "addChild",
            vec![c.get(me.clone(), "visvzz")?],
        )?;
    }
    Ok(U)
}

// @as3 ported fe.weapon.WClub.remVisual | Rust implementation with shared game objects.
pub(super) fn w_club_rem_visual(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call_super(me.clone(), "WClub", "remVisual", vec![])?;
    if (get_bool(c, &me, "visvzz")? && get_bool(c, &c.get(me.clone(), "visvzz")?, "parent")?) {
        c.call(
            c.get(c.get(me.clone(), "visvzz")?, "parent")?,
            "removeChild",
            vec![c.get(me.clone(), "visvzz")?],
        )?;
    }
    Ok(U)
}

// @as3 ported fe.weapon.WClub.weaponAttack | Rust implementation with shared game objects.
pub(super) fn w_club_weapon_attack(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.set(me.clone(), "powerMult", N(1.0))?;
    if (get_num(c, &me, "t_attack")? <= 0.0) {
        c.call(me.clone(), "setBullet", vec![c.get(me.clone(), "b")?])?;
        c.set(
            me.clone(),
            "rapid_act",
            c.call(me.clone(), "resultRapid", vec![c.get(me.clone(), "rapid")?])?,
        )?;
        if get_bool(
            c,
            &c.call(
                c.get(me.clone(), "loc")?,
                "getAbsTile",
                vec![c.get(me.clone(), "X")?, c.get(me.clone(), "Y")?],
            )?,
            "water",
        )? {
            {
                let receiver = me.clone();
                let field = "rapid_act";
                let old = c.get(receiver.clone(), field)?;
                c.set(receiver, field, c.bin("*", old, N(2.0)))?;
            }
        }
        c.set(
            c.get(me.clone(), "visvzz")?,
            "alpha",
            c.call(
                c.class("Math"),
                "min",
                vec![N(10.0 / get_num(c, &me, "rapid_act")?), N(1.0)],
            )?,
        )?;
        c.set(me.clone(), "t_attack", c.get(me.clone(), "rapid_act")?)?;
        c.call(me.clone(), "shoot", vec![])?;
        if get_bool(c, &me, "combinat")? {
            c.set(
                me.clone(),
                "t_combo",
                c.bin("+", c.get(me.clone(), "rapid_act")?, N(20.0)),
            )?;
            {
                let receiver = me.clone();
                let field = "combo";
                let old = c.get(receiver.clone(), field)?;
                c.set(receiver, field, c.bin("+", old, N(1.0)))?;
            }
            if (get_num(c, &me, "combo")? >= 4.0) {
                c.set(me.clone(), "powerMult", N(2.0))?;
                c.set(
                    c.get(me.clone(), "b")?,
                    "damage",
                    N(get_num(c, &me, "curDam")? * get_num(c, &me, "powerMult")?),
                )?;
                c.set(
                    c.get(me.clone(), "b")?,
                    "otbros",
                    N(
                        ((get_num(c, &me, "otbros")? * get_num(c, &me, "otbrosMult")?)
                            * get_num(c, &me, "powerMult")?),
                    ),
                )?;
                c.set(me.clone(), "combo", N(0.0))?;
            }
        }
    } else {
        if (get_num(c, &me, "t_attack")? > 10.0) {
            c.set(me.clone(), "combo", N(0.0))?;
        }
    }
    Ok(U)
}

// @as3 ported fe.weapon.WClub.crash | Rust implementation with shared game objects.
pub(super) fn w_club_crash(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(
        c.num(args.first().cloned().unwrap_or(N(1.0))),
    )));
    if get_bool(c, &c.get(me.clone(), "owner")?, "player")? {
        if (!(get_bool(c, &c.get(me.clone(), "loc")?, "train")?)
            && !(get_bool(c, &c.get(c.class("World"), "w")?, "alicorn")?))
        {
            {
                let receiver = me.clone();
                let field = "hp";
                let old = c.get(receiver.clone(), field)?;
                c.set(
                    receiver,
                    field,
                    c.bin(
                        "-",
                        old,
                        c.bin("+", arg_1.clone(), c.get(me.clone(), "ammoHP")?),
                    ),
                )?;
            }
        }
        if (get_num(c, &me, "hp")? < 0.0) {
            c.set(me.clone(), "hp", N(0.0))?;
        }
        c.call(
            c.get(c.get(c.class("World"), "w")?, "gui")?,
            "setWeapon",
            vec![],
        )?;
    }
    if (get_num(c, &me, "otbros")? > 5.0) {
        c.call(
            c.get(c.class("World"), "w")?,
            "quake",
            vec![
                N(
                    ((get_num(c, &me, "otbros")? * get_num(c, &c.get(me.clone(), "b")?, "dx")?)
                        / get_num(c, &c.get(me.clone(), "b")?, "vel")?),
                ),
                N(
                    ((get_num(c, &me, "otbros")? * get_num(c, &c.get(me.clone(), "b")?, "dy")?)
                        / get_num(c, &c.get(me.clone(), "b")?, "vel")?),
                ),
            ],
        )?;
    }
    if (c.equal(c.get(me.clone(), "mtip")?, N(0.0)) || c.equal(c.get(me.clone(), "mtip")?, N(1.0)))
    {
        c.set(
            me.clone(),
            "quakeX",
            N(
                (-c.num(c.get(me.clone(), "otbros")?)
                    * get_num(c, &c.get(me.clone(), "b")?, "dx")?)
                    / get_num(c, &c.get(me.clone(), "b")?, "vel")?,
            ),
        )?;
        c.set(
            me.clone(),
            "quakeY",
            N(
                (-c.num(c.get(me.clone(), "otbros")?)
                    * get_num(c, &c.get(me.clone(), "b")?, "dy")?)
                    / get_num(c, &c.get(me.clone(), "b")?, "vel")?,
            ),
        )?;
    } else {
        c.set(
            me.clone(),
            "quakeX",
            N((c.random() * get_num(c, &me, "otbros")?) * 2.0),
        )?;
        c.set(
            me.clone(),
            "quakeY",
            N((c.random() * get_num(c, &me, "otbros")?) * 2.0),
        )?;
    }
    Ok(U)
}

// @as3 ported fe.weapon.WThrow.setNull | Rust implementation with shared game objects.
pub(super) fn w_throw_set_null(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call_super(me.clone(), "WThrow", "setNull", vec![])?;
    Ok(U)
}

// @as3 ported fe.weapon.Weapon.setPers | Rust implementation with shared game objects.
pub(super) fn weapon_set_pers(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_2 = arg(args, 1);
    let mut value_4 = U;
    let mut value_3 = U;
    c.set(
        me.clone(),
        "weaponSkill",
        c.get(
            c.get(arg_2.clone(), "weaponSkills")?,
            &c.text(c.get(me.clone(), "skill")?),
        )?,
    )?;
    if (get_num(c, &arg_2, "desintegr")? > 0.0) {
        c.set(me.clone(), "desintegr", c.get(arg_2.clone(), "desintegr")?)?;
    }
    if !c.equal(c.get(me.clone(), "tip")?, N(5.0)) {
        c.set(me.clone(), "drotMult", c.get(arg_2.clone(), "drotMult")?)?;
    }
    c.set(
        me.clone(),
        "reloadMult",
        c.get(arg_2.clone(), "reloadMult")?,
    )?;
    c.set(me.clone(), "precMult", c.get(arg_2.clone(), "allPrecMult")?)?;
    c.set(
        me.clone(),
        "recoilMult",
        c.get(arg_2.clone(), "recoilMult")?,
    )?;
    c.set(me.clone(), "consMult", N(1.0))?;
    c.set(me.clone(), "damMult", c.get(arg_2.clone(), "allDamMult")?)?;
    if ((c.equal(c.get(me.clone(), "skill")?, N(2.0))
        || c.equal(c.get(me.clone(), "skill")?, N(3.0)))
        || c.equal(c.get(me.clone(), "skill")?, N(4.0)))
    {
        {
            let receiver = me.clone();
            let field = "damMult";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin("*", old, c.get(arg_2.clone(), "gunsDamMult")?),
            )?;
        }
    }
    value_3 = N(get_num(c, &me, "lvl")?
        - c.num(c.call(
            arg_2.clone(),
            "getWeapLevel",
            vec![c.get(me.clone(), "skill")?],
        )?));
    if (c.num(value_3.clone()) < 0.0) {
        c.set(
            me.clone(),
            "skillPlusDam",
            N(1.0 - (c.num(value_3.clone()) * 0.1)),
        )?;
    } else {
        c.set(me.clone(), "skillPlusDam", N(1.0))?;
    }
    c.set(me.clone(), "speedMult", N(1.0))?;
    c.set(me.clone(), "damAdd", N(0.0))?;
    c.set(me.clone(), "pierAdd", N(0.0))?;
    c.set(me.clone(), "critchAdd", N(0.0))?;
    c.set(me.clone(), "otbrosMult", N(1.0))?;
    c.set(me.clone(), "devMult", N(1.0))?;
    for item in c.items(c.get(c.class("Weapon"), "weaponPerks")?, true)? {
        value_4 = c.coerce(item, "*");
        if get_bool(c, &c.get(me.clone(), "opt")?, &c.text(value_4.clone()))? {
            if c.truth(c.call(
                arg_2.clone(),
                "hasOwnProperty",
                vec![c.bin("+", value_4.clone(), s("Prec"))],
            )?) {
                {
                    let receiver = me.clone();
                    let field = "precMult";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(
                        receiver,
                        field,
                        c.bin(
                            "*",
                            old,
                            c.get(
                                arg_2.clone(),
                                &c.text(c.bin("+", value_4.clone(), s("Prec"))),
                            )?,
                        ),
                    )?;
                }
            }
            if c.truth(c.call(
                arg_2.clone(),
                "hasOwnProperty",
                vec![c.bin("+", value_4.clone(), s("Cons"))],
            )?) {
                {
                    let receiver = me.clone();
                    let field = "consMult";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(
                        receiver,
                        field,
                        c.bin(
                            "*",
                            old,
                            c.get(
                                arg_2.clone(),
                                &c.text(c.bin("+", value_4.clone(), s("Cons"))),
                            )?,
                        ),
                    )?;
                }
            }
            if c.truth(c.call(
                arg_2.clone(),
                "hasOwnProperty",
                vec![c.bin("+", value_4.clone(), s("Dam"))],
            )?) {
                {
                    let receiver = me.clone();
                    let field = "damMult";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(
                        receiver,
                        field,
                        c.bin(
                            "*",
                            old,
                            c.get(
                                arg_2.clone(),
                                &c.text(c.bin("+", value_4.clone(), s("Dam"))),
                            )?,
                        ),
                    )?;
                }
            }
            if c.truth(c.call(
                arg_2.clone(),
                "hasOwnProperty",
                vec![c.bin("+", value_4.clone(), s("Speed"))],
            )?) {
                {
                    let receiver = me.clone();
                    let field = "speedMult";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(
                        receiver,
                        field,
                        c.bin(
                            "*",
                            old,
                            c.get(
                                arg_2.clone(),
                                &c.text(c.bin("+", value_4.clone(), s("Speed"))),
                            )?,
                        ),
                    )?;
                }
            }
            if c.truth(c.call(
                arg_2.clone(),
                "hasOwnProperty",
                vec![c.bin("+", value_4.clone(), s("Det"))],
            )?) {
                {
                    let receiver = me.clone();
                    let field = "damAdd";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(
                        receiver,
                        field,
                        c.bin(
                            "+",
                            old,
                            c.get(
                                arg_2.clone(),
                                &c.text(c.bin("+", value_4.clone(), s("Det"))),
                            )?,
                        ),
                    )?;
                }
            }
            if c.truth(c.call(
                arg_2.clone(),
                "hasOwnProperty",
                vec![c.bin("+", value_4.clone(), s("Pier"))],
            )?) {
                {
                    let receiver = me.clone();
                    let field = "pierAdd";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(
                        receiver,
                        field,
                        c.bin(
                            "+",
                            old,
                            c.get(
                                arg_2.clone(),
                                &c.text(c.bin("+", value_4.clone(), s("Pier"))),
                            )?,
                        ),
                    )?;
                }
            }
            if c.truth(c.call(
                arg_2.clone(),
                "hasOwnProperty",
                vec![c.bin("+", value_4.clone(), s("Critch"))],
            )?) {
                {
                    let receiver = me.clone();
                    let field = "critchAdd";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(
                        receiver,
                        field,
                        c.bin(
                            "+",
                            old,
                            c.get(
                                arg_2.clone(),
                                &c.text(c.bin("+", value_4.clone(), s("Critch"))),
                            )?,
                        ),
                    )?;
                }
            }
            if c.truth(c.call(
                arg_2.clone(),
                "hasOwnProperty",
                vec![c.bin("+", value_4.clone(), s("Knock"))],
            )?) {
                {
                    let receiver = me.clone();
                    let field = "otbrosMult";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(
                        receiver,
                        field,
                        c.bin(
                            "*",
                            old,
                            c.get(
                                arg_2.clone(),
                                &c.text(c.bin("+", value_4.clone(), s("Knock"))),
                            )?,
                        ),
                    )?;
                }
            }
            if c.truth(c.call(
                arg_2.clone(),
                "hasOwnProperty",
                vec![c.bin("+", value_4.clone(), s("Dev"))],
            )?) {
                {
                    let receiver = me.clone();
                    let field = "devMult";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(
                        receiver,
                        field,
                        c.bin(
                            "*",
                            old,
                            c.get(
                                arg_2.clone(),
                                &c.text(c.bin("+", value_4.clone(), s("Dev"))),
                            )?,
                        ),
                    )?;
                }
            }
            if c.truth(c.call(
                arg_2.clone(),
                "hasOwnProperty",
                vec![c.bin("+", value_4.clone(), s("Stun"))],
            )?) {
                c.set(me.clone(), "dopEffect", s("stun"))?;
                c.set(
                    me.clone(),
                    "dopDamage",
                    c.get(
                        arg_2.clone(),
                        &c.text(c.bin("+", value_4.clone(), s("Stun"))),
                    )?,
                )?;
                c.set(me.clone(), "dopCh", N(1.0))?;
            }
        }
    }
    c.set(me.clone(), "absPierRnd", c.get(arg_2.clone(), "modTarget")?)?;
    c.set(
        me.clone(),
        "explRadMult",
        c.get(arg_2.clone(), "explRadMult")?,
    )?;
    Ok(U)
}

// @as3 ported fe.weapon.Weapon.isLine | Rust implementation with shared game objects.
pub(super) fn weapon_is_line(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(c.num(arg(args, 0)));
    let arg_2 = N(c.num(arg(args, 1)));
    if get_bool(c, &me, "checkLine")? {
        return Ok(B(c.truth(c.call(
            c.get(c.get(me.clone(), "owner")?, "loc")?,
            "isLine",
            vec![
                c.get(me.clone(), "X")?,
                c.get(me.clone(), "Y")?,
                arg_1.clone(),
                arg_2.clone(),
            ],
        )?)));
    }
    Ok(B(true))
}

// @as3 ported fe.weapon.Weapon.setAmmo | Rust implementation with shared game objects.
pub(super) fn weapon_set_ammo(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let ammo = c.coerce(args.first().cloned().unwrap_or(Null), "String");
    let mut xml = args.get(1).cloned().unwrap_or(Null);
    if !is_nullish(&ammo) {
        c.set(me.clone(), "ammo", ammo.clone())?;
    }
    if is_nullish(&xml) {
        xml = c.get(
            c.get(
                c.get(c.get(c.get(c.class("World"), "w")?, "invent")?, "items")?,
                &c.text(c.get(me.clone(), "ammo")?),
            )?,
            "xml",
        )?;
        if ((get_bool(c, &me, "owner")? && get_bool(c, &c.get(me.clone(), "owner")?, "player")?)
            && get_bool(c, &c.get(c.class("World"), "w")?, "gui")?)
        {
            c.call(
                c.get(c.get(c.class("World"), "w")?, "gui")?,
                "setWeapon",
                vec![],
            )?;
        }
    }
    if is_nullish(&xml) {
        c.global(
            "trace",
            vec![s("Неправильный патрон"), c.get(me.clone(), "ammo")?],
        )?;
        return Ok(U);
    }
    for (attribute, field, default) in [
        ("@pier", "ammoPier", 0.),
        ("@armor", "ammoArmor", 1.),
        ("@damage", "ammoDamage", 1.),
        ("@probiv", "ammoProbiv", 0.),
        ("@knock", "ammoOtbros", 1.),
        ("@prec", "ammoPrec", 1.),
        ("@det", "ammoHP", 0.),
        ("@fire", "ammoFire", 0.),
        ("@tipdam", "ammoMod", -1.),
    ] {
        let attr = c.get(xml.clone(), attribute)?;
        let present = c.truth(c.call(attr.clone(), "length", vec![])?);
        c.set(me.clone(), field, if present { attr } else { N(default) })?;
    }
    Ok(U)
}
