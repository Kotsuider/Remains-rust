use super::*;

// @as3 ported fe.unit.UnitAIRobot.setHero | Rust implementation with shared game objects.
pub(super) fn unit_ai_robot_set_hero(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    if promote(c, &me, "UnitAIRobot", args)? {
        c.set(me, "kol_port", N(20.))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitAnt.setHero | Rust implementation with shared game objects.
pub(super) fn unit_ant_set_hero(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    if promote(c, &me, "UnitAnt", args)? {
        c.set(me.clone(), "skin", N(get_num(c, &me, "skin")? + 4.))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitBat.setHero | Rust implementation with shared game objects.
pub(super) fn unit_bat_set_hero(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    if promote(c, &me, "UnitBat", args)? {
        scale_and_accelerate(c, me)?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitBloat.setHero | Rust implementation with shared game objects.
pub(super) fn unit_bloat_set_hero(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    if promote(c, &me, "UnitBloat", args)? {
        c.set(me, "shootCh", N(0.3))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitFish.setHero | Rust implementation with shared game objects.
pub(super) fn unit_fish_set_hero(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    if promote(c, &me, "UnitFish", args)? {
        scale_and_accelerate(c, me)?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitMonstrik.setHero | Rust implementation with shared game objects.
pub(super) fn unit_monstrik_set_hero(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    if promote(c, &me, "UnitMonstrik", args)? {
        let hp = get_num(c, &me, "maxhp")? * 2.;
        c.set(me.clone(), "hp", N(hp))?;
        c.set(me, "maxhp", N(hp))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitZombie.setHero | Rust implementation with shared game objects.
pub(super) fn unit_zombie_set_hero(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    if promote(c, &me, "UnitZombie", args)? {
        let delay = (get_num(c, &me, "tZlo")? * 0.6 + 0.5).floor();
        c.set(me, "tZlo", N(delay))?;
    }
    Ok(U)
}

fn promote(c: &Runtime, unit: &V, class: &str, args: &[V]) -> Result<bool> {
    let rank = arg_i32(c, args, 0, 1);
    c.call_super(unit.clone(), class, "setHero", vec![N(rank.into())])?;
    Ok(get_num(c, unit, "hero")? == 1.)
}
fn scale_and_accelerate(c: &Runtime, unit: V) -> Result<()> {
    let body = c.get(c.get(unit.clone(), "vis")?, "osn")?;
    let scale = get_num(c, &body, "scaleX")? * 1.2;
    c.set(body.clone(), "scaleX", N(scale))?;
    c.set(body, "scaleY", N(scale))?;
    c.set(
        unit.clone(),
        "runSpeed",
        N(get_num(c, &unit, "maxSpeed")? * 2.5),
    )?;
    Ok(())
}
