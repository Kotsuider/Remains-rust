use super::*;

// @as3 ported fe.unit.UnitAIRobot.save | Rust implementation with shared game objects.
pub(super) fn unit_ai_robot_save(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    extend_save(c, me, "UnitAIRobot", &["tr", "weap"])
}

// @as3 ported fe.unit.UnitBloat.save | Rust implementation with shared game objects.
pub(super) fn unit_bloat_save(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    extend_save(c, me, "UnitBloat", &["tr"])
}

// @as3 ported fe.unit.UnitBossRaider.save | Rust implementation with shared game objects.
pub(super) fn unit_boss_raider_save(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    extend_save(c, me, "UnitBossRaider", &["tr", "weap"])
}

// @as3 ported fe.unit.UnitBossUltra.save | Rust implementation with shared game objects.
pub(super) fn unit_boss_ultra_save(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    extend_save(c, me, "UnitBossUltra", &["tr", "weap"])
}

// @as3 ported fe.unit.UnitCaptive.save | Rust implementation with shared game objects.
pub(super) fn unit_captive_save(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    extend_save(c, me, "UnitCaptive", &["tr", "sr", "statusCapt"])
}

// @as3 ported fe.unit.UnitDamager.save | Rust implementation with shared game objects.
pub(super) fn unit_damager_save(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    extend_save(c, me, "UnitDamager", &["tr"])
}

// @as3 ported fe.unit.UnitPonPon.save | Rust implementation with shared game objects.
pub(super) fn unit_pon_pon_save(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    extend_save(c, me, "UnitPonPon", &["tr"])
}

// @as3 ported fe.unit.UnitTrap.save | Rust implementation with shared game objects.
pub(super) fn unit_trap_save(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_1 = c.call_super(me.clone(), "UnitTrap", "save", vec![])?;
    if get_bool(c, &me, "rearm")? {
        if is_nullish(&value_1) {
            value_1 = c.object(&[]);
        }
        c.set(value_1.clone(), "rearm", B(true))?;
    }
    Ok(value_1.clone())
}

// @as3 ported fe.unit.UnitTrigger.save | Rust implementation with shared game objects.
pub(super) fn unit_trigger_save(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    extend_save(c, me, "UnitTrigger", &["status"])
}

// @as3 ported fe.unit.UnitTurret.save | Rust implementation with shared game objects.
pub(super) fn unit_turret_save(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    extend_save(c, me, "UnitTurret", &["tr", "off", "reprog"])
}

// @as3 ported fe.unit.UnitZombie.save | Rust implementation with shared game objects.
pub(super) fn unit_zombie_save(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    extend_save(c, me, "UnitZombie", &["tr"])
}

// @as3 ported fe.unit.UnitZombie.vykop | Rust implementation with shared game objects.
pub(super) fn unit_zombie_vykop(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.set(me.clone(), "knocked", c.get(me.clone(), "knocked2")?)?;
    c.set(me.clone(), "scY", c.get(me.clone(), "stayY")?)?;
    c.set(
        me.clone(),
        "Y1",
        N(get_num(c, &me, "Y")? - get_num(c, &me, "scY")?),
    )?;
    c.set(me.clone(), "aiState", N(3.0))?;
    c.set(
        me.clone(),
        "aiSpok",
        c.bin("+", c.get(me.clone(), "maxSpok")?, N(10.0)),
    )?;
    c.set(me.clone(), "overLook", B(false))?;
    c.set(me.clone(), "fixed", B(false))?;
    c.set(me.clone(), "invis", B(false))?;
    c.set(me.clone(), "levitPoss", B(true))?;
    c.set(me.clone(), "ear", N(1.0))?;
    c.set(me.clone(), "activateTrap", N(2.0))?;
    c.set(me.clone(), "stealthMult", N(1.0))?;
    c.set(me.clone(), "vision", N(1.0))?;
    c.call(me.clone(), "visDetails", vec![])?;
    Ok(U)
}

pub(super) fn extend_save(c: &Runtime, me: V, owner: &str, fields: &[&str]) -> Result<V> {
    let base = c.call_super(me.clone(), owner, "save", vec![])?;
    let record = if is_nullish(&base) {
        c.object(&[])
    } else {
        base
    };
    for &key in fields {
        let source = if key == "off" { "sleep" } else { key };
        c.set(record.clone(), key, c.get(me.clone(), source)?)?;
    }
    Ok(record)
}
