use super::*;

// @as3 ported fe.Obj.remVisual | Rust implementation with shared game objects.
pub(super) fn obj_rem_visual(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call_super(me.clone(), "Obj", "remVisual", vec![])?;
    c.set(me.clone(), "onCursor", N(0.0))?;
    Ok(U)
}

// @as3 ported fe.Obj.ggModum | Rust implementation with shared game objects.
pub(super) fn obj_gg_modum(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if (((c.equal(
        c.get(me.clone(), "loc")?,
        c.get(c.get(c.get(c.class("World"), "w")?, "gg")?, "loc")?,
    ) && get_bool(c, &me, "radioactiv")?)
        && (get_num(c, &me, "rasst2")? >= 0.0))
        && c.truth(c.bin(
            "<",
            c.get(me.clone(), "rasst2")?,
            N(get_num(c, &me, "radrad")? * get_num(c, &me, "radrad")?),
        )))
    {
        c.call(
            c.get(c.get(c.class("World"), "w")?, "gg")?,
            "raddamage",
            vec![
                N(
                    ((get_num(c, &me, "radrad")? - (get_num(c, &me, "rasst2")?).sqrt())
                        / get_num(c, &me, "radrad")?),
                ),
                c.get(me.clone(), "radioactiv")?,
                c.get(me.clone(), "radtip")?,
            ],
        )?;
    }
    Ok(U)
}

// @as3 ported fe.loc.Bonus.Bonus | Rust implementation with shared game objects.
pub(super) fn bonus_bonus(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let arg_2 = c.coerce(arg(args, 1), "String");
    let arg_3 = N(f64::from(to_i32(
        c.num(args.get(2).cloned().unwrap_or(N(0.0))),
    )));
    let arg_4 = N(f64::from(to_i32(
        c.num(args.get(3).cloned().unwrap_or(N(0.0))),
    )));
    let arg_6 = args.get(5).cloned().unwrap_or(Null);
    c.set(me.clone(), "loc", arg_1.clone())?;
    c.set(me.clone(), "id", arg_2.clone())?;
    c.set(me.clone(), "X", arg_3.clone())?;
    c.set(me.clone(), "Y", arg_4.clone())?;
    c.call(me.clone(), "setSize", vec![])?;
    if c.truth(arg_6.clone()) {
        c.set(me.clone(), "sost", c.get(arg_6.clone(), "sost")?)?;
    }
    c.set(me.clone(), "levitPoss", B(false))?;
    c.set(me.clone(), "sloy", N(3.0))?;
    if c.equal(c.get(me.clone(), "sost")?, N(1.0)) {
        if c.equal(c.get(me.clone(), "id")?, s("heal")) {
            c.set(me.clone(), "vis", c.create("visualHealBonus", vec![])?)?;
        } else {
            c.set(me.clone(), "vis", c.create("visualBonus", vec![])?)?;
        }
    }
    if get_bool(c, &me, "vis")? {
        c.set(
            c.get(c.get(me.clone(), "vis")?, "bonus")?,
            "cacheAsBitmap",
            B(true),
        )?;
        c.set(c.get(me.clone(), "vis")?, "x", c.get(me.clone(), "X")?)?;
        c.set(c.get(me.clone(), "vis")?, "y", c.get(me.clone(), "Y")?)?;
    }
    Ok(U)
}

// @as3 ported fe.loc.Box.save | Rust implementation with shared game objects.
pub(super) fn box_save(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let value_1 = c.object(&[]);
    if get_bool(c, &me, "dead")? {
        c.set(value_1.clone(), "dead", B(true))?;
    }
    if get_bool(c, &me, "inter")? {
        c.call(c.get(me.clone(), "inter")?, "save", vec![value_1.clone()])?;
    }
    Ok(value_1.clone())
}

// @as3 ported fe.loc.Box.setNull | Rust implementation with shared game objects.
pub(super) fn box_set_null(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = B(c.truth(args.first().cloned().unwrap_or(B(false))));
    c.call_super(me.clone(), "Box", "setNull", vec![arg_1.clone()])?;
    if ((!(get_bool(c, &me, "dead")?) && get_bool(c, &me, "invis")?) && c.truth(arg_1.clone())) {
        c.set(me.clone(), "invis", B(false))?;
        c.set(me.clone(), "X", c.get(me.clone(), "begX")?)?;
        c.set(me.clone(), "Y", c.get(me.clone(), "begY")?)?;
        c.set(me.clone(), "dx", c.set(me.clone(), "dy", N(0.0))?)?;
        c.set(
            me.clone(),
            "Y1",
            N(get_num(c, &me, "Y")? - get_num(c, &me, "scY")?),
        )?;
        c.set(me.clone(), "Y2", c.get(me.clone(), "Y")?)?;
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
    }
    Ok(U)
}

// @as3 ported fe.loc.Box.setVisState | Rust implementation with shared game objects.
pub(super) fn box_set_vis_state(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "String");
    if (((c.equal(arg_1.clone(), s("open")) || c.equal(arg_1.clone(), s("comein")))
        && !c.equal(c.get(me.clone(), "sndOpen")?, s("")))
        && !(get_bool(c, &c.get(c.class("World"), "w")?, "testLoot")?))
    {
        c.call(
            c.class("Snd"),
            "ps",
            vec![
                c.get(me.clone(), "sndOpen")?,
                c.get(me.clone(), "X")?,
                c.get(me.clone(), "Y")?,
            ],
        )?;
    }
    if (c.equal(arg_1.clone(), s("close")) && !c.equal(c.get(me.clone(), "sndClose")?, s(""))) {
        c.call(
            c.class("Snd"),
            "ps",
            vec![
                c.get(me.clone(), "sndClose")?,
                c.get(me.clone(), "X")?,
                c.get(me.clone(), "Y")?,
            ],
        )?;
    }
    match (|| -> Result<()> {
        if c.equal(arg_1.clone(), s("comein")) {
            c.call(
                c.get(me.clone(), "vis")?,
                "gotoAndPlay",
                vec![arg_1.clone()],
            )?;
        } else {
            c.call(
                c.get(me.clone(), "vis")?,
                "gotoAndStop",
                vec![arg_1.clone()],
            )?;
        }
        Ok(())
    })() {
        Ok(()) => {}
        Err(Flow::Error(_)) => {}
        Err(other) => return Err(other),
    }
    Ok(U)
}

// @as3 ported fe.loc.Box.initDoor | Rust implementation with shared game objects.
pub(super) fn box_init_door(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_2 = U;
    let mut value_3 = Null;
    c.set(me.clone(), "tiles", c.array(vec![]))?;
    let mut value_1 = N((c.num(c.bin(
        "+",
        N(get_num(c, &me, "X1")? / get_num(c, &c.class("Tile"), "tileX")?),
        N(0.5),
    )))
    .floor());
    while c.truth(c.bin(
        "<=",
        value_1.clone(),
        N(((get_num(c, &me, "X2")? / get_num(c, &c.class("Tile"), "tileX")?) - 0.5).floor()),
    )) {
        c.tick()?;
        value_2 = N((c.num(c.bin(
            "+",
            N(get_num(c, &me, "Y1")? / get_num(c, &c.class("Tile"), "tileY")?),
            N(0.5),
        )))
        .floor());
        while c.truth(c.bin(
            "<=",
            value_2.clone(),
            N(((get_num(c, &me, "Y2")? / get_num(c, &c.class("Tile"), "tileY")?) - 0.5).floor()),
        )) {
            c.tick()?;
            value_3 = c.call(
                c.get(me.clone(), "loc")?,
                "getTile",
                vec![value_1.clone(), value_2.clone()],
            )?;
            c.set(value_3.clone(), "front", s(""))?;
            c.set(value_3.clone(), "phis", c.get(me.clone(), "phis")?)?;
            c.set(value_3.clone(), "opac", c.get(me.clone(), "door_opac")?)?;
            c.set(value_3.clone(), "door", me.clone())?;
            c.set(value_3.clone(), "mat", c.get(me.clone(), "mat")?)?;
            c.set(value_3.clone(), "hp", c.get(me.clone(), "hp")?)?;
            c.set(value_3.clone(), "thre", c.get(me.clone(), "thre")?)?;
            c.call(c.get(me.clone(), "tiles")?, "push", vec![value_3.clone()])?;
            value_2 = c.bin("+", value_2.clone(), N(1.0));
        }
        value_1 = c.bin("+", value_1.clone(), N(1.0));
    }
    Ok(U)
}

// @as3 ported fe.loc.Box.collisionAll | Rust implementation with shared game objects.
pub(super) fn box_collision_all(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(c.num(args.first().cloned().unwrap_or(N(0.0))));
    let arg_2 = N(c.num(args.get(1).cloned().unwrap_or(N(0.0))));
    let mut value_4 = U;
    let mut value_3 = N((c.num(c.bin("+", c.get(me.clone(), "X1")?, arg_1.clone()))
        / get_num(c, &c.class("Tile"), "tileX")?)
    .floor());
    while c.truth(
        c.bin(
            "<=",
            value_3.clone(),
            N((c.num(c.bin("+", c.get(me.clone(), "X2")?, arg_1.clone()))
                / get_num(c, &c.class("Tile"), "tileX")?)
            .floor()),
        ),
    ) {
        c.tick()?;
        value_4 = N((c.num(c.bin("+", c.get(me.clone(), "Y1")?, arg_2.clone()))
            / get_num(c, &c.class("Tile"), "tileY")?)
        .floor());
        while c.truth(
            c.bin(
                "<=",
                value_4.clone(),
                N((c.num(c.bin("+", c.get(me.clone(), "Y2")?, arg_2.clone()))
                    / get_num(c, &c.class("Tile"), "tileY")?)
                .floor()),
            ),
        ) {
            c.tick()?;
            if c.truth(c.call(
                me.clone(),
                "collisionTile",
                vec![
                    c.get(
                        c.get(
                            c.get(c.get(me.clone(), "loc")?, "space")?,
                            &c.text(value_3.clone()),
                        )?,
                        &c.text(value_4.clone()),
                    )?,
                    arg_1.clone(),
                    arg_2.clone(),
                ],
            )?) {
                return Ok(B(true));
            }
            value_4 = c.bin("+", value_4.clone(), N(1.0));
        }
        value_3 = c.bin("+", value_3.clone(), N(1.0));
    }
    Ok(B(false))
}

// @as3 ported fe.loc.Box.bindMove | Rust implementation with shared game objects.
pub(super) fn box_bind_move(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(c.num(arg(args, 0)));
    let arg_2 = N(c.num(arg(args, 1)));
    c.call_super(
        me.clone(),
        "Box",
        "bindMove",
        vec![arg_1.clone(), arg_2.clone()],
    )?;
    if get_bool(c, &me, "un")? {
        c.call(
            c.get(me.clone(), "un")?,
            "bindMove",
            vec![arg_1.clone(), arg_2.clone()],
        )?;
    }
    if get_bool(c, &me, "vis")? {
        c.call(me.clone(), "runVis", vec![])?;
    }
    Ok(U)
}

// @as3 ported fe.loc.Box.sound | Rust implementation with shared game objects.
pub(super) fn box_sound(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "String");
    let arg_2 = N(c.num(args.get(1).cloned().unwrap_or(N(0.0))));
    let arg_3 = N(c.num(args.get(2).cloned().unwrap_or(N(1.0))));
    c.call(
        c.class("Snd"),
        "ps",
        vec![
            arg_1.clone(),
            c.get(me.clone(), "X")?,
            c.get(me.clone(), "Y")?,
            arg_2.clone(),
            arg_3.clone(),
        ],
    )
}

// @as3 ported fe.loc.Loot.addVisual | Rust implementation with shared game objects.
pub(super) fn loot_add_visual(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call_super(me.clone(), "Loot", "addVisual", vec![])?;
    if (get_bool(c, &me, "vis")? && get_bool(c, &me, "cTransform")?) {
        if !c.equal(c.get(c.get(me.clone(), "item")?, "tip")?, s("art")) {
            c.set(
                c.get(c.get(me.clone(), "vis")?, "transform")?,
                "colorTransform",
                c.get(me.clone(), "cTransform")?,
            )?;
        }
    }
    Ok(U)
}

// @as3 ported fe.loc.Loot.checkStay | Rust implementation with shared game objects.
pub(super) fn loot_check_stay(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if get_bool(c, &me, "osnova")? {
        return Ok(B(true));
    }
    let value_1 = c.call(
        c.get(me.clone(), "loc")?,
        "getAbsTile",
        vec![
            c.get(me.clone(), "X")?,
            c.bin("+", c.get(me.clone(), "Y")?, N(1.0)),
        ],
    )?;
    if ((c.equal(c.get(value_1.clone(), "phis")?, N(1.0)) || get_bool(c, &value_1, "shelf")?)
        && c.truth(c.bin(
            ">",
            c.bin("+", c.get(me.clone(), "Y")?, N(1.0)),
            c.get(value_1.clone(), "phY1")?,
        )))
    {
        return Ok(B(true));
    }
    c.set(me.clone(), "stay", B(false))?;
    Ok(B(false))
}
