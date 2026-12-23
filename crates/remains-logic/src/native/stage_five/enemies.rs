use super::*;

// @as3 ported fe.unit.UnitAIRobot.alarma | Rust implementation with shared game objects.
pub(super) fn unit_ai_robot_alarma(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(c.num(args.first().cloned().unwrap_or(N(-c.num(N(1.0))))));
    let arg_2 = N(c.num(args.get(1).cloned().unwrap_or(N(-c.num(N(1.0))))));
    if (c.equal(c.get(me.clone(), "sost")?, N(1.0)) && (get_num(c, &me, "aiState")? <= 1.0)) {
        c.call_super(
            me.clone(),
            "UnitAIRobot",
            "alarma",
            vec![arg_1.clone(), arg_2.clone()],
        )?;
        c.set(
            me.clone(),
            "aiSpok",
            c.bin("+", c.get(me.clone(), "maxSpok")?, N(10.0)),
        )?;
        c.set(me.clone(), "aiState", N(3.0))?;
        c.set(
            me.clone(),
            "shok",
            N((c.num(c.bin("+", N(c.random() * 15.0), N(5.0)))).floor()),
        )?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitAlicorn.getXmlParam | Rust implementation with shared game objects.
pub(super) fn unit_alicorn_get_xml_param(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call_super(me.clone(), "UnitAlicorn", "getXmlParam", vec![s("alicorn")])?;
    c.call_super(me.clone(), "UnitAlicorn", "getXmlParam", vec![])?;
    Ok(U)
}

// @as3 ported fe.unit.UnitAlicorn.budilo | Rust implementation with shared game objects.
pub(super) fn unit_alicorn_budilo(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_2 = Null;
    if is_nullish(&c.get(me.clone(), "celUnit")?) {
        c.set(me.clone(), "celX", c.get(me.clone(), "X")?)?;
        c.set(me.clone(), "celY", c.get(me.clone(), "Y")?)?;
    }
    for item in c.items(c.get(c.get(me.clone(), "loc")?, "units")?, true)? {
        value_2 = c.coerce(item, "Unit");
        if (((!c.equal(value_2.clone(), me.clone())
            && c.equal(
                c.get(value_2.clone(), "fraction")?,
                c.get(me.clone(), "fraction")?,
            ))
            && c.equal(c.get(value_2.clone(), "sost")?, N(1.0)))
            && !(get_bool(c, &value_2, "unres")?))
        {
            c.call(
                value_2.clone(),
                "alarma",
                vec![c.get(me.clone(), "celX")?, c.get(me.clone(), "celY")?],
            )?;
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitAlicorn.alarma | Rust implementation with shared game objects.
pub(super) fn unit_alicorn_alarma(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(c.num(args.first().cloned().unwrap_or(N(-c.num(N(1.0))))));
    let arg_2 = N(c.num(args.get(1).cloned().unwrap_or(N(-c.num(N(1.0))))));
    if (c.equal(c.get(me.clone(), "sost")?, N(1.0)) && (get_num(c, &me, "aiState")? <= 1.0)) {
        c.call_super(
            me.clone(),
            "UnitAlicorn",
            "alarma",
            vec![arg_1.clone(), arg_2.clone()],
        )?;
        c.set(me.clone(), "aiState", N(3.0))?;
        if get_bool(c, &c.get(c.get(me.clone(), "loc")?, "land")?, "aliAlarm")? {
            c.set(me.clone(), "maxSpok", N(75.0))?;
        } else {
            c.set(me.clone(), "maxSpok", N(30.0))?;
        }
        c.set(
            me.clone(),
            "aiSpok",
            c.bin("+", c.get(me.clone(), "maxSpok")?, N(10.0)),
        )?;
        c.set(me.clone(), "aiState", N(3.0))?;
        c.set(me.clone(), "overLook", B(true))?;
        c.set(
            me.clone(),
            "shok",
            N((c.num(c.bin("+", N(c.random() * 15.0), N(5.0)))).floor()),
        )?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitAnt.getXmlParam | Rust implementation with shared game objects.
pub(super) fn unit_ant_get_xml_param(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call_super(me.clone(), "UnitAnt", "getXmlParam", vec![s("ant")])?;
    c.call_super(me.clone(), "UnitAnt", "getXmlParam", vec![])?;
    Ok(U)
}

// @as3 ported fe.unit.UnitBloat.getXmlParam | Rust implementation with shared game objects.
pub(super) fn unit_bloat_get_xml_param(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(args.first().cloned().unwrap_or(Null), "String");
    let mut local_node0 = Null;
    let _local_mid = c.coerce(arg_1.clone(), "String");
    c.call_super(me.clone(), "UnitBloat", "getXmlParam", vec![s("bloat")])?;
    c.call_super(me.clone(), "UnitBloat", "getXmlParam", vec![])?;
    local_node0 = c.get(
        c.select(
            c.get(c.get(c.class("AllData"), "d")?, "unit")?,
            |candidate| {
                Ok(c.truth(B(
                    c.equal(c.get(candidate.clone(), "@id")?, c.get(me.clone(), "id")?)
                )))
            },
        )?,
        &c.text(N(0.0)),
    )?;
    if c.truth(c.call(c.get(local_node0.clone(), "un")?, "length", vec![])?) {
        if c.truth(c.call(
            c.get(c.get(local_node0.clone(), "un")?, "@attr")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "attRasst",
                c.get(c.get(local_node0.clone(), "un")?, "@attr")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(local_node0.clone(), "un")?, "@attch")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "attCh",
                c.get(c.get(local_node0.clone(), "un")?, "@attch")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(local_node0.clone(), "un")?, "@shootch")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "shootCh",
                c.get(c.get(local_node0.clone(), "un")?, "@shootch")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(local_node0.clone(), "un")?, "@bulb")?,
            "length",
            vec![],
        )?) {
            c.set(me.clone(), "isEmit", B(true))?;
        }
        if c.truth(c.call(
            c.get(c.get(local_node0.clone(), "un")?, "@gryz")?,
            "length",
            vec![],
        )?) {
            c.set(me.clone(), "gryz", B(true))?;
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitDamager.getXmlParam | Rust implementation with shared game objects.
pub(super) fn unit_damager_get_xml_param(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(args.first().cloned().unwrap_or(Null), "String");
    let mut local_node0 = Null;
    let _local_mid = c.coerce(arg_1.clone(), "String");
    c.call_super(me.clone(), "UnitDamager", "getXmlParam", vec![])?;
    local_node0 = c.get(
        c.select(
            c.get(c.get(c.class("AllData"), "d")?, "unit")?,
            |candidate| {
                Ok(c.truth(B(
                    c.equal(c.get(candidate.clone(), "@id")?, c.get(me.clone(), "id")?)
                )))
            },
        )?,
        &c.text(N(0.0)),
    )?;
    if c.truth(c.call(c.get(local_node0.clone(), "un")?, "length", vec![])?) {
        if c.truth(c.call(
            c.get(c.get(local_node0.clone(), "un")?, "@tip")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "tipDamager",
                c.get(c.get(local_node0.clone(), "un")?, "@tip")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(local_node0.clone(), "un")?, "@skill")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "needSkill",
                c.get(c.get(local_node0.clone(), "un")?, "@skill")?,
            )?;
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitDron.alarma | Rust implementation with shared game objects.
pub(super) fn unit_dron_alarma(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(c.num(args.first().cloned().unwrap_or(N(-c.num(N(1.0))))));
    let arg_2 = N(c.num(args.get(1).cloned().unwrap_or(N(-c.num(N(1.0))))));
    c.call_super(
        me.clone(),
        "UnitDron",
        "alarma",
        vec![arg_1.clone(), arg_2.clone()],
    )?;
    if c.equal(c.get(me.clone(), "sost")?, N(1.0)) {
        c.set(me.clone(), "aiState", N(2.0))?;
        c.set(me.clone(), "aiTCh", N(3.0))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitHellhound.getXmlParam | Rust implementation with shared game objects.
pub(super) fn unit_hellhound_get_xml_param(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call_super(
        me.clone(),
        "UnitHellhound",
        "getXmlParam",
        vec![s("hellhound")],
    )?;
    c.call_super(me.clone(), "UnitHellhound", "getXmlParam", vec![])?;
    Ok(U)
}

// @as3 ported fe.unit.UnitProtect.setHero | Rust implementation with shared game objects.
pub(super) fn unit_protect_set_hero(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(
        c.num(args.first().cloned().unwrap_or(N(1.0))),
    )));
    c.call_super(me.clone(), "UnitProtect", "setHero", vec![arg_1.clone()])?;
    if c.equal(c.get(me.clone(), "hero")?, N(1.0)) {
        c.set(me.clone(), "jump_m", N(500.0))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitRaider.getXmlParam | Rust implementation with shared game objects.
pub(super) fn unit_raider_get_xml_param(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(args.first().cloned().unwrap_or(Null), "String");
    let mut local_node0 = Null;
    let _local_mid = c.coerce(arg_1.clone(), "String");
    c.call_super(
        me.clone(),
        "UnitRaider",
        "getXmlParam",
        vec![c.get(me.clone(), "parentId")?],
    )?;
    c.call_super(me.clone(), "UnitRaider", "getXmlParam", vec![])?;
    local_node0 = c.get(
        c.select(
            c.get(c.get(c.class("AllData"), "d")?, "unit")?,
            |candidate| {
                Ok(c.truth(B(
                    c.equal(c.get(candidate.clone(), "@id")?, c.get(me.clone(), "id")?)
                )))
            },
        )?,
        &c.text(N(0.0)),
    )?;
    if c.truth(c.call(c.get(local_node0.clone(), "vis")?, "length", vec![])?) {
        if c.truth(c.call(
            c.get(c.get(local_node0.clone(), "vis")?, "@telecolor")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "teleColor",
                c.get(c.get(local_node0.clone(), "vis")?, "@telecolor")?,
            )?;
        }
    }
    if c.truth(c.call(c.get(local_node0.clone(), "un")?, "length", vec![])?) {
        if c.truth(c.call(
            c.get(c.get(local_node0.clone(), "un")?, "@flyer")?,
            "length",
            vec![],
        )?) {
            c.set(me.clone(), "flyer", B(true))?;
            c.set(me.clone(), "mostLaz", B(false))?;
        }
        if c.truth(c.call(
            c.get(c.get(local_node0.clone(), "un")?, "@och")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "aiAttackOch",
                c.get(c.get(local_node0.clone(), "un")?, "@och")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(local_node0.clone(), "un")?, "@dist")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "aiDist",
                c.get(c.get(local_node0.clone(), "un")?, "@dist")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(local_node0.clone(), "un")?, "@stalk")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "stalkDist",
                c.get(c.get(local_node0.clone(), "un")?, "@stalk")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(local_node0.clone(), "un")?, "@walker")?,
            "length",
            vec![],
        )?) {
            c.set(me.clone(), "walker", B(true))?;
        }
        if c.truth(c.call(
            c.get(c.get(local_node0.clone(), "un")?, "@sniper")?,
            "length",
            vec![],
        )?) {
            c.set(me.clone(), "sniper", B(true))?;
        }
        if c.truth(c.call(
            c.get(c.get(local_node0.clone(), "un")?, "@gren")?,
            "length",
            vec![],
        )?) {
            c.set(me.clone(), "fearGrenade", B(false))?;
        }
        if c.truth(c.call(
            c.get(c.get(local_node0.clone(), "un")?, "@grenader")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "grenader",
                c.get(c.get(local_node0.clone(), "un")?, "@grenader")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(local_node0.clone(), "un")?, "@drop")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "dropW",
                c.get(c.get(local_node0.clone(), "un")?, "@drop")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(local_node0.clone(), "un")?, "@stay")?,
            "length",
            vec![],
        )?) {
            c.set(me.clone(), "stroll", B(false))?;
        }
        if c.truth(c.call(
            c.get(c.get(local_node0.clone(), "un")?, "@enclweap")?,
            "length",
            vec![],
        )?) {
            c.set(me.clone(), "enclWeap", B(true))?;
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitRaider.alarma | Rust implementation with shared game objects.
pub(super) fn unit_raider_alarma(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(c.num(args.first().cloned().unwrap_or(N(-c.num(N(1.0))))));
    let arg_2 = N(c.num(args.get(1).cloned().unwrap_or(N(-c.num(N(1.0))))));
    if (c.equal(c.get(me.clone(), "sost")?, N(1.0)) && (get_num(c, &me, "aiState")? <= 1.0)) {
        c.call_super(
            me.clone(),
            "UnitRaider",
            "alarma",
            vec![arg_1.clone(), arg_2.clone()],
        )?;
        c.set(
            me.clone(),
            "aiSpok",
            c.bin("+", c.get(me.clone(), "maxSpok")?, N(10.0)),
        )?;
        c.set(me.clone(), "aiState", N(3.0))?;
        c.set(
            me.clone(),
            "shok",
            N((c.num(c.bin("+", N(c.random() * 15.0), N(5.0)))).floor()),
        )?;
        c.set(me.clone(), "areaTestTip", s("raider"))?;
        if !(get_bool(c, &me, "plusObservOk")?) {
            {
                let receiver = me.clone();
                let field = "observ";
                let old = c.get(receiver.clone(), field)?;
                c.set(
                    receiver,
                    field,
                    c.bin("+", old, c.get(me.clone(), "plusObserv")?),
                )?;
            }
            c.set(me.clone(), "plusObservOk", B(true))?;
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitSpriteBot.alarma | Rust implementation with shared game objects.
pub(super) fn unit_sprite_bot_alarma(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(c.num(args.first().cloned().unwrap_or(N(-c.num(N(1.0))))));
    let arg_2 = N(c.num(args.get(1).cloned().unwrap_or(N(-c.num(N(1.0))))));
    c.call_super(
        me.clone(),
        "UnitSpriteBot",
        "alarma",
        vec![arg_1.clone(), arg_2.clone()],
    )?;
    if c.equal(c.get(me.clone(), "sost")?, N(1.0)) {
        c.call(me.clone(), "zlo", vec![])?;
        c.set(me.clone(), "aiTCh", N(3.0))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitTrigger.getXmlParam | Rust implementation with shared game objects.
pub(super) fn unit_trigger_get_xml_param(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(args.first().cloned().unwrap_or(Null), "String");
    let mut local_node0 = Null;
    let _local_mid = c.coerce(arg_1.clone(), "String");
    c.call_super(me.clone(), "UnitTrigger", "getXmlParam", vec![])?;
    local_node0 = c.get(
        c.select(
            c.get(c.get(c.class("AllData"), "d")?, "unit")?,
            |candidate| {
                Ok(c.truth(B(
                    c.equal(c.get(candidate.clone(), "@id")?, c.get(me.clone(), "id")?)
                )))
            },
        )?,
        &c.text(N(0.0)),
    )?;
    if c.truth(c.call(c.get(local_node0.clone(), "un")?, "length", vec![])?) {
        if c.truth(c.call(
            c.get(c.get(local_node0.clone(), "un")?, "@skill")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "needSkill",
                c.get(c.get(local_node0.clone(), "un")?, "@skill")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(local_node0.clone(), "un")?, "@res")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "res",
                c.get(c.get(local_node0.clone(), "un")?, "@res")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(local_node0.clone(), "un")?, "@one")?,
            "length",
            vec![],
        )?) {
            c.set(me.clone(), "one", B(true))?;
        }
        if c.truth(c.call(
            c.get(c.get(local_node0.clone(), "un")?, "@plate")?,
            "length",
            vec![],
        )?) {
            c.set(me.clone(), "trapL", N(1.0))?;
        }
    }
    if c.truth(c.call(c.get(local_node0.clone(), "snd")?, "length", vec![])?) {
        if c.truth(c.call(
            c.get(c.get(local_node0.clone(), "snd")?, "@act")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "sndAct",
                c.get(c.get(local_node0.clone(), "snd")?, "@act")?,
            )?;
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitTurret.setPos | Rust implementation with shared game objects.
pub(super) fn unit_turret_set_pos(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(c.num(arg(args, 0)));
    let arg_2 = N(c.num(arg(args, 1)));
    c.call_super(
        me.clone(),
        "UnitTurret",
        "setPos",
        vec![arg_1.clone(), arg_2.clone()],
    )?;
    if (((c.equal(c.get(me.clone(), "turrettip")?, N(0.0))
        || c.equal(c.get(me.clone(), "turrettip")?, N(4.0)))
        && get_bool(c, &me, "loc")?)
        && !(get_bool(c, &c.get(me.clone(), "loc")?, "active")?))
    {
        c.set(
            me.clone(),
            "osnova",
            c.call(
                c.get(me.clone(), "loc")?,
                "getAbsTile",
                vec![c.get(me.clone(), "X")?, N(get_num(c, &me, "Y")? - 50.0)],
            )?,
        )?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitTurret.findCel | Rust implementation with shared game objects.
pub(super) fn unit_turret_find_cel(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = B(c.truth(args.first().cloned().unwrap_or(B(false))));
    let _value_2 = Null;
    let mut value_3 = Null;
    if (((get_bool(c, &me, "absVis")?
        && c.equal(
            c.get(me.clone(), "loc")?,
            c.get(c.get(c.class("World"), "w")?, "loc")?,
        ))
        && !(get_bool(c, &me, "reprog")?))
        && !(get_bool(c, &me, "sleep")?))
    {
        c.call(
            me.clone(),
            "setCel",
            vec![c.get(c.get(c.class("World"), "w")?, "gg")?],
        )?;
        return Ok(B(true));
    }
    if !(get_bool(c, &me, "reprog")?) {
        return Ok(B(c.truth(c.call_super(
            me.clone(),
            "UnitTurret",
            "findCel",
            vec![arg_1.clone()],
        )?)));
    }
    if (get_num(c, &me, "oduplenie")? > 0.0) {
        return Ok(B(false));
    }
    if ((((get_bool(c, &me, "priorUnit")?
        && c.truth(c.call(me.clone(), "isMeet", vec![c.get(me.clone(), "priorUnit")?])?))
        && (get_num(c, &c.get(me.clone(), "priorUnit")?, "sost")? < 3.0))
        && (get_num(c, &c.get(me.clone(), "priorUnit")?, "hp")? > 0.0))
        && !(get_bool(c, &c.get(me.clone(), "priorUnit")?, "doop")?))
    {
        c.call(me.clone(), "setCel", vec![c.get(me.clone(), "priorUnit")?])?;
        return Ok(B(true));
    }
    for item in c.items(c.get(c.get(me.clone(), "loc")?, "units")?, true)? {
        value_3 = c.coerce(item, "Unit");
        if !((((get_bool(c, &value_3, "disabled")? || (get_num(c, &value_3, "sost")? >= 3.0))
            || c.equal(
                c.get(value_3.clone(), "fraction")?,
                c.get(me.clone(), "fraction")?,
            ))
            || get_bool(c, &value_3, "doop")?)
            || get_bool(c, &value_3, "invis")?)
        {
            if c.truth(c.call(me.clone(), "look", vec![value_3.clone()])?) {
                c.call(me.clone(), "setCel", vec![value_3.clone()])?;
                return Ok(B(true));
            }
        }
    }
    c.set(me.clone(), "celUnit", c.set(me.clone(), "priorUnit", Null)?)?;
    Ok(B(false))
}

// @as3 ported fe.unit.UnitVortex.alarma | Rust implementation with shared game objects.
pub(super) fn unit_vortex_alarma(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(c.num(args.first().cloned().unwrap_or(N(-c.num(N(1.0))))));
    let arg_2 = N(c.num(args.get(1).cloned().unwrap_or(N(-c.num(N(1.0))))));
    c.call_super(
        me.clone(),
        "UnitVortex",
        "alarma",
        vec![arg_1.clone(), arg_2.clone()],
    )?;
    if c.equal(c.get(me.clone(), "sost")?, N(1.0)) {
        c.set(me.clone(), "aiState", N(2.0))?;
        c.set(me.clone(), "aiTCh", N(3.0))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitZombie.getXmlParam | Rust implementation with shared game objects.
pub(super) fn unit_zombie_get_xml_param(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(args.first().cloned().unwrap_or(Null), "String");
    let mut local_node0 = Null;
    let _local_mid = c.coerce(arg_1.clone(), "String");
    c.call_super(me.clone(), "UnitZombie", "getXmlParam", vec![s("zombie")])?;
    c.call_super(me.clone(), "UnitZombie", "getXmlParam", vec![])?;
    local_node0 = c.get(
        c.select(
            c.get(c.get(c.class("AllData"), "d")?, "unit")?,
            |candidate| {
                Ok(c.truth(B(
                    c.equal(c.get(candidate.clone(), "@id")?, c.get(me.clone(), "id")?)
                )))
            },
        )?,
        &c.text(N(0.0)),
    )?;
    if c.truth(c.call(c.get(local_node0.clone(), "un")?, "length", vec![])?) {
        if c.truth(c.call(
            c.get(c.get(local_node0.clone(), "un")?, "@ss")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "superSilaTip",
                c.get(c.get(local_node0.clone(), "un")?, "@ss")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(local_node0.clone(), "un")?, "@glow")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "glowTip",
                c.get(c.get(local_node0.clone(), "un")?, "@glow")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(local_node0.clone(), "un")?, "@res")?,
            "length",
            vec![],
        )?) {
            c.set(me.clone(), "isRes", B(true))?;
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitZombie.setPos | Rust implementation with shared game objects.
pub(super) fn unit_zombie_set_pos(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(c.num(arg(args, 0)));
    let arg_2 = N(c.num(arg(args, 1)));
    c.call_super(
        me.clone(),
        "UnitZombie",
        "setPos",
        vec![arg_1.clone(), arg_2.clone()],
    )?;
    if ((get_bool(c, &me, "digger")? && get_bool(c, &me, "loc")?)
        && !(get_bool(c, &c.get(me.clone(), "loc")?, "active")?))
    {
        c.set(
            me.clone(),
            "kop1",
            c.call(
                c.get(me.clone(), "loc")?,
                "getAbsTile",
                vec![
                    N(get_num(c, &me, "X")? - 10.0),
                    c.bin("+", c.get(me.clone(), "Y")?, N(10.0)),
                ],
            )?,
        )?;
        c.set(
            me.clone(),
            "kop2",
            c.call(
                c.get(me.clone(), "loc")?,
                "getAbsTile",
                vec![
                    c.bin("+", c.get(me.clone(), "X")?, N(10.0)),
                    c.bin("+", c.get(me.clone(), "Y")?, N(10.0)),
                ],
            )?,
        )?;
        if ((get_num(c, &c.get(me.clone(), "kop1")?, "phis")? > 0.0)
            && (get_num(c, &c.get(me.clone(), "kop2")?, "phis")? > 0.0))
        {
            c.set(me.clone(), "zak", B(true))?;
            c.call(me.clone(), "zakop", vec![])?;
        } else {
            c.set(me.clone(), "zak", B(false))?;
            if c.equal(c.get(me.clone(), "digger")?, N(2.0)) {
                c.call(me.clone(), "exterminate", vec![])?;
            }
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitZombie.alarma | Rust implementation with shared game objects.
pub(super) fn unit_zombie_alarma(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(c.num(args.first().cloned().unwrap_or(N(-c.num(N(1.0))))));
    let arg_2 = N(c.num(args.get(1).cloned().unwrap_or(N(-c.num(N(1.0))))));
    if c.equal(c.get(me.clone(), "digger")?, N(3.0)) {
        return Ok(U);
    }
    if (c.equal(c.get(me.clone(), "sost")?, N(1.0))
        && ((get_num(c, &me, "aiState")? <= 1.0) || c.equal(c.get(me.clone(), "aiState")?, N(5.0))))
    {
        c.call_super(
            me.clone(),
            "UnitZombie",
            "alarma",
            vec![arg_1.clone(), arg_2.clone()],
        )?;
        if c.equal(c.get(me.clone(), "aiState")?, N(5.0)) {
            c.set(me.clone(), "aiState", N(6.0))?;
            c.set(me.clone(), "aiTCh", N(24.0))?;
        } else {
            if !c.equal(c.get(me.clone(), "aiState")?, N(6.0)) {
                c.set(
                    me.clone(),
                    "aiSpok",
                    c.bin("+", c.get(me.clone(), "maxSpok")?, N(10.0)),
                )?;
                c.set(me.clone(), "aiState", N(3.0))?;
                c.set(
                    me.clone(),
                    "shok",
                    N((c.num(c.bin("+", N(c.random() * 15.0), N(5.0)))).floor()),
                )?;
            }
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitZombie.initBurn | Rust implementation with shared game objects.
pub(super) fn unit_zombie_init_burn(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(c.num(arg(args, 0)))));
    if !is_nullish(&c.get(me.clone(), "burn")?) {
        return Ok(U);
    }
    if get_bool(c, &me, "vlight")? {
        c.set(c.get(me.clone(), "vlight")?, "visible", B(false))?;
    }
    c.call_super(me.clone(), "UnitZombie", "initBurn", vec![arg_1.clone()])?;
    Ok(U)
}
