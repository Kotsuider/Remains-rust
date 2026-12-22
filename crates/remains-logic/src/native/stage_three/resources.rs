use super::*;

// @as3 ported fe.MainMenu.funNewGame | Rust implementation with shared game objects.
pub(super) fn main_menu_fun_new_game(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.set(c.get(me.clone(), "world")?, "mmArmor", B(false))?;
    c.call(me.clone(), "mainLoadOff", vec![])?;
    c.call(me.clone(), "mainNewOn", vec![])?;
    Ok(U)
}

// @as3 ported fe.Obj.err | Rust implementation with shared game objects.
pub(super) fn obj_err(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if get_bool(c, &me, "loc")? {
        c.call(c.get(me.clone(), "loc")?, "remObj", vec![me.clone()])?;
    }
    Ok(c.coerce(
        c.bin("+", s("Error obj "), c.get(me.clone(), "nazv")?),
        "String",
    ))
}

// @as3 ported fe.Pt.err | Rust implementation with shared game objects.
pub(super) fn pt_err(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if get_bool(c, &me, "loc")? {
        c.call(c.get(me.clone(), "loc")?, "remObj", vec![me.clone()])?;
    }
    Ok(c.coerce(Null, "String"))
}

// @as3 ported fe.Res.txt | Rust implementation with shared game objects.
pub(super) fn res_txt(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "String");
    let arg_2 = c.coerce(arg(args, 1), "String");
    let arg_3 = N(f64::from(to_i32(
        c.num(args.get(2).cloned().unwrap_or(N(0.0))),
    )));
    let arg_4 = B(c.truth(args.get(3).cloned().unwrap_or(B(false))));
    let mut local_s = c.coerce(Null, "String");
    let mut local_xl = U;
    let mut local_spl = Null;
    let local_tip = c.coerce(arg_1.clone(), "String");
    let local_id = c.coerce(arg_2.clone(), "String");
    let local_razd = N(f64::from(to_i32(c.num(arg_3.clone()))));
    let local_dop = B(c.truth(arg_4.clone()));
    let mut _local_err = U;
    if c.equal(local_id.clone(), s("")) {
        return Ok(s(""));
    }
    match (|| -> Result<()> {
        local_xl = c.select(
            c.get(
                c.get(c.class("Res"), "d")?,
                &c.text(c.get(c.get(c.class("Res"), "clob")?, &c.text(local_tip.clone()))?),
            )?,
            |candidate| {
                Ok(c.truth(B(
                    c.equal(c.get(candidate.clone(), "@id")?, local_id.clone())
                )))
            },
        )?;
        local_s = c.coerce(
            c.get(
                c.get(
                    local_xl.clone(),
                    &c.text(c.get(c.get(c.class("Res"), "clob")?, &c.text(local_razd.clone()))?),
                )?,
                &c.text(N(0.0)),
            )?,
            "String",
        );
        Ok(())
    })() {
        Ok(()) => {}
        Err(Flow::Error(message)) => {
            _local_err = S(message);
        }
        Err(other) => return Err(other),
    }
    if is_nullish(&local_s) {
        match (|| -> Result<()> {
            local_xl = c.select(
                c.get(
                    c.get(c.class("Res"), "e")?,
                    &c.text(c.get(c.get(c.class("Res"), "clob")?, &c.text(local_tip.clone()))?),
                )?,
                |candidate| {
                    Ok(c.truth(B(
                        c.equal(c.get(candidate.clone(), "@id")?, local_id.clone())
                    )))
                },
            )?;
            local_s = c.coerce(
                c.get(
                    c.get(
                        local_xl.clone(),
                        &c.text(
                            c.get(c.get(c.class("Res"), "clob")?, &c.text(local_razd.clone()))?,
                        ),
                    )?,
                    &c.text(N(0.0)),
                )?,
                "String",
            );
            Ok(())
        })() {
            Ok(()) => {}
            Err(Flow::Error(message)) => {
                _local_err = S(message);
            }
            Err(other) => return Err(other),
        }
    }
    if is_nullish(&local_s) {
        if c.equal(local_tip.clone(), s("o")) {
            return Ok(s(""));
        }
        if c.equal(local_razd.clone(), N(0.0)) {
            return Ok(c.coerce(
                c.bin(
                    "+",
                    c.bin(
                        "+",
                        c.bin(
                            "+",
                            s("*"),
                            c.get(c.get(c.class("Res"), "clob")?, &c.text(local_tip.clone()))?,
                        ),
                        s("_"),
                    ),
                    local_id.clone(),
                ),
                "String",
            ));
        }
        return Ok(s(""));
    }
    local_xl = c.get(local_xl.clone(), &c.text(N(0.0)))?;
    if c.equal(c.get(local_xl.clone(), "@m")?, s("1")) {
        local_spl = c.call(local_s.clone(), "split", vec![s("|")])?;
        if (get_num(c, &local_spl, "length")? >= 2.0) {
            local_s = c.coerce(
                c.get(
                    local_spl.clone(),
                    &c.text(
                        if get_bool(c, &c.get(c.class("World"), "w")?, "matFilter")? {
                            N(1.0)
                        } else {
                            N(0.0)
                        },
                    ),
                )?,
                "String",
            );
        }
    }
    if ((c.num(local_razd.clone()) >= 1.0) || c.truth(local_dop.clone())) {
        if c.truth(c.call(c.get(local_xl.clone(), "@s1")?, "length", vec![])?) {
            local_s = c.coerce(
                c.call(
                    c.class("Res"),
                    "addKeys",
                    vec![local_s.clone(), local_xl.clone()],
                )?,
                "String",
            );
        }
        match (|| -> Result<()> {
            if c.truth(c.call(
                c.get(
                    c.get(
                        c.get(
                            local_xl.clone(),
                            &c.text(c.get(
                                c.get(c.class("Res"), "clob")?,
                                &c.text(local_razd.clone()),
                            )?),
                        )?,
                        &c.text(N(0.0)),
                    )?,
                    "@s1",
                )?,
                "length",
                vec![],
            )?) {
                local_s = c.coerce(
                    c.call(
                        c.class("Res"),
                        "addKeys",
                        vec![
                            local_s.clone(),
                            c.get(
                                c.get(
                                    local_xl.clone(),
                                    &c.text(c.get(
                                        c.get(c.class("Res"), "clob")?,
                                        &c.text(local_razd.clone()),
                                    )?),
                                )?,
                                &c.text(N(0.0)),
                            )?,
                        ],
                    )?,
                    "String",
                );
            }
            Ok(())
        })() {
            Ok(()) => {}
            Err(Flow::Error(message)) => {
                _local_err = S(message);
            }
            Err(other) => return Err(other),
        }
        local_s = c.coerce(
            c.call(local_s.clone(), "replaceAll", vec![s("[br]"), s("<br>")])?,
            "String",
        );
        local_s = c.coerce(
            c.call(
                local_s.clone(),
                "replaceAll",
                vec![s("["), s("<span class='yel'>")],
            )?,
            "String",
        );
        local_s = c.coerce(
            c.call(local_s.clone(), "replaceAll", vec![s("]"), s("</span>")])?,
            "String",
        );
    }
    if c.truth(local_dop.clone()) {
        local_s = c.coerce(
            c.call(local_s.clone(), "stripDialogControls", vec![])?,
            "String",
        );
    }
    if ((c.equal(local_tip.clone(), s("f"))
        || (c.equal(local_tip.clone(), s("e")) && c.equal(local_razd.clone(), N(2.0))))
        || ((c.num(local_razd.clone()) >= 1.0)
            && c.truth(c.call(c.get(local_xl.clone(), "@st")?, "length", vec![])?)))
    {
        local_s = c.coerce(
            c.bin(
                "+",
                c.bin(
                    "+",
                    c.bin(
                        "+",
                        c.bin("+", s("<span class = 'r"), c.get(local_xl.clone(), "@st")?),
                        s("'>"),
                    ),
                    local_s.clone(),
                ),
                s("</span>"),
            ),
            "String",
        );
    }
    Ok(c.coerce(local_s.clone(), "String"))
}

// @as3 ported fe.Snd.load | Rust implementation with shared game objects.
pub(super) fn snd_load(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let settings = arg(args, 0);
    let sound = c.class("Snd");
    for key in ["globalVol", "stepVol", "musicVol"] {
        let volume = c.get(settings.clone(), key)?;
        if !is_nullish(&volume) && !c.num(volume.clone()).is_nan() {
            c.set(sound.clone(), key, volume)?;
        }
    }
    if get_bool(c, &sound, "musicCh")? {
        c.call(sound, "updateMusicVol", vec![])?;
    }
    Ok(U)
}
