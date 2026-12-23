use super::*;

// @as3 ported fe.inter.GUI.GUI | Rust implementation with shared game objects.
pub(super) fn gui_gui(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let mut value_2 = U;
    c.set(me.clone(), "vis", arg_1.clone())?;
    c.set(
        c.get(me.clone(), "vis")?,
        "mouseChildren",
        c.set(c.get(me.clone(), "vis")?, "mouseEnabled", B(false))?,
    )?;
    let style = c.get(me.clone(), "style")?;
    let attributes = c.get(me.clone(), "styleObj")?;
    for (selector, color) in [
        (".r", "#00FF99"),
        (".r0", "#999999"),
        (".r1", "#00FFFF"),
        (".r2", "#FFFF00"),
        (".r3", "#FF9900"),
        (".r4", "#FC7FED"),
        (".r5", "#FF3333"),
        (".r6", "#BB99FF"),
        (".r7", "#C4926C"),
        (".r8", "#98BD34"),
        (".r9", "#7777FF"),
        (".warn", "#FF3333"),
        (".crim", "#FF236A"),
        (".yel", "#FFFF00"),
    ] {
        if selector == ".yel" {
            c.set(attributes.clone(), "fontWeight", s("bold"))?;
        }
        c.set(attributes.clone(), "color", s(color))?;
        c.call(
            style.clone(),
            "setStyle",
            vec![s(selector), attributes.clone()],
        )?;
    }
    c.set(
        c.get(c.get(me.clone(), "vis")?, "toptext")?,
        "visible",
        B(false),
    )?;
    c.call(
        c.class("PipPage"),
        "setStyle",
        vec![c.get(c.get(c.get(me.clone(), "vis")?, "toptext")?, "txt")?],
    )?;
    c.set(
        me.clone(),
        "info",
        c.cast(
            c.call(
                c.get(c.get(me.clone(), "vis")?, "info")?,
                "getChildByName",
                vec![s("infoText")],
            )?,
            "TextField",
            false,
        ),
    )?;
    c.set(c.get(me.clone(), "info")?, "text", s(""))?;
    c.set(
        c.get(me.clone(), "info")?,
        "autoSize",
        c.get(c.class("TextFieldAutoSize"), "RIGHT")?,
    )?;
    c.set(c.get(me.clone(), "info")?, "multiline", B(true))?;
    c.set(
        c.get(me.clone(), "info")?,
        "styleSheet",
        c.get(me.clone(), "style")?,
    )?;
    c.set(
        c.get(c.get(c.get(me.clone(), "vis")?, "odBar")?, "bar")?,
        "cacheAsBitmap",
        c.set(
            c.get(c.get(c.get(me.clone(), "vis")?, "odBar")?, "bar2")?,
            "cacheAsBitmap",
            c.set(
                c.get(c.get(c.get(me.clone(), "vis")?, "odBar")?, "maska")?,
                "cacheAsBitmap",
                c.set(
                    c.get(c.get(c.get(me.clone(), "vis")?, "odBar")?, "maska2")?,
                    "cacheAsBitmap",
                    B(true),
                )?,
            )?,
        )?,
    )?;
    c.set(
        c.get(c.get(c.get(me.clone(), "vis")?, "odBar")?, "bar")?,
        "mask",
        c.get(c.get(c.get(me.clone(), "vis")?, "odBar")?, "maska")?,
    )?;
    c.set(
        c.get(c.get(c.get(me.clone(), "vis")?, "odBar")?, "bar2")?,
        "mask",
        c.get(c.get(c.get(me.clone(), "vis")?, "odBar")?, "maska2")?,
    )?;
    c.call(me.clone(), "setSats", vec![B(false)])?;
    c.set(
        me.clone(),
        "weapon",
        c.cast(
            c.call(
                c.get(c.get(me.clone(), "vis")?, "textWeapon")?,
                "getChildByName",
                vec![s("weapon")],
            )?,
            "TextField",
            false,
        ),
    )?;
    c.set(
        c.get(me.clone(), "weapon")?,
        "styleSheet",
        c.get(me.clone(), "style")?,
    )?;
    c.set(
        me.clone(),
        "holder",
        c.cast(
            c.call(
                c.get(c.get(me.clone(), "vis")?, "textWeapon")?,
                "getChildByName",
                vec![s("holder")],
            )?,
            "TextField",
            false,
        ),
    )?;
    c.set(
        c.get(me.clone(), "holder")?,
        "styleSheet",
        c.get(me.clone(), "style")?,
    )?;
    c.set(
        me.clone(),
        "ammo",
        c.cast(
            c.call(
                c.get(c.get(me.clone(), "vis")?, "textWeapon")?,
                "getChildByName",
                vec![s("ammo")],
            )?,
            "TextField",
            false,
        ),
    )?;
    c.set(
        me.clone(),
        "celobj",
        c.cast(
            c.call(
                c.get(me.clone(), "vis")?,
                "getChildByName",
                vec![s("celObj")],
            )?,
            "TextField",
            false,
        ),
    )?;
    c.set(
        c.get(me.clone(), "celobj")?,
        "autoSize",
        c.get(c.class("TextFieldAutoSize"), "CENTER")?,
    )?;
    c.set(
        c.get(me.clone(), "celobj")?,
        "styleSheet",
        c.get(me.clone(), "style")?,
    )?;
    c.set(
        me.clone(),
        "item",
        c.cast(
            c.call(
                c.get(c.get(me.clone(), "vis")?, "textItem")?,
                "getChildByName",
                vec![s("kolItem")],
            )?,
            "TextField",
            false,
        ),
    )?;
    c.set(
        me.clone(),
        "mana",
        c.cast(
            c.call(
                c.get(c.get(me.clone(), "vis")?, "textMana")?,
                "getChildByName",
                vec![s("mana")],
            )?,
            "TextField",
            false,
        ),
    )?;
    c.set(
        me.clone(),
        "hp",
        c.cast(
            c.call(c.get(me.clone(), "vis")?, "getChildByName", vec![s("hp")])?,
            "TextField",
            false,
        ),
    )?;
    c.set(
        me.clone(),
        "vitem",
        c.cast(
            c.call(
                c.get(me.clone(), "vis")?,
                "getChildByName",
                vec![s("vItem")],
            )?,
            "MovieClip",
            false,
        ),
    )?;
    c.set(
        me.clone(),
        "mess",
        c.cast(
            c.call(c.get(me.clone(), "vis")?, "getChildByName", vec![s("mess")])?,
            "MovieClip",
            false,
        ),
    )?;
    c.set(
        me.clone(),
        "dial",
        c.cast(
            c.call(c.get(me.clone(), "vis")?, "getChildByName", vec![s("dial")])?,
            "MovieClip",
            false,
        ),
    )?;
    c.set(
        me.clone(),
        "inform",
        c.cast(
            c.call(
                c.get(me.clone(), "vis")?,
                "getChildByName",
                vec![s("inform")],
            )?,
            "MovieClip",
            false,
        ),
    )?;
    c.set(
        me.clone(),
        "imp",
        c.cast(
            c.call(c.get(me.clone(), "vis")?, "getChildByName", vec![s("imp")])?,
            "MovieClip",
            false,
        ),
    )?;
    c.set(
        me.clone(),
        "pet",
        c.cast(
            c.call(
                c.get(me.clone(), "vis")?,
                "getChildByName",
                vec![s("hpPet")],
            )?,
            "MovieClip",
            false,
        ),
    )?;
    c.set(
        me.clone(),
        "pr_bar",
        c.cast(
            c.call(
                c.get(me.clone(), "vis")?,
                "getChildByName",
                vec![s("pr_bar")],
            )?,
            "MovieClip",
            false,
        ),
    )?;
    c.set(
        me.clone(),
        "levit_poss",
        c.cast(
            c.call(
                c.get(me.clone(), "vis")?,
                "getChildByName",
                vec![s("levit_poss")],
            )?,
            "MovieClip",
            false,
        ),
    )?;
    c.set(
        me.clone(),
        "tharrow",
        c.cast(
            c.call(
                c.get(me.clone(), "vis")?,
                "getChildByName",
                vec![s("tharrow")],
            )?,
            "MovieClip",
            false,
        ),
    )?;
    c.call(
        c.get(c.get(me.clone(), "vis")?, "portCel")?,
        "gotoAndStop",
        vec![N(1.0)],
    )?;
    c.set(
        c.get(c.get(me.clone(), "vis")?, "portCel")?,
        "visible",
        B(false),
    )?;
    for (field, key) in [
        ("txtTele", "tele"),
        ("txtOpen", "open"),
        ("txtSoft", "soft"),
        ("txtHard", "hard"),
        ("txtVeryHard", "veryhard"),
        ("txtUnreal", "unreal"),
        ("txtUndef0", "undef0"),
        ("txtUndef1", "undef1"),
        ("txtUndef2", "undef2"),
        ("txtClose", "close"),
        ("txtUnlock", "unlock"),
        ("txtRemine", "remine"),
        ("txtUse", "use"),
        ("txtLock", "lock"),
        ("txtZhopa", "zhopa"),
        ("txtEmpty", "empty"),
        ("txtDrop", "drop"),
        ("txtHold", "hold"),
        ("txtHeavy", "heavy"),
        ("txtMagia", "magia"),
        ("txtArmorMana", "armormana"),
        ("txtChance", "chance"),
        ("txtMagiaOver", "magiaover"),
        ("txtH2o", "h2o"),
        ("txtH2oOver", "h2over"),
        ("txtStam", "stam"),
    ] {
        let label = c.call(c.class("Res"), "guiText", vec![s(key)])?;
        c.set(me.clone(), field, label)?;
    }
    c.set(
        me.clone(),
        "txtOd",
        c.call(c.class("Res"), "pipText", vec![s("ap")])?,
    )?;
    c.set(
        c.get(c.get(c.get(me.clone(), "vis")?, "odBar")?, "txt")?,
        "text",
        c.get(me.clone(), "txtOd")?,
    )?;
    c.set(
        c.get(c.get(me.clone(), "vis")?, "selector")?,
        "visible",
        B(false),
    )?;
    c.set(
        c.get(c.get(me.clone(), "vis")?, "fav")?,
        "visible",
        B(false),
    )?;
    c.set(
        c.get(c.get(me.clone(), "vis")?, "status")?,
        "visible",
        B(false),
    )?;
    c.set(
        c.get(c.get(me.clone(), "vis")?, "hpbarboss")?,
        "visible",
        B(false),
    )?;
    c.set(c.get(me.clone(), "mess")?, "alpha", N(0.0))?;
    c.set(c.get(me.clone(), "mess")?, "visible", B(false))?;
    c.set(
        c.get(c.get(me.clone(), "mess")?, "mess")?,
        "styleSheet",
        c.get(me.clone(), "style")?,
    )?;
    c.set(
        c.get(c.get(me.clone(), "mess")?, "mess")?,
        "autoSize",
        c.get(c.class("TextFieldAutoSize"), "CENTER")?,
    )?;
    c.set(c.get(me.clone(), "dial")?, "visible", B(false))?;
    c.set(c.get(me.clone(), "inform")?, "visible", B(false))?;
    c.set(c.get(me.clone(), "imp")?, "visible", B(false))?;
    c.set(c.get(me.clone(), "levit_poss")?, "visible", B(false))?;
    c.set(c.get(me.clone(), "tharrow")?, "visible", B(false))?;
    c.set(
        c.get(c.get(me.clone(), "dial")?, "txt")?,
        "styleSheet",
        c.get(me.clone(), "style")?,
    )?;
    c.set(
        c.get(c.get(me.clone(), "inform")?, "txt")?,
        "styleSheet",
        c.get(me.clone(), "style")?,
    )?;
    c.set(
        c.get(c.get(me.clone(), "imp")?, "txt")?,
        "styleSheet",
        c.get(me.clone(), "style")?,
    )?;
    c.set(me.clone(), "veff", c.array(vec![]))?;
    value_2 = N(0.0);
    while c.truth(c.bin("<", value_2.clone(), c.get(me.clone(), "kolEff")?)) {
        c.tick()?;
        c.set(
            c.get(me.clone(), "veff")?,
            &c.text(value_2.clone()),
            c.get(
                c.get(me.clone(), "vis")?,
                &c.text(c.bin("+", s("eff"), value_2.clone())),
            )?,
        )?;
        value_2 = c.bin("+", value_2.clone(), N(1.0));
    }
    c.set(
        me.clone(),
        "informScript",
        c.create(
            "Script",
            vec![c.create("XML", vec![s("<scr act=\"inform\" val=\"id\"/>")])?],
        )?,
    )?;
    c.set(
        me.clone(),
        "dialScript",
        c.create(
            "Script",
            vec![c.create("XML", vec![s("<scr act=\"dialog\" val=\"id\"/>")])?],
        )?,
    )?;
    c.call(
        c.get(c.get(c.get(me.clone(), "vis")?, "inform")?, "but0")?,
        "addEventListener",
        vec![
            c.get(c.class("MouseEvent"), "MOUSE_DOWN")?,
            c.get(me.clone(), "showHelp")?,
        ],
    )?;
    c.set(
        c.get(
            c.get(c.get(c.get(me.clone(), "vis")?, "inform")?, "but0")?,
            "text",
        )?,
        "text",
        c.call(c.class("Res"), "guiText", vec![s("help")])?,
    )?;
    c.set(
        c.get(c.get(me.clone(), "vis")?, "blood")?,
        "visible",
        B(false),
    )?;
    c.call(c.get(c.get(me.clone(), "vis")?, "blood")?, "stop", vec![])?;
    Ok(U)
}

// @as3 ported fe.inter.GUI.showSelector | Rust implementation with shared game objects.
pub(super) fn gui_show_selector(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(
        c.num(args.first().cloned().unwrap_or(N(0.0))),
    )));
    let arg_2 = N(f64::from(to_i32(
        c.num(args.get(1).cloned().unwrap_or(N(0.0))),
    )));
    let mut value_4 = U;
    let mut value_5 = U;
    let mut value_6 = Null;
    let mut value_7 = Null;
    let mut value_3 = U;
    if !c.equal(arg_1.clone(), N(0.0)) {
        c.set(me.clone(), "t_sel", N(60.0))?;
    }
    if get_bool(c, &c.get(c.get(me.clone(), "vis")?, "selector")?, "visible")? {
        {
            let receiver = me.clone();
            let field = "wSelN";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("+", old, arg_1.clone()))?;
        }
        if (get_num(c, &me, "wSelN")? < 0.0) {
            {
                let receiver = me.clone();
                let field = "wSelN";
                let old = c.get(receiver.clone(), field)?;
                c.set(
                    receiver,
                    field,
                    c.bin("+", old, c.get(c.get(me.clone(), "arr")?, "length")?),
                )?;
            }
        }
        if c.truth(c.bin(
            ">=",
            c.get(me.clone(), "wSelN")?,
            c.get(c.get(me.clone(), "arr")?, "length")?,
        )) {
            {
                let receiver = me.clone();
                let field = "wSelN";
                let old = c.get(receiver.clone(), field)?;
                c.set(
                    receiver,
                    field,
                    c.bin("-", old, c.get(c.get(me.clone(), "arr")?, "length")?),
                )?;
            }
        }
        c.call(me.clone(), "setSelector", vec![])?;
        return Ok(U);
    }
    c.set(me.clone(), "selMode", arg_2.clone())?;
    c.set(me.clone(), "wSelN", N(0.0))?;
    value_3 = c.get(c.get(c.class("World"), "w")?, "invent")?;
    c.call(value_3.clone(), "getKolAmmos", vec![])?;
    c.set(me.clone(), "arr", c.array(vec![]))?;
    c.set(me.clone(), "arrfav", c.array(vec![]))?;
    if c.equal(arg_2.clone(), N(0.0)) {
        for item in c.items(c.get(value_3.clone(), "weapons")?, true)? {
            value_4 = c.coerce(item, "*");
            if c.truth(c.cast(value_4.clone(), "Weapon", true)) {
                value_6 = c.cast(value_4.clone(), "Weapon", false);
                value_7 = c.object(&[
                    ("id", c.get(value_6.clone(), "id")?),
                    ("nazv", c.get(value_6.clone(), "nazv")?),
                    ("skill", c.get(value_6.clone(), "skill")?),
                    ("sort1", c.get(value_6.clone(), "skill")?),
                    ("sort2", c.get(value_6.clone(), "lvl")?),
                ]);
                if get_bool(
                    c,
                    &c.get(value_3.clone(), "favIds")?,
                    &c.text(c.get(value_6.clone(), "id")?),
                )? {
                    c.set(
                        value_7.clone(),
                        "fav",
                        c.get(
                            c.get(value_3.clone(), "favIds")?,
                            &c.text(c.get(value_6.clone(), "id")?),
                        )?,
                    )?;
                }
                if (get_num(c, &value_6, "tip")? < 4.0) {
                    c.set(
                        value_7.clone(),
                        "hp",
                        c.bin(
                            "+",
                            c.call(
                                c.class("Math"),
                                "round",
                                vec![N((get_num(c, &value_6, "hp")?
                                    / get_num(c, &value_6, "maxhp")?)
                                    * 100.0)],
                            )?,
                            s("%"),
                        ),
                    )?;
                }
                if (!c.equal(c.get(value_6.clone(), "ammo")?, s(""))
                    && !is_nullish(&c.get(value_6.clone(), "ammo")?))
                {
                    if !is_nullish(&c.get(
                        c.get(value_3.clone(), "ammos")?,
                        &c.text(c.get(value_6.clone(), "ammoBase")?),
                    )?) {
                        c.set(
                            value_7.clone(),
                            "ammo",
                            c.bin(
                                "+",
                                c.get(
                                    c.get(value_3.clone(), "ammos")?,
                                    &c.text(c.get(value_6.clone(), "ammoBase")?),
                                )?,
                                c.get(value_6.clone(), "hold")?,
                            ),
                        )?;
                    } else {
                        if !is_nullish(&c.get(
                            c.get(value_3.clone(), "items")?,
                            &c.text(c.get(value_6.clone(), "ammo")?),
                        )?) {
                            c.set(
                                value_7.clone(),
                                "ammo",
                                c.bin(
                                    "+",
                                    c.get(
                                        c.get(
                                            c.get(value_3.clone(), "items")?,
                                            &c.text(c.get(value_6.clone(), "ammo")?),
                                        )?,
                                        "kol",
                                    )?,
                                    c.get(value_6.clone(), "hold")?,
                                ),
                            )?;
                        }
                    }
                    if !c.equal(c.get(value_6.clone(), "ammoBase")?, s("")) {
                        c.set(
                            value_7.clone(),
                            "ammotip",
                            if !c.equal(c.get(value_6.clone(), "tip")?, N(4.0)) {
                                c.get(
                                    c.get(
                                        c.get(value_3.clone(), "items")?,
                                        &c.text(c.get(value_6.clone(), "ammoBase")?),
                                    )?,
                                    "nazv",
                                )?
                            } else {
                                s("")
                            },
                        )?;
                    }
                }
                if (get_num(c, &value_7, "fav")? > 0.0) {
                    c.set(
                        c.get(me.clone(), "arrfav")?,
                        &c.text(c.get(value_7.clone(), "fav")?),
                        value_7.clone(),
                    )?;
                }
                if !((c.equal(c.get(value_6.clone(), "respect")?, N(1.0))
                    || c.equal(c.get(value_6.clone(), "respect")?, N(3.0)))
                    || get_bool(c, &value_6, "spell")?)
                {
                    if !((c.num(c.call(value_6.clone(), "avail", vec![])?) <= 0.0)
                        && !c.equal(
                            value_6.clone(),
                            c.get(c.get(me.clone(), "gg")?, "currentWeapon")?,
                        ))
                    {
                        if !(get_bool(c, &value_6, "alicorn")?
                            && !(get_bool(c, &c.get(c.class("World"), "w")?, "alicorn")?))
                        {
                            c.call(c.get(me.clone(), "arr")?, "push", vec![value_7.clone()])?;
                        }
                    }
                }
            }
        }
        if (get_num(c, &c.get(me.clone(), "arr")?, "length")? > 1.0) {
            c.call(
                c.get(me.clone(), "arr")?,
                "sortOn",
                vec![
                    c.array(vec![s("sort1"), s("sort2")]),
                    c.array(vec![
                        c.get(c.class("Array"), "NUMERIC")?,
                        c.get(c.class("Array"), "NUMERIC")?,
                    ]),
                ],
            )?;
        }
        for item in c.items(c.get(me.clone(), "arr")?, false)? {
            value_5 = c.coerce(item, "*");
            if (get_bool(c, &c.get(me.clone(), "gg")?, "currentWeapon")?
                && c.equal(
                    c.get(
                        c.get(c.get(me.clone(), "arr")?, &c.text(value_5.clone()))?,
                        "id",
                    )?,
                    c.get(c.get(c.get(me.clone(), "gg")?, "currentWeapon")?, "id")?,
                ))
            {
                c.set(me.clone(), "wSelN", value_5.clone())?;
            }
        }
        value_5 = N(1.0);
        let mut first_iteration = true;
        loop {
            if !first_iteration {
                let _ = {
                    let old = value_5.clone();
                    value_5 = c.coerce(c.bin("+", old.clone(), N(1.)), "*");
                    old
                };
            }
            first_iteration = false;
            if !c.truth(c.bin(
                "<=",
                value_5.clone(),
                c.bin(
                    "+",
                    N(get_num(c, &c.class("World"), "kolHK")? * 2.0),
                    N(7.0),
                ),
            )) {
                break;
            }
            c.tick()?;
            if c.equal(
                value_5.clone(),
                c.bin(
                    "+",
                    N(get_num(c, &c.class("World"), "kolHK")? * 2.0),
                    N(5.0),
                ),
            ) {
                if !(get_bool(c, &c.get(me.clone(), "gg")?, "throwWeapon")?) {
                    continue;
                }
                value_6 = c.get(c.get(me.clone(), "gg")?, "throwWeapon")?;
                value_7 = c.object(&[
                    ("id", c.get(value_6.clone(), "id")?),
                    ("nazv", c.get(value_6.clone(), "nazv")?),
                    ("skill", c.get(value_6.clone(), "skill")?),
                    ("fav", value_5.clone()),
                ]);
                if !c.equal(c.get(value_6.clone(), "ammo")?, s("")) {
                    c.set(
                        value_7.clone(),
                        "ammo",
                        c.get(
                            c.get(
                                c.get(value_3.clone(), "items")?,
                                &c.text(c.get(value_6.clone(), "ammo")?),
                            )?,
                            "kol",
                        )?,
                    )?;
                }
            } else {
                if c.equal(
                    value_5.clone(),
                    c.bin(
                        "+",
                        N(get_num(c, &c.class("World"), "kolHK")? * 2.0),
                        N(6.0),
                    ),
                ) {
                    if !(get_bool(c, &c.get(me.clone(), "gg")?, "magicWeapon")?) {
                        continue;
                    }
                    value_6 = c.get(c.get(me.clone(), "gg")?, "magicWeapon")?;
                    value_7 = c.object(&[
                        ("id", c.get(value_6.clone(), "id")?),
                        ("nazv", c.get(value_6.clone(), "nazv")?),
                        ("skill", c.get(value_6.clone(), "skill")?),
                        ("fav", value_5.clone()),
                    ]);
                    if !c.equal(c.get(value_6.clone(), "ammo")?, s("")) {
                        c.set(
                            value_7.clone(),
                            "ammo",
                            c.get(
                                c.get(
                                    c.get(value_3.clone(), "items")?,
                                    &c.text(c.get(value_6.clone(), "ammo")?),
                                )?,
                                "kol",
                            )?,
                        )?;
                    }
                } else {
                    if c.equal(
                        value_5.clone(),
                        c.bin(
                            "+",
                            N(get_num(c, &c.class("World"), "kolHK")? * 2.0),
                            N(7.0),
                        ),
                    ) {
                        if !(get_bool(c, &c.get(me.clone(), "gg")?, "currentSpell")?) {
                            continue;
                        }
                        value_7 = c.object(&[
                            (
                                "id",
                                c.get(c.get(c.get(me.clone(), "gg")?, "currentSpell")?, "id")?,
                            ),
                            (
                                "nazv",
                                c.get(c.get(c.get(me.clone(), "gg")?, "currentSpell")?, "nazv")?,
                            ),
                            ("fav", value_5.clone()),
                        ]);
                        if (get_num(
                            c,
                            &c.get(c.get(me.clone(), "gg")?, "currentSpell")?,
                            "t_culd",
                        )? > 0.0)
                        {
                            c.set(
                                value_7.clone(),
                                "ammo",
                                c.bin(
                                    "+",
                                    c.bin(
                                        "+",
                                        N((get_num(
                                            c,
                                            &c.get(c.get(me.clone(), "gg")?, "currentSpell")?,
                                            "t_culd",
                                        )? / get_num(c, &c.class("World"), "fps")?)
                                        .ceil()),
                                        s(" "),
                                    ),
                                    c.call(c.class("Res"), "guiText", vec![s("sec")])?,
                                ),
                            )?;
                        } else {
                            c.set(
                                value_7.clone(),
                                "ammo",
                                c.call(c.class("Res"), "guiText", vec![s("ready")])?,
                            )?;
                        }
                    } else {
                        if (get_bool(c, &c.get(me.clone(), "arrfav")?, &c.text(value_5.clone()))?
                            || is_nullish(
                                &c.get(c.get(value_3.clone(), "fav")?, &c.text(value_5.clone()))?,
                            ))
                        {
                            continue;
                        }
                        value_7 = c.object(&[
                            (
                                "id",
                                c.get(c.get(value_3.clone(), "fav")?, &c.text(value_5.clone()))?,
                            ),
                            ("fav", value_5.clone()),
                        ]);
                        c.set(
                            value_7.clone(),
                            "nazv",
                            c.call(
                                c.class("Res"),
                                "txt",
                                vec![s("i"), c.get(value_7.clone(), "id")?],
                            )?,
                        )?;
                        if !(c.truth(c.call(
                            c.class("Res"),
                            "istxt",
                            vec![s("i"), c.get(value_7.clone(), "id")?],
                        )?)) {
                            c.set(
                                value_7.clone(),
                                "nazv",
                                c.call(
                                    c.class("Res"),
                                    "txt",
                                    vec![s("a"), c.get(value_7.clone(), "id")?],
                                )?,
                            )?;
                        } else {
                            if !is_nullish(&c.get(
                                c.get(value_3.clone(), "items")?,
                                &c.text(c.get(value_7.clone(), "id")?),
                            )?) {
                                c.set(
                                    value_7.clone(),
                                    "ammo",
                                    c.get(
                                        c.get(
                                            c.get(value_3.clone(), "items")?,
                                            &c.text(c.get(value_7.clone(), "id")?),
                                        )?,
                                        "kol",
                                    )?,
                                )?;
                            } else {
                                if !is_nullish(&c.get(
                                    c.get(value_3.clone(), "items")?,
                                    &c.text(c.get(value_6.clone(), "ammoBase")?),
                                )?) {
                                    c.set(
                                        value_7.clone(),
                                        "ammo",
                                        c.get(
                                            c.get(
                                                c.get(value_3.clone(), "items")?,
                                                &c.text(c.get(value_6.clone(), "ammoBase")?),
                                            )?,
                                            "kol",
                                        )?,
                                    )?;
                                } else {
                                    c.set(
                                        value_7.clone(),
                                        "ammo",
                                        c.get(
                                            c.get(
                                                c.get(value_3.clone(), "items")?,
                                                &c.text(c.get(value_6.clone(), "ammo")?),
                                            )?,
                                            "kol",
                                        )?,
                                    )?;
                                }
                            }
                        }
                        if !is_nullish(&c.get(
                            c.get(value_3.clone(), "spells")?,
                            &c.text(c.get(value_7.clone(), "id")?),
                        )?) {
                            if (get_num(
                                c,
                                &c.get(
                                    c.get(value_3.clone(), "spells")?,
                                    &c.text(c.get(value_7.clone(), "id")?),
                                )?,
                                "t_culd",
                            )? > 0.0)
                            {
                                c.set(
                                    value_7.clone(),
                                    "ammo",
                                    c.bin(
                                        "+",
                                        c.bin(
                                            "+",
                                            N((get_num(
                                                c,
                                                &c.get(
                                                    c.get(value_3.clone(), "spells")?,
                                                    &c.text(c.get(value_7.clone(), "id")?),
                                                )?,
                                                "t_culd",
                                            )? / get_num(c, &c.class("World"), "fps")?)
                                            .ceil()),
                                            s(" "),
                                        ),
                                        c.call(c.class("Res"), "guiText", vec![s("sec")])?,
                                    ),
                                )?;
                            } else {
                                c.set(
                                    value_7.clone(),
                                    "ammo",
                                    c.call(c.class("Res"), "guiText", vec![s("ready")])?,
                                )?;
                            }
                        }
                    }
                }
            }
            c.set(
                c.get(me.clone(), "arrfav")?,
                &c.text(value_5.clone()),
                value_7.clone(),
            )?;
        }
        if ((get_num(c, &c.get(me.clone(), "arr")?, "length")? > 1.0)
            || c.equal(arg_1.clone(), N(0.0)))
        {
            if !c.equal(arg_1.clone(), N(0.0)) {
                c.set(me.clone(), "showFav", B(true))?;
                c.set(
                    c.get(c.get(me.clone(), "vis")?, "selector")?,
                    "visible",
                    B(true),
                )?;
                c.set(c.get(me.clone(), "gg")?, "visSel", B(true))?;
                c.call(me.clone(), "setSelector", vec![])?;
            }
            c.call(me.clone(), "setFavs", vec![])?;
            c.call(me.clone(), "setStatus", vec![])?;
        }
        c.call(
            c.get(c.get(me.clone(), "gg")?, "pers")?,
            "setPonpon",
            vec![c.get(c.get(c.get(me.clone(), "vis")?, "status")?, "pon")?],
        )?;
    } else {
        if (((((is_nullish(&c.get(c.get(me.clone(), "gg")?, "currentWeapon")?)
            || (get_num(
                c,
                &c.get(c.get(me.clone(), "gg")?, "currentWeapon")?,
                "holder",
            )? <= 0.0))
            || c.equal(
                c.get(
                    c.get(c.get(me.clone(), "gg")?, "currentWeapon")?,
                    "ammoBase",
                )?,
                s(""),
            ))
            || (get_num(
                c,
                &c.get(c.get(me.clone(), "gg")?, "currentWeapon")?,
                "recharg",
            )? > 0.0))
            || get_bool(
                c,
                &c.get(c.get(me.clone(), "gg")?, "currentWeapon")?,
                "alicorn",
            )?)
            || (get_num(c, &c.get(c.get(me.clone(), "gg")?, "currentWeapon")?, "tip")? >= 4.0))
        {
            return Ok(U);
        }
        for item in c.items(c.get(value_3.clone(), "items")?, true)? {
            value_4 = c.coerce(item, "*");
            if (c.truth(value_4.clone())
                && c.equal(
                    c.get(value_4.clone(), "base")?,
                    c.get(
                        c.get(c.get(me.clone(), "gg")?, "currentWeapon")?,
                        "ammoBase",
                    )?,
                ))
            {
                value_7 = c.object(&[
                    ("id", c.get(value_4.clone(), "id")?),
                    ("nazv", c.get(value_4.clone(), "nazv")?),
                    ("ammo", c.get(value_4.clone(), "kol")?),
                ]);
                c.call(c.get(me.clone(), "arr")?, "push", vec![value_7.clone()])?;
            }
        }
        if (get_num(c, &c.get(me.clone(), "arr")?, "length")? > 1.0) {
            for item in c.items(c.get(me.clone(), "arr")?, false)? {
                value_5 = c.coerce(item, "*");
                if c.equal(
                    c.get(c.get(c.get(me.clone(), "gg")?, "currentWeapon")?, "ammo")?,
                    c.get(
                        c.get(c.get(me.clone(), "arr")?, &c.text(value_5.clone()))?,
                        "id",
                    )?,
                ) {
                    c.set(me.clone(), "wSelN", value_5.clone())?;
                }
            }
            c.set(
                c.get(c.get(me.clone(), "vis")?, "selector")?,
                "visible",
                B(true),
            )?;
            c.set(c.get(me.clone(), "gg")?, "visSel", B(true))?;
            c.call(me.clone(), "setSelector", vec![])?;
        }
    }
    Ok(U)
}

// @as3 ported fe.inter.GUI.setCelObj | Rust implementation with shared game objects.
pub(super) fn gui_set_cel_obj(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut local_warn = U;
    let mut local_s = c.coerce(Null, "String");
    let mut local_perc = N(f64::NAN);
    let mut local_acts = c.coerce(Null, "String");
    c.set(
        me.clone(),
        "celObj",
        c.get(c.get(c.get(c.class("World"), "w")?, "loc")?, "celObj")?,
    )?;
    if !c.equal(c.get(me.clone(), "celObj")?, c.get(me.clone(), "prevObj")?) {
        if (((get_bool(c, &c.get(c.class("World"), "w")?, "shineObjs")?
            && get_bool(c, &me, "prevObj")?)
            && get_bool(c, &c.get(me.clone(), "prevObj")?, "vis")?)
            && c.equal(c.get(c.get(me.clone(), "prevObj")?, "levit")?, N(0.0)))
        {
            c.set(
                c.get(c.get(c.get(me.clone(), "prevObj")?, "vis")?, "transform")?,
                "colorTransform",
                c.get(c.get(me.clone(), "prevObj")?, "cTransform")?,
            )?;
        }
    }
    local_warn = s("r");
    c.set(c.get(me.clone(), "levit_poss")?, "visible", B(false))?;
    if get_bool(c, &c.get(c.get(c.class("World"), "w")?, "pip")?, "active")? {
        return Ok(U);
    }
    c.set(c.get(me.clone(), "pr_bar")?, "visible", B(false))?;
    if get_bool(c, &c.get(me.clone(), "gg")?, "teleObj")? {
        c.call(c.get(c.class("World"), "w")?, "cur", vec![s("action")])?;
        c.set(c.get(me.clone(), "celobj")?, "visible", B(true))?;
        if (get_num(c, &c.get(c.get(me.clone(), "gg")?, "teleObj")?, "warn")? > 0.0) {
            local_warn = s("warn");
        }
        local_s = c.coerce(
            c.bin(
                "+",
                c.bin(
                    "+",
                    c.bin(
                        "+",
                        c.bin("+", s("<span class = '"), local_warn.clone()),
                        s("'>"),
                    ),
                    c.get(c.get(c.get(me.clone(), "gg")?, "teleObj")?, "nazv")?,
                ),
                s("</span>"),
            ),
            "String",
        );
        if get_bool(c, &c.get(c.class("World"), "w")?, "hintTele")? {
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
                                s("\n"),
                                c.call(
                                    c.get(c.get(c.class("World"), "w")?, "ctr")?,
                                    "retKey",
                                    vec![s("keyTele")],
                                )?,
                            ),
                            s(" - "),
                        ),
                        c.get(me.clone(), "txtDrop")?,
                    ),
                ),
                "String",
            );
        }
        c.set(c.get(me.clone(), "celobj")?, "text", local_s.clone())?;
        c.call(
            c.get(c.get(c.class("World"), "w")?, "cam")?,
            "setKoord",
            vec![
                c.get(me.clone(), "celobj")?,
                c.get(c.get(c.get(me.clone(), "gg")?, "teleObj")?, "X")?,
                c.get(c.get(c.get(me.clone(), "gg")?, "teleObj")?, "Y")?,
            ],
        )?;
    } else {
        if (!is_nullish(&c.get(c.get(me.clone(), "gg")?, "actionObj")?)
            && get_bool(c, &c.get(c.get(me.clone(), "gg")?, "actionObj")?, "owner")?)
        {
            c.call(c.get(c.class("World"), "w")?, "cur", vec![s("action")])?;
            match (|| -> Result<()> {
                c.set(c.get(me.clone(), "celobj")?, "visible", B(true))?;
                local_s = c.coerce(
                    c.get(
                        c.get(c.get(c.get(me.clone(), "gg")?, "actionObj")?, "owner")?,
                        "nazv",
                    )?,
                    "String",
                );
                local_perc = N((get_num(c, &c.get(me.clone(), "gg")?, "mt_action")?
                    - get_num(c, &c.get(me.clone(), "gg")?, "t_action")?)
                    / get_num(c, &c.get(me.clone(), "gg")?, "mt_action")?);
                if (c.num(local_perc.clone()) > 1.0) {
                    local_perc = N(1.0);
                }
                if (c.num(local_perc.clone()) < 0.0) {
                    local_perc = N(0.0);
                }
                c.set(c.get(me.clone(), "pr_bar")?, "visible", B(true))?;
                c.set(
                    c.get(c.get(me.clone(), "pr_bar")?, "pr")?,
                    "scaleX",
                    local_perc.clone(),
                )?;
                local_s = c.coerce(
                    c.bin(
                        "+",
                        local_s.clone(),
                        c.bin(
                            "+",
                            s("\n"),
                            c.get(c.get(c.get(me.clone(), "gg")?, "actionObj")?, "actionText")?,
                        ),
                    ),
                    "String",
                );
                c.set(c.get(me.clone(), "celobj")?, "text", local_s.clone())?;
                c.call(
                    c.get(c.get(c.class("World"), "w")?, "cam")?,
                    "setKoord",
                    vec![
                        c.get(me.clone(), "celobj")?,
                        c.get(
                            c.get(c.get(c.get(me.clone(), "gg")?, "actionObj")?, "owner")?,
                            "X",
                        )?,
                        c.get(
                            c.get(c.get(c.get(me.clone(), "gg")?, "actionObj")?, "owner")?,
                            "Y",
                        )?,
                    ],
                )?;
                c.call(
                    c.get(c.get(c.class("World"), "w")?, "cam")?,
                    "setKoord",
                    vec![
                        c.get(me.clone(), "pr_bar")?,
                        c.get(
                            c.get(c.get(c.get(me.clone(), "gg")?, "actionObj")?, "owner")?,
                            "X",
                        )?,
                        c.get(
                            c.get(c.get(c.get(me.clone(), "gg")?, "actionObj")?, "owner")?,
                            "Y",
                        )?,
                    ],
                )?;
                Ok(())
            })() {
                Ok(()) => {}
                Err(Flow::Error(_)) => {
                    c.set(c.get(me.clone(), "celobj")?, "visible", B(false))?;
                }
                Err(other) => return Err(other),
            }
        } else {
            if get_bool(c, &me, "celObj")? {
                if (get_num(c, &me, "t_show")? > 0.0) {
                    c.set(c.get(me.clone(), "celobj")?, "visible", B(false))?;
                    return Ok(U);
                }
                c.set(c.get(me.clone(), "celobj")?, "visible", B(true))?;
                if (get_num(c, &c.get(me.clone(), "celObj")?, "warn")? > 0.0) {
                    local_warn = s("warn");
                }
                local_s = c.coerce(
                    c.bin(
                        "+",
                        c.bin(
                            "+",
                            c.bin(
                                "+",
                                c.bin("+", s("<span class = '"), local_warn.clone()),
                                s("'>"),
                            ),
                            c.get(c.get(me.clone(), "celObj")?, "nazv")?,
                        ),
                        s("</span>"),
                    ),
                    "String",
                );
                if (get_bool(c, &c.get(me.clone(), "celObj")?, "inter")?
                    && !c.equal(
                        c.get(c.get(c.get(me.clone(), "celObj")?, "inter")?, "stateText")?,
                        s(""),
                    ))
                {
                    local_s = c.coerce(
                        c.bin(
                            "+",
                            local_s.clone(),
                            c.bin(
                                "+",
                                c.bin(
                                    "+",
                                    s(" ["),
                                    c.get(
                                        c.get(c.get(me.clone(), "celObj")?, "inter")?,
                                        "stateText",
                                    )?,
                                ),
                                s("]"),
                            ),
                        ),
                        "String",
                    );
                }
                if ((((!(get_bool(c, &c.get(c.get(c.class("World"), "w")?, "loc")?, "base")?)
                    && get_bool(c, &c.get(me.clone(), "celObj")?, "stay")?)
                    && get_bool(c, &c.get(me.clone(), "celObj")?, "levitPoss")?)
                    && c.truth(c.bin(
                        "<=",
                        c.get(c.get(c.get(c.class("World"), "w")?, "loc")?, "celDist")?,
                        c.get(c.get(c.get(c.class("World"), "w")?, "pers")?, "teleDist")?,
                    )))
                    && c.truth(c.bin(
                        "<=",
                        c.get(c.get(me.clone(), "celObj")?, "massa")?,
                        c.get(
                            c.get(c.get(c.class("World"), "w")?, "pers")?,
                            "maxTeleMassa",
                        )?,
                    )))
                {
                    if get_bool(c, &c.get(c.class("World"), "w")?, "hintTele")? {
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
                                            s("\n"),
                                            c.call(
                                                c.get(c.get(c.class("World"), "w")?, "ctr")?,
                                                "retKey",
                                                vec![s("keyTele")],
                                            )?,
                                        ),
                                        s(" - "),
                                    ),
                                    c.get(me.clone(), "txtTele")?,
                                ),
                            ),
                            "String",
                        );
                    }
                    if (get_bool(c, &c.get(c.class("World"), "w")?, "shineObjs")?
                        && get_bool(c, &c.get(me.clone(), "celObj")?, "vis")?)
                    {
                        c.set(
                            c.get(c.get(c.get(me.clone(), "celObj")?, "vis")?, "transform")?,
                            "colorTransform",
                            c.get(c.get(me.clone(), "gg")?, "shineTransform")?,
                        )?;
                    }
                    c.set(c.get(me.clone(), "levit_poss")?, "visible", B(true))?;
                    c.call(
                        c.get(c.get(c.class("World"), "w")?, "cam")?,
                        "setKoord",
                        vec![
                            c.get(me.clone(), "levit_poss")?,
                            c.get(c.get(me.clone(), "celObj")?, "X")?,
                            N(get_num(c, &c.get(me.clone(), "celObj")?, "Y")? - 5.0),
                        ],
                    )?;
                }
                if ((((get_bool(c, &c.get(me.clone(), "celObj")?, "inter")?
                    && get_bool(c, &c.get(c.get(me.clone(), "celObj")?, "inter")?, "active")?)
                    && get_bool(c, &c.get(c.get(me.clone(), "celObj")?, "inter")?, "action")?)
                    && c.truth(c.bin(
                        "<=",
                        c.get(c.get(c.get(c.class("World"), "w")?, "loc")?, "celDist")?,
                        c.get(c.get(c.class("World"), "w")?, "actionDist")?,
                    )))
                    && c.equal(
                        c.get(c.get(c.get(c.class("World"), "w")?, "gg")?, "rat")?,
                        N(0.0),
                    ))
                {
                    c.call(c.get(c.class("World"), "w")?, "cur", vec![s("action")])?;
                    if (((!(get_bool(c, &c.get(c.get(c.class("World"), "w")?, "loc")?, "base")?)
                        && ((get_num(
                            c,
                            &c.get(c.get(me.clone(), "celObj")?, "inter")?,
                            "mine",
                        )? > 0.0)
                            || (get_num(
                                c,
                                &c.get(c.get(me.clone(), "celObj")?, "inter")?,
                                "lock",
                            )? > 0.0)))
                        && !(get_bool(
                            c,
                            &c.get(c.get(me.clone(), "celObj")?, "inter")?,
                            "is_act",
                        )?))
                        || get_bool(
                            c,
                            &c.get(c.get(me.clone(), "celObj")?, "inter")?,
                            "t_action",
                        )?)
                    {
                        if (((((get_num(
                            c,
                            &c.get(c.get(me.clone(), "celObj")?, "inter")?,
                            "mine",
                        )? <= 0.0)
                            && (get_num(
                                c,
                                &c.get(c.get(me.clone(), "celObj")?, "inter")?,
                                "lock",
                            )? > 0.0))
                            && get_bool(
                                c,
                                &c.get(c.get(me.clone(), "celObj")?, "inter")?,
                                "lockKey",
                            )?)
                            && get_bool(
                                c,
                                &c.get(c.get(c.get(me.clone(), "gg")?, "invent")?, "items")?,
                                &c.text(c.get(
                                    c.get(c.get(me.clone(), "celObj")?, "inter")?,
                                    "lockKey",
                                )?),
                            )?)
                            && (get_num(
                                c,
                                &c.get(
                                    c.get(c.get(c.get(me.clone(), "gg")?, "invent")?, "items")?,
                                    &c.text(c.get(
                                        c.get(c.get(me.clone(), "celObj")?, "inter")?,
                                        "lockKey",
                                    )?),
                                )?,
                                "kol",
                            )? > 0.0))
                        {
                            local_s = c.coerce(c.bin("+", local_s.clone(), s("\n")), "String");
                            if get_bool(c, &c.get(c.class("World"), "w")?, "hintKeys")? {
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
                                                    c.call(
                                                        c.get(
                                                            c.get(c.class("World"), "w")?,
                                                            "ctr",
                                                        )?,
                                                        "retKey",
                                                        vec![s("keyAction")],
                                                    )?,
                                                    s(" ("),
                                                ),
                                                c.get(me.clone(), "txtHold")?,
                                            ),
                                            s(") - "),
                                        ),
                                    ),
                                    "String",
                                );
                            }
                            local_s = c.coerce(
                                c.bin(
                                    "+",
                                    local_s.clone(),
                                    c.call(c.class("Res"), "guiText", vec![s("usekey")])?,
                                ),
                                "String",
                            );
                        } else {
                            if ((((get_num(
                                c,
                                &c.get(c.get(me.clone(), "celObj")?, "inter")?,
                                "mine",
                            )? <= 0.0)
                                && (get_num(
                                    c,
                                    &c.get(c.get(me.clone(), "celObj")?, "inter")?,
                                    "lock",
                                )? > 0.0))
                                && get_bool(
                                    c,
                                    &c.get(c.get(me.clone(), "celObj")?, "inter")?,
                                    "lockKey",
                                )?)
                                && c.equal(
                                    c.get(
                                        c.get(c.get(me.clone(), "celObj")?, "inter")?,
                                        "lockTip",
                                    )?,
                                    N(0.0),
                                ))
                            {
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
                                                    c.bin(
                                                        "+",
                                                        s("\n(<span class = 'r5'>"),
                                                        c.call(
                                                            c.class("Res"),
                                                            "guiText",
                                                            vec![s("required")],
                                                        )?,
                                                    ),
                                                    s(" "),
                                                ),
                                                c.call(
                                                    c.class("Res"),
                                                    "txt",
                                                    vec![
                                                        s("i"),
                                                        c.get(
                                                            c.get(
                                                                c.get(me.clone(), "celObj")?,
                                                                "inter",
                                                            )?,
                                                            "lockKey",
                                                        )?,
                                                    ],
                                                )?,
                                            ),
                                            s("</span>)"),
                                        ),
                                    ),
                                    "String",
                                );
                            } else {
                                if (get_num(
                                    c,
                                    &c.get(c.get(me.clone(), "celObj")?, "inter")?,
                                    "lock",
                                )? < 100.0)
                                {
                                    if ((c.equal(
                                        c.get(
                                            c.get(c.get(me.clone(), "celObj")?, "inter")?,
                                            "mine",
                                        )?,
                                        N(0.0),
                                    ) && (get_num(
                                        c,
                                        &c.get(c.get(me.clone(), "celObj")?, "inter")?,
                                        "lock",
                                    )? > 0.0))
                                        && c.equal(
                                            c.get(
                                                c.get(c.get(me.clone(), "celObj")?, "inter")?,
                                                "lockTip",
                                            )?,
                                            N(0.0),
                                        ))
                                    {
                                        local_s = c.coerce(
                                            c.bin(
                                                "+",
                                                local_s.clone(),
                                                c.bin(
                                                    "+",
                                                    c.bin(
                                                        "+",
                                                        s("\n(<span class = 'r3'>"),
                                                        c.get(me.clone(), "txtUndef0")?,
                                                    ),
                                                    s("</span>)"),
                                                ),
                                            ),
                                            "String",
                                        );
                                    } else {
                                        if !c.equal(
                                            c.get(
                                                c.get(c.get(me.clone(), "celObj")?, "inter")?,
                                                "actionText",
                                            )?,
                                            s(""),
                                        ) {
                                            local_acts = s("\n");
                                            if get_bool(
                                                c,
                                                &c.get(c.class("World"), "w")?,
                                                "hintKeys",
                                            )? {
                                                local_acts = c.coerce(
                                                    c.bin(
                                                        "+",
                                                        local_acts.clone(),
                                                        c.bin(
                                                            "+",
                                                            c.bin(
                                                                "+",
                                                                c.bin(
                                                                    "+",
                                                                    c.call(
                                                                        c.get(
                                                                            c.get(
                                                                                c.class("World"),
                                                                                "w",
                                                                            )?,
                                                                            "ctr",
                                                                        )?,
                                                                        "retKey",
                                                                        vec![s("keyAction")],
                                                                    )?,
                                                                    s(" ("),
                                                                ),
                                                                c.get(me.clone(), "txtHold")?,
                                                            ),
                                                            s(") - "),
                                                        ),
                                                    ),
                                                    "String",
                                                );
                                            }
                                            local_acts = c.coerce(
                                                c.bin(
                                                    "+",
                                                    local_acts.clone(),
                                                    c.get(
                                                        c.get(
                                                            c.get(me.clone(), "celObj")?,
                                                            "inter",
                                                        )?,
                                                        "actionText",
                                                    )?,
                                                ),
                                                "String",
                                            );
                                            if (get_num(
                                                c,
                                                &c.get(c.get(me.clone(), "celObj")?, "inter")?,
                                                "mine",
                                            )? > 0.0)
                                            {
                                                local_s = c.coerce(
                                                    c.bin(
                                                        "+",
                                                        local_s.clone(),
                                                        c.bin(
                                                            "+",
                                                            local_acts.clone(),
                                                            c.call(
                                                                me.clone(),
                                                                "dif",
                                                                vec![
                                                                    c.get(
                                                                        c.get(
                                                                            c.get(
                                                                                me.clone(),
                                                                                "celObj",
                                                                            )?,
                                                                            "inter",
                                                                        )?,
                                                                        "mine",
                                                                    )?,
                                                                    c.get(
                                                                        c.get(
                                                                            c.get(
                                                                                me.clone(),
                                                                                "celObj",
                                                                            )?,
                                                                            "inter",
                                                                        )?,
                                                                        "mineTip",
                                                                    )?,
                                                                ],
                                                            )?,
                                                        ),
                                                    ),
                                                    "String",
                                                );
                                            } else {
                                                if (get_num(
                                                    c,
                                                    &c.get(c.get(me.clone(), "celObj")?, "inter")?,
                                                    "lock",
                                                )? > 0.0)
                                                {
                                                    if (c.equal(
                                                        c.get(
                                                            c.get(
                                                                c.get(me.clone(), "celObj")?,
                                                                "inter",
                                                            )?,
                                                            "lockTip",
                                                        )?,
                                                        N(1.0),
                                                    ) || c.equal(
                                                        c.get(
                                                            c.get(
                                                                c.get(me.clone(), "celObj")?,
                                                                "inter",
                                                            )?,
                                                            "lockTip",
                                                        )?,
                                                        N(2.0),
                                                    )) {
                                                        if c.truth(c.bin(
                                                            "<",
                                                            c.call(
                                                                c.get(
                                                                    c.get(c.class("World"), "w")?,
                                                                    "pers",
                                                                )?,
                                                                "getLockMaster",
                                                                vec![c.get(
                                                                    c.get(
                                                                        c.get(
                                                                            me.clone(),
                                                                            "celObj",
                                                                        )?,
                                                                        "inter",
                                                                    )?,
                                                                    "lockTip",
                                                                )?],
                                                            )?,
                                                            c.get(
                                                                c.get(
                                                                    c.get(me.clone(), "celObj")?,
                                                                    "inter",
                                                                )?,
                                                                "lockLevel",
                                                            )?,
                                                        )) {
                                                            local_s=c.coerce(c.bin("+",local_s.clone(),c.bin("+",c.bin("+",s("\n(<span class = 'r3'>"),c.get(me.clone(),&c.text(c.bin("+",s("txtUndef"),c.get(c.get(c.get(me.clone(),"celObj")?,"inter")?,"lockTip")?)))?),s("</span>)"))),"String");
                                                        } else {
                                                            local_s=c.coerce(c.bin("+",local_s.clone(),c.bin("+",c.bin("+",local_acts.clone(),s("\n")),c.call(me.clone(),"diflock",vec![c.call(c.get(c.get(me.clone(),"celObj")?,"inter")?,"getChance",vec![N(get_num(c,&c.get(c.get(me.clone(),"celObj")?,"inter")?,"lock")?-c.num(c.call(c.get(c.get(c.class("World"),"w")?,"pers")?,"getLockTip",vec![c.get(c.get(c.get(me.clone(),"celObj")?,"inter")?,"lockTip")?])?))])?])?)),"String");
                                                        }
                                                    } else {
                                                        local_s = c.coerce(
                                                            c.bin(
                                                                "+",
                                                                local_s.clone(),
                                                                c.bin(
                                                                    "+",
                                                                    local_acts.clone(),
                                                                    c.call(
                                                                        me.clone(),
                                                                        "dif",
                                                                        vec![
                                                                            c.get(
                                                                                c.get(
                                                                                    c.get(
                                                                                        me.clone(),
                                                                                        "celObj",
                                                                                    )?,
                                                                                    "inter",
                                                                                )?,
                                                                                "lock",
                                                                            )?,
                                                                            c.get(
                                                                                c.get(
                                                                                    c.get(
                                                                                        me.clone(),
                                                                                        "celObj",
                                                                                    )?,
                                                                                    "inter",
                                                                                )?,
                                                                                "lockTip",
                                                                            )?,
                                                                        ],
                                                                    )?,
                                                                ),
                                                            ),
                                                            "String",
                                                        );
                                                    }
                                                } else {
                                                    local_s = c.coerce(
                                                        c.bin(
                                                            "+",
                                                            local_s.clone(),
                                                            local_acts.clone(),
                                                        ),
                                                        "String",
                                                    );
                                                }
                                            }
                                            if ((((c.equal(
                                                c.get(
                                                    c.get(c.get(me.clone(), "celObj")?, "inter")?,
                                                    "lockTip",
                                                )?,
                                                N(1.0),
                                            ) && (get_num(
                                                c,
                                                &c.get(c.get(me.clone(), "celObj")?, "inter")?,
                                                "lock",
                                            )? > 0.0))
                                                && c.equal(
                                                    c.get(
                                                        c.get(
                                                            c.get(me.clone(), "celObj")?,
                                                            "inter",
                                                        )?,
                                                        "mine",
                                                    )?,
                                                    N(0.0),
                                                ))
                                                && get_bool(
                                                    c,
                                                    &c.get(c.class("World"), "w")?,
                                                    "invent",
                                                )?)
                                                && (get_num(
                                                    c,
                                                    &c.get(
                                                        c.get(
                                                            c.get(c.class("World"), "w")?,
                                                            "invent",
                                                        )?,
                                                        "pin",
                                                    )?,
                                                    "kol",
                                                )? > 0.0))
                                            {
                                                local_s = c.coerce(
                                                    c.bin(
                                                        "+",
                                                        local_s.clone(),
                                                        c.bin(
                                                            "+",
                                                            c.bin(
                                                                "+",
                                                                s(" {<span class = 'r2'>"),
                                                                c.get(
                                                                    c.get(
                                                                        c.get(
                                                                            c.get(
                                                                                c.class("World"),
                                                                                "w",
                                                                            )?,
                                                                            "invent",
                                                                        )?,
                                                                        "pin",
                                                                    )?,
                                                                    "kol",
                                                                )?,
                                                            ),
                                                            s("</span>}"),
                                                        ),
                                                    ),
                                                    "String",
                                                );
                                            }
                                            if get_bool(
                                                c,
                                                &c.get(c.get(me.clone(), "celObj")?, "inter")?,
                                                "cons",
                                            )? {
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
                                                                    c.bin(
                                                                        "+",
                                                                        s("\n("),
                                                                        c.call(
                                                                            c.class("Res"),
                                                                            "guiText",
                                                                            vec![s("required")],
                                                                        )?,
                                                                    ),
                                                                    s(": "),
                                                                ),
                                                                c.call(
                                                                    c.class("Res"),
                                                                    "txt",
                                                                    vec![
                                                                        s("i"),
                                                                        c.get(
                                                                            c.get(
                                                                                c.get(
                                                                                    me.clone(),
                                                                                    "celObj",
                                                                                )?,
                                                                                "inter",
                                                                            )?,
                                                                            "cons",
                                                                        )?,
                                                                    ],
                                                                )?,
                                                            ),
                                                            s(")"),
                                                        ),
                                                    ),
                                                    "String",
                                                );
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        local_s = c.coerce(c.bin("+", local_s.clone(), s("\n")), "String");
                        if get_bool(c, &c.get(c.class("World"), "w")?, "hintKeys")? {
                            local_s = c.coerce(
                                c.bin(
                                    "+",
                                    local_s.clone(),
                                    c.bin(
                                        "+",
                                        c.call(
                                            c.get(c.get(c.class("World"), "w")?, "ctr")?,
                                            "retKey",
                                            vec![s("keyAction")],
                                        )?,
                                        s(" - "),
                                    ),
                                ),
                                "String",
                            );
                        }
                        local_s = c.coerce(
                            c.bin(
                                "+",
                                local_s.clone(),
                                c.get(c.get(c.get(me.clone(), "celObj")?, "inter")?, "actionText")?,
                            ),
                            "String",
                        );
                    }
                } else {
                    if (get_num(c, &c.get(me.clone(), "celObj")?, "warn")? > 0.0) {
                        c.call(c.get(c.class("World"), "w")?, "cur", vec![s("combat")])?;
                    } else {
                        c.call(c.get(c.class("World"), "w")?, "cur", vec![s("target")])?;
                    }
                }
                if (get_bool(c, &c.get(me.clone(), "celObj")?, "inter")?
                    && c.truth(c.bin(
                        "<=",
                        c.get(c.get(c.get(c.class("World"), "w")?, "loc")?, "celDist")?,
                        c.get(c.get(c.class("World"), "w")?, "actionDist")?,
                    )))
                {
                    local_acts = s("\n<span class = 'r3'>");
                    if get_bool(c, &c.get(c.class("World"), "w")?, "hintKeys")? {
                        local_acts = c.coerce(
                            c.bin(
                                "+",
                                local_acts.clone(),
                                c.bin(
                                    "+",
                                    c.call(
                                        c.get(c.get(c.class("World"), "w")?, "ctr")?,
                                        "retKey",
                                        vec![s("keyCrack")],
                                    )?,
                                    s(" - "),
                                ),
                            ),
                            "String",
                        );
                    }
                    if (c.equal(
                        c.get(c.get(c.get(me.clone(), "celObj")?, "inter")?, "mineTip")?,
                        N(6.0),
                    ) && (get_num(c, &c.get(c.get(me.clone(), "celObj")?, "inter")?, "mine")?
                        > 0.0))
                    {
                        local_s = c.coerce(
                            c.bin(
                                "+",
                                local_s.clone(),
                                c.bin(
                                    "+",
                                    c.bin(
                                        "+",
                                        local_acts.clone(),
                                        c.call(c.class("Res"), "guiText", vec![s("actalarm")])?,
                                    ),
                                    s("</span>"),
                                ),
                            ),
                            "String",
                        );
                    } else {
                        if (c.equal(
                            c.get(c.get(c.get(me.clone(), "celObj")?, "inter")?, "lockTip")?,
                            N(1.0),
                        ) && c.truth(c.call(
                            c.get(c.get(me.clone(), "celObj")?, "inter")?,
                            "needRuna",
                            vec![c.get(me.clone(), "gg")?],
                        )?)) {
                            local_s = c.coerce(
                                c.bin(
                                    "+",
                                    local_s.clone(),
                                    c.bin(
                                        "+",
                                        c.bin(
                                            "+",
                                            local_acts.clone(),
                                            c.call(c.class("Res"), "guiText", vec![s("runa")])?,
                                        ),
                                        s("</span>"),
                                    ),
                                ),
                                "String",
                            );
                        } else {
                            if (c.equal(
                                c.get(c.get(c.get(me.clone(), "celObj")?, "inter")?, "lockTip")?,
                                N(2.0),
                            ) && c.truth(c.call(
                                c.get(c.get(me.clone(), "celObj")?, "inter")?,
                                "needRuna",
                                vec![c.get(me.clone(), "gg")?],
                            )?)) {
                                local_s = c.coerce(
                                    c.bin(
                                        "+",
                                        local_s.clone(),
                                        c.bin(
                                            "+",
                                            c.bin(
                                                "+",
                                                local_acts.clone(),
                                                c.call(
                                                    c.class("Res"),
                                                    "guiText",
                                                    vec![s("reboot")],
                                                )?,
                                            ),
                                            s("</span>"),
                                        ),
                                    ),
                                    "String",
                                );
                            }
                        }
                    }
                }
                if ((((get_bool(c, &c.get(me.clone(), "gg")?, "showObsInd")?
                    && c.truth(c.cast(c.get(me.clone(), "celObj")?, "Unit", true)))
                    && !c.equal(
                        c.get(
                            c.cast(c.get(me.clone(), "celObj")?, "Unit", false),
                            "fraction",
                        )?,
                        c.get(c.class("Unit"), "F_PLAYER")?,
                    ))
                    && !(get_bool(
                        c,
                        &c.cast(c.get(me.clone(), "celObj")?, "Unit", false),
                        "doop",
                    )?))
                    && c.truth(c.bin(
                        ">",
                        c.get(
                            c.cast(c.get(me.clone(), "celObj")?, "Unit", false),
                            "observ",
                        )?,
                        c.bin("+", c.get(c.get(me.clone(), "gg")?, "sneak")?, N(1.0)),
                    )))
                {
                    local_s = c.coerce(
                        c.bin("+", local_s.clone(), s(" <span class = 'r1'>(ʘ)</span>")),
                        "String",
                    );
                }
                c.set(c.get(me.clone(), "celobj")?, "htmlText", local_s.clone())?;
                c.call(
                    c.get(c.get(c.class("World"), "w")?, "cam")?,
                    "setKoord",
                    vec![
                        c.get(me.clone(), "celobj")?,
                        c.get(c.get(me.clone(), "celObj")?, "X")?,
                        c.get(c.get(me.clone(), "celObj")?, "Y")?,
                    ],
                )?;
            } else {
                c.set(c.get(me.clone(), "celobj")?, "visible", B(false))?;
                c.call(c.get(c.class("World"), "w")?, "cur", vec![s("target")])?;
            }
        }
    }
    if get_bool(c, &c.get(me.clone(), "celobj")?, "visible")? {
        {
            let receiver = c.get(me.clone(), "celobj")?;
            let field = "x";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin(
                    "-",
                    old,
                    N(get_num(c, &c.get(me.clone(), "celobj")?, "width")? / 2.0),
                ),
            )?;
        }
        if c.truth(c.bin(
            ">",
            c.get(c.get(me.clone(), "celobj")?, "y")?,
            N(
                ((get_num(c, &c.get(c.get(c.class("World"), "w")?, "cam")?, "screenY")? - 40.0)
                    - get_num(c, &c.get(me.clone(), "celobj")?, "height")?),
            ),
        )) {
            c.set(
                c.get(me.clone(), "celobj")?,
                "y",
                c.set(
                    c.get(me.clone(), "pr_bar")?,
                    "y",
                    N(
                        ((get_num(c, &c.get(c.get(c.class("World"), "w")?, "cam")?, "screenY")?
                            - 40.0)
                            - get_num(c, &c.get(me.clone(), "celobj")?, "height")?),
                    ),
                )?,
            )?;
        }
    }
    c.set(me.clone(), "prevObj", c.get(me.clone(), "celObj")?)?;
    Ok(U)
}

// @as3 ported fe.inter.GUI.setAll | Rust implementation with shared game objects.
pub(super) fn gui_set_all(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    for refresh in [
        "setWeapon",
        "setItems",
        "setMana",
        "setHp",
        "setXp",
        "setOd",
        "setEffects",
        "setPet",
    ] {
        c.call(me.clone(), refresh, vec![])?;
    }
    Ok(U)
}

// @as3 ported fe.inter.PipBuck.updateLang | Rust implementation with shared game objects.
pub(super) fn pip_buck_update_lang(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_1 = U;
    c.set(
        c.get(c.get(c.get(me.clone(), "vis")?, "but0")?, "text")?,
        "text",
        c.call(c.class("Res"), "pipText", vec![s("mainclose")])?,
    )?;
    for item in c.items(c.get(me.clone(), "pages")?, true)? {
        value_1 = c.coerce(item, "*");
        if c.truth(c.cast(value_1.clone(), "PipPage", true)) {
            c.call(value_1.clone(), "updateLang", vec![])?;
        }
    }
    c.call(c.get(me.clone(), "currentPage")?, "setStatus", vec![])?;
    Ok(U)
}

// @as3 ported fe.inter.PipBuck.pageClick | Rust implementation with shared game objects.
pub(super) fn pip_buck_page_click(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    if get_bool(c, &c.get(c.get(c.class("World"), "w")?, "ctr")?, "setkeyOn")? {
        return Ok(U);
    }
    if (get_bool(c, &c.get(c.class("World"), "w")?, "gg")?
        && get_bool(c, &c.get(c.get(c.class("World"), "w")?, "gg")?, "pipOff")?)
    {
        return Ok(U);
    }
    c.set(
        me.clone(),
        "page",
        N(f64::from(to_i32(get_num(
            c,
            &c.get(c.get(arg_1.clone(), "currentTarget")?, "id")?,
            "text",
        )?))),
    )?;
    c.call(me.clone(), "setPage", vec![])?;
    c.call(me.clone(), "setButtons", vec![])?;
    c.call(me.clone(), "snd", vec![N(2.0)])?;
    Ok(U)
}

// @as3 ported fe.inter.PipBuck.supply | Rust implementation with shared game objects.
pub(super) fn pip_buck_supply(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(
        c.num(args.first().cloned().unwrap_or(N(-c.num(N(1.0))))),
    )));
    let mut value_2 = c.coerce(Null, "String");
    if (c.num(arg_1.clone()) < 0.0) {
        c.set(
            c.get(c.get(me.clone(), "currentPage")?, "vis")?,
            "visible",
            B(false),
        )?;
        c.set(
            c.get(c.get(me.clone(), "vis")?, "toptext")?,
            "visible",
            B(false),
        )?;
        c.set(
            c.get(c.get(me.clone(), "vis")?, "pipError")?,
            "visible",
            B(true),
        )?;
        c.set(
            c.get(c.get(c.get(me.clone(), "vis")?, "pipError")?, "nazv")?,
            "text",
            c.call(c.class("Res"), "pipText", vec![s("piperror")])?,
        )?;
        value_2 = c.coerce(
            c.call(c.class("Res"), "txt", vec![s("p"), s("piperror"), N(1.0)])?,
            "String",
        );
        c.set(
            c.get(c.get(c.get(me.clone(), "vis")?, "pipError")?, "info")?,
            "text",
            c.call(value_2.clone(), "stripDialogControls", vec![])?,
        )?;
    } else {
        c.set(
            c.get(c.get(me.clone(), "vis")?, "pipError")?,
            "visible",
            B(false),
        )?;
    }
    Ok(U)
}
