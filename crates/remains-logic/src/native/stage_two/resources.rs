use super::*;

// @as3 ported fe.Res.messText | Rust implementation with shared game objects.
pub(super) fn res_mess_text(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "String");
    let arg_2 = N(f64::from(to_i32(
        c.num(args.get(1).cloned().unwrap_or(N(0.0))),
    )));
    let arg_3 = B(c.truth(args.get(2).cloned().unwrap_or(B(true))));
    let mut local_xml = U;
    let mut local_tip = N(f64::from(to_i32(c.num(N(0.0)))));
    let mut local_node = U;
    let mut local_s1 = c.coerce(Null, "String");
    let mut local_sar = Null;
    let mut local_i = U;
    let mut local_pers = U;
    let local_id = c.coerce(arg_1.clone(), "String");
    let local_v = N(f64::from(to_i32(c.num(arg_2.clone()))));
    let local_imp = B(c.truth(arg_3.clone()));
    let mut local_s = s("");
    match (|| -> Result<()> {
        local_xml = c.select(c.get(c.get(c.class("Res"), "d")?, "txt")?, |candidate| {
            Ok(c.truth(B(
                c.equal(c.get(candidate.clone(), "@id")?, local_id.clone())
            )))
        })?;
        if c.equal(c.call(local_xml.clone(), "length", vec![])?, N(0.0)) {
            local_xml = c.select(c.get(c.get(c.class("Res"), "e")?, "txt")?, |candidate| {
                Ok(c.truth(B(
                    c.equal(c.get(candidate.clone(), "@id")?, local_id.clone())
                )))
            })?;
        }
        if c.equal(c.call(local_xml.clone(), "length", vec![])?, N(0.0)) {
            return Err(Flow::Return(c.coerce(s(""), "String")));
        }
        if (!(c.truth(local_imp.clone())) && (get_num(c, &local_xml, "@imp")? <= 0.0)) {
            return Err(Flow::Return(c.coerce(s(""), "String")));
        }
        local_tip = N(f64::from(to_i32(
            c.num(N(f64::from(to_i32(get_num(c, &local_xml, "@imp")?)))),
        )));
        if c.equal(local_v.clone(), N(1.0)) {
            local_s = c.coerce(
                c.get(c.get(local_xml.clone(), "info")?, &c.text(N(0.0)))?,
                "String",
            );
        } else {
            if c.truth(c.call(
                c.get(c.get(c.get(local_xml.clone(), "n")?, &c.text(N(0.0)))?, "r")?,
                "length",
                vec![],
            )?) {
                for item in c.items(
                    c.get(c.get(c.get(local_xml.clone(), "n")?, &c.text(N(0.0)))?, "r")?,
                    true,
                )? {
                    local_node = c.coerce(item, "*");
                    local_s1 = c.coerce(c.call(local_node.clone(), "toString", vec![])?, "String");
                    if c.truth(c.call(c.get(local_node.clone(), "@m")?, "length", vec![])?) {
                        local_sar = c.call(local_s1.clone(), "split", vec![s("|")])?;
                        if c.truth(local_sar.clone()) {
                            if (get_bool(c, &c.get(c.class("World"), "w")?, "matFilter")?
                                && (get_num(c, &local_sar, "length")? > 1.0))
                            {
                                local_s1 =
                                    c.coerce(c.get(local_sar.clone(), &c.text(N(1.0)))?, "String");
                            } else {
                                local_s1 =
                                    c.coerce(c.get(local_sar.clone(), &c.text(N(0.0)))?, "String");
                            }
                        }
                    }
                    if c.truth(c.call(c.get(local_node.clone(), "@s1")?, "length", vec![])?) {
                        local_i = N(1.0);
                        while (c.num(local_i.clone()) <= 5.0) {
                            c.tick()?;
                            if c.truth(c.call(
                                c.call(
                                    local_node.clone(),
                                    "attribute",
                                    vec![c.bin("+", s("s"), local_i.clone())],
                                )?,
                                "length",
                                vec![],
                            )?) {
                                local_s1 = c.coerce(
                                    c.call(
                                        local_s1.clone(),
                                        "replace",
                                        vec![
                                            c.bin("+", s("@"), local_i.clone()),
                                            c.bin(
                                                "+",
                                                c.bin(
                                                    "+",
                                                    s("<span class='yel'>"),
                                                    c.call(
                                                        c.get(
                                                            c.get(c.class("World"), "w")?,
                                                            "ctr",
                                                        )?,
                                                        "retKey",
                                                        vec![c.call(
                                                            local_node.clone(),
                                                            "attribute",
                                                            vec![c.bin(
                                                                "+",
                                                                s("s"),
                                                                local_i.clone(),
                                                            )],
                                                        )?],
                                                    )?,
                                                ),
                                                s("</span>"),
                                            ),
                                        ],
                                    )?,
                                    "String",
                                );
                            }
                            local_i = c.bin("+", local_i.clone(), N(1.0));
                        }
                    }
                    local_s1 = c.coerce(
                        c.call(local_s1.clone(), "stripDialogControls", vec![])?,
                        "String",
                    );
                    if c.equal(local_tip.clone(), N(1.0)) {
                        if c.equal(
                            c.call(c.get(local_node.clone(), "@p")?, "length", vec![])?,
                            N(0.0),
                        ) {
                            local_s = c.coerce(
                                c.bin(
                                    "+",
                                    local_s.clone(),
                                    c.bin(
                                        "+",
                                        c.bin(
                                            "+",
                                            c.bin("+", s("<span class='dark'>"), local_s1.clone()),
                                            s("</span>"),
                                        ),
                                        s("<br>"),
                                    ),
                                ),
                                "String",
                            );
                        } else {
                            local_pers = c.get(local_node.clone(), "@p")?;
                            if c.equal(
                                c.call(local_pers.clone(), "substr", vec![N(0.0), N(2.0)])?,
                                s("lp"),
                            ) {
                                local_s = c.coerce(
                                    c.bin(
                                        "+",
                                        local_s.clone(),
                                        c.bin(
                                            "+",
                                            c.bin(
                                                "+",
                                                c.bin(
                                                    "+",
                                                    c.bin("+", s("<span class='light'>"), s(" - ")),
                                                    local_s1.clone(),
                                                ),
                                                s("</span>"),
                                            ),
                                            s("<br>"),
                                        ),
                                    ),
                                    "String",
                                );
                            } else {
                                local_s = c.coerce(
                                    c.bin(
                                        "+",
                                        local_s.clone(),
                                        c.bin(
                                            "+",
                                            c.bin("+", s(" - "), local_s1.clone()),
                                            s("<br>"),
                                        ),
                                    ),
                                    "String",
                                );
                            }
                        }
                    } else {
                        local_s = c.coerce(
                            c.bin(
                                "+",
                                local_s.clone(),
                                c.bin("+", local_s1.clone(), s("<br>")),
                            ),
                            "String",
                        );
                    }
                }
            } else {
                local_s = c.coerce(
                    c.get(c.get(local_xml.clone(), "n")?, &c.text(N(0.0)))?,
                    "String",
                );
            }
        }
        local_s = c.coerce(
            c.call(c.class("Res"), "lpName", vec![local_s.clone()])?,
            "String",
        );
        local_s = c.coerce(
            c.call(local_s.clone(), "replaceAll", vec![s("[br]"), s("<br>")])?,
            "String",
        );
        if c.truth(c.call(c.get(local_xml.clone(), "@s1")?, "length", vec![])?) {
            local_i = N(1.0);
            while (c.num(local_i.clone()) <= 5.0) {
                c.tick()?;
                if c.truth(c.call(
                    c.call(
                        local_xml.clone(),
                        "attribute",
                        vec![c.bin("+", s("s"), local_i.clone())],
                    )?,
                    "length",
                    vec![],
                )?) {
                    local_s = c.coerce(
                        c.call(
                            local_s.clone(),
                            "replace",
                            vec![
                                c.bin("+", s("@"), local_i.clone()),
                                c.bin(
                                    "+",
                                    c.bin(
                                        "+",
                                        s("<span class='r2'>"),
                                        c.call(
                                            c.get(c.get(c.class("World"), "w")?, "ctr")?,
                                            "retKey",
                                            vec![c.call(
                                                local_xml.clone(),
                                                "attribute",
                                                vec![c.bin("+", s("s"), local_i.clone())],
                                            )?],
                                        )?,
                                    ),
                                    s("</span>"),
                                ),
                            ],
                        )?,
                        "String",
                    );
                }
                local_i = c.bin("+", local_i.clone(), N(1.0));
            }
        }
        Ok(())
    })() {
        Ok(()) => {}
        Err(Flow::Error(_)) => {
            return Err(Flow::Return(
                c.coerce(c.bin("+", s("err: "), local_id.clone()), "String"),
            ));
        }
        Err(other) => return Err(other),
    }
    Ok(c.coerce(
        if is_nullish(&local_s) {
            s("")
        } else {
            local_s.clone()
        },
        "String",
    ))
}

// @as3 ported fe.Res.addKeys | Rust implementation with shared game objects.
pub(super) fn res_add_keys(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let mut arg_1 = c.coerce(arg(args, 0), "String");
    let arg_2 = arg(args, 1);
    if is_nullish(&arg_1) {
        return Ok(s(""));
    }
    let mut value_3 = N(1.0);
    while (c.num(value_3.clone()) <= 5.0) {
        c.tick()?;
        if c.truth(c.call(
            c.call(
                arg_2.clone(),
                "attribute",
                vec![c.bin("+", s("s"), value_3.clone())],
            )?,
            "length",
            vec![],
        )?) {
            arg_1 = c.coerce(
                c.call(
                    arg_1.clone(),
                    "replace",
                    vec![
                        c.bin("+", s("@"), value_3.clone()),
                        c.bin(
                            "+",
                            c.bin(
                                "+",
                                s("<span class='imp'>"),
                                c.call(
                                    c.get(c.get(c.class("World"), "w")?, "ctr")?,
                                    "retKey",
                                    vec![c.call(
                                        arg_2.clone(),
                                        "attribute",
                                        vec![c.bin("+", s("s"), value_3.clone())],
                                    )?],
                                )?,
                            ),
                            s("</span>"),
                        ),
                    ],
                )?,
                "String",
            );
        }
        value_3 = c.bin("+", value_3.clone(), N(1.0));
    }
    Ok(c.coerce(arg_1.clone(), "String"))
}

// @as3 ported fe.TextLoader.onCompleteLoadText | Rust implementation with shared game objects.
pub(super) fn text_loader_on_complete_load_text(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let _local_event = arg_1.clone();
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
                    c.bin("+", s("Text "), c.get(me.clone(), "textFile")?),
                    s(" loaded\n"),
                ),
            ),
        )?;
    }
    match (|| -> Result<()> {
        c.set(
            me.clone(),
            "d",
            c.create(
                "XML",
                vec![c.get(c.get(me.clone(), "loader_text")?, "data")?],
            )?,
        )?;
        if get_bool(c, &me, "def")? {
            c.set(c.class("Res"), "e", c.get(me.clone(), "d")?)?;
        }
        c.set(me.clone(), "loaded", B(true))?;
        Ok(())
    })() {
        Ok(()) => {}
        Err(Flow::Error(_)) => {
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
                            c.bin("+", s("Text file error "), c.get(me.clone(), "textFile")?),
                            s("\n"),
                        ),
                    ),
                )?;
            }
            c.set(me.clone(), "errLoad", B(true))?;
        }
        Err(other) => return Err(other),
    }
    c.call(c.get(c.class("World"), "w")?, "textsLoadOk", vec![])?;
    c.call(
        c.get(me.clone(), "loader_text")?,
        "removeEventListener",
        vec![
            c.get(c.class("Event"), "COMPLETE")?,
            c.get(me.clone(), "onCompleteLoadText")?,
        ],
    )?;
    c.call(
        c.get(me.clone(), "loader_text")?,
        "removeEventListener",
        vec![
            c.get(c.class("IOErrorEvent"), "IO_ERROR")?,
            c.get(me.clone(), "onErrorLoadText")?,
        ],
    )?;
    Ok(U)
}

// @as3 ported fe.TextLoader.onErrorLoadText | Rust implementation with shared game objects.
pub(super) fn text_loader_on_error_load_text(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.set(me.clone(), "errLoad", B(true))?;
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
                    c.bin("+", s("File not found "), c.get(me.clone(), "textFile")?),
                    s("\n"),
                ),
            ),
        )?;
    }
    c.call(c.get(c.class("World"), "w")?, "textsLoadOk", vec![])?;
    c.call(
        c.get(me.clone(), "loader_text")?,
        "removeEventListener",
        vec![
            c.get(c.class("Event"), "COMPLETE")?,
            c.get(me.clone(), "onCompleteLoadText")?,
        ],
    )?;
    c.call(
        c.get(me.clone(), "loader_text")?,
        "removeEventListener",
        vec![
            c.get(c.class("IOErrorEvent"), "IO_ERROR")?,
            c.get(me.clone(), "onErrorLoadText")?,
        ],
    )?;
    c.call(
        c.get(me.clone(), "loader_text")?,
        "removeEventListener",
        vec![
            c.get(c.class("ProgressEvent"), "PROGRESS")?,
            c.get(me.clone(), "funProgress")?,
        ],
    )?;
    Ok(U)
}

// @as3 ported fe.World.onCompleteLoadLang | Rust implementation with shared game objects.
pub(super) fn world_on_complete_load_lang(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let _local_event = arg_1.clone();
    match (|| -> Result<()> {
        c.set(
            me.clone(),
            "langsXML",
            c.create(
                "XML",
                vec![c.get(c.get(me.clone(), "loader_lang")?, "data")?],
            )?,
        )?;
        c.call(me.clone(), "initLangs", vec![B(false)])?;
        Ok(())
    })() {
        Ok(()) => {}
        Err(Flow::Error(_)) => {
            c.global("trace", vec![s("ОШИБКА В ФАЙЛЕ ЯЗЫКОВ")])?;
            {
                let receiver = me.clone();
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
                            c.bin("+", s("Lang file error: "), c.get(me.clone(), "langURL")?),
                            s("\n"),
                        ),
                    ),
                )?;
            }
            c.call(me.clone(), "initLangs", vec![B(true)])?;
        }
        Err(other) => return Err(other),
    }
    c.call(
        c.get(me.clone(), "loader_lang")?,
        "removeEventListener",
        vec![
            c.get(c.class("Event"), "COMPLETE")?,
            c.get(me.clone(), "onCompleteLoadLang")?,
        ],
    )?;
    c.call(
        c.get(me.clone(), "loader_lang")?,
        "removeEventListener",
        vec![
            c.get(c.class("IOErrorEvent"), "IO_ERROR")?,
            c.get(me.clone(), "onErrorLoadLang")?,
        ],
    )?;
    {
        let receiver = me.clone();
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
                    c.bin("+", s("Lang file loading: "), c.get(me.clone(), "langURL")?),
                    s(" Ok\n"),
                ),
            ),
        )?;
    }
    Ok(U)
}

// @as3 ported fe.World.onErrorLoadLang | Rust implementation with shared game objects.
pub(super) fn world_on_error_load_lang(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call(me.clone(), "initLangs", vec![B(true)])?;
    c.call(
        c.get(me.clone(), "loader_lang")?,
        "removeEventListener",
        vec![
            c.get(c.class("Event"), "COMPLETE")?,
            c.get(me.clone(), "onCompleteLoadLang")?,
        ],
    )?;
    c.call(
        c.get(me.clone(), "loader_lang")?,
        "removeEventListener",
        vec![
            c.get(c.class("IOErrorEvent"), "IO_ERROR")?,
            c.get(me.clone(), "onErrorLoadLang")?,
        ],
    )?;
    {
        let receiver = me.clone();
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
                    c.bin("+", s("Load lang error "), c.get(me.clone(), "langURL")?),
                    s("\n"),
                ),
            ),
        )?;
    }
    c.global("trace", vec![s("Нельзя загрузить список языков")])?;
    Ok(U)
}

// @as3 ported fe.graph.GrLoader.funProgress | Rust implementation with shared game objects.
pub(super) fn gr_loader_fun_progress(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    c.set(
        me.clone(),
        "progressLoad",
        N(get_num(c, &arg_1, "bytesLoaded")? / get_num(c, &arg_1, "bytesTotal")?),
    )?;
    c.call(c.get(me.clone(), "gr")?, "allProgress", vec![])?;
    Ok(U)
}
