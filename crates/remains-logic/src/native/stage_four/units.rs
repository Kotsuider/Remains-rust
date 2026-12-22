use super::*;

// @as3 ported fe.unit.Unit.getXmlParam | Rust implementation with shared game objects.
pub(super) fn unit_get_xml_param(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(args.first().cloned().unwrap_or(Null), "String");
    let mut local_node0 = U;
    let mut local_set_opts = B(false);
    let mut local_node = Null;
    let mut local_xbl = Null;
    let mut local_i = U;
    let mut local_mid = c.coerce(arg_1.clone(), "String");
    local_set_opts = B(false);
    if get_bool(
        c,
        &c.get(c.class("Unit"), "opts")?,
        &c.text(c.get(me.clone(), "id")?),
    )? {
        c.set(
            me.clone(),
            "opt",
            c.get(
                c.get(c.class("Unit"), "opts")?,
                &c.text(c.get(me.clone(), "id")?),
            )?,
        )?;
        c.set(
            me.clone(),
            "begvulner",
            c.get(
                c.get(c.class("Unit"), "begvulners")?,
                &c.text(c.get(me.clone(), "id")?),
            )?,
        )?;
    } else {
        c.set(me.clone(), "opt", c.object(&[]))?;
        c.set(
            c.get(c.class("Unit"), "opts")?,
            &c.text(c.get(me.clone(), "id")?),
            c.get(me.clone(), "opt")?,
        )?;
        c.set(me.clone(), "begvulner", c.array(vec![]))?;
        c.set(
            c.get(c.class("Unit"), "begvulners")?,
            &c.text(c.get(me.clone(), "id")?),
            c.get(me.clone(), "begvulner")?,
        )?;
        local_set_opts = B(true);
    }
    if is_nullish(&local_mid) {
        local_mid = c.coerce(c.get(me.clone(), "id")?, "String");
    }
    local_node0 = c.get(
        c.select(
            c.get(c.get(c.class("AllData"), "d")?, "unit")?,
            |candidate| {
                Ok(c.truth(B(
                    c.equal(c.get(candidate.clone(), "@id")?, local_mid.clone())
                )))
            },
        )?,
        "0",
    )?;
    if (c.truth(local_mid.clone()) && !(get_bool(c, &me, "uniqName")?)) {
        c.set(
            me.clone(),
            "nazv",
            c.call(c.class("Res"), "txt", vec![s("u"), local_mid.clone()])?,
        )?;
    }
    if c.truth(c.call(c.get(local_node0.clone(), "@fraction")?, "length", vec![])?) {
        c.set(
            me.clone(),
            "fraction",
            c.get(local_node0.clone(), "@fraction")?,
        )?;
    }
    c.set(c.get(me.clone(), "inter")?, "cont", local_mid.clone())?;
    if (c.truth(c.call(c.get(local_node0.clone(), "@cont")?, "length", vec![])?)
        && get_bool(c, &me, "inter")?)
    {
        c.set(
            c.get(me.clone(), "inter")?,
            "cont",
            c.get(local_node0.clone(), "@cont")?,
        )?;
    }
    if c.equal(
        c.get(me.clone(), "fraction")?,
        c.get(c.class("Unit"), "F_PLAYER")?,
    ) {
        c.set(me.clone(), "warn", N(0.0))?;
    }
    if c.truth(c.call(c.get(local_node0.clone(), "@xp")?, "length", vec![])?) {
        c.set(
            me.clone(),
            "xp",
            N(get_num(c, &local_node0, "@xp")? * get_num(c, &c.class("World"), "unitXPMult")?),
        )?;
    }
    let physics = c.get(local_node0.clone(), "phis")?;
    if c.truth(c.call(physics.clone(), "length", vec![])?) {
        apply_body(c, &me, c.get(physics, "0")?)?;
    }
    c.set(me.clone(), "massa", c.get(me.clone(), "massaFix")?)?;
    if (get_num(c, &me, "massa")? >= 1.0) {
        c.set(me.clone(), "destroy", N(0.0))?;
    }
    if c.truth(c.call(c.get(local_node0.clone(), "move")?, "length", vec![])?) {
        local_node = c.get(c.get(local_node0.clone(), "move")?, "0")?;
        if c.truth(c.call(c.get(local_node.clone(), "@speed")?, "length", vec![])?) {
            c.set(me.clone(), "maxSpeed", c.get(local_node.clone(), "@speed")?)?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@run")?, "length", vec![])?) {
            c.set(me.clone(), "runSpeed", c.get(local_node.clone(), "@run")?)?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@accel")?, "length", vec![])?) {
            c.set(me.clone(), "accel", c.get(local_node.clone(), "@accel")?)?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@jump")?, "length", vec![])?) {
            c.set(me.clone(), "jumpdy", c.get(local_node.clone(), "@jump")?)?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@knocked")?, "length", vec![])?) {
            c.set(
                me.clone(),
                "knocked",
                c.get(local_node.clone(), "@knocked")?,
            )?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@plav")?, "length", vec![])?) {
            c.set(
                me.clone(),
                "plav",
                B(get_num(c, &local_node, "@plav")? > 0.0),
            )?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@brake")?, "length", vec![])?) {
            c.set(me.clone(), "brake", c.get(local_node.clone(), "@brake")?)?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@levit")?, "length", vec![])?) {
            c.set(
                me.clone(),
                "levitPoss",
                B(get_num(c, &local_node, "@levit")? > 0.0),
            )?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@levit_max")?, "length", vec![])?) {
            c.set(
                me.clone(),
                "levit_max",
                c.get(local_node.clone(), "@levit_max")?,
            )?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@levitaccel")?, "length", vec![])?) {
            c.set(
                me.clone(),
                "levitaccel",
                c.get(local_node.clone(), "@levitaccel")?,
            )?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@float")?, "length", vec![])?) {
            c.set(me.clone(), "ddyPlav", c.get(local_node.clone(), "@float")?)?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@porog")?, "length", vec![])?) {
            c.set(me.clone(), "porog", c.get(local_node.clone(), "@porog")?)?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@fixed")?, "length", vec![])?) {
            c.set(
                me.clone(),
                "fixed",
                B(get_num(c, &local_node, "@fixed")? > 0.0),
            )?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@damwall")?, "length", vec![])?) {
            c.set(
                me.clone(),
                "damWall",
                c.get(local_node.clone(), "@damwall")?,
            )?;
        }
    }
    if c.truth(c.call(c.get(local_node0.clone(), "comb")?, "length", vec![])?) {
        local_node = c.get(c.get(local_node0.clone(), "comb")?, "0")?;
        if c.truth(c.call(c.get(local_node.clone(), "@hp")?, "length", vec![])?) {
            c.set(
                me.clone(),
                "hp",
                c.set(
                    me.clone(),
                    "maxhp",
                    N(get_num(c, &local_node, "@hp")? * get_num(c, &me, "hpmult")?),
                )?,
            )?;
        }
        if (!c.equal(
            c.get(me.clone(), "fraction")?,
            c.get(c.class("Unit"), "F_PLAYER")?,
        ) && (get_num(
            c,
            &c.get(c.get(c.class("World"), "w")?, "game")?,
            "globalDif",
        )? <= 1.0))
        {
            if c.equal(
                c.get(c.get(c.get(c.class("World"), "w")?, "game")?, "globalDif")?,
                N(0.0),
            ) {
                {
                    let receiver = me.clone();
                    let field = "maxhp";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(receiver, field, c.bin("*", old, N(0.4)))?;
                }
            }
            if c.equal(
                c.get(c.get(c.get(c.class("World"), "w")?, "game")?, "globalDif")?,
                N(1.0),
            ) {
                {
                    let receiver = me.clone();
                    let field = "maxhp";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(receiver, field, c.bin("*", old, N(0.7)))?;
                }
            }
            c.set(me.clone(), "hp", c.get(me.clone(), "maxhp")?)?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@skin")?, "length", vec![])?) {
            c.set(me.clone(), "skin", c.get(local_node.clone(), "@skin")?)?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@armor")?, "length", vec![])?) {
            c.set(me.clone(), "armor", c.get(local_node.clone(), "@armor")?)?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@marmor")?, "length", vec![])?) {
            c.set(me.clone(), "marmor", c.get(local_node.clone(), "@marmor")?)?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@aqual")?, "length", vec![])?) {
            c.set(
                me.clone(),
                "armor_qual",
                c.get(local_node.clone(), "@aqual")?,
            )?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@armorhp")?, "length", vec![])?) {
            c.set(
                me.clone(),
                "armor_hp",
                c.set(
                    me.clone(),
                    "armor_maxhp",
                    N(get_num(c, &local_node, "@armorhp")? * get_num(c, &me, "hpmult")?),
                )?,
            )?;
        } else {
            c.set(
                me.clone(),
                "armor_hp",
                c.set(me.clone(), "armor_maxhp", c.get(me.clone(), "hp")?)?,
            )?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@krep")?, "length", vec![])?) {
            c.set(
                me.clone(),
                "weaponKrep",
                c.get(local_node.clone(), "@krep")?,
            )?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@dexter")?, "length", vec![])?) {
            c.set(me.clone(), "dexter", c.get(local_node.clone(), "@dexter")?)?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@damage")?, "length", vec![])?) {
            c.set(me.clone(), "dam", c.get(local_node.clone(), "@damage")?)?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@tipdam")?, "length", vec![])?) {
            c.set(
                me.clone(),
                "tipDamage",
                c.get(local_node.clone(), "@tipdam")?,
            )?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@skill")?, "length", vec![])?) {
            c.set(
                me.clone(),
                "weaponSkill",
                c.get(local_node.clone(), "@skill")?,
            )?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@raddamage")?, "length", vec![])?) {
            c.set(
                me.clone(),
                "radDamage",
                c.get(local_node.clone(), "@raddamage")?,
            )?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@vision")?, "length", vec![])?) {
            c.set(me.clone(), "vision", c.get(local_node.clone(), "@vision")?)?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@observ")?, "length", vec![])?) {
            {
                let receiver = me.clone();
                let field = "observ";
                let old = c.get(receiver.clone(), field)?;
                c.set(
                    receiver,
                    field,
                    c.bin("+", old, c.get(local_node.clone(), "@observ")?),
                )?;
            }
        }
        if c.truth(c.call(c.get(local_node.clone(), "@ear")?, "length", vec![])?) {
            c.set(me.clone(), "ear", c.get(local_node.clone(), "@ear")?)?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@levitatk")?, "length", vec![])?) {
            c.set(
                me.clone(),
                "levitAttack",
                c.get(local_node.clone(), "@levitatk")?,
            )?;
        }
    }
    if c.truth(c.call(c.get(local_node0.clone(), "vulner")?, "length", vec![])?) {
        local_node = c.get(c.get(local_node0.clone(), "vulner")?, "0")?;
        if c.truth(c.call(c.get(local_node.clone(), "@bul")?, "length", vec![])?) {
            c.set(
                c.get(me.clone(), "vulner")?,
                &c.text(c.get(c.class("Unit"), "D_BUL")?),
                c.get(local_node.clone(), "@bul")?,
            )?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@blade")?, "length", vec![])?) {
            c.set(
                c.get(me.clone(), "vulner")?,
                &c.text(c.get(c.class("Unit"), "D_BLADE")?),
                c.get(local_node.clone(), "@blade")?,
            )?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@phis")?, "length", vec![])?) {
            c.set(
                c.get(me.clone(), "vulner")?,
                &c.text(c.get(c.class("Unit"), "D_PHIS")?),
                c.get(local_node.clone(), "@phis")?,
            )?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@fire")?, "length", vec![])?) {
            c.set(
                c.get(me.clone(), "vulner")?,
                &c.text(c.get(c.class("Unit"), "D_FIRE")?),
                c.get(local_node.clone(), "@fire")?,
            )?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@expl")?, "length", vec![])?) {
            c.set(
                c.get(me.clone(), "vulner")?,
                &c.text(c.get(c.class("Unit"), "D_EXPL")?),
                c.get(local_node.clone(), "@expl")?,
            )?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@laser")?, "length", vec![])?) {
            c.set(
                c.get(me.clone(), "vulner")?,
                &c.text(c.get(c.class("Unit"), "D_LASER")?),
                c.get(local_node.clone(), "@laser")?,
            )?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@plasma")?, "length", vec![])?) {
            c.set(
                c.get(me.clone(), "vulner")?,
                &c.text(c.get(c.class("Unit"), "D_PLASMA")?),
                c.get(local_node.clone(), "@plasma")?,
            )?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@venom")?, "length", vec![])?) {
            c.set(
                c.get(me.clone(), "vulner")?,
                &c.text(c.get(c.class("Unit"), "D_VENOM")?),
                c.get(local_node.clone(), "@venom")?,
            )?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@emp")?, "length", vec![])?) {
            c.set(
                c.get(me.clone(), "vulner")?,
                &c.text(c.get(c.class("Unit"), "D_EMP")?),
                c.get(local_node.clone(), "@emp")?,
            )?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@spark")?, "length", vec![])?) {
            c.set(
                c.get(me.clone(), "vulner")?,
                &c.text(c.get(c.class("Unit"), "D_SPARK")?),
                c.get(local_node.clone(), "@spark")?,
            )?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@acid")?, "length", vec![])?) {
            c.set(
                c.get(me.clone(), "vulner")?,
                &c.text(c.get(c.class("Unit"), "D_ACID")?),
                c.get(local_node.clone(), "@acid")?,
            )?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@cryo")?, "length", vec![])?) {
            c.set(
                c.get(me.clone(), "vulner")?,
                &c.text(c.get(c.class("Unit"), "D_CRIO")?),
                c.get(local_node.clone(), "@cryo")?,
            )?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@poison")?, "length", vec![])?) {
            c.set(
                c.get(me.clone(), "vulner")?,
                &c.text(c.get(c.class("Unit"), "D_POISON")?),
                c.get(local_node.clone(), "@poison")?,
            )?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@bleed")?, "length", vec![])?) {
            c.set(
                c.get(me.clone(), "vulner")?,
                &c.text(c.get(c.class("Unit"), "D_BLEED")?),
                c.get(local_node.clone(), "@bleed")?,
            )?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@fang")?, "length", vec![])?) {
            c.set(
                c.get(me.clone(), "vulner")?,
                &c.text(c.get(c.class("Unit"), "D_FANG")?),
                c.get(local_node.clone(), "@fang")?,
            )?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@pink")?, "length", vec![])?) {
            c.set(
                c.get(me.clone(), "vulner")?,
                &c.text(c.get(c.class("Unit"), "D_PINK")?),
                c.get(local_node.clone(), "@pink")?,
            )?;
        }
    }
    if c.truth(c.call(c.get(local_node0.clone(), "vis")?, "length", vec![])?) {
        local_node = c.get(c.get(local_node0.clone(), "vis")?, "0")?;
        if c.equal(c.get(local_node.clone(), "@sex")?, s("w")) {
            c.set(me.clone(), "msex", B(false))?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@blit")?, "length", vec![])?) {
            c.set(me.clone(), "blitId", c.get(local_node.clone(), "@blit")?)?;
            if (get_num(c, &local_node, "@sprX")? > 0.0) {
                c.set(me.clone(), "blitX", c.get(local_node.clone(), "@sprX")?)?;
            }
            if (get_num(c, &local_node, "@sprY")? > 0.0) {
                c.set(me.clone(), "blitY", c.get(local_node.clone(), "@sprY")?)?;
            } else {
                c.set(me.clone(), "blitY", c.get(local_node.clone(), "@sprX")?)?;
            }
            if c.truth(c.call(c.get(local_node.clone(), "@sprDX")?, "length", vec![])?) {
                c.set(me.clone(), "blitDX", c.get(local_node.clone(), "@sprDX")?)?;
            }
            if c.truth(c.call(c.get(local_node.clone(), "@sprDY")?, "length", vec![])?) {
                c.set(me.clone(), "blitDY", c.get(local_node.clone(), "@sprDY")?)?;
            }
        }
        if c.truth(c.call(c.get(local_node.clone(), "@replic")?, "length", vec![])?) {
            c.set(
                me.clone(),
                "id_replic",
                c.get(local_node.clone(), "@replic")?,
            )?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@noise")?, "length", vec![])?) {
            c.set(me.clone(), "noiseRun", c.get(local_node.clone(), "@noise")?)?;
        }
    }
    if c.truth(c.call(c.get(local_node0.clone(), "snd")?, "length", vec![])?) {
        local_node = c.get(c.get(local_node0.clone(), "snd")?, "0")?;
        if c.truth(c.call(c.get(local_node.clone(), "@music")?, "length", vec![])?) {
            c.set(me.clone(), "sndMusic", c.get(local_node.clone(), "@music")?)?;
            c.set(me.clone(), "sndMusicPrior", N(1.0))?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@musicp")?, "length", vec![])?) {
            c.set(
                me.clone(),
                "sndMusicPrior",
                c.get(local_node.clone(), "@musicp")?,
            )?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@die")?, "length", vec![])?) {
            c.set(me.clone(), "sndDie", c.get(local_node.clone(), "@die")?)?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@run")?, "length", vec![])?) {
            c.set(me.clone(), "sndRun", c.get(local_node.clone(), "@run")?)?;
        }
    }
    if c.truth(c.call(c.get(local_node0.clone(), "param")?, "length", vec![])?) {
        local_node = c.get(c.get(local_node0.clone(), "param")?, "0")?;
        if c.truth(c.call(c.get(local_node.clone(), "@invulner")?, "length", vec![])?) {
            c.set(
                me.clone(),
                "invulner",
                B(get_num(c, &local_node, "@invulner")? > 0.0),
            )?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@overlook")?, "length", vec![])?) {
            c.set(
                me.clone(),
                "overLook",
                B(get_num(c, &local_node, "@overlook")? > 0.0),
            )?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@sats")?, "length", vec![])?) {
            c.set(
                me.clone(),
                "isSats",
                B(get_num(c, &local_node, "@sats")? > 0.0),
            )?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@acttrap")?, "length", vec![])?) {
            c.set(
                me.clone(),
                "activateTrap",
                c.get(local_node.clone(), "@acttrap")?,
            )?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@npc")?, "length", vec![])?) {
            c.set(me.clone(), "npc", B(get_num(c, &local_node, "@npc")? > 0.0))?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@trup")?, "length", vec![])?) {
            c.set(
                me.clone(),
                "trup",
                B(get_num(c, &local_node, "@trup")? > 0.0),
            )?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@blood")?, "length", vec![])?) {
            c.set(me.clone(), "blood", c.get(local_node.clone(), "@blood")?)?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@retdam")?, "length", vec![])?) {
            c.set(
                me.clone(),
                "retDamage",
                B(get_num(c, &local_node, "@retdam")? > 0.0),
            )?;
        }
        if c.truth(c.call(c.get(local_node.clone(), "@hero")?, "length", vec![])?) {
            c.set(me.clone(), "mHero", B(true))?;
            c.set(me.clone(), "id_name", c.get(local_node.clone(), "@hero")?)?;
        }
        if c.truth(local_set_opts.clone()) {
            if c.truth(c.call(c.get(local_node.clone(), "@pony")?, "length", vec![])?) {
                c.set(c.get(me.clone(), "opt")?, "pony", B(true))?;
            }
            if c.truth(c.call(c.get(local_node.clone(), "@zombie")?, "length", vec![])?) {
                c.set(c.get(me.clone(), "opt")?, "zombie", B(true))?;
            }
            if c.truth(c.call(c.get(local_node.clone(), "@robot")?, "length", vec![])?) {
                c.set(c.get(me.clone(), "opt")?, "robot", B(true))?;
            }
            if c.truth(c.call(c.get(local_node.clone(), "@insect")?, "length", vec![])?) {
                c.set(c.get(me.clone(), "opt")?, "insect", B(true))?;
            }
            if c.truth(c.call(c.get(local_node.clone(), "@monster")?, "length", vec![])?) {
                c.set(c.get(me.clone(), "opt")?, "monster", B(true))?;
            }
            if c.truth(c.call(c.get(local_node.clone(), "@alicorn")?, "length", vec![])?) {
                c.set(c.get(me.clone(), "opt")?, "alicorn", B(true))?;
            }
            if c.truth(c.call(c.get(local_node.clone(), "@mech")?, "length", vec![])?) {
                c.set(c.get(me.clone(), "opt")?, "mech", B(true))?;
                c.set(me.clone(), "mech", B(true))?;
            }
            if c.truth(c.call(c.get(local_node.clone(), "@hbonus")?, "length", vec![])?) {
                c.set(c.get(me.clone(), "opt")?, "hbonus", B(true))?;
            }
            if c.truth(c.call(c.get(local_node.clone(), "@izvrat")?, "length", vec![])?) {
                c.set(c.get(me.clone(), "opt")?, "izvrat", B(true))?;
            }
        }
    }
    if c.equal(c.get(me.clone(), "blood")?, N(0.0)) {
        c.set(
            c.get(me.clone(), "vulner")?,
            &c.text(c.get(c.class("Unit"), "D_BLEED")?),
            N(0.0),
        )?;
    }
    if get_bool(c, &me, "opt")? {
        if (get_bool(c, &c.get(me.clone(), "opt")?, "robot")?
            || get_bool(c, &c.get(me.clone(), "opt")?, "mech")?)
        {
            c.set(
                c.get(me.clone(), "vulner")?,
                &c.text(c.get(c.class("Unit"), "D_NECRO")?),
                c.set(
                    c.get(me.clone(), "vulner")?,
                    &c.text(c.get(c.class("Unit"), "D_BLEED")?),
                    c.set(
                        c.get(me.clone(), "vulner")?,
                        &c.text(c.get(c.class("Unit"), "D_VENOM")?),
                        c.set(
                            c.get(me.clone(), "vulner")?,
                            &c.text(c.get(c.class("Unit"), "D_POISON")?),
                            N(0.0),
                        )?,
                    )?,
                )?,
            )?;
        }
    }
    if c.truth(c.call(c.get(local_node0.clone(), "blit")?, "length", vec![])?) {
        if is_nullish(&c.get(me.clone(), "anims")?) {
            c.set(me.clone(), "anims", c.array(vec![]))?;
        }
        for item in c.items(c.get(local_node0.clone(), "blit")?, true)? {
            local_xbl = c.coerce(item, "XML");
            c.set(
                c.get(me.clone(), "anims")?,
                &c.text(c.get(local_xbl.clone(), "@id")?),
                c.create("BlitAnim", vec![local_xbl.clone()])?,
            )?;
        }
    }
    if c.truth(local_set_opts.clone()) {
        local_i = N(0.0);
        while c.truth(c.bin("<", local_i.clone(), c.get(c.class("Unit"), "kolVulners")?)) {
            c.tick()?;
            c.set(
                c.get(me.clone(), "begvulner")?,
                &c.text(local_i.clone()),
                c.get(c.get(me.clone(), "vulner")?, &c.text(local_i.clone()))?,
            )?;
            local_i = c.bin("+", local_i.clone(), N(1.0));
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.Unit.setPos | Rust implementation with shared game objects.
pub(super) fn unit_set_pos(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let (x, y) = (c.num(arg(args, 0)), c.num(arg(args, 1)));
    let half_width = get_num(c, &me, "scX")? / 2.;
    let height = get_num(c, &me, "scY")?;
    for (key, value) in [
        ("X", x),
        ("Y", y),
        ("X1", x - half_width),
        ("X2", x + half_width),
        ("Y1", y - height),
        ("Y2", y),
    ] {
        c.set(me.clone(), key, N(value))?;
    }
    c.call(me, "setCel", vec![])?;
    Ok(U)
}

// @as3 ported fe.unit.Unit.outLoc | Rust implementation with shared game objects.
pub(super) fn unit_out_loc(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    if arg_i32(c, args, 0, 0) != 3 || get_bool(c, &me, "isFly")? || get_bool(c, &me, "levit")? {
        return Ok(B(false));
    }
    let loc = c.get(me.clone(), "loc")?;
    let jump = get_num(c, &me, "jumpdy")?;
    let dead = get_num(c, &me, "sost")? == 3.;
    if dead || jump <= 0. || get_bool(c, &loc, "bezdna")? {
        c.set(me.clone(), "disabled", B(true))?;
        c.set(me.clone(), "dy", N(0.))?;
        if dead {
            c.set(me.clone(), "sost", N(4.))?;
            c.call(loc, "remObj", vec![me.clone()])?;
        }
        c.call(me, "remVisual", vec![])?;
    } else {
        let speed = get_num(c, &me, "storona")? * get_num(c, &me, "maxSpeed")?;
        c.set(me.clone(), "dy", N(-jump))?;
        c.set(me, "dx", N(speed))?;
    }
    Ok(B(false))
}

// @as3 ported fe.unit.Unit.alarma | Rust implementation with shared game objects.
pub(super) fn unit_alarma(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let x = arg_num(c, args, 0, -1.);
    let y = arg_num(c, args, 1, -1.);
    c.set(me.clone(), "oduplenie", N(0.))?;
    if x > 0. && y > 0. && is_nullish(&c.get(me.clone(), "celUnit")?) {
        c.call(me, "setCel", vec![Null, N(x), N(y)])?;
    }
    Ok(U)
}

// @as3 ported fe.unit.Unit.initBurn | Rust implementation with shared game objects.
pub(super) fn unit_init_burn(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(c.num(arg(args, 0)))));
    if !is_nullish(&c.get(me.clone(), "burn")?) {
        return Ok(U);
    }
    c.call(me.clone(), "remVisual", vec![])?;
    c.set(
        me.clone(),
        "burn",
        c.create("Desintegr", vec![me.clone(), arg_1.clone()])?,
    )?;
    c.set(me.clone(), "childObjs", c.array(vec![]))?;
    c.call(me.clone(), "addVisual", vec![])?;
    c.set(me.clone(), "levitPoss", B(false))?;
    c.call(me.clone(), "setVisPos", vec![])?;
    Ok(U)
}

// @as3 ported fe.unit.Unit.findCel | Rust implementation with shared game objects.
pub(super) fn unit_find_cel(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = B(c.truth(args.first().cloned().unwrap_or(B(false))));
    let mut value_2 = Null;
    let mut value_3 = N(f64::NAN);
    let mut value_4 = N(f64::NAN);
    if (get_num(c, &me, "oduplenie")? > 0.0) {
        return Ok(B(false));
    }
    if (((((get_bool(c, &me, "priorUnit")?
        && c.truth(c.call(me.clone(), "isMeet", vec![c.get(me.clone(), "priorUnit")?])?))
        && !c.equal(
            c.get(c.get(me.clone(), "priorUnit")?, "fraction")?,
            c.get(me.clone(), "fraction")?,
        ))
        && (get_num(c, &c.get(me.clone(), "priorUnit")?, "sost")? < 3.0))
        && c.truth(c.bin(
            ">",
            c.get(c.get(me.clone(), "priorUnit")?, "hp")?,
            N(-c.num(c.get(c.get(me.clone(), "priorUnit")?, "maxhp")?)),
        )))
        && (!(get_bool(c, &c.get(me.clone(), "priorUnit")?, "doop")?)
            || get_bool(c, &c.get(me.clone(), "priorUnit")?, "levit")?))
    {
        value_2 = c.get(me.clone(), "priorUnit")?;
    } else {
        if !((c.truth(c.call(
            me.clone(),
            "isMeet",
            vec![c.get(c.get(me.clone(), "loc")?, "gg")?],
        )?) && !(get_bool(c, &c.get(c.get(me.clone(), "loc")?, "gg")?, "invulner")?))
            && !c.equal(
                c.get(me.clone(), "fraction")?,
                c.get(c.class("Unit"), "F_PLAYER")?,
            ))
        {
            return Ok(B(false));
        }
        value_2 = c.get(c.get(me.clone(), "loc")?, "gg")?;
    }
    if get_bool(c, &value_2, "player")? {
        value_3 = N(c.num(c.call(me.clone(), "listen", vec![value_2.clone()])?));
        if c.truth(value_3.clone()) {
            c.call(
                c.cast(value_2.clone(), "UnitPlayer", false),
                "observation",
                vec![value_3.clone()],
            )?;
        }
        value_4 = N(c.num(c.call(
            me.clone(),
            "look",
            vec![value_2.clone(), {
                let lhs = c.get(me.clone(), "overLook")?;
                if !c.truth(lhs.clone()) {
                    arg_1.clone()
                } else {
                    lhs
                }
            }],
        )?));
        if (c.num(value_4.clone()) > 0.0) {
            c.call(
                c.cast(value_2.clone(), "UnitPlayer", false),
                "observation",
                vec![value_4.clone(), c.get(me.clone(), "observ")?],
            )?;
            if c.truth(c.bin(
                ">=",
                c.get(c.cast(value_2.clone(), "UnitPlayer", false), "obs")?,
                c.get(c.cast(value_2.clone(), "UnitPlayer", false), "maxObs")?,
            )) {
                c.call(me.clone(), "setCel", vec![value_2.clone()])?;
                return Ok(B(true));
            }
        } else {
            if (c.num(value_3.clone()) > 0.0) {
                if c.truth(c.bin(
                    ">=",
                    c.get(c.cast(value_2.clone(), "UnitPlayer", false), "obs")?,
                    c.get(c.cast(value_2.clone(), "UnitPlayer", false), "maxObs")?,
                )) {
                    c.call(
                        me.clone(),
                        "setCel",
                        vec![
                            Null,
                            c.bin(
                                "+",
                                c.get(value_2.clone(), "X")?,
                                N((c.random() - 0.5) * 200.0),
                            ),
                            c.bin(
                                "+",
                                c.get(value_2.clone(), "Y")?,
                                N((c.random() - 0.5) * 200.0),
                            ),
                        ],
                    )?;
                }
                if (c.num(value_3.clone()) > 1.0) {
                    return Ok(B(true));
                }
            }
        }
    } else {
        if (c.num(c.call(
            me.clone(),
            "look",
            vec![value_2.clone(), {
                let lhs = c.get(me.clone(), "overLook")?;
                if !c.truth(lhs.clone()) {
                    arg_1.clone()
                } else {
                    lhs
                }
            }],
        )?) > 0.5)
        {
            c.call(me.clone(), "setCel", vec![value_2.clone()])?;
            return Ok(B(true));
        }
    }
    c.set(me.clone(), "celUnit", Null)?;
    c.set(me.clone(), "priorUnit", Null)?;
    Ok(B(false))
}

/// AS3 keeps the standing width and halves the height when crouch sizes are omitted.
fn apply_body(c: &Runtime, unit: &V, node: V) -> Result<()> {
    let number = |key: &str| -> Result<Option<f64>> {
        let attr = c.get(node.clone(), key)?;
        Ok(c.truth(c.call(attr.clone(), "length", vec![])?)
            .then(|| c.num(attr)))
    };
    for (attr, standing, current) in [("@sX", "stayX", "scX"), ("@sY", "stayY", "scY")] {
        if let Some(size) = number(attr)? {
            c.set(unit.clone(), current, N(size))?;
            c.set(unit.clone(), standing, N(size))?;
        }
    }
    let width = number("@sitX")?.unwrap_or(get_num(c, unit, "stayX")?);
    let height = number("@sitY")?.unwrap_or(get_num(c, unit, "stayY")? / 2.);
    c.set(unit.clone(), "sitX", N(width))?;
    c.set(unit.clone(), "sitY", N(height))?;
    if let Some(mass) = number("@massa")? {
        c.set(unit.clone(), "massaMove", N(mass / 50.))?;
    }
    let fixed = number("@massafix")?
        .map(|m| m / 50.)
        .unwrap_or(get_num(c, unit, "massaMove")?);
    c.set(unit.clone(), "massaFix", N(fixed))?;
    Ok(())
}
