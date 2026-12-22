use super::*;

// @as3 ported fe.inter.Sats.getPrec | Rust implementation with shared game objects.
pub(super) fn sats_get_prec(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let target = arg(args, 0);
    let player = c.get(me.clone(), "gg")?;
    let weapon = c.get(me.clone(), "weapon")?;
    let skills = c.get(c.get(player.clone(), "pers")?, "weaponSkills")?;
    let skill = c.get(skills, &c.text(c.get(weapon.clone(), "skill")?))?;
    let dx = get_num(c, &weapon, "X")? - get_num(c, &target, "X")?;
    let dy = get_num(c, &weapon, "Y")? - get_num(c, &target, "Y")?;
    let distance = (dx * dx + dy * dy).sqrt();
    let confidence = get_num(c, &me, "skillConf")?;
    let dexterity = get_num(c, &target, "dexter")? + 0.1;
    let mut chance = 1.0;
    if get_num(c, &weapon, "precision")? > 0.0 {
        let precision = c.call(weapon.clone(), "resultPrec", vec![N(1.0), skill.clone()])?;
        chance = c.num(precision) / distance / dexterity * confidence;
    }
    let near = get_num(c, &weapon, "antiprec")?;
    if near > 0.0 && distance < near {
        chance = (distance / near * 0.75 + 0.25) / dexterity * confidence;
    }
    let deviation = get_num(c, &weapon, "deviation")?;
    let penalty = get_num(c, &player, "mazil")?;
    if deviation > 0.0 || penalty > 0.0 {
        let angle = get_num(c, &target, "scY")?.atan2(distance) * 180.0 / std::f64::consts::PI;
        let spread = deviation / (c.num(skill) + 0.01) + penalty;
        if spread > angle {
            chance = chance * angle / spread;
        }
    }
    // Preserve Flash comparisons for NaN and the order of the two caps.
    if chance > 0.95 {
        chance = 0.95;
    }
    if chance > confidence {
        chance = confidence;
    }
    Ok(N(chance))
}

// @as3 ported fe.inter.SatsCel.SatsCel | Rust implementation with shared game objects.
pub(super) fn sats_cel_sats_cel(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let arg_2 = N(c.num(arg(args, 1)));
    let arg_3 = N(c.num(arg(args, 2)));
    let arg_4 = N(c.num(arg(args, 3)));
    let arg_5 = N(f64::from(to_i32(
        c.num(args.get(4).cloned().unwrap_or(N(1.0))),
    )));
    let mut value_6 = N(f64::from(to_i32(c.num(N(0.0)))));
    c.set(me.clone(), "sloy", N(5.0))?;
    c.set(
        me.clone(),
        "loc",
        c.get(c.get(c.class("World"), "w")?, "loc")?,
    )?;
    value_6 = N(f64::from(to_i32(c.num(N(10.0)))));
    if is_nullish(&arg_1) {
        c.set(me.clone(), "vis", c.create("satsCel", vec![])?)?;
        c.set(me.clone(), "X", arg_2.clone())?;
        c.set(me.clone(), "Y", arg_3.clone())?;
        c.set(c.get(me.clone(), "vis")?, "x", c.get(me.clone(), "X")?)?;
        c.set(c.get(me.clone(), "vis")?, "y", c.get(me.clone(), "Y")?)?;
    } else {
        c.set(me.clone(), "un", arg_1.clone())?;
        c.set(me.clone(), "vis", c.create("satsUnCel", vec![])?)?;
        {
            let receiver = c.get(me.clone(), "un")?;
            let field = "n";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("+", old, N(1.0)))?;
        }
        c.call(me.clone(), "run", vec![])?;
        c.set(
            c.get(me.clone(), "vis")?,
            "scaleX",
            N(c.num(c.bin(
                "+",
                c.get(c.get(c.get(me.clone(), "un")?, "u")?, "scX")?,
                N(c.num(value_6.clone()) * get_num(c, &c.get(me.clone(), "un")?, "n")?),
            )) / 100.0),
        )?;
        c.set(
            c.get(me.clone(), "vis")?,
            "scaleY",
            N(c.num(c.bin(
                "+",
                c.get(c.get(c.get(me.clone(), "un")?, "u")?, "scY")?,
                N(c.num(value_6.clone()) * get_num(c, &c.get(me.clone(), "un")?, "n")?),
            )) / 100.0),
        )?;
    }
    c.set(
        me.clone(),
        "cons",
        N(c.num(arg_4.clone()) / c.num(arg_5.clone())),
    )?;
    c.set(me.clone(), "kol", arg_5.clone())?;
    c.call(me.clone(), "addVisual", vec![])?;
    Ok(U)
}
