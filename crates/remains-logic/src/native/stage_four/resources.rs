use super::*;

// @as3 ported fe.MainMenu.infoOpt | Rust implementation with shared game objects.
pub(super) fn main_menu_info_opt(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let value_2 = N(f64::from(to_i32(c.num(c.call(
        c.get(c.get(arg_1.clone(), "currentTarget")?, "name")?,
        "substr",
        vec![N(get_num(
            c,
            &c.get(c.get(arg_1.clone(), "currentTarget")?, "name")?,
            "length",
        )? - 1.0)],
    )?))));
    c.set(
        c.get(c.get(c.get(me.clone(), "mm")?, "dialNew")?, "modeinfo")?,
        "htmlText",
        c.call(
            c.class("Res"),
            "formatText",
            vec![c.call(
                c.class("Res"),
                "txt",
                vec![s("g"), c.bin("+", s("opt"), value_2.clone()), N(1.0)],
            )?],
        )?,
    )?;
    Ok(U)
}

// @as3 ported fe.Res.guiText | Rust implementation with shared game objects.
pub(super) fn res_gui_text(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "String");
    Ok(c.coerce(
        c.call(c.class("Res"), "txt", vec![s("g"), arg_1.clone()])?,
        "String",
    ))
}

// @as3 ported fe.Res.pipText | Rust implementation with shared game objects.
pub(super) fn res_pip_text(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "String");
    Ok(c.coerce(
        c.call(c.class("Res"), "txt", vec![s("p"), arg_1.clone()])?,
        "String",
    ))
}
