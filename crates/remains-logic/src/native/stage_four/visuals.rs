use super::*;

// @as3 ported fe.unit.UnitEncl.addVisual | Rust implementation with shared game objects.
pub(super) fn unit_encl_add_visual(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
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
    c.call_super(me.clone(), "UnitEncl", "addVisual", vec![])?;
    if get_bool(c, &me, "currentWeapon")? {
        c.set(c.get(me.clone(), "currentWeapon")?, "recoil", N(0.0))?;
        {
            let receiver = c.get(me.clone(), "currentWeapon")?;
            let field = "recoilUp";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("*", old, N(0.25)))?;
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitMerc.addVisual | Rust implementation with shared game objects.
pub(super) fn unit_merc_add_visual(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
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
    c.call_super(me.clone(), "UnitMerc", "addVisual", vec![])?;
    if get_bool(c, &me, "arm")? {
        c.call(
            c.get(
                c.get(c.get(c.get(c.class("World"), "w")?, "grafon")?, "visObjs")?,
                &c.text(c.get(me.clone(), "sloy")?),
            )?,
            "addChild",
            vec![c.get(me.clone(), "arm")?],
        )?;
    }
    if get_bool(c, &me, "cTransform")? {
        c.set(
            c.get(c.get(me.clone(), "arm")?, "transform")?,
            "colorTransform",
            c.get(me.clone(), "cTransform")?,
        )?;
    }
    if get_bool(c, &me, "currentWeapon")? {
        c.set(c.get(me.clone(), "currentWeapon")?, "recoil", N(0.0))?;
        {
            let receiver = c.get(me.clone(), "currentWeapon")?;
            let field = "recoilUp";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("*", old, N(0.25)))?;
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitMerc.remVisual | Rust implementation with shared game objects.
pub(super) fn unit_merc_rem_visual(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut _local_err = U;
    c.call_super(me.clone(), "UnitMerc", "remVisual", vec![])?;
    match (|| -> Result<()> {
        c.call(
            c.get(
                c.get(c.get(c.get(c.class("World"), "w")?, "grafon")?, "visObjs")?,
                &c.text(c.get(me.clone(), "sloy")?),
            )?,
            "removeChild",
            vec![c.get(me.clone(), "arm")?],
        )?;
        Ok(())
    })() {
        Ok(()) => {}
        Err(Flow::Error(message)) => {
            _local_err = S(message);
        }
        Err(other) => return Err(other),
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitMerc.setWeaponPos | Rust implementation with shared game objects.
pub(super) fn unit_merc_set_weapon_pos(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(
        c.num(args.first().cloned().unwrap_or(N(0.0))),
    )));
    let mut value_2 = Null;
    let mut value_3 = Null;
    if (is_nullish(&c.get(me.clone(), "arm")?)
        || is_nullish(&c.get(c.get(me.clone(), "arm")?, "parent")?))
    {
        c.call_super(me.clone(), "UnitMerc", "setWeaponPos", vec![arg_1.clone()])?;
        return Ok(U);
    }
    value_2 = c.create(
        "Point",
        vec![
            c.get(c.get(c.get(me.clone(), "arm")?, "emit")?, "x")?,
            c.get(c.get(c.get(me.clone(), "arm")?, "emit")?, "y")?,
        ],
    )?;
    value_3 = c.call(
        c.get(me.clone(), "arm")?,
        "localToGlobal",
        vec![value_2.clone()],
    )?;
    value_3 = c.call(
        c.get(c.get(me.clone(), "vis")?, "parent")?,
        "globalToLocal",
        vec![value_3.clone()],
    )?;
    c.set(me.clone(), "weaponX", c.get(value_3.clone(), "x")?)?;
    c.set(me.clone(), "weaponY", c.get(value_3.clone(), "y")?)?;
    Ok(U)
}

// @as3 ported fe.unit.UnitZebra.animate | Rust implementation with shared game objects.
pub(super) fn unit_zebra_animate(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call_super(me.clone(), "UnitZebra", "animate", vec![])?;
    if !(get_bool(c, &me, "red")?) {
        if (((get_num(c, &me, "shine")? < 150.0)
            && ((((get_num(c, &me, "dx")? > 2.0)
                || c.truth(c.bin("<", c.get(me.clone(), "dx")?, N(-c.num(N(2.0))))))
                || (get_num(c, &me, "dy")? > 2.0))
                || c.truth(c.bin("<", c.get(me.clone(), "dy")?, N(-c.num(N(2.0)))))))
            && c.equal(N(get_num(c, &me, "aiTCh")? % 10.0), N(5.0)))
        {
            if c.truth(c.call(me.clone(), "showThis", vec![])?) {
                if ((((get_num(c, &me, "dx")? > 10.0)
                    || c.truth(c.bin("<", c.get(me.clone(), "dx")?, N(-c.num(N(10.0))))))
                    || (get_num(c, &me, "dy")? > 10.0))
                    || c.truth(c.bin("<", c.get(me.clone(), "dy")?, N(-c.num(N(10.0))))))
                {
                    {
                        let receiver = me.clone();
                        let field = "shine";
                        let old = c.get(receiver.clone(), field)?;
                        c.set(receiver, field, c.bin("+", old, N(15.0)))?;
                    }
                } else {
                    {
                        let receiver = me.clone();
                        let field = "shine";
                        let old = c.get(receiver.clone(), field)?;
                        c.set(receiver, field, c.bin("+", old, N(5.0)))?;
                    }
                }
                c.set(me.clone(), "shine2", N(20.0))?;
                if ((c.equal(c.get(me.clone(), "attackerType")?, N(0.0))
                    && get_bool(c, &me, "aiAttack")?)
                    && (get_num(c, &me, "shine")? < 100.0))
                {
                    c.set(me.clone(), "shine", N(100.0))?;
                }
            }
        }
        if (get_num(c, &me, "sost")? < 1.0) {
            c.set(me.clone(), "shine", N(100.0))?;
        }
        if (get_bool(c, &me, "isShoot")? && get_bool(c, &me, "currentWeapon")?) {
            c.set(
                me.clone(),
                "shine",
                c.get(c.get(me.clone(), "currentWeapon")?, "shine")?,
            )?;
            c.set(me.clone(), "isShoot", B(false))?;
        }
        if (get_num(c, &me, "shine2")? > 0.0) {
            {
                let receiver = me.clone();
                let field = "shine2";
                let old = c.get(receiver.clone(), field)?;
                c.set(receiver, field, c.bin("-", old, N(1.0)))?;
            }
        } else {
            if (get_num(c, &me, "shine")? > 0.0) {
                {
                    let receiver = me.clone();
                    let field = "shine";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(receiver, field, c.bin("-", old, N(1.0)))?;
                }
            }
        }
        if (((get_num(c, &me, "shine")? / 100.0)
            - get_num(c, &c.get(me.clone(), "vis")?, "alpha")?)
            < 0.1)
        {
            c.set(
                c.get(me.clone(), "vis")?,
                "alpha",
                N(get_num(c, &me, "shine")? / 100.0),
            )?;
        } else {
            {
                let receiver = c.get(me.clone(), "vis")?;
                let field = "alpha";
                let old = c.get(receiver.clone(), field)?;
                c.set(receiver, field, c.bin("+", old, N(0.1)))?;
            }
        }
        if (get_num(c, &c.get(me.clone(), "vis")?, "alpha")? > 1.0) {
            c.set(c.get(me.clone(), "vis")?, "alpha", N(1.0))?;
        }
        if get_bool(c, &me, "hpbar")? {
            c.set(
                c.get(me.clone(), "hpbar")?,
                "alpha",
                c.get(c.get(me.clone(), "vis")?, "alpha")?,
            )?;
        }
        if get_bool(c, &me, "currentWeapon")? {
            c.set(
                c.get(c.get(me.clone(), "currentWeapon")?, "vis")?,
                "alpha",
                c.get(c.get(me.clone(), "vis")?, "alpha")?,
            )?;
        }
        c.set(
            me.clone(),
            "isVis",
            B(get_num(c, &c.get(me.clone(), "vis")?, "alpha")? > 0.5),
        )?;
    }
    Ok(U)
}
