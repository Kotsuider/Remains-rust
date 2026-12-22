use super::*;

// @as3 ported fe.unit.UnitEncl.animate | Rust implementation with shared game objects.
pub(super) fn unit_encl_animate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    animate(c, me, Actor::Encl)
}

// @as3 ported fe.unit.UnitEqd.animate | Rust implementation with shared game objects.
pub(super) fn unit_eqd_animate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    animate(c, me, Actor::Eqd)
}

// @as3 ported fe.unit.UnitHellhound.look | Rust implementation with shared game objects.
pub(super) fn unit_hellhound_look(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let arg_2 = B(c.truth(args.get(1).cloned().unwrap_or(B(true))));
    let arg_3 = N(c.num(args.get(2).cloned().unwrap_or(N(0.0))));
    let arg_4 = N(c.num(args.get(3).cloned().unwrap_or(N(0.0))));
    if (get_bool(c, &arg_1, "player")?
        && c.truth(c.bin(
            "<",
            c.get(me.clone(), "rasst2")?,
            N(get_num(c, &me, "nuh")? * get_num(c, &me, "nuh")?),
        )))
    {
        return Ok(N(20.0));
    }
    Ok(N(c.num(c.call_super(
        me.clone(),
        "UnitHellhound",
        "look",
        vec![arg_1.clone(), arg_2.clone(), arg_3.clone(), arg_4.clone()],
    )?)))
}

// @as3 ported fe.unit.UnitHellhound.animate | Rust implementation with shared game objects.
pub(super) fn unit_hellhound_animate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    animate(c, me, Actor::Hellhound)
}

// @as3 ported fe.unit.UnitProtect.animate | Rust implementation with shared game objects.
pub(super) fn unit_protect_animate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    animate(c, me, Actor::Protect)
}

// @as3 ported fe.unit.UnitRaider.save | Rust implementation with shared game objects.
pub(super) fn unit_raider_save(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    saves::extend_save(c, me, "UnitRaider", &["tr", "weap"])
}

// @as3 ported fe.unit.UnitRaider.setWeaponPos | Rust implementation with shared game objects.
pub(super) fn unit_raider_set_weapon_pos(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(
        c.num(args.first().cloned().unwrap_or(N(0.0))),
    )));
    let mut value_2 = Null;
    c.call_super(
        me.clone(),
        "UnitRaider",
        "setWeaponPos",
        vec![arg_1.clone()],
    )?;
    if (!(get_bool(c, &me, "enclWeap")?)
        && ((c.equal(arg_1.clone(), N(1.0)) || c.equal(arg_1.clone(), N(2.0)))
            || c.equal(arg_1.clone(), N(4.0))))
    {
        value_2 = c.get(
            c.get(
                c.get(me.clone(), "wPos")?,
                &c.text(c.get(
                    c.get(
                        c.get(me.clone(), "anims")?,
                        &c.text(c.get(me.clone(), "animState")?),
                    )?,
                    "id",
                )?),
            )?,
            &c.text(N((get_num(
                c,
                &c.get(
                    c.get(me.clone(), "anims")?,
                    &c.text(c.get(me.clone(), "animState")?),
                )?,
                "f",
            )?)
            .floor())),
        )?;
        c.set(
            me.clone(),
            "weaponX",
            c.bin(
                "+",
                c.get(me.clone(), "X")?,
                N(c.num(c.bin(
                    "+",
                    c.get(value_2.clone(), "x")?,
                    c.get(c.get(me.clone(), "visBmp")?, "x")?,
                )) * get_num(c, &me, "storona")?),
            ),
        )?;
        c.set(
            me.clone(),
            "weaponY",
            c.bin(
                "+",
                c.bin("+", c.get(me.clone(), "Y")?, c.get(value_2.clone(), "y")?),
                c.get(c.get(me.clone(), "visBmp")?, "y")?,
            ),
        )?;
        c.set(me.clone(), "weaponR", c.get(value_2.clone(), "r")?)?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitRaider.animate | Rust implementation with shared game objects.
pub(super) fn unit_raider_animate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    animate(c, me, Actor::Raider)
}

// @as3 ported fe.unit.UnitRanger.animate | Rust implementation with shared game objects.
pub(super) fn unit_ranger_animate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    animate(c, me, Actor::Ranger)
}

#[derive(Clone, Copy, PartialEq)]
enum Actor {
    Encl,
    Eqd,
    Hellhound,
    Protect,
    Raider,
    Ranger,
}

fn animate(c: &Runtime, me: V, actor: Actor) -> Result<V> {
    use Actor::*;
    let num = |key| get_num(c, &me, key);
    let flag = |key| get_bool(c, &me, key);
    let grounded = flag("stay")?;
    let dying = matches!(num("sost")?, 2. | 3.);
    if !dying && matches!(actor, Eqd | Protect) {
        c.set(c.get(me.clone(), "vis")?, "visible", B(true))?;
    }
    let state = if dying {
        let old = c.text(c.get(me.clone(), "animState")?);
        if !grounded {
            "death"
        } else if matches!(old.as_str(), "fall" | "death") {
            "fall"
        } else {
            "die"
        }
    } else if grounded {
        let speed = num("dx")?.abs();
        match actor {
            Hellhound if flag("isSit")? => {
                if speed > 1. {
                    "polz"
                } else {
                    "sit"
                }
            }
            Hellhound if speed > 6. => "run",
            Hellhound if speed > 1. => "walk",
            Hellhound => "stay",
            _ if speed == 0. => "stay",
            Eqd if speed < 4. => "walk",
            Eqd if speed > 9. => "run",
            Protect if speed < 3. => "walk",
            Protect | Eqd => "trot",
            Raider | Ranger if num("aiState")? == 7. => "stay",
            Raider | Ranger
                if (num("attackerType")? == 0. && flag("aiAttack")?) || num("aiState")? == 8. =>
            {
                "run"
            }
            _ if flag("walker")? && (num("aiState")? <= 1. || num("aiState")? == 4.) => "walk",
            _ => "trot",
        }
    } else {
        match actor {
            Encl if flag("isFly")? || flag("aiPlav")? || flag("levit")? => "fly",
            Encl => "stay",
            Protect if num("jump_n")? > 5. => "fly",
            Raider if flag("flyer")? => {
                if flag("isFly")? {
                    "derg"
                } else {
                    "stay"
                }
            }
            Raider if flag("levit")? => "derg",
            Hellhound if flag("isLaz")? => "laz",
            Raider | Ranger if flag("isLaz")? && flag("mostLaz")? => "laz",
            Raider if flag("aiPlav")? => "plav",
            _ => "jump",
        }
    };
    c.set(me.clone(), "animState", s(state))?;
    let anim = c.get(c.get(me.clone(), "anims")?, state)?;
    let sound = match (actor, state) {
        (_, "laz") => 3,
        (Hellhound, _) => 0,
        (Eqd | Protect, "walk") => 4,
        (_, "run") => 2,
        (_, "walk" | "trot") => 1,
        _ => 0,
    };
    if sound != 0 {
        c.call(
            me.clone(),
            "sndStep",
            vec![c.get(anim.clone(), "f")?, N(f64::from(sound))],
        )?;
    }
    if state == "jump" && actor != Protect {
        c.call(
            anim.clone(),
            "setStab",
            vec![N((num("dy")? * 0.6 + 8.) / 16.)],
        )?;
    }
    if !c.equal(s(state), c.get(me.clone(), "animState2")?) {
        c.call(anim.clone(), "restart", vec![])?;
        c.set(me.clone(), "animState2", s(state))?;
    }
    if !get_bool(c, &anim, "st")? {
        let reverse = matches!(
            (actor, state),
            (Encl | Eqd, "trot") | (Protect | Eqd, "walk")
        ) && num("aiNapr")? * num("storona")? < 0.;
        let mut frame = get_num(c, &anim, "f")?;
        if reverse {
            frame = get_num(c, &anim, "maxf")? - frame - 1.;
        }
        c.call(me, "blit", vec![c.get(anim.clone(), "id")?, N(frame)])?;
    }
    c.call(anim, "step", vec![])?;
    Ok(U)
}
