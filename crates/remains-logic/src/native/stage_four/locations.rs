use super::*;

// @as3 ported fe.loc.Area.Area | Rust implementation with shared game objects.
pub(super) fn area_area(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let arg_2 = args.get(1).cloned().unwrap_or(Null);
    let arg_3 = args.get(2).cloned().unwrap_or(Null);
    let arg_4 = B(c.truth(args.get(3).cloned().unwrap_or(B(false))));
    let mut value_5 = U;
    let mut value_6 = Null;
    let mut value_7 = U;
    let mut value_8 = U;
    let mut value_9 = Null;
    let mut value_10 = c.coerce(Null, "String");
    let mut value_11 = Null;
    c.set(me.clone(), "loc", arg_1.clone())?;
    if c.truth(arg_2.clone()) {
        c.set(me.clone(), "bx", c.get(arg_2.clone(), "@x")?)?;
        c.set(me.clone(), "by", c.get(arg_2.clone(), "@y")?)?;
        if c.truth(c.call(c.get(arg_2.clone(), "@w")?, "length", vec![])?) {
            c.set(me.clone(), "rx", c.get(arg_2.clone(), "@w")?)?;
        }
        if c.truth(arg_4.clone()) {
            c.set(
                me.clone(),
                "bx",
                N(
                    ((get_num(c, &c.get(me.clone(), "loc")?, "spaceX")? - get_num(c, &me, "bx")?)
                        - get_num(c, &me, "rx")?),
                ),
            )?;
        }
        c.set(
            me.clone(),
            "scX",
            N(get_num(c, &me, "rx")? * get_num(c, &c.class("World"), "tileX")?),
        )?;
        c.set(
            me.clone(),
            "X",
            c.set(
                me.clone(),
                "X1",
                N(get_num(c, &me, "bx")? * get_num(c, &c.class("World"), "tileX")?),
            )?,
        )?;
        c.set(
            me.clone(),
            "Y",
            c.set(
                me.clone(),
                "Y2",
                c.bin(
                    "+",
                    N(get_num(c, &me, "by")? * get_num(c, &c.class("World"), "tileY")?),
                    c.get(c.class("World"), "tileY")?,
                ),
            )?,
        )?;
        c.set(
            me.clone(),
            "X2",
            c.bin("+", c.get(me.clone(), "X1")?, c.get(me.clone(), "scX")?),
        )?;
        if c.truth(c.call(c.get(arg_2.clone(), "@h")?, "length", vec![])?) {
            c.set(me.clone(), "ry", c.get(arg_2.clone(), "@h")?)?;
        }
        c.set(
            me.clone(),
            "scY",
            N(get_num(c, &me, "ry")? * get_num(c, &c.class("World"), "tileY")?),
        )?;
        c.set(
            me.clone(),
            "Y1",
            N(get_num(c, &me, "Y2")? - get_num(c, &me, "scY")?),
        )?;
        if c.truth(c.call(c.get(arg_2.clone(), "@vis")?, "length", vec![])?) {
            c.set(
                me.clone(),
                "vis",
                c.call(
                    c.class("Res"),
                    "getVis",
                    vec![
                        c.bin("+", s("vis"), c.get(arg_2.clone(), "@vis")?),
                        c.get(me.clone(), "visArea")?,
                    ],
                )?,
            )?;
        }
        if get_bool(c, &c.get(c.class("World"), "w")?, "showArea")? {
            c.set(me.clone(), "vis", c.create("visArea", vec![])?)?;
        }
        if c.truth(c.call(c.get(arg_2.clone(), "@tip")?, "length", vec![])?) {
            c.set(me.clone(), "tip", c.get(arg_2.clone(), "@tip")?)?;
        }
        if c.truth(c.call(c.get(arg_2.clone(), "@mess")?, "length", vec![])?) {
            c.set(me.clone(), "mess", c.get(arg_2.clone(), "@mess")?)?;
        }
        if c.truth(c.call(c.get(arg_2.clone(), "@down")?, "length", vec![])?) {
            c.set(me.clone(), "messDown", B(true))?;
        }
        if c.truth(c.call(c.get(arg_2.clone(), "@off")?, "length", vec![])?) {
            c.set(me.clone(), "enabled", B(get_num(c, &arg_2, "@off")? <= 0.0))?;
        }
        if c.truth(c.call(c.get(arg_2.clone(), "@allact")?, "length", vec![])?) {
            c.set(me.clone(), "allact", c.get(arg_2.clone(), "@allact")?)?;
        }
        if c.truth(c.call(c.get(arg_2.clone(), "@allid")?, "length", vec![])?) {
            c.set(me.clone(), "allid", c.get(arg_2.clone(), "@allid")?)?;
        }
        if c.truth(c.call(c.get(arg_2.clone(), "@trig")?, "length", vec![])?) {
            c.set(me.clone(), "trig", B(true))?;
        }
        if c.truth(c.call(c.get(arg_2.clone(), "scr")?, "length", vec![])?) {
            for item in c.items(c.get(arg_2.clone(), "scr")?, true)? {
                value_5 = c.coerce(item, "*");
                value_6 = c.create(
                    "Script",
                    vec![
                        value_5.clone(),
                        c.get(c.get(me.clone(), "loc")?, "land")?,
                        me.clone(),
                    ],
                )?;
                if (is_nullish(&c.get(value_6.clone(), "eve")?)
                    || c.equal(c.get(value_6.clone(), "eve")?, s("over")))
                {
                    c.set(me.clone(), "scrOver", value_6.clone())?;
                }
                if c.equal(c.get(value_6.clone(), "eve")?, s("out")) {
                    c.set(me.clone(), "scrOut", value_6.clone())?;
                }
            }
        }
        if c.truth(c.call(c.get(arg_2.clone(), "@scr")?, "length", vec![])?) {
            c.set(
                me.clone(),
                "scrOver",
                c.call(
                    c.get(c.get(c.class("World"), "w")?, "game")?,
                    "getScript",
                    vec![c.get(arg_2.clone(), "@scr")?, me.clone()],
                )?,
            )?;
        }
        if c.truth(c.call(c.get(arg_2.clone(), "@scrout")?, "length", vec![])?) {
            c.set(
                me.clone(),
                "scrOut",
                c.call(
                    c.get(c.get(c.class("World"), "w")?, "game")?,
                    "getScript",
                    vec![c.get(arg_2.clone(), "@scrout")?, me.clone()],
                )?,
            )?;
        }
        if ((c.truth(c.call(c.get(arg_2.clone(), "@tilehp")?, "length", vec![])?)
            || c.truth(c.call(c.get(arg_2.clone(), "@tileop")?, "length", vec![])?))
            || c.truth(c.call(c.get(arg_2.clone(), "@tilethre")?, "length", vec![])?))
        {
            value_7 = c.get(me.clone(), "bx")?;
            while c.truth(c.bin(
                "<",
                value_7.clone(),
                c.bin("+", c.get(me.clone(), "bx")?, c.get(me.clone(), "rx")?),
            )) {
                c.tick()?;
                value_8 = c.bin(
                    "+",
                    N(get_num(c, &me, "by")? - get_num(c, &me, "ry")?),
                    N(1.0),
                );
                while c.truth(c.bin("<=", value_8.clone(), c.get(me.clone(), "by")?)) {
                    c.tick()?;
                    value_9 = c.call(
                        c.get(me.clone(), "loc")?,
                        "getTile",
                        vec![value_7.clone(), value_8.clone()],
                    )?;
                    if c.truth(c.call(c.get(arg_2.clone(), "@tilehp")?, "length", vec![])?) {
                        c.set(value_9.clone(), "hp", c.get(arg_2.clone(), "@tilehp")?)?;
                        c.set(value_9.clone(), "indestruct", B(false))?;
                        if (get_num(c, &value_9, "hp")? <= 1.0) {
                            c.set(value_9.clone(), "fake", B(true))?;
                        }
                        if c.truth(c.bin(
                            ">",
                            c.get(value_9.clone(), "thre")?,
                            c.get(value_9.clone(), "hp")?,
                        )) {
                            c.set(value_9.clone(), "thre", c.get(value_9.clone(), "hp")?)?;
                        }
                    }
                    if c.truth(c.call(c.get(arg_2.clone(), "@tilethre")?, "length", vec![])?) {
                        c.set(value_9.clone(), "indestruct", B(false))?;
                        c.set(value_9.clone(), "thre", c.get(arg_2.clone(), "@tilethre")?)?;
                    }
                    if c.truth(c.call(c.get(arg_2.clone(), "@tileop")?, "length", vec![])?) {
                        if c.equal(c.get(value_9.clone(), "phis")?, N(0.0)) {
                            c.set(value_9.clone(), "opac", c.get(arg_2.clone(), "@tileop")?)?;
                        }
                    }
                    value_8 = c.bin("+", value_8.clone(), N(1.0));
                }
                value_7 = c.bin("+", value_7.clone(), N(1.0));
            }
        }
        if c.truth(c.call(c.get(arg_2.clone(), "@grav")?, "length", vec![])?) {
            c.set(me.clone(), "lift", c.get(arg_2.clone(), "@grav")?)?;
        }
        if c.truth(c.call(c.get(arg_2.clone(), "@norad")?, "length", vec![])?) {
            c.set(me.clone(), "noRad", B(true))?;
        }
        if c.truth(c.call(c.get(arg_2.clone(), "@emit")?, "length", vec![])?) {
            c.set(
                me.clone(),
                "emit",
                c.get(
                    c.get(c.class("Emitter"), "arr")?,
                    &c.text(c.get(arg_2.clone(), "@emit")?),
                )?,
            )?;
        }
        if c.truth(c.call(c.get(arg_2.clone(), "@dens")?, "length", vec![])?) {
            c.set(me.clone(), "dens", c.get(arg_2.clone(), "@dens")?)?;
        }
        c.set(
            me.clone(),
            "frec",
            N(
                (((get_num(c, &me, "dens")? * get_num(c, &me, "rx")?) * get_num(c, &me, "ry")?)
                    / 100.0),
            ),
        )?;
        if c.truth(c.call(c.get(arg_2.clone(), "@port")?, "length", vec![])?) {
            value_10 = c.coerce(c.get(arg_2.clone(), "@port")?, "String");
            value_11 = c.call(value_10.clone(), "split", vec![s(":")])?;
            if (get_num(c, &value_11, "length")? >= 2.0) {
                c.set(me.clone(), "onPort", B(true))?;
                c.set(me.clone(), "portX", c.get(value_11.clone(), "0")?)?;
                c.set(me.clone(), "portY", c.get(value_11.clone(), "1")?)?;
            }
        }
    }
    if c.truth(arg_3.clone()) {
        c.set(me.clone(), "enabled", c.get(arg_3.clone(), "enabled")?)?;
    }
    if (get_bool(c, &me, "enabled")? && !c.equal(c.get(me.clone(), "lift")?, N(1.0))) {
        c.call(me.clone(), "setLift", vec![])?;
    }
    if get_bool(c, &me, "vis")? {
        if (get_num(c, &c.get(me.clone(), "vis")?, "totalFrames")? <= 1.0) {
            c.set(c.get(me.clone(), "vis")?, "cacheAsBitmap", B(true))?;
        }
        c.set(c.get(me.clone(), "vis")?, "x", c.get(me.clone(), "X")?)?;
        c.set(c.get(me.clone(), "vis")?, "y", c.get(me.clone(), "Y")?)?;
        c.set(
            c.get(me.clone(), "vis")?,
            "scaleX",
            N(get_num(c, &me, "scX")? / 100.0),
        )?;
        c.set(
            c.get(me.clone(), "vis")?,
            "scaleY",
            N(get_num(c, &me, "scY")? / 100.0),
        )?;
        c.set(
            c.get(me.clone(), "vis")?,
            "alpha",
            if get_bool(c, &me, "enabled")? {
                N(1.0)
            } else {
                N(0.1)
            },
        )?;
        c.set(c.get(me.clone(), "vis")?, "blendMode", s("screen"))?;
    }
    Ok(U)
}

// @as3 ported fe.loc.Location.Location | Rust implementation with shared game objects.
pub(super) fn location_location(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let world = c.class("World");
    let sealed = c.truth(arg(args, 2));
    let options = args.get(3).cloned().unwrap_or(Null);
    c.set(me.clone(), "land", arg(args, 0))?;
    for (axis, cell, limit) in [("X", "cellsX", "tileX"), ("Y", "cellsY", "tileY")] {
        let cells = get_num(c, &world, cell)?;
        c.set(me.clone(), &format!("space{axis}"), N(cells))?;
        c.set(
            me.clone(),
            &format!("lim{axis}"),
            N(cells * get_num(c, &world, limit)?),
        )?;
    }
    c.set(
        me.clone(),
        "otstoy",
        c.create("Tile", vec![N(-1.), N(-1.)])?,
    )?;
    for field in [
        "units",
        "ups",
        "objs",
        "acts",
        "areas",
        "saves",
        "enspawn",
        "backobjs",
        "space",
        "signposts",
        "recalcTiles",
        "spawnPoints",
        "grenades",
        "bonuses",
    ] {
        c.set(me.clone(), field, c.array(vec![]))?;
    }
    c.set(me.clone(), "maxdy", c.get(world, "maxdy")?)?;
    if sealed {
        c.set(me.clone(), "ramka", N(1.0))?;
    }
    if c.truth(options.clone()) {
        if get_bool(c, &options, "prob")? {
            c.set(me.clone(), "ramka", N(0.0))?;
        }
        if get_bool(c, &options, "mirror")? {
            c.set(me.clone(), "mirror", B(true))?;
        }
        if !is_nullish(&c.get(options.clone(), "water")?) {
            c.set(me.clone(), "waterLevel", c.get(options.clone(), "water")?)?;
        }
        if !is_nullish(&c.get(options.clone(), "ramka")?) {
            c.set(me.clone(), "ramka", c.get(options.clone(), "ramka")?)?;
        }
        if c.equal(c.get(me.clone(), "ramka")?, N(5.0)) {
            c.set(me.clone(), "backform", N(1.0))?;
        }
        if c.equal(c.get(me.clone(), "ramka")?, N(6.0)) {
            c.set(me.clone(), "backform", N(2.0))?;
        }
        if get_bool(c, &options, "backform")? {
            c.set(me.clone(), "backform", c.get(options.clone(), "backform")?)?;
        }
        if get_bool(c, &options, "transpFon")? {
            c.set(
                me.clone(),
                "transpFon",
                c.get(options.clone(), "transpFon")?,
            )?;
        }
        if get_bool(c, &options, "home")? {
            c.set(me.clone(), "homeStable", B(true))?;
        }
        if get_bool(c, &options, "atk")? {
            c.set(me.clone(), "homeAtk", B(true))?;
        }
    }

    let count = get_num(c, &c.get(me.clone(), "kolEn")?, "length")? as usize;
    let slots = c.get(me.clone(), "ups")?;
    for i in 0..count {
        c.tick()?;
        c.set(slots.clone(), &i.to_string(), c.array(vec![]))?;
    }
    c.set(me.clone(), "noHolesPlace", B(sealed))?;
    c.call(me, "buildLoc", vec![arg(args, 1)])?;
    Ok(U)
}

// @as3 ported fe.loc.Location.rebuild | Rust implementation with shared game objects.
pub(super) fn location_rebuild(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call(me.clone(), "recalcWater", vec![])?;
    c.set(me.clone(), "isRebuild", B(false))?;
    Ok(U)
}

// @as3 ported fe.loc.Trap.getXmlParam | Rust implementation with shared game objects.
pub(super) fn trap_get_xml_param(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut local_node = Null;
    local_node = c.get(
        c.select(
            c.get(c.get(c.class("AllData"), "d")?, "obj")?,
            |candidate| {
                Ok(c.truth(B(
                    c.equal(c.get(candidate.clone(), "@id")?, c.get(me.clone(), "id")?)
                )))
            },
        )?,
        "0",
    )?;
    c.set(
        me.clone(),
        "nazv",
        c.call(
            c.class("Res"),
            "txt",
            vec![s("u"), c.get(me.clone(), "id")?],
        )?,
    )?;
    if (get_num(c, &local_node, "@sX")? > 0.0) {
        c.set(me.clone(), "scX", c.get(local_node.clone(), "@sX")?)?;
    } else {
        c.set(
            me.clone(),
            "scX",
            N(get_num(c, &local_node, "@size")? * get_num(c, &c.class("World"), "tileX")?),
        )?;
    }
    if (get_num(c, &local_node, "@sY")? > 0.0) {
        c.set(me.clone(), "scY", c.get(local_node.clone(), "@sY")?)?;
    } else {
        c.set(
            me.clone(),
            "scY",
            N(get_num(c, &local_node, "@wid")? * get_num(c, &c.class("World"), "tileY")?),
        )?;
    }
    c.set(me.clone(), "dam", c.get(local_node.clone(), "@damage")?)?;
    if c.truth(c.call(c.get(local_node.clone(), "@tipdam")?, "length", vec![])?) {
        c.set(
            me.clone(),
            "tipDamage",
            c.get(local_node.clone(), "@tipdam")?,
        )?;
    }
    if c.truth(c.call(c.get(local_node.clone(), "@anim")?, "length", vec![])?) {
        c.set(me.clone(), "anim", B(true))?;
    }
    if c.truth(c.call(c.get(local_node.clone(), "@floor")?, "length", vec![])?) {
        c.set(me.clone(), "floor", B(true))?;
    }
    if c.truth(c.call(c.get(local_node.clone(), "@att")?, "length", vec![])?) {
        c.set(me.clone(), "spDam", c.get(local_node.clone(), "@att")?)?;
    }
    if c.truth(c.call(c.get(local_node.clone(), "@bind")?, "length", vec![])?) {
        c.set(me.clone(), "spBind", c.get(local_node.clone(), "@bind")?)?;
    }
    Ok(U)
}
