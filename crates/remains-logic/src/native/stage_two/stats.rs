use super::*;

// @as3 ported fe.unit.Pers.save | Rust implementation with shared game objects.
pub(super) fn pers_save(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_2 = U;
    let mut value_3 = U;
    let mut value_4 = U;
    let value_1 = c.object(&[]);
    c.set(value_1.clone(), "skills", c.array(vec![]))?;
    c.set(value_1.clone(), "perks", c.array(vec![]))?;
    c.set(value_1.clone(), "addictions", c.array(vec![]))?;
    for item in c.items(c.get(me.clone(), "skills")?, false)? {
        value_2 = c.coerce(item, "*");
        c.set(
            c.get(value_1.clone(), "skills")?,
            &c.text(value_2.clone()),
            c.get(c.get(me.clone(), "skills")?, &c.text(value_2.clone()))?,
        )?;
    }
    for item in c.items(c.get(me.clone(), "perks")?, false)? {
        value_3 = c.coerce(item, "*");
        c.set(
            c.get(value_1.clone(), "perks")?,
            &c.text(value_3.clone()),
            c.get(c.get(me.clone(), "perks")?, &c.text(value_3.clone()))?,
        )?;
    }
    for item in c.items(c.get(me.clone(), "addictions")?, false)? {
        value_4 = c.coerce(item, "*");
        c.set(
            c.get(value_1.clone(), "addictions")?,
            &c.text(value_4.clone()),
            c.get(c.get(me.clone(), "addictions")?, &c.text(value_4.clone()))?,
        )?;
    }
    c.set(value_1.clone(), "dead", c.get(me.clone(), "dead")?)?;
    c.set(value_1.clone(), "level", c.get(me.clone(), "level")?)?;
    c.set(value_1.clone(), "xp", c.get(me.clone(), "xpCur")?)?;
    c.set(value_1.clone(), "xpVer", c.get(me.clone(), "xpCurVer")?)?;
    c.set(value_1.clone(), "xpDelta", c.get(me.clone(), "xpDelta")?)?;
    c.set(
        value_1.clone(),
        "levelSkAdd",
        c.get(c.class("Pers"), "levelSkAdd")?,
    )?;
    c.set(
        value_1.clone(),
        "skillPoint",
        c.get(me.clone(), "skillPoint")?,
    )?;
    c.set(
        value_1.clone(),
        "perkPoint",
        c.get(me.clone(), "perkPoint")?,
    )?;
    c.set(
        value_1.clone(),
        "perkPointExtra",
        c.get(me.clone(), "perkPointExtra")?,
    )?;
    c.set(value_1.clone(), "rndpump", c.get(me.clone(), "rndpump")?)?;
    c.set(value_1.clone(), "hardcore", c.get(me.clone(), "hardcore")?)?;
    c.set(
        value_1.clone(),
        "headHP",
        N(get_num(c, &me, "headHP")? / get_num(c, &me, "inMaxHP")?),
    )?;
    c.set(
        value_1.clone(),
        "torsHP",
        N(get_num(c, &me, "torsHP")? / get_num(c, &me, "inMaxHP")?),
    )?;
    c.set(
        value_1.clone(),
        "legsHP",
        N(get_num(c, &me, "legsHP")? / get_num(c, &me, "inMaxHP")?),
    )?;
    c.set(
        value_1.clone(),
        "bloodHP",
        N(get_num(c, &me, "bloodHP")? / get_num(c, &me, "inMaxHP")?),
    )?;
    c.set(
        value_1.clone(),
        "manaHP",
        N(get_num(c, &me, "manaHP")? / get_num(c, &me, "inMaxMana")?),
    )?;
    c.set(value_1.clone(), "persName", c.get(me.clone(), "persName")?)?;
    c.set(value_1.clone(), "cp", c.get(me.clone(), "currentCPCode")?)?;
    c.set(value_1.clone(), "prevcp", c.get(me.clone(), "prevCPCode")?)?;
    c.set(value_1.clone(), "rep", c.get(me.clone(), "rep")?)?;
    c.set(
        value_1.clone(),
        "alicorn",
        c.get(c.get(c.class("World"), "w")?, "alicorn")?,
    )?;
    c.set(
        value_1.clone(),
        "pet",
        c.get(c.get(me.clone(), "gg")?, "currentPet")?,
    )?;
    c.call(me.clone(), "setRoboowl", vec![])?;
    c.set(value_1.clone(), "owlhp", c.get(me.clone(), "owlhpProc")?)?;
    Ok(value_1.clone())
}

// @as3 ported fe.unit.Pers.getWeapLevel | Rust implementation with shared game objects.
pub(super) fn pers_get_weap_level(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let category = super::super::arg_i32(c, args, 0, 0);
    let skill = match category {
        1 => "melee",
        2 => "smallguns",
        3 => "repair",
        4 => "energy",
        5 => "explosives",
        6 => "magic",
        7 => "tele",
        _ => return Ok(N(100.0)),
    };
    let rank = c.get(c.get(me.clone(), "skills")?, skill)?;
    c.call(me, "getSkLevel", vec![rank])
}

// @as3 ported fe.unit.Pers.getSkillLevel | Rust implementation with shared game objects.
pub(super) fn pers_get_skill_level(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let skills = c.get(me.clone(), "skills")?;
    let skill = c.get(skills, &c.text(arg(args, 0)))?;
    if is_nullish(&skill) {
        return Ok(N(0.0));
    }
    c.call(me, "getSkLevel", vec![skill])
}

// @as3 ported fe.unit.Pers.setForcLevel | Rust implementation with shared game objects.
pub(super) fn pers_set_forc_level(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(c.num(arg(args, 0)))));
    c.global("trace", vec![s("Установлен уровень"), arg_1.clone()])?;
    c.set(me.clone(), "level", arg_1.clone())?;
    c.set(
        me.clone(),
        "xpPrev",
        c.set(
            me.clone(),
            "xpCur",
            c.call(
                me.clone(),
                "xpProgress",
                vec![N(c.num(arg_1.clone()) - 1.0)],
            )?,
        )?,
    )?;
    c.set(
        me.clone(),
        "xpNext",
        c.call(me.clone(), "xpProgress", vec![arg_1.clone()])?,
    )?;
    Ok(U)
}

// @as3 ported fe.unit.Pers.recalcXP | Rust implementation with shared game objects.
pub(super) fn pers_recalc_xp(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_1 = N(f64::from(to_i32(c.num(N(0.0)))));
    if c.equal(c.get(me.clone(), "xpVer")?, N(0.0)) {
        value_1 = N(f64::from(to_i32(c.num(N(c.num(c.call(
            me.clone(),
            "xpProgress",
            vec![N(get_num(c, &me, "level")? - 1.0)],
        )?) - c.num(c.call(
            me.clone(),
            "xpProgress06",
            vec![N(get_num(c, &me, "level")? - 1.0)],
        )?))))));
        c.global(
            "trace",
            vec![
                s("Формулы расчёта опыта разных версий, разница:"),
                value_1.clone(),
            ],
        )?;
        {
            let receiver = me.clone();
            let field = "xpCur";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("+", old, value_1.clone()))?;
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.Pers.perkPoss | Rust implementation with shared game objects.
pub(super) fn pers_perk_poss(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "String");
    let arg_2 = args.get(1).cloned().unwrap_or(Null);
    let mut local_req = U;
    let mut local_reqlevel = N(f64::from(to_i32(c.num(N(0.0)))));
    let local_nid = c.coerce(arg_1.clone(), "String");
    let mut local_dp = arg_2.clone();
    if is_nullish(&local_dp) {
        local_dp = c.get(
            c.select(
                c.get(c.get(c.class("AllData"), "d")?, "perk")?,
                |candidate| {
                    Ok(c.truth(B(
                        c.equal(c.get(candidate.clone(), "@id")?, local_nid.clone())
                    )))
                },
            )?,
            &c.text(N(0.0)),
        )?;
    }
    if is_nullish(&local_dp) {
        return Ok(N(f64::from(to_i32(c.num(N(-c.num(N(1.0))))))));
    }
    let mut local_numb = c.get(c.get(me.clone(), "perks")?, &c.text(local_nid.clone()))?;
    if is_nullish(&local_numb) {
        local_numb = N(0.0);
    }
    let mut local_maxlvl = N(1.0);
    if c.truth(c.call(c.get(local_dp.clone(), "@lvl")?, "length", vec![])?) {
        local_maxlvl = c.get(local_dp.clone(), "@lvl")?;
    }
    if c.truth(c.bin(">=", local_numb.clone(), local_maxlvl.clone())) {
        return Ok(N(f64::from(to_i32(c.num(N(-c.num(N(1.0))))))));
    }
    let mut local_ok = N(f64::from(to_i32(c.num(N(1.0)))));
    if c.truth(c.call(c.get(local_dp.clone(), "req")?, "length", vec![])?) {
        for item in c.items(c.get(local_dp.clone(), "req")?, true)? {
            local_req = c.coerce(item, "*");
            local_reqlevel = N(f64::from(to_i32(c.num(N(1.0)))));
            if c.truth(c.call(c.get(local_req.clone(), "@lvl")?, "length", vec![])?) {
                local_reqlevel = N(f64::from(to_i32(
                    c.num(N(f64::from(to_i32(get_num(c, &local_req, "@lvl")?)))),
                )));
            }
            if ((c.num(local_numb.clone()) > 0.0)
                && c.truth(c.call(c.get(local_req.clone(), "@dlvl")?, "length", vec![])?))
            {
                local_reqlevel = N(f64::from(to_i32(c.num(c.bin(
                    "+",
                    local_reqlevel.clone(),
                    N(c.num(local_numb.clone()) * get_num(c, &local_req, "@dlvl")?),
                )))));
            }
            if c.equal(c.get(local_req.clone(), "@id")?, s("level")) {
                if c.truth(c.bin("<", c.get(me.clone(), "level")?, local_reqlevel.clone())) {
                    local_ok = N(f64::from(to_i32(c.num(N(0.0)))));
                }
            } else {
                if c.equal(c.get(local_req.clone(), "@id")?, s("guns")) {
                    if (c.truth(c.bin(
                        "<",
                        c.call(
                            me.clone(),
                            "getSkLevel",
                            vec![c.get(c.get(me.clone(), "skills")?, &c.text(s("smallguns")))?],
                        )?,
                        local_reqlevel.clone(),
                    )) && c.truth(c.bin(
                        "<",
                        c.call(
                            me.clone(),
                            "getSkLevel",
                            vec![c.get(c.get(me.clone(), "skills")?, &c.text(s("energy")))?],
                        )?,
                        local_reqlevel.clone(),
                    ))) {
                        local_ok = N(f64::from(to_i32(c.num(N(0.0)))));
                    }
                } else {
                    if c.truth(c.bin(
                        "<",
                        c.call(
                            me.clone(),
                            "getSkLevel",
                            vec![c.get(
                                c.get(me.clone(), "skills")?,
                                &c.text(c.get(local_req.clone(), "@id")?),
                            )?],
                        )?,
                        local_reqlevel.clone(),
                    )) {
                        local_ok = N(f64::from(to_i32(c.num(N(0.0)))));
                    }
                }
            }
        }
    }
    Ok(N(f64::from(to_i32(c.num(local_ok.clone())))))
}

// @as3 ported fe.unit.Pers.setSkillParam | Rust implementation with shared game objects.
pub(super) fn pers_set_skill_param(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let arg_2 = N(f64::from(to_i32(c.num(arg(args, 1)))));
    let arg_3 = N(f64::from(to_i32(
        c.num(args.get(2).cloned().unwrap_or(N(0.0))),
    )));
    let mut value_4 = U;
    let mut value_5 = N(f64::NAN);
    let mut value_6 = N(f64::from(to_i32(c.num(N(0.0)))));
    let mut value_7 = N(f64::NAN);
    for item in c.items(c.get(arg_1.clone(), "sk")?, true)? {
        value_4 = c.coerce(item, "*");
        value_7 = N(0.0);
        if c.truth(c.call(c.get(value_4.clone(), "@dop")?, "length", vec![])?) {
            value_6 = N(f64::from(to_i32(c.num(arg_3.clone()))));
        } else {
            value_6 = N(f64::from(to_i32(c.num(arg_2.clone()))));
        }
        if c.truth(c.call(c.get(value_4.clone(), "@v0")?, "length", vec![])?) {
            value_7 = N(get_num(c, &value_4, "@v0")?);
        } else {
            if (c.equal(c.get(value_4.clone(), "@ref")?, s("add"))
                || c.equal(c.get(value_4.clone(), "@tip")?, s("res")))
            {
                value_7 = N(0.0);
            } else {
                if c.equal(c.get(value_4.clone(), "@ref")?, s("mult")) {
                    value_7 = N(1.0);
                }
            }
        }
        if c.equal(value_6.clone(), N(0.0)) {
            value_5 = N(c.num(value_7.clone()));
        } else {
            if c.truth(c.call(c.get(value_4.clone(), "@vd")?, "length", vec![])?) {
                value_5 = N(c.num(c.bin(
                    "+",
                    value_7.clone(),
                    N(c.num(value_6.clone()) * get_num(c, &value_4, "@vd")?),
                )));
            } else {
                if c.truth(c.call(
                    c.call(
                        value_4.clone(),
                        "attribute",
                        vec![c.bin("+", s("v"), value_6.clone())],
                    )?,
                    "length",
                    vec![],
                )?) {
                    value_5 = N(c.num(c.call(
                        value_4.clone(),
                        "attribute",
                        vec![c.bin("+", s("v"), value_6.clone())],
                    )?));
                } else {
                    value_5 = N(get_num(c, &value_4, "@v1")?);
                }
            }
        }
        if c.equal(c.get(value_4.clone(), "@tip")?, s("weap")) {
            c.set(
                c.get(me.clone(), "weaponSkills")?,
                &c.text(c.get(value_4.clone(), "@id")?),
                value_5.clone(),
            )?;
        } else {
            if c.equal(c.get(value_4.clone(), "@tip")?, s("res")) {
                {
                    let receiver = c.get(c.get(me.clone(), "gg")?, "vulner")?;
                    let field = &c.text(c.get(value_4.clone(), "@id")?);
                    let old = c.get(receiver.clone(), field)?;
                    c.set(receiver, field, c.bin("-", old, value_5.clone()))?;
                }
                c.call(
                    me.clone(),
                    "setFactor",
                    vec![
                        c.get(value_4.clone(), "@id")?,
                        c.get(arg_1.clone(), "@id")?,
                        s("min"),
                        value_5.clone(),
                        c.get(
                            c.get(c.get(me.clone(), "gg")?, "vulner")?,
                            &c.text(c.get(value_4.clone(), "@id")?),
                        )?,
                    ],
                )?;
            } else {
                if c.equal(c.get(value_4.clone(), "@tip")?, s("m")) {
                    {
                        let receiver = me.clone();
                        let field = &c.text(c.get(value_4.clone(), "@id")?);
                        let old = c.get(receiver.clone(), field)?;
                        c.set(receiver, field, c.bin("+", old, value_5.clone()))?;
                    }
                } else {
                    if c.truth(c.call(
                        c.get(me.clone(), "gg")?,
                        "hasOwnProperty",
                        vec![c.get(value_4.clone(), "@id")?],
                    )?) {
                        c.call(
                            me.clone(),
                            "setBegFactor",
                            vec![
                                c.get(value_4.clone(), "@id")?,
                                c.get(
                                    c.get(me.clone(), "gg")?,
                                    &c.text(c.get(value_4.clone(), "@id")?),
                                )?,
                            ],
                        )?;
                        if c.equal(c.get(value_4.clone(), "@ref")?, s("add")) {
                            {
                                let receiver = c.get(me.clone(), "gg")?;
                                let field = &c.text(c.get(value_4.clone(), "@id")?);
                                let old = c.get(receiver.clone(), field)?;
                                c.set(receiver, field, c.bin("+", old, value_5.clone()))?;
                            }
                        } else {
                            if c.equal(c.get(value_4.clone(), "@ref")?, s("mult")) {
                                {
                                    let receiver = c.get(me.clone(), "gg")?;
                                    let field = &c.text(c.get(value_4.clone(), "@id")?);
                                    let old = c.get(receiver.clone(), field)?;
                                    c.set(receiver, field, c.bin("*", old, value_5.clone()))?;
                                }
                            } else {
                                c.set(
                                    c.get(me.clone(), "gg")?,
                                    &c.text(c.get(value_4.clone(), "@id")?),
                                    value_5.clone(),
                                )?;
                            }
                        }
                        c.call(
                            me.clone(),
                            "setFactor",
                            vec![
                                c.get(value_4.clone(), "@id")?,
                                c.get(arg_1.clone(), "@id")?,
                                c.get(value_4.clone(), "@ref")?,
                                value_5.clone(),
                                c.get(
                                    c.get(me.clone(), "gg")?,
                                    &c.text(c.get(value_4.clone(), "@id")?),
                                )?,
                            ],
                        )?;
                    } else {
                        if c.truth(c.call(
                            me.clone(),
                            "hasOwnProperty",
                            vec![c.get(value_4.clone(), "@id")?],
                        )?) {
                            c.call(
                                me.clone(),
                                "setBegFactor",
                                vec![
                                    c.get(value_4.clone(), "@id")?,
                                    c.get(me.clone(), &c.text(c.get(value_4.clone(), "@id")?))?,
                                ],
                            )?;
                            if c.equal(c.get(value_4.clone(), "@ref")?, s("add")) {
                                {
                                    let receiver = me.clone();
                                    let field = &c.text(c.get(value_4.clone(), "@id")?);
                                    let old = c.get(receiver.clone(), field)?;
                                    c.set(receiver, field, c.bin("+", old, value_5.clone()))?;
                                }
                            } else {
                                if c.equal(c.get(value_4.clone(), "@ref")?, s("mult")) {
                                    {
                                        let receiver = me.clone();
                                        let field = &c.text(c.get(value_4.clone(), "@id")?);
                                        let old = c.get(receiver.clone(), field)?;
                                        c.set(receiver, field, c.bin("*", old, value_5.clone()))?;
                                    }
                                } else {
                                    c.set(
                                        me.clone(),
                                        &c.text(c.get(value_4.clone(), "@id")?),
                                        value_5.clone(),
                                    )?;
                                }
                            }
                            c.call(
                                me.clone(),
                                "setFactor",
                                vec![
                                    c.get(value_4.clone(), "@id")?,
                                    c.get(arg_1.clone(), "@id")?,
                                    c.get(value_4.clone(), "@ref")?,
                                    value_5.clone(),
                                    c.get(me.clone(), &c.text(c.get(value_4.clone(), "@id")?))?,
                                ],
                            )?;
                        } else {
                            if c.equal(c.get(value_4.clone(), "@ref")?, s("add")) {
                                {
                                    let receiver = me.clone();
                                    let field = &c.text(c.get(value_4.clone(), "@id")?);
                                    let old = c.get(receiver.clone(), field)?;
                                    c.set(receiver, field, c.bin("+", old, value_5.clone()))?;
                                }
                            } else {
                                if c.equal(c.get(value_4.clone(), "@ref")?, s("mult")) {
                                    {
                                        let receiver = me.clone();
                                        let field = &c.text(c.get(value_4.clone(), "@id")?);
                                        let old = c.get(receiver.clone(), field)?;
                                        c.set(receiver, field, c.bin("*", old, value_5.clone()))?;
                                    }
                                } else {
                                    c.set(
                                        me.clone(),
                                        &c.text(c.get(value_4.clone(), "@id")?),
                                        value_5.clone(),
                                    )?;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.Pers.armorParameters | Rust implementation with shared game objects.
pub(super) fn pers_armor_parameters(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    if !c.equal(c.get(arg_1.clone(), "dexter")?, N(0.0)) {
        c.call(
            me.clone(),
            "setBegFactor",
            vec![s("dexter"), c.get(c.get(me.clone(), "gg")?, "dexter")?],
        )?;
        {
            let receiver = c.get(me.clone(), "gg")?;
            let field = "dexter";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin("+", old, c.get(arg_1.clone(), "dexter")?),
            )?;
        }
        {
            let receiver = c.get(me.clone(), "gg")?;
            let field = "dodgePlus";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin("+", old, c.get(arg_1.clone(), "dexter")?),
            )?;
        }
        c.call(
            me.clone(),
            "setFactor",
            vec![
                s("dexter"),
                c.get(arg_1.clone(), "id")?,
                s("add"),
                c.get(arg_1.clone(), "dexter")?,
                c.get(c.get(me.clone(), "gg")?, "dexter")?,
                s("a"),
            ],
        )?;
    }
    if !c.equal(c.get(arg_1.clone(), "crit")?, N(0.0)) {
        {
            let receiver = c.get(me.clone(), "gg")?;
            let field = "critCh";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin("+", old, c.get(arg_1.clone(), "crit")?),
            )?;
        }
    }
    c.set(c.get(me.clone(), "gg")?, "showObsInd", {
        let lhs = c.get(c.get(me.clone(), "gg")?, "showObsInd")?;
        if !c.truth(lhs.clone()) {
            c.get(arg_1.clone(), "showObsInd")?
        } else {
            lhs
        }
    })?;
    if !c.equal(c.get(arg_1.clone(), "sneak")?, N(1.0)) {
        c.call(
            me.clone(),
            "setBegFactor",
            vec![s("visiMult"), c.get(me.clone(), "visiMult")?],
        )?;
        {
            let receiver = me.clone();
            let field = "visiMult";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin("*", old, N(1.0 - get_num(c, &arg_1, "sneak")?)),
            )?;
        }
        c.call(
            me.clone(),
            "setFactor",
            vec![
                s("visiMult"),
                c.get(arg_1.clone(), "id")?,
                s("mult"),
                N(1.0 - get_num(c, &arg_1, "sneak")?),
                c.get(me.clone(), "visiMult")?,
                s("a"),
            ],
        )?;
    }
    if !c.equal(c.get(arg_1.clone(), "radVul")?, N(1.0)) {
        c.call(
            me.clone(),
            "setBegFactor",
            vec![s("radX"), c.get(c.get(me.clone(), "gg")?, "radX")?],
        )?;
        {
            let receiver = c.get(me.clone(), "gg")?;
            let field = "radX";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin("*", old, c.get(arg_1.clone(), "radVul")?),
            )?;
        }
        c.call(
            me.clone(),
            "setFactor",
            vec![
                s("radX"),
                c.get(arg_1.clone(), "id")?,
                s("mult"),
                c.get(arg_1.clone(), "radVul")?,
                c.get(c.get(me.clone(), "gg")?, "radX")?,
                s("a"),
            ],
        )?;
    }
    {
        let receiver = me.clone();
        let field = "h2oPlav";
        let old = c.get(receiver.clone(), field)?;
        c.set(
            receiver,
            field,
            c.bin("*", old, c.get(arg_1.clone(), "h2oMult")?),
        )?;
    }
    if !c.equal(c.get(arg_1.clone(), "meleeMult")?, N(1.0)) {
        c.call(
            me.clone(),
            "setBegFactor",
            vec![s("meleeDamMult"), c.get(me.clone(), "meleeDamMult")?],
        )?;
        {
            let receiver = me.clone();
            let field = "meleeDamMult";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin("*", old, c.get(arg_1.clone(), "meleeMult")?),
            )?;
        }
        c.call(
            me.clone(),
            "setFactor",
            vec![
                s("meleeDamMult"),
                c.get(arg_1.clone(), "id")?,
                s("mult"),
                c.get(arg_1.clone(), "meleeMult")?,
                c.get(me.clone(), "meleeDamMult")?,
                s("a"),
            ],
        )?;
    }
    if !c.equal(c.get(arg_1.clone(), "gunsMult")?, N(1.0)) {
        c.call(
            me.clone(),
            "setBegFactor",
            vec![s("gunsDamMult"), c.get(me.clone(), "gunsDamMult")?],
        )?;
        {
            let receiver = me.clone();
            let field = "gunsDamMult";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin("*", old, c.get(arg_1.clone(), "gunsMult")?),
            )?;
        }
        c.call(
            me.clone(),
            "setFactor",
            vec![
                s("gunsDamMult"),
                c.get(arg_1.clone(), "id")?,
                s("mult"),
                c.get(arg_1.clone(), "gunsMult")?,
                c.get(me.clone(), "gunsDamMult")?,
                s("a"),
            ],
        )?;
    }
    if !c.equal(c.get(arg_1.clone(), "magicMult")?, N(1.0)) {
        c.call(
            me.clone(),
            "setBegFactor",
            vec![s("throwForce"), c.get(me.clone(), "throwForce")?],
        )?;
        c.call(
            me.clone(),
            "setBegFactor",
            vec![s("spellsDamMult"), c.get(me.clone(), "spellsDamMult")?],
        )?;
        {
            let receiver = me.clone();
            let field = "throwForce";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin("*", old, c.get(arg_1.clone(), "magicMult")?),
            )?;
        }
        {
            let receiver = me.clone();
            let field = "spellsDamMult";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin("*", old, c.get(arg_1.clone(), "magicMult")?),
            )?;
        }
        c.call(
            me.clone(),
            "setFactor",
            vec![
                s("throwForce"),
                c.get(arg_1.clone(), "id")?,
                s("mult"),
                c.get(arg_1.clone(), "magicMult")?,
                c.get(me.clone(), "throwForce")?,
                s("a"),
            ],
        )?;
        c.call(
            me.clone(),
            "setFactor",
            vec![
                s("spellsDamMult"),
                c.get(arg_1.clone(), "id")?,
                s("mult"),
                c.get(arg_1.clone(), "magicMult")?,
                c.get(me.clone(), "spellsDamMult")?,
                s("a"),
            ],
        )?;
    }
    {
        let receiver = me.clone();
        let field = "dropTre";
        let old = c.get(receiver.clone(), field)?;
        c.set(
            receiver,
            field,
            c.bin("+", old, c.get(arg_1.clone(), "tre")?),
        )?;
    }
    if get_bool(c, &arg_1, "ableFly")? {
        c.set(me.clone(), "ableFly", N(1.0))?;
    }
    let mut value_2 = N(0.0);
    while c.truth(c.bin("<", value_2.clone(), c.get(c.class("Unit"), "kolVulners")?)) {
        c.tick()?;
        {
            let receiver = c.get(c.get(me.clone(), "gg")?, "vulner")?;
            let field = &c.text(value_2.clone());
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin(
                    "*",
                    old,
                    N(1.0
                        - get_num(
                            c,
                            &c.get(arg_1.clone(), "resist")?,
                            &c.text(value_2.clone()),
                        )?),
                ),
            )?;
        }
        c.call(
            me.clone(),
            "setFactor",
            vec![
                value_2.clone(),
                c.get(arg_1.clone(), "id")?,
                s("mult"),
                N(1.0
                    - get_num(
                        c,
                        &c.get(arg_1.clone(), "resist")?,
                        &c.text(value_2.clone()),
                    )?),
                c.get(
                    c.get(c.get(me.clone(), "gg")?, "vulner")?,
                    &c.text(value_2.clone()),
                )?,
                s("a"),
            ],
        )?;
        value_2 = c.bin("+", value_2.clone(), N(1.0));
    }
    if c.equal(c.get(arg_1.clone(), "id")?, s("socks")) {
        c.set(me.clone(), "socks", B(true))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.Pers.getLockPickTime | Rust implementation with shared game objects.
pub(super) fn pers_get_lock_pick_time(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(c.num(arg(args, 0)))));
    let arg_2 = N(f64::from(to_i32(c.num(arg(args, 1)))));
    let value_3 = c.call(me.clone(), "getLockTip", vec![arg_2.clone()])?;
    if c.truth(c.bin("<", arg_1.clone(), value_3.clone())) {
        return Ok(N(f64::from(to_i32(c.num(N(get_num(
            c,
            &me,
            "lockPickTime",
        )? * 0.6))))));
    }
    Ok(N(f64::from(to_i32(
        c.num(c.get(me.clone(), "lockPickTime")?),
    ))))
}
