use super::*;

// @as3 ported fe.weapon.WThrow.attack | Rust implementation with shared game objects.
pub(super) fn w_throw_attack(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = B(c.truth(args.first().cloned().unwrap_or(B(false))));
    let mut value_2 = U;
    if (((!(c.truth(arg_1.clone())) && !(get_bool(c, &c.get(c.class("World"), "w")?, "alicorn")?))
        && !(get_bool(c, &me, "auto")?))
        && (get_num(c, &me, "t_auto")? > 0.0))
    {
        c.set(me.clone(), "t_auto", N(3.0))?;
        return Ok(B(false));
    }
    c.set(me.clone(), "skillConf", N(1.0))?;
    if (get_bool(c, &c.get(me.clone(), "owner")?, "player")?
        && get_bool(c, &c.get(c.class("World"), "w")?, "weaponsLevelsOff")?)
    {
        if get_bool(c, &me, "lvlNoUse")? {
            if c.truth(c.bin(
                "<",
                c.call(
                    c.get(
                        c.cast(c.get(me.clone(), "owner")?, "UnitPlayer", false),
                        "pers",
                    )?,
                    "getWeapLevel",
                    vec![c.get(me.clone(), "skill")?],
                )?,
                c.get(me.clone(), "lvl")?,
            )) {
                c.call(
                    c.get(c.get(c.class("World"), "w")?, "gui")?,
                    "infoText",
                    vec![s("weaponSkillLevel")],
                )?;
                return Ok(B(false));
            }
        } else {
            value_2 = N(get_num(c, &me, "lvl")?
                - c.num(c.call(
                    c.get(
                        c.cast(c.get(me.clone(), "owner")?, "UnitPlayer", false),
                        "pers",
                    )?,
                    "getWeapLevel",
                    vec![c.get(me.clone(), "skill")?],
                )?));
            if c.equal(value_2.clone(), N(1.0)) {
                c.set(me.clone(), "skillConf", N(0.75))?;
            } else {
                if c.equal(value_2.clone(), N(2.0)) {
                    c.set(me.clone(), "skillConf", N(0.5))?;
                } else {
                    if (c.num(value_2.clone()) > 2.0) {
                        c.call(
                            c.get(c.get(c.class("World"), "w")?, "gui")?,
                            "infoText",
                            vec![s("weaponSkillLevel")],
                        )?;
                        return Ok(B(false));
                    }
                }
            }
        }
    }
    if (get_num(c, &me, "t_attack")? <= 0.0) {
        if c.truth(c.call(me.clone(), "getAmmo", vec![])?) {
            c.set(me.clone(), "t_attack", c.get(me.clone(), "rapid")?)?;
        }
    }
    Ok(B(true))
}

// @as3 ported fe.weapon.Weapon.Weapon | Rust implementation with shared game objects.
pub(super) fn weapon_weapon(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let arg_2 = c.coerce(arg(args, 1), "String");
    let arg_3 = N(f64::from(to_i32(
        c.num(args.get(2).cloned().unwrap_or(N(0.0))),
    )));
    c.set(me.clone(), "sloy", N(2.0))?;
    c.set(me.clone(), "owner", arg_1.clone())?;
    c.set(me.clone(), "id", arg_2.clone())?;
    c.set(me.clone(), "variant", arg_3.clone())?;
    c.set(me.clone(), "opt", c.object(&[]))?;
    c.set(me.clone(), "trasser", c.create("Trasser", vec![])?)?;
    c.call(me.clone(), "getXmlParam", vec![])?;
    c.call(me.clone(), "setNull", vec![])?;
    if !(get_bool(c, &arg_1, "player")?) {
        c.set(me.clone(), "auto", B(true))?;
    }
    Ok(U)
}

// @as3 ported fe.weapon.Weapon.updVariant | Rust implementation with shared game objects.
pub(super) fn weapon_upd_variant(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(c.num(arg(args, 0)))));
    if (get_num(c, &me, "uniq")? < 0.0) {
        return Ok(U);
    }
    c.set(me.clone(), "variant", arg_1.clone())?;
    if (get_bool(c, &c.get(me.clone(), "owner")?, "player")?
        && c.equal(
            c.get(c.get(c.get(c.class("World"), "w")?, "gg")?, "currentWeapon")?,
            me.clone(),
        ))
    {
        c.call(me.clone(), "remVisual", vec![])?;
    }
    c.call(me.clone(), "getXmlParam", vec![])?;
    if (get_bool(c, &c.get(me.clone(), "owner")?, "player")?
        && c.equal(
            c.get(c.get(c.get(c.class("World"), "w")?, "gg")?, "currentWeapon")?,
            me.clone(),
        ))
    {
        c.call(me.clone(), "addVisual", vec![])?;
        c.call(
            c.get(c.get(c.class("World"), "w")?, "gg")?,
            "weaponLevit",
            vec![],
        )?;
    }
    Ok(U)
}

// @as3 ported fe.weapon.Weapon.checkAvail | Rust implementation with shared game objects.
pub(super) fn weapon_check_avail(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let player = c.cast(c.get(me.clone(), "owner")?, "UnitPlayer", false);
    let stats = c.get(player, "pers")?;
    let skill = c.get(me.clone(), "skill")?;
    let proficiency = c.num(c.call(stats.clone(), "getWeapLevel", vec![skill])?);
    let deny = |key: &str| {
        let gui = c.get(c.get(c.class("World"), "w")?, "gui")?;
        c.call(gui, "infoText", vec![s(key), Null, Null, B(false)])?;
        Ok(B(false))
    };
    match get_num(c, &me, "lvl")? - proficiency {
        1.0 => {
            c.set(me.clone(), "skillConf", N(0.8))?;
        }
        2.0 => {
            c.set(me.clone(), "skillConf", N(0.6))?;
        }
        diff if diff > 2. => return deny("weaponSkillLevel"),
        _ => {}
    }
    if get_bool(c, &me, "perslvl")? && get_num(c, &stats, "level")? < get_num(c, &me, "perslvl")? {
        return deny("persLevel");
    }
    Ok(B(true))
}

// @as3 ported fe.weapon.Weapon.unloadWeapon | Rust implementation with shared game objects.
pub(super) fn weapon_unload_weapon(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let owner = c.get(me.clone(), "owner")?;
    if !c.truth(owner.clone())
        || !get_bool(c, &owner, "player")?
        || !get_bool(c, &me, "holder")?
        || !get_bool(c, &me, "hold")?
    {
        return Ok(U);
    }
    let ammo = c.text(c.get(me.clone(), "ammo")?);
    if matches!(ammo.as_str(), "" | "recharg" | "not") {
        return Ok(U);
    }
    let world = c.get(c.class("World"), "w")?;
    c.call(
        c.get(world.clone(), "gui")?,
        "infoText",
        vec![
            s("unloadWeapon"),
            c.get(me.clone(), "nazv")?,
            Null,
            B(false),
        ],
    )?;
    let rounds = get_num(c, &me, "hold")?;
    let carried = c.get(c.cast(owner, "UnitPlayer", false), "invent")?;
    let stack = c.get(c.get(carried, "items")?, &ammo)?;
    c.set(stack.clone(), "kol", N(get_num(c, &stack, "kol")? + rounds))?;
    let inventory = c.get(world, "invent")?;
    let mass = c.get(inventory.clone(), "mass")?;
    let item = c.get(c.get(inventory, "items")?, &ammo)?;
    let weight = get_num(c, &mass, "2")? + get_num(c, &item, "mass")? * rounds;
    c.set(mass, "2", N(weight))?;
    c.set(me.clone(), "hold", N(0.))?;
    let sound = c.get(me.clone(), "sndReload")?;
    if !c.equal(sound.clone(), s("")) {
        c.call(
            c.class("Snd"),
            "ps",
            vec![sound, c.get(me.clone(), "X")?, c.get(me, "Y")?],
        )?;
    }
    Ok(U)
}

// @as3 ported fe.weapon.Weapon.write | Rust implementation with shared game objects.
pub(super) fn weapon_write(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut local_s = s("");
    local_s = c.coerce(
        c.bin("+", local_s.clone(), c.get(me.clone(), "id")?),
        "String",
    );
    if (get_num(c, &me, "variant")? > 0.0) {
        local_s = c.coerce(
            c.bin(
                "+",
                local_s.clone(),
                c.bin("+", s("^"), c.get(me.clone(), "variant")?),
            ),
            "String",
        );
    }
    local_s = c.coerce(c.bin("+", local_s.clone(), s("\t")), "String");
    local_s = c.coerce(
        c.bin(
            "+",
            local_s.clone(),
            c.bin("+", c.get(me.clone(), "nazv")?, s("\t")),
        ),
        "String",
    );
    local_s = c.coerce(
        c.bin(
            "+",
            local_s.clone(),
            c.bin("+", c.get(me.clone(), "skill")?, s("\t")),
        ),
        "String",
    );
    if (get_num(c, &me, "lvl")? > 0.0) {
        local_s = c.coerce(
            c.bin(
                "+",
                local_s.clone(),
                c.bin("+", c.get(me.clone(), "lvl")?, s("\t")),
            ),
            "String",
        );
    } else {
        if (c.equal(c.get(me.clone(), "tip")?, N(5.0)) && (get_num(c, &me, "variant")? > 0.0)) {
            local_s = c.coerce(
                c.bin(
                    "+",
                    local_s.clone(),
                    c.bin(
                        "+",
                        c.bin("+", c.get(me.clone(), "perslvl")?, N(7.0)),
                        s("\t"),
                    ),
                ),
                "String",
            );
        } else {
            local_s = c.coerce(
                c.bin(
                    "+",
                    local_s.clone(),
                    c.bin("+", c.get(me.clone(), "perslvl")?, s("\t")),
                ),
                "String",
            );
        }
    }
    if (get_num(c, &me, "damage")? > 0.0) {
        local_s = c.coerce(
            c.bin("+", local_s.clone(), c.get(me.clone(), "damage")?),
            "String",
        );
    }
    if (get_num(c, &me, "kol")? > 1.0) {
        local_s = c.coerce(
            c.bin(
                "+",
                local_s.clone(),
                c.bin("+", c.bin("+", s(" [x"), c.get(me.clone(), "kol")?), s("]")),
            ),
            "String",
        );
    }
    if (get_num(c, &me, "damageExpl")? > 0.0) {
        local_s = c.coerce(
            c.bin(
                "+",
                local_s.clone(),
                c.bin(
                    "+",
                    c.bin("+", s("("), c.get(me.clone(), "damageExpl")?),
                    s(" взр) "),
                ),
            ),
            "String",
        );
    }
    local_s = c.coerce(c.bin("+", local_s.clone(), s("\t")), "String");
    local_s = c.coerce(
        c.bin(
            "+",
            local_s.clone(),
            c.bin(
                "+",
                c.call(N(30.0 / get_num(c, &me, "rapid")?), "toFixed", vec![N(1.0)])?,
                s("\t"),
            ),
        ),
        "String",
    );
    local_s = c.coerce(
        c.bin(
            "+",
            local_s.clone(),
            c.bin(
                "+",
                c.call(
                    N(((c.num(c.bin(
                        "+",
                        c.get(me.clone(), "damage")?,
                        c.get(me.clone(), "damageExpl")?,
                    )) * get_num(c, &me, "kol")?)
                        * 30.0)
                        / get_num(c, &me, "rapid")?),
                    "toFixed",
                    vec![N(1.0)],
                )?,
                s("\t"),
            ),
        ),
        "String",
    );
    local_s = c.coerce(
        c.bin(
            "+",
            local_s.clone(),
            c.bin(
                "+",
                c.call(
                    c.class("Res"),
                    "pipText",
                    vec![c.bin("+", s("tipdam"), c.get(me.clone(), "tipDamage")?)],
                )?,
                s("\t"),
            ),
        ),
        "String",
    );
    local_s = c.coerce(
        c.bin(
            "+",
            local_s.clone(),
            c.bin(
                "+",
                c.call(
                    c.class("Math"),
                    "round",
                    vec![N(get_num(c, &me, "critCh")? * 100.0)],
                )?,
                s("%\t"),
            ),
        ),
        "String",
    );
    local_s = c.coerce(
        c.bin(
            "+",
            local_s.clone(),
            c.bin(
                "+",
                c.call(
                    c.class("Math"),
                    "round",
                    vec![N(get_num(c, &me, "precision")? / 40.0)],
                )?,
                s("\t"),
            ),
        ),
        "String",
    );
    local_s = c.coerce(
        c.bin(
            "+",
            local_s.clone(),
            c.bin("+", c.get(me.clone(), "pier")?, s("\t")),
        ),
        "String",
    );
    if c.equal(c.get(me.clone(), "tip")?, N(5.0)) {
        local_s = c.coerce(
            c.bin(
                "+",
                local_s.clone(),
                c.bin(
                    "+",
                    c.bin("+", s("магия\t"), c.get(me.clone(), "mana")?),
                    s("\t"),
                ),
            ),
            "String",
        );
    } else {
        if !c.equal(c.get(me.clone(), "ammo")?, s("")) {
            local_s = c.coerce(
                c.bin(
                    "+",
                    local_s.clone(),
                    c.bin(
                        "+",
                        c.call(
                            c.class("Res"),
                            "txt",
                            vec![s("i"), c.get(me.clone(), "ammo")?],
                        )?,
                        s("\t"),
                    ),
                ),
                "String",
            );
        } else {
            local_s = c.coerce(c.bin("+", local_s.clone(), s("\t")), "String");
        }
        if (get_num(c, &me, "holder")? > 0.0) {
            local_s = c.coerce(
                c.bin("+", local_s.clone(), c.get(me.clone(), "holder")?),
                "String",
            );
            if (get_num(c, &me, "rashod")? > 1.0) {
                local_s = c.coerce(
                    c.bin(
                        "+",
                        local_s.clone(),
                        c.bin(
                            "+",
                            c.bin("+", s(" (-"), c.get(me.clone(), "rashod")?),
                            s(")"),
                        ),
                    ),
                    "String",
                );
            }
        }
        local_s = c.coerce(c.bin("+", local_s.clone(), s("\t")), "String");
    }
    local_s = c.coerce(
        c.bin("+", local_s.clone(), c.get(me.clone(), "satsCons")?),
        "String",
    );
    if (get_num(c, &me, "satsQue")? > 1.0) {
        local_s = c.coerce(
            c.bin(
                "+",
                local_s.clone(),
                c.bin(
                    "+",
                    c.bin("+", s(" [x"), c.get(me.clone(), "satsQue")?),
                    s("]"),
                ),
            ),
            "String",
        );
    }
    local_s = c.coerce(c.bin("+", local_s.clone(), s("\t")), "String");
    if (get_bool(c, &me, "opt")? && get_bool(c, &c.get(me.clone(), "opt")?, "perk")?) {
        local_s = c.coerce(
            c.bin(
                "+",
                local_s.clone(),
                c.call(
                    c.class("Res"),
                    "txt",
                    vec![s("e"), c.get(c.get(me.clone(), "opt")?, "perk")?],
                )?,
            ),
            "String",
        );
    }
    local_s = c.coerce(c.bin("+", local_s.clone(), s("\t")), "String");
    if (get_num(c, &me, "tip")? < 4.0) {
        local_s = c.coerce(
            c.bin(
                "+",
                local_s.clone(),
                c.bin("+", c.get(me.clone(), "maxhp")?, s("\t")),
            ),
            "String",
        );
    } else {
        local_s = c.coerce(c.bin("+", local_s.clone(), s("\t")), "String");
    }
    if c.equal(c.get(me.clone(), "tip")?, N(4.0)) {
        local_s = c.coerce(
            c.bin(
                "+",
                local_s.clone(),
                c.bin(
                    "+",
                    c.get(
                        c.select(
                            c.get(c.get(c.class("AllData"), "d")?, "item")?,
                            |candidate| {
                                Ok(c.truth(B(c.equal(
                                    c.get(candidate.clone(), "@id")?,
                                    c.get(me.clone(), "id")?,
                                ))))
                            },
                        )?,
                        "@price",
                    )?,
                    s("\t"),
                ),
            ),
            "String",
        );
    } else {
        if (!c.equal(c.get(me.clone(), "tip")?, N(5.0)) && (get_num(c, &me, "variant")? > 0.0)) {
            local_s = c.coerce(
                c.bin(
                    "+",
                    local_s.clone(),
                    c.bin("+", N(get_num(c, &me, "price")? * 3.0), s("\t")),
                ),
                "String",
            );
        } else {
            local_s = c.coerce(
                c.bin(
                    "+",
                    local_s.clone(),
                    c.bin("+", c.get(me.clone(), "price")?, s("\t")),
                ),
                "String",
            );
        }
    }
    Ok(c.coerce(local_s.clone(), "String"))
}
