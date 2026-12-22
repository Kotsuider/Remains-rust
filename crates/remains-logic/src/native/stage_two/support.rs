use super::*;

// @as3 ported fe.Obj.bindMove | Rust implementation with shared game objects.
pub(super) fn obj_bind_move(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(c.num(arg(args, 0)));
    let arg_2 = N(c.num(arg(args, 1)));
    c.set(me.clone(), "X", arg_1.clone())?;
    c.set(me.clone(), "Y", arg_2.clone())?;
    c.set(
        me.clone(),
        "X1",
        N(get_num(c, &me, "X")? - (get_num(c, &me, "scX")? / 2.0)),
    )?;
    c.set(
        me.clone(),
        "X2",
        c.bin(
            "+",
            c.get(me.clone(), "X")?,
            N(get_num(c, &me, "scX")? / 2.0),
        ),
    )?;
    c.set(
        me.clone(),
        "Y1",
        N(get_num(c, &me, "Y")? - get_num(c, &me, "scY")?),
    )?;
    c.set(me.clone(), "Y2", c.get(me.clone(), "Y")?)?;
    Ok(U)
}

// @as3 ported fe.Obj.locout | Rust implementation with shared game objects.
pub(super) fn obj_locout(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(U)
}

// @as3 ported fe.Pt.addVisual | Rust implementation with shared game objects.
pub(super) fn pt_add_visual(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if ((get_bool(c, &me, "vis")? && get_bool(c, &me, "loc")?)
        && get_bool(c, &c.get(me.clone(), "loc")?, "active")?)
    {
        c.call(
            c.get(
                c.get(c.get(c.get(c.class("World"), "w")?, "grafon")?, "visObjs")?,
                &c.text(c.get(me.clone(), "sloy")?),
            )?,
            "addChild",
            vec![c.get(me.clone(), "vis")?],
        )?;
    }
    Ok(U)
}

// @as3 ported fe.Pt.remVisual | Rust implementation with shared game objects.
pub(super) fn pt_rem_visual(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if (get_bool(c, &me, "vis")? && get_bool(c, &c.get(me.clone(), "vis")?, "parent")?) {
        c.call(
            c.get(c.get(me.clone(), "vis")?, "parent")?,
            "removeChild",
            vec![c.get(me.clone(), "vis")?],
        )?;
    }
    Ok(U)
}

// @as3 ported fe.Pt.setNull | Rust implementation with shared game objects.
pub(super) fn pt_set_null(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(U)
}

// @as3 ported fe.loc.Bonus.setSize | Rust implementation with shared game objects.
pub(super) fn bonus_set_size(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.set(me.clone(), "scX", c.set(me.clone(), "scY", N(40.0))?)?;
    c.set(
        me.clone(),
        "X1",
        N(get_num(c, &me, "X")? - (get_num(c, &me, "scX")? / 2.0)),
    )?;
    c.set(
        me.clone(),
        "X2",
        c.bin(
            "+",
            c.get(me.clone(), "X")?,
            N(get_num(c, &me, "scX")? / 2.0),
        ),
    )?;
    c.set(
        me.clone(),
        "Y1",
        N(get_num(c, &me, "Y")? - (get_num(c, &me, "scY")? / 2.0)),
    )?;
    c.set(
        me.clone(),
        "Y2",
        c.bin(
            "+",
            c.get(me.clone(), "Y")?,
            N(get_num(c, &me, "scY")? / 2.0),
        ),
    )?;
    Ok(U)
}

// @as3 ported fe.loc.Land.saveObjs | Rust implementation with shared game objects.
pub(super) fn land_save_objs(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let mut value_3 = U;
    let mut value_4 = U;
    if get_bool(c, &me, "rnd")? {
        return Ok(U);
    }
    let mut value_2 = c.get(me.clone(), "minLocX")?;
    while c.truth(c.bin("<", value_2.clone(), c.get(me.clone(), "maxLocX")?)) {
        c.tick()?;
        value_3 = c.get(me.clone(), "minLocY")?;
        while c.truth(c.bin("<", value_3.clone(), c.get(me.clone(), "maxLocY")?)) {
            c.tick()?;
            value_4 = c.get(me.clone(), "minLocZ")?;
            while c.truth(c.bin("<", value_4.clone(), c.get(me.clone(), "maxLocZ")?)) {
                c.tick()?;
                if !is_nullish(&c.get(
                    c.get(
                        c.get(c.get(me.clone(), "locs")?, &c.text(value_2.clone()))?,
                        &c.text(value_3.clone()),
                    )?,
                    &c.text(value_4.clone()),
                )?) {
                    c.call(
                        c.get(
                            c.get(
                                c.get(c.get(me.clone(), "locs")?, &c.text(value_2.clone()))?,
                                &c.text(value_3.clone()),
                            )?,
                            &c.text(value_4.clone()),
                        )?,
                        "saveObjs",
                        vec![arg_1.clone()],
                    )?;
                }
                value_4 = c.bin("+", value_4.clone(), N(1.0));
            }
            value_3 = c.bin("+", value_3.clone(), N(1.0));
        }
        value_2 = c.bin("+", value_2.clone(), N(1.0));
    }
    Ok(U)
}

// @as3 ported fe.loc.Location.setKolEn | Rust implementation with shared game objects.
pub(super) fn location_set_kol_en(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(c.num(arg(args, 0)))));
    let arg_2 = N(f64::from(to_i32(c.num(arg(args, 1)))));
    let arg_3 = N(f64::from(to_i32(c.num(arg(args, 2)))));
    let arg_4 = N(f64::from(to_i32(
        c.num(args.get(3).cloned().unwrap_or(N(0.0))),
    )));
    if c.equal(arg_1.clone(), N(-c.num(N(1.0)))) {
        c.set(
            me.clone(),
            "kolEnSpawn",
            c.bin(
                "+",
                arg_2.clone(),
                N((c.random()
                    * c.num(c.bin("+", N(c.num(arg_3.clone()) - c.num(arg_2.clone())), N(1.0))))
                .floor()),
            ),
        )?;
    } else {
        c.set(
            c.get(me.clone(), "kolEn")?,
            &c.text(arg_1.clone()),
            c.bin(
                "+",
                arg_2.clone(),
                N((c.random()
                    * c.num(c.bin("+", N(c.num(arg_3.clone()) - c.num(arg_2.clone())), N(1.0))))
                .floor()),
            ),
        )?;
        if ((c.num(arg_4.clone()) > 0.0) && (c.random() < 0.2)) {
            {
                let receiver = c.get(me.clone(), "kolEn")?;
                let field = &c.text(arg_1.clone());
                let old = c.get(receiver.clone(), field)?;
                c.set(receiver, field, c.bin("+", old, arg_4.clone()))?;
            }
        }
    }
    Ok(U)
}

// @as3 ported fe.loc.Tile.setZForm | Rust implementation with shared game objects.
pub(super) fn tile_set_z_form(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let mut arg_1 = N(f64::from(to_i32(c.num(arg(args, 0)))));
    if (c.num(arg_1.clone()) < 0.0) {
        arg_1 = N(f64::from(to_i32(c.num(N(0.0)))));
    }
    if (c.num(arg_1.clone()) > 3.0) {
        arg_1 = N(f64::from(to_i32(c.num(N(3.0)))));
    }
    c.set(me.clone(), "zForm", arg_1.clone())?;
    c.set(
        me.clone(),
        "phY1",
        N(c.num(c.bin(
            "+",
            c.get(me.clone(), "Y")?,
            N(get_num(c, &me, "zForm")? / 4.0),
        )) * get_num(c, &c.class("Tile"), "tileY")?),
    )?;
    if (c.num(arg_1.clone()) > 0.0) {
        c.set(me.clone(), "opac", N(0.0))?;
    }
    Ok(U)
}

// @as3 ported fe.serv.BlitAnim.step | Rust implementation with shared game objects.
pub(super) fn blit_anim_step(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if get_bool(c, &me, "stab")? {
        return Ok(U);
    }
    if c.truth(c.bin(
        "<",
        c.get(me.clone(), "f")?,
        N(c.num(c.bin(
            "+",
            c.get(me.clone(), "firstf")?,
            c.get(me.clone(), "maxf")?,
        )) - 1.0),
    )) {
        {
            let receiver = me.clone();
            let field = "f";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("+", old, c.get(me.clone(), "df")?))?;
        }
    } else {
        if get_bool(c, &me, "replay")? {
            c.set(me.clone(), "f", c.get(me.clone(), "retf")?)?;
        } else {
            c.set(me.clone(), "st", B(true))?;
        }
    }
    Ok(U)
}

// @as3 ported fe.serv.BlitAnim.restart | Rust implementation with shared game objects.
pub(super) fn blit_anim_restart(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.set(me.clone(), "st", B(false))?;
    c.set(me.clone(), "f", c.get(me.clone(), "firstf")?)?;
    Ok(U)
}

// @as3 ported fe.serv.BlitAnim.setStab | Rust implementation with shared game objects.
pub(super) fn blit_anim_set_stab(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let mut arg_1 = N(c.num(arg(args, 0)));
    if (c.num(arg_1.clone()) < 0.0) {
        arg_1 = N(0.0);
    }
    if (c.num(arg_1.clone()) > 0.999) {
        arg_1 = N(0.999);
    }
    c.set(
        me.clone(),
        "f",
        N(get_num(c, &me, "maxf")? * c.num(arg_1.clone())),
    )?;
    Ok(U)
}
