use super::*;

// @as3 ported fe.unit.Unit.initIco | Rust implementation with shared game objects.
pub(super) fn unit_init_ico(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "String");
    let mut local_xml = U;
    let mut local_bmpd = Null;
    let mut local_data = Null;
    let mut local_spr_x = N(f64::from(to_i32(c.num(N(0.0)))));
    let mut local_spr_y = N(f64::from(to_i32(c.num(N(0.0)))));
    let mut local_beg_spr_x = N(f64::from(to_i32(c.num(N(0.0)))));
    let mut local_beg_spr_y = N(f64::from(to_i32(c.num(N(0.0)))));
    let mut local_rect = Null;
    let mut local_bmp = Null;
    let local_nid = c.coerce(arg_1.clone(), "String");
    if is_nullish(&c.get(c.class("Unit"), "arrIcos")?) {
        c.set(c.class("Unit"), "arrIcos", c.array(vec![]))?;
    }
    if get_bool(
        c,
        &c.get(c.class("Unit"), "arrIcos")?,
        &c.text(local_nid.clone()),
    )? {
        return Ok(U);
    }
    local_xml = c.select(
        c.get(c.get(c.class("AllData"), "d")?, "unit")?,
        |candidate| {
            Ok(c.truth(B(
                c.equal(c.get(candidate.clone(), "@id")?, local_nid.clone())
            )))
        },
    )?;
    if (c.truth(c.call(c.get(local_xml.clone(), "vis")?, "length", vec![])?)
        && c.truth(c.call(
            c.get(c.get(local_xml.clone(), "vis")?, "@blit")?,
            "length",
            vec![],
        )?))
    {
        local_data = c.call(
            c.get(c.get(c.class("World"), "w")?, "grafon")?,
            "getSpriteList",
            vec![c.get(c.get(local_xml.clone(), "vis")?, "@blit")?],
        )?;
        if is_nullish(&local_data) {
            return Ok(U);
        }
        local_spr_x = N(f64::from(to_i32(c.num(N(f64::from(to_i32(get_num(
            c,
            &c.get(local_xml.clone(), "vis")?,
            "@sprX",
        )?)))))));
        local_spr_y = N(f64::from(to_i32(c.num(
            if (get_num(c, &c.get(local_xml.clone(), "vis")?, "@sprY")? > 0.0) {
                N(f64::from(to_i32(get_num(
                    c,
                    &c.get(local_xml.clone(), "vis")?,
                    "@sprY",
                )?)))
            } else {
                local_spr_x.clone()
            },
        ))));
        local_beg_spr_x = N(f64::from(to_i32(c.num(
            if (get_num(c, &c.get(local_xml.clone(), "vis")?, "@icoX")? > 0.0) {
                N(f64::from(to_i32(get_num(
                    c,
                    &c.get(local_xml.clone(), "vis")?,
                    "@icoX",
                )?)))
            } else {
                N(0.0)
            },
        ))));
        local_beg_spr_y = N(f64::from(to_i32(c.num(
            if (get_num(c, &c.get(local_xml.clone(), "vis")?, "@icoY")? > 0.0) {
                N(f64::from(to_i32(get_num(
                    c,
                    &c.get(local_xml.clone(), "vis")?,
                    "@icoY",
                )?)))
            } else {
                N(0.0)
            },
        ))));
        local_rect = c.create(
            "Rectangle",
            vec![
                N(c.num(local_beg_spr_x.clone()) * c.num(local_spr_x.clone())),
                N(c.num(local_beg_spr_y.clone()) * c.num(local_spr_y.clone())),
                N(c.num(c.bin("+", local_beg_spr_x.clone(), N(1.0))) * c.num(local_spr_x.clone())),
                N(c.num(c.bin("+", local_beg_spr_y.clone(), N(1.0))) * c.num(local_spr_y.clone())),
            ],
        )?;
        local_bmpd = c.create("BitmapData", vec![local_spr_x.clone(), local_spr_y.clone()])?;
        c.call(
            local_bmpd.clone(),
            "copyPixels",
            vec![
                local_data.clone(),
                local_rect.clone(),
                c.create("Point", vec![N(0.0), N(0.0)])?,
            ],
        )?;
        local_bmp = c.create("Bitmap", vec![local_bmpd.clone()])?;
        c.set(
            c.get(c.class("Unit"), "arrIcos")?,
            &c.text(local_nid.clone()),
            local_bmp.clone(),
        )?;
    }
    Ok(U)
}

// @as3 ported fe.unit.Unit.setHero | Rust implementation with shared game objects.
pub(super) fn unit_set_hero(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(
        c.num(args.first().cloned().unwrap_or(N(1.0))),
    )));
    let mut value_2 = U;
    if !(get_bool(c, &me, "mHero")?) {
        return Ok(U);
    }
    if c.equal(c.get(me.clone(), "hero")?, N(0.0)) {
        c.set(me.clone(), "hero", arg_1.clone())?;
    }
    if (get_num(c, &me, "hero")? > 0.0) {
        if !(get_bool(c, &me, "uniqName")?) {
            value_2 = c.call(me.clone(), "getName", vec![])?;
            if (!is_nullish(&value_2) && !c.equal(value_2.clone(), s(""))) {
                c.set(me.clone(), "nazv", value_2.clone())?;
            }
        }
        {
            let receiver = me.clone();
            let field = "xp";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("*", old, N(5.0)))?;
        }
    }
    if c.equal(c.get(me.clone(), "hero")?, N(1.0)) {
        c.set(
            me.clone(),
            "hp",
            c.set(me.clone(), "maxhp", N(get_num(c, &me, "maxhp")? * 2.5))?,
        )?;
        {
            let receiver = me.clone();
            let field = "dam";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("*", old, N(1.8)))?;
        }
        if get_bool(c, &me, "currentWeapon")? {
            {
                let receiver = c.get(me.clone(), "currentWeapon")?;
                let field = "damage";
                let old = c.get(receiver.clone(), field)?;
                c.set(receiver, field, c.bin("*", old, N(1.5)))?;
            }
        }
    } else {
        if (c.equal(c.get(me.clone(), "hero")?, N(2.0))
            || c.equal(c.get(me.clone(), "hero")?, N(3.0)))
        {
            c.set(
                me.clone(),
                "hp",
                c.set(me.clone(), "maxhp", N(get_num(c, &me, "maxhp")? * 3.0))?,
            )?;
            {
                let receiver = me.clone();
                let field = "dam";
                let old = c.get(receiver.clone(), field)?;
                c.set(receiver, field, c.bin("*", old, N(1.2)))?;
            }
        } else {
            if c.equal(c.get(me.clone(), "hero")?, N(4.0)) {
                c.set(
                    me.clone(),
                    "hp",
                    c.set(me.clone(), "maxhp", N(get_num(c, &me, "maxhp")? * 2.0))?,
                )?;
                {
                    let receiver = me.clone();
                    let field = "dam";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(receiver, field, c.bin("*", old, N(1.4)))?;
                }
                {
                    let receiver = me.clone();
                    let field = "observ";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(receiver, field, c.bin("+", old, N(8.0)))?;
                }
                {
                    let receiver = me.clone();
                    let field = "walkSpeed";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(receiver, field, c.bin("*", old, N(1.4)))?;
                }
                {
                    let receiver = me.clone();
                    let field = "sitSpeed";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(receiver, field, c.bin("*", old, N(1.4)))?;
                }
                {
                    let receiver = me.clone();
                    let field = "runSpeed";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(receiver, field, c.bin("*", old, N(1.25)))?;
                }
            }
        }
    }
    c.call(me.clone(), "setHeroVulners", vec![])?;
    Ok(U)
}

// @as3 ported fe.unit.Unit.unsit | Rust implementation with shared game objects.
pub(super) fn unit_unsit(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call(me.clone(), "sit", vec![B(false)])?;
    if c.truth(c.call(me.clone(), "collisionAll", vec![])?) {
        c.call(me.clone(), "sit", vec![B(true)])?;
    }
    Ok(U)
}

// @as3 ported fe.unit.Unit.initBlit | Rust implementation with shared game objects.
pub(super) fn unit_init_blit(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_1 = U;
    c.set(
        me.clone(),
        "blitData",
        c.call(
            c.get(c.get(c.class("World"), "w")?, "grafon")?,
            "getSpriteList",
            vec![c.get(me.clone(), "blitId")?],
        )?,
    )?;
    c.set(
        me.clone(),
        "blitRect",
        c.create(
            "Rectangle",
            vec![
                N(0.0),
                N(0.0),
                c.get(me.clone(), "blitX")?,
                c.get(me.clone(), "blitY")?,
            ],
        )?,
    )?;
    c.set(
        me.clone(),
        "blitPoint",
        c.create("Point", vec![N(0.0), N(0.0)])?,
    )?;
    c.set(me.clone(), "vis", c.create("MovieClip", vec![])?)?;
    value_1 = c.create("Sprite", vec![])?;
    c.set(
        me.clone(),
        "visData",
        c.create(
            "BitmapData",
            vec![
                c.get(me.clone(), "blitX")?,
                c.get(me.clone(), "blitY")?,
                B(true),
                N(0.0),
            ],
        )?,
    )?;
    c.set(
        me.clone(),
        "visBmp",
        c.create("Bitmap", vec![c.get(me.clone(), "visData")?])?,
    )?;
    c.call(c.get(me.clone(), "vis")?, "addChild", vec![value_1.clone()])?;
    c.call(
        value_1.clone(),
        "addChild",
        vec![c.get(me.clone(), "visBmp")?],
    )?;
    if (get_num(c, &me, "blitDX")? >= 0.0) {
        c.set(
            c.get(me.clone(), "visBmp")?,
            "x",
            N(-c.num(c.get(me.clone(), "blitDX")?)),
        )?;
    } else {
        c.set(
            c.get(me.clone(), "visBmp")?,
            "x",
            N(-c.num(c.get(me.clone(), "blitX")?) / 2.0),
        )?;
    }
    if (get_num(c, &me, "blitDY")? >= 0.0) {
        c.set(
            c.get(me.clone(), "visBmp")?,
            "y",
            N(-c.num(c.get(me.clone(), "blitDY")?)),
        )?;
    } else {
        c.set(
            c.get(me.clone(), "visBmp")?,
            "y",
            c.bin("+", N(-c.num(c.get(me.clone(), "blitY")?)), N(10.0)),
        )?;
    }
    c.set(me.clone(), "animState", s("stay"))?;
    Ok(U)
}

// @as3 ported fe.unit.Unit.addVisual | Rust implementation with shared game objects.
pub(super) fn unit_add_visual(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_1 = U;
    if get_bool(c, &me, "disabled")? {
        return Ok(U);
    }
    c.set(
        me.clone(),
        "trigDis",
        B(!(c.truth(c.call(me.clone(), "checkTrig", vec![])?))),
    )?;
    if get_bool(c, &me, "trigDis")? {
        return Ok(U);
    }
    c.call_super(me.clone(), "Unit", "addVisual", vec![])?;
    if ((!(get_bool(c, &me, "player")?) && !(get_bool(c, &me, "hpbar")?))
        && get_bool(c, &me, "vis")?)
    {
        c.set(me.clone(), "hpbar", c.create("hpBar", vec![])?)?;
        if (get_num(c, &me, "hero")? <= 0.0) {
            c.set(
                c.get(c.get(me.clone(), "hpbar")?, "goldstar")?,
                "visible",
                B(false),
            )?;
        }
        if get_bool(c, &me, "invis")? {
            c.set(c.get(me.clone(), "hpbar")?, "visible", B(false))?;
        }
        c.call(me.clone(), "visDetails", vec![])?;
    }
    if ((get_bool(c, &me, "hpbar")? && get_bool(c, &me, "loc")?)
        && get_bool(c, &c.get(me.clone(), "loc")?, "active")?)
    {
        c.call(
            c.get(
                c.get(c.get(c.get(c.class("World"), "w")?, "grafon")?, "visObjs")?,
                &c.text(N(3.0)),
            )?,
            "addChild",
            vec![c.get(me.clone(), "hpbar")?],
        )?;
    }
    if (get_bool(c, &me, "cTransform")? && get_bool(c, &me, "ctrans")?) {
        c.set(
            c.get(c.get(me.clone(), "vis")?, "transform")?,
            "colorTransform",
            c.get(me.clone(), "cTransform")?,
        )?;
    }
    if get_bool(c, &me, "childObjs")? {
        for item in c.items(c.get(me.clone(), "childObjs")?, false)? {
            value_1 = c.coerce(item, "*");
            if (!is_nullish(&c.get(c.get(me.clone(), "childObjs")?, &c.text(value_1.clone()))?)
                && get_bool(
                    c,
                    &c.get(c.get(me.clone(), "childObjs")?, &c.text(value_1.clone()))?,
                    "vis",
                )?)
            {
                c.call(
                    c.get(c.get(me.clone(), "childObjs")?, &c.text(value_1.clone()))?,
                    "addVisual",
                    vec![],
                )?;
            }
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.Unit.remVisual | Rust implementation with shared game objects.
pub(super) fn unit_rem_visual(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_1 = U;
    c.call_super(me.clone(), "Unit", "remVisual", vec![])?;
    if (get_bool(c, &me, "hpbar")? && get_bool(c, &c.get(me.clone(), "hpbar")?, "parent")?) {
        c.call(
            c.get(c.get(me.clone(), "hpbar")?, "parent")?,
            "removeChild",
            vec![c.get(me.clone(), "hpbar")?],
        )?;
    }
    if get_bool(c, &me, "childObjs")? {
        for item in c.items(c.get(me.clone(), "childObjs")?, false)? {
            value_1 = c.coerce(item, "*");
            if get_bool(
                c,
                &c.get(me.clone(), "childObjs")?,
                &c.text(value_1.clone()),
            )? {
                c.call(
                    c.get(c.get(me.clone(), "childObjs")?, &c.text(value_1.clone()))?,
                    "remVisual",
                    vec![],
                )?;
            }
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.Unit.exterminate | Rust implementation with shared game objects.
pub(super) fn unit_exterminate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.set(me.clone(), "radioactiv", N(0.0))?;
    c.set(me.clone(), "levitPoss", B(false))?;
    if !c.equal(c.get(me.clone(), "sost")?, N(4.0)) {
        c.call(c.get(me.clone(), "loc")?, "remObj", vec![me.clone()])?;
    }
    c.set(me.clone(), "sost", N(4.0))?;
    c.set(me.clone(), "disabled", B(true))?;
    Ok(U)
}

// @as3 ported fe.unit.Unit.setCel | Rust implementation with shared game objects.
pub(super) fn unit_set_cel(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = args.first().cloned().unwrap_or(Null);
    let arg_2 = N(c.num(args.get(1).cloned().unwrap_or(N(-c.num(N(10000.0))))));
    let arg_3 = N(c.num(args.get(2).cloned().unwrap_or(N(-c.num(N(10000.0))))));
    if (c.truth(arg_1.clone()) && c.truth(c.call(me.clone(), "isMeet", vec![arg_1.clone()])?)) {
        c.set(
            me.clone(),
            "celX",
            c.bin(
                "+",
                c.get(arg_1.clone(), "X")?,
                N((get_num(c, &arg_1, "scX")? / 4.0) * get_num(c, &arg_1, "storona")?),
            ),
        )?;
        c.set(
            me.clone(),
            "celY",
            N(get_num(c, &arg_1, "Y")? - (get_num(c, &arg_1, "scY")? / 2.0)),
        )?;
        c.set(me.clone(), "celUnit", arg_1.clone())?;
        if get_bool(c, &arg_1, "player")? {
            c.set(
                c.get(c.class("World"), "w")?,
                "t_battle",
                c.get(c.class("World"), "battleNoOut")?,
            )?;
            c.call(c.get(c.class("World"), "w")?, "cur", vec![])?;
            c.set(c.get(me.clone(), "loc")?, "detecting", B(true))?;
            if (get_bool(c, &me, "sndMusic")?
                && !(get_bool(c, &c.get(me.clone(), "loc")?, "postMusic")?))
            {
                c.call(
                    c.class("Snd"),
                    "combatMusic",
                    vec![
                        c.get(me.clone(), "sndMusic")?,
                        c.get(me.clone(), "sndMusicPrior")?,
                        if get_bool(c, &me, "boss")? {
                            N(10000.0)
                        } else {
                            N(150.0)
                        },
                    ],
                )?;
            }
        }
    } else {
        if (c.truth(c.bin(">", arg_2.clone(), N(-c.num(N(10000.0)))))
            && c.truth(c.bin(">", arg_3.clone(), N(-c.num(N(10000.0))))))
        {
            c.set(me.clone(), "celX", arg_2.clone())?;
            c.set(me.clone(), "celY", arg_3.clone())?;
            c.set(me.clone(), "celUnit", Null)?;
        } else {
            c.set(me.clone(), "celX", c.get(me.clone(), "X")?)?;
            c.set(
                me.clone(),
                "celY",
                N(get_num(c, &me, "Y")? - (get_num(c, &me, "scY")? / 2.0)),
            )?;
            c.set(me.clone(), "celUnit", Null)?;
        }
    }
    c.set(
        me.clone(),
        "celDX",
        N(get_num(c, &me, "celX")? - get_num(c, &me, "X")?),
    )?;
    c.set(
        me.clone(),
        "celDY",
        c.bin(
            "+",
            N(get_num(c, &me, "celY")? - get_num(c, &me, "Y")?),
            c.get(me.clone(), "scY")?,
        ),
    )?;
    Ok(U)
}

// @as3 ported fe.unit.Unit.findGrenades | Rust implementation with shared game objects.
pub(super) fn unit_find_grenades(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_1 = U;
    let mut value_2 = N(f64::NAN);
    let mut value_3 = N(f64::NAN);
    value_1 = N(0.0);
    while (c.num(value_1.clone()) < 10.0) {
        c.tick()?;
        if !is_nullish(&c.get(
            c.get(c.get(me.clone(), "loc")?, "grenades")?,
            &c.text(value_1.clone()),
        )?) {
            value_2 = N(get_num(
                c,
                &c.get(
                    c.get(c.get(me.clone(), "loc")?, "grenades")?,
                    &c.text(value_1.clone()),
                )?,
                "X",
            )? - get_num(c, &me, "X")?);
            value_3 = N(c.num(c.bin(
                "+",
                N(get_num(
                    c,
                    &c.get(
                        c.get(c.get(me.clone(), "loc")?, "grenades")?,
                        &c.text(value_1.clone()),
                    )?,
                    "Y",
                )? - get_num(c, &me, "Y")?),
                N(get_num(c, &me, "scY")? / 2.0),
            )));
            if c.truth(c.bin(
                "<",
                c.bin(
                    "+",
                    N(c.num(value_2.clone()) * c.num(value_2.clone())),
                    N(c.num(value_3.clone()) * c.num(value_3.clone())),
                ),
                N(400.0 * 400.0),
            )) {
                if c.truth(c.call(
                    c.get(me.clone(), "loc")?,
                    "isLine",
                    vec![
                        c.get(me.clone(), "X")?,
                        N(get_num(c, &me, "Y")? - (get_num(c, &me, "scY")? * 0.75)),
                        c.get(
                            c.get(
                                c.get(c.get(me.clone(), "loc")?, "grenades")?,
                                &c.text(value_1.clone()),
                            )?,
                            "X",
                        )?,
                        c.get(
                            c.get(
                                c.get(c.get(me.clone(), "loc")?, "grenades")?,
                                &c.text(value_1.clone()),
                            )?,
                            "Y",
                        )?,
                    ],
                )?) {
                    c.set(
                        me.clone(),
                        "acelX",
                        c.get(
                            c.get(
                                c.get(c.get(me.clone(), "loc")?, "grenades")?,
                                &c.text(value_1.clone()),
                            )?,
                            "X",
                        )?,
                    )?;
                    c.set(
                        me.clone(),
                        "acelY",
                        c.get(
                            c.get(
                                c.get(c.get(me.clone(), "loc")?, "grenades")?,
                                &c.text(value_1.clone()),
                            )?,
                            "Y",
                        )?,
                    )?;
                    return Ok(B(true));
                }
            }
        }
        value_1 = c.bin("+", value_1.clone(), N(1.0));
    }
    Ok(B(false))
}

// @as3 ported fe.unit.Unit.findLevit | Rust implementation with shared game objects.
pub(super) fn unit_find_levit(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_1 = N(f64::NAN);
    let mut value_2 = N(f64::NAN);
    if (c.truth(c.call(
        me.clone(),
        "isMeet",
        vec![c.get(c.get(me.clone(), "loc")?, "gg")?],
    )?) && get_bool(c, &c.get(c.get(me.clone(), "loc")?, "gg")?, "teleObj")?)
    {
        value_1 = N(get_num(
            c,
            &c.get(c.get(c.get(me.clone(), "loc")?, "gg")?, "teleObj")?,
            "X",
        )? - get_num(c, &me, "X")?);
        if (!(get_bool(c, &me, "overLook")?)
            && ((c.num(value_1.clone()) * get_num(c, &me, "storona")?) < 0.0))
        {
            return Ok(B(false));
        }
        value_2 = N(c.num(c.bin(
            "+",
            N((get_num(
                c,
                &c.get(c.get(c.get(me.clone(), "loc")?, "gg")?, "teleObj")?,
                "Y",
            )? - (get_num(
                c,
                &c.get(c.get(c.get(me.clone(), "loc")?, "gg")?, "teleObj")?,
                "scY",
            )? / 2.0))
                - get_num(c, &me, "Y")?),
            N(get_num(c, &me, "scY")? / 2.0),
        )));
        if (c.truth(c.bin(
            "<",
            c.bin(
                "+",
                N(c.num(value_1.clone()) * c.num(value_1.clone())),
                N(c.num(value_2.clone()) * c.num(value_2.clone())),
            ),
            N(((get_num(c, &me, "vision")? * get_num(c, &me, "vision")?) * 1000.0) * 1000.0),
        )) && c.truth(c.call(
            c.get(me.clone(), "loc")?,
            "isLine",
            vec![
                c.get(me.clone(), "X")?,
                N(get_num(c, &me, "Y")? - (get_num(c, &me, "scY")? * 0.75)),
                c.get(
                    c.get(c.get(c.get(me.clone(), "loc")?, "gg")?, "teleObj")?,
                    "X",
                )?,
                N(get_num(
                    c,
                    &c.get(c.get(c.get(me.clone(), "loc")?, "gg")?, "teleObj")?,
                    "Y",
                )? - (get_num(
                    c,
                    &c.get(c.get(c.get(me.clone(), "loc")?, "gg")?, "teleObj")?,
                    "scY",
                )? / 2.0)),
            ],
        )?)) {
            return Ok(B(true));
        }
    }
    Ok(B(false))
}
