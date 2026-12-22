use super::*;

// @as3 ported fe.graph.Emitter.cast | Rust implementation with shared game objects.
pub(super) fn emitter_cast(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let arg_2 = N(c.num(arg(args, 1)));
    let arg_3 = N(c.num(arg(args, 2)));
    let arg_4 = args.get(3).cloned().unwrap_or(Null);
    let mut value_6 = Null;
    let mut value_8 = N(f64::NAN);
    let mut value_9 = N(f64::NAN);
    let mut value_10 = U;
    let mut value_11 = U;
    let mut value_12 = U;
    let mut value_13 = U;
    let mut value_5 = U;
    let mut value_7 = U;
    if (is_nullish(&arg_1) || !(get_bool(c, &arg_1, "active")?)) {
        return Ok(Null);
    }
    if (c.truth(c.bin(
        ">",
        c.get(c.class("Emitter"), "kol2")?,
        c.get(c.get(c.class("World"), "w")?, "maxParts")?,
    )) && c.equal(c.get(me.clone(), "imp")?, N(0.0)))
    {
        return Ok(Null);
    }
    value_5 = N(f64::from(to_i32(c.num(N(1.0)))));
    if (c.truth(arg_4.clone()) && get_bool(c, &arg_4, "kol")?) {
        value_5 = N(f64::from(to_i32(
            c.num(N(f64::from(to_i32(get_num(c, &arg_4, "kol")?)))),
        )));
    }
    if (c.num(value_5.clone()) > 50.0) {
        value_5 = N(f64::from(to_i32(c.num(N(50.0)))));
    }
    c.set(me.clone(), "frame", c.set(me.clone(), "dframe", N(0.0))?)?;
    value_7 = N(1.0);
    while c.truth(c.bin("<=", value_7.clone(), value_5.clone())) {
        c.tick()?;
        if ((get_num(c, &me, "maxkol")? > 0.0)
            && (get_num(
                c,
                &c.get(c.class("Emitter"), "kols")?,
                &c.text(c.get(me.clone(), "maxkol")?),
            )? >= 12.0))
        {
            return Ok(value_6.clone());
        }
        value_6 = c.create("Part", vec![])?;
        c.set(value_6.clone(), "loc", arg_1.clone())?;
        c.set(value_6.clone(), "sloy", c.get(me.clone(), "sloy")?)?;
        c.set(value_6.clone(), "X", arg_2.clone())?;
        c.set(value_6.clone(), "Y", arg_3.clone())?;
        if get_bool(c, &me, "rx")? {
            {
                let receiver = value_6.clone();
                let field = "X";
                let old = c.get(receiver.clone(), field)?;
                c.set(
                    receiver,
                    field,
                    c.bin("+", old, N((c.random() - 0.5) * get_num(c, &me, "rx")?)),
                )?;
            }
        }
        if get_bool(c, &me, "ry")? {
            {
                let receiver = value_6.clone();
                let field = "Y";
                let old = c.get(receiver.clone(), field)?;
                c.set(
                    receiver,
                    field,
                    c.bin("+", old, N((c.random() - 0.5) * get_num(c, &me, "ry")?)),
                )?;
            }
        }
        if (get_num(c, &me, "maxkol")? > 0.0) {
            c.set(value_6.clone(), "maxkol", c.get(me.clone(), "maxkol")?)?;
            {
                let receiver = c.get(c.class("Emitter"), "kols")?;
                let field = &c.text(c.get(me.clone(), "maxkol")?);
                let old = c.get(receiver.clone(), field)?;
                c.set(receiver, field, c.bin("+", old, N(1.0)))?;
            }
        }
        c.set(value_6.clone(), "vClass", c.get(me.clone(), "visClass")?)?;
        if (c.num(c.bin("+", c.get(me.clone(), "minv")?, c.get(me.clone(), "rv")?)) > 0.0) {
            value_8 = N((c.random() * std::f64::consts::PI) * 2.0);
            value_9 = N(c.num(c.bin(
                "+",
                N(c.random() * get_num(c, &me, "rv")?),
                c.get(me.clone(), "minv")?,
            )));
            c.set(
                value_6.clone(),
                "dx",
                N((c.num(value_8.clone())).sin() * c.num(value_9.clone())),
            )?;
            c.set(
                value_6.clone(),
                "dy",
                N((c.num(value_8.clone())).cos() * c.num(value_9.clone())),
            )?;
        }
        if get_bool(c, &me, "rdx")? {
            {
                let receiver = value_6.clone();
                let field = "dx";
                let old = c.get(receiver.clone(), field)?;
                c.set(
                    receiver,
                    field,
                    c.bin("+", old, N((c.random() - 0.5) * get_num(c, &me, "rdx")?)),
                )?;
            }
        }
        if get_bool(c, &me, "rdy")? {
            {
                let receiver = value_6.clone();
                let field = "dy";
                let old = c.get(receiver.clone(), field)?;
                c.set(
                    receiver,
                    field,
                    c.bin("+", old, N((c.random() - 0.5) * get_num(c, &me, "rdy")?)),
                )?;
            }
        }
        {
            let receiver = value_6.clone();
            let field = "dx";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("+", old, c.get(me.clone(), "dx")?))?;
        }
        {
            let receiver = value_6.clone();
            let field = "dy";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("+", old, c.get(me.clone(), "dy")?))?;
        }
        if get_bool(c, &me, "rdr")? {
            c.set(
                value_6.clone(),
                "dr",
                N((c.random() - 0.5) * get_num(c, &me, "rdr")?),
            )?;
        }
        if get_bool(c, &me, "rot")? {
            c.set(value_6.clone(), "r", N(c.random() * 360.0))?;
        }
        if c.truth(arg_4.clone()) {
            if get_bool(c, &arg_4, "rx")? {
                {
                    let receiver = value_6.clone();
                    let field = "X";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(
                        receiver,
                        field,
                        c.bin("+", old, N((c.random() - 0.5) * get_num(c, &arg_4, "rx")?)),
                    )?;
                }
            }
            if get_bool(c, &arg_4, "ry")? {
                {
                    let receiver = value_6.clone();
                    let field = "Y";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(
                        receiver,
                        field,
                        c.bin("+", old, N((c.random() - 0.5) * get_num(c, &arg_4, "ry")?)),
                    )?;
                }
            }
            if get_bool(c, &arg_4, "dx")? {
                {
                    let receiver = value_6.clone();
                    let field = "dx";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(
                        receiver,
                        field,
                        c.bin("+", old, c.get(arg_4.clone(), "dx")?),
                    )?;
                }
            }
            if get_bool(c, &arg_4, "dy")? {
                {
                    let receiver = value_6.clone();
                    let field = "dy";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(
                        receiver,
                        field,
                        c.bin("+", old, c.get(arg_4.clone(), "dy")?),
                    )?;
                }
            }
            if get_bool(c, &arg_4, "dr")? {
                {
                    let receiver = value_6.clone();
                    let field = "dr";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(
                        receiver,
                        field,
                        c.bin("+", old, c.get(arg_4.clone(), "dr")?),
                    )?;
                }
            }
            if !is_nullish(&c.get(arg_4.clone(), "md")?) {
                {
                    let receiver = value_6.clone();
                    let field = "dx";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(
                        receiver,
                        field,
                        c.bin("*", old, c.get(arg_4.clone(), "md")?),
                    )?;
                }
                {
                    let receiver = value_6.clone();
                    let field = "dy";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(
                        receiver,
                        field,
                        c.bin("*", old, c.get(arg_4.clone(), "md")?),
                    )?;
                }
            }
            if get_bool(c, &arg_4, "frame")? {
                c.set(me.clone(), "frame", c.get(arg_4.clone(), "frame")?)?;
            }
            if get_bool(c, &arg_4, "dframe")? {
                c.set(me.clone(), "dframe", c.get(arg_4.clone(), "dframe")?)?;
            }
            if get_bool(c, &arg_4, "otklad")? {
                c.set(me.clone(), "otklad", c.get(arg_4.clone(), "otklad")?)?;
            }
        }
        c.set(
            value_6.clone(),
            "ddy",
            N(get_num(c, &c.class("World"), "ddy")? * get_num(c, &me, "grav")?),
        )?;
        c.set(value_6.clone(), "brake", c.get(me.clone(), "brake")?)?;
        if get_bool(c, &me, "rgrav")? {
            {
                let receiver = value_6.clone();
                let field = "ddy";
                let old = c.get(receiver.clone(), field)?;
                c.set(
                    receiver,
                    field,
                    c.bin(
                        "+",
                        old,
                        N(
                            ((get_num(c, &c.class("World"), "ddy")? * get_num(c, &me, "rgrav")?)
                                * c.random()),
                        ),
                    ),
                )?;
            }
        }
        c.set(
            value_6.clone(),
            "liv",
            c.set(
                value_6.clone(),
                "mliv",
                c.bin(
                    "+",
                    N((c.random() * get_num(c, &me, "rliv")?).floor()),
                    c.get(me.clone(), "minliv")?,
                ),
            )?,
        )?;
        c.set(value_6.clone(), "isAlph", c.get(me.clone(), "alph")?)?;
        c.set(value_6.clone(), "isPreAlph", c.get(me.clone(), "prealph")?)?;
        c.set(value_6.clone(), "isAnim", c.get(me.clone(), "anim")?)?;
        c.set(value_6.clone(), "isMove", {
            let lhs = {
                let lhs = B(!c.equal(c.get(value_6.clone(), "dx")?, N(0.0)));
                if !c.truth(lhs.clone()) {
                    B(!c.equal(c.get(value_6.clone(), "dy")?, N(0.0)))
                } else {
                    lhs
                }
            };
            if !c.truth(lhs.clone()) {
                B(!c.equal(c.get(value_6.clone(), "ddy")?, N(0.0)))
            } else {
                lhs
            }
        })?;
        c.set(value_6.clone(), "water", c.get(me.clone(), "water")?)?;
        if get_bool(c, &me, "blitx")? {
            c.set(value_6.clone(), "blitX", c.get(me.clone(), "blitx")?)?;
        }
        if get_bool(c, &me, "blity")? {
            c.set(value_6.clone(), "blitY", c.get(me.clone(), "blity")?)?;
        }
        if get_bool(c, &me, "blitd")? {
            c.set(value_6.clone(), "blitDelta", c.get(me.clone(), "blitd")?)?;
        }
        if (get_num(c, &me, "blitf")? > 0.0) {
            c.set(value_6.clone(), "blitMFrame", c.get(me.clone(), "blitf")?)?;
            c.set(
                value_6.clone(),
                "blitFrame",
                N((c.random() * get_num(c, &me, "blitf")?).floor()),
            )?;
        }
        if (get_num(c, &me, "otklad")? > 0.0) {
            c.set(
                value_6.clone(),
                "otklad",
                N((c.num(c.bin("+", N(c.random() * get_num(c, &me, "otklad")?), N(1.0)))).floor()),
            )?;
        }
        if get_bool(c, &me, "vis")? {
            c.call(
                value_6.clone(),
                "initVis",
                vec![c.bin(
                    "+",
                    c.get(me.clone(), "frame")?,
                    if c.equal(c.get(me.clone(), "dframe")?, N(0.0)) {
                        N(0.0)
                    } else {
                        N(
                            (c.num(c.bin("+", N(c.random() * get_num(c, &me, "dframe")?), N(1.0))))
                                .floor(),
                        )
                    },
                )],
            )?;
        }
        if get_bool(c, &me, "blit")? {
            c.call(
                value_6.clone(),
                "initBlit",
                vec![c.get(me.clone(), "blit")?],
            )?;
        }
        if get_bool(c, &value_6, "vis")? {
            if (c.truth(arg_4.clone()) && get_bool(c, &arg_4, "alpha")?) {
                c.set(
                    c.get(value_6.clone(), "vis")?,
                    "alpha",
                    c.get(arg_4.clone(), "alpha")?,
                )?;
            }
            if (c.truth(arg_4.clone()) && get_bool(c, &arg_4, "scale")?) {
                c.set(
                    c.get(value_6.clone(), "vis")?,
                    "scaleX",
                    c.set(
                        c.get(value_6.clone(), "vis")?,
                        "scaleY",
                        c.get(arg_4.clone(), "scale")?,
                    )?,
                )?;
            }
            if (c.truth(arg_4.clone()) && get_bool(c, &arg_4, "rotation")?) {
                c.set(
                    c.get(value_6.clone(), "vis")?,
                    "rotation",
                    c.get(arg_4.clone(), "rotation")?,
                )?;
            }
            c.set(
                c.get(value_6.clone(), "vis")?,
                "blendMode",
                c.get(me.clone(), "blend")?,
            )?;
            if !c.equal(c.get(me.clone(), "scale")?, N(1.0)) {
                c.set(
                    c.get(value_6.clone(), "vis")?,
                    "scaleX",
                    c.set(
                        c.get(value_6.clone(), "vis")?,
                        "scaleY",
                        c.get(me.clone(), "scale")?,
                    )?,
                )?;
            }
            if !c.equal(c.get(me.clone(), "rsc")?, N(0.0)) {
                c.set(
                    c.get(value_6.clone(), "vis")?,
                    "scaleX",
                    c.set(
                        c.get(value_6.clone(), "vis")?,
                        "scaleY",
                        c.bin(
                            "+",
                            N(get_num(c, &me, "scale")? - get_num(c, &me, "rsc")?),
                            N(c.random() * get_num(c, &me, "rsc")?),
                        ),
                    )?,
                )?;
            }
            if get_bool(c, &me, "ctrans")? {
                c.set(
                    c.get(c.get(value_6.clone(), "vis")?, "transform")?,
                    "colorTransform",
                    c.get(arg_1.clone(), "cTransform")?,
                )?;
            }
            if (get_bool(c, &me, "filter")?
                && get_bool(
                    c,
                    &c.get(c.class("Emitter"), "fils")?,
                    &c.text(c.get(me.clone(), "filter")?),
                )?)
            {
                c.set(
                    c.get(value_6.clone(), "vis")?,
                    "filters",
                    c.get(
                        c.get(c.class("Emitter"), "fils")?,
                        &c.text(c.get(me.clone(), "filter")?),
                    )?,
                )?;
            }
            if (((c.truth(arg_4.clone()) && !is_nullish(&c.get(arg_4.clone(), "celx")?))
                && !is_nullish(&c.get(arg_4.clone(), "cely")?))
                && get_bool(c, &c.get(value_6.clone(), "vis")?, "len")?)
            {
                value_10 = N(get_num(c, &arg_4, "celx")? - get_num(c, &value_6, "X")?);
                value_11 = N(get_num(c, &arg_4, "cely")? - get_num(c, &value_6, "Y")?);
                value_12 = N((c.num(c.bin(
                    "+",
                    N(c.num(value_10.clone()) * c.num(value_10.clone())),
                    N(c.num(value_11.clone()) * c.num(value_11.clone())),
                )))
                .sqrt());
                value_13 = N(
                    (((c.num(value_11.clone())).atan2(c.num(value_10.clone())) * 180.0)
                        / std::f64::consts::PI),
                );
                c.set(
                    c.get(c.get(value_6.clone(), "vis")?, "len")?,
                    "scaleX",
                    N(c.num(value_12.clone())
                        / get_num(c, &c.get(c.get(value_6.clone(), "vis")?, "len")?, "width")?),
                )?;
                c.set(
                    c.get(c.get(value_6.clone(), "vis")?, "len")?,
                    "rotation",
                    value_13.clone(),
                )?;
                if get_bool(c, &c.get(value_6.clone(), "vis")?, "fl")? {
                    c.set(
                        c.get(c.get(value_6.clone(), "vis")?, "fl")?,
                        "x",
                        value_10.clone(),
                    )?;
                    c.set(
                        c.get(c.get(value_6.clone(), "vis")?, "fl")?,
                        "y",
                        value_11.clone(),
                    )?;
                }
            }
            if (c.truth(arg_4.clone()) && get_bool(c, &arg_4, "mirr")?) {
                c.set(
                    c.get(value_6.clone(), "vis")?,
                    "scaleX",
                    N(-c.num(c.get(c.get(value_6.clone(), "vis")?, "scaleX")?)),
                )?;
            }
            c.call(arg_1.clone(), "addObj", vec![value_6.clone()])?;
            if get_bool(c, &me, "prealph")? {
                c.set(c.get(value_6.clone(), "vis")?, "alpha", N(0.0))?;
            }
            if (c.equal(c.get(me.clone(), "id")?, s("numb")) && get_bool(c, &arg_4, "txt")?) {
                c.set(
                    c.get(c.get(value_6.clone(), "vis")?, "numb")?,
                    "text",
                    c.get(arg_4.clone(), "txt")?,
                )?;
            }
            if ((c.equal(c.get(me.clone(), "id")?, s("replic"))
                || c.equal(c.get(me.clone(), "id")?, s("replic2")))
                && get_bool(c, &arg_4, "txt")?)
            {
                c.set(
                    c.get(c.get(c.get(value_6.clone(), "vis")?, "text")?, "text")?,
                    "text",
                    c.get(arg_4.clone(), "txt")?,
                )?;
            }
            if ((c.equal(c.get(me.clone(), "id")?, s("gui"))
                || c.equal(c.get(me.clone(), "id")?, s("take")))
                && get_bool(c, &arg_4, "txt")?)
            {
                c.set(
                    c.get(c.get(c.get(value_6.clone(), "vis")?, "text")?, "text")?,
                    "styleSheet",
                    c.get(c.get(c.get(c.class("World"), "w")?, "gui")?, "style")?,
                )?;
                c.set(
                    c.get(c.get(c.get(value_6.clone(), "vis")?, "text")?, "text")?,
                    "htmlText",
                    c.get(arg_4.clone(), "txt")?,
                )?;
            }
            if get_bool(c, &me, "camscale")? {
                c.set(
                    c.get(value_6.clone(), "vis")?,
                    "scaleX",
                    c.set(
                        c.get(value_6.clone(), "vis")?,
                        "scaleY",
                        N(1.0
                            / get_num(c, &c.get(c.get(c.class("World"), "w")?, "cam")?, "scaleV")?),
                    )?,
                )?;
                if (c.truth(arg_4.clone()) && get_bool(c, &arg_4, "scale")?) {
                    {
                        let receiver = c.get(value_6.clone(), "vis")?;
                        let field = "scaleX";
                        let old = c.get(receiver.clone(), field)?;
                        c.set(
                            receiver,
                            field,
                            c.bin("*", old, c.get(arg_4.clone(), "scale")?),
                        )?;
                    }
                    {
                        let receiver = c.get(value_6.clone(), "vis")?;
                        let field = "scaleY";
                        let old = c.get(receiver.clone(), field)?;
                        c.set(
                            receiver,
                            field,
                            c.bin("*", old, c.get(arg_4.clone(), "scale")?),
                        )?;
                    }
                }
            }
        }
        value_7 = c.bin("+", value_7.clone(), N(1.0));
    }
    Ok(value_6.clone())
}

// @as3 ported fe.graph.GrLoader.funLoaded | Rust implementation with shared game objects.
pub(super) fn gr_loader_fun_loaded(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let mut value_3 = U;
    c.set(
        me.clone(),
        "res",
        c.get(c.get(arg_1.clone(), "target")?, "content")?,
    )?;
    c.set(me.clone(), "isLoad", B(true))?;
    c.set(me.clone(), "progressLoad", N(1.0))?;
    value_3 = N(f64::from(to_i32(c.num(N(f64::from(to_i32(c.num(
        c.bin("+", c.get(c.class("GrLoader"), "kolIsLoad")?, N(1.0)),
    ))))))));
    c.set(c.class("GrLoader"), "kolIsLoad", value_3.clone())?;
    c.call(
        c.get(me.clone(), "gr")?,
        "checkLoaded",
        vec![c.get(me.clone(), "id")?],
    )?;
    c.call(
        c.get(c.get(me.clone(), "loader")?, "contentLoaderInfo")?,
        "removeEventListener",
        vec![
            c.get(c.class("Event"), "COMPLETE")?,
            c.get(me.clone(), "funLoaded")?,
        ],
    )?;
    c.call(
        c.get(c.get(me.clone(), "loader")?, "contentLoaderInfo")?,
        "removeEventListener",
        vec![
            c.get(c.class("ProgressEvent"), "PROGRESS")?,
            c.get(me.clone(), "funProgress")?,
        ],
    )?;
    Ok(U)
}

// @as3 ported fe.graph.Part.step | Rust implementation with shared game objects.
pub(super) fn part_step(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_1 = U;
    if (get_num(c, &me, "otklad")? > 0.0) {
        c.set(c.get(me.clone(), "vis")?, "visible", B(false))?;
        c.call(c.get(me.clone(), "vis")?, "stop", vec![])?;
        {
            let receiver = me.clone();
            let field = "otklad";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("-", old, N(1.0)))?;
        }
        return Ok(U);
    }
    if c.equal(c.get(c.get(me.clone(), "vis")?, "visible")?, B(false)) {
        c.set(c.get(me.clone(), "vis")?, "visible", B(true))?;
        if (get_num(c, &me, "isAnim")? > 0.0) {
            c.call(c.get(me.clone(), "vis")?, "play", vec![])?;
        }
    }
    if get_bool(c, &me, "isMove")? {
        {
            let receiver = me.clone();
            let field = "X";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("+", old, c.get(me.clone(), "dx")?))?;
        }
        {
            let receiver = me.clone();
            let field = "Y";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("+", old, c.get(me.clone(), "dy")?))?;
        }
        {
            let receiver = me.clone();
            let field = "dy";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("+", old, c.get(me.clone(), "ddy")?))?;
        }
        {
            let receiver = me.clone();
            let field = "r";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("+", old, c.get(me.clone(), "dr")?))?;
        }
        c.set(c.get(me.clone(), "vis")?, "x", c.get(me.clone(), "X")?)?;
        c.set(c.get(me.clone(), "vis")?, "y", c.get(me.clone(), "Y")?)?;
        c.set(
            c.get(me.clone(), "vis")?,
            "rotation",
            c.get(me.clone(), "r")?,
        )?;
        {
            let receiver = me.clone();
            let field = "dx";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin("*", old, c.get(me.clone(), "brake")?),
            )?;
        }
        {
            let receiver = me.clone();
            let field = "dy";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin("*", old, c.get(me.clone(), "brake")?),
            )?;
        }
    }
    if (get_bool(c, &me, "isAlph")? && (get_num(c, &me, "liv")? < 9.0)) {
        c.set(
            c.get(me.clone(), "vis")?,
            "alpha",
            N(get_num(c, &me, "liv")? / 10.0),
        )?;
    } else {
        if (get_bool(c, &me, "isPreAlph")?
            && ((get_num(c, &me, "mliv")? - get_num(c, &me, "liv")?) < 9.0))
        {
            c.set(
                c.get(me.clone(), "vis")?,
                "alpha",
                N((get_num(c, &me, "mliv")? - get_num(c, &me, "liv")?) / 10.0),
            )?;
        } else {
            if (get_bool(c, &me, "isAlph")? || get_bool(c, &me, "isPreAlph")?) {
                c.set(c.get(me.clone(), "vis")?, "alpha", N(1.0))?;
            }
        }
    }
    if ((get_bool(c, &me, "isAnim")? && get_bool(c, &me, "blitData")?)
        && c.truth(c.bin(
            "<",
            N(get_num(c, &me, "blitFrame")? * get_num(c, &me, "blitX")?),
            c.get(c.get(me.clone(), "blitData")?, "width")?,
        )))
    {
        c.call(
            me.clone(),
            "blit",
            vec![N((get_num(c, &me, "blitFrame")?).floor())],
        )?;
        {
            let receiver = me.clone();
            let field = "blitFrame";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin("+", old, c.get(me.clone(), "blitDelta")?),
            )?;
        }
        if ((get_num(c, &me, "blitMFrame")? > 0.0)
            && c.truth(c.bin(
                ">=",
                c.get(me.clone(), "blitFrame")?,
                c.get(me.clone(), "blitMFrame")?,
            )))
        {
            c.set(me.clone(), "blitFrame", N(0.0))?;
        }
    }
    if (get_num(c, &me, "water")? > 0.0) {
        value_1 = c.get(
            c.call(
                c.get(me.clone(), "loc")?,
                "getAbsTile",
                vec![c.get(me.clone(), "X")?, c.get(me.clone(), "Y")?],
            )?,
            "water",
        )?;
        if ((c.equal(c.get(me.clone(), "water")?, N(2.0)) && c.equal(value_1.clone(), N(0.0)))
            || (c.equal(c.get(me.clone(), "water")?, N(1.0)) && (c.num(value_1.clone()) > 0.0)))
        {
            c.set(me.clone(), "liv", N(1.0))?;
        }
    }
    {
        let receiver = me.clone();
        let field = "liv";
        let old = c.get(receiver.clone(), field)?;
        c.set(receiver, field, c.bin("-", old, N(1.0)))?;
    }
    if (get_num(c, &me, "liv")? <= 0.0) {
        c.call(me.clone(), "setNull", vec![])?;
    }
    {
        let receiver = c.class("Emitter");
        let field = "kol1";
        let old = c.get(receiver.clone(), field)?;
        c.set(receiver, field, c.bin("+", old, N(1.0)))?;
    }
    Ok(U)
}
