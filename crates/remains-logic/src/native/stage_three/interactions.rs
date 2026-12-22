use super::*;

// @as3 ported fe.serv.Interact.move | Rust implementation with shared game objects.
pub(super) fn interact_move(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let num = |key| get_num(c, &me, key);
    let state = num("moveSt")?;
    if !get_bool(c, &me, "isMove")? || state <= 0. {
        return Ok(U);
    }
    let time = num("t_move")?;
    let wait = num("tStay")?;
    let travel = num("tMove")?;
    let mut dt = num("dt_move")?;
    if dt < 1. {
        dt += 0.1;
        c.set(me.clone(), "dt_move", N(dt))?;
    }
    let (moving, fraction, stop) = platform_phase(time, wait, travel, state);
    let was_moving = get_bool(c, &me, "moveP")?;
    c.set(me.clone(), "moveP", B(moving))?;
    if stop {
        c.set(me.clone(), "moveSt", N(0.))?;
    }
    if moving != was_moving {
        c.call(
            me.clone(),
            "sound",
            vec![s(if moving { "move" } else { "stop" })],
        )?;
    }
    let lerp = |start, end| -> Result<V> {
        let a = num(start)?;
        Ok(N(a + (num(end)? - a) * fraction))
    };
    let x = lerp("begX", "endX")?;
    let y = lerp("begY", "endY")?;
    c.call(
        c.get(me.clone(), "owner")?,
        "bindMove",
        vec![x.clone(), y.clone()],
    )?;
    c.set(me.clone(), "X", x)?;
    c.set(me.clone(), "Y", y)?;
    let next = time + dt;
    c.set(
        me,
        "t_move",
        N(if next >= 2. * (wait + travel) {
            0.
        } else {
            next
        }),
    )?;
    Ok(U)
}

// @as3 ported fe.serv.NPC.init | Rust implementation with shared game objects.
pub(super) fn npc_init(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if c.equal(c.get(me.clone(), "id")?, s("calam")) {
        if (c.equal(c.get(me.clone(), "rep")?, N(0.0))
            || (c.num(c.call(me.clone(), "trig", vec![s("rbl_visited")])?) > 0.0))
        {
            c.set(me.clone(), "hidden", B(true))?;
        }
        if c.equal(c.get(me.clone(), "rep")?, N(1.0)) {
            c.set(
                c.cast(c.get(me.clone(), "owner")?, "UnitNPC", false),
                "aiTip",
                s("agro"),
            )?;
        }
    }
    if c.equal(c.get(me.clone(), "id")?, s("steel2")) {
        c.call(me.clone(), "refresh", vec![])?;
    }
    Ok(U)
}

// @as3 ported fe.unit.Coord.step | Rust implementation with shared game objects.
pub(super) fn coord_step(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_1 = U;
    {
        let receiver = me.clone();
        let field = "t1";
        let old = c.get(receiver.clone(), field)?;
        c.set(receiver, field, c.bin("-", old, N(1.0)))?;
    }
    if (get_num(c, &me, "t1")? <= 0.0) {
        c.set(
            me.clone(),
            "t1",
            N((c.num(c.bin("+", N(c.random() * 60.0), N(150.0)))).floor()),
        )?;
        value_1 = N(1.0);
        while (c.num(value_1.clone()) <= 3.0) {
            c.tick()?;
            {
                let receiver = me.clone();
                let field = "tr";
                let old = c.get(receiver.clone(), field)?;
                c.set(receiver, field, c.bin("+", old, N(1.0)))?;
            }
            if (get_num(c, &me, "tr")? > 3.0) {
                c.set(me.clone(), "tr", N(1.0))?;
            }
            if get_bool(
                c,
                &me,
                &c.text(c.bin("+", s("liv"), c.get(me.clone(), "tr")?)),
            )? {
                break;
            }
            value_1 = c.bin("+", value_1.clone(), N(1.0));
        }
    }
    {
        let receiver = me.clone();
        let field = "t2";
        let old = c.get(receiver.clone(), field)?;
        c.set(receiver, field, c.bin("-", old, N(1.0)))?;
    }
    if c.equal(c.get(me.clone(), "t2")?, N(75.0)) {
        value_1 = N(1.0);
        while c.truth(c.bin("<=", value_1.clone(), c.get(me.clone(), "kolAll")?)) {
            c.tick()?;
            c.call(
                c.get(me.clone(), "loc")?,
                "allAct",
                vec![
                    Null,
                    if get_bool(c, &c.get(me.clone(), "opened")?, &c.text(value_1.clone()))? {
                        s("red")
                    } else {
                        s("green")
                    },
                    c.bin("+", s("a"), value_1.clone()),
                ],
            )?;
            value_1 = c.bin("+", value_1.clone(), N(1.0));
        }
    }
    if c.equal(c.get(me.clone(), "t2")?, N(0.0)) {
        value_1 = N(1.0);
        while c.truth(c.bin("<=", value_1.clone(), c.get(me.clone(), "kolAll")?)) {
            c.tick()?;
            c.call(
                c.get(me.clone(), "loc")?,
                "allAct",
                vec![
                    Null,
                    if get_bool(c, &c.get(me.clone(), "opened")?, &c.text(value_1.clone()))? {
                        s("open")
                    } else {
                        s("close")
                    },
                    c.bin("+", s("a"), value_1.clone()),
                ],
            )?;
            value_1 = c.bin("+", value_1.clone(), N(1.0));
        }
        c.set(me.clone(), "t2", N(300.0))?;
        c.call(me.clone(), "rndOpened", vec![])?;
    }
    Ok(U)
}

// @as3 ported fe.unit.Effect.checkT | Rust implementation with shared game objects.
pub(super) fn effect_check_t(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_1 = U;
    if (get_num(c, &me, "lvl1")? > 0.0) {
        value_1 = c.get(me.clone(), "lvl")?;
        c.set(me.clone(), "lvl", N(1.0))?;
        if c.truth(c.bin(
            ">",
            N(get_num(c, &me, "t")? / 30.0),
            c.get(me.clone(), "lvl1")?,
        )) {
            c.set(me.clone(), "lvl", N(2.0))?;
        }
        if c.truth(c.bin(
            ">",
            N(get_num(c, &me, "t")? / 30.0),
            c.get(me.clone(), "lvl2")?,
        )) {
            c.set(me.clone(), "lvl", N(3.0))?;
        }
        if c.truth(c.bin(
            ">",
            N(get_num(c, &me, "t")? / 30.0),
            c.get(me.clone(), "lvl3")?,
        )) {
            c.set(me.clone(), "lvl", N(4.0))?;
        }
        if (!c.equal(value_1.clone(), c.get(me.clone(), "lvl")?) && get_bool(c, &me, "params")?) {
            if get_bool(c, &me, "player")? {
                c.call(
                    c.get(
                        c.cast(c.get(me.clone(), "owner")?, "UnitPlayer", false),
                        "pers",
                    )?,
                    "setParameters",
                    vec![],
                )?;
            } else {
                c.call(c.get(me.clone(), "owner")?, "setEffParams", vec![])?;
            }
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.Mine.save | Rust implementation with shared game objects.
pub(super) fn mine_save(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    saves::extend_save(c, me, "Mine", &["tr"])
}

// Each end has its own stop flag. A zero travel time skips both moving phases.
fn platform_phase(t: f64, wait: f64, travel: f64, state: f64) -> (bool, f64, bool) {
    let half = wait + travel;
    if t >= wait && t < half {
        (true, (t - wait) / travel, false)
    } else if t >= half && t < half + wait {
        (false, 1., matches!(state, 1. | 3.))
    } else if t >= half + wait && t < 2. * half {
        (true, (2. * half - t) / travel, false)
    } else {
        (false, 0., t >= 0. && t < wait && matches!(state, 2. | 3.))
    }
}

#[test]
fn platform_stops_and_reverses_at_boundaries() {
    assert_eq!(platform_phase(0., 4., 10., 2.), (false, 0., true));
    assert_eq!(platform_phase(4., 4., 10., 1.), (true, 0., false));
    assert_eq!(platform_phase(14., 4., 10., 1.), (false, 1., true));
    assert_eq!(platform_phase(18., 4., 10., 2.), (true, 1., false));
    assert_eq!(platform_phase(23., 4., 10., 3.), (true, 0.5, false));
    assert_eq!(platform_phase(4., 4., 0., 3.), (false, 1., true));
}
