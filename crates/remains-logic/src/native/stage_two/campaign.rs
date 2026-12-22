use super::*;

// @as3 ported fe.loc.CheckPoint.save | Rust implementation with shared game objects.
pub(super) fn check_point_save(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if c.equal(c.get(me.clone(), "active")?, N(0.0)) {
        return Ok(Null);
    }
    let value_1 = c.object(&[]);
    c.call(c.get(me.clone(), "inter")?, "save", vec![value_1.clone()])?;
    c.set(value_1.clone(), "act", c.get(me.clone(), "active")?)?;
    if get_bool(c, &me, "used")? {
        c.set(value_1.clone(), "used", N(1.0))?;
    }
    Ok(value_1.clone())
}

// @as3 ported fe.loc.Game.save | Rust implementation with shared game objects.
pub(super) fn game_save(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_2 = U;
    let mut value_3 = U;
    let mut value_5 = U;
    let mut value_6 = U;
    let mut value_7 = U;
    let mut value_8 = U;
    let mut value_9 = U;
    let mut value_10 = Null;
    let mut value_11 = U;
    let value_1 = c.object(&[]);
    c.set(value_1.clone(), "dif", c.get(me.clone(), "globalDif")?)?;
    c.set(value_1.clone(), "land", c.get(me.clone(), "curLandId")?)?;
    c.call(
        c.get(c.get(c.class("World"), "w")?, "land")?,
        "saveObjs",
        vec![c.get(me.clone(), "objs")?],
    )?;
    c.set(value_1.clone(), "objs", c.array(vec![]))?;
    for item in c.items(c.get(me.clone(), "objs")?, false)? {
        value_2 = c.coerce(item, "*");
        value_5 = c.get(c.get(me.clone(), "objs")?, &c.text(value_2.clone()))?;
        value_6 = c.object(&[]);
        for item in c.items(value_5.clone(), false)? {
            value_7 = c.coerce(item, "*");
            c.set(
                value_6.clone(),
                &c.text(value_7.clone()),
                c.get(value_5.clone(), &c.text(value_7.clone()))?,
            )?;
        }
        c.set(
            c.get(value_1.clone(), "objs")?,
            &c.text(value_2.clone()),
            value_6.clone(),
        )?;
    }
    c.set(value_1.clone(), "vendors", c.array(vec![]))?;
    c.set(value_1.clone(), "npcs", c.array(vec![]))?;
    c.set(value_1.clone(), "notes", c.array(vec![]))?;
    c.set(value_1.clone(), "quests", c.array(vec![]))?;
    c.set(value_1.clone(), "lands", c.array(vec![]))?;
    c.set(value_1.clone(), "triggers", c.array(vec![]))?;
    for item in c.items(c.get(me.clone(), "vendors")?, false)? {
        value_3 = c.coerce(item, "*");
        value_8 = c.call(
            c.get(c.get(me.clone(), "vendors")?, &c.text(value_3.clone()))?,
            "save",
            vec![],
        )?;
        if !is_nullish(&value_8) {
            c.set(
                c.get(value_1.clone(), "vendors")?,
                &c.text(value_3.clone()),
                value_8.clone(),
            )?;
        }
    }
    for item in c.items(c.get(me.clone(), "npcs")?, false)? {
        value_3 = c.coerce(item, "*");
        value_9 = c.call(
            c.get(c.get(me.clone(), "npcs")?, &c.text(value_3.clone()))?,
            "save",
            vec![],
        )?;
        if !is_nullish(&value_9) {
            c.set(
                c.get(value_1.clone(), "npcs")?,
                &c.text(value_3.clone()),
                value_9.clone(),
            )?;
        }
    }
    for item in c.items(c.get(me.clone(), "triggers")?, false)? {
        value_3 = c.coerce(item, "*");
        c.set(
            c.get(value_1.clone(), "triggers")?,
            &c.text(value_3.clone()),
            c.get(c.get(me.clone(), "triggers")?, &c.text(value_3.clone()))?,
        )?;
    }
    for item in c.items(c.get(me.clone(), "notes")?, false)? {
        value_3 = c.coerce(item, "*");
        c.set(
            c.get(value_1.clone(), "notes")?,
            &c.text(value_3.clone()),
            c.get(c.get(me.clone(), "notes")?, &c.text(value_3.clone()))?,
        )?;
    }
    for item in c.items(c.get(me.clone(), "quests")?, false)? {
        value_3 = c.coerce(item, "*");
        value_10 = c.call(
            c.get(c.get(me.clone(), "quests")?, &c.text(value_3.clone()))?,
            "save",
            vec![],
        )?;
        if !is_nullish(&value_10) {
            c.set(
                c.get(value_1.clone(), "quests")?,
                &c.text(value_3.clone()),
                value_10.clone(),
            )?;
        }
    }
    for item in c.items(c.get(me.clone(), "lands")?, false)? {
        value_3 = c.coerce(item, "*");
        value_11 = c.call(
            c.get(c.get(me.clone(), "lands")?, &c.text(value_3.clone()))?,
            "save",
            vec![],
        )?;
        if !is_nullish(&value_11) {
            c.set(
                c.get(value_1.clone(), "lands")?,
                &c.text(value_3.clone()),
                value_11.clone(),
            )?;
        }
    }
    let value_4 = c.create("Date", vec![])?;
    c.set(
        me.clone(),
        "t_proshlo",
        N(c.num(c.call(value_4.clone(), "getTime", vec![])?)
            - c.num(c.call(c.get(me.clone(), "dBeg")?, "getTime", vec![])?)),
    )?;
    c.set(
        value_1.clone(),
        "t_save",
        c.bin(
            "+",
            c.get(me.clone(), "t_save")?,
            c.get(me.clone(), "t_proshlo")?,
        ),
    )?;
    Ok(value_1.clone())
}

// @as3 ported fe.loc.Game.gameTime | Rust implementation with shared game objects.
pub(super) fn game_game_time(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let mut arg_1 = N(c.num(args.first().cloned().unwrap_or(N(0.0))));
    let mut value_2 = Null;
    if c.equal(arg_1.clone(), N(0.0)) {
        value_2 = c.create("Date", vec![])?;
        c.set(
            me.clone(),
            "t_proshlo",
            N(c.num(c.call(value_2.clone(), "getTime", vec![])?)
                - c.num(c.call(c.get(me.clone(), "dBeg")?, "getTime", vec![])?)),
        )?;
        arg_1 = N(c.num(c.bin(
            "+",
            c.get(me.clone(), "t_save")?,
            c.get(me.clone(), "t_proshlo")?,
        )));
    }
    Ok(c.coerce(
        c.call(c.class("Res"), "gameTime", vec![arg_1.clone()])?,
        "String",
    ))
}

// @as3 ported fe.loc.Land.setLocDif | Rust implementation with shared game objects.
pub(super) fn land_set_loc_dif(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let arg_2 = N(c.num(arg(args, 1)));
    let value_3 = N(c.num(c.bin("+", c.get(me.clone(), "landDifLevel")?, arg_2.clone())));
    c.set(arg_1.clone(), "locDifLevel", value_3.clone())?;
    c.set(arg_1.clone(), "locksLevel", N(c.num(value_3.clone()) * 0.7))?;
    c.set(arg_1.clone(), "mechLevel", N(c.num(value_3.clone()) / 4.0))?;
    c.set(
        arg_1.clone(),
        "weaponLevel",
        c.bin("+", N(1.0), N(c.num(value_3.clone()) / 4.0)),
    )?;
    c.set(arg_1.clone(), "enemyLevel", value_3.clone())?;
    if (get_num(
        c,
        &c.get(c.get(c.class("World"), "w")?, "game")?,
        "globalDif",
    )? < 2.0)
    {
        {
            let receiver = arg_1.clone();
            let field = "earMult";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("*", old, N(0.5)))?;
        }
    }
    if (get_num(
        c,
        &c.get(c.get(c.class("World"), "w")?, "game")?,
        "globalDif",
    )? > 2.0)
    {
        {
            let receiver = arg_1.clone();
            let field = "enemyLevel";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin(
                    "+",
                    old,
                    N((get_num(
                        c,
                        &c.get(c.get(c.class("World"), "w")?, "game")?,
                        "globalDif",
                    )? - 2.0)
                        * 2.0),
                ),
            )?;
        }
    }
    if (c.equal(c.get(c.get(me.clone(), "act")?, "biom")?, N(0.0)) && (c.random() < 0.25)) {
        c.set(arg_1.clone(), "tipEnemy", N(1.0))?;
    }
    if (get_num(c, &arg_1, "tipEnemy")? < 0.0) {
        c.set(arg_1.clone(), "tipEnemy", N((c.random() * 3.0).floor()))?;
    }
    if c.equal(c.get(c.get(me.clone(), "act")?, "biom")?, N(1.0)) {
        c.set(arg_1.clone(), "tipEnemy", N(0.0))?;
    }
    if ((c.equal(c.get(c.get(me.clone(), "act")?, "biom")?, N(2.0))
        && c.equal(c.get(arg_1.clone(), "tipEnemy")?, N(1.0)))
        && c.truth(c.bin("<", N(c.random()), N(c.num(value_3.clone()) / 20.0))))
    {
        c.set(arg_1.clone(), "tipEnemy", N(3.0))?;
    }
    if c.equal(c.get(c.get(me.clone(), "act")?, "biom")?, N(3.0)) {
        c.set(
            arg_1.clone(),
            "tipEnemy",
            c.bin("+", N((c.random() * 3.0).floor()), N(3.0)),
        )?;
    }
    if (((c.num(value_3.clone()) > 12.0)
        && ((c.equal(c.get(c.get(me.clone(), "act")?, "biom")?, N(0.0))
            || c.equal(c.get(c.get(me.clone(), "act")?, "biom")?, N(2.0)))
            || c.equal(c.get(c.get(me.clone(), "act")?, "biom")?, N(3.0))))
        && (c.random() < 0.1))
    {
        c.set(arg_1.clone(), "tipEnemy", N(6.0))?;
    }
    if c.equal(c.get(c.get(me.clone(), "act")?, "biom")?, N(4.0)) {
        c.set(arg_1.clone(), "tipEnemy", N(7.0))?;
    }
    if c.equal(c.get(c.get(me.clone(), "act")?, "biom")?, N(5.0)) {
        if (c.random() < 0.3) {
            c.set(arg_1.clone(), "tipEnemy", N(5.0))?;
        } else {
            c.set(arg_1.clone(), "tipEnemy", N(8.0))?;
        }
    }
    if c.equal(c.get(c.get(me.clone(), "act")?, "biom")?, N(6.0)) {
        if (c.random() > 0.3) {
            c.set(arg_1.clone(), "tipEnemy", N(9.0))?;
        } else {
            c.set(arg_1.clone(), "tipEnemy", N(10.0))?;
        }
    }
    if c.equal(c.get(c.get(me.clone(), "act")?, "biom")?, N(11.0)) {
        c.set(arg_1.clone(), "tipEnemy", N(11.0))?;
    }
    if (c.num(value_3.clone()) < 4.0) {
        c.call(
            arg_1.clone(),
            "setKolEn",
            vec![N(1.0), N(3.0), N(5.0), N(2.0)],
        )?;
        c.call(
            arg_1.clone(),
            "setKolEn",
            vec![N(2.0), N(2.0), N(4.0), N(0.0)],
        )?;
        c.call(
            arg_1.clone(),
            "setKolEn",
            vec![N(3.0), N(3.0), N(4.0), N(2.0)],
        )?;
        c.call(
            arg_1.clone(),
            "setKolEn",
            vec![N(4.0), N(1.0), N(2.0), N(0.0)],
        )?;
        c.call(
            arg_1.clone(),
            "setKolEn",
            vec![N(5.0), N(1.0), N(4.0), N(2.0)],
        )?;
        if c.equal(c.get(arg_1.clone(), "tipEnemy")?, N(6.0)) {
            c.call(
                arg_1.clone(),
                "setKolEn",
                vec![N(2.0), N(1.0), N(3.0), N(0.0)],
            )?;
        }
        if c.equal(c.get(arg_1.clone(), "kolEnSpawn")?, N(0.0)) {
            if !c.equal(c.get(arg_1.clone(), "tipEnemy")?, N(5.0)) {
                c.call(
                    arg_1.clone(),
                    "setKolEn",
                    vec![N(-c.num(N(1.0))), N(1.0), N(2.0)],
                )?;
            }
        }
        c.set(arg_1.clone(), "kolEnHid", N(0.0))?;
    } else {
        if (c.num(value_3.clone()) < 10.0) {
            c.call(
                arg_1.clone(),
                "setKolEn",
                vec![N(1.0), N(3.0), N(6.0), N(2.0)],
            )?;
            if (c.random() < 0.15) {
                c.call(
                    arg_1.clone(),
                    "setKolEn",
                    vec![N(2.0), N(1.0), N(1.0), N(0.0)],
                )?;
            } else {
                if c.equal(c.get(arg_1.clone(), "tipEnemy")?, N(6.0)) {
                    c.call(
                        arg_1.clone(),
                        "setKolEn",
                        vec![N(2.0), N(2.0), N(3.0), N(0.0)],
                    )?;
                } else {
                    c.call(
                        arg_1.clone(),
                        "setKolEn",
                        vec![N(2.0), N(2.0), N(5.0), N(0.0)],
                    )?;
                }
            }
            c.call(
                arg_1.clone(),
                "setKolEn",
                vec![N(3.0), N(3.0), N(5.0), N(2.0)],
            )?;
            c.call(
                arg_1.clone(),
                "setKolEn",
                vec![N(4.0), N(2.0), N(3.0), N(1.0)],
            )?;
            c.call(
                arg_1.clone(),
                "setKolEn",
                vec![N(5.0), N(2.0), N(4.0), N(2.0)],
            )?;
            if c.equal(c.get(arg_1.clone(), "kolEnSpawn")?, N(0.0)) {
                if !c.equal(c.get(arg_1.clone(), "tipEnemy")?, N(5.0)) {
                    c.call(
                        arg_1.clone(),
                        "setKolEn",
                        vec![N(-c.num(N(1.0))), N(2.0), N(3.0)],
                    )?;
                }
            }
            c.set(arg_1.clone(), "kolEnHid", N((c.random() * 3.0).floor()))?;
        } else {
            c.call(
                arg_1.clone(),
                "setKolEn",
                vec![N(1.0), N(4.0), N(6.0), N(2.0)],
            )?;
            if (c.random() < 0.15) {
                c.call(
                    arg_1.clone(),
                    "setKolEn",
                    vec![N(2.0), N(1.0), N(2.0), N(0.0)],
                )?;
            } else {
                if c.equal(c.get(arg_1.clone(), "tipEnemy")?, N(6.0)) {
                    c.call(
                        arg_1.clone(),
                        "setKolEn",
                        vec![N(2.0), N(3.0), N(4.0), N(0.0)],
                    )?;
                } else {
                    c.call(
                        arg_1.clone(),
                        "setKolEn",
                        vec![N(2.0), N(3.0), N(6.0), N(0.0)],
                    )?;
                }
            }
            c.call(
                arg_1.clone(),
                "setKolEn",
                vec![N(3.0), N(4.0), N(7.0), N(2.0)],
            )?;
            c.call(
                arg_1.clone(),
                "setKolEn",
                vec![N(4.0), N(2.0), N(4.0), N(1.0)],
            )?;
            c.call(
                arg_1.clone(),
                "setKolEn",
                vec![N(5.0), N(3.0), N(6.0), N(2.0)],
            )?;
            if c.equal(c.get(arg_1.clone(), "kolEnSpawn")?, N(0.0)) {
                if !c.equal(c.get(arg_1.clone(), "tipEnemy")?, N(5.0)) {
                    c.call(
                        arg_1.clone(),
                        "setKolEn",
                        vec![N(-c.num(N(1.0))), N(2.0), N(4.0)],
                    )?;
                } else {
                    if (c.random() > 0.4) {
                        c.call(
                            arg_1.clone(),
                            "setKolEn",
                            vec![N(-c.num(N(1.0))), N(1.0), N(3.0)],
                        )?;
                    }
                }
            }
            c.set(arg_1.clone(), "kolEnHid", N((c.random() * 4.0).floor()))?;
        }
    }
    if (c.equal(c.get(arg_1.clone(), "tipEnemy")?, N(5.0))
        || c.equal(c.get(arg_1.clone(), "tipEnemy")?, N(10.0)))
    {
        c.call(
            arg_1.clone(),
            "setKolEn",
            vec![N(2.0), N(1.0), N(3.0), N(1.0)],
        )?;
    }
    if c.equal(c.get(c.get(me.clone(), "act")?, "biom")?, N(11.0)) {
        c.call(
            arg_1.clone(),
            "setKolEn",
            vec![N(2.0), N(5.0), N(8.0), N(0.0)],
        )?;
    }
    Ok(U)
}

// @as3 ported fe.loc.Land.artBabah | Rust implementation with shared game objects.
pub(super) fn land_art_babah(c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    c.call(c.class("Snd"), "ps", vec![s("artfire")])?;
    c.call(
        c.get(c.class("World"), "w")?,
        "quake",
        vec![N(10.0), N(3.0)],
    )?;
    Ok(U)
}

// @as3 ported fe.loc.LandLoader.LandLoader | Rust implementation with shared game objects.
pub(super) fn land_loader_land_loader(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "String");
    let mut local_rooms_url = U;
    let local_nid = c.coerce(arg_1.clone(), "String");
    c.set(me.clone(), "id", local_nid.clone())?;
    c.set(
        me.clone(),
        "roomsFile",
        c.get(
            c.select(
                c.get(c.get(c.class("GameData"), "d")?, "land")?,
                |candidate| {
                    Ok(c.truth(B(
                        c.equal(c.get(candidate.clone(), "@id")?, c.get(me.clone(), "id")?)
                    )))
                },
            )?,
            "@file",
        )?,
    )?;
    c.set(
        me.clone(),
        "test",
        B(get_num(
            c,
            &c.select(
                c.get(c.get(c.class("GameData"), "d")?, "land")?,
                |candidate| {
                    Ok(c.truth(B(
                        c.equal(c.get(candidate.clone(), "@id")?, c.get(me.clone(), "id")?)
                    )))
                },
            )?,
            "@test",
        )? > 0.0),
    )?;
    if get_bool(c, &c.get(c.class("World"), "w")?, "roomsLoad")? {
        c.set(me.clone(), "loader_rooms", c.create("URLLoader", vec![])?)?;
        local_rooms_url = c.bin(
            "+",
            c.bin(
                "+",
                c.get(c.get(c.class("World"), "w")?, "landPath")?,
                c.get(me.clone(), "roomsFile")?,
            ),
            s(".xml"),
        );
        if c.equal(
            c.get(c.get(c.class("World"), "w")?, "playerMode")?,
            s("PlugIn"),
        ) {
            local_rooms_url = c.bin(
                "+",
                local_rooms_url.clone(),
                c.bin(
                    "+",
                    s("?u="),
                    c.call(N(c.random()), "toFixed", vec![N(5.0)])?,
                ),
            );
        }
        c.set(
            me.clone(),
            "request",
            c.create("URLRequest", vec![local_rooms_url.clone()])?,
        )?;
        match (|| -> Result<()> {
            c.call(
                c.get(me.clone(), "loader_rooms")?,
                "load",
                vec![c.get(me.clone(), "request")?],
            )?;
            Ok(())
        })() {
            Ok(()) => {}
            Err(Flow::Error(_)) => {
                c.set(me.clone(), "errLoad", B(true))?;
                c.global(
                    "trace",
                    vec![c.bin("+", s("no load "), c.get(me.clone(), "roomsFile")?)],
                )?;
                {
                    let receiver = c.get(c.class("World"), "w")?;
                    let field = "load_log";
                    let old = c.get(receiver.clone(), field)?;
                    c.set(
                        receiver,
                        field,
                        c.bin(
                            "+",
                            old,
                            c.bin(
                                "+",
                                c.bin("+", s("Load error "), c.get(me.clone(), "roomsFile")?),
                                s("\n"),
                            ),
                        ),
                    )?;
                }
            }
            Err(other) => return Err(other),
        }
        c.call(
            c.get(me.clone(), "loader_rooms")?,
            "addEventListener",
            vec![
                c.get(c.class("Event"), "COMPLETE")?,
                c.get(me.clone(), "onCompleteLoadRooms")?,
            ],
        )?;
        c.call(
            c.get(me.clone(), "loader_rooms")?,
            "addEventListener",
            vec![
                c.get(c.class("IOErrorEvent"), "IO_ERROR")?,
                c.get(me.clone(), "ioErrorHandler")?,
            ],
        )?;
    } else {
        c.set(
            me.clone(),
            "allroom",
            c.get(
                c.get(c.get(c.get(c.class("World"), "w")?, "rooms")?, "rooms")?,
                &c.text(c.get(me.clone(), "roomsFile")?),
            )?,
        )?;
        c.set(me.clone(), "loaded", B(true))?;
        {
            let receiver = c.get(c.class("World"), "w")?;
            let field = "load_log";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin(
                    "+",
                    old,
                    c.bin(
                        "+",
                        c.bin("+", s("Land "), c.get(me.clone(), "roomsFile")?),
                        s(" loaded\n"),
                    ),
                ),
            )?;
        }
        if !(get_bool(c, &me, "test")?) {
            c.call(c.get(c.class("World"), "w")?, "roomsLoadOk", vec![])?;
        }
    }
    Ok(U)
}

// @as3 ported fe.loc.LandLoader.onCompleteLoadRooms | Rust implementation with shared game objects.
pub(super) fn land_loader_on_complete_load_rooms(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.set(me.clone(), "loaded", B(true))?;
    {
        let receiver = c.get(c.class("World"), "w")?;
        let field = "load_log";
        let old = c.get(receiver.clone(), field)?;
        c.set(
            receiver,
            field,
            c.bin(
                "+",
                old,
                c.bin(
                    "+",
                    c.bin("+", s("Land "), c.get(me.clone(), "roomsFile")?),
                    s(" loaded\n"),
                ),
            ),
        )?;
    }
    c.set(
        me.clone(),
        "allroom",
        c.create(
            "XML",
            vec![c.get(c.get(me.clone(), "loader_rooms")?, "data")?],
        )?,
    )?;
    if !(get_bool(c, &me, "test")?) {
        c.call(c.get(c.class("World"), "w")?, "roomsLoadOk", vec![])?;
    }
    Ok(U)
}

// @as3 ported fe.loc.Probation.checkWave | Rust implementation with shared game objects.
pub(super) fn probation_check_wave(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = B(c.truth(args.first().cloned().unwrap_or(B(false))));
    if c.truth(arg_1.clone()) {
        {
            let receiver = me.clone();
            let field = "killEn";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("+", old, N(1.0)))?;
        }
    }
    if c.truth(c.bin(
        ">=",
        c.get(me.clone(), "killEn")?,
        c.get(me.clone(), "kolEn")?,
    )) {
        c.call(me.clone(), "checkAllCon", vec![])?;
        if c.truth(c.bin(
            "<",
            c.get(me.clone(), "nwave")?,
            c.get(me.clone(), "maxwave")?,
        )) {
            c.set(me.clone(), "t_wave", c.get(me.clone(), "next_t")?)?;
        } else {
            c.set(me.clone(), "t_wave", N(0.0))?;
        }
    }
    Ok(U)
}
