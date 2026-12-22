use super::*;

// @as3 ported fe.unit.UnitPlayer.dropTeleObj | Rust implementation with shared game objects.
pub(super) fn unit_player_drop_tele_obj(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if get_bool(c, &me, "teleObj")? {
        if get_bool(c, &c.get(me.clone(), "teleObj")?, "vis")? {
            c.set(
                c.get(c.get(me.clone(), "teleObj")?, "vis")?,
                "filters",
                c.array(vec![]),
            )?;
            if get_bool(c, &c.get(me.clone(), "teleObj")?, "cTransform")? {
                c.set(
                    c.get(c.get(c.get(me.clone(), "teleObj")?, "vis")?, "transform")?,
                    "colorTransform",
                    c.get(c.get(me.clone(), "teleObj")?, "cTransform")?,
                )?;
            }
        }
        c.set(c.get(me.clone(), "teleObj")?, "levit", N(0.0))?;
        c.set(me.clone(), "teleObj", Null)?;
        c.call(
            c.get(c.get(c.class("World"), "w")?, "gui")?,
            "setMana",
            vec![],
        )?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitPlayer.lookInvis | Rust implementation with shared game objects.
pub(super) fn unit_player_look_invis(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let mut arg_2 = N(c.num(args.get(1).cloned().unwrap_or(N(-c.num(N(1.0))))));
    if c.equal(arg_2.clone(), N(-c.num(N(1.0)))) {
        arg_2 = N(c.num(c.get(c.get(me.clone(), "pers")?, "visiTrap")?));
    }
    if !c.equal(c.get(me.clone(), "loc")?, c.get(arg_1.clone(), "loc")?) {
        return Ok(B(false));
    }
    Ok(B(c.num(c.call(
        me.clone(),
        "look",
        vec![arg_1.clone(), B(false), arg_2.clone()],
    )?) > 0.0))
}

// @as3 ported fe.unit.UnitPlayer.setWeaponPos | Rust implementation with shared game objects.
pub(super) fn unit_player_set_weapon_pos(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(
        c.num(args.first().cloned().unwrap_or(N(0.0))),
    )));
    let mut local_p = Null;
    let local_tip = N(f64::from(to_i32(c.num(arg_1.clone()))));
    let mut _local_err = U;
    if c.equal(c.get(me.clone(), "weaponKrep")?, N(0.0)) {
        if (((get_num(c, &me, "storona")? > 0.0)
            && c.truth(c.bin(">", c.get(me.clone(), "celX")?, c.get(me.clone(), "X2")?)))
            || ((get_num(c, &me, "storona")? < 0.0)
                && c.truth(c.bin("<", c.get(me.clone(), "celX")?, c.get(me.clone(), "X1")?))))
        {
            c.set(
                me.clone(),
                "weaponX",
                c.bin(
                    "+",
                    c.get(me.clone(), "X")?,
                    N((get_num(c, &me, "scX")? * 1.0) * get_num(c, &me, "storona")?),
                ),
            )?;
        } else {
            c.set(me.clone(), "weaponX", c.get(me.clone(), "X")?)?;
        }
        if get_bool(c, &me, "isLaz")? {
            c.set(me.clone(), "weaponX", c.get(me.clone(), "X")?)?;
        }
        if (c.equal(
            c.get(
                c.call(
                    c.get(me.clone(), "loc")?,
                    "getAbsTile",
                    vec![c.get(me.clone(), "weaponX")?, c.get(me.clone(), "weaponY")?],
                )?,
                "phis",
            )?,
            N(1.0),
        ) || c.equal(
            c.get(
                c.call(
                    c.get(me.clone(), "loc")?,
                    "getAbsTile",
                    vec![
                        c.bin(
                            "+",
                            c.get(me.clone(), "weaponX")?,
                            N(get_num(c, &me, "storona")? * 15.0),
                        ),
                        c.get(me.clone(), "weaponY")?,
                    ],
                )?,
                "phis",
            )?,
            N(1.0),
        )) {
            c.set(me.clone(), "weaponX", c.get(me.clone(), "X")?)?;
        }
        if c.equal(local_tip.clone(), N(1.0)) {
            c.set(
                me.clone(),
                "weaponY",
                N(get_num(c, &me, "Y")? - (get_num(c, &me, "scY")? * 0.4)),
            )?;
        } else {
            c.set(
                me.clone(),
                "weaponY",
                N(get_num(c, &me, "Y")? - (get_num(c, &me, "scY")? * 0.7)),
            )?;
        }
        if (get_bool(c, &me, "stay")? && get_bool(c, &me, "weapUp")?) {
            if !c.equal(
                c.get(
                    c.call(
                        c.get(me.clone(), "loc")?,
                        "getTile",
                        vec![
                            N((get_num(c, &me, "weaponX")?
                                / get_num(c, &c.class("Tile"), "tileX")?)
                            .floor()),
                            N(((get_num(c, &me, "weaponY")? - 40.0)
                                / get_num(c, &c.class("Tile"), "tileY")?)
                            .floor()),
                        ],
                    )?,
                    "phis",
                )?,
                N(1.0),
            ) {
                {
                    let receiver = me.clone();
                    let field = "weaponY";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(receiver, field, c.bin("-", old, N(40.0)))?;
                }
            }
        }
    } else {
        c.call_super(
            me.clone(),
            "UnitPlayer",
            "setWeaponPos",
            vec![local_tip.clone()],
        )?;
    }
    if ((c.equal(c.get(me.clone(), "work")?, s("change"))
        && c.truth(c.bin(
            ">",
            c.get(me.clone(), "t_work")?,
            c.get(me.clone(), "changeWeaponTime3")?,
        )))
        && !c.equal(local_tip.clone(), N(5.0)))
    {
        c.set(me.clone(), "weaponX", c.get(me.clone(), "X")?)?;
        c.set(
            me.clone(),
            "weaponY",
            N(get_num(c, &me, "Y")? - (get_num(c, &me, "scY")? * 0.5)),
        )?;
    }
    match (|| -> Result<()> {
        local_p = c.create(
            "Point",
            vec![
                c.get(
                    c.get(
                        c.get(
                            c.get(
                                c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                                "head",
                            )?,
                            "morda",
                        )?,
                        "konec",
                    )?,
                    "x",
                )?,
                c.get(
                    c.get(
                        c.get(
                            c.get(
                                c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                                "head",
                            )?,
                            "morda",
                        )?,
                        "konec",
                    )?,
                    "y",
                )?,
            ],
        )?;
        local_p = c.call(
            c.get(
                c.get(
                    c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
                    "head",
                )?,
                "morda",
            )?,
            "localToGlobal",
            vec![local_p.clone()],
        )?;
        local_p = c.call(
            c.get(c.get(me.clone(), "vis")?, "parent")?,
            "globalToLocal",
            vec![local_p.clone()],
        )?;
        c.set(me.clone(), "magicX", c.get(local_p.clone(), "x")?)?;
        c.set(me.clone(), "magicY", c.get(local_p.clone(), "y")?)?;
        if c.equal(
            c.get(
                c.call(
                    c.get(me.clone(), "loc")?,
                    "getAbsTile",
                    vec![c.get(me.clone(), "magicX")?, c.get(me.clone(), "magicY")?],
                )?,
                "phis",
            )?,
            N(1.0),
        ) {
            if get_bool(c, &me, "isSit")? {
                c.set(me.clone(), "magicY", N(get_num(c, &me, "Y")? - 35.0))?;
            } else {
                c.set(me.clone(), "magicY", N(get_num(c, &me, "Y")? - 75.0))?;
            }
        }
        Ok(())
    })() {
        Ok(()) => {}
        Err(Flow::Error(message)) => {
            _local_err = S(message);
            c.set(me.clone(), "magicX", c.get(me.clone(), "X")?)?;
            c.set(
                me.clone(),
                "magicY",
                N(get_num(c, &me, "Y")? - (get_num(c, &me, "scY")? / 2.0)),
            )?;
        }
        Err(other) => return Err(other),
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitPlayer.anim | Rust implementation with shared game objects.
pub(super) fn unit_player_anim(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(args.first().cloned().unwrap_or(Null), "String");
    let arg_2 = B(c.truth(args.get(1).cloned().unwrap_or(B(false))));
    let mut value_3 = U;
    if (is_nullish(&arg_1) || c.equal(arg_1.clone(), s(""))) {
        c.set(me.clone(), "animOff", B(false))?;
        return Ok(U);
    }
    c.call(
        c.get(c.get(me.clone(), "vis")?, "osn")?,
        "gotoAndStop",
        vec![arg_1.clone()],
    )?;
    value_3 = c.get(
        c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
        "totalFrames",
    )?;
    if c.truth(arg_2.clone()) {
        c.set(me.clone(), "animOff", B(true))?;
        c.call(
            c.get(c.get(c.get(me.clone(), "vis")?, "osn")?, "body")?,
            "gotoAndStop",
            vec![value_3.clone()],
        )?;
    } else {
        c.set(me.clone(), "animOff", B(false))?;
        c.set(me.clone(), "work", arg_1.clone())?;
        c.set(me.clone(), "t_work", value_3.clone())?;
    }
    c.call(me.clone(), "otherVisual", vec![])?;
    Ok(U)
}

// @as3 ported fe.unit.UnitPlayer.sndStep | Rust implementation with shared game objects.
pub(super) fn unit_player_snd_step(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(c.num(arg(args, 0)))));
    let arg_2 = N(f64::from(to_i32(
        c.num(args.get(1).cloned().unwrap_or(N(0.0))),
    )));
    if (get_num(c, &me, "rat")? > 0.0) {
        return Ok(U);
    }
    c.call_super(
        me.clone(),
        "UnitPlayer",
        "sndStep",
        vec![arg_1.clone(), arg_2.clone()],
    )?;
    Ok(U)
}

// @as3 ported fe.unit.UnitPlayer.sndFall | Rust implementation with shared game objects.
pub(super) fn unit_player_snd_fall(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if (get_num(c, &me, "rat")? > 0.0) {
        return Ok(U);
    }
    c.call_super(me.clone(), "UnitPlayer", "sndFall", vec![])?;
    Ok(U)
}
