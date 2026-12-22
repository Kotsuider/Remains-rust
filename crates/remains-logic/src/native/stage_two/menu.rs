use super::*;

// @as3 ported fe.MainMenu.setMenuSize | Rust implementation with shared game objects.
pub(super) fn main_menu_set_menu_size(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.set(
        c.get(c.get(me.clone(), "mm")?, "adv")?,
        "y",
        N((get_num(
            c,
            &c.get(c.get(me.clone(), "main")?, "stage")?,
            "stageHeight",
        )? - get_num(c, &c.get(c.get(me.clone(), "mm")?, "adv")?, "textHeight")?)
            - 40.0),
    )?;
    c.set(
        c.get(c.get(me.clone(), "mm")?, "version")?,
        "y",
        N(get_num(
            c,
            &c.get(c.get(me.clone(), "main")?, "stage")?,
            "stageHeight",
        )? - 58.0),
    )?;
    c.set(
        c.get(c.get(me.clone(), "mm")?, "link")?,
        "y",
        N(get_num(
            c,
            &c.get(c.get(me.clone(), "main")?, "stage")?,
            "stageHeight",
        )? - 125.0),
    )?;
    let mut value_1 = N(get_num(
        c,
        &c.get(c.get(me.clone(), "main")?, "stage")?,
        "stageHeight",
    )? - 400.0);
    if (c.num(value_1.clone()) < 280.0) {
        value_1 = N(280.0);
    }
    c.set(
        c.get(c.get(me.clone(), "mm")?, "dialLoad")?,
        "x",
        c.set(
            c.get(c.get(me.clone(), "mm")?, "dialNew")?,
            "x",
            c.set(
                c.get(c.get(c.get(me.clone(), "world")?, "app")?, "vis")?,
                "x",
                N(get_num(
                    c,
                    &c.get(c.get(me.clone(), "main")?, "stage")?,
                    "stageWidth",
                )? / 2.0),
            )?,
        )?,
    )?;
    c.set(
        c.get(c.get(me.clone(), "mm")?, "dialLoad")?,
        "y",
        c.set(
            c.get(c.get(me.clone(), "mm")?, "dialNew")?,
            "y",
            c.set(
                c.get(c.get(c.get(me.clone(), "world")?, "app")?, "vis")?,
                "y",
                value_1.clone(),
            )?,
        )?,
    )?;
    c.set(
        c.get(c.get(me.clone(), "mm")?, "lang")?,
        "x",
        N(get_num(
            c,
            &c.get(c.get(me.clone(), "main")?, "stage")?,
            "stageWidth",
        )? - 30.0),
    )?;
    c.set(
        c.get(c.get(me.clone(), "mm")?, "lang")?,
        "y",
        N(get_num(
            c,
            &c.get(c.get(me.clone(), "main")?, "stage")?,
            "stageHeight",
        )? - 50.0),
    )?;
    c.set(
        c.get(c.get(c.get(me.clone(), "mm")?, "info")?, "txt")?,
        "height",
        c.set(
            c.get(c.get(c.get(me.clone(), "mm")?, "info")?, "scroll")?,
            "height",
            N(
                ((get_num(c, &c.get(c.get(me.clone(), "mm")?, "link")?, "y")?
                    - get_num(c, &c.get(c.get(me.clone(), "mm")?, "info")?, "y")?)
                    - 20.0),
            ),
        )?,
    )?;
    c.call(me.clone(), "setScrollInfo", vec![])?;
    Ok(U)
}

// @as3 ported fe.MainMenu.funLoadCancel | Rust implementation with shared game objects.
pub(super) fn main_menu_fun_load_cancel(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call(me.clone(), "mainLoadOff", vec![])?;
    Ok(U)
}

// @as3 ported fe.MainMenu.mainNewOn | Rust implementation with shared game objects.
pub(super) fn main_menu_main_new_on(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.set(
        c.get(c.get(me.clone(), "mm")?, "dialNew")?,
        "visible",
        B(true),
    )?;
    c.call(
        c.get(c.get(c.get(me.clone(), "mm")?, "dialNew")?, "butCancel")?,
        "addEventListener",
        vec![
            c.get(c.class("MouseEvent"), "CLICK")?,
            c.get(me.clone(), "funNewCancel")?,
        ],
    )?;
    c.call(
        c.get(c.get(c.get(me.clone(), "mm")?, "dialNew")?, "butOk")?,
        "addEventListener",
        vec![
            c.get(c.class("MouseEvent"), "CLICK")?,
            c.get(me.clone(), "funNewOk")?,
        ],
    )?;
    c.call(
        c.get(c.get(c.get(me.clone(), "mm")?, "dialNew")?, "butVid")?,
        "addEventListener",
        vec![
            c.get(c.class("MouseEvent"), "CLICK")?,
            c.get(me.clone(), "funNewVid")?,
        ],
    )?;
    let mut value_1 = N(0.0);
    while c.truth(c.bin("<", value_1.clone(), c.get(me.clone(), "kolDifs")?)) {
        c.tick()?;
        c.call(
            c.get(
                c.get(c.get(me.clone(), "mm")?, "dialNew")?,
                &c.text(c.bin("+", s("dif"), value_1.clone())),
            )?,
            "addEventListener",
            vec![
                c.get(c.class("MouseEvent"), "CLICK")?,
                c.get(me.clone(), "funNewDif")?,
            ],
        )?;
        c.call(
            c.get(
                c.get(c.get(me.clone(), "mm")?, "dialNew")?,
                &c.text(c.bin("+", s("dif"), value_1.clone())),
            )?,
            "addEventListener",
            vec![
                c.get(c.class("MouseEvent"), "MOUSE_OVER")?,
                c.get(me.clone(), "infoMode")?,
            ],
        )?;
        value_1 = c.bin("+", value_1.clone(), N(1.0));
    }
    value_1 = N(1.0);
    while c.truth(c.bin("<=", value_1.clone(), c.get(me.clone(), "kolOpts")?)) {
        c.tick()?;
        c.call(
            c.get(
                c.get(c.get(me.clone(), "mm")?, "dialNew")?,
                &c.text(c.bin("+", s("infoOpt"), value_1.clone())),
            )?,
            "addEventListener",
            vec![
                c.get(c.class("MouseEvent"), "MOUSE_OVER")?,
                c.get(me.clone(), "infoOpt")?,
            ],
        )?;
        c.call(
            c.get(
                c.get(c.get(me.clone(), "mm")?, "dialNew")?,
                &c.text(c.bin("+", s("checkOpt"), value_1.clone())),
            )?,
            "addEventListener",
            vec![
                c.get(c.class("MouseEvent"), "MOUSE_OVER")?,
                c.get(me.clone(), "infoOpt")?,
            ],
        )?;
        value_1 = c.bin("+", value_1.clone(), N(1.0));
    }
    c.call(me.clone(), "updNewMode", vec![])?;
    c.call(
        c.get(c.get(c.get(me.clone(), "mm")?, "dialNew")?, "pers")?,
        "gotoAndStop",
        vec![N(2.0)],
    )?;
    c.call(
        c.get(c.get(c.get(me.clone(), "mm")?, "dialNew")?, "pers")?,
        "gotoAndStop",
        vec![N(1.0)],
    )?;
    c.set(me.clone(), "animOn", B(false))?;
    Ok(U)
}

// @as3 ported fe.MainMenu.funAdv | Rust implementation with shared game objects.
pub(super) fn main_menu_fun_adv(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    {
        let receiver = c.get(me.clone(), "world")?;
        let field = "nadv";
        let old = c.get(receiver.clone(), field)?;
        c.set(receiver, field, c.bin("+", old, N(1.0)))?;
    }
    if c.truth(c.bin(
        ">=",
        c.get(c.get(me.clone(), "world")?, "nadv")?,
        c.get(c.get(me.clone(), "world")?, "koladv")?,
    )) {
        c.set(c.get(me.clone(), "world")?, "nadv", N(0.0))?;
    }
    c.set(
        c.get(c.get(me.clone(), "mm")?, "adv")?,
        "text",
        c.call(
            c.class("Res"),
            "advText",
            vec![c.get(c.get(me.clone(), "world")?, "nadv")?],
        )?,
    )?;
    c.set(
        c.get(c.get(me.clone(), "mm")?, "adv")?,
        "y",
        N((get_num(
            c,
            &c.get(c.get(me.clone(), "main")?, "stage")?,
            "stageHeight",
        )? - get_num(c, &c.get(c.get(me.clone(), "mm")?, "adv")?, "textHeight")?)
            - 40.0),
    )?;
    Ok(U)
}

// @as3 ported fe.MainMenu.funAdvR | Rust implementation with shared game objects.
pub(super) fn main_menu_fun_adv_r(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    {
        let receiver = c.get(me.clone(), "world")?;
        let field = "nadv";
        let old = c.get(receiver.clone(), field)?;
        c.set(receiver, field, c.bin("-", old, N(1.0)))?;
    }
    if (get_num(c, &c.get(me.clone(), "world")?, "nadv")? < 0.0) {
        c.set(
            c.get(me.clone(), "world")?,
            "nadv",
            N(get_num(c, &c.get(me.clone(), "world")?, "koladv")? - 1.0),
        )?;
    }
    c.set(
        c.get(c.get(me.clone(), "mm")?, "adv")?,
        "text",
        c.call(
            c.class("Res"),
            "advText",
            vec![c.get(c.get(me.clone(), "world")?, "nadv")?],
        )?,
    )?;
    c.set(
        c.get(c.get(me.clone(), "mm")?, "adv")?,
        "y",
        N((get_num(
            c,
            &c.get(c.get(me.clone(), "main")?, "stage")?,
            "stageHeight",
        )? - get_num(c, &c.get(c.get(me.clone(), "mm")?, "adv")?, "textHeight")?)
            - 40.0),
    )?;
    Ok(U)
}

// @as3 ported fe.MainMenu.funNewCancel | Rust implementation with shared game objects.
pub(super) fn main_menu_fun_new_cancel(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call(me.clone(), "mainNewOff", vec![])?;
    Ok(U)
}

// @as3 ported fe.MainMenu.funNewDif | Rust implementation with shared game objects.
pub(super) fn main_menu_fun_new_dif(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    if c.equal(
        c.get(arg_1.clone(), "currentTarget")?,
        c.get(c.get(c.get(me.clone(), "mm")?, "dialNew")?, "dif0")?,
    ) {
        c.set(me.clone(), "newGameDif", N(0.0))?;
    }
    if c.equal(
        c.get(arg_1.clone(), "currentTarget")?,
        c.get(c.get(c.get(me.clone(), "mm")?, "dialNew")?, "dif1")?,
    ) {
        c.set(me.clone(), "newGameDif", N(1.0))?;
    }
    if c.equal(
        c.get(arg_1.clone(), "currentTarget")?,
        c.get(c.get(c.get(me.clone(), "mm")?, "dialNew")?, "dif2")?,
    ) {
        c.set(me.clone(), "newGameDif", N(2.0))?;
    }
    if c.equal(
        c.get(arg_1.clone(), "currentTarget")?,
        c.get(c.get(c.get(me.clone(), "mm")?, "dialNew")?, "dif3")?,
    ) {
        c.set(me.clone(), "newGameDif", N(3.0))?;
    }
    if c.equal(
        c.get(arg_1.clone(), "currentTarget")?,
        c.get(c.get(c.get(me.clone(), "mm")?, "dialNew")?, "dif4")?,
    ) {
        c.set(me.clone(), "newGameDif", N(4.0))?;
    }
    c.call(me.clone(), "updNewMode", vec![])?;
    Ok(U)
}

// @as3 ported fe.inter.Consol.onButClose | Rust implementation with shared game objects.
pub(super) fn consol_on_but_close(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    c.call(c.get(c.class("World"), "w")?, "consolOnOff", vec![])?;
    c.call(arg_1.clone(), "stopPropagation", vec![])?;
    Ok(U)
}

// @as3 ported fe.inter.Ctr.load | Rust implementation with shared game objects.
pub(super) fn ctr_load(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let mut value_2 = U;
    for item in c.items(arg_1.clone(), false)? {
        value_2 = c.coerce(item, "*");
        if get_bool(c, &c.get(me.clone(), "keyIds")?, &c.text(value_2.clone()))? {
            c.call(
                me.clone(),
                "checkKey",
                vec![c.get(c.get(arg_1.clone(), &c.text(value_2.clone()))?, "a1")?],
            )?;
            c.call(
                me.clone(),
                "checkKey",
                vec![c.get(c.get(arg_1.clone(), &c.text(value_2.clone()))?, "a2")?],
            )?;
            if !c.equal(
                c.get(
                    c.get(c.get(me.clone(), "keyIds")?, &c.text(value_2.clone()))?,
                    "a1",
                )?,
                c.get(c.class("Keyboard"), "TAB")?,
            ) {
                c.set(
                    c.get(c.get(me.clone(), "keyIds")?, &c.text(value_2.clone()))?,
                    "a1",
                    c.get(c.get(arg_1.clone(), &c.text(value_2.clone()))?, "a1")?,
                )?;
            }
            c.set(
                c.get(c.get(me.clone(), "keyIds")?, &c.text(value_2.clone()))?,
                "a2",
                c.get(c.get(arg_1.clone(), &c.text(value_2.clone()))?, "a2")?,
            )?;
        }
    }
    Ok(U)
}

// @as3 ported fe.inter.Ctr.onMouseDown1 | Rust implementation with shared game objects.
pub(super) fn ctr_on_mouse_down1(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    if get_bool(c, &c.get(c.class("World"), "w")?, "onConsol")? {
        return Ok(U);
    }
    if c.equal(c.get(c.get(c.class("World"), "w")?, "clickReq")?, N(1.0)) {
        c.set(c.get(c.class("World"), "w")?, "clickReq", N(2.0))?;
        return Ok(U);
    }
    c.set(me.clone(), "keyPressed", B(true))?;
    if get_bool(c, &me, "setkeyOn")? {
        c.call(me.clone(), "requestOk", vec![s("lmb")])?;
        c.call(arg_1.clone(), "stopPropagation", vec![])?;
        return Ok(U);
    }
    if !(get_bool(c, &me, "active")?) {
        c.set(me.clone(), "active", B(true))?;
    } else {
        if get_bool(c, &c.get(me.clone(), "keys")?, &c.text(s("lmb")))? {
            c.set(
                me.clone(),
                &c.text(c.get(c.get(c.get(me.clone(), "keys")?, &c.text(s("lmb")))?, "id")?),
                B(true),
            )?;
        }
    }
    Ok(U)
}

// @as3 ported fe.inter.Ctr.onRightMouseDown1 | Rust implementation with shared game objects.
pub(super) fn ctr_on_right_mouse_down1(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if get_bool(c, &c.get(c.class("World"), "w")?, "onConsol")? {
        return Ok(U);
    }
    c.set(me.clone(), "keyPressed", B(true))?;
    c.set(me.clone(), "keyPressed2", B(true))?;
    if get_bool(c, &me, "setkeyOn")? {
        c.call(me.clone(), "requestOk", vec![s("rmb")])?;
        return Ok(U);
    }
    if get_bool(c, &c.get(me.clone(), "keys")?, &c.text(s("rmb")))? {
        c.set(
            me.clone(),
            &c.text(c.get(c.get(c.get(me.clone(), "keys")?, &c.text(s("rmb")))?, "id")?),
            B(true),
        )?;
    }
    Ok(U)
}

// @as3 ported fe.inter.Ctr.onMiddleMouseDown1 | Rust implementation with shared game objects.
pub(super) fn ctr_on_middle_mouse_down1(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if get_bool(c, &c.get(c.class("World"), "w")?, "onConsol")? {
        return Ok(U);
    }
    if get_bool(c, &me, "setkeyOn")? {
        c.call(me.clone(), "requestOk", vec![s("mmb")])?;
        return Ok(U);
    }
    if get_bool(c, &c.get(me.clone(), "keys")?, &c.text(s("mmb")))? {
        c.set(
            me.clone(),
            &c.text(c.get(c.get(c.get(me.clone(), "keys")?, &c.text(s("mmb")))?, "id")?),
            B(true),
        )?;
    }
    Ok(U)
}

// @as3 ported fe.inter.Ctr.onMouseWheel1 | Rust implementation with shared game objects.
pub(super) fn ctr_on_mouse_wheel1(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    if get_bool(c, &c.get(c.class("World"), "w")?, "onConsol")? {
        return Ok(U);
    }
    if get_bool(c, &me, "setkeyOn")? {
        if (get_num(c, &arg_1, "delta")? < 0.0) {
            c.call(me.clone(), "requestOk", vec![s("scrd")])?;
        }
        if (get_num(c, &arg_1, "delta")? > 0.0) {
            c.call(me.clone(), "requestOk", vec![s("scru")])?;
        }
        return Ok(U);
    }
    match (|| -> Result<()> {
        if (get_bool(
            c,
            &c.get(c.get(c.get(c.class("World"), "w")?, "gui")?, "inform")?,
            "visible",
        )? && get_bool(
            c,
            &c.get(
                c.get(c.get(c.get(c.class("World"), "w")?, "gui")?, "inform")?,
                "scText",
            )?,
            "visible",
        )?) {
            {
                let receiver = c.get(
                    c.get(c.get(c.get(c.class("World"), "w")?, "gui")?, "inform")?,
                    "txt",
                )?;
                let field = "scrollV";
                let old = c.get(receiver.clone(), field)?;
                c.set(
                    receiver,
                    field,
                    c.bin("-", old, c.get(arg_1.clone(), "delta")?),
                )?;
            }
            c.call(arg_1.clone(), "stopPropagation", vec![])?;
            return Err(Flow::Return(c.coerce(U, "void")));
        }
        Ok(())
    })() {
        Ok(()) => {}
        Err(Flow::Error(_)) => {}
        Err(other) => return Err(other),
    }
    if ((get_num(c, &arg_1, "delta")? < 0.0)
        && get_bool(c, &c.get(me.clone(), "keys")?, &c.text(s("scrd")))?)
    {
        c.set(
            me.clone(),
            &c.text(c.get(c.get(c.get(me.clone(), "keys")?, &c.text(s("scrd")))?, "id")?),
            B(true),
        )?;
    }
    if ((get_num(c, &arg_1, "delta")? > 0.0)
        && get_bool(c, &c.get(me.clone(), "keys")?, &c.text(s("scru")))?)
    {
        c.set(
            me.clone(),
            &c.text(c.get(c.get(c.get(me.clone(), "keys")?, &c.text(s("scru")))?, "id")?),
            B(true),
        )?;
    }
    c.set(me.clone(), "scr_t", N(3.0))?;
    c.call(arg_1.clone(), "stopPropagation", vec![])?;
    Ok(U)
}
