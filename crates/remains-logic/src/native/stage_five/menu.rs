use super::*;

// @as3 ported fe.MainMenu.mainMenuOff | Rust implementation with shared game objects.
pub(super) fn main_menu_main_menu_off(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_1 = U;
    c.set(me.clone(), "active", B(false))?;
    c.call(
        c.get(c.get(me.clone(), "mm")?, "butNewGame")?,
        "removeEventListener",
        vec![
            c.get(c.class("MouseEvent"), "MOUSE_OVER")?,
            c.get(me.clone(), "funOver")?,
        ],
    )?;
    c.call(
        c.get(c.get(me.clone(), "mm")?, "butNewGame")?,
        "removeEventListener",
        vec![
            c.get(c.class("MouseEvent"), "MOUSE_OUT")?,
            c.get(me.clone(), "funOut")?,
        ],
    )?;
    c.call(
        c.get(c.get(me.clone(), "mm")?, "butLoadGame")?,
        "removeEventListener",
        vec![
            c.get(c.class("MouseEvent"), "MOUSE_OVER")?,
            c.get(me.clone(), "funOver")?,
        ],
    )?;
    c.call(
        c.get(c.get(me.clone(), "mm")?, "butLoadGame")?,
        "removeEventListener",
        vec![
            c.get(c.class("MouseEvent"), "MOUSE_OUT")?,
            c.get(me.clone(), "funOut")?,
        ],
    )?;
    c.call(
        c.get(c.get(me.clone(), "mm")?, "butContGame")?,
        "removeEventListener",
        vec![
            c.get(c.class("MouseEvent"), "MOUSE_OVER")?,
            c.get(me.clone(), "funOver")?,
        ],
    )?;
    c.call(
        c.get(c.get(me.clone(), "mm")?, "butContGame")?,
        "removeEventListener",
        vec![
            c.get(c.class("MouseEvent"), "MOUSE_OUT")?,
            c.get(me.clone(), "funOut")?,
        ],
    )?;
    c.call(
        c.get(c.get(me.clone(), "mm")?, "butOpt")?,
        "removeEventListener",
        vec![
            c.get(c.class("MouseEvent"), "MOUSE_OVER")?,
            c.get(me.clone(), "funOver")?,
        ],
    )?;
    c.call(
        c.get(c.get(me.clone(), "mm")?, "butOpt")?,
        "removeEventListener",
        vec![
            c.get(c.class("MouseEvent"), "MOUSE_OUT")?,
            c.get(me.clone(), "funOut")?,
        ],
    )?;
    c.call(
        c.get(c.get(me.clone(), "mm")?, "butAbout")?,
        "removeEventListener",
        vec![
            c.get(c.class("MouseEvent"), "MOUSE_OVER")?,
            c.get(me.clone(), "funOver")?,
        ],
    )?;
    c.call(
        c.get(c.get(me.clone(), "mm")?, "butAbout")?,
        "removeEventListener",
        vec![
            c.get(c.class("MouseEvent"), "MOUSE_OUT")?,
            c.get(me.clone(), "funOut")?,
        ],
    )?;
    c.call(
        c.get(c.get(me.clone(), "mm")?, "butOpt")?,
        "removeEventListener",
        vec![
            c.get(c.class("MouseEvent"), "CLICK")?,
            c.get(me.clone(), "funOpt")?,
        ],
    )?;
    c.call(
        c.get(c.get(me.clone(), "mm")?, "butNewGame")?,
        "removeEventListener",
        vec![
            c.get(c.class("MouseEvent"), "CLICK")?,
            c.get(me.clone(), "funNewGame")?,
        ],
    )?;
    c.call(
        c.get(c.get(me.clone(), "mm")?, "butLoadGame")?,
        "removeEventListener",
        vec![
            c.get(c.class("MouseEvent"), "CLICK")?,
            c.get(me.clone(), "funLoadGame")?,
        ],
    )?;
    c.call(
        c.get(c.get(me.clone(), "mm")?, "butContGame")?,
        "removeEventListener",
        vec![
            c.get(c.class("MouseEvent"), "CLICK")?,
            c.get(me.clone(), "funContGame")?,
        ],
    )?;
    c.call(
        c.get(c.get(me.clone(), "mm")?, "butAbout")?,
        "removeEventListener",
        vec![
            c.get(c.class("MouseEvent"), "CLICK")?,
            c.get(me.clone(), "funAbout")?,
        ],
    )?;
    c.call(
        c.get(c.get(me.clone(), "mm")?, "adv")?,
        "removeEventListener",
        vec![
            c.get(c.class("MouseEvent"), "CLICK")?,
            c.get(me.clone(), "funAdv")?,
        ],
    )?;
    c.call(
        c.get(c.get(me.clone(), "mm")?, "adv")?,
        "removeEventListener",
        vec![
            c.get(c.class("MouseEvent"), "RIGHT_CLICK")?,
            c.get(me.clone(), "funAdvR")?,
        ],
    )?;
    c.call(
        c.get(me.clone(), "file")?,
        "removeEventListener",
        vec![
            c.get(c.class("Event"), "SELECT")?,
            c.get(me.clone(), "selectHandler")?,
        ],
    )?;
    c.call(
        c.get(me.clone(), "file")?,
        "removeEventListener",
        vec![
            c.get(c.class("Event"), "COMPLETE")?,
            c.get(me.clone(), "completeHandler")?,
        ],
    )?;
    for item in c.items(c.get(me.clone(), "butsLang")?, true)? {
        value_1 = c.coerce(item, "*");
        if c.truth(value_1.clone()) {
            c.call(
                value_1.clone(),
                "removeEventListener",
                vec![
                    c.get(c.class("MouseEvent"), "CLICK")?,
                    c.get(me.clone(), "funLang")?,
                ],
            )?;
        }
    }
    if c.truth(c.call(
        c.get(me.clone(), "main")?,
        "contains",
        vec![c.get(me.clone(), "mm")?],
    )?) {
        c.call(
            c.get(me.clone(), "main")?,
            "removeChild",
            vec![c.get(me.clone(), "mm")?],
        )?;
    }
    c.set(
        c.get(c.get(me.clone(), "world")?, "vwait")?,
        "visible",
        B(true),
    )?;
    c.set(
        c.get(c.get(c.get(me.clone(), "world")?, "vwait")?, "progres")?,
        "text",
        c.call(c.class("Res"), "guiText", vec![s("loading")])?,
    )?;
    Ok(U)
}

// @as3 ported fe.MainMenu.funLoadFile | Rust implementation with shared game objects.
pub(super) fn main_menu_fun_load_file(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.set(
        me.clone(),
        "ffil",
        c.array(vec![c.create(
            "FileFilter",
            vec![
                c.bin(
                    "+",
                    c.call(c.class("Res"), "pipText", vec![s("gamesaves")])?,
                    s(" (*.sav)"),
                ),
                s("*.sav"),
            ],
        )?]),
    )?;
    c.call(
        c.get(me.clone(), "file")?,
        "browse",
        vec![c.get(me.clone(), "ffil")?],
    )?;
    Ok(U)
}

// @as3 ported fe.MainMenu.funAbout | Rust implementation with shared game objects.
pub(super) fn main_menu_fun_about(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let mut local_s = U;
    let _local_event = arg_1.clone();
    c.set(
        c.get(c.get(c.get(me.clone(), "mm")?, "dialAbout")?, "title")?,
        "text",
        c.call(c.class("Res"), "guiText", vec![s("about")])?,
    )?;
    local_s = c.coerce(
        c.call(
            c.class("Res"),
            "formatText",
            vec![c.call(c.class("Res"), "txt", vec![s("g"), s("about"), N(1.0)])?],
        )?,
        "String",
    );
    local_s = c.coerce(
        c.bin(
            "+",
            local_s.clone(),
            c.bin(
                "+",
                c.bin(
                    "+",
                    s("<br><br>"),
                    c.call(c.class("Res"), "guiText", vec![s("usedmusic")])?,
                ),
                s("<br>"),
            ),
        ),
        "String",
    );
    local_s = c.coerce(
        c.bin(
            "+",
            local_s.clone(),
            c.bin(
                "+",
                c.bin(
                    "+",
                    s("<br><span class='music'>"),
                    c.call(
                        c.class("Res"),
                        "formatText",
                        vec![c.get(
                            c.get(
                                c.select(
                                    c.get(c.get(c.class("Res"), "d")?, "gui")?,
                                    |candidate| {
                                        Ok(c.truth(B(c.equal(
                                            c.get(candidate.clone(), "@id")?,
                                            s("usedmusic"),
                                        ))))
                                    },
                                )?,
                                "info",
                            )?,
                            &c.text(N(0.0)),
                        )?],
                    )?,
                ),
                s("</span>"),
            ),
        ),
        "String",
    );
    local_s=c.coerce(c.bin("+",local_s.clone(),s("<br><br><a href='https://creativecommons.org/licenses/by-nc/4.0/legalcode'>Music CC-BY License</a>")),"String");
    c.set(
        c.get(c.get(c.get(me.clone(), "mm")?, "dialAbout")?, "txt")?,
        "styleSheet",
        c.get(me.clone(), "style")?,
    )?;
    c.set(
        c.get(c.get(c.get(me.clone(), "mm")?, "dialAbout")?, "txt")?,
        "htmlText",
        local_s.clone(),
    )?;
    c.set(
        c.get(c.get(me.clone(), "mm")?, "dialAbout")?,
        "visible",
        B(true),
    )?;
    c.call(
        c.get(c.get(c.get(me.clone(), "mm")?, "dialAbout")?, "butCancel")?,
        "addEventListener",
        vec![
            c.get(c.class("MouseEvent"), "CLICK")?,
            c.get(me.clone(), "funAboutOk")?,
        ],
    )?;
    c.set(
        c.get(c.get(c.get(me.clone(), "mm")?, "dialAbout")?, "scroll")?,
        "maxScrollPosition",
        c.get(
            c.get(c.get(c.get(me.clone(), "mm")?, "dialAbout")?, "txt")?,
            "maxScrollV",
        )?,
    )?;
    Ok(U)
}

// @as3 ported fe.World.exitLand | Rust implementation with shared game objects.
pub(super) fn world_exit_land(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = B(c.truth(args.first().cloned().unwrap_or(B(false))));
    if (get_num(c, &me, "t_exit")? > 0.0) {
        return Ok(U);
    }
    c.call(c.get(me.clone(), "gg")?, "controlOff", vec![])?;
    c.set(c.get(me.clone(), "pip")?, "noAct", B(true))?;
    if c.truth(arg_1.clone()) {
        c.set(me.clone(), "t_exit", N(21.0))?;
    } else {
        c.set(me.clone(), "t_exit", N(100.0))?;
    }
    Ok(U)
}

// @as3 ported fe.World.showError | Rust implementation with shared game objects.
pub(super) fn world_show_error(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let arg_2 = c.coerce(args.get(1).cloned().unwrap_or(Null), "String");
    if (!(get_bool(c, &me, "errorShow")?) || !(get_bool(c, &me, "errorShowOpt")?)) {
        return Ok(U);
    }
    match (|| -> Result<()> {
        c.set(
            c.get(c.get(me.clone(), "verror")?, "info")?,
            "text",
            c.call(c.class("Res"), "pipText", vec![s("error")])?,
        )?;
        c.set(
            c.get(c.get(c.get(me.clone(), "verror")?, "butClose")?, "text")?,
            "text",
            c.call(c.class("Res"), "pipText", vec![s("err_close")])?,
        )?;
        c.set(
            c.get(c.get(c.get(me.clone(), "verror")?, "butForever")?, "text")?,
            "text",
            c.call(c.class("Res"), "pipText", vec![s("err_dont_show")])?,
        )?;
        c.set(
            c.get(c.get(c.get(me.clone(), "verror")?, "butCopy")?, "text")?,
            "text",
            c.call(c.class("Res"), "pipText", vec![s("err_copy_to_clipboard")])?,
        )?;
        Ok(())
    })() {
        Ok(()) => {}
        Err(Flow::Error(_)) => {}
        Err(other) => return Err(other),
    }
    c.set(
        c.get(c.get(me.clone(), "verror")?, "txt")?,
        "text",
        c.bin(
            "+",
            c.bin("+", c.get(arg_1.clone(), "message")?, s("\n")),
            c.call(arg_1.clone(), "getStackTrace", vec![])?,
        ),
    )?;
    {
        let receiver = c.get(c.get(me.clone(), "verror")?, "txt")?;
        let field = "text";
        let old = c.get(receiver.clone(), field)?;
        c.set(
            receiver,
            field,
            c.bin(
                "+",
                old,
                c.bin(
                    "+",
                    c.bin("+", s("\n"), s("gr_stage: ")),
                    c.get(me.clone(), "gr_stage")?,
                ),
            ),
        )?;
    }
    if !is_nullish(&arg_2) {
        {
            let receiver = c.get(c.get(me.clone(), "verror")?, "txt")?;
            let field = "text";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin("+", old, c.bin("+", s("\n"), arg_2.clone())),
            )?;
        }
    }
    c.set(c.get(me.clone(), "verror")?, "visible", B(true))?;
    Ok(U)
}

// @as3 ported fe.World.setLoadScreen | Rust implementation with shared game objects.
pub(super) fn world_set_load_screen(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(
        c.num(args.first().cloned().unwrap_or(N(-c.num(N(1.0))))),
    )));
    c.set(me.clone(), "loadScreen", arg_1.clone())?;
    c.call(
        c.get(c.get(c.get(me.clone(), "vwait")?, "story")?, "lmb")?,
        "stop",
        vec![],
    )?;
    c.set(
        c.get(c.get(c.get(me.clone(), "vwait")?, "story")?, "lmb")?,
        "visible",
        B(false),
    )?;
    c.set(
        c.get(me.clone(), "vgui")?,
        "visible",
        c.set(
            c.get(me.clone(), "vfon")?,
            "visible",
            c.set(
                c.get(me.clone(), "visual")?,
                "visible",
                c.set(c.get(me.clone(), "vscene")?, "visible", B(false))?,
            )?,
        )?,
    )?;
    c.set(c.get(me.clone(), "vwait")?, "visible", B(true))?;
    c.set(me.clone(), "catPause", B(false))?;
    c.set(
        c.get(c.get(me.clone(), "vwait")?, "progres")?,
        "text",
        c.call(c.class("Res"), "guiText", vec![s("loading")])?,
    )?;
    if (c.num(arg_1.clone()) < 0.0) {
        c.set(
            c.get(me.clone(), "vwait")?,
            "x",
            N(get_num(c, &c.get(me.clone(), "swfStage")?, "stageWidth")? / 2.0),
        )?;
        c.set(
            c.get(me.clone(), "vwait")?,
            "y",
            N(get_num(c, &c.get(me.clone(), "swfStage")?, "stageHeight")? / 2.0),
        )?;
        c.call(
            c.get(c.get(me.clone(), "vwait")?, "skill")?,
            "gotoAndStop",
            vec![N((c.num(c.bin(
                "+",
                N(c.random()
                    * get_num(
                        c,
                        &c.get(c.get(me.clone(), "vwait")?, "skill")?,
                        "totalFrames",
                    )?),
                N(1.0),
            )))
            .floor())],
        )?;
        c.set(
            c.get(c.get(me.clone(), "vwait")?, "skill")?,
            "visible",
            c.set(
                c.get(c.get(me.clone(), "vwait")?, "progres")?,
                "visible",
                B(true),
            )?,
        )?;
        c.set(
            c.get(c.get(me.clone(), "vwait")?, "story")?,
            "visible",
            B(false),
        )?;
        c.set(me.clone(), "clickReq", N(0.0))?;
    } else {
        c.set(
            c.get(me.clone(), "vwait")?,
            "x",
            c.set(c.get(me.clone(), "vwait")?, "y", N(0.0))?,
        )?;
        c.set(
            c.get(c.get(me.clone(), "vwait")?, "story")?,
            "visible",
            B(true),
        )?;
        c.set(
            c.get(c.get(me.clone(), "vwait")?, "skill")?,
            "visible",
            c.set(
                c.get(c.get(me.clone(), "vwait")?, "progres")?,
                "visible",
                B(false),
            )?,
        )?;
        if c.equal(arg_1.clone(), N(0.0)) {
            c.set(
                c.get(c.get(c.get(me.clone(), "vwait")?, "story")?, "txt")?,
                "htmlText",
                c.bin(
                    "+",
                    c.bin(
                        "+",
                        s("<i>"),
                        c.call(c.class("Res"), "guiText", vec![s("story")])?,
                    ),
                    s("</i>"),
                ),
            )?;
        } else {
            c.set(
                c.get(c.get(c.get(me.clone(), "vwait")?, "story")?, "txt")?,
                "htmlText",
                c.bin(
                    "+",
                    c.bin("+", c.bin("+", s("<i>"), s("История")), arg_1.clone()),
                    s("</i>"),
                ),
            )?;
        }
        c.set(me.clone(), "clickReq", N(1.0))?;
    }
    c.set(c.get(me.clone(), "vwait")?, "cacheAsBitmap", B(false))?;
    c.set(c.get(me.clone(), "vwait")?, "cacheAsBitmap", B(true))?;
    Ok(U)
}
