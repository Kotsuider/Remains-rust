use super::*;

// @as3 ported fe.weapon.WClub.setPers | Rust implementation with shared game objects.
pub(super) fn w_club_set_pers(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let arg_2 = arg(args, 1);
    c.call_super(
        me.clone(),
        "WClub",
        "setPers",
        vec![arg_1.clone(), arg_2.clone()],
    )?;
    c.set(
        me.clone(),
        "rapidMult",
        N(1.0 / get_num(c, &arg_2, "meleeSpdMult")?),
    )?;
    {
        let receiver = me.clone();
        let field = "damMult";
        let old = c.get(receiver.clone(), field)?;
        c.set(
            receiver,
            field,
            c.bin("*", old, c.get(arg_2.clone(), "meleeDamMult")?),
        )?;
    }
    Ok(U)
}

// @as3 ported fe.weapon.WMagic.setPers | Rust implementation with shared game objects.
pub(super) fn w_magic_set_pers(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let arg_2 = arg(args, 1);
    c.call_super(
        me.clone(),
        "WMagic",
        "setPers",
        vec![arg_1.clone(), arg_2.clone()],
    )?;
    c.set(
        me.clone(),
        "dmana",
        N(
            ((get_num(c, &me, "mana")? * get_num(c, &arg_2, "allDManaMult")?)
                * get_num(c, &arg_2, "warlockDManaMult")?),
        ),
    )?;
    c.set(
        me.clone(),
        "dmagic",
        N(
            ((get_num(c, &me, "magic")? * get_num(c, &arg_2, "allDManaMult")?)
                * get_num(c, &arg_2, "warlockDManaMult")?),
        ),
    )?;
    {
        let receiver = me.clone();
        let field = "damMult";
        let old = c.get(receiver.clone(), field)?;
        c.set(
            receiver,
            field,
            c.bin("*", old, c.get(arg_2.clone(), "spellsDamMult")?),
        )?;
    }
    Ok(U)
}

// @as3 ported fe.weapon.WPaint.setPaint | Rust implementation with shared game objects.
pub(super) fn w_paint_set_paint(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "String");
    let arg_2 = c.coerce(arg(args, 1), "uint");
    c.set(me.clone(), "paintId", arg_1.clone())?;
    c.set(
        me.clone(),
        "paintNazv",
        c.call(
            c.class("Res"),
            "txt",
            vec![s("i"), c.get(me.clone(), "paintId")?],
        )?,
    )?;
    c.set(
        c.get(c.get(c.get(c.class("World"), "w")?, "grafon")?, "brTrans")?,
        "color",
        arg_2.clone(),
    )?;
    Ok(U)
}

// @as3 ported fe.weapon.WThrow.setTrass | Rust implementation with shared game objects.
pub(super) fn w_throw_set_trass(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let mut value_2 = U;
    let mut value_3 = U;
    let mut value_4 = U;
    let mut value_5 = U;
    let mut value_6 = U;
    let mut value_7 = U;
    c.set(me.clone(), "skillConf", N(1.0))?;
    value_2 = N(get_num(c, &me, "lvl")?
        - c.num(c.call(
            c.get(c.get(c.class("World"), "w")?, "pers")?,
            "getWeapLevel",
            vec![c.get(me.clone(), "skill")?],
        )?));
    if c.equal(value_2.clone(), N(1.0)) {
        c.set(me.clone(), "skillConf", N(0.75))?;
    } else {
        if (c.num(value_2.clone()) >= 2.0) {
            c.set(me.clone(), "skillConf", N(0.5))?;
        }
    }
    value_3 = N(
        (get_num(c, &c.get(c.class("World"), "w")?, "celY")? - get_num(c, &me, "Y")?)
            .atan2(get_num(c, &c.get(c.class("World"), "w")?, "celX")? - get_num(c, &me, "X")?),
    );
    c.set(
        c.get(me.clone(), "trasser")?,
        "loc",
        c.get(c.get(me.clone(), "owner")?, "loc")?,
    )?;
    value_4 = N(get_num(c, &c.get(c.class("World"), "w")?, "celX")? - get_num(c, &me, "X")?);
    value_5 = N(get_num(c, &c.get(c.class("World"), "w")?, "celY")? - get_num(c, &me, "Y")?);
    c.set(
        c.get(me.clone(), "trasser")?,
        "X",
        c.set(
            c.get(me.clone(), "trasser")?,
            "begx",
            c.get(me.clone(), "X")?,
        )?,
    )?;
    c.set(
        c.get(me.clone(), "trasser")?,
        "Y",
        c.set(
            c.get(me.clone(), "trasser")?,
            "begy",
            c.get(me.clone(), "Y")?,
        )?,
    )?;
    c.set(
        c.get(me.clone(), "trasser")?,
        "ddy",
        c.get(c.class("World"), "ddy")?,
    )?;
    c.set(
        c.get(me.clone(), "trasser")?,
        "skok",
        c.get(me.clone(), "skok")?,
    )?;
    c.set(
        c.get(me.clone(), "trasser")?,
        "tormoz",
        c.get(me.clone(), "tormoz")?,
    )?;
    c.set(
        c.get(me.clone(), "trasser")?,
        "brake",
        c.get(me.clone(), "brake")?,
    )?;
    value_6 = N(0.0);
    if get_bool(c, &c.get(me.clone(), "owner")?, "player")? {
        value_6 = c.call(
            me.clone(),
            "getVel",
            vec![
                value_4.clone(),
                value_5.clone(),
                N(get_num(c, &me, "weaponSkill")? * get_num(c, &me, "skillConf")?),
            ],
        )?;
    } else {
        value_6 = c.call(
            me.clone(),
            "getVel",
            vec![
                value_4.clone(),
                value_5.clone(),
                N(get_num(c, &c.get(me.clone(), "owner")?, "weaponSkill")?
                    * get_num(c, &me, "skillConf")?),
            ],
        )?;
    }
    value_7 = c.bin(
        "+",
        value_3.clone(),
        c.call(
            me.clone(),
            "getRot",
            vec![value_4.clone(), value_5.clone(), value_6.clone()],
        )?,
    );
    c.set(
        c.get(me.clone(), "trasser")?,
        "dx",
        c.set(
            c.get(me.clone(), "trasser")?,
            "begdx",
            N((c.num(value_7.clone())).cos() * c.num(value_6.clone())),
        )?,
    )?;
    c.set(
        c.get(me.clone(), "trasser")?,
        "dy",
        c.set(
            c.get(me.clone(), "trasser")?,
            "begdy",
            N((c.num(value_7.clone())).sin() * c.num(value_6.clone())),
        )?,
    )?;
    c.set(
        c.get(me.clone(), "trasser")?,
        "liv",
        c.get(me.clone(), "detTime")?,
    )?;
    if (c.equal(c.get(me.clone(), "throwTip")?, N(0.0)) && !(get_bool(c, &me, "bumc")?)) {
        c.set(c.get(me.clone(), "trasser")?, "is_skok", B(true))?;
    }
    c.call(c.get(me.clone(), "trasser")?, "trass", vec![arg_1.clone()])?;
    Ok(U)
}

// @as3 ported fe.weapon.Weapon.getXmlParam | Rust implementation with shared game objects.
pub(super) fn weapon_get_xml_param(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut local_node = Null;
    let mut local_ammo_node = U;
    let mut _local_err = U;
    local_node = c.get(
        c.select(
            c.get(c.get(c.class("AllData"), "d")?, "weapon")?,
            |candidate| {
                Ok(c.truth(B(
                    c.equal(c.get(candidate.clone(), "@id")?, c.get(me.clone(), "id")?)
                )))
            },
        )?,
        "0",
    )?;
    if c.truth(c.call(c.get(local_node.clone(), "@tip")?, "length", vec![])?) {
        c.set(me.clone(), "tip", c.get(local_node.clone(), "@tip")?)?;
    }
    if c.equal(c.get(me.clone(), "variant")?, N(0.0)) {
        c.set(
            me.clone(),
            "nazv",
            c.call(
                c.class("Res"),
                "txt",
                vec![s("w"), c.get(me.clone(), "id")?],
            )?,
        )?;
    } else {
        if c.truth(c.call(
            c.class("Res"),
            "istxt",
            vec![
                s("w"),
                c.bin(
                    "+",
                    c.bin("+", c.get(me.clone(), "id")?, s("^")),
                    c.get(me.clone(), "variant")?,
                ),
            ],
        )?) {
            c.set(
                me.clone(),
                "nazv",
                c.call(
                    c.class("Res"),
                    "txt",
                    vec![
                        s("w"),
                        c.bin(
                            "+",
                            c.bin("+", c.get(me.clone(), "id")?, s("^")),
                            c.get(me.clone(), "variant")?,
                        ),
                    ],
                )?,
            )?;
        } else {
            c.set(
                me.clone(),
                "nazv",
                c.bin(
                    "+",
                    c.call(
                        c.class("Res"),
                        "txt",
                        vec![s("w"), c.get(me.clone(), "id")?],
                    )?,
                    c.get(c.class("Weapon"), "variant2")?,
                ),
            )?;
        }
    }
    c.set(me.clone(), "cat", c.get(local_node.clone(), "@cat")?)?;
    c.set(me.clone(), "skill", c.get(local_node.clone(), "@skill")?)?;
    if c.truth(c.call(c.get(local_node.clone(), "@perk")?, "length", vec![])?) {
        c.set(
            c.get(me.clone(), "opt")?,
            "perk",
            c.get(local_node.clone(), "@perk")?,
        )?;
        c.set(
            c.get(me.clone(), "opt")?,
            &c.text(c.get(local_node.clone(), "@perk")?),
            B(true),
        )?;
    }
    c.set(me.clone(), "lvl", c.get(local_node.clone(), "@lvl")?)?;
    c.set(
        me.clone(),
        "perslvl",
        c.get(local_node.clone(), "@perslvl")?,
    )?;
    if (get_num(c, &local_node, "@alicorn")? > 0.0) {
        c.set(me.clone(), "alicorn", B(true))?;
    }
    if c.truth(c.call(c.get(local_node.clone(), "sats")?, "length", vec![])?) {
        if c.truth(c.call(
            c.get(c.get(c.get(local_node.clone(), "sats")?, "0")?, "@que")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "satsQue",
                c.get(c.get(c.get(local_node.clone(), "sats")?, "0")?, "@que")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(c.get(local_node.clone(), "sats")?, "0")?, "@cons")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "satsCons",
                c.get(c.get(c.get(local_node.clone(), "sats")?, "0")?, "@cons")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(c.get(local_node.clone(), "sats")?, "0")?, "@no")?,
            "length",
            vec![],
        )?) {
            c.set(me.clone(), "noSats", B(true))?;
        }
        if c.truth(c.call(
            c.get(c.get(c.get(local_node.clone(), "sats")?, "0")?, "@noperc")?,
            "length",
            vec![],
        )?) {
            c.set(me.clone(), "noPerc", B(true))?;
        }
    }
    if c.truth(c.call(c.get(local_node.clone(), "com")?, "length", vec![])?) {
        if c.truth(c.call(
            c.get(c.get(c.get(local_node.clone(), "com")?, "0")?, "@rep")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "rep_eff",
                c.get(c.get(c.get(local_node.clone(), "com")?, "0")?, "@rep")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(c.get(local_node.clone(), "com")?, "0")?, "@price")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "price",
                c.get(c.get(c.get(local_node.clone(), "com")?, "0")?, "@price")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(c.get(local_node.clone(), "com")?, "0")?, "@uniq")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "uniq",
                c.get(c.get(c.get(local_node.clone(), "com")?, "0")?, "@uniq")?,
            )?;
        }
        if (((get_num(c, &me, "variant")? > 0.0)
            && get_bool(
                c,
                &c.get(local_node.clone(), "com")?,
                &c.text(c.get(me.clone(), "variant")?),
            )?)
            && c.truth(c.call(
                c.get(
                    c.get(
                        c.get(local_node.clone(), "com")?,
                        &c.text(c.get(me.clone(), "variant")?),
                    )?,
                    "@price",
                )?,
                "length",
                vec![],
            )?))
        {
            c.set(
                me.clone(),
                "price",
                c.get(
                    c.get(
                        c.get(local_node.clone(), "com")?,
                        &c.text(c.get(me.clone(), "variant")?),
                    )?,
                    "@price",
                )?,
            )?;
        }
    }
    c.set(
        me.clone(),
        "svis",
        c.bin("+", s("vis"), c.get(me.clone(), "id")?),
    )?;
    if c.equal(c.get(me.clone(), "tip")?, N(0.0)) {
        c.set(me.clone(), "svisv", Null)?;
    } else {
        if (get_num(c, &me, "variant")? > 0.0) {
            c.set(
                me.clone(),
                "svisv",
                c.bin(
                    "+",
                    c.bin("+", c.get(me.clone(), "svis")?, s("_")),
                    c.get(me.clone(), "variant")?,
                ),
            )?;
        } else {
            c.set(me.clone(), "svisv", c.get(me.clone(), "svis")?)?;
        }
    }
    if c.truth(c.call(c.get(local_node.clone(), "vis")?, "length", vec![])?) {
        c.call(
            me.clone(),
            "getVisParam",
            vec![c.get(c.get(local_node.clone(), "vis")?, "0")?],
        )?;
        if (get_num(c, &me, "variant")? > 0.0) {
            c.call(
                me.clone(),
                "getVisParam",
                vec![c.get(
                    c.get(local_node.clone(), "vis")?,
                    &c.text(c.get(me.clone(), "variant")?),
                )?],
            )?;
        }
    }
    if ((get_num(c, &me, "tip")? > 0.0) || get_bool(c, &me, "svisv")?) {
        c.set(
            me.clone(),
            "vWeapon",
            c.call(
                c.class("Res"),
                "getClass",
                vec![
                    c.get(me.clone(), "svisv")?,
                    c.get(me.clone(), "svis")?,
                    c.get(me.clone(), "visp10mm")?,
                ],
            )?,
        )?;
        c.set(
            me.clone(),
            "vis",
            c.create(&c.class_name(c.get(me.clone(), "vWeapon")?), vec![])?,
        )?;
    }
    if (get_bool(c, &me, "owner")?
        && (get_num(c, &c.get(me.clone(), "owner")?, "weaponKrep")? > 0.0))
    {
        c.set(
            me.clone(),
            "krep",
            c.get(c.get(me.clone(), "owner")?, "weaponKrep")?,
        )?;
    }
    if (get_bool(c, &me, "vis")? && (get_num(c, &c.get(me.clone(), "vis")?, "totalFrames")? > 1.0))
    {
        c.set(me.clone(), "animated", B(true))?;
    }
    if is_nullish(&c.get(me.clone(), "flare")?) {
        c.set(me.clone(), "flare", c.get(me.clone(), "visbul")?)?;
    }
    if get_bool(c, &me, "visbul")? {
        match (|| -> Result<()> {
            c.set(
                me.clone(),
                "vBullet",
                c.cast(
                    c.global(
                        "getDefinitionByName",
                        vec![c.bin("+", s("visbul"), c.get(me.clone(), "visbul")?)],
                    )?,
                    "Class",
                    false,
                ),
            )?;
            Ok(())
        })() {
            Ok(()) => {}
            Err(Flow::Error(message)) => {
                _local_err = S(message);
                c.set(me.clone(), "vBullet", c.get(me.clone(), "visualBullet")?)?;
            }
            Err(other) => return Err(other),
        }
    } else {
        c.set(me.clone(), "vBullet", c.get(me.clone(), "visualBullet")?)?;
    }
    if c.truth(c.call(c.get(local_node.clone(), "snd")?, "length", vec![])?) {
        c.call(
            me.clone(),
            "getSndParam",
            vec![c.get(c.get(local_node.clone(), "snd")?, "0")?],
        )?;
        if (get_num(c, &me, "variant")? > 0.0) {
            c.call(
                me.clone(),
                "getSndParam",
                vec![c.get(
                    c.get(local_node.clone(), "snd")?,
                    &c.text(c.get(me.clone(), "variant")?),
                )?],
            )?;
        }
    }
    if c.truth(c.call(c.get(local_node.clone(), "phis")?, "length", vec![])?) {
        c.call(
            me.clone(),
            "getPhisParam",
            vec![c.get(c.get(local_node.clone(), "phis")?, "0")?],
        )?;
        if (get_num(c, &me, "variant")? > 0.0) {
            c.call(
                me.clone(),
                "getPhisParam",
                vec![c.get(
                    c.get(local_node.clone(), "phis")?,
                    &c.text(c.get(me.clone(), "variant")?),
                )?],
            )?;
        }
    }
    if c.truth(c.call(c.get(local_node.clone(), "ammo")?, "length", vec![])?) {
        c.call(
            me.clone(),
            "getAmmoParam",
            vec![c.get(c.get(local_node.clone(), "ammo")?, "0")?],
        )?;
        if (get_num(c, &me, "variant")? > 0.0) {
            c.call(
                me.clone(),
                "getAmmoParam",
                vec![c.get(
                    c.get(local_node.clone(), "ammo")?,
                    &c.text(c.get(me.clone(), "variant")?),
                )?],
            )?;
        }
    }
    if c.truth(c.call(c.get(local_node.clone(), "dop")?, "length", vec![])?) {
        c.call(
            me.clone(),
            "getDopParam",
            vec![c.get(c.get(local_node.clone(), "dop")?, "0")?],
        )?;
        if (get_num(c, &me, "variant")? > 0.0) {
            c.call(
                me.clone(),
                "getDopParam",
                vec![c.get(
                    c.get(local_node.clone(), "dop")?,
                    &c.text(c.get(me.clone(), "variant")?),
                )?],
            )?;
        }
    }
    if c.truth(c.call(c.get(local_node.clone(), "a")?, "length", vec![])?) {
        c.set(
            me.clone(),
            "ammo",
            c.set(
                me.clone(),
                "ammoBase",
                c.get(c.get(local_node.clone(), "a")?, "0")?,
            )?,
        )?;
        local_ammo_node = c.get(
            c.select(
                c.get(c.get(c.class("AllData"), "d")?, "item")?,
                |candidate| {
                    Ok(c.truth(B(c.equal(
                        c.get(candidate.clone(), "@id")?,
                        c.get(me.clone(), "ammo")?,
                    ))))
                },
            )?,
            "0",
        )?;
        c.call(
            me.clone(),
            "setAmmo",
            vec![c.get(me.clone(), "ammo")?, local_ammo_node.clone()],
        )?;
    }
    c.call(
        me.clone(),
        "getCharParam",
        vec![c.get(c.get(local_node.clone(), "char")?, "0")?],
    )?;
    if (get_num(c, &me, "variant")? > 0.0) {
        c.call(
            me.clone(),
            "getCharParam",
            vec![c.get(
                c.get(local_node.clone(), "char")?,
                &c.text(c.get(me.clone(), "variant")?),
            )?],
        )?;
    }
    c.set(me.clone(), "recoilUp", N(get_num(c, &me, "recoil")? / 2.0))?;
    if (get_bool(c, &me, "owner")? && !(get_bool(c, &c.get(me.clone(), "owner")?, "player")?)) {
        {
            let receiver = me.clone();
            let field = "recoilUp";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("*", old, N(0.2)))?;
        }
    }
    c.set(me.clone(), "t_rech", c.get(me.clone(), "recharg")?)?;
    if get_bool(c, &me, "recharg")? {
        c.set(me.clone(), "hold", c.get(me.clone(), "holder")?)?;
    }
    c.set(me.clone(), "hp", c.get(me.clone(), "maxhp")?)?;
    if (get_bool(c, &me, "owner")? && get_bool(c, &c.get(me.clone(), "owner")?, "player")?) {
        if c.equal(
            c.get(me.clone(), "tipDamage")?,
            c.get(c.class("Unit"), "D_BUL")?,
        ) {
            {
                let receiver = me.clone();
                let field = "critDamPlus";
                let old = c.get(receiver.clone(), field)?;
                c.set(receiver, field, c.bin("+", old, N(0.2)))?;
            }
        }
        if c.equal(
            c.get(me.clone(), "tipDamage")?,
            c.get(c.class("Unit"), "D_PLASMA")?,
        ) {
            {
                let receiver = me.clone();
                let field = "critDamPlus";
                let old = c.get(receiver.clone(), field)?;
                c.set(receiver, field, c.bin("-", old, N(0.2)))?;
            }
        }
    }
    Ok(U)
}

// @as3 ported fe.weapon.Weapon.setTrass | Rust implementation with shared game objects.
pub(super) fn weapon_set_trass(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let world = c.get(c.class("World"), "w")?;
    let tracer = c.get(me.clone(), "trasser")?;
    let x = get_num(c, &me, "X")?;
    let y = get_num(c, &me, "Y")?;
    let angle = (get_num(c, &world, "celY")? - y).atan2(get_num(c, &world, "celX")? - x);
    let speed = get_num(c, &me, "speed")?;
    let factor = get_num(c, &me, "speedMult")?;
    c.set(
        tracer.clone(),
        "loc",
        c.get(c.get(me.clone(), "owner")?, "loc")?,
    )?;
    for (field, initial, value) in [
        ("X", "begx", x),
        ("Y", "begy", y),
        ("dx", "begdx", angle.cos() * speed * factor),
        ("dy", "begdy", angle.sin() * speed * factor),
    ] {
        c.set(tracer.clone(), initial, N(value))?;
        c.set(tracer.clone(), field, N(value))?;
    }
    c.set(tracer.clone(), "ddx", N(0.))?;
    let gravity = if get_bool(c, &me, "grav")? {
        c.get(c.class("World"), "ddy")?
    } else {
        N(0.)
    };
    c.set(tracer.clone(), "ddy", gravity)?;
    c.call(tracer, "trass", vec![arg(args, 0)])?;
    Ok(U)
}

// @as3 ported fe.weapon.Weapon.reloadWeapon | Rust implementation with shared game objects.
pub(super) fn weapon_reload_weapon(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.set(me.clone(), "jammed", B(false))?;
    let ammo = c.get(me.clone(), "ammo")?;
    if c.equal(ammo.clone(), s("recharg")) {
        return Ok(U);
    }
    let owner = c.get(me.clone(), "owner")?;
    let from_inventory = c.truth(owner.clone())
        && get_bool(c, &owner, "player")?
        && !c.equal(ammo.clone(), s("not"));
    let target = c.get(me.clone(), "ammoTarg")?;
    if !c.equal(target.clone(), ammo) {
        let loaded = get_num(c, &me, "hold")?;
        if from_inventory && loaded > 0. {
            transfer_rounds(c, &me, -loaded)?;
        }
        c.call(me.clone(), "setAmmo", vec![target])?;
    }
    if from_inventory {
        let room = get_num(c, &me, "holder")? - get_num(c, &me, "hold")?;
        transfer_rounds(c, &me, room)?;
    } else {
        c.set(me.clone(), "hold", c.get(me, "holder")?)?;
    }
    Ok(U)
}

/// Positive transfers load the magazine. Negative transfers return the previous ammunition.
fn transfer_rounds(c: &Runtime, gun: &V, requested: f64) -> Result<()> {
    let inventory = c.get(c.get(c.class("World"), "w")?, "invent")?;
    let items = c.get(inventory.clone(), "items")?;
    let key = c.text(c.get(gun.clone(), "ammo")?);
    let stack = c.get(items, &key)?;
    let mass = c.get(inventory, "mass")?;
    let available = get_num(c, &stack, "kol")?;
    let rounds = if requested < 0. {
        requested
    } else {
        requested.min(f64::from(to_i32(available)))
    };
    let weight = get_num(c, &mass, "2")? - rounds * get_num(c, &stack, "mass")?;
    c.set(gun.clone(), "hold", N(get_num(c, gun, "hold")? + rounds))?;
    c.set(stack, "kol", N(available - rounds))?;
    c.set(mass, "2", N(weight))?;
    Ok(())
}
