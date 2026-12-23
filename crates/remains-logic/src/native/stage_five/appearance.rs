use super::*;

// @as3 ported fe.inter.Appear.setLang | Rust implementation with shared game objects.
pub(super) fn appear_set_lang(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.set(
        c.get(c.get(c.get(me.clone(), "vis")?, "butOk")?, "text")?,
        "text",
        s("OK"),
    )?;
    c.set(
        c.get(c.get(c.get(me.clone(), "vis")?, "butCancel")?, "text")?,
        "text",
        c.call(c.class("Res"), "guiText", vec![s("cancel")])?,
    )?;
    c.set(
        c.get(c.get(c.get(me.clone(), "vis")?, "butDef")?, "text")?,
        "text",
        c.call(c.class("Res"), "pipText", vec![s("default")])?,
    )?;
    c.set(
        c.get(c.get(me.clone(), "vis")?, "title")?,
        "text",
        c.call(c.class("Res"), "guiText", vec![s("butvid")])?,
    )?;
    c.set(
        c.get(c.get(me.clone(), "vis")?, "tFur")?,
        "text",
        c.call(c.class("Res"), "guiText", vec![s("vidfur")])?,
    )?;
    c.set(
        c.get(c.get(me.clone(), "vis")?, "tHair")?,
        "text",
        c.call(c.class("Res"), "guiText", vec![s("vidhair")])?,
    )?;
    c.set(
        c.get(c.get(me.clone(), "vis")?, "tHair1")?,
        "text",
        c.call(c.class("Res"), "guiText", vec![s("vidhair1")])?,
    )?;
    c.set(
        c.get(c.get(me.clone(), "vis")?, "tEye")?,
        "text",
        c.call(c.class("Res"), "guiText", vec![s("videye")])?,
    )?;
    c.set(
        c.get(c.get(me.clone(), "vis")?, "tMagic")?,
        "text",
        c.call(c.class("Res"), "guiText", vec![s("vidmagic")])?,
    )?;
    Ok(U)
}

// @as3 ported fe.inter.Appear.detach | Rust implementation with shared game objects.
pub(super) fn appear_detach(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if get_bool(c, &c.get(me.clone(), "vis")?, "parent")? {
        c.call(
            c.get(c.get(me.clone(), "vis")?, "parent")?,
            "removeChild",
            vec![c.get(me.clone(), "vis")?],
        )?;
    }
    c.call(me.clone(), "funcOff", vec![])?;
    c.set(me.clone(), "funOk", Null)?;
    c.set(me.clone(), "funCancel", Null)?;
    if !is_nullish(&c.get(me.clone(), "saved")?) {
        c.call(me.clone(), "load", vec![c.get(me.clone(), "saved")?])?;
        c.set(me.clone(), "saved", Null)?;
    }
    Ok(U)
}

// @as3 ported fe.inter.Appear.buttonCancel | Rust implementation with shared game objects.
pub(super) fn appear_button_cancel(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call(me.clone(), "load", vec![c.get(me.clone(), "temp")?])?;
    c.call(me.clone(), "setTransforms", vec![])?;
    c.call(me.clone(), "setColors", vec![])?;
    c.call(
        c.get(c.get(me.clone(), "vis")?, "pers")?,
        "gotoAndStop",
        vec![N(2.0)],
    )?;
    c.call(
        c.get(c.get(me.clone(), "vis")?, "pers")?,
        "gotoAndStop",
        vec![N(1.0)],
    )?;
    if get_bool(c, &me, "funCancel")? {
        c.call(me.clone(), "funCancel", vec![])?;
    }
    Ok(U)
}

// @as3 ported fe.inter.Appear.buttonDef | Rust implementation with shared game objects.
pub(super) fn appear_button_def(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call(me.clone(), "load", vec![c.get(me.clone(), "def")?])?;
    c.call(me.clone(), "setTransforms", vec![])?;
    c.call(me.clone(), "setColors", vec![])?;
    c.call(
        c.get(c.get(me.clone(), "vis")?, "pers")?,
        "gotoAndStop",
        vec![N(2.0)],
    )?;
    c.call(
        c.get(c.get(me.clone(), "vis")?, "pers")?,
        "gotoAndStop",
        vec![N(1.0)],
    )?;
    Ok(U)
}

// @as3 ported fe.inter.Appear.save | Rust implementation with shared game objects.
pub(super) fn appear_save(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_2 = U;
    let mut value_1 = U;
    if !is_nullish(&c.get(me.clone(), "saved")?) {
        c.call(me.clone(), "load", vec![c.get(me.clone(), "saved")?])?;
    }
    value_1 = c.object(&[]);
    for item in c.items(c.get(me.clone(), "clist")?, true)? {
        value_2 = c.coerce(item, "*");
        c.set(
            value_1.clone(),
            &c.text(c.bin("+", s("c"), value_2.clone())),
            c.get(me.clone(), &c.text(c.bin("+", s("c"), value_2.clone())))?,
        )?;
    }
    c.set(
        value_1.clone(),
        "visHair1",
        c.get(c.class("Appear"), "visHair1")?,
    )?;
    c.set(value_1.clone(), "fEye", c.get(c.class("Appear"), "fEye")?)?;
    c.set(value_1.clone(), "fHair", c.get(c.class("Appear"), "fHair")?)?;
    Ok(value_1.clone())
}
