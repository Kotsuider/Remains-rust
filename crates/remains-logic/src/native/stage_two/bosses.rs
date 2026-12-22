use super::*;

// @as3 ported fe.unit.UnitBossAlicorn.setLevel | Rust implementation with shared game objects.
pub(super) fn unit_boss_alicorn_set_level(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    set_level(c, me, args, Boss::Alicorn)
}

// @as3 ported fe.unit.UnitBossAlicorn.throwTele | Rust implementation with shared game objects.
pub(super) fn unit_boss_alicorn_throw_tele(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_1 = Null;
    let mut value_2 = N(f64::NAN);
    let mut _value_3 = U;
    if get_bool(c, &me, "teleObj")? {
        value_2 = N(c.num(c.get(me.clone(), "throwForce")?));
        if (get_num(c, &c.get(me.clone(), "teleObj")?, "massa")? > 1.0) {
            value_2 = N(get_num(c, &me, "throwForce")?
                / (get_num(c, &c.get(me.clone(), "teleObj")?, "massa")?).sqrt());
        }
        if ((get_num(c, &c.get(me.clone(), "teleObj")?, "X")? < 200.0)
            || c.truth(c.bin(
                ">",
                c.get(c.get(me.clone(), "teleObj")?, "X")?,
                N(get_num(c, &c.get(me.clone(), "loc")?, "limX")? - 200.0),
            )))
        {
            value_2 = N(c.num(c.bin("*", value_2.clone(), N(0.6))));
        }
        if c.truth(c.cast(c.get(me.clone(), "teleObj")?, "Unit", true)) {
            value_1 = c.object(&[
                ("x", N(100.0 * get_num(c, &me, "storona")?)),
                ("y", N(-c.num(N(30.0)))),
            ]);
        } else {
            value_1 = c.object(&[
                (
                    "x",
                    N(get_num(c, &me, "celX")? - get_num(c, &c.get(me.clone(), "teleObj")?, "X")?),
                ),
                (
                    "y",
                    N((get_num(c, &me, "celY")?
                        - (get_num(c, &c.get(me.clone(), "teleObj")?, "Y")?
                            - (get_num(c, &c.get(me.clone(), "teleObj")?, "scY")? / 2.0)))
                        - ((get_num(c, &me, "celX")?
                            - get_num(c, &c.get(me.clone(), "teleObj")?, "X")?)
                        .abs()
                            / 4.0)),
                ),
            ]);
        }
        if c.truth(c.cast(c.get(me.clone(), "teleObj")?, "UnitPlayer", true)) {
            c.set(
                c.cast(c.get(me.clone(), "teleObj")?, "UnitPlayer", false),
                "damWall",
                N(get_num(c, &me, "dam")? / 2.0),
            )?;
            c.set(
                c.cast(c.get(me.clone(), "teleObj")?, "UnitPlayer", false),
                "t_throw",
                N(30.0),
            )?;
        }
        if c.truth(c.cast(c.get(me.clone(), "teleObj")?, "Box", true)) {
            c.set(
                c.cast(c.get(me.clone(), "teleObj")?, "Box", false),
                "isThrow",
                B(true),
            )?;
        }
        c.call(me.clone(), "norma", vec![value_1.clone(), value_2.clone()])?;
        _value_3 = N(0.0);
        {
            let receiver = c.get(me.clone(), "teleObj")?;
            let field = "dx";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin("+", old, c.get(value_1.clone(), "x")?),
            )?;
        }
        {
            let receiver = c.get(me.clone(), "teleObj")?;
            let field = "dy";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin("+", old, c.get(value_1.clone(), "y")?),
            )?;
        }
        c.call(me.clone(), "dropTeleObj", vec![])?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitBossDron.setLevel | Rust implementation with shared game objects.
pub(super) fn unit_boss_dron_set_level(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    set_level(c, me, args, Boss::Drone)
}

// @as3 ported fe.unit.UnitBossEncl.setLevel | Rust implementation with shared game objects.
pub(super) fn unit_boss_encl_set_level(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    set_level(c, me, args, Boss::Enclave)
}

// @as3 ported fe.unit.UnitBossEncl.animate | Rust implementation with shared game objects.
pub(super) fn unit_boss_encl_animate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let _value_1 = N(f64::from(to_i32(c.num(N(0.0)))));
    let mut value_2 = B(false);
    value_2 = B(false);
    if get_bool(c, &me, "isFly")? {
        c.set(me.clone(), "animState", s("fly"))?;
    } else {
        c.set(me.clone(), "animState", s("stay"))?;
    }
    if !c.equal(
        c.get(me.clone(), "animState")?,
        c.get(me.clone(), "animState2")?,
    ) {
        c.call(
            c.get(
                c.get(me.clone(), "anims")?,
                &c.text(c.get(me.clone(), "animState")?),
            )?,
            "restart",
            vec![],
        )?;
        c.set(me.clone(), "animState2", c.get(me.clone(), "animState")?)?;
    }
    if !(get_bool(
        c,
        &c.get(
            c.get(me.clone(), "anims")?,
            &c.text(c.get(me.clone(), "animState")?),
        )?,
        "st",
    )?) {
        if c.truth(value_2.clone()) {
            c.call(
                me.clone(),
                "blit",
                vec![
                    c.get(
                        c.get(
                            c.get(me.clone(), "anims")?,
                            &c.text(c.get(me.clone(), "animState")?),
                        )?,
                        "id",
                    )?,
                    N((get_num(
                        c,
                        &c.get(
                            c.get(me.clone(), "anims")?,
                            &c.text(c.get(me.clone(), "animState")?),
                        )?,
                        "maxf",
                    )? - get_num(
                        c,
                        &c.get(
                            c.get(me.clone(), "anims")?,
                            &c.text(c.get(me.clone(), "animState")?),
                        )?,
                        "f",
                    )?) - 1.0),
                ],
            )?;
        } else {
            c.call(
                me.clone(),
                "blit",
                vec![
                    c.get(
                        c.get(
                            c.get(me.clone(), "anims")?,
                            &c.text(c.get(me.clone(), "animState")?),
                        )?,
                        "id",
                    )?,
                    c.get(
                        c.get(
                            c.get(me.clone(), "anims")?,
                            &c.text(c.get(me.clone(), "animState")?),
                        )?,
                        "f",
                    )?,
                ],
            )?;
        }
    }
    c.call(
        c.get(
            c.get(me.clone(), "anims")?,
            &c.text(c.get(me.clone(), "animState")?),
        )?,
        "step",
        vec![],
    )?;
    Ok(U)
}

// @as3 ported fe.unit.UnitBossNecr.setLevel | Rust implementation with shared game objects.
pub(super) fn unit_boss_necr_set_level(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    set_level(c, me, args, Boss::Necromancer)
}

// @as3 ported fe.unit.UnitBossNecr.resetProtect | Rust implementation with shared game objects.
pub(super) fn unit_boss_necr_reset_protect(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.set(me.clone(), "superInvis", B(false))?;
    c.set(
        me.clone(),
        "isVis",
        c.set(me.clone(), "levitPoss", B(true))?,
    )?;
    c.set(
        me.clone(),
        "isShadow",
        c.set(
            me.clone(),
            "invulner",
            c.set(me.clone(), "transp", B(false))?,
        )?,
    )?;
    c.call(me.clone(), "setVis", vec![])?;
    Ok(U)
}

// @as3 ported fe.unit.UnitBossRaider.setLevel | Rust implementation with shared game objects.
pub(super) fn unit_boss_raider_set_level(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    set_level(c, me, args, Boss::Raider)
}

// @as3 ported fe.unit.UnitBossUltra.setLevel | Rust implementation with shared game objects.
pub(super) fn unit_boss_ultra_set_level(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    set_level(c, me, args, Boss::Ultra)
}

#[derive(Copy, Clone, PartialEq)]
enum Boss {
    Alicorn,
    Drone,
    Enclave,
    Necromancer,
    Raider,
    Ultra,
}

fn multiply(c: &Runtime, obj: &V, field: &str, factor: f64) -> Result<()> {
    let value = get_num(c, obj, field)? * factor;
    c.set(obj.clone(), field, N(value))?;
    Ok(())
}

fn set_level(c: &Runtime, me: V, args: &[V], boss: Boss) -> Result<V> {
    let class = match boss {
        Boss::Alicorn => "UnitBossAlicorn",
        Boss::Drone => "UnitBossDron",
        Boss::Enclave => "UnitBossEncl",
        Boss::Necromancer => "UnitBossNecr",
        Boss::Raider => "UnitBossRaider",
        Boss::Ultra => "UnitBossUltra",
    };
    c.call_super(
        me.clone(),
        class,
        "setLevel",
        vec![N(super::super::arg_i32(c, args, 0, 0).into())],
    )?;
    let level = get_num(c, &me, "level")?;
    if boss == Boss::Necromancer {
        c.set(me.clone(), "healHp", N(get_num(c, &me, "maxhp")? / 10.0))?;
    }
    let game = c.get(c.get(c.class("World"), "w")?, "game")?;
    let difficulty = match super::super::get_i32(c, &game, "globalDif")? {
        3 => 1.2,
        4 => 1.5,
        _ => 1.0,
    };
    let hp = N(get_num(c, &me, "hp")? * difficulty);
    c.set(me.clone(), "maxhp", hp.clone())?;
    c.set(me.clone(), "hp", hp)?;
    if matches!(boss, Boss::Drone | Boss::Ultra) {
        multiply(c, &me, "shitMaxHp", (1.0 + level * 0.12) * difficulty)?;
    }
    multiply(c, &me, "dam", difficulty)?;
    let secondary = (1.0 + level * 0.07) * difficulty;
    if boss == Boss::Alicorn {
        let weapon = c.get(c.get(me.clone(), "weaps")?, "1")?;
        if c.truth(weapon.clone()) {
            multiply(c, &weapon, "damage", secondary)?;
        }
    }
    let explosives: &[&str] = match boss {
        Boss::Drone => &["thWeapon"],
        Boss::Ultra => &["dopWeapon", "gasWeapon", "thWeapon"],
        _ => &[],
    };
    for key in explosives {
        let weapon = c.get(me.clone(), key)?;
        if c.truth(weapon.clone()) {
            multiply(c, &weapon, "damageExpl", secondary)?;
            multiply(c, &weapon, "damage", secondary)?;
        }
    }
    if boss != Boss::Drone && get_bool(c, &me, "currentWeapon")? {
        multiply(
            c,
            &c.get(me.clone(), "currentWeapon")?,
            "damage",
            difficulty,
        )?;
        if boss == Boss::Ultra {
            multiply(c, &c.get(me, "currentWeapon2")?, "damage", difficulty)?;
        }
    }
    Ok(U)
}
