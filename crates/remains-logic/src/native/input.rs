//! Idiomatic, optimized Rust rewrites for `block_18` (`Consol` and `Ctr` input handling).

use crate::native::{
    arg, arg_num, arg_opt_str, get_bool, get_num, is_nullish, set_bools, set_prop, to_u32,
};
use crate::{Result, Runtime, V, V::*, s};

/// Action flag fields cleared by [`ctr_clear_all`], in original write order.
///
/// `keyAttack` was assigned twice in the AS3 source; deduplicating it preserves
/// both final values and `Row::order` insertion order.
const ALL_KEY_FLAGS: &[&str] = &[
    "keyArmor",
    "keyScrUp",
    "keyScrDown",
    "keyTele",
    "keyReload",
    "keyPet",
    "keyDef",
    "keyMagic",
    "keyGrenad",
    "keyMana",
    "keyPot",
    "keyAttack",
    "keyDash",
    "keyPunch",
    "keyBeUp",
    "keySit",
    "keyJump",
    "keyRight",
    "keyLeft",
    "keyQuest",
    "keyMap",
    "keyMed",
    "keySkills",
    "keyStatus",
    "keyInvent",
];

/// Double-tap timer fields incremented each tick while below `DOUBLE_TAP_TIMER_MAX`.
const DOUBLE_TAP_TIMERS: &[&str] = &["kR_t", "kL_t", "kD_t"];
const DOUBLE_TAP_TIMER_MAX: f64 = 100.0;

/// Scroll-wheel bindings released automatically when `scr_t` counts down to `0`.
const SCROLL_BINDINGS: &[&str] = &["scrd", "scru"];

/// HUD fade and favorite-bar hover thresholds used by [`ctr_on_mouse_move1`].
const INFO_FADE_TOP_MARGIN: f64 = 100.0;
const INFO_FADE_RIGHT_MARGIN: f64 = 400.0;
const INFO_FADE_ALPHA: f64 = 0.2;
const FAVS_BOTTOM_MARGIN: f64 = 15.0;

/// Upper bound (exclusive) for keyboard key codes stored in `keyDowns` / `keyNames`.
const KEY_CODE_LIMIT: f64 = 256.0;

/// `(target_field, Keyboard_constant)` mapping for supported keyboard layouts.
/// Mode `0` is QWERTY; mode `1` is AZERTY.
#[inline]
pub(crate) fn keyboard_layout_fields(mode: i32) -> Option<&'static [(&'static str, &'static str)]> {
    const QWERTY: &[(&str, &str)] = &[
        ("KeyboardA", "A"),
        ("KeyboardZ", "Z"),
        ("KeyboardW", "W"),
        ("KeyboardQ", "Q"),
    ];
    const AZERTY: &[(&str, &str)] = &[
        ("KeyboardA", "Q"),
        ("KeyboardZ", "W"),
        ("KeyboardW", "Z"),
        ("KeyboardQ", "A"),
    ];
    match mode {
        0 => Some(QWERTY),
        1 => Some(AZERTY),
        _ => None,
    }
}

/// Whether a numeric binding value represents a keyboard key code in `(0, 256)`.
#[inline]
pub(crate) fn is_keyboard_code(code: f64) -> bool {
    code > 0.0 && code < KEY_CODE_LIMIT
}

/// Whether an AS3 key code is permitted for custom user rebinding.
///
/// Rejects reserved system/navigation keys: `TAB` (9), `CONTROL` (17),
/// `CAPS_LOCK` (20), `ESCAPE` (27), `END` (35), `HOME` (36), `INSERT` (45),
/// and `DELETE` (46).
#[inline]
pub(crate) fn is_permitted_key_code(code: u32) -> bool {
    !matches!(code, 9 | 17 | 20 | 27 | 35 | 36 | 45 | 46)
}

/// Double-tap timer field reset when the given movement action is released.
#[inline]
pub(crate) fn double_tap_timer(action_id: &str) -> Option<&'static str> {
    match action_id {
        "keyLeft" => Some("kL_t"),
        "keyRight" => Some("kR_t"),
        "keySit" => Some("kD_t"),
        _ => None,
    }
}

/// Release the action bound to `binding_key` in `keys`, returning its action id if released.
fn release_key_from(c: &Runtime, me: &V, keys: &V, binding_key: &str) -> Result<Option<String>> {
    let binding = c.get(keys.clone(), binding_key)?;
    if !c.truth(binding.clone()) {
        return Ok(None);
    }
    let id = c.text(c.get(binding, "id")?);
    set_prop(c, me, &id, B(false))?;
    Ok(Some(id))
}

/// Release the action bound to a mouse button key on `me`.
fn release_bound_key(c: &Runtime, me: &V, binding_key: &str) -> Result<()> {
    let keys = c.get(me.clone(), "keys")?;
    release_key_from(c, me, &keys, binding_key)?;
    Ok(())
}

// @as3 ported fe.inter.Consol.off | Hide the console by setting visoff to true.
pub(crate) fn consol_off(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    set_prop(c, &me, "visoff", B(true))?;
    Ok(U)
}

// @as3 ported fe.inter.Ctr.clearAll | Clear all held action key flags to false.
pub(crate) fn ctr_clear_all(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    set_bools(c, &me, ALL_KEY_FLAGS, false)?;
    Ok(U)
}

// @as3 ported fe.inter.Ctr.setKeyboard | Map QWERTY/AZERTY key fields based on keyboardMode.
pub(crate) fn ctr_set_keyboard(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mode_val = c.get(me.clone(), "keyboardMode")?;
    let mode = if c.equal(mode_val.clone(), N(0.0)) {
        Some(0)
    } else if c.equal(mode_val, N(1.0)) {
        Some(1)
    } else {
        None
    };
    if let Some(layout) = mode.and_then(keyboard_layout_fields) {
        let keyboard = c.class("Keyboard");
        for &(target_key, source_key) in layout {
            let code = c.get(keyboard.clone(), source_key)?;
            set_prop(c, &me, target_key, code)?;
        }
    }
    Ok(U)
}

// @as3 ported fe.inter.Ctr.step | Advance double-tap timers and expire scroll-wheel bindings.
pub(crate) fn ctr_step(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    for &timer_key in DOUBLE_TAP_TIMERS {
        let current = get_num(c, &me, timer_key)?;
        if current < DOUBLE_TAP_TIMER_MAX {
            set_prop(c, &me, timer_key, N(current + 1.0))?;
        }
    }
    let scr_t = get_num(c, &me, "scr_t")?;
    if scr_t > 0.0 {
        let next_scr_t = scr_t - 1.0;
        set_prop(c, &me, "scr_t", N(next_scr_t))?;
        if next_scr_t == 0.0 {
            let keys = c.get(me.clone(), "keys")?;
            for &scroll_key in SCROLL_BINDINGS {
                release_key_from(c, &me, &keys, scroll_key)?;
            }
        }
    }
    Ok(U)
}

// @as3 ported fe.inter.Ctr.updateKeys | Rebuild the keys lookup table from keyObj bindings (a1 and a2).
pub(crate) fn ctr_update_keys(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let keys = c.array(vec![]);
    set_prop(c, &me, "keys", keys.clone())?;
    let key_obj = c.get(me, "keyObj")?;
    for entry in c.items(key_obj, true)? {
        for slot in ["a1", "a2"] {
            let code = c.get(entry.clone(), slot)?;
            if c.truth(code.clone()) {
                let key_name = c.text(code);
                set_prop(c, &keys, &key_name, entry.clone())?;
            }
        }
    }
    Ok(U)
}

// @as3 ported fe.inter.Ctr.gotoDef | Populate keyObj and keyIds from default bindings in keyXML.
pub(crate) fn ctr_goto_def(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let key_obj = c.array(vec![]);
    let key_ids = c.array(vec![]);
    set_prop(c, &me, "keyObj", key_obj.clone())?;
    set_prop(c, &me, "keyIds", key_ids.clone())?;

    let key_nodes = c.get(c.get(me, "keyXML")?, "key")?;
    for idx in c.items(key_nodes.clone(), false)? {
        let idx_key = c.text(idx);
        let node = c.get(key_nodes.clone(), &idx_key)?;
        let id = c.get(node.clone(), "@id")?;
        let binding = c.object(&[("id", id.clone())]);

        for (attr, field) in [("@def", "a1"), ("@alt", "a2")] {
            let val = c.get(node.clone(), attr)?;
            if c.truth(c.call(val.clone(), "length", vec![])?) {
                let text = c.call(val, "toString", vec![])?;
                set_prop(c, &binding, field, text)?;
            }
        }

        c.call(key_obj.clone(), "push", vec![binding.clone()])?;
        set_prop(c, &key_ids, &c.text(id), binding)?;
    }
    Ok(U)
}

// @as3 ported fe.inter.Ctr.save | Snapshot keyIds into a new Array of {a1, a2} binding objects.
pub(crate) fn ctr_save(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let saved = c.array(vec![]);
    let key_ids = c.get(me, "keyIds")?;
    for key in c.items(key_ids.clone(), false)? {
        let key_name = c.text(key);
        let binding = c.get(key_ids.clone(), &key_name)?;
        let a1 = c.get(binding.clone(), "a1")?;
        let a2 = c.get(binding, "a2")?;
        let entry = c.object(&[("a1", a1), ("a2", a2)]);
        set_prop(c, &saved, &key_name, entry)?;
    }
    Ok(saved)
}

// @as3 ported fe.inter.Ctr.checkKey | Clear any existing a1/a2 binding matching the given key string.
pub(crate) fn ctr_check_key(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let Some(target) = arg_opt_str(c, args, 0) else {
        return Ok(U);
    };
    let target_val = S(target);
    let key_ids = c.get(me, "keyIds")?;
    for key in c.items(key_ids.clone(), false)? {
        let key_name = c.text(key);
        let binding = c.get(key_ids.clone(), &key_name)?;
        if !c.truth(binding.clone()) {
            continue;
        }
        for slot in ["a1", "a2"] {
            let current = c.get(binding.clone(), slot)?;
            if c.equal(current, target_val.clone()) {
                set_prop(c, &binding, slot, Null)?;
            }
        }
    }
    Ok(U)
}

// @as3 ported fe.inter.Ctr.retKey | Format the display label for a bound action id.
pub(crate) fn ctr_ret_key(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let action_id = c.text(arg(args, 0));
    let key_ids = c.get(me.clone(), "keyIds")?;
    let binding = c.get(key_ids, &action_id)?;
    if is_nullish(&binding) {
        return Ok(s("?"));
    }

    let mut code = c.get(binding.clone(), "a1")?;
    if is_nullish(&code) {
        code = c.get(binding, "a2")?;
    }
    if is_nullish(&code) {
        return Ok(s("???"));
    }

    let table_name = if is_keyboard_code(c.num(code.clone())) {
        "keyNames"
    } else {
        "mbNames"
    };
    let table = c.get(me, table_name)?;
    let label = c.get(table, &c.text(code))?;
    Ok(S(format!("[{}]", c.text(label))))
}

// @as3 ported fe.inter.Ctr.permissKey | Return whether a key code is allowed to be bound by the user.
pub(crate) fn ctr_permiss_key(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let code = to_u32(arg_num(c, args, 0, f64::NAN));
    Ok(B(is_permitted_key_code(code)))
}

// @as3 ported fe.inter.Ctr.requestKey | Begin waiting for a key press and store the callback function.
pub(crate) fn ctr_request_key(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let callback = args.first().cloned().unwrap_or(Null);
    set_prop(c, &me, "setkeyOn", B(true))?;
    set_prop(c, &me, "setkeyRequest", Null)?;
    set_prop(c, &me, "setkeyFun", callback)?;
    Ok(U)
}

// @as3 ported fe.inter.Ctr.requestOk | Record the captured key binding and invoke setkeyFun if set.
pub(crate) fn ctr_request_ok(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let key_request = arg(args, 0);
    set_prop(c, &me, "setkeyOn", B(false))?;
    set_prop(c, &me, "setkeyRequest", key_request)?;
    if get_bool(c, &me, "setkeyFun")? {
        c.call(me, "setkeyFun", vec![])?;
    }
    Ok(U)
}

// @as3 ported fe.inter.Ctr.onMouseMove1 | Update camera target coordinates and GUI hover fades from mouse position.
pub(crate) fn ctr_on_mouse_move1(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let event = arg(args, 0);
    let stage_x_val = c.get(event.clone(), "stageX")?;
    let stage_y_val = c.get(event, "stageY")?;

    let world = c.get(c.class("World"), "w")?;
    let cam = c.get(world.clone(), "cam")?;
    set_prop(c, &cam, "celX", stage_x_val.clone())?;
    set_prop(c, &cam, "celY", stage_y_val.clone())?;

    let gui = c.get(world.clone(), "gui")?;
    if c.truth(gui.clone()) {
        let stage_y = c.num(stage_y_val);
        let mut info_alpha = 1.0;
        let mut swf_stage = None;
        if stage_y < INFO_FADE_TOP_MARGIN {
            let stage = c.get(world.clone(), "swfStage")?;
            let stage_width = get_num(c, &stage, "stageWidth")?;
            if c.num(stage_x_val) > stage_width - INFO_FADE_RIGHT_MARGIN {
                info_alpha = INFO_FADE_ALPHA;
            }
            swf_stage = Some(stage);
        }
        set_prop(c, &gui, "infoAlpha", N(info_alpha))?;

        let show_favs = c.get(world.clone(), "showFavs")?;
        let show_dop = if c.truth(show_favs.clone()) {
            let stage = match swf_stage {
                Some(stage) => stage,
                None => c.get(world, "swfStage")?,
            };
            let stage_height = get_num(c, &stage, "stageHeight")?;
            B(stage_y > stage_height - FAVS_BOTTOM_MARGIN)
        } else {
            show_favs
        };
        set_prop(c, &gui, "showDop", show_dop)?;
    }
    Ok(U)
}

// @as3 ported fe.inter.Ctr.onMouseUp1 | Release the action bound to the left mouse button.
pub(crate) fn ctr_on_mouse_up1(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    release_bound_key(c, &me, "lmb")?;
    Ok(U)
}

// @as3 ported fe.inter.Ctr.onRightMouse | No-op right mouse button handler.
pub(crate) fn ctr_on_right_mouse(_c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    Ok(U)
}

// @as3 ported fe.inter.Ctr.onRightMouseUp1 | Release the action bound to the right mouse button.
pub(crate) fn ctr_on_right_mouse_up1(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    release_bound_key(c, &me, "rmb")?;
    Ok(U)
}

// @as3 ported fe.inter.Ctr.onMiddleMouseUp1 | Release the action bound to the middle mouse button.
pub(crate) fn ctr_on_middle_mouse_up1(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    release_bound_key(c, &me, "mmb")?;
    Ok(U)
}

// @as3 ported fe.inter.Ctr.onKeyboardUpEvent | Clear keyDowns, release bound action, and reset double-tap timer.
pub(crate) fn ctr_on_keyboard_up_event(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let event = arg(args, 0);
    let key_code = c.get(event, "keyCode")?;
    let key_name = c.text(key_code.clone());
    if c.num(key_code) < KEY_CODE_LIMIT {
        let key_downs = c.get(me.clone(), "keyDowns")?;
        set_prop(c, &key_downs, &key_name, B(false))?;
    }
    let keys = c.get(me.clone(), "keys")?;
    if let Some(action_id) = release_key_from(c, &me, &keys, &key_name)?
        && let Some(timer_key) = double_tap_timer(&action_id)
    {
        set_prop(c, &me, timer_key, N(0.0))?;
    }
    Ok(U)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native::test_util::{
        assert_same_prop, assert_same_result, call_legacy, snapshot_props,
    };

    fn prop_order(c: &Runtime, obj: &V) -> Vec<String> {
        let V::Id(id) = c.resolve(obj.clone()) else {
            return vec![];
        };
        c.rows.borrow()[id].order.clone()
    }

    fn setup_world(
        c: &Runtime,
        gui_present: bool,
        show_favs: V,
        stage_dims: Option<(f64, f64)>,
    ) -> (V, Option<V>) {
        let cam = c.object(&[("celX", N(-1.0)), ("celY", N(-1.0))]);
        let gui = if gui_present {
            Some(c.object(&[("infoAlpha", N(0.5)), ("showDop", B(false))]))
        } else {
            None
        };
        let stage = match stage_dims {
            Some((w, h)) => c.object(&[("stageWidth", N(w)), ("stageHeight", N(h))]),
            None => Null,
        };
        let world = c.object(&[
            ("cam", cam.clone()),
            ("gui", gui.clone().unwrap_or(Null)),
            ("showFavs", show_favs),
            ("swfStage", stage),
        ]);
        c.set(c.class("World"), "w", world).unwrap();
        (cam, gui)
    }

    #[test]
    fn pure_helpers_match_expected_tables() {
        assert_eq!(
            keyboard_layout_fields(0),
            Some(
                [
                    ("KeyboardA", "A"),
                    ("KeyboardZ", "Z"),
                    ("KeyboardW", "W"),
                    ("KeyboardQ", "Q"),
                ]
                .as_slice()
            )
        );
        assert_eq!(
            keyboard_layout_fields(1),
            Some(
                [
                    ("KeyboardA", "Q"),
                    ("KeyboardZ", "W"),
                    ("KeyboardW", "Z"),
                    ("KeyboardQ", "A"),
                ]
                .as_slice()
            )
        );
        assert_eq!(keyboard_layout_fields(-1), None);
        assert_eq!(keyboard_layout_fields(2), None);

        assert!(!is_keyboard_code(f64::NAN));
        assert!(!is_keyboard_code(-1.0));
        assert!(!is_keyboard_code(0.0));
        assert!(is_keyboard_code(1.0));
        assert!(is_keyboard_code(65.0));
        assert!(is_keyboard_code(255.0));
        assert!(!is_keyboard_code(256.0));

        let blocked = [9u32, 17, 20, 27, 35, 36, 45, 46];
        for code in 0u32..=120 {
            assert_eq!(
                is_permitted_key_code(code),
                !blocked.contains(&code),
                "keycode {code}"
            );
        }

        assert_eq!(double_tap_timer("keyLeft"), Some("kL_t"));
        assert_eq!(double_tap_timer("keyRight"), Some("kR_t"));
        assert_eq!(double_tap_timer("keySit"), Some("kD_t"));
        assert_eq!(double_tap_timer("keyJump"), None);
        assert_eq!(double_tap_timer(""), None);
    }

    #[test]
    fn test_consol_off() {
        let cn = Runtime::default();
        let cl = Runtime::default();
        let on = cn.instance("Consol");
        let ol = cl.instance("Consol");
        cn.set(on.clone(), "visoff", B(false)).unwrap();
        cl.set(ol.clone(), "visoff", B(false)).unwrap();

        let rn = consol_off(&cn, on.clone(), &[]);
        let rl = call_legacy(&cl, "Consol", "off", ol.clone(), &[]);
        assert_same_result(&rn, &rl, "Consol.off");
        assert_same_prop(&cn, &on, &cl, &ol, "visoff", "Consol.off");
        assert_eq!(cn.get(on, "visoff").unwrap(), B(true));
    }

    #[test]
    fn test_ctr_clear_all() {
        // Test both on full Ctr instances and on fresh objects to verify exact Row::order.
        for use_instance in [true, false] {
            let cn = Runtime::default();
            let cl = Runtime::default();
            let on = if use_instance {
                cn.instance("Ctr")
            } else {
                cn.object(&[])
            };
            let ol = if use_instance {
                cl.instance("Ctr")
            } else {
                cl.object(&[])
            };
            for &key in ALL_KEY_FLAGS {
                cn.set(on.clone(), key, B(true)).unwrap();
                cl.set(ol.clone(), key, B(true)).unwrap();
            }
            // Also verify unrelated flags remain untouched.
            cn.set(on.clone(), "keyRun", B(true)).unwrap();
            cl.set(ol.clone(), "keyRun", B(true)).unwrap();

            let rn = ctr_clear_all(&cn, on.clone(), &[]);
            let rl = call_legacy(&cl, "Ctr", "clearAll", ol.clone(), &[]);
            assert_same_result(&rn, &rl, "Ctr.clearAll");
            assert_eq!(snapshot_props(&cn, &on), snapshot_props(&cl, &ol));
            assert_eq!(prop_order(&cn, &on), prop_order(&cl, &ol));
            assert_eq!(cn.get(on, "keyRun").unwrap(), B(true));
        }

        // Verify order on completely empty objects (keyAttack duplicate in legacy).
        let cn = Runtime::default();
        let cl = Runtime::default();
        let on = cn.object(&[]);
        let ol = cl.object(&[]);
        let rn = ctr_clear_all(&cn, on.clone(), &[]);
        let rl = call_legacy(&cl, "Ctr", "clearAll", ol.clone(), &[]);
        assert_same_result(&rn, &rl, "Ctr.clearAll empty");
        assert_eq!(snapshot_props(&cn, &on), snapshot_props(&cl, &ol));
        assert_eq!(prop_order(&cn, &on), prop_order(&cl, &ol));
    }

    #[test]
    fn test_ctr_set_keyboard() {
        let cases: &[V] = &[
            N(0.0),
            N(1.0),
            N(2.0),
            N(-1.0),
            N(f64::NAN),
            s("0"),
            s("1"),
            B(false),
            B(true),
            Null,
            U,
        ];
        for mode in cases {
            let cn = Runtime::default();
            let cl = Runtime::default();
            // Use untyped objects so Null/U aren't coerced to 0 by Ctr's `int` field annotation.
            let on = cn.object(&[
                ("keyboardMode", mode.clone()),
                ("KeyboardA", N(-1.0)),
                ("KeyboardZ", N(-1.0)),
                ("KeyboardW", N(-1.0)),
                ("KeyboardQ", N(-1.0)),
            ]);
            let ol = cl.object(&[
                ("keyboardMode", mode.clone()),
                ("KeyboardA", N(-1.0)),
                ("KeyboardZ", N(-1.0)),
                ("KeyboardW", N(-1.0)),
                ("KeyboardQ", N(-1.0)),
            ]);

            let rn = ctr_set_keyboard(&cn, on.clone(), &[]);
            let rl = call_legacy(&cl, "Ctr", "setKeyboard", ol.clone(), &[]);
            assert_same_result(&rn, &rl, &format!("Ctr.setKeyboard({mode:?})"));
            assert_eq!(snapshot_props(&cn, &on), snapshot_props(&cl, &ol));
        }

        // Also test on real Ctr instances with modes 0 and 1.
        for mode in [0.0, 1.0] {
            let cn = Runtime::default();
            let cl = Runtime::default();
            let on = cn.instance("Ctr");
            let ol = cl.instance("Ctr");
            cn.set(on.clone(), "keyboardMode", N(mode)).unwrap();
            cl.set(ol.clone(), "keyboardMode", N(mode)).unwrap();
            let rn = ctr_set_keyboard(&cn, on.clone(), &[]);
            let rl = call_legacy(&cl, "Ctr", "setKeyboard", ol.clone(), &[]);
            assert_same_result(&rn, &rl, "Ctr.setKeyboard instance");
            for key in ["KeyboardA", "KeyboardZ", "KeyboardW", "KeyboardQ"] {
                assert_same_prop(&cn, &on, &cl, &ol, key, "Ctr.setKeyboard instance");
            }
        }
    }

    #[test]
    fn test_ctr_step() {
        let cases = [
            // (kR_t, kL_t, kD_t, scr_t, has_scrd, has_scru)
            (0.0, 99.0, 100.0, 0.0, true, true),
            (150.0, -5.0, 50.0, 2.0, true, true),
            (10.0, 20.0, 30.0, 1.0, true, true),
            (10.0, 20.0, 30.0, 1.0, true, false),
            (10.0, 20.0, 30.0, 1.0, false, true),
            (10.0, 20.0, 30.0, 1.0, false, false),
        ];
        for (kr, kl, kd, scr, has_scrd, has_scru) in cases {
            let cn = Runtime::default();
            let cl = Runtime::default();
            let on = cn.instance("Ctr");
            let ol = cl.instance("Ctr");
            for (c, o) in [(&cn, &on), (&cl, &ol)] {
                c.set(o.clone(), "kR_t", N(kr)).unwrap();
                c.set(o.clone(), "kL_t", N(kl)).unwrap();
                c.set(o.clone(), "kD_t", N(kd)).unwrap();
                c.set(o.clone(), "scr_t", N(scr)).unwrap();
                c.set(o.clone(), "keyScrDown", B(true)).unwrap();
                c.set(o.clone(), "keyScrUp", B(true)).unwrap();
                let keys = c.array(vec![]);
                if has_scrd {
                    let b = c.object(&[("id", s("keyScrDown"))]);
                    c.set(keys.clone(), "scrd", b).unwrap();
                }
                if has_scru {
                    let b = c.object(&[("id", s("keyScrUp"))]);
                    c.set(keys.clone(), "scru", b).unwrap();
                }
                c.set(o.clone(), "keys", keys).unwrap();
            }

            let rn = ctr_step(&cn, on.clone(), &[]);
            let rl = call_legacy(&cl, "Ctr", "step", ol.clone(), &[]);
            assert_same_result(&rn, &rl, "Ctr.step");
            for key in ["kR_t", "kL_t", "kD_t", "scr_t", "keyScrDown", "keyScrUp"] {
                assert_same_prop(&cn, &on, &cl, &ol, key, "Ctr.step");
            }
        }
    }

    #[test]
    fn test_ctr_update_keys() {
        let cn = Runtime::default();
        let cl = Runtime::default();
        let on = cn.instance("Ctr");
        let ol = cl.instance("Ctr");
        for (c, o) in [(&cn, &on), (&cl, &ol)] {
            let e1 = c.object(&[("id", s("keyLeft")), ("a1", s("65")), ("a2", s("37"))]);
            let e2 = c.object(&[("id", s("keyRight")), ("a1", s("68")), ("a2", Null)]);
            let e3 = c.object(&[("id", s("keyJump")), ("a1", s("")), ("a2", s("32"))]);
            let e4 = c.object(&[("id", s("keyAttack")), ("a1", s("lmb"))]);
            c.set(o.clone(), "keyObj", c.array(vec![e1, e2, e3, e4]))
                .unwrap();
        }

        let rn = ctr_update_keys(&cn, on.clone(), &[]);
        let rl = call_legacy(&cl, "Ctr", "updateKeys", ol.clone(), &[]);
        assert_same_result(&rn, &rl, "Ctr.updateKeys");

        let kn = cn.get(on, "keys").unwrap();
        let kl = cl.get(ol, "keys").unwrap();
        assert_eq!(prop_order(&cn, &kn), prop_order(&cl, &kl));
        for k in ["65", "37", "68", "32", "lmb", "", "null"] {
            let en = cn.get(kn.clone(), k).unwrap();
            let el = cl.get(kl.clone(), k).unwrap();
            assert_eq!(
                snapshot_props(&cn, &en),
                snapshot_props(&cl, &el),
                "key {k}"
            );
        }
    }

    #[test]
    fn test_ctr_goto_def() {
        let xml_src = concat!(
            "<keys>",
            "<key id='keyLeft' def='65' alt='37'/>",
            "<key id='keyJump' def='32'/>",
            "<key id='keyAttack' alt='lmb'/>",
            "<key id='keyEmpty' def='' alt=''/>",
            "<key id='keyNone'/>",
            "</keys>"
        );
        let cn = Runtime::default();
        let cl = Runtime::default();
        let on = cn.instance("Ctr");
        let ol = cl.instance("Ctr");
        cn.set(on.clone(), "keyXML", cn.xml(xml_src).unwrap())
            .unwrap();
        cl.set(ol.clone(), "keyXML", cl.xml(xml_src).unwrap())
            .unwrap();

        let rn = ctr_goto_def(&cn, on.clone(), &[]);
        let rl = call_legacy(&cl, "Ctr", "gotoDef", ol.clone(), &[]);
        assert_same_result(&rn, &rl, "Ctr.gotoDef");

        let obj_n = cn.get(on.clone(), "keyObj").unwrap();
        let obj_l = cl.get(ol.clone(), "keyObj").unwrap();
        let items_n = cn.items(obj_n, true).unwrap();
        let items_l = cl.items(obj_l, true).unwrap();
        assert_eq!(items_n.len(), items_l.len());
        for (i, (a, b)) in items_n.iter().zip(items_l.iter()).enumerate() {
            assert_eq!(
                snapshot_props(&cn, a),
                snapshot_props(&cl, b),
                "keyObj[{i}]"
            );
        }

        let ids_n = cn.get(on, "keyIds").unwrap();
        let ids_l = cl.get(ol, "keyIds").unwrap();
        assert_eq!(prop_order(&cn, &ids_n), prop_order(&cl, &ids_l));
        for id in ["keyLeft", "keyJump", "keyAttack", "keyEmpty", "keyNone"] {
            let a = cn.get(ids_n.clone(), id).unwrap();
            let b = cl.get(ids_l.clone(), id).unwrap();
            assert_eq!(
                snapshot_props(&cn, &a),
                snapshot_props(&cl, &b),
                "keyIds[{id}]"
            );
        }
    }

    #[test]
    fn test_ctr_save() {
        let cn = Runtime::default();
        let cl = Runtime::default();
        let on = cn.instance("Ctr");
        let ol = cl.instance("Ctr");
        for (c, o) in [(&cn, &on), (&cl, &ol)] {
            let ids = c.array(vec![]);
            c.set(
                ids.clone(),
                "keyLeft",
                c.object(&[("id", s("keyLeft")), ("a1", s("65")), ("a2", s("37"))]),
            )
            .unwrap();
            c.set(
                ids.clone(),
                "keyJump",
                c.object(&[("id", s("keyJump")), ("a1", s("32"))]),
            )
            .unwrap();
            c.set(o.clone(), "keyIds", ids).unwrap();
        }

        let saved_n = ctr_save(&cn, on, &[]).unwrap();
        let saved_l = call_legacy(&cl, "Ctr", "save", ol, &[]).unwrap();
        assert_eq!(prop_order(&cn, &saved_n), prop_order(&cl, &saved_l));
        for id in ["keyLeft", "keyJump"] {
            let a = cn.get(saved_n.clone(), id).unwrap();
            let b = cl.get(saved_l.clone(), id).unwrap();
            assert_eq!(
                snapshot_props(&cn, &a),
                snapshot_props(&cl, &b),
                "save[{id}]"
            );
        }
    }

    #[test]
    fn test_ctr_check_key() {
        let inputs: &[Vec<V>] = &[
            vec![],
            vec![Null],
            vec![U],
            vec![s("65")],
            vec![s("37")],
            vec![N(68.0)],
            vec![s("999")],
        ];
        for args in inputs {
            let cn = Runtime::default();
            let cl = Runtime::default();
            let on = cn.instance("Ctr");
            let ol = cl.instance("Ctr");
            for (c, o) in [(&cn, &on), (&cl, &ol)] {
                let ids = c.array(vec![]);
                c.set(
                    ids.clone(),
                    "keyLeft",
                    c.object(&[("a1", s("65")), ("a2", s("37"))]),
                )
                .unwrap();
                c.set(
                    ids.clone(),
                    "keyRight",
                    c.object(&[("a1", s("68")), ("a2", s("65"))]),
                )
                .unwrap();
                c.set(ids.clone(), "empty", Null).unwrap();
                c.set(o.clone(), "keyIds", ids).unwrap();
            }

            let rn = ctr_check_key(&cn, on.clone(), args);
            let rl = call_legacy(&cl, "Ctr", "checkKey", ol.clone(), args);
            assert_same_result(&rn, &rl, &format!("Ctr.checkKey({args:?})"));

            let ids_n = cn.get(on, "keyIds").unwrap();
            let ids_l = cl.get(ol, "keyIds").unwrap();
            for id in ["keyLeft", "keyRight"] {
                let a = cn.get(ids_n.clone(), id).unwrap();
                let b = cl.get(ids_l.clone(), id).unwrap();
                assert_eq!(
                    snapshot_props(&cn, &a),
                    snapshot_props(&cl, &b),
                    "checkKey({args:?}).{id}"
                );
            }
        }
    }

    #[test]
    fn test_ctr_ret_key() {
        let cases: &[Vec<V>] = &[
            vec![],
            vec![s("missing")],
            vec![s("bothNull")],
            vec![s("kbdA1")],
            vec![s("kbdA2Fallback")],
            vec![s("boundary0")],
            vec![s("boundary255")],
            vec![s("boundary256")],
            vec![s("mouse")],
        ];
        for args in cases {
            let cn = Runtime::default();
            let cl = Runtime::default();
            let on = cn.instance("Ctr");
            let ol = cl.instance("Ctr");
            for (c, o) in [(&cn, &on), (&cl, &ol)] {
                let key_names = c.array(vec![]);
                c.set(key_names.clone(), "65", s("A")).unwrap();
                c.set(key_names.clone(), "37", s("LEFT")).unwrap();
                c.set(key_names.clone(), "255", s("MAX")).unwrap();
                let mb_names = c.array(vec![]);
                c.set(mb_names.clone(), "0", s("ZERO")).unwrap();
                c.set(mb_names.clone(), "256", s("OVER")).unwrap();
                c.set(mb_names.clone(), "lmb", s("LMB")).unwrap();

                let ids = c.array(vec![]);
                c.set(
                    ids.clone(),
                    "bothNull",
                    c.object(&[("a1", Null), ("a2", U)]),
                )
                .unwrap();
                c.set(
                    ids.clone(),
                    "kbdA1",
                    c.object(&[("a1", s("65")), ("a2", s("37"))]),
                )
                .unwrap();
                c.set(
                    ids.clone(),
                    "kbdA2Fallback",
                    c.object(&[("a1", Null), ("a2", s("37"))]),
                )
                .unwrap();
                c.set(ids.clone(), "boundary0", c.object(&[("a1", s("0"))]))
                    .unwrap();
                c.set(ids.clone(), "boundary255", c.object(&[("a1", s("255"))]))
                    .unwrap();
                c.set(ids.clone(), "boundary256", c.object(&[("a1", s("256"))]))
                    .unwrap();
                c.set(ids.clone(), "mouse", c.object(&[("a1", s("lmb"))]))
                    .unwrap();

                c.set(o.clone(), "keyNames", key_names).unwrap();
                c.set(o.clone(), "mbNames", mb_names).unwrap();
                c.set(o.clone(), "keyIds", ids).unwrap();
            }

            let rn = ctr_ret_key(&cn, on, args);
            let rl = call_legacy(&cl, "Ctr", "retKey", ol, args);
            assert_same_result(&rn, &rl, &format!("Ctr.retKey({args:?})"));
        }
    }

    #[test]
    fn test_ctr_permiss_key() {
        let cn = Runtime::default();
        let cl = Runtime::default();
        let on = cn.instance("Ctr");
        let ol = cl.instance("Ctr");

        // Exhaustively check key codes 0..=120.
        for code in 0u32..=120 {
            let args = [N(code as f64)];
            let rn = ctr_permiss_key(&cn, on.clone(), &args);
            let rl = call_legacy(&cl, "Ctr", "permissKey", ol.clone(), &args);
            assert_same_result(&rn, &rl, &format!("Ctr.permissKey({code})"));
        }

        // Check omitted, non-numeric, fractional, negative, and wrapping uint inputs.
        let extra: &[Vec<V>] = &[
            vec![],
            vec![Null],
            vec![U],
            vec![N(f64::NAN)],
            vec![N(9.9)],
            vec![N(-1.0)],
            vec![N(4_294_967_305.0)], // 2^32 + 9 -> wraps to TAB (9)
            vec![s("27")],
            vec![s("0x1b")],
            vec![s("65")],
        ];
        for args in extra {
            let rn = ctr_permiss_key(&cn, on.clone(), args);
            let rl = call_legacy(&cl, "Ctr", "permissKey", ol.clone(), args);
            assert_same_result(&rn, &rl, &format!("Ctr.permissKey({args:?})"));
        }
    }

    #[test]
    fn test_ctr_request_key_and_request_ok() {
        // requestKey with callback and omitted callback.
        for with_cb in [true, false] {
            let cn = Runtime::default();
            let cl = Runtime::default();
            let on = cn.instance("Ctr");
            let ol = cl.instance("Ctr");
            let cb_n = cn.get(cn.instance("Consol"), "off").unwrap();
            let cb_l = cl.get(cl.instance("Consol"), "off").unwrap();
            let args_n = if with_cb { vec![cb_n] } else { vec![] };
            let args_l = if with_cb { vec![cb_l] } else { vec![] };

            cn.set(on.clone(), "setkeyRequest", s("old")).unwrap();
            cl.set(ol.clone(), "setkeyRequest", s("old")).unwrap();

            let rn = ctr_request_key(&cn, on.clone(), &args_n);
            let rl = call_legacy(&cl, "Ctr", "requestKey", ol.clone(), &args_l);
            assert_same_result(&rn, &rl, "Ctr.requestKey");
            assert_same_prop(&cn, &on, &cl, &ol, "setkeyOn", "Ctr.requestKey");
            assert_same_prop(&cn, &on, &cl, &ol, "setkeyRequest", "Ctr.requestKey");
            if !with_cb {
                assert_same_prop(&cn, &on, &cl, &ol, "setkeyFun", "Ctr.requestKey");
            }
        }

        // requestOk with callback firing and with Null callback.
        for with_cb in [true, false] {
            let cn = Runtime::default();
            let cl = Runtime::default();
            let on = cn.instance("Ctr");
            let ol = cl.instance("Ctr");
            let cons_n = cn.instance("Consol");
            let cons_l = cl.instance("Consol");
            cn.set(cons_n.clone(), "visoff", B(false)).unwrap();
            cl.set(cons_l.clone(), "visoff", B(false)).unwrap();
            cn.set(on.clone(), "setkeyOn", B(true)).unwrap();
            cl.set(ol.clone(), "setkeyOn", B(true)).unwrap();
            if with_cb {
                let cb_n = cn.get(cons_n.clone(), "off").unwrap();
                let cb_l = cl.get(cons_l.clone(), "off").unwrap();
                cn.set(on.clone(), "setkeyFun", cb_n).unwrap();
                cl.set(ol.clone(), "setkeyFun", cb_l).unwrap();
            } else {
                cn.set(on.clone(), "setkeyFun", Null).unwrap();
                cl.set(ol.clone(), "setkeyFun", Null).unwrap();
            }

            let rn = ctr_request_ok(&cn, on.clone(), &[s("65")]);
            let rl = call_legacy(&cl, "Ctr", "requestOk", ol.clone(), &[s("65")]);
            assert_same_result(&rn, &rl, "Ctr.requestOk");
            assert_same_prop(&cn, &on, &cl, &ol, "setkeyOn", "Ctr.requestOk");
            assert_same_prop(&cn, &on, &cl, &ol, "setkeyRequest", "Ctr.requestOk");
            assert_same_prop(
                &cn,
                &cons_n,
                &cl,
                &cons_l,
                "visoff",
                "Ctr.requestOk callback",
            );
            assert_eq!(cn.get(cons_n, "visoff").unwrap(), B(with_cb));
        }
    }

    #[test]
    fn test_ctr_on_mouse_move1() {
        let cases = [
            // (stageX, stageY, gui_present, show_favs, stage_dims)
            (401.0, 99.0, true, B(true), Some((800.0, 600.0))),
            (400.0, 99.0, true, B(true), Some((800.0, 600.0))),
            (500.0, 100.0, true, B(false), None), // short-circuits both swfStage reads
            (100.0, 586.0, true, B(true), Some((800.0, 600.0))),
            (100.0, 585.0, true, B(true), Some((800.0, 600.0))),
            (100.0, 590.0, true, N(0.0), Some((800.0, 600.0))),
            (123.0, 456.0, false, B(true), None),
        ];
        for (sx, sy, gui_present, show_favs, stage_dims) in cases {
            let cn = Runtime::default();
            let cl = Runtime::default();
            let on = cn.instance("Ctr");
            let ol = cl.instance("Ctr");
            let (cam_n, gui_n) = setup_world(&cn, gui_present, show_favs.clone(), stage_dims);
            let (cam_l, gui_l) = setup_world(&cl, gui_present, show_favs, stage_dims);
            let ev_n = cn.object(&[("stageX", N(sx)), ("stageY", N(sy))]);
            let ev_l = cl.object(&[("stageX", N(sx)), ("stageY", N(sy))]);

            let rn = ctr_on_mouse_move1(&cn, on, &[ev_n]);
            let rl = call_legacy(&cl, "Ctr", "onMouseMove1", ol, &[ev_l]);
            assert_same_result(&rn, &rl, "Ctr.onMouseMove1");
            assert_same_prop(&cn, &cam_n, &cl, &cam_l, "celX", "cam");
            assert_same_prop(&cn, &cam_n, &cl, &cam_l, "celY", "cam");
            if let (Some(gn), Some(gl)) = (gui_n, gui_l) {
                assert_same_prop(&cn, &gn, &cl, &gl, "infoAlpha", "gui");
                assert_same_prop(&cn, &gn, &cl, &gl, "showDop", "gui");
            }
        }
    }

    #[test]
    fn test_ctr_mouse_handlers() {
        type HandlerCase = (&'static str, &'static str, &'static str, crate::Method);
        let handlers: [HandlerCase; 3] = [
            ("onMouseUp1", "lmb", "keyAttack", ctr_on_mouse_up1),
            ("onRightMouseUp1", "rmb", "keyDef", ctr_on_right_mouse_up1),
            (
                "onMiddleMouseUp1",
                "mmb",
                "keyGrenad",
                ctr_on_middle_mouse_up1,
            ),
        ];
        for (method, bind_key, action_id, native_fn) in handlers {
            for bound in [true, false] {
                let cn = Runtime::default();
                let cl = Runtime::default();
                let on = cn.instance("Ctr");
                let ol = cl.instance("Ctr");
                for (c, o) in [(&cn, &on), (&cl, &ol)] {
                    c.set(o.clone(), action_id, B(true)).unwrap();
                    let keys = c.array(vec![]);
                    if bound {
                        let b = c.object(&[("id", s(action_id))]);
                        c.set(keys.clone(), bind_key, b).unwrap();
                    }
                    c.set(o.clone(), "keys", keys).unwrap();
                }

                let rn = native_fn(&cn, on.clone(), &[cn.object(&[])]);
                let rl = call_legacy(&cl, "Ctr", method, ol.clone(), &[cl.object(&[])]);
                assert_same_result(&rn, &rl, method);
                assert_same_prop(&cn, &on, &cl, &ol, action_id, method);
                assert_eq!(cn.get(on, action_id).unwrap(), B(!bound));
            }
        }

        // onRightMouse is a no-op.
        let cn = Runtime::default();
        let cl = Runtime::default();
        let on = cn.instance("Ctr");
        let ol = cl.instance("Ctr");
        let rn = ctr_on_right_mouse(&cn, on.clone(), &[cn.object(&[])]);
        let rl = call_legacy(&cl, "Ctr", "onRightMouse", ol.clone(), &[cl.object(&[])]);
        assert_same_result(&rn, &rl, "Ctr.onRightMouse");
        assert_eq!(snapshot_props(&cn, &on), snapshot_props(&cl, &ol));
    }

    #[test]
    fn test_ctr_on_keyboard_up_event() {
        let cases: &[(V, Option<&str>)] = &[
            (N(0.0), Some("keyLeft")),
            (N(65.0), Some("keyLeft")),
            (N(68.0), Some("keyRight")),
            (N(83.0), Some("keySit")),
            (N(32.0), Some("keyJump")),
            (N(90.0), None),
            (N(255.0), Some("keyLeft")),
            (N(256.0), Some("keyJump")),
            (N(f64::NAN), None),
            (s("65"), Some("keyLeft")),
        ];
        for (key_code, action_opt) in cases {
            let cn = Runtime::default();
            let cl = Runtime::default();
            let on = cn.instance("Ctr");
            let ol = cl.instance("Ctr");
            for (c, o) in [(&cn, &on), (&cl, &ol)] {
                let key_downs = c.array(vec![]);
                let key_name = c.text(key_code.clone());
                c.set(key_downs.clone(), &key_name, B(true)).unwrap();
                c.set(o.clone(), "keyDowns", key_downs).unwrap();

                let keys = c.array(vec![]);
                if let Some(action) = action_opt {
                    c.set(o.clone(), action, B(true)).unwrap();
                    c.set(keys.clone(), &key_name, c.object(&[("id", s(action))]))
                        .unwrap();
                }
                c.set(o.clone(), "keys", keys).unwrap();
                c.set(o.clone(), "kL_t", N(42.0)).unwrap();
                c.set(o.clone(), "kR_t", N(43.0)).unwrap();
                c.set(o.clone(), "kD_t", N(44.0)).unwrap();
            }

            let ev_n = cn.object(&[("keyCode", key_code.clone())]);
            let ev_l = cl.object(&[("keyCode", key_code.clone())]);
            let rn = ctr_on_keyboard_up_event(&cn, on.clone(), &[ev_n]);
            let rl = call_legacy(&cl, "Ctr", "onKeyboardUpEvent", ol.clone(), &[ev_l]);
            assert_same_result(&rn, &rl, &format!("Ctr.onKeyboardUpEvent({key_code:?})"));

            let key_name = cn.text(key_code.clone());
            let kd_n = cn.get(on.clone(), "keyDowns").unwrap();
            let kd_l = cl.get(ol.clone(), "keyDowns").unwrap();
            assert_same_prop(&cn, &kd_n, &cl, &kd_l, &key_name, "keyDowns");
            for prop in [
                "keyLeft", "keyRight", "keySit", "keyJump", "kL_t", "kR_t", "kD_t",
            ] {
                assert_same_prop(&cn, &on, &cl, &ol, prop, "Ctr.onKeyboardUpEvent");
            }
        }
    }
}
