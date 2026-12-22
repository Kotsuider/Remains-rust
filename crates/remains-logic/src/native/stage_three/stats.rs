use super::*;

// @as3 ported fe.unit.Pers.Pers | Rust implementation with shared game objects.
pub(super) fn pers_pers(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = args.first().cloned().unwrap_or(Null);
    let arg_2 = args.get(1).cloned().unwrap_or(Null);
    let mut local_ndif = U;
    let mut local_sk = U;
    let mut local_param = U;
    let mut local_ad = U;
    let mut local_pid = U;
    let local_load_obj = arg_1.clone();
    let local_opt = arg_2.clone();
    c.set(
        me.clone(),
        "weaponSkills",
        c.array(vec![
            N(1.0),
            N(1.0),
            N(1.0),
            N(1.0),
            N(1.0),
            N(1.0),
            N(1.0),
            N(1.0),
        ]),
    )?;
    c.set(
        me.clone(),
        "postSkTab",
        c.array(vec![
            N(5.0),
            N(11.0),
            N(18.0),
            N(26.0),
            N(35.0),
            N(45.0),
            N(56.0),
            N(68.0),
            N(82.0),
            N(100.0),
        ]),
    )?;
    c.set(me.clone(), "skill_ids", c.array(vec![]))?;
    c.set(me.clone(), "skills", c.array(vec![]))?;
    c.set(me.clone(), "addictions", c.array(vec![]))?;
    local_ndif = N(f64::from(to_i32(c.num(N(2.0)))));
    local_ndif = N(f64::from(to_i32(c.num(
        c.get(c.get(c.get(c.class("World"), "w")?, "game")?, "globalDif")?,
    ))));
    for item in c.items(c.get(c.get(c.class("AllData"), "d")?, "skill")?, true)? {
        local_sk = c.coerce(item, "*");
        c.call(
            c.get(me.clone(), "skill_ids")?,
            "push",
            vec![c.object(&[
                ("id", c.get(local_sk.clone(), "@id")?),
                ("sort", c.get(local_sk.clone(), "@sort")?),
                ("post", c.get(local_sk.clone(), "@post")?),
            ])],
        )?;
        if (is_nullish(&local_load_obj)
            || is_nullish(&c.get(
                c.get(local_load_obj.clone(), "skills")?,
                &c.text(c.get(local_sk.clone(), "@id")?),
            )?))
        {
            c.set(
                c.get(me.clone(), "skills")?,
                &c.text(c.get(local_sk.clone(), "@id")?),
                N(0.0),
            )?;
        } else {
            c.set(
                c.get(me.clone(), "skills")?,
                &c.text(c.get(local_sk.clone(), "@id")?),
                c.get(
                    c.get(local_load_obj.clone(), "skills")?,
                    &c.text(c.get(local_sk.clone(), "@id")?),
                )?,
            )?;
        }
    }
    c.call(me.clone(), "setGlobalDif", vec![local_ndif.clone()])?;
    c.call(
        c.get(me.clone(), "skill_ids")?,
        "sortOn",
        vec![s("sort"), c.get(c.class("Array"), "NUMERIC")?],
    )?;
    c.set(me.clone(), "headHP", c.get(me.clone(), "inMaxHP")?)?;
    c.set(me.clone(), "torsHP", c.get(me.clone(), "inMaxHP")?)?;
    c.set(me.clone(), "legsHP", c.get(me.clone(), "inMaxHP")?)?;
    c.set(me.clone(), "bloodHP", c.get(me.clone(), "inMaxHP")?)?;
    c.set(me.clone(), "manaHP", c.get(me.clone(), "inMaxMana")?)?;
    if c.truth(local_load_obj.clone()) {
        if get_bool(c, &local_load_obj, "dead")? {
            c.set(me.clone(), "dead", B(true))?;
        }
        c.set(
            me.clone(),
            "skillPoint",
            c.get(local_load_obj.clone(), "skillPoint")?,
        )?;
        c.set(
            me.clone(),
            "perkPoint",
            c.get(local_load_obj.clone(), "perkPoint")?,
        )?;
        if (get_num(c, &local_load_obj, "perkPointExtra")? > 0.0) {
            c.set(
                me.clone(),
                "perkPointExtra",
                c.get(local_load_obj.clone(), "perkPointExtra")?,
            )?;
        }
        c.set(me.clone(), "level", c.get(local_load_obj.clone(), "level")?)?;
        if !is_nullish(&c.get(local_load_obj.clone(), "xpDelta")?) {
            c.set(
                me.clone(),
                "xpDelta",
                c.get(local_load_obj.clone(), "xpDelta")?,
            )?;
        }
        if !is_nullish(&c.get(local_load_obj.clone(), "levelSkAdd")?) {
            c.set(
                c.class("Pers"),
                "levelSkAdd",
                c.get(local_load_obj.clone(), "levelSkAdd")?,
            )?;
        }
        if get_bool(c, &local_load_obj, "xp")? {
            c.set(me.clone(), "xpCur", c.get(local_load_obj.clone(), "xp")?)?;
        } else {
            c.call(
                me.clone(),
                "setForcLevel",
                vec![c.bin("+", N((get_num(c, &me, "level")? / 5.0).floor()), N(1.0))],
            )?;
            c.set(me.clone(), "xpVer", c.get(me.clone(), "xpCurVer")?)?;
        }
        if get_bool(c, &local_load_obj, "xpVer")? {
            c.set(me.clone(), "xpVer", c.get(local_load_obj.clone(), "xpVer")?)?;
        }
        if !c.equal(c.get(me.clone(), "xpVer")?, c.get(me.clone(), "xpCurVer")?) {
            c.call(me.clone(), "recalcXP", vec![])?;
        }
        c.set(
            me.clone(),
            "xpPrev",
            c.call(
                me.clone(),
                "xpProgress",
                vec![N(get_num(c, &me, "level")? - 1.0)],
            )?,
        )?;
        c.set(
            me.clone(),
            "xpNext",
            c.call(me.clone(), "xpProgress", vec![c.get(me.clone(), "level")?])?,
        )?;
        if get_bool(c, &local_load_obj, "hardcore")? {
            c.set(me.clone(), "hardcore", B(true))?;
        }
        if get_bool(c, &local_load_obj, "rndpump")? {
            c.set(me.clone(), "rndpump", B(true))?;
        }
        if get_bool(c, &local_load_obj, "cp")? {
            c.set(
                me.clone(),
                "currentCPCode",
                c.get(local_load_obj.clone(), "cp")?,
            )?;
        }
        if get_bool(c, &local_load_obj, "prevcp")? {
            c.set(
                me.clone(),
                "prevCPCode",
                c.get(local_load_obj.clone(), "prevcp")?,
            )?;
        }
        if c.truth(c.call(local_load_obj.clone(), "hasOwnProperty", vec![s("headHP")])?) {
            c.set(
                me.clone(),
                "headHP",
                N(get_num(c, &local_load_obj, "headHP")? * get_num(c, &me, "inMaxHP")?),
            )?;
        }
        if c.truth(c.call(local_load_obj.clone(), "hasOwnProperty", vec![s("torsHP")])?) {
            c.set(
                me.clone(),
                "torsHP",
                N(get_num(c, &local_load_obj, "torsHP")? * get_num(c, &me, "inMaxHP")?),
            )?;
        }
        if c.truth(c.call(local_load_obj.clone(), "hasOwnProperty", vec![s("legsHP")])?) {
            c.set(
                me.clone(),
                "legsHP",
                N(get_num(c, &local_load_obj, "legsHP")? * get_num(c, &me, "inMaxHP")?),
            )?;
        }
        if c.truth(c.call(local_load_obj.clone(), "hasOwnProperty", vec![s("bloodHP")])?) {
            c.set(
                me.clone(),
                "bloodHP",
                N(get_num(c, &local_load_obj, "bloodHP")? * get_num(c, &me, "inMaxHP")?),
            )?;
        }
        if c.truth(c.call(local_load_obj.clone(), "hasOwnProperty", vec![s("manaHP")])?) {
            c.set(
                me.clone(),
                "manaHP",
                N(get_num(c, &local_load_obj, "manaHP")? * get_num(c, &me, "inMaxMana")?),
            )?;
        }
        if c.truth(c.call(local_load_obj.clone(), "hasOwnProperty", vec![s("owlhp")])?) {
            c.set(
                me.clone(),
                "owlhpProc",
                c.get(local_load_obj.clone(), "owlhp")?,
            )?;
        }
        if c.truth(c.bin(
            ">",
            c.get(me.clone(), "headHP")?,
            c.get(me.clone(), "inMaxHP")?,
        )) {
            c.set(me.clone(), "headHP", c.get(me.clone(), "inMaxHP")?)?;
        }
        if c.truth(c.bin(
            ">",
            c.get(me.clone(), "torsHP")?,
            c.get(me.clone(), "inMaxHP")?,
        )) {
            c.set(me.clone(), "torsHP", c.get(me.clone(), "inMaxHP")?)?;
        }
        if c.truth(c.bin(
            ">",
            c.get(me.clone(), "legsHP")?,
            c.get(me.clone(), "inMaxHP")?,
        )) {
            c.set(me.clone(), "legsHP", c.get(me.clone(), "inMaxHP")?)?;
        }
        if c.truth(c.bin(
            ">",
            c.get(me.clone(), "bloodHP")?,
            c.get(me.clone(), "inMaxHP")?,
        )) {
            c.set(me.clone(), "bloodHP", c.get(me.clone(), "inMaxHP")?)?;
        }
        if c.truth(c.bin(
            ">",
            c.get(me.clone(), "manaHP")?,
            c.get(me.clone(), "inMaxMana")?,
        )) {
            c.set(me.clone(), "manaHP", c.get(me.clone(), "inMaxMana")?)?;
        }
        c.set(
            me.clone(),
            "currentPet",
            c.get(local_load_obj.clone(), "pet")?,
        )?;
        if get_bool(c, &local_load_obj, "addictions")? {
            for item in c.items(c.get(local_load_obj.clone(), "addictions")?, false)? {
                local_ad = c.coerce(item, "*");
                c.set(
                    c.get(me.clone(), "addictions")?,
                    &c.text(local_ad.clone()),
                    c.get(
                        c.get(local_load_obj.clone(), "addictions")?,
                        &c.text(local_ad.clone()),
                    )?,
                )?;
            }
        }
        if get_bool(c, &local_load_obj, "rep")? {
            c.set(me.clone(), "rep", c.get(local_load_obj.clone(), "rep")?)?;
        }
        c.set(c.get(c.class("World"), "w")?, "alicorn", B(false))?;
        if get_bool(c, &local_load_obj, "alicorn")? {
            c.set(
                c.get(c.class("World"), "w")?,
                "alicorn",
                c.get(local_load_obj.clone(), "alicorn")?,
            )?;
        }
    } else {
        if c.truth(local_opt.clone()) {
            if get_bool(c, &local_opt, "hardcore")? {
                c.set(me.clone(), "hardcore", B(true))?;
            }
            if get_bool(c, &local_opt, "fastxp")? {
                c.set(me.clone(), "xpDelta", N(3000.0))?;
            }
            if get_bool(c, &local_opt, "rndpump")? {
                c.set(me.clone(), "rndpump", B(true))?;
            }
            if get_bool(c, &local_opt, "hardskills")? {
                c.set(c.class("Pers"), "levelSkAdd", N(3.0))?;
            }
            c.set(me.clone(), "xpNext", c.get(me.clone(), "xpDelta")?)?;
        }
    }
    c.call(me.clone(), "setAllSt", vec![])?;
    c.set(me.clone(), "perks", c.array(vec![]))?;
    if (c.truth(local_load_obj.clone()) && get_bool(c, &local_load_obj, "perks")?) {
        for item in c.items(c.get(local_load_obj.clone(), "perks")?, false)? {
            local_pid = c.coerce(item, "*");
            c.set(
                c.get(me.clone(), "perks")?,
                &c.text(local_pid.clone()),
                c.get(
                    c.get(local_load_obj.clone(), "perks")?,
                    &c.text(local_pid.clone()),
                )?,
            )?;
        }
    }
    if (c.truth(local_load_obj.clone()) && get_bool(c, &local_load_obj, "persName")?) {
        c.set(
            me.clone(),
            "persName",
            c.get(local_load_obj.clone(), "persName")?,
        )?;
    }
    if ((is_nullish(&local_load_obj) && c.truth(local_opt.clone()))
        && get_bool(c, &local_opt, "propusk")?)
    {
        c.set(
            c.get(me.clone(), "perks")?,
            &c.text(s("levitation")),
            N(1.0),
        )?;
    }
    c.set(
        me.clone(),
        "xml_head",
        c.get(
            c.select(
                c.get(c.get(c.class("AllData"), "d")?, "perk")?,
                |candidate| {
                    Ok(c.truth(B(
                        c.equal(c.get(candidate.clone(), "@id")?, s("trauma_head"))
                    )))
                },
            )?,
            &c.text(N(0.0)),
        )?,
    )?;
    c.set(
        me.clone(),
        "xml_tors",
        c.get(
            c.select(
                c.get(c.get(c.class("AllData"), "d")?, "perk")?,
                |candidate| {
                    Ok(c.truth(B(
                        c.equal(c.get(candidate.clone(), "@id")?, s("trauma_tors"))
                    )))
                },
            )?,
            &c.text(N(0.0)),
        )?,
    )?;
    c.set(
        me.clone(),
        "xml_legs",
        c.get(
            c.select(
                c.get(c.get(c.class("AllData"), "d")?, "perk")?,
                |candidate| {
                    Ok(c.truth(B(
                        c.equal(c.get(candidate.clone(), "@id")?, s("trauma_legs"))
                    )))
                },
            )?,
            &c.text(N(0.0)),
        )?,
    )?;
    c.set(
        me.clone(),
        "xml_blood",
        c.get(
            c.select(
                c.get(c.get(c.class("AllData"), "d")?, "perk")?,
                |candidate| {
                    Ok(c.truth(B(
                        c.equal(c.get(candidate.clone(), "@id")?, s("trauma_blood"))
                    )))
                },
            )?,
            &c.text(N(0.0)),
        )?,
    )?;
    c.set(
        me.clone(),
        "xml_mana",
        c.get(
            c.select(
                c.get(c.get(c.class("AllData"), "d")?, "perk")?,
                |candidate| {
                    Ok(c.truth(B(
                        c.equal(c.get(candidate.clone(), "@id")?, s("trauma_mana"))
                    )))
                },
            )?,
            &c.text(N(0.0)),
        )?,
    )?;
    c.set(me.clone(), "factor", c.array(vec![]))?;
    for item in c.items(c.get(c.get(c.class("AllData"), "d")?, "param")?, true)? {
        local_param = c.coerce(item, "*");
        if (((get_num(c, &local_param, "@f")? > 0.0)
            && c.truth(c.call(c.get(local_param.clone(), "@v")?, "length", vec![])?))
            && !c.equal(c.get(local_param.clone(), "@v")?, s("")))
        {
            c.set(
                c.get(me.clone(), "factor")?,
                &c.text(c.get(local_param.clone(), "@v")?),
                c.array(vec![]),
            )?;
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.Pers.traumaParameters | Rust implementation with shared game objects.
pub(super) fn pers_trauma_parameters(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if (get_num(c, &me, "headSt")? > 0.0) {
        c.call(
            me.clone(),
            "setSkillParam",
            vec![
                c.get(me.clone(), "xml_head")?,
                c.call(
                    c.class("Math"),
                    "min",
                    vec![c.get(me.clone(), "headSt")?, N(3.0)],
                )?,
            ],
        )?;
    }
    if (get_num(c, &me, "torsSt")? > 0.0) {
        c.call(
            me.clone(),
            "setSkillParam",
            vec![
                c.get(me.clone(), "xml_tors")?,
                c.call(
                    c.class("Math"),
                    "min",
                    vec![c.get(me.clone(), "torsSt")?, N(3.0)],
                )?,
            ],
        )?;
    }
    if (get_num(c, &me, "legsSt")? > 0.0) {
        c.call(
            me.clone(),
            "setSkillParam",
            vec![
                c.get(me.clone(), "xml_legs")?,
                c.call(
                    c.class("Math"),
                    "min",
                    vec![c.get(me.clone(), "legsSt")?, N(3.0)],
                )?,
            ],
        )?;
    }
    if (get_num(c, &me, "bloodSt")? > 0.0) {
        c.call(
            me.clone(),
            "setSkillParam",
            vec![
                c.get(me.clone(), "xml_blood")?,
                c.call(
                    c.class("Math"),
                    "min",
                    vec![c.get(me.clone(), "bloodSt")?, N(3.0)],
                )?,
            ],
        )?;
    }
    if (get_num(c, &me, "manaSt")? > 0.0) {
        c.call(
            me.clone(),
            "setSkillParam",
            vec![c.get(me.clone(), "xml_mana")?, c.get(me.clone(), "manaSt")?],
        )?;
    }
    if (get_num(c, &me, "manaSt")? >= 4.0) {
        if (get_num(c, &me, "teleMana")? > 0.0) {
            c.set(c.get(me.clone(), "gg")?, "levitOn", N(0.0))?;
        }
        c.set(me.clone(), "isDJ", N(0.0))?;
        c.set(me.clone(), "spellsPoss", N(0.0))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.Pers.setInvParameters | Rust implementation with shared game objects.
pub(super) fn pers_set_inv_parameters(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let mut local_w = U;
    let mut local_xml = U;
    let local_inv = arg_1.clone();
    if is_nullish(&local_inv) {
        return Ok(U);
    }
    for item in c.items(
        c.get(c.get(c.class("LootGen"), "arr")?, &c.text(s("pers")))?,
        true,
    )? {
        local_w = c.coerce(item, "*");
        if (get_num(
            c,
            &c.get(c.get(local_inv.clone(), "items")?, &c.text(local_w.clone()))?,
            "kol",
        )? > 0.0)
        {
            if (get_bool(
                c,
                &c.get(c.get(local_inv.clone(), "items")?, &c.text(local_w.clone()))?,
                "xml",
            )? && c.truth(c.call(
                c.get(
                    c.get(
                        c.get(c.get(local_inv.clone(), "items")?, &c.text(local_w.clone()))?,
                        "xml",
                    )?,
                    "sk",
                )?,
                "length",
                vec![],
            )?)) {
                c.call(
                    me.clone(),
                    "setSkillParam",
                    vec![
                        c.get(
                            c.get(c.get(local_inv.clone(), "items")?, &c.text(local_w.clone()))?,
                            "xml",
                        )?,
                        N(1.0),
                    ],
                )?;
            } else {
                local_xml = c.select(
                    c.get(c.get(c.class("AllData"), "d")?, "eff")?,
                    |candidate| {
                        Ok(c.truth(B(c.equal(c.get(candidate.clone(), "@id")?, local_w.clone()))))
                    },
                )?;
                if c.truth(c.call(local_xml.clone(), "length", vec![])?) {
                    c.call(
                        me.clone(),
                        "setSkillParam",
                        vec![c.get(local_xml.clone(), &c.text(N(0.0)))?, N(1.0)],
                    )?;
                }
            }
        }
    }
    Ok(U)
}
