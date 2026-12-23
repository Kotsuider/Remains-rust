use super::*;

// @as3 ported fe.inter.Sats.step2 | Rust implementation with shared game objects.
pub(super) fn sats_step2(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if ((get_num(c, &c.get(me.clone(), "que")?, "length")? > 0.0)
        && get_bool(
            c,
            &c.get(c.get(c.class("World"), "w")?, "ctr")?,
            "keyAttack",
        )?)
    {
        c.call(me.clone(), "clearAll", vec![])?;
    }
    if ((get_num(c, &c.get(me.clone(), "que")?, "length")? > 0.0)
        && c.truth(c.bin(
            ">",
            N(((((get_num(c, &c.get(me.clone(), "weapon")?, "satsCons")?
                * get_num(c, &c.get(me.clone(), "weapon")?, "consMult")?)
                * get_num(c, &c.get(me.clone(), "weapon")?, "consMult")?)
                / get_num(c, &me, "skillConf")?)
                * get_num(c, &c.get(c.get(me.clone(), "gg")?, "pers")?, "satsMult")?)
                / get_num(c, &c.get(me.clone(), "weapon")?, "satsQue")?),
            c.get(me.clone(), "od")?,
        )))
    {
        c.call(
            c.get(c.get(c.class("World"), "w")?, "gui")?,
            "infoText",
            vec![s("noOd")],
        )?;
        c.call(me.clone(), "clearAll", vec![])?;
    }
    if (c.equal(c.get(c.get(me.clone(), "que")?, "length")?, N(0.0))
        && c.truth(c.bin(
            "<",
            c.get(me.clone(), "od")?,
            c.get(c.get(c.get(me.clone(), "gg")?, "pers")?, "maxOd")?,
        )))
    {
        {
            let receiver = me.clone();
            let field = "od";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("+", old, c.get(me.clone(), "odd")?))?;
        }
        c.set(me.clone(), "odv", c.get(me.clone(), "od")?)?;
        c.call(
            c.get(c.get(c.class("World"), "w")?, "gui")?,
            "setOd",
            vec![],
        )?;
    }
    Ok(U)
}

// @as3 ported fe.inter.Sats.setCel | Rust implementation with shared game objects.
pub(super) fn sats_set_cel(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_1 = Null;
    let mut value_2 = U;
    if c.truth(c.bin(
        ">",
        N(((get_num(c, &c.get(me.clone(), "weapon")?, "satsCons")?
            * get_num(c, &c.get(me.clone(), "weapon")?, "consMult")?)
            / get_num(c, &me, "skillConf")?)
            * get_num(c, &c.get(c.get(me.clone(), "gg")?, "pers")?, "satsMult")?),
        c.get(me.clone(), "odv")?,
    )) {
        c.call(
            c.get(c.get(c.class("World"), "w")?, "gui")?,
            "infoText",
            vec![s("noOd")],
        )?;
        return Ok(U);
    }
    if get_bool(c, &c.get(me.clone(), "units")?, "length")? {
        for item in c.items(c.get(me.clone(), "units")?, true)? {
            value_2 = c.coerce(item, "*");
            if (get_num(
                c,
                &c.get(c.get(value_2.clone(), "du")?, "filters")?,
                "length",
            )? > 0.0)
            {
                value_1 = c.create(
                    "SatsCel",
                    vec![
                        value_2.clone(),
                        N(0.0),
                        N(0.0),
                        N(((get_num(c, &c.get(me.clone(), "weapon")?, "satsCons")?
                            * get_num(c, &c.get(me.clone(), "weapon")?, "consMult")?)
                            / get_num(c, &me, "skillConf")?)
                            * get_num(c, &c.get(c.get(me.clone(), "gg")?, "pers")?, "satsMult")?),
                        c.get(c.get(me.clone(), "weapon")?, "satsQue")?,
                    ],
                )?;
                break;
            }
        }
    }
    if is_nullish(&value_1) {
        value_1 = c.create(
            "SatsCel",
            vec![
                Null,
                c.get(c.get(c.class("World"), "w")?, "celX")?,
                c.get(c.get(c.class("World"), "w")?, "celY")?,
                N(((get_num(c, &c.get(me.clone(), "weapon")?, "satsCons")?
                    * get_num(c, &c.get(me.clone(), "weapon")?, "consMult")?)
                    / get_num(c, &me, "skillConf")?)
                    * get_num(c, &c.get(c.get(me.clone(), "gg")?, "pers")?, "satsMult")?),
                c.get(c.get(me.clone(), "weapon")?, "satsQue")?,
            ],
        )?;
    }
    c.set(c.get(me.clone(), "weapon")?, "ready", B(false))?;
    {
        let receiver = me.clone();
        let field = "odv";
        let old = c.get(receiver.clone(), field)?;
        c.set(
            receiver,
            field,
            c.bin(
                "-",
                old,
                N(((get_num(c, &c.get(me.clone(), "weapon")?, "satsCons")?
                    * get_num(c, &c.get(me.clone(), "weapon")?, "consMult")?)
                    / get_num(c, &me, "skillConf")?)
                    * get_num(c, &c.get(c.get(me.clone(), "gg")?, "pers")?, "satsMult")?),
            ),
        )?;
    }
    c.call(
        c.get(c.get(c.class("World"), "w")?, "gui")?,
        "setOd",
        vec![],
    )?;
    c.call(c.get(me.clone(), "que")?, "push", vec![value_1.clone()])?;
    Ok(U)
}

// @as3 ported fe.inter.Sats.getUnits | Rust implementation with shared game objects.
pub(super) fn sats_get_units(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_1 = Null;
    let mut value_2 = Null;
    let mut value_3 = Null;
    let mut value_4 = Null;
    let mut value_5 = Null;
    let mut value_6 = Null;
    let mut value_7 = N(f64::NAN);
    for item in c.items(
        c.get(c.get(c.get(c.class("World"), "w")?, "loc")?, "units")?,
        true,
    )? {
        value_1 = c.coerce(item, "Unit");
        if !(((!(c.truth(c.call(c.get(me.clone(), "gg")?, "isMeet", vec![value_1.clone()])?))
            || !(get_bool(c, &value_1, "isSats")?))
            || (get_num(c, &value_1, "sost")? >= 3.0))
            || get_bool(c, &value_1, "invis")?)
        {
            if get_bool(c, &c.get(me.clone(), "weapon")?, "satsMelee")? {
                if (c.num(c.call(
                    c.get(me.clone(), "gg")?,
                    "look",
                    vec![
                        value_1.clone(),
                        B(false),
                        N(0.0),
                        c.bin(
                            "+",
                            N(
                                (get_num(c, &c.get(c.get(me.clone(), "gg")?, "pers")?, "meleeR")?
                                    * 1.2),
                            ),
                            N(100.0),
                        ),
                    ],
                )?) <= 0.0)
                {
                    continue;
                }
            } else {
                if ((c.num(c.call(c.get(me.clone(), "gg")?, "look", vec![value_1.clone()])?)
                    <= 0.0)
                    || !(c.truth(c.call(value_1.clone(), "getTileVisi", vec![])?)))
                {
                    continue;
                }
            }
            value_2 = c.create("MovieClip", vec![])?;
            c.set(
                value_2.clone(),
                "x",
                c.get(c.get(value_1.clone(), "vis")?, "x")?,
            )?;
            c.set(
                value_2.clone(),
                "y",
                c.get(c.get(value_1.clone(), "vis")?, "y")?,
            )?;
            c.call(c.get(me.clone(), "vis")?, "addChild", vec![value_2.clone()])?;
            value_3 = c.call(me.clone(), "drawUnit", vec![value_1.clone()])?;
            value_4 = c.create("satsUnit", vec![])?;
            c.set(
                value_4.clone(),
                "filters",
                c.array(vec![c.get(me.clone(), "fShad")?]),
            )?;
            c.set(
                value_4.clone(),
                "scaleX",
                c.set(
                    value_4.clone(),
                    "scaleY",
                    N(
                        (1.0 / get_num(
                            c,
                            &c.get(c.get(c.class("World"), "w")?, "cam")?,
                            "scaleV",
                        )?),
                    ),
                )?,
            )?;
            value_5 = c.get(value_4.clone(), "txt")?;
            value_6 = c.get(value_4.clone(), "info")?;
            c.set(value_5.clone(), "y", N(3.0))?;
            c.set(
                value_5.clone(),
                "autoSize",
                c.get(c.class("TextFieldAutoSize"), "CENTER")?,
            )?;
            if !(get_bool(c, &c.get(me.clone(), "weapon")?, "noPerc")?) {
                value_7 = N(c.num(c.call(me.clone(), "getPrec", vec![value_1.clone()])?));
            }
            c.set(value_5.clone(), "text", c.get(value_1.clone(), "nazv")?)?;
            c.set(value_5.clone(), "selectable", B(false))?;
            if !(get_bool(c, &c.get(me.clone(), "weapon")?, "noPerc")?) {
                {
                    let receiver = value_5.clone();
                    let field = "text";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(
                        receiver,
                        field,
                        c.bin(
                            "+",
                            old,
                            c.bin(
                                "+",
                                c.bin(
                                    "+",
                                    s("\n"),
                                    c.call(
                                        c.class("Math"),
                                        "round",
                                        vec![N(c.num(value_7.clone()) * 100.0)],
                                    )?,
                                ),
                                s("%"),
                            ),
                        ),
                    )?;
                }
            }
            c.set(
                value_6.clone(),
                "autoSize",
                c.get(c.class("TextFieldAutoSize"), "CENTER")?,
            )?;
            c.set(value_6.clone(), "selectable", B(false))?;
            c.set(value_6.clone(), "visible", B(false))?;
            c.set(value_6.clone(), "text", s(""))?;
            if (get_bool(c, &c.get(c.class("World"), "w")?, "pers")?
                && get_bool(
                    c,
                    &c.get(c.get(c.class("World"), "w")?, "pers")?,
                    "modAnalis",
                )?)
            {
                {
                    let receiver = value_6.clone();
                    let field = "text";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(
                        receiver,
                        field,
                        c.bin(
                            "+",
                            old,
                            c.bin(
                                "+",
                                c.bin(
                                    "+",
                                    c.bin(
                                        "+",
                                        s("\n"),
                                        c.call(c.class("Res"), "pipText", vec![s("level")])?,
                                    ),
                                    s(": "),
                                ),
                                c.bin("+", c.get(value_1.clone(), "level")?, N(1.0)),
                            ),
                        ),
                    )?;
                }
                {
                    let receiver = value_6.clone();
                    let field = "text";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(
                        receiver,
                        field,
                        c.bin(
                            "+",
                            old,
                            c.bin(
                                "+",
                                c.bin(
                                    "+",
                                    c.bin(
                                        "+",
                                        c.bin(
                                            "+",
                                            c.bin(
                                                "+",
                                                s("\n"),
                                                c.call(c.class("Res"), "pipText", vec![s("hp")])?,
                                            ),
                                            s(": "),
                                        ),
                                        N((get_num(c, &value_1, "hp")?).ceil()),
                                    ),
                                    s("/"),
                                ),
                                N((get_num(c, &value_1, "maxhp")?).ceil()),
                            ),
                        ),
                    )?;
                }
                if (get_num(c, &value_1, "skin")? > 0.0) {
                    {
                        let receiver = value_6.clone();
                        let field = "text";
                        let old = c.get(receiver.clone(), field)?;
                        c.set(
                            receiver,
                            field,
                            c.bin(
                                "+",
                                old,
                                c.bin(
                                    "+",
                                    c.bin(
                                        "+",
                                        c.bin(
                                            "+",
                                            s("\n"),
                                            c.call(c.class("Res"), "pipText", vec![s("skin")])?,
                                        ),
                                        s(": "),
                                    ),
                                    N((get_num(c, &value_1, "skin")?).ceil()),
                                ),
                            ),
                        )?;
                    }
                }
                if ((get_num(c, &value_1, "armor_qual")? > 0.0)
                    && (get_num(c, &value_1, "armor")? > 0.0))
                {
                    {
                        let receiver = value_6.clone();
                        let field = "text";
                        let old = c.get(receiver.clone(), field)?;
                        c.set(
                            receiver,
                            field,
                            c.bin(
                                "+",
                                old,
                                c.bin(
                                    "+",
                                    c.bin(
                                        "+",
                                        c.bin(
                                            "+",
                                            c.bin(
                                                "+",
                                                c.bin(
                                                    "+",
                                                    c.bin(
                                                        "+",
                                                        s("\n"),
                                                        c.call(
                                                            c.class("Res"),
                                                            "pipText",
                                                            vec![s("armor")],
                                                        )?,
                                                    ),
                                                    s(": "),
                                                ),
                                                N((c.num(c.bin(
                                                    "+",
                                                    c.get(value_1.clone(), "armor")?,
                                                    c.get(value_1.clone(), "skin")?,
                                                )))
                                                .ceil()),
                                            ),
                                            s(" ("),
                                        ),
                                        c.call(
                                            c.class("Math"),
                                            "round",
                                            vec![N(get_num(c, &value_1, "armor_qual")? * 100.0)],
                                        )?,
                                    ),
                                    s("%)"),
                                ),
                            ),
                        )?;
                    }
                }
                if ((get_num(c, &value_1, "armor_qual")? > 0.0)
                    && (get_num(c, &value_1, "marmor")? > 0.0))
                {
                    {
                        let receiver = value_6.clone();
                        let field = "text";
                        let old = c.get(receiver.clone(), field)?;
                        c.set(
                            receiver,
                            field,
                            c.bin(
                                "+",
                                old,
                                c.bin(
                                    "+",
                                    c.bin(
                                        "+",
                                        c.bin(
                                            "+",
                                            c.bin(
                                                "+",
                                                c.bin(
                                                    "+",
                                                    c.bin(
                                                        "+",
                                                        s("\n"),
                                                        c.call(
                                                            c.class("Res"),
                                                            "pipText",
                                                            vec![s("marmor")],
                                                        )?,
                                                    ),
                                                    s(": "),
                                                ),
                                                N((c.num(c.bin(
                                                    "+",
                                                    c.get(value_1.clone(), "marmor")?,
                                                    c.get(value_1.clone(), "skin")?,
                                                )))
                                                .ceil()),
                                            ),
                                            s(" ("),
                                        ),
                                        c.call(
                                            c.class("Math"),
                                            "round",
                                            vec![N(get_num(c, &value_1, "armor_qual")? * 100.0)],
                                        )?,
                                    ),
                                    s("%)"),
                                ),
                            ),
                        )?;
                    }
                }
                if (get_num(c, &value_2, "y")? < 150.0) {
                    c.set(value_6.clone(), "y", N(50.0))?;
                } else {
                    c.set(
                        value_6.clone(),
                        "y",
                        N((-c.num(c.get(value_1.clone(), "scY")?)
                            - get_num(c, &value_6, "textHeight")?)
                            - 20.0),
                    )?;
                }
            }
            c.set(value_4.clone(), "name", s("su"))?;
            c.call(value_2.clone(), "addChild", vec![value_3.clone()])?;
            c.call(value_2.clone(), "addChild", vec![value_4.clone()])?;
            c.call(
                c.get(me.clone(), "units")?,
                "push",
                vec![c.object(&[
                    ("u", value_1.clone()),
                    ("v", value_2.clone()),
                    ("du", value_3.clone()),
                    ("p", value_7.clone()),
                    ("n", N(0.0)),
                ])],
            )?;
        }
    }
    Ok(U)
}

// @as3 ported fe.inter.Sats.trass | Rust implementation with shared game objects.
pub(super) fn sats_trass(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if get_bool(c, &c.get(me.clone(), "weapon")?, "noTrass")? {
        return Ok(U);
    }
    c.call(
        c.get(me.clone(), "weapon")?,
        "setTrass",
        vec![c.get(c.get(me.clone(), "trasser")?, "graphics")?],
    )?;
    if get_bool(c, &c.get(me.clone(), "weapon")?, "explRadius")? {
        c.set(c.get(me.clone(), "radius")?, "visible", B(true))?;
        c.set(
            c.get(me.clone(), "radius")?,
            "scaleX",
            c.set(
                c.get(me.clone(), "radius")?,
                "scaleY",
                N(get_num(c, &c.get(me.clone(), "weapon")?, "explRadius")? / 100.0),
            )?,
        )?;
        c.set(c.get(me.clone(), "radius")?, "cacheAsBitmap", B(true))?;
        c.set(
            c.get(me.clone(), "radius")?,
            "x",
            c.get(c.get(c.get(me.clone(), "weapon")?, "trasser")?, "X")?,
        )?;
        c.set(
            c.get(me.clone(), "radius")?,
            "y",
            c.get(c.get(c.get(me.clone(), "weapon")?, "trasser")?, "Y")?,
        )?;
    } else {
        c.set(c.get(me.clone(), "radius")?, "visible", B(false))?;
    }
    Ok(U)
}
