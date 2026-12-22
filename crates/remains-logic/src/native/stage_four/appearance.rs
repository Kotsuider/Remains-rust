use super::*;

// @as3 ported fe.inter.Appear.load | Rust implementation with shared game objects.
pub(super) fn appear_load(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let mut value_2 = U;
    if is_nullish(&arg_1) {
        for item in c.items(c.get(me.clone(), "clist")?, true)? {
            value_2 = c.coerce(item, "*");
            c.set(
                me.clone(),
                &c.text(c.bin("+", s("c"), value_2.clone())),
                c.get(me.clone(), &c.text(c.bin("+", s("t"), value_2.clone())))?,
            )?;
        }
        c.set(c.class("Appear"), "visHair1", B(false))?;
        c.set(c.class("Appear"), "fEye", N(1.0))?;
        c.set(c.class("Appear"), "fHair", N(1.0))?;
    } else {
        for item in c.items(c.get(me.clone(), "clist")?, true)? {
            value_2 = c.coerce(item, "*");
            c.set(
                me.clone(),
                &c.text(c.bin("+", s("c"), value_2.clone())),
                c.get(arg_1.clone(), &c.text(c.bin("+", s("c"), value_2.clone())))?,
            )?;
        }
        c.set(
            c.class("Appear"),
            "visHair1",
            c.get(arg_1.clone(), "visHair1")?,
        )?;
        c.set(c.class("Appear"), "fEye", c.get(arg_1.clone(), "fEye")?)?;
        c.set(c.class("Appear"), "fHair", c.get(arg_1.clone(), "fHair")?)?;
    }
    c.call(me.clone(), "setTransforms", vec![])?;
    Ok(U)
}

// @as3 ported fe.inter.Appear.chColor | Rust implementation with shared game objects.
pub(super) fn appear_ch_color(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.set(
        c.get(me.clone(), "col")?,
        "redOffset",
        c.get(c.get(c.get(me.clone(), "vis")?, "slRed")?, "value")?,
    )?;
    c.set(
        c.get(me.clone(), "col")?,
        "greenOffset",
        c.get(c.get(c.get(me.clone(), "vis")?, "slGreen")?, "value")?,
    )?;
    c.set(
        c.get(me.clone(), "col")?,
        "blueOffset",
        c.get(c.get(c.get(me.clone(), "vis")?, "slBlue")?, "value")?,
    )?;
    c.call(me.clone(), "setRGB", vec![])?;
    c.call(
        me.clone(),
        "setColor",
        vec![
            c.get(me.clone(), "tek")?,
            c.get(c.get(me.clone(), "col")?, "color")?,
        ],
    )?;
    Ok(U)
}

// @as3 ported fe.inter.Appear.changeHandler | Rust implementation with shared game objects.
pub(super) fn appear_change_handler(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    apply_picker(c, me, arg(args, 0))
}

// @as3 ported fe.inter.Appear.openHandler | Rust implementation with shared game objects.
pub(super) fn appear_open_handler(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    apply_picker(c, me, arg(args, 0))
}

// @as3 ported fe.inter.Ctr.Ctr | Rust implementation with shared game objects.
pub(super) fn ctr_ctr(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let labels = c.array(vec![Null; 256]);
    for byte in b'A'..=b'Z' {
        c.set(
            labels.clone(),
            &byte.to_string(),
            char::from(byte).to_string().into(),
        )?;
    }
    for n in 0..10 {
        c.set(labels.clone(), &(48 + n).to_string(), n.to_string().into())?;
        c.set(
            labels.clone(),
            &(96 + n).to_string(),
            format!("Numpad {n}").into(),
        )?;
    }
    for n in 1..=12 {
        c.set(
            labels.clone(),
            &(111 + n).to_string(),
            format!("F{n}").into(),
        )?;
    }
    let keyboard = c.class("Keyboard");
    for (key, label) in [
        ("UP", "up"),
        ("DOWN", "down"),
        ("LEFT", "left"),
        ("RIGHT", "right"),
        ("SPACE", "Spacebar"),
        ("END", "End"),
        ("INSERT", "Insert"),
        ("HOME", "Home"),
        ("DELETE", "Delete"),
        ("PAGE_DOWN", "Page Down"),
        ("PAGE_UP", "Page Up"),
        ("ENTER", "Enter"),
        ("ESCAPE", "Esc"),
        ("BACKSPACE", "Backspace"),
        ("CAPS_LOCK", "Caps Lock"),
        ("CONTROL", "Ctrl"),
        ("SHIFT", "Shift"),
        ("ALTERNATE", "Alt"),
        ("TAB", "Tab"),
        ("COMMA", ","),
        ("MINUS", "-"),
        ("EQUAL", "="),
        ("SLASH", "/"),
        ("QUOTE", "'"),
        ("SEMICOLON", ";"),
        ("PERIOD", "."),
        ("BACKQUOTE", "`"),
        ("BACKSLASH", "\\"),
        ("LEFTBRACKET", "{"),
        ("RIGHTBRACKET", "}"),
        ("NUMPAD_ADD", "Numpad +"),
        ("NUMPAD_DECIMAL", "Numpad ."),
        ("NUMPAD_DIVIDE", "Numpad /"),
        ("NUMPAD_MULTIPLY", "Numpad *"),
        ("NUMPAD_SUBTRACT", "Numpad -"),
        ("NUMPAD_ENTER", "Numpad Enter"),
    ] {
        let slot = c.text(c.get(keyboard.clone(), key)?);
        c.set(labels.clone(), &slot, s(label))?;
    }
    c.set(me.clone(), "keyNames", labels)?;
    c.set(me.clone(), "keyDowns", c.array(vec![Null; 256]))?;
    let buttons = c.array(vec![]);
    for key in ["lmb", "rmb", "mmb", "scrd", "scru"] {
        let label = c.call(c.class("Res"), "txt", vec![s("k"), s(key)])?;
        c.set(buttons.clone(), key, label)?;
    }
    c.set(me.clone(), "mbNames", buttons)?;
    c.call(me.clone(), "gotoDef", vec![])?;
    if let Some(saved) = args.first().filter(|v| c.truth((*v).clone())) {
        c.call(me.clone(), "load", vec![saved.clone()])?;
    }
    c.call(me.clone(), "updateKeys", vec![])?;
    let stage = c.get(c.get(c.class("World"), "w")?, "swfStage")?;
    for (class, event, method) in [
        ("MouseEvent", "MIDDLE_MOUSE_DOWN", "onMiddleMouseDown1"),
        ("MouseEvent", "MIDDLE_MOUSE_UP", "onMiddleMouseUp1"),
        ("MouseEvent", "RIGHT_MOUSE_DOWN", "onRightMouseDown1"),
        ("MouseEvent", "RIGHT_MOUSE_UP", "onRightMouseUp1"),
        ("MouseEvent", "RIGHT_CLICK", "onRightMouse"),
        ("MouseEvent", "MOUSE_DOWN", "onMouseDown1"),
        ("MouseEvent", "MOUSE_UP", "onMouseUp1"),
        ("MouseEvent", "MOUSE_MOVE", "onMouseMove1"),
        ("MouseEvent", "MOUSE_WHEEL", "onMouseWheel1"),
        ("KeyboardEvent", "KEY_DOWN", "onKeyboardDownEvent"),
        ("KeyboardEvent", "KEY_UP", "onKeyboardUpEvent"),
    ] {
        let kind = c.get(c.class(class), event)?;
        c.call(
            stage.clone(),
            "addEventListener",
            vec![kind, c.get(me.clone(), method)?],
        )?;
    }
    Ok(U)
}

fn apply_picker(c: &Runtime, me: V, event: V) -> Result<V> {
    let picker = c.get(event, "currentTarget")?;
    let name = c.get(picker.clone(), "name")?;
    let part = c.call(name, "substr", vec![N(5.)])?;
    c.set(me.clone(), "tek", part.clone())?;
    c.call(me, "setColor", vec![part, c.get(picker, "selectedColor")?])?;
    Ok(U)
}
