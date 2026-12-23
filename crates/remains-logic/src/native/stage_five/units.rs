use super::*;

// @as3 ported fe.unit.Pers.addSkill | Rust implementation with shared game objects.
pub(super) fn pers_add_skill(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "String");
    let mut arg_2 = N(f64::from(to_i32(c.num(arg(args, 1)))));
    let arg_3 = B(c.truth(args.get(2).cloned().unwrap_or(B(false))));
    let mut value_6 = U;
    let mut value_7 = U;
    let mut value_8 = U;
    let mut value_4 = U;
    let mut value_5 = U;
    if (c.truth(arg_3.clone())
        && c.truth(c.bin(">", arg_2.clone(), c.get(me.clone(), "skillPoint")?)))
    {
        arg_2 = N(f64::from(to_i32(c.num(c.get(me.clone(), "skillPoint")?))));
    }
    if (c.num(arg_2.clone()) <= 0.0) {
        return Ok(U);
    }
    value_4 = c.get(c.get(me.clone(), "skills")?, &c.text(arg_1.clone()))?;
    {
        let receiver = c.get(me.clone(), "skills")?;
        let field = &c.text(arg_1.clone());
        let old = c.get(receiver.clone(), field)?;
        c.set(receiver, field, c.bin("+", old, arg_2.clone()))?;
    }
    value_5 = c.get(c.get(me.clone(), "skills")?, &c.text(arg_1.clone()))?;
    if !(c.truth(c.call(me.clone(), "skillIsPost", vec![arg_1.clone()])?)) {
        value_6 = c.bin("+", value_4.clone(), N(1.0));
        while c.truth(c.bin("<=", value_6.clone(), value_5.clone())) {
            c.tick()?;
            value_7 = c.call(me.clone(), "getSkBonus", vec![value_6.clone()])?;
            if (c.num(value_7.clone()) > 0.0) {
                c.call(
                    c.get(c.get(c.class("World"), "w")?, "gui")?,
                    "infoText",
                    vec![
                        s("skill"),
                        c.bin(
                            "+",
                            c.bin(
                                "+",
                                c.call(c.class("Res"), "txt", vec![s("e"), arg_1.clone()])?,
                                s("-"),
                            ),
                            value_7.clone(),
                        ),
                    ],
                )?;
            }
            value_6 = c.bin("+", value_6.clone(), N(1.0));
        }
    } else {
        if c.equal(arg_1.clone(), s("knowl")) {
            value_8 = c.call(
                me.clone(),
                "getPostSkLevel",
                vec![c.get(c.get(me.clone(), "skills")?, &c.text(arg_1.clone()))?],
            )?;
            if c.truth(c.bin(">", value_8.clone(), c.get(me.clone(), "perkPointExtra")?)) {
                {
                    let receiver = me.clone();
                    let field = "perkPoint";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(
                        receiver,
                        field,
                        c.bin(
                            "+",
                            old,
                            N(c.num(value_8.clone()) - get_num(c, &me, "perkPointExtra")?),
                        ),
                    )?;
                }
                c.set(me.clone(), "perkPointExtra", value_8.clone())?;
                c.call(
                    c.get(c.get(c.class("World"), "w")?, "gui")?,
                    "infoText",
                    vec![s("perkPoint")],
                )?;
            }
        }
    }
    if c.truth(arg_3.clone()) {
        {
            let receiver = me.clone();
            let field = "skillPoint";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("-", old, arg_2.clone()))?;
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.Pers.trauma | Rust implementation with shared game objects.
pub(super) fn pers_trauma(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let mut arg_1 = N(f64::from(to_i32(c.num(arg(args, 0)))));
    let arg_2 = N(f64::from(to_i32(c.num(arg(args, 1)))));
    if (c.num(arg_1.clone()) > 4.0) {
        arg_1 = N(f64::from(to_i32(c.num(N(4.0)))));
    }
    if (c.equal(arg_2.clone(), N(3.0)) && c.equal(arg_1.clone(), N(4.0))) {
        arg_1 = N(f64::from(to_i32(c.num(N(3.0)))));
    }
    if c.equal(arg_2.clone(), N(4.0)) {
        if (c.num(arg_1.clone()) > 0.0) {
            c.call(
                c.get(c.get(c.class("World"), "w")?, "gui")?,
                "infoText",
                vec![
                    c.bin("+", s("blood"), arg_1.clone()),
                    c.get(me.clone(), "persName")?,
                ],
            )?;
        }
    } else {
        if c.equal(arg_2.clone(), N(5.0)) {
            if (c.num(arg_1.clone()) > 1.0) {
                c.call(
                    c.get(c.get(c.class("World"), "w")?, "gui")?,
                    "infoText",
                    vec![c.bin("+", s("tmana"), arg_1.clone())],
                )?;
            }
        } else {
            if (c.num(arg_1.clone()) > 0.0) {
                c.call(
                    c.get(c.get(c.class("World"), "w")?, "gui")?,
                    "infoText",
                    vec![
                        c.bin("+", s("trauma"), arg_1.clone()),
                        c.get(me.clone(), "persName")?,
                    ],
                )?;
            }
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.Pers.repTex | Rust implementation with shared game objects.
pub(super) fn pers_rep_tex(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if c.truth(c.bin(
        ">=",
        c.get(me.clone(), "rep")?,
        c.get(me.clone(), "repGood")?,
    )) {
        return Ok(c.coerce(
            c.call(c.class("Res"), "pipText", vec![s("reputmax")])?,
            "String",
        ));
    }
    if c.truth(c.bin(">=", c.get(me.clone(), "rep")?, c.get(me.clone(), "rep4")?)) {
        return Ok(c.coerce(
            c.call(c.class("Res"), "pipText", vec![s("reput4")])?,
            "String",
        ));
    }
    if c.truth(c.bin(">=", c.get(me.clone(), "rep")?, c.get(me.clone(), "rep3")?)) {
        return Ok(c.coerce(
            c.call(c.class("Res"), "pipText", vec![s("reput3")])?,
            "String",
        ));
    }
    if c.truth(c.bin(">=", c.get(me.clone(), "rep")?, c.get(me.clone(), "rep2")?)) {
        return Ok(c.coerce(
            c.call(c.class("Res"), "pipText", vec![s("reput2")])?,
            "String",
        ));
    }
    if c.truth(c.bin(">=", c.get(me.clone(), "rep")?, c.get(me.clone(), "rep1")?)) {
        return Ok(c.coerce(
            c.call(c.class("Res"), "pipText", vec![s("reput1")])?,
            "String",
        ));
    }
    Ok(c.coerce(
        c.call(c.class("Res"), "pipText", vec![s("reput0")])?,
        "String",
    ))
}

// @as3 ported fe.unit.Unit.setNull | Rust implementation with shared game objects.
pub(super) fn unit_set_null(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let mut arg_1 = B(c.truth(args.first().cloned().unwrap_or(B(false))));
    let mut value_2 = U;
    if (get_bool(c, &me, "boss")? && c.truth(c.call(me.clone(), "isNoResBoss", vec![])?)) {
        arg_1 = B(false);
    }
    if c.equal(c.get(me.clone(), "sost")?, N(1.0)) {
        if c.truth(arg_1.clone()) {
            if (get_num(c, &c.get(me.clone(), "effects")?, "length")? > 0.0) {
                for item in c.items(c.get(me.clone(), "effects")?, true)? {
                    value_2 = c.coerce(item, "*");
                    c.call(value_2.clone(), "unsetEff", vec![])?;
                }
                c.set(me.clone(), "effects", c.array(vec![]))?;
            }
            c.set(
                me.clone(),
                "stun",
                c.set(me.clone(), "cut", c.set(me.clone(), "poison", N(0.0))?)?,
            )?;
            c.set(
                me.clone(),
                "oduplenie",
                c.call(
                    c.class("Math"),
                    "round",
                    vec![N(get_num(c, &c.class("World"), "oduplenie")?
                        * c.num(c.bin("+", N(c.random() * 0.2), N(0.9))))],
                )?,
            )?;
            if !(get_bool(c, &me, "noAct")?) {
                c.set(me.clone(), "disabled", B(false))?;
            }
            c.set(me.clone(), "hp", c.get(me.clone(), "maxhp")?)?;
            c.set(me.clone(), "armor_hp", c.get(me.clone(), "armor_maxhp")?)?;
            if get_bool(c, &me, "hpbar")? {
                c.call(me.clone(), "visDetails", vec![])?;
            }
            if ((get_num(c, &me, "begX")? > 0.0) && (get_num(c, &me, "begY")? > 0.0)) {
                c.call(
                    me.clone(),
                    "setPos",
                    vec![c.get(me.clone(), "begX")?, c.get(me.clone(), "begY")?],
                )?;
            }
            c.set(me.clone(), "dx", c.set(me.clone(), "dy", N(0.0))?)?;
            c.call(me.clone(), "setWeaponPos", vec![])?;
        }
        if get_bool(c, &me, "currentWeapon")? {
            c.call(c.get(me.clone(), "currentWeapon")?, "setNull", vec![])?;
        }
    }
    c.set(me.clone(), "levit", N(0.0))?;
    Ok(U)
}

// @as3 ported fe.unit.Unit.heal | Rust implementation with shared game objects.
pub(super) fn unit_heal(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let mut arg_1 = N(c.num(arg(args, 0)));
    if c.equal(c.get(me.clone(), "hp")?, c.get(me.clone(), "maxhp")?) {
        return Ok(U);
    }
    if c.truth(c.bin(
        ">",
        arg_1.clone(),
        N(get_num(c, &me, "maxhp")? - get_num(c, &me, "hp")?),
    )) {
        arg_1 = N(get_num(c, &me, "maxhp")? - get_num(c, &me, "hp")?);
        c.set(me.clone(), "hp", c.get(me.clone(), "maxhp")?)?;
    } else {
        {
            let receiver = me.clone();
            let field = "hp";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("+", old, arg_1.clone()))?;
        }
    }
    c.call(me.clone(), "visDetails", vec![])?;
    if (get_num(c, &c.get(c.class("World"), "w")?, "showHit")? >= 1.0) {
        if (((c.equal(c.get(me.clone(), "sost")?, N(1.0))
            || c.equal(c.get(me.clone(), "sost")?, N(2.0)))
            && get_bool(c, &me, "showNumbs")?)
            && (c.num(arg_1.clone()) > 0.5))
        {
            c.call(
                c.get(me.clone(), "numbEmit")?,
                "cast",
                vec![
                    c.get(me.clone(), "loc")?,
                    c.get(me.clone(), "X")?,
                    N(get_num(c, &me, "Y")? - (get_num(c, &me, "scY")? / 2.0)),
                    c.object(&[
                        (
                            "txt",
                            c.bin(
                                "+",
                                s("+"),
                                c.call(c.class("Math"), "round", vec![arg_1.clone()])?,
                            ),
                        ),
                        ("frame", N(4.0)),
                        ("rx", N(20.0)),
                        ("ry", N(20.0)),
                    ]),
                ],
            )?;
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.Unit.expl | Rust implementation with shared game objects.
pub(super) fn unit_expl(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if get_bool(c, &me, "blood")? {
        if is_nullish(&c.get(me.clone(), "bloodEmit")?) {
            if c.equal(c.get(me.clone(), "blood")?, N(1.0)) {
                c.set(
                    me.clone(),
                    "bloodEmit",
                    c.get(c.get(c.class("Emitter"), "arr")?, &c.text(s("blood")))?,
                )?;
            }
            if c.equal(c.get(me.clone(), "blood")?, N(2.0)) {
                c.set(
                    me.clone(),
                    "bloodEmit",
                    c.get(c.get(c.class("Emitter"), "arr")?, &c.text(s("gblood")))?,
                )?;
            }
            if c.equal(c.get(me.clone(), "blood")?, N(3.0)) {
                c.set(
                    me.clone(),
                    "bloodEmit",
                    c.get(c.get(c.class("Emitter"), "arr")?, &c.text(s("pblood")))?,
                )?;
            }
        }
        c.call(
            c.get(me.clone(), "bloodEmit")?,
            "cast",
            vec![
                c.get(me.clone(), "loc")?,
                c.get(me.clone(), "X")?,
                c.get(me.clone(), "Y")?,
                c.object(&[
                    ("kol", N(get_num(c, &me, "massa")? * 50.0)),
                    ("rx", N(get_num(c, &me, "scX")? / 2.0)),
                    ("ry", N(get_num(c, &me, "scY")? / 2.0)),
                ]),
            ],
        )?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitPet.heal | Rust implementation with shared game objects.
pub(super) fn unit_pet_heal(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(c.num(arg(args, 0)));
    let arg_2 = N(f64::from(to_i32(
        c.num(args.get(1).cloned().unwrap_or(N(0.0))),
    )));
    let arg_3 = B(c.truth(args.get(2).cloned().unwrap_or(B(true))));
    if (c.equal(arg_2.clone(), N(1.0))
        && (!c.equal(c.get(me.clone(), "id")?, s("phoenix")) || (get_num(c, &me, "sost")? >= 3.0)))
    {
        return Ok(U);
    }
    {
        let receiver = me.clone();
        let field = "hp";
        let old = c.get(receiver.clone(), field)?;
        c.set(receiver, field, c.bin("+", old, arg_1.clone()))?;
    }
    if c.truth(c.bin(">", c.get(me.clone(), "hp")?, c.get(me.clone(), "maxhp")?)) {
        c.set(me.clone(), "hp", c.get(me.clone(), "maxhp")?)?;
    }
    if (c.num(arg_1.clone()) > 0.0) {
        c.call(me.clone(), "visDetails", vec![])?;
    }
    if (((c.equal(arg_2.clone(), N(0.0)) || (c.num(arg_1.clone()) >= 10.0))
        && get_bool(c, &me, "active")?)
        && c.truth(arg_3.clone()))
    {
        c.call(
            c.get(me.clone(), "numbEmit")?,
            "cast",
            vec![
                c.get(me.clone(), "loc")?,
                c.get(me.clone(), "X")?,
                N(get_num(c, &me, "Y")? - (get_num(c, &me, "scY")? / 2.0)),
                c.object(&[
                    (
                        "txt",
                        c.bin(
                            "+",
                            s("+"),
                            c.call(c.class("Math"), "round", vec![arg_1.clone()])?,
                        ),
                    ),
                    ("frame", N(4.0)),
                    ("rx", N(10.0)),
                    ("ry", N(10.0)),
                ]),
            ],
        )?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitPet.resurrect | Rust implementation with shared game objects.
pub(super) fn unit_pet_resurrect(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call(
        c.get(c.get(c.class("World"), "w")?, "gui")?,
        "infoText",
        vec![s("petRes"), c.get(me.clone(), "nazv")?],
    )?;
    if get_bool(c, &me, "hpbar")? {
        c.set(c.get(me.clone(), "hpbar")?, "visible", B(false))?;
    }
    c.set(
        me.clone(),
        "hp",
        c.call(
            c.class("Math"),
            "min",
            vec![N(100.0), N(get_num(c, &me, "maxhp")? / 2.0)],
        )?,
    )?;
    c.call(
        me.clone(),
        "setLevel",
        vec![c.get(c.get(c.get(me.clone(), "gg")?, "pers")?, "level")?],
    )?;
    c.call(me.clone(), "visDetails", vec![])?;
    c.set(me.clone(), "X", c.get(c.get(me.clone(), "gg")?, "X")?)?;
    c.set(
        me.clone(),
        "Y",
        N(get_num(c, &c.get(me.clone(), "gg")?, "Y")? - 20.0),
    )?;
    c.set(me.clone(), "oduplenie", N(60.0))?;
    c.set(c.get(me.clone(), "vis")?, "alpha", N(0.0))?;
    c.set(
        me.clone(),
        "cut",
        c.set(me.clone(), "poison", c.set(me.clone(), "stun", N(0.0))?)?,
    )?;
    c.set(c.get(me.clone(), "vis")?, "visible", B(true))?;
    c.set(me.clone(), "sost", N(1.0))?;
    c.set(me.clone(), "aiState", N(1.0))?;
    c.call(
        c.get(c.get(c.class("World"), "w")?, "gui")?,
        "setPet",
        vec![],
    )?;
    Ok(U)
}
