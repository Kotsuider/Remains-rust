use super::*;

// @as3 ported fe.loc.Box.setDoor | Rust implementation with shared game objects.
pub(super) fn box_set_door(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = B(c.truth(arg(args, 0)));
    let mut value_2 = U;
    for item in c.items(c.get(me.clone(), "tiles")?, false)? {
        value_2 = c.coerce(item, "*");
        c.set(
            c.cast(
                c.get(c.get(me.clone(), "tiles")?, &c.text(value_2.clone()))?,
                "Tile",
                false,
            ),
            "phis",
            if c.truth(arg_1.clone()) {
                N(0.0)
            } else {
                c.get(me.clone(), "phis")?
            },
        )?;
        c.set(
            c.cast(
                c.get(c.get(me.clone(), "tiles")?, &c.text(value_2.clone()))?,
                "Tile",
                false,
            ),
            "opac",
            if c.truth(arg_1.clone()) {
                N(0.0)
            } else {
                c.get(me.clone(), "door_opac")?
            },
        )?;
    }
    c.call(
        me.clone(),
        "setVisState",
        vec![if c.truth(arg_1.clone()) {
            s("open")
        } else {
            s("close")
        }],
    )?;
    if c.truth(arg_1.clone()) {
        c.set(c.get(me.clone(), "loc")?, "isRelight", B(true))?;
        c.set(c.get(me.clone(), "loc")?, "isRebuild", B(true))?;
    }
    Ok(U)
}

// @as3 ported fe.loc.CheckPoint.remVisual | Rust implementation with shared game objects.
pub(super) fn check_point_rem_visual(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call_super(me.clone(), "CheckPoint", "remVisual", vec![])?;
    Ok(U)
}

// @as3 ported fe.loc.Game.getScript | Rust implementation with shared game objects.
pub(super) fn game_get_script(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "String");
    let arg_2 = args.get(1).cloned().unwrap_or(Null);
    let mut local_xml1 = U;
    let local_scr = c.coerce(arg_1.clone(), "String");
    let local_own = arg_2.clone();
    local_xml1 = c.select(
        c.get(c.get(c.class("GameData"), "d")?, "scr")?,
        |candidate| {
            Ok(c.truth(B(
                c.equal(c.get(candidate.clone(), "@id")?, local_scr.clone())
            )))
        },
    )?;
    if c.truth(c.call(local_xml1.clone(), "length", vec![])?) {
        local_xml1 = c.get(local_xml1.clone(), &c.text(N(0.0)))?;
        return c.create(
            "Script",
            vec![
                local_xml1.clone(),
                if is_nullish(&local_own) {
                    c.get(c.get(c.class("World"), "w")?, "land")?
                } else {
                    c.get(c.get(local_own.clone(), "loc")?, "land")?
                },
                local_own.clone(),
            ],
        );
    }
    Ok(Null)
}

// @as3 ported fe.loc.Land.artStep | Rust implementation with shared game objects.
pub(super) fn land_art_step(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    {
        let receiver = me.clone();
        let field = "art_t";
        let old = c.get(receiver.clone(), field)?;
        c.set(receiver, field, c.bin("-", old, N(1.0)))?;
    }
    if (get_num(c, &me, "art_t")? <= 0.0) {
        c.set(
            me.clone(),
            "art_t",
            N((c.num(c.bin("+", N(c.random() * 1000.0), N(20.0)))).floor()),
        )?;
        if (!is_nullish(&c.get(c.get(me.clone(), "act")?, "artFire")?)
            && !c.equal(
                c.get(
                    c.get(c.get(c.get(c.class("World"), "w")?, "game")?, "triggers")?,
                    &c.text(c.get(c.get(me.clone(), "act")?, "artFire")?),
                )?,
                N(1.0),
            ))
        {
            c.call(me.clone(), "artBabah", vec![])?;
        }
    }
    Ok(U)
}

// @as3 ported fe.loc.Location.buildLoc | Rust implementation with shared game objects.
pub(super) fn location_build_loc(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let mut local_obj = Null;
    let mut local_j = U;
    let mut local_js = c.coerce(Null, "String");
    let mut local_arri = Null;
    let mut local_jis = c.coerce(Null, "String");
    let mut local_s = c.coerce(Null, "String");
    let mut local_d = U;
    let mut local_xmll = Null;
    let mut local_size = N(f64::from(to_i32(c.num(N(0.0)))));
    let mut local_nx = N(f64::from(to_i32(c.num(N(0.0)))));
    let mut local_ny = N(f64::from(to_i32(c.num(N(0.0)))));
    let mut local_n = N(f64::from(to_i32(c.num(N(0.0)))));
    let local_nroom = arg_1.clone();
    let mut local_i = N(0.0);
    while c.truth(c.bin("<", local_i.clone(), c.get(me.clone(), "spaceX")?)) {
        c.tick()?;
        c.set(
            c.get(me.clone(), "space")?,
            &c.text(local_i.clone()),
            c.array(vec![]),
        )?;
        local_j = N(0.0);
        while c.truth(c.bin("<", local_j.clone(), c.get(me.clone(), "spaceY")?)) {
            c.tick()?;
            c.set(
                c.get(c.get(me.clone(), "space")?, &c.text(local_i.clone()))?,
                &c.text(local_j.clone()),
                c.create("Tile", vec![local_i.clone(), local_j.clone()])?,
            )?;
            local_j = c.bin("+", local_j.clone(), N(1.0));
        }
        local_i = c.bin("+", local_i.clone(), N(1.0));
    }
    let act = c.get(c.get(me.clone(), "land")?, "act")?;
    for field in [
        "backwall",
        "sndMusic",
        "postMusic",
        "rad",
        "wrad",
        "wdam",
        "wtipdam",
        "tipWater",
        "color",
        "visMult",
        "opacWater",
        "darkness",
    ] {
        c.set(me.clone(), field, c.get(act.clone(), field)?)?;
    }
    if c.truth(c.call(c.get(local_nroom.clone(), "options")?, "length", vec![])?) {
        if c.truth(c.call(
            c.get(c.get(local_nroom.clone(), "options")?, "@backwall")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "backwall",
                c.get(c.get(local_nroom.clone(), "options")?, "@backwall")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(local_nroom.clone(), "options")?, "@backform")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "backform",
                c.get(c.get(local_nroom.clone(), "options")?, "@backform")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(local_nroom.clone(), "options")?, "@transpfon")?,
            "length",
            vec![],
        )?) {
            c.set(me.clone(), "transpFon", B(true))?;
        }
        if c.truth(c.call(
            c.get(c.get(local_nroom.clone(), "options")?, "@music")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "sndMusic",
                c.get(c.get(local_nroom.clone(), "options")?, "@music")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(local_nroom.clone(), "options")?, "@rad")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "rad",
                c.get(c.get(local_nroom.clone(), "options")?, "@rad")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(local_nroom.clone(), "options")?, "@wrad")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "wrad",
                c.get(c.get(local_nroom.clone(), "options")?, "@wrad")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(local_nroom.clone(), "options")?, "@wtip")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "tipWater",
                c.get(c.get(local_nroom.clone(), "options")?, "@wtip")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(local_nroom.clone(), "options")?, "@wopac")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "opacWater",
                c.get(c.get(local_nroom.clone(), "options")?, "@wopac")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(local_nroom.clone(), "options")?, "@wdam")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "wdam",
                c.get(c.get(local_nroom.clone(), "options")?, "@wdam")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(local_nroom.clone(), "options")?, "@wtipdam")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "wtipdam",
                c.get(c.get(local_nroom.clone(), "options")?, "@wtipdam")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(local_nroom.clone(), "options")?, "@bezdna")?,
            "length",
            vec![],
        )?) {
            c.set(me.clone(), "bezdna", B(true))?;
        }
        if c.truth(c.call(
            c.get(c.get(local_nroom.clone(), "options")?, "@wlevel")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "waterLevel",
                c.get(c.get(local_nroom.clone(), "options")?, "@wlevel")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(local_nroom.clone(), "options")?, "@base")?,
            "length",
            vec![],
        )?) {
            c.set(me.clone(), "base", B(true))?;
        }
        if c.truth(c.call(
            c.get(c.get(local_nroom.clone(), "options")?, "@noblack")?,
            "length",
            vec![],
        )?) {
            c.set(me.clone(), "black", B(false))?;
        }
        if c.truth(c.call(
            c.get(c.get(local_nroom.clone(), "options")?, "@train")?,
            "length",
            vec![],
        )?) {
            c.set(me.clone(), "train", B(true))?;
        }
        if c.truth(c.call(
            c.get(c.get(local_nroom.clone(), "options")?, "@color")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "color",
                c.get(c.get(local_nroom.clone(), "options")?, "@color")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(local_nroom.clone(), "options")?, "@colorfon")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "colorfon",
                c.get(c.get(local_nroom.clone(), "options")?, "@colorfon")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(local_nroom.clone(), "options")?, "@vis")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "visMult",
                c.get(c.get(local_nroom.clone(), "options")?, "@vis")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(local_nroom.clone(), "options")?, "@nomap")?,
            "length",
            vec![],
        )?) {
            c.set(me.clone(), "noMap", B(true))?;
        }
        if c.truth(c.call(
            c.get(c.get(local_nroom.clone(), "options")?, "@entip")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "tipEnemy",
                c.get(c.get(local_nroom.clone(), "options")?, "@entip")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(local_nroom.clone(), "options")?, "@lon")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "lightOn",
                c.get(c.get(local_nroom.clone(), "options")?, "@lon")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(local_nroom.clone(), "options")?, "@dark")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "darkness",
                c.get(c.get(local_nroom.clone(), "options")?, "@dark")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(local_nroom.clone(), "options")?, "@retdark")?,
            "length",
            vec![],
        )?) {
            c.set(me.clone(), "retDark", B(true))?;
        }
        if c.truth(c.call(
            c.get(c.get(local_nroom.clone(), "options")?, "@levitoff")?,
            "length",
            vec![],
        )?) {
            c.set(me.clone(), "levitOn", B(false))?;
        }
        if c.truth(c.call(
            c.get(c.get(local_nroom.clone(), "options")?, "@portoff")?,
            "length",
            vec![],
        )?) {
            c.set(me.clone(), "portOn", B(false))?;
        }
        if c.truth(c.call(
            c.get(c.get(local_nroom.clone(), "options")?, "@desoff")?,
            "length",
            vec![],
        )?) {
            c.set(me.clone(), "destroyOn", B(false))?;
        }
        if c.truth(c.call(
            c.get(c.get(local_nroom.clone(), "options")?, "@petoff")?,
            "length",
            vec![],
        )?) {
            c.set(me.clone(), "petOn", B(false))?;
        }
        if c.truth(c.call(
            c.get(c.get(local_nroom.clone(), "options")?, "@spawn")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "tipSpawn",
                c.get(c.get(local_nroom.clone(), "options")?, "@spawn")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(local_nroom.clone(), "options")?, "@kolspawn")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "kolEnSpawn",
                c.get(c.get(local_nroom.clone(), "options")?, "@kolspawn")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(local_nroom.clone(), "options")?, "@tilespawn")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "tileSpawn",
                c.get(c.get(local_nroom.clone(), "options")?, "@tilespawn")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(local_nroom.clone(), "options")?, "@items")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "itemsTip",
                c.get(c.get(local_nroom.clone(), "options")?, "@items")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(local_nroom.clone(), "options")?, "@maxdy")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "maxdy",
                c.get(c.get(local_nroom.clone(), "options")?, "@maxdy")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(local_nroom.clone(), "options")?, "@sky")?,
            "length",
            vec![],
        )?) {
            c.set(me.clone(), "sky", B(true))?;
        }
        if c.truth(c.call(
            c.get(c.get(local_nroom.clone(), "options")?, "@zoom")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "zoom",
                c.get(c.get(local_nroom.clone(), "options")?, "@zoom")?,
            )?;
        }
        if c.truth(c.call(
            c.get(c.get(local_nroom.clone(), "options")?, "@trus")?,
            "length",
            vec![],
        )?) {
            c.set(
                me.clone(),
                "trus",
                c.get(c.get(local_nroom.clone(), "options")?, "@trus")?,
            )?;
        }
        if !(get_bool(c, &me, "black")?) {
            local_i = N(0.0);
            while c.truth(c.bin("<", local_i.clone(), c.get(me.clone(), "spaceX")?)) {
                c.tick()?;
                local_j = N(0.0);
                while c.truth(c.bin("<", local_j.clone(), c.get(me.clone(), "spaceY")?)) {
                    c.tick()?;
                    c.set(
                        c.cast(
                            c.get(
                                c.get(c.get(me.clone(), "space")?, &c.text(local_i.clone()))?,
                                &c.text(local_j.clone()),
                            )?,
                            "Tile",
                            false,
                        ),
                        "visi",
                        N(1.0),
                    )?;
                    local_j = c.bin("+", local_j.clone(), N(1.0));
                }
                local_i = c.bin("+", local_i.clone(), N(1.0));
            }
        }
    }
    if get_bool(c, &me, "homeStable")? {
        c.set(me.clone(), "color", s("yellow"))?;
        c.set(me.clone(), "lightOn", N(1.0))?;
        c.set(me.clone(), "base", B(true))?;
    }
    if get_bool(c, &me, "homeAtk")? {
        c.set(me.clone(), "color", s("fire"))?;
        c.set(me.clone(), "lightOn", N(1.0))?;
    }
    local_j = N(0.0);
    while c.truth(c.bin("<", local_j.clone(), c.get(me.clone(), "spaceY")?)) {
        c.tick()?;
        local_js = s("");
        local_js = c.coerce(
            c.get(c.get(local_nroom.clone(), "a")?, &c.text(local_j.clone()))?,
            "String",
        );
        local_arri = c.call(local_js.clone(), "split", vec![s(".")])?;
        local_i = N(0.0);
        while c.truth(c.bin("<", local_i.clone(), c.get(me.clone(), "spaceX")?)) {
            c.tick()?;
            if get_bool(c, &me, "mirror")? {
                local_jis = c.coerce(
                    c.get(
                        local_arri.clone(),
                        &c.text(N(
                            (get_num(c, &me, "spaceX")? - c.num(local_i.clone())) - 1.0
                        )),
                    )?,
                    "String",
                );
            } else {
                local_jis = c.coerce(
                    c.get(local_arri.clone(), &c.text(local_i.clone()))?,
                    "String",
                );
            }
            if is_nullish(&local_jis) {
                local_jis = s("");
            }
            c.call(
                c.get(
                    c.get(c.get(me.clone(), "space")?, &c.text(local_i.clone()))?,
                    &c.text(local_j.clone()),
                )?,
                "dec",
                vec![local_jis.clone(), c.get(me.clone(), "mirror")?],
            )?;
            if !c.equal(
                c.get(
                    c.get(
                        c.get(c.get(me.clone(), "space")?, &c.text(local_i.clone()))?,
                        &c.text(local_j.clone()),
                    )?,
                    "stair",
                )?,
                N(0.0),
            ) {
                if ((((c.num(local_j.clone()) > 0.0)
                    && c.equal(
                        c.get(
                            c.get(
                                c.get(c.get(me.clone(), "space")?, &c.text(local_i.clone()))?,
                                &c.text(local_j.clone()),
                            )?,
                            "phis",
                        )?,
                        N(0.0),
                    ))
                    && !(get_bool(
                        c,
                        &c.get(
                            c.get(c.get(me.clone(), "space")?, &c.text(local_i.clone()))?,
                            &c.text(local_j.clone()),
                        )?,
                        "shelf",
                    )?))
                    && !c.equal(
                        c.get(
                            c.get(
                                c.get(c.get(me.clone(), "space")?, &c.text(local_i.clone()))?,
                                &c.text(local_j.clone()),
                            )?,
                            "stair",
                        )?,
                        c.get(
                            c.get(
                                c.get(c.get(me.clone(), "space")?, &c.text(local_i.clone()))?,
                                &c.text(N(c.num(local_j.clone()) - 1.0)),
                            )?,
                            "stair",
                        )?,
                    ))
                {
                    c.set(
                        c.get(
                            c.get(c.get(me.clone(), "space")?, &c.text(local_i.clone()))?,
                            &c.text(local_j.clone()),
                        )?,
                        "shelf",
                        B(true),
                    )?;
                    {
                        let receiver = c.get(
                            c.get(c.get(me.clone(), "space")?, &c.text(local_i.clone()))?,
                            &c.text(local_j.clone()),
                        )?;
                        let field = "vid";
                        let old = c.get(receiver.clone(), field)?;
                        c.set(receiver, field, c.bin("+", old, N(1.0)))?;
                    }
                }
            }
            if c.truth(c.bin(">=", local_j.clone(), c.get(me.clone(), "waterLevel")?)) {
                c.set(
                    c.get(
                        c.get(c.get(me.clone(), "space")?, &c.text(local_i.clone()))?,
                        &c.text(local_j.clone()),
                    )?,
                    "water",
                    N(1.0),
                )?;
            }
            if (((c.equal(local_i.clone(), N(0.0))
                || c.equal(local_i.clone(), N(get_num(c, &me, "spaceX")? - 1.0)))
                || c.equal(local_j.clone(), N(0.0)))
                || c.equal(local_j.clone(), N(get_num(c, &me, "spaceY")? - 1.0)))
            {
                if ((((((c.equal(c.get(me.clone(), "ramka")?, N(1.0))
                    || ((c.equal(c.get(me.clone(), "ramka")?, N(2.0))
                        || c.equal(c.get(me.clone(), "ramka")?, N(4.0)))
                        && (c.equal(local_i.clone(), N(0.0))
                            || c.equal(local_i.clone(), N(get_num(c, &me, "spaceX")? - 1.0)))))
                    || ((c.equal(c.get(me.clone(), "ramka")?, N(3.0))
                        || c.equal(c.get(me.clone(), "ramka")?, N(4.0)))
                        && c.equal(local_j.clone(), N(get_num(c, &me, "spaceY")? - 1.0))))
                    || (c.equal(c.get(me.clone(), "ramka")?, N(5.0))
                        && ((c.num(local_i.clone()) <= 10.0)
                            || (c.num(local_i.clone()) >= 37.0))))
                    || (c.equal(c.get(me.clone(), "ramka")?, N(6.0))
                        && (c.num(local_j.clone()) >= 16.0)))
                    || ((c.equal(c.get(me.clone(), "ramka")?, N(7.0))
                        && ((c.num(local_i.clone()) <= 10.0)
                            || (c.num(local_i.clone()) >= 37.0)))
                        && (c.num(local_j.clone()) >= 16.0)))
                    || (c.equal(c.get(me.clone(), "ramka")?, N(8.0))
                        && c.equal(local_i.clone(), N(get_num(c, &me, "spaceX")? - 1.0))))
                {
                    c.set(
                        c.get(
                            c.get(c.get(me.clone(), "space")?, &c.text(local_i.clone()))?,
                            &c.text(local_j.clone()),
                        )?,
                        "phis",
                        N(1.0),
                    )?;
                } else {
                    if (get_num(
                        c,
                        &c.get(
                            c.get(c.get(me.clone(), "space")?, &c.text(local_i.clone()))?,
                            &c.text(local_j.clone()),
                        )?,
                        "phis",
                    )? >= 1.0)
                    {
                        c.set(
                            c.get(
                                c.get(c.get(me.clone(), "space")?, &c.text(local_i.clone()))?,
                                &c.text(local_j.clone()),
                            )?,
                            "indestruct",
                            B(true),
                        )?;
                    }
                }
            }
            local_i = c.bin("+", local_i.clone(), N(1.0));
        }
        local_j = c.bin("+", local_j.clone(), N(1.0));
    }
    if (c.num(c.call(c.get(local_nroom.clone(), "doors")?, "length", vec![])?) > 0.0) {
        local_s = c.coerce(
            c.get(c.get(local_nroom.clone(), "doors")?, &c.text(N(0.0)))?,
            "String",
        );
        c.set(
            me.clone(),
            "doors",
            c.call(local_s.clone(), "split", vec![s(".")])?,
        )?;
        if get_bool(c, &me, "mirror")? {
            local_d = c.get(c.get(me.clone(), "doors")?, &c.text(N(6.0)))?;
            c.set(
                c.get(me.clone(), "doors")?,
                &c.text(N(6.0)),
                c.get(c.get(me.clone(), "doors")?, &c.text(N(10.0)))?,
            )?;
            c.set(
                c.get(me.clone(), "doors")?,
                &c.text(N(10.0)),
                local_d.clone(),
            )?;
            local_d = c.get(c.get(me.clone(), "doors")?, &c.text(N(7.0)))?;
            c.set(
                c.get(me.clone(), "doors")?,
                &c.text(N(7.0)),
                c.get(c.get(me.clone(), "doors")?, &c.text(N(9.0)))?,
            )?;
            c.set(
                c.get(me.clone(), "doors")?,
                &c.text(N(9.0)),
                local_d.clone(),
            )?;
            local_d = c.get(c.get(me.clone(), "doors")?, &c.text(N(17.0)))?;
            c.set(
                c.get(me.clone(), "doors")?,
                &c.text(N(17.0)),
                c.get(c.get(me.clone(), "doors")?, &c.text(N(21.0)))?,
            )?;
            c.set(
                c.get(me.clone(), "doors")?,
                &c.text(N(21.0)),
                local_d.clone(),
            )?;
            local_d = c.get(c.get(me.clone(), "doors")?, &c.text(N(18.0)))?;
            c.set(
                c.get(me.clone(), "doors")?,
                &c.text(N(18.0)),
                c.get(c.get(me.clone(), "doors")?, &c.text(N(20.0)))?,
            )?;
            c.set(
                c.get(me.clone(), "doors")?,
                &c.text(N(20.0)),
                local_d.clone(),
            )?;
            local_i = N(0.0);
            while (c.num(local_i.clone()) <= 5.0) {
                c.tick()?;
                local_d = c.get(c.get(me.clone(), "doors")?, &c.text(local_i.clone()))?;
                c.set(
                    c.get(me.clone(), "doors")?,
                    &c.text(local_i.clone()),
                    c.get(
                        c.get(me.clone(), "doors")?,
                        &c.text(c.bin("+", local_i.clone(), N(11.0))),
                    )?,
                )?;
                c.set(
                    c.get(me.clone(), "doors")?,
                    &c.text(c.bin("+", local_i.clone(), N(11.0))),
                    local_d.clone(),
                )?;
                local_i = c.bin("+", local_i.clone(), N(1.0));
            }
        }
    } else {
        c.set(me.clone(), "doors", c.array(vec![]))?;
        local_i = N(0.0);
        while (c.num(local_i.clone()) < 22.0) {
            c.tick()?;
            c.set(
                c.get(me.clone(), "doors")?,
                &c.text(local_i.clone()),
                N(2.0),
            )?;
            local_i = c.bin("+", local_i.clone(), N(1.0));
        }
    }
    {
        let receiver = me.clone();
        let field = "lDist1";
        let old = c.get(receiver.clone(), field)?;
        c.set(
            receiver,
            field,
            c.bin("*", old, c.get(me.clone(), "visMult")?),
        )?;
    }
    {
        let receiver = me.clone();
        let field = "lDist2";
        let old = c.get(receiver.clone(), field)?;
        c.set(
            receiver,
            field,
            c.bin("*", old, c.get(me.clone(), "visMult")?),
        )?;
    }
    if c.num(c.get(me.clone(), "lDist1")?).is_nan() {
        c.set(me.clone(), "lDist1", N(300.0))?;
        c.set(me.clone(), "lDist2", N(1000.0))?;
    }
    c.set(
        me.clone(),
        "cTransform",
        c.call(me.clone(), "colorFilter", vec![c.get(me.clone(), "color")?])?,
    )?;
    if get_bool(c, &me, "colorfon")? {
        c.set(
            me.clone(),
            "cTransformFon",
            c.call(
                me.clone(),
                "colorFilter",
                vec![c.get(me.clone(), "colorfon")?],
            )?,
        )?;
    }
    c.set(me.clone(), "objsT", c.array(vec![]))?;
    for item in c.items(c.get(local_nroom.clone(), "obj")?, true)? {
        local_obj = c.coerce(item, "XML");
        local_xmll = c.get(
            c.select(
                c.get(c.get(c.class("AllData"), "d")?, "obj")?,
                |candidate| {
                    Ok(c.truth(B(c.equal(
                        c.get(candidate.clone(), "@id")?,
                        c.get(local_obj.clone(), "@id")?,
                    ))))
                },
            )?,
            &c.text(N(0.0)),
        )?;
        local_size = N(f64::from(to_i32(c.num(N(f64::from(to_i32(get_num(
            c,
            &local_xmll,
            "@size",
        )?)))))));
        if (c.num(local_size.clone()) <= 0.0) {
            local_size = N(f64::from(to_i32(c.num(N(1.0)))));
        }
        local_nx = N(f64::from(to_i32(
            c.num(N(f64::from(to_i32(get_num(c, &local_obj, "@x")?)))),
        )));
        local_ny = N(f64::from(to_i32(
            c.num(N(f64::from(to_i32(get_num(c, &local_obj, "@y")?)))),
        )));
        if get_bool(c, &me, "mirror")? {
            local_nx =
                N(f64::from(to_i32(c.num(N((get_num(c, &me, "spaceX")?
                    - c.num(local_nx.clone()))
                    - c.num(local_size.clone()))))));
        }
        if c.equal(c.get(local_xmll.clone(), "@tip")?, s("spawnpoint")) {
            c.call(
                c.get(me.clone(), "spawnPoints")?,
                "push",
                vec![c.object(&[("x", local_nx.clone()), ("y", local_ny.clone())])],
            )?;
        } else {
            if c.equal(c.get(local_xmll.clone(), "@tip")?, s("enspawn")) {
                c.call(
                    me.clone(),
                    "addEnSpawn",
                    vec![local_nx.clone(), local_ny.clone(), local_xmll.clone()],
                )?;
            } else {
                if c.equal(c.get(local_xmll.clone(), "@tip")?, s("up")) {
                    local_n = N(f64::from(to_i32(c.num(N(f64::from(to_i32(get_num(
                        c,
                        &local_xmll,
                        "@tipn",
                    )?)))))));
                    c.call(
                        c.get(c.get(me.clone(), "ups")?, &c.text(local_n.clone()))?,
                        "push",
                        vec![c.object(&[
                            ("x", local_nx.clone()),
                            ("y", local_ny.clone()),
                            ("xml", local_obj.clone()),
                        ])],
                    )?;
                } else {
                    c.call(
                        c.get(me.clone(), "objsT")?,
                        "push",
                        vec![c.object(&[
                            ("id", c.get(local_obj.clone(), "@id")?),
                            ("tip", c.get(local_xmll.clone(), "@tip")?),
                            ("rem", c.get(local_xmll.clone(), "@rem")?),
                            ("x", local_nx.clone()),
                            ("y", local_ny.clone()),
                            ("xml", local_obj.clone()),
                        ])],
                    )?;
                }
            }
        }
    }
    for item in c.items(c.get(local_nroom.clone(), "back")?, true)? {
        local_obj = c.coerce(item, "XML");
        c.call(
            c.get(me.clone(), "backobjs")?,
            "push",
            vec![c.create(
                "BackObj",
                vec![
                    me.clone(),
                    c.get(local_obj.clone(), "@id")?,
                    N(get_num(c, &local_obj, "@x")? * get_num(c, &c.class("Tile"), "tileX")?),
                    N(get_num(c, &local_obj, "@y")? * get_num(c, &c.class("Tile"), "tileY")?),
                    local_obj.clone(),
                ],
            )?],
        )?;
    }
    if (get_num(c, &me, "zoom")? > 1.0) {
        {
            let receiver = me.clone();
            let field = "limX";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("*", old, c.get(me.clone(), "zoom")?))?;
        }
        {
            let receiver = me.clone();
            let field = "limY";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("*", old, c.get(me.clone(), "zoom")?))?;
        }
    }
    Ok(U)
}

// @as3 ported fe.loc.Location.recalcWater | Rust implementation with shared game objects.
pub(super) fn location_recalc_water(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    // Work on a snapshot. Drained neighbours become candidates for the next tick.
    let pending = c.get(me.clone(), "recalcTiles")?;
    let next = c.array(vec![]);
    c.set(me.clone(), "recalcTiles", next.clone())?;
    c.set(me.clone(), "isRecalc", B(false))?;
    let draw = |tile: &V| -> Result<()> {
        if get_bool(c, &me, "active")? {
            c.call(
                c.get(me.clone(), "grafon")?,
                "drawWater",
                vec![tile.clone()],
            )?;
        }
        Ok(())
    };
    for key in c.items(pending.clone(), false)? {
        let tile = c.get(pending.clone(), &c.text(key))?;
        let y = get_num(c, &tile, "Y")?;
        if y >= get_num(c, &me, "waterLevel")? || get_num(c, &tile, "phis")? == 1. {
            continue;
        }
        let x = get_num(c, &tile, "X")?;
        let at = |x, y| c.call(me.clone(), "getTile", vec![N(x), N(y)]);
        let left = at(x - 1., y)?;
        let right = at(x + 1., y)?;
        let above = at(x, y - 1.)?;
        let below = at(x, y + 1.)?;
        let wet = |t: &V| -> Result<bool> { Ok(get_num(c, t, "water")? == 1.) };
        let blocked = |t: &V| -> Result<bool> { Ok(get_num(c, t, "phis")? == 1. || wet(t)?) };
        if blocked(&below)?
            && blocked(&right)?
            && blocked(&left)?
            && (wet(&left)? || wet(&right)? || wet(&above)?)
        {
            c.set(tile.clone(), "water", N(1.))?;
            draw(&tile)?;
        } else {
            for neighbour in [left, right, above] {
                if get_num(c, &neighbour, "water")? > 0. && get_num(c, &tile, "phis")? != 1. {
                    c.set(neighbour.clone(), "water", N(0.))?;
                    c.call(next.clone(), "push", vec![neighbour.clone()])?;
                    draw(&neighbour)?;
                    c.set(me.clone(), "isRecalc", B(true))?;
                }
            }
        }
        c.set(tile, "recalc", B(false))?;
    }
    let mut object = c.get(me, "firstObj")?;
    while c.truth(object.clone()) {
        c.tick()?;
        if c.truth(c.cast(object.clone(), "Obj", true)) {
            c.call(object.clone(), "checkStay", vec![])?;
        }
        object = c.get(object, "nobj")?;
    }
    Ok(U)
}

// @as3 ported fe.loc.Location.createHealBonus | Rust implementation with shared game objects.
pub(super) fn location_create_heal_bonus(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(c.num(arg(args, 0)));
    let arg_2 = N(c.num(arg(args, 1)));
    let mut value_3 = U;
    if (get_num(
        c,
        &c.get(c.get(c.class("World"), "w")?, "pers")?,
        "bonusHeal",
    )? <= 0.0)
    {
        return Ok(U);
    }
    value_3 = c.create(
        "Bonus",
        vec![me.clone(), s("heal"), arg_1.clone(), arg_2.clone()],
    )?;
    c.set(value_3.clone(), "liv", N(300.0))?;
    c.set(
        value_3.clone(),
        "val",
        N(get_num(
            c,
            &c.get(c.get(c.class("World"), "w")?, "pers")?,
            "bonusHeal",
        )? * get_num(
            c,
            &c.get(c.get(c.class("World"), "w")?, "pers")?,
            "bonusHealMult",
        )?),
    )?;
    if get_bool(c, &me, "active")? {
        c.call(value_3.clone(), "addVisual", vec![])?;
    }
    c.call(me.clone(), "addObj", vec![value_3.clone()])?;
    Ok(U)
}

// @as3 ported fe.loc.Location.lightAll | Rust implementation with shared game objects.
pub(super) fn location_light_all(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_1 = U;
    for item in c.items(c.get(me.clone(), "objs")?, true)? {
        value_1 = c.coerce(item, "*");
        if get_bool(c, &value_1, "light")? {
            c.call(
                me.clone(),
                "lighting",
                vec![
                    N(get_num(c, &value_1, "X")? - 10.0),
                    N(get_num(c, &value_1, "Y")? - (get_num(c, &value_1, "scY")? / 2.0)),
                ],
            )?;
            c.call(
                me.clone(),
                "lighting",
                vec![
                    c.get(value_1.clone(), "X")?,
                    N(get_num(c, &value_1, "Y")? - (get_num(c, &value_1, "scY")? / 2.0)),
                ],
            )?;
            c.call(
                me.clone(),
                "lighting",
                vec![
                    c.bin("+", c.get(value_1.clone(), "X")?, N(10.0)),
                    N(get_num(c, &value_1, "Y")? - (get_num(c, &value_1, "scY")? / 2.0)),
                ],
            )?;
        }
    }
    Ok(U)
}

// @as3 ported fe.loc.Trap.remVisual | Rust implementation with shared game objects.
pub(super) fn trap_rem_visual(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call_super(me.clone(), "Trap", "remVisual", vec![])?;
    if (get_bool(c, &me, "vis2")? && get_bool(c, &c.get(me.clone(), "vis2")?, "parent")?) {
        c.call(
            c.get(c.get(me.clone(), "vis2")?, "parent")?,
            "removeChild",
            vec![c.get(me.clone(), "vis2")?],
        )?;
    }
    Ok(U)
}

// @as3 ported fe.loc.Trap.die | Rust implementation with shared game objects.
pub(super) fn trap_die(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call(c.get(me.clone(), "loc")?, "remObj", vec![me.clone()])?;
    Ok(U)
}
