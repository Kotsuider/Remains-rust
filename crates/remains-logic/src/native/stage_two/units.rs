use super::*;

// @as3 ported fe.unit.Unit.initIcos | Rust implementation with shared game objects.
pub(super) fn unit_init_icos(c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    let mut value_1 = U;
    let mut value_2 = Null;
    let mut value_3 = B(false);
    let mut value_4 = Null;
    let mut value_5 = N(f64::from(to_i32(c.num(N(0.0)))));
    let mut value_6 = N(f64::from(to_i32(c.num(N(0.0)))));
    let mut value_7 = Null;
    let mut value_8 = Null;
    c.set(c.class("Unit"), "arrIcos", c.array(vec![]))?;
    for item in c.items(c.get(c.get(c.class("AllData"), "d")?, "unit")?, true)? {
        value_1 = c.coerce(item, "*");
        if c.equal(c.get(value_1.clone(), "@cat")?, s("3")) {
            value_3 = B(false);
            if !(c.truth(c.call(c.get(value_1.clone(), "vis")?, "length", vec![])?)
                && c.truth(c.call(
                    c.get(c.get(value_1.clone(), "vis")?, "@blit")?,
                    "length",
                    vec![],
                )?))
            {
                if (c.truth(c.call(c.get(value_1.clone(), "vis")?, "length", vec![])?)
                    && c.truth(c.call(
                        c.get(c.get(value_1.clone(), "vis")?, "@vclass")?,
                        "length",
                        vec![],
                    )?))
                {
                    value_4 = c.call(
                        c.class("Res"),
                        "getVis",
                        vec![c.get(c.get(value_1.clone(), "vis")?, "@vclass")?],
                    )?;
                    value_5 = N(f64::from(to_i32(c.num(c.bin(
                        "+",
                        c.get(value_4.clone(), "width")?,
                        N(2.0),
                    )))));
                    value_6 = N(f64::from(to_i32(c.num(c.bin(
                        "+",
                        c.get(value_4.clone(), "height")?,
                        N(2.0),
                    )))));
                    value_2 = c.create(
                        "BitmapData",
                        vec![value_5.clone(), value_6.clone(), B(true), N(0.0)],
                    )?;
                    value_7 = c.create("Matrix", vec![])?;
                    c.set(
                        value_7.clone(),
                        "tx",
                        N(-c.num(c.get(
                            c.call(value_4.clone(), "getRect", vec![value_4.clone()])?,
                            "left",
                        )?)),
                    )?;
                    c.set(
                        value_7.clone(),
                        "ty",
                        N(-c.num(c.get(
                            c.call(value_4.clone(), "getRect", vec![value_4.clone()])?,
                            "top",
                        )?)),
                    )?;
                    c.call(
                        value_2.clone(),
                        "draw",
                        vec![value_4.clone(), value_7.clone()],
                    )?;
                    value_3 = B(true);
                }
            }
            if c.truth(value_3.clone()) {
                value_8 = c.create("Bitmap", vec![value_2.clone()])?;
                c.set(
                    c.get(c.class("Unit"), "arrIcos")?,
                    &c.text(c.get(value_1.clone(), "@id")?),
                    value_8.clone(),
                )?;
            }
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.Unit.save | Rust implementation with shared game objects.
pub(super) fn unit_save(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let value_1 = c.object(&[]);
    if ((get_num(c, &me, "sost")? >= 3.0) && !(get_bool(c, &me, "postDie")?)) {
        c.set(value_1.clone(), "dead", B(true))?;
    }
    if get_bool(c, &me, "inter")? {
        c.call(c.get(me.clone(), "inter")?, "save", vec![value_1.clone()])?;
    }
    Ok(value_1.clone())
}

// @as3 ported fe.unit.Unit.getName | Rust implementation with shared game objects.
pub(super) fn unit_get_name(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if (is_nullish(&c.get(c.get(c.class("World"), "w")?, "game")?)
        || is_nullish(&c.get(me.clone(), "id_name")?))
    {
        return Ok(s(""));
    }
    let mut value_1 = c.get(
        c.get(c.get(c.get(c.class("World"), "w")?, "game")?, "names")?,
        &c.text(c.get(me.clone(), "id_name")?),
    )?;
    if (is_nullish(&value_1) || c.equal(c.get(value_1.clone(), "length")?, N(0.0))) {
        value_1 = c.call(
            c.class("Res"),
            "namesArr",
            vec![c.get(me.clone(), "id_name")?],
        )?;
    }
    if (is_nullish(&value_1) || c.equal(c.get(value_1.clone(), "length")?, N(0.0))) {
        return Ok(s(""));
    }
    c.set(
        c.get(c.get(c.get(c.class("World"), "w")?, "game")?, "names")?,
        &c.text(c.get(me.clone(), "id_name")?),
        value_1.clone(),
    )?;
    let value_2 = N((c.random() * get_num(c, &value_1, "length")?).floor());
    let value_3 = c.get(value_1.clone(), &c.text(value_2.clone()))?;
    c.call(value_1.clone(), "splice", vec![value_2.clone(), N(1.0)])?;
    Ok(c.coerce(value_3.clone(), "String"))
}

// @as3 ported fe.unit.Unit.forces | Rust implementation with shared game objects.
pub(super) fn unit_forces(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_1 = Null;
    let mut value_2 = N(f64::NAN);
    if get_bool(c, &me, "levit")? {
        {
            let receiver = me.clone();
            let field = "dy";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("*", old, N(0.8)))?;
        }
        {
            let receiver = me.clone();
            let field = "dx";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("*", old, N(0.8)))?;
        }
        c.set(me.clone(), "isLaz", N(0.0))?;
    }
    if get_bool(c, &me, "isPlav")? {
        if !(get_bool(c, &me, "levit")?) {
            {
                let receiver = me.clone();
                let field = "dy";
                let old = c.get(receiver.clone(), field)?;
                c.set(
                    receiver,
                    field,
                    c.bin(
                        "+",
                        old,
                        N(get_num(c, &c.class("World"), "ddy")? * get_num(c, &me, "ddyPlav")?),
                    ),
                )?;
            }
        }
        {
            let receiver = me.clone();
            let field = "dy";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("*", old, N(0.8)))?;
        }
        {
            let receiver = me.clone();
            let field = "dx";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("*", old, N(0.8)))?;
        }
    } else {
        if get_bool(c, &me, "isFly")? {
            if (get_num(c, &me, "t_throw")? <= 0.0) {
                if c.truth(c.bin(
                    ">",
                    c.bin(
                        "+",
                        N(get_num(c, &me, "dx")? * get_num(c, &me, "dx")?),
                        N(get_num(c, &me, "dy")? * get_num(c, &me, "dy")?),
                    ),
                    N(get_num(c, &me, "maxSpeed")? * get_num(c, &me, "maxSpeed")?),
                )) {
                    {
                        let receiver = me.clone();
                        let field = "dx";
                        let old = c.get(receiver.clone(), field)?;
                        c.set(receiver, field, c.bin("*", old, N(0.7)))?;
                    }
                    {
                        let receiver = me.clone();
                        let field = "dy";
                        let old = c.get(receiver.clone(), field)?;
                        c.set(receiver, field, c.bin("*", old, N(0.7)))?;
                    }
                }
                if (c.truth(c.bin(
                    ">",
                    c.get(me.clone(), "dx")?,
                    N(-c.num(c.get(me.clone(), "brake")?)),
                )) && c.truth(c.bin(
                    "<",
                    c.get(me.clone(), "dx")?,
                    c.get(me.clone(), "brake")?,
                ))) {
                    c.set(me.clone(), "dx", N(0.0))?;
                }
                if (c.truth(c.bin(
                    ">",
                    c.get(me.clone(), "dy")?,
                    N(-c.num(c.get(me.clone(), "brake")?)),
                )) && c.truth(c.bin(
                    "<",
                    c.get(me.clone(), "dy")?,
                    c.get(me.clone(), "brake")?,
                ))) {
                    c.set(me.clone(), "dy", N(0.0))?;
                }
            }
        } else {
            if get_bool(c, &me, "inWater")? {
                {
                    let receiver = me.clone();
                    let field = "dx";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(receiver, field, c.bin("*", old, N(0.5)))?;
                }
            }
            if (!(get_bool(c, &me, "levit")?) && c.equal(c.get(me.clone(), "isLaz")?, N(0.0))) {
                value_1 = c.call(
                    c.get(me.clone(), "loc")?,
                    "getAbsTile",
                    vec![
                        c.get(me.clone(), "X")?,
                        N(get_num(c, &me, "Y")? - (get_num(c, &me, "scY")? / 4.0)),
                    ],
                )?;
                if (((get_num(c, &value_1, "grav")? > 0.0)
                    && c.truth(c.bin(
                        "<",
                        c.get(me.clone(), "dy")?,
                        N(get_num(c, &c.class("World"), "maxdy")? * get_num(c, &value_1, "grav")?),
                    )))
                    || ((get_num(c, &value_1, "grav")? < 0.0)
                        && c.truth(c.bin(
                            ">",
                            c.get(me.clone(), "dy")?,
                            N(get_num(c, &c.class("World"), "maxdy")?
                                * get_num(c, &value_1, "grav")?),
                        ))))
                {
                    {
                        let receiver = me.clone();
                        let field = "dy";
                        let old = c.get(receiver.clone(), field)?;
                        c.set(
                            receiver,
                            field,
                            c.bin(
                                "+",
                                old,
                                N((get_num(c, &c.class("World"), "ddy")?
                                    * get_num(c, &value_1, "grav")?)
                                    * get_num(c, &me, "grav")?),
                            ),
                        )?;
                    }
                }
            }
            if get_bool(c, &me, "stay")? {
                {
                    let receiver = me.clone();
                    let field = "dx";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(
                        receiver,
                        field,
                        c.bin("*", old, c.get(me.clone(), "tormoz")?),
                    )?;
                }
                if (get_num(c, &me, "walk")? < 0.0) {
                    if c.truth(c.bin(
                        "<",
                        c.get(me.clone(), "dx")?,
                        N(-c.num(c.get(me.clone(), "maxSpeed")?)),
                    )) {
                        {
                            let receiver = me.clone();
                            let field = "dx";
                            let old = c.get(receiver.clone(), field)?;
                            c.set(
                                receiver,
                                field,
                                c.bin("+", old, c.get(me.clone(), "brake")?),
                            )?;
                        }
                    }
                } else {
                    if (get_num(c, &me, "walk")? > 0.0) {
                        if c.truth(c.bin(
                            ">",
                            c.get(me.clone(), "dx")?,
                            c.get(me.clone(), "maxSpeed")?,
                        )) {
                            {
                                let receiver = me.clone();
                                let field = "dx";
                                let old = c.get(receiver.clone(), field)?;
                                c.set(
                                    receiver,
                                    field,
                                    c.bin("-", old, c.get(me.clone(), "brake")?),
                                )?;
                            }
                        }
                    } else {
                        if (c.truth(c.bin(
                            ">",
                            c.get(me.clone(), "dx")?,
                            N(-c.num(c.get(me.clone(), "brake")?)),
                        )) && c.truth(c.bin(
                            "<",
                            c.get(me.clone(), "dx")?,
                            c.get(me.clone(), "brake")?,
                        ))) {
                            c.set(me.clone(), "dx", N(0.0))?;
                        } else {
                            if (get_num(c, &me, "dx")? > 0.0) {
                                {
                                    let receiver = me.clone();
                                    let field = "dx";
                                    let old = c.get(receiver.clone(), field)?;
                                    c.set(
                                        receiver,
                                        field,
                                        c.bin("-", old, c.get(me.clone(), "brake")?),
                                    )?;
                                }
                            } else {
                                if (get_num(c, &me, "dx")? < 0.0) {
                                    {
                                        let receiver = me.clone();
                                        let field = "dx";
                                        let old = c.get(receiver.clone(), field)?;
                                        c.set(
                                            receiver,
                                            field,
                                            c.bin("+", old, c.get(me.clone(), "brake")?),
                                        )?;
                                    }
                                }
                            }
                        }
                    }
                }
                if ((get_bool(c, &c.get(me.clone(), "loc")?, "quake")?
                    && (get_num(c, &me, "massa")? <= 2.0))
                    && c.equal(c.get(me.clone(), "sost")?, N(1.0)))
                {
                    value_2 = N(c.num(c.bin(
                        "+",
                        N(1.0),
                        N((2.0 - get_num(c, &me, "massa")?) / 2.0),
                    )) * get_num(c, &c.get(me.clone(), "loc")?, "quake")?);
                    if (c.num(value_2.clone()) > 10.0) {
                        value_2 = N(10.0);
                    }
                    c.set(me.clone(), "dy", N(-c.num(value_2.clone()) * c.random()))?;
                    {
                        let receiver = me.clone();
                        let field = "dx";
                        let old = c.get(receiver.clone(), field)?;
                        c.set(
                            receiver,
                            field,
                            c.bin(
                                "+",
                                old,
                                N(c.num(value_2.clone()) * ((c.random() * 2.0) - 1.0)),
                            ),
                        )?;
                    }
                }
            }
        }
    }
    if (get_num(c, &me, "slow")? > 0.0) {
        {
            let receiver = me.clone();
            let field = "dx";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("*", old, N(0.75)))?;
        }
        {
            let receiver = me.clone();
            let field = "dy";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("*", old, N(0.75)))?;
        }
    }
    c.set(me.clone(), "osndx", c.set(me.clone(), "osndy", N(0.0))?)?;
    if get_bool(c, &me, "stayOsn")? {
        if ((((get_num(c, &c.get(me.clone(), "stayOsn")?, "cdx")? > 10.0)
            || c.truth(c.bin(
                "<",
                c.get(c.get(me.clone(), "stayOsn")?, "cdx")?,
                N(-c.num(N(10.0))),
            )))
            || (get_num(c, &c.get(me.clone(), "stayOsn")?, "cdy")? > 10.0))
            || c.truth(c.bin(
                "<",
                c.get(c.get(me.clone(), "stayOsn")?, "cdy")?,
                N(-c.num(N(10.0))),
            )))
        {
            c.set(me.clone(), "stay", B(false))?;
        } else {
            c.set(
                me.clone(),
                "osndx",
                c.get(c.get(me.clone(), "stayOsn")?, "cdx")?,
            )?;
            c.set(
                me.clone(),
                "osndy",
                c.get(c.get(me.clone(), "stayOsn")?, "cdy")?,
            )?;
        }
    }
    c.set(me.clone(), "stayOsn", Null)?;
    Ok(U)
}

// @as3 ported fe.unit.Unit.collisionAll | Rust implementation with shared game objects.
pub(super) fn unit_collision_all(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(c.num(args.first().cloned().unwrap_or(N(0.0))));
    let arg_2 = N(c.num(args.get(1).cloned().unwrap_or(N(0.0))));
    let mut value_4 = U;
    if get_bool(c, &c.get(me.clone(), "loc")?, "sky")? {
        return Ok(B(false));
    }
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
            if !((((c.num(value_3.clone()) < 0.0)
                || c.truth(c.bin(
                    ">=",
                    value_3.clone(),
                    c.get(c.get(me.clone(), "loc")?, "spaceX")?,
                )))
                || (c.num(value_4.clone()) < 0.0))
                || c.truth(c.bin(
                    ">=",
                    value_4.clone(),
                    c.get(c.get(me.clone(), "loc")?, "spaceY")?,
                )))
            {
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
            }
            value_4 = c.bin("+", value_4.clone(), N(1.0));
        }
        value_3 = c.bin("+", value_3.clone(), N(1.0));
    }
    Ok(B(false))
}

// @as3 ported fe.unit.Unit.checkStairs | Rust implementation with shared game objects.
pub(super) fn unit_check_stairs(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(
        c.num(args.first().cloned().unwrap_or(N(-c.num(N(1.0))))),
    )));
    let arg_2 = N(f64::from(to_i32(
        c.num(args.get(1).cloned().unwrap_or(N(0.0))),
    )));
    let mut value_3 = U;
    let mut value_4 = U;
    match (|| -> Result<()> {
        value_3 = N((c.num(c.bin("+", c.get(me.clone(), "X")?, arg_2.clone()))
            / get_num(c, &c.class("Tile"), "tileX")?)
        .floor());
        value_4 = N((c.num(c.bin("+", c.get(me.clone(), "Y")?, arg_1.clone()))
            / get_num(c, &c.class("Tile"), "tileY")?)
        .floor());
        if c.truth(c.bin(
            ">=",
            value_4.clone(),
            c.get(c.get(me.clone(), "loc")?, "spaceY")?,
        )) {
            value_4 = N(get_num(c, &c.get(me.clone(), "loc")?, "spaceY")? - 1.0);
        }
        if ((get_num(
            c,
            &c.get(
                c.get(
                    c.get(c.get(me.clone(), "loc")?, "space")?,
                    &c.text(value_3.clone()),
                )?,
                &c.text(value_4.clone()),
            )?,
            "phis",
        )? >= 1.0)
            && !(get_bool(c, &me, "transT")?
                && c.equal(
                    c.get(
                        c.get(
                            c.get(
                                c.get(c.get(me.clone(), "loc")?, "space")?,
                                &c.text(value_3.clone()),
                            )?,
                            &c.text(value_4.clone()),
                        )?,
                        "phis",
                    )?,
                    N(3.0),
                )))
        {
            c.set(me.clone(), "isLaz", N(0.0))?;
            return Err(Flow::Return(c.coerce(B(false), "Boolean")));
        }
        if get_bool(
            c,
            &c.cast(
                c.get(
                    c.get(
                        c.get(c.get(me.clone(), "loc")?, "space")?,
                        &c.text(value_3.clone()),
                    )?,
                    &c.text(value_4.clone()),
                )?,
                "Tile",
                false,
            ),
            "stair",
        )? {
            c.set(
                me.clone(),
                "isLaz",
                c.set(
                    me.clone(),
                    "storona",
                    c.get(
                        c.cast(
                            c.get(
                                c.get(
                                    c.get(c.get(me.clone(), "loc")?, "space")?,
                                    &c.text(value_3.clone()),
                                )?,
                                &c.text(value_4.clone()),
                            )?,
                            "Tile",
                            false,
                        ),
                        "stair",
                    )?,
                )?,
            )?;
            if c.equal(c.get(me.clone(), "isLaz")?, N(-c.num(N(1.0)))) {
                c.set(
                    me.clone(),
                    "X",
                    c.bin(
                        "+",
                        c.get(
                            c.cast(
                                c.get(
                                    c.get(
                                        c.get(c.get(me.clone(), "loc")?, "space")?,
                                        &c.text(value_3.clone()),
                                    )?,
                                    &c.text(value_4.clone()),
                                )?,
                                "Tile",
                                false,
                            ),
                            "phX1",
                        )?,
                        N(get_num(c, &me, "scX")? / 2.0),
                    ),
                )?;
            } else {
                c.set(
                    me.clone(),
                    "X",
                    N(get_num(
                        c,
                        &c.cast(
                            c.get(
                                c.get(
                                    c.get(c.get(me.clone(), "loc")?, "space")?,
                                    &c.text(value_3.clone()),
                                )?,
                                &c.text(value_4.clone()),
                            )?,
                            "Tile",
                            false,
                        ),
                        "phX2",
                    )? - (get_num(c, &me, "scX")? / 2.0)),
                )?;
            }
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
            c.set(me.clone(), "stay", B(false))?;
            c.call(me.clone(), "sit", vec![B(false)])?;
            return Err(Flow::Return(c.coerce(B(true), "Boolean")));
        }
        Ok(())
    })() {
        Ok(()) => {}
        Err(Flow::Error(_)) => {}
        Err(other) => return Err(other),
    }
    c.set(me.clone(), "isLaz", N(0.0))?;
    Ok(B(false))
}

// @as3 ported fe.unit.Unit.checkDiagon | Rust implementation with shared game objects.
pub(super) fn unit_check_diagon(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(c.num(arg(args, 0)));
    let arg_2 = N(f64::from(to_i32(
        c.num(args.get(1).cloned().unwrap_or(N(0.0))),
    )));
    let mut value_3 = N(f64::NAN);
    let mut value_4 = N(0.0);
    let mut value_5 = c.call(
        c.get(me.clone(), "loc")?,
        "getAbsTile",
        vec![
            c.get(me.clone(), "X")?,
            c.bin("+", c.get(me.clone(), "Y")?, arg_1.clone()),
        ],
    )?;
    if c.equal(c.get(me.clone(), "diagon")?, N(0.0)) {
        if (!c.equal(c.get(value_5.clone(), "diagon")?, N(0.0))
            && (c.equal(arg_2.clone(), N(0.0))
                || c.equal(c.get(value_5.clone(), "diagon")?, arg_2.clone())))
        {
            value_3 =
                N(c.num(c.call(value_5.clone(), "getMaxY", vec![c.get(me.clone(), "X")?])?));
            if c.truth(c.bin(
                "<",
                value_3.clone(),
                c.bin("+", c.get(me.clone(), "Y")?, arg_1.clone()),
            )) {
                c.set(me.clone(), "diagon", c.get(value_5.clone(), "diagon")?)?;
                value_4 = N(c.num(value_3.clone()));
            }
        } else {
            value_5 = c.call(
                c.get(me.clone(), "loc")?,
                "getAbsTile",
                vec![
                    c.get(me.clone(), "X")?,
                    c.bin("+", c.get(me.clone(), "Y")?, N(40.0)),
                ],
            )?;
            if (!c.equal(c.get(value_5.clone(), "diagon")?, N(0.0))
                && (c.equal(arg_2.clone(), N(0.0))
                    || c.equal(c.get(value_5.clone(), "diagon")?, arg_2.clone())))
            {
                value_3 =
                    N(c.num(c.call(value_5.clone(), "getMaxY", vec![c.get(me.clone(), "X")?])?));
                if c.truth(c.bin(
                    "<",
                    value_3.clone(),
                    c.bin("+", c.get(me.clone(), "Y")?, arg_1.clone()),
                )) {
                    c.set(me.clone(), "diagon", c.get(value_5.clone(), "diagon")?)?;
                    value_4 = N(c.num(value_3.clone()));
                }
            }
        }
    } else {
        if (!c.equal(c.get(value_5.clone(), "diagon")?, N(0.0))
            && (c.equal(arg_2.clone(), N(0.0))
                || c.equal(c.get(value_5.clone(), "diagon")?, arg_2.clone())))
        {
            value_3 =
                N(c.num(c.call(value_5.clone(), "getMaxY", vec![c.get(me.clone(), "X")?])?));
            c.set(me.clone(), "diagon", c.get(value_5.clone(), "diagon")?)?;
            value_4 = N(c.num(value_3.clone()));
        } else {
            value_5 = c.call(
                c.get(me.clone(), "loc")?,
                "getAbsTile",
                vec![c.get(me.clone(), "X")?, N(get_num(c, &me, "Y")? - 40.0)],
            )?;
            if (!c.equal(c.get(value_5.clone(), "diagon")?, N(0.0))
                && (c.equal(arg_2.clone(), N(0.0))
                    || c.equal(c.get(value_5.clone(), "diagon")?, arg_2.clone())))
            {
                value_3 =
                    N(c.num(c.call(value_5.clone(), "getMaxY", vec![c.get(me.clone(), "X")?])?));
                c.set(me.clone(), "diagon", c.get(value_5.clone(), "diagon")?)?;
                value_4 = N(c.num(value_3.clone()));
            } else {
                c.set(me.clone(), "diagon", N(0.0))?;
            }
        }
    }
    if (!c.equal(c.get(me.clone(), "diagon")?, N(0.0))
        && (c.equal(arg_2.clone(), N(0.0))
            || c.equal(c.get(value_5.clone(), "diagon")?, arg_2.clone())))
    {
        c.set(me.clone(), "shX1", c.set(me.clone(), "shX2", N(0.0))?)?;
        c.set(me.clone(), "stayPhis", N(2.0))?;
        c.set(me.clone(), "stayMat", c.get(value_5.clone(), "mat")?)?;
    }
    Ok(N(c.num(value_4.clone())))
}

// @as3 ported fe.unit.Unit.sndRunPlay | Rust implementation with shared game objects.
pub(super) fn unit_snd_run_play(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if c.truth(c.bin(
        "<",
        c.get(me.clone(), "rasst2")?,
        N(get_num(c, &me, "sndRunDist")? * get_num(c, &me, "sndRunDist")?),
    )) {
        c.set(
            me.clone(),
            "sndVolkoef",
            N(
                ((get_num(c, &me, "sndRunDist")? - (get_num(c, &me, "rasst2")?).sqrt())
                    / get_num(c, &me, "sndRunDist")?),
            ),
        )?;
        if (get_num(c, &me, "sndVolkoef")? < 0.5) {
            {
                let receiver = me.clone();
                let field = "sndVolkoef";
                let old = c.get(receiver.clone(), field)?;
                c.set(receiver, field, c.bin("*", old, N(2.0)))?;
            }
        } else {
            c.set(me.clone(), "sndVolkoef", N(1.0))?;
        }
        c.call(
            c.class("Snd"),
            "pshum",
            vec![
                c.get(me.clone(), "sndRun")?,
                c.get(me.clone(), "sndVolkoef")?,
            ],
        )?;
    }
    Ok(U)
}

// @as3 ported fe.unit.Unit.visDetails | Rust implementation with shared game objects.
pub(super) fn unit_vis_details(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if is_nullish(&c.get(me.clone(), "hpbar")?) {
        return Ok(U);
    }
    if (((((c.truth(c.bin("<", c.get(me.clone(), "hp")?, c.get(me.clone(), "maxhp")?))
        || ((get_num(c, &me, "armor_qual")? > 0.0)
            && c.truth(c.bin(
                "<",
                c.get(me.clone(), "armor_hp")?,
                c.get(me.clone(), "armor_maxhp")?,
            ))))
        || (get_num(c, &me, "hero")? > 0.0))
        && (get_num(c, &me, "hp")? > 0.0))
        && !(get_bool(c, &me, "invis")?))
        || get_bool(c, &me, "boss")?)
    {
        if get_bool(c, &me, "boss")? {
            c.call(
                c.get(c.get(c.class("World"), "w")?, "gui")?,
                "hpBarBoss",
                vec![N(get_num(c, &me, "hp")? / get_num(c, &me, "maxhp")?)],
            )?;
            c.set(c.get(me.clone(), "hpbar")?, "visible", B(false))?;
        } else {
            c.set(c.get(me.clone(), "hpbar")?, "visible", B(true))?;
            if c.truth(c.bin("<", c.get(me.clone(), "hp")?, c.get(me.clone(), "maxhp")?)) {
                c.set(
                    c.get(c.get(me.clone(), "hpbar")?, "bar")?,
                    "visible",
                    B(true),
                )?;
                c.call(
                    c.get(c.get(me.clone(), "hpbar")?, "bar")?,
                    "gotoAndStop",
                    vec![N((c.num(c.bin(
                        "+",
                        N((1.0 - (get_num(c, &me, "hp")? / get_num(c, &me, "maxhp")?)) * 20.0),
                        N(1.0),
                    )))
                    .floor())],
                )?;
            } else {
                c.set(
                    c.get(c.get(me.clone(), "hpbar")?, "bar")?,
                    "visible",
                    B(false),
                )?;
            }
            if (get_num(c, &me, "armor_qual")? > 0.0) {
                c.set(
                    c.get(c.get(me.clone(), "hpbar")?, "armor")?,
                    "visible",
                    B(true),
                )?;
                c.call(
                    c.get(c.get(me.clone(), "hpbar")?, "armor")?,
                    "gotoAndStop",
                    vec![N((c.num(c.bin(
                        "+",
                        N(
                            (1.0 - (get_num(c, &me, "armor_hp")?
                                / get_num(c, &me, "armor_maxhp")?))
                                * 20.0,
                        ),
                        N(1.0),
                    )))
                    .floor())],
                )?;
            } else {
                c.set(
                    c.get(c.get(me.clone(), "hpbar")?, "armor")?,
                    "visible",
                    B(false),
                )?;
            }
        }
    } else {
        c.set(c.get(me.clone(), "hpbar")?, "visible", B(false))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.Unit.sound | Rust implementation with shared game objects.
pub(super) fn unit_sound(c: &Runtime, me: V, args: &[V]) -> Result<V> {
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

// @as3 ported fe.unit.Unit.setEffParams | Rust implementation with shared game objects.
pub(super) fn unit_set_eff_params(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut local_i = U;
    let mut local_eff = Null;
    let mut local_effid = U;
    let mut local_sk = U;
    match (|| -> Result<()> {
        c.set(me.clone(), "tormoz", N(1.0))?;
        c.set(me.clone(), "precMultCont", N(1.0))?;
        c.set(me.clone(), "rapidMultCont", N(1.0))?;
        if is_nullish(&c.get(me.clone(), "begvulner")?) {
            return Err(Flow::Return(c.coerce(U, "*")));
        }
        local_i = N(0.0);
        while c.truth(c.bin("<", local_i.clone(), c.get(c.class("Unit"), "kolVulners")?)) {
            c.tick()?;
            c.set(
                c.get(me.clone(), "vulner")?,
                &c.text(local_i.clone()),
                c.get(c.get(me.clone(), "begvulner")?, &c.text(local_i.clone()))?,
            )?;
            local_i = c.bin("+", local_i.clone(), N(1.0));
        }
        if (!(get_bool(c, &me, "player")?)
            && c.equal(c.get(c.get(me.clone(), "loc")?, "biom")?, N(5.0)))
        {
            c.set(
                c.get(me.clone(), "vulner")?,
                &c.text(c.get(c.class("Unit"), "D_PINK")?),
                N(0.0),
            )?;
        }
        for item in c.items(c.get(me.clone(), "effects")?, true)? {
            local_eff = c.coerce(item, "Effect");
            local_effid = c.get(local_eff.clone(), "id")?;
            local_sk = c.get(
                c.select(
                    c.get(c.get(c.class("AllData"), "d")?, "eff")?,
                    |candidate| {
                        Ok(c.truth(B(
                            c.equal(c.get(candidate.clone(), "@id")?, local_effid.clone())
                        )))
                    },
                )?,
                &c.text(N(0.0)),
            )?;
            c.call(
                me.clone(),
                "setSkillParam",
                vec![
                    local_sk.clone(),
                    if get_bool(c, &local_eff, "vse")? {
                        N(0.0)
                    } else {
                        N(1.0)
                    },
                ],
            )?;
        }
        c.call(me.clone(), "setHeroVulners", vec![])?;
        Ok(())
    })() {
        Ok(()) => {}
        Err(Flow::Error(_)) => {
            c.global(
                "trace",
                vec![s("ошибка эффектов"), c.get(me.clone(), "nazv")?],
            )?;
        }
        Err(other) => return Err(other),
    }
    Ok(U)
}

// @as3 ported fe.unit.Unit.getTileVisi | Rust implementation with shared game objects.
pub(super) fn unit_get_tile_visi(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(c.num(args.first().cloned().unwrap_or(N(0.3))));
    Ok(B(c.truth(c.bin(
        ">",
        c.get(
            c.call(
                c.get(me.clone(), "loc")?,
                "getAbsTile",
                vec![
                    c.get(me.clone(), "X")?,
                    N(get_num(c, &me, "Y")? - (get_num(c, &me, "scY")? / 2.0)),
                ],
            )?,
            "visi",
        )?,
        arg_1.clone(),
    ))))
}

// @as3 ported fe.unit.Unit.look | Rust implementation with shared game objects.
pub(super) fn unit_look(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let arg_2 = B(c.truth(args.get(1).cloned().unwrap_or(B(true))));
    let arg_3 = N(c.num(args.get(2).cloned().unwrap_or(N(0.0))));
    let arg_4 = N(c.num(args.get(3).cloned().unwrap_or(N(0.0))));
    let mut value_11 = N(f64::NAN);
    let mut value_12 = N(f64::NAN);
    let mut value_13 = U;
    let mut value_14 = U;
    let mut value_15 = Null;
    if (is_nullish(&arg_1)
        || (((c.num(arg_4.clone()) <= 0.0) && (c.num(arg_3.clone()) <= 0.0))
            && (get_num(c, &me, "vision")? <= 0.0)))
    {
        return Ok(N(0.0));
    }
    let value_5 = N(get_num(c, &arg_1, "X")? - get_num(c, &me, "eyeX")?);
    let value_6 = N(
        ((get_num(c, &arg_1, "Y")? - (get_num(c, &arg_1, "scY")? * 0.6))
            - get_num(c, &me, "eyeY")?),
    );
    if (c.equal(c.get(me.clone(), "eyeX")?, N(-c.num(N(1000.0))))
        || c.equal(c.get(me.clone(), "eyeY")?, N(-c.num(N(1000.0)))))
    {
        c.set(me.clone(), "eyeX", c.get(me.clone(), "X")?)?;
        c.set(me.clone(), "eyeY", N(get_num(c, &me, "Y")? - 30.0))?;
    }
    let mut value_7 = arg_4.clone();
    if (c.num(arg_4.clone()) <= 0.0) {
        value_7 = N(c.num(c.bin(
            "+",
            N(
                ((get_num(c, &arg_1, "visibility")? * get_num(c, &arg_1, "stealthMult")?)
                    * get_num(c, &c.get(me.clone(), "loc")?, "visMult")?),
            ),
            c.get(arg_1.clone(), "demask")?,
        )) * c.num(if c.truth(arg_3.clone()) {
            arg_3.clone()
        } else {
            c.get(me.clone(), "vision")?
        }));
    }
    if (((c.equal(c.get(me.clone(), "vKonus")?, N(0.0)) && !(c.truth(arg_2.clone())))
        && c.truth(c.bin(
            ">",
            N(c.num(value_6.clone()) * c.num(value_6.clone())),
            N(c.num(value_5.clone()) * c.num(value_5.clone())),
        )))
        && (c.num(value_6.clone()) > 0.0))
    {
        value_7 = c.bin(
            "*",
            value_7.clone(),
            c.bin(
                "+",
                N(0.5),
                N(0.5 * (c.num(value_5.clone()) / c.num(value_6.clone())).abs()),
            ),
        );
    }
    let value_8 = N(c.num(c.bin(
        "+",
        N(c.num(value_5.clone()) * c.num(value_5.clone())),
        N(c.num(value_6.clone()) * c.num(value_6.clone())),
    )));
    if c.truth(c.bin(
        ">",
        value_8.clone(),
        N((c.num(value_7.clone()) * c.num(value_7.clone())) * 16.0),
    )) {
        return Ok(N(0.0));
    }
    if (((c.equal(c.get(me.clone(), "vKonus")?, N(0.0)) && !(c.truth(arg_2.clone())))
        && ((c.num(value_5.clone()) * get_num(c, &me, "storona")?) < 0.0))
        && c.truth(c.bin(
            ">",
            value_8.clone(),
            N(get_num(c, &me, "detecting")? * get_num(c, &me, "detecting")?),
        )))
    {
        return Ok(N(0.0));
    }
    if (get_num(c, &me, "vKonus")? > 0.0) {
        value_11 = N((c.num(value_6.clone())).atan2(c.num(value_5.clone())));
        value_12 = N(get_num(c, &me, "vAngle")? - c.num(value_11.clone()));
        if c.truth(c.bin(">", value_12.clone(), N(std::f64::consts::PI))) {
            value_12 = N(c.num(c.bin("-", value_12.clone(), N(std::f64::consts::PI * 2.0))));
        }
        if c.truth(c.bin("<", value_12.clone(), N(-c.num(N(std::f64::consts::PI))))) {
            value_12 = N(c.num(c.bin("+", value_12.clone(), N(std::f64::consts::PI * 2.0))));
        }
        if c.truth(c.bin(
            ">",
            N((c.num(value_12.clone())).abs()),
            N(get_num(c, &me, "vKonus")? / 2.0),
        )) {
            return Ok(N(0.0));
        }
    }
    let value_9 = c.bin(
        "+",
        N((c.num(c.call(
            c.class("Math"),
            "max",
            vec![
                N((c.num(value_5.clone())).abs()),
                N((c.num(value_6.clone())).abs()),
            ],
        )?) / get_num(c, &c.class("World"), "maxdelta")?)
        .floor()),
        N(1.0),
    );
    let mut value_10 = if get_bool(c, &me, "mater")? {
        N(1.0)
    } else {
        N(4.0)
    };
    while c.truth(c.bin("<", value_10.clone(), value_9.clone())) {
        c.tick()?;
        value_13 = c.bin(
            "+",
            c.bin(
                "+",
                c.get(me.clone(), "X")?,
                N((get_num(c, &me, "scX")? * 0.25) * get_num(c, &me, "storona")?),
            ),
            N((c.num(value_5.clone()) * c.num(value_10.clone())) / c.num(value_9.clone())),
        );
        value_14 = c.bin(
            "+",
            N(get_num(c, &me, "Y")? - (get_num(c, &me, "scY")? * 0.75)),
            N((c.num(value_6.clone()) * c.num(value_10.clone())) / c.num(value_9.clone())),
        );
        value_15 = c.call(
            c.get(c.get(c.class("World"), "w")?, "loc")?,
            "getTile",
            vec![
                N((c.num(value_13.clone()) / get_num(c, &c.class("Tile"), "tileX")?).floor()),
                N((c.num(value_14.clone()) / get_num(c, &c.class("Tile"), "tileY")?).floor()),
            ],
        )?;
        if ((((c.equal(c.get(value_15.clone(), "phis")?, N(1.0))
            && c.truth(c.bin(">=", value_13.clone(), c.get(value_15.clone(), "phX1")?)))
            && c.truth(c.bin("<=", value_13.clone(), c.get(value_15.clone(), "phX2")?)))
            && c.truth(c.bin(">=", value_14.clone(), c.get(value_15.clone(), "phY1")?)))
            && c.truth(c.bin("<=", value_14.clone(), c.get(value_15.clone(), "phY2")?)))
        {
            return Ok(N(0.0));
        }
        value_10 = c.bin("+", value_10.clone(), N(1.0));
    }
    if c.truth(c.bin(
        "<",
        value_8.clone(),
        N(get_num(c, &arg_1, "detecting")? * get_num(c, &arg_1, "detecting")?),
    )) {
        return Ok(N(20.0));
    }
    if c.truth(c.bin(
        "<",
        value_8.clone(),
        N(c.num(value_7.clone()) * c.num(value_7.clone())),
    )) {
        return Ok(N(4.0));
    }
    Ok(N(((c.num(value_7.clone()) * c.num(value_7.clone()))
        / c.num(value_8.clone()))
        * 4.0))
}

// @as3 ported fe.unit.VirtualUnit.damage | Rust implementation with shared game objects.
pub(super) fn virtual_unit_damage(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_2 = N(f64::from(to_i32(c.num(arg(args, 1)))));
    if ((get_num(c, &me, "nTipDam")? >= 0.0)
        && !c.equal(c.get(me.clone(), "nTipDam")?, arg_2.clone()))
    {
        return Ok(N(0.0));
    }
    c.call(c.get(me.clone(), "owner")?, "command", vec![s("dam")])?;
    Ok(N(1.0))
}

// @as3 ported fe.unit.VirtualUnit.udarBullet | Rust implementation with shared game objects.
pub(super) fn virtual_unit_udar_bullet(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    if ((get_num(c, &me, "nTipDam")? >= 0.0)
        && !c.equal(
            c.get(me.clone(), "nTipDam")?,
            c.get(arg_1.clone(), "tipDamage")?,
        ))
    {
        return Ok(N(f64::from(to_i32(c.num(N(0.0))))));
    }
    c.call(c.get(me.clone(), "owner")?, "command", vec![s("dam")])?;
    Ok(N(f64::from(to_i32(c.num(N(1.0))))))
}
