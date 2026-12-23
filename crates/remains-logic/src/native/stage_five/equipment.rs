use super::*;

// @as3 ported fe.unit.Armor.Armor | Rust implementation with shared game objects.
pub(super) fn armor_armor(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "String");
    let arg_2 = N(f64::from(to_i32(
        c.num(args.get(1).cloned().unwrap_or(N(0.0))),
    )));
    let mut local_i = U;
    let local_nid = c.coerce(arg_1.clone(), "String");
    let local_nlvl = N(f64::from(to_i32(c.num(arg_2.clone()))));
    c.set(me.clone(), "id", local_nid.clone())?;
    c.set(me.clone(), "lvl", local_nlvl.clone())?;
    c.set(
        me.clone(),
        "xml",
        c.get(
            c.select(
                c.get(c.get(c.class("AllData"), "d")?, "armor")?,
                |candidate| {
                    Ok(c.truth(B(
                        c.equal(c.get(candidate.clone(), "@id")?, c.get(me.clone(), "id")?)
                    )))
                },
            )?,
            &c.text(N(0.0)),
        )?,
    )?;
    if c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "@tip")?, "length", vec![])?) {
        c.set(me.clone(), "tip", c.get(c.get(me.clone(), "xml")?, "@tip")?)?;
    }
    if c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "@clo")?, "length", vec![])?) {
        c.set(me.clone(), "clo", c.get(c.get(me.clone(), "xml")?, "@clo")?)?;
    }
    if c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "@hp")?, "length", vec![])?) {
        c.set(
            me.clone(),
            "hp",
            c.set(
                me.clone(),
                "maxhp",
                c.get(c.get(me.clone(), "xml")?, "@hp")?,
            )?,
        )?;
    }
    if c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "@lvl")?, "length", vec![])?) {
        c.set(
            me.clone(),
            "maxlvl",
            c.get(c.get(me.clone(), "xml")?, "@lvl")?,
        )?;
    }
    if c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "@und")?, "length", vec![])?) {
        c.set(me.clone(), "und", B(true))?;
    }
    if c.truth(c.call(
        c.get(c.get(me.clone(), "xml")?, "@norep")?,
        "length",
        vec![],
    )?) {
        c.set(me.clone(), "norep", B(true))?;
    }
    if c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "@h2o")?, "length", vec![])?) {
        c.set(
            me.clone(),
            "h2oMult",
            c.get(c.get(me.clone(), "xml")?, "@h2o")?,
        )?;
    }
    if c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "@tre")?, "length", vec![])?) {
        c.set(me.clone(), "tre", c.get(c.get(me.clone(), "xml")?, "@tre")?)?;
    }
    if c.truth(c.call(
        c.get(c.get(me.clone(), "xml")?, "@melee")?,
        "length",
        vec![],
    )?) {
        c.set(
            me.clone(),
            "meleeMult",
            c.get(c.get(me.clone(), "xml")?, "@melee")?,
        )?;
    }
    if c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "@guns")?, "length", vec![])?) {
        c.set(
            me.clone(),
            "gunsMult",
            c.get(c.get(me.clone(), "xml")?, "@guns")?,
        )?;
    }
    if c.truth(c.call(
        c.get(c.get(me.clone(), "xml")?, "@magic")?,
        "length",
        vec![],
    )?) {
        c.set(
            me.clone(),
            "magicMult",
            c.get(c.get(me.clone(), "xml")?, "@magic")?,
        )?;
    }
    if c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "@crit")?, "length", vec![])?) {
        c.set(
            me.clone(),
            "crit",
            c.get(c.get(me.clone(), "xml")?, "@crit")?,
        )?;
    }
    if c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "@comp")?, "length", vec![])?) {
        c.set(
            me.clone(),
            "idComp",
            c.get(c.get(me.clone(), "xml")?, "@comp")?,
        )?;
    } else {
        c.set(
            me.clone(),
            "idComp",
            c.bin("+", c.get(me.clone(), "id")?, s("_comp")),
        )?;
    }
    if c.truth(c.call(
        c.get(c.get(me.clone(), "xml")?, "@kolcomp")?,
        "length",
        vec![],
    )?) {
        c.set(
            me.clone(),
            "kolComp",
            c.get(c.get(me.clone(), "xml")?, "@kolcomp")?,
        )?;
    }
    c.set(
        me.clone(),
        "price",
        c.get(c.get(me.clone(), "xml")?, "@price")?,
    )?;
    if c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "@sort")?, "length", vec![])?) {
        c.set(
            me.clone(),
            "sort",
            c.get(c.get(me.clone(), "xml")?, "@sort")?,
        )?;
    }
    if c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "@abil")?, "length", vec![])?) {
        c.set(
            me.clone(),
            "abil",
            c.get(c.get(me.clone(), "xml")?, "@abil")?,
        )?;
    }
    if c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "@fly")?, "length", vec![])?) {
        c.set(me.clone(), "ableFly", N(1.0))?;
    }
    if c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "@hide")?, "length", vec![])?) {
        c.set(
            me.clone(),
            "hideMane",
            c.get(c.get(me.clone(), "xml")?, "@hide")?,
        )?;
    }
    c.set(me.clone(), "resist", c.array(vec![]))?;
    local_i = N(0.0);
    while c.truth(c.bin("<", local_i.clone(), c.get(c.class("Unit"), "kolVulners")?)) {
        c.tick()?;
        c.set(
            c.get(me.clone(), "resist")?,
            &c.text(local_i.clone()),
            N(0.0),
        )?;
        local_i = c.bin("+", local_i.clone(), N(1.0));
    }
    if c.equal(c.get(me.clone(), "tip")?, N(1.0)) {
        c.set(
            c.get(me.clone(), "resist")?,
            &c.text(c.get(c.class("Unit"), "D_PINK")?),
            N(-c.num(N(0.5))),
        )?;
    }
    if (get_num(c, &me, "lvl")? >= 0.0) {
        c.call(
            me.clone(),
            "getXmlParam",
            vec![c.get(
                c.get(c.get(me.clone(), "xml")?, "upd")?,
                &c.text(c.get(me.clone(), "lvl")?),
            )?],
        )?;
    } else {
        c.call(
            me.clone(),
            "getXmlParam",
            vec![c.get(c.get(c.get(me.clone(), "xml")?, "upd")?, &c.text(N(0.0)))?],
        )?;
    }
    Ok(U)
}

// @as3 ported fe.unit.Armor.upgrade | Rust implementation with shared game objects.
pub(super) fn armor_upgrade(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let mut value_1 = U;
    if c.truth(c.bin(
        ">=",
        c.get(me.clone(), "lvl")?,
        c.get(me.clone(), "maxlvl")?,
    )) {
        return Ok(U);
    }
    {
        let receiver = me.clone();
        let field = "lvl";
        let old = c.get(receiver.clone(), field)?;
        c.set(receiver, field, c.bin("+", old, N(1.0)))?;
    }
    value_1 = N(0.0);
    while c.truth(c.bin("<", value_1.clone(), c.get(c.class("Unit"), "kolVulners")?)) {
        c.tick()?;
        c.set(
            c.get(me.clone(), "resist")?,
            &c.text(value_1.clone()),
            N(0.0),
        )?;
        value_1 = c.bin("+", value_1.clone(), N(1.0));
    }
    c.call(
        me.clone(),
        "getXmlParam",
        vec![c.get(
            c.get(c.get(me.clone(), "xml")?, "upd")?,
            &c.text(c.get(me.clone(), "lvl")?),
        )?],
    )?;
    Ok(U)
}

// @as3 ported fe.unit.Invent.nextItem | Rust implementation with shared game objects.
pub(super) fn invent_next_item(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let step = arg_i32(c, args, 0, 1);
    let count = to_i32(get_num(c, &me, "cItemMax")?);
    let mut slot = to_i32(get_num(c, &me, "cItem")?);
    for _ in 0..count {
        c.tick()?;
        slot = match slot.saturating_add(step) {
            next if next >= count => 0,
            next if next < 0 => count - 1,
            next => next,
        };
        let id = c.get(c.get(me.clone(), "itemsId")?, &slot.to_string())?;
        let item = c.get(c.get(me.clone(), "items")?, &c.text(id))?;
        if get_num(c, &item, "kol")? > 0. {
            c.set(me.clone(), "cItem", N(f64::from(slot)))?;
            break;
        }
    }
    c.call(
        c.get(c.get(c.class("World"), "w")?, "gui")?,
        "setItems",
        vec![],
    )?;
    Ok(U)
}

// @as3 ported fe.unit.Invent.repWeapon | Rust implementation with shared game objects.
pub(super) fn invent_rep_weapon(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let arg_2 = N(c.num(args.get(1).cloned().unwrap_or(N(1.0))));
    let mut value_3 = U;
    if (((c.truth(arg_1.clone()) && (get_num(c, &arg_1, "tip")? > 0.0))
        && (get_num(c, &arg_1, "tip")? < 4.0))
        && (get_num(c, &arg_1, "rep_eff")? > 0.0))
    {
        if c.truth(c.bin(
            "<",
            c.get(arg_1.clone(), "hp")?,
            c.get(arg_1.clone(), "maxhp")?,
        )) {
            value_3 = N(((get_num(c, &arg_1, "maxhp")?
                * get_num(c, &c.get(c.get(me.clone(), "gg")?, "pers")?, "repairMult")?)
                * get_num(c, &arg_1, "rep_eff")?)
                * c.num(arg_2.clone()));
            c.call(arg_1.clone(), "repair", vec![value_3.clone()])?;
            c.call(
                c.get(c.get(c.class("World"), "w")?, "gui")?,
                "infoText",
                vec![
                    s("repairWeapon"),
                    c.get(arg_1.clone(), "nazv")?,
                    c.call(
                        c.class("Math"),
                        "round",
                        vec![N((get_num(c, &arg_1, "hp")?
                            / get_num(c, &arg_1, "maxhp")?)
                            * 100.0)],
                    )?,
                ],
            )?;
            c.call(
                c.get(c.get(c.class("World"), "w")?, "gui")?,
                "setWeapon",
                vec![],
            )?;
            return Ok(B(true));
        }
        c.call(
            c.get(c.get(c.class("World"), "w")?, "gui")?,
            "infoText",
            vec![s("noRepair")],
        )?;
        return Ok(B(false));
    }
    c.call(
        c.get(c.get(c.class("World"), "w")?, "gui")?,
        "infoText",
        vec![s("noRepair2")],
    )?;
    Ok(B(false))
}

// @as3 ported fe.unit.Invent.repairWeapon | Rust implementation with shared game objects.
pub(super) fn invent_repair_weapon(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "String");
    let arg_2 = N(f64::from(to_i32(c.num(arg(args, 1)))));
    let mut value_5 = N(f64::NAN);
    let mut value_3 = U;
    let mut value_4 = U;
    if (c.equal(arg_2.clone(), U) || c.num(arg_2.clone()).is_nan()) {
        return Ok(U);
    }
    value_3 = c.get(
        c.cast(
            c.get(c.get(me.clone(), "weapons")?, &c.text(arg_1.clone()))?,
            "Weapon",
            false,
        ),
        "hp",
    )?;
    value_4 = c.call(
        c.class("Math"),
        "round",
        vec![N(c.num(arg_2.clone())
            * get_num(
                c,
                &c.get(c.get(me.clone(), "gg")?, "pers")?,
                "repairMult",
            )?)],
    )?;
    if c.truth(c.bin("<", value_3.clone(), arg_2.clone())) {
        value_4 = c.call(
            c.class("Math"),
            "round",
            vec![c.bin(
                "+",
                N(c.num(arg_2.clone()) - c.num(value_3.clone())),
                N(c.num(value_3.clone())
                    * get_num(c, &c.get(c.get(me.clone(), "gg")?, "pers")?, "repairMult")?),
            )],
        )?;
    }
    c.call(
        c.cast(
            c.get(c.get(me.clone(), "weapons")?, &c.text(arg_1.clone()))?,
            "Weapon",
            false,
        ),
        "repair",
        vec![value_4.clone()],
    )?;
    if get_bool(c, &c.get(c.get(me.clone(), "gg")?, "pers")?, "barahlo")? {
        value_5 = N((c.num(arg_2.clone())
            / get_num(
                c,
                &c.cast(
                    c.get(c.get(me.clone(), "weapons")?, &c.text(arg_1.clone()))?,
                    "Weapon",
                    false,
                ),
                "maxhp",
            )?)
            / get_num(
                c,
                &c.cast(
                    c.get(c.get(me.clone(), "weapons")?, &c.text(arg_1.clone()))?,
                    "Weapon",
                    false,
                ),
                "rep_eff",
            )?);
        if (get_num(
            c,
            &c.cast(
                c.get(c.get(me.clone(), "weapons")?, &c.text(arg_1.clone()))?,
                "Weapon",
                false,
            ),
            "rep_eff",
        )? <= 0.0)
        {
            return Ok(U);
        }
        if (c.num(value_5.clone()) < 0.3) {
            value_5 = N(0.3);
        }
        if ((c.num(value_5.clone()) < 1.0) && c.truth(c.bin("<", value_5.clone(), N(c.random())))) {
            return Ok(U);
        }
        value_5 = N(c.num(c.call(c.class("Math"), "round", vec![value_5.clone()])?));
        {
            let receiver = c.get(c.get(me.clone(), "items")?, &c.text(s("frag")))?;
            let field = "kol";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("+", old, value_5.clone()))?;
        }
        if !(get_bool(c, &c.get(c.class("World"), "w")?, "testLoot")?) {
            c.call(
                c.get(c.get(c.class("World"), "w")?, "gui")?,
                "infoText",
                vec![
                    s("take"),
                    c.bin(
                        "+",
                        c.call(c.class("Res"), "txt", vec![s("i"), s("frag")])?,
                        if (c.num(value_5.clone()) > 1.0) {
                            c.bin("+", c.bin("+", s(" ("), value_5.clone()), s(")"))
                        } else {
                            s("")
                        },
                    ),
                ],
            )?;
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.Invent.favItem | Rust implementation with shared game objects.
pub(super) fn invent_fav_item(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "String");
    let arg_2 = N(f64::from(to_i32(c.num(arg(args, 1)))));
    let mut local_prev_cell = U;
    let mut local_prev_id = U;
    let mut local_xml = U;
    let local_id = c.coerce(arg_1.clone(), "String");
    let local_cell = N(f64::from(to_i32(c.num(arg_2.clone()))));
    if (get_bool(c, &me, "gg")?
        && (c.equal(local_cell.clone(), N(29.0)) || c.equal(local_cell.clone(), N(30.0))))
    {
        if ((is_nullish(&c.get(c.get(me.clone(), "weapons")?, &c.text(local_id.clone()))?)
            || (!c.equal(
                c.get(
                    c.get(c.get(me.clone(), "weapons")?, &c.text(local_id.clone()))?,
                    "tip",
                )?,
                N(4.0),
            ) && !c.equal(
                c.get(
                    c.get(c.get(me.clone(), "weapons")?, &c.text(local_id.clone()))?,
                    "tip",
                )?,
                N(5.0),
            )))
            || get_bool(
                c,
                &c.get(c.get(me.clone(), "weapons")?, &c.text(local_id.clone()))?,
                "spell",
            )?)
        {
            c.call(
                c.get(c.get(c.class("World"), "w")?, "gui")?,
                "infoText",
                vec![s("onlyExpl")],
            )?;
            return Ok(U);
        }
        if c.equal(local_cell.clone(), N(29.0)) {
            if (get_bool(c, &c.get(me.clone(), "gg")?, "throwWeapon")?
                && c.equal(
                    local_id.clone(),
                    c.get(c.get(c.get(me.clone(), "gg")?, "throwWeapon")?, "id")?,
                ))
            {
                c.set(c.get(me.clone(), "gg")?, "throwWeapon", Null)?;
            } else {
                c.set(
                    c.get(me.clone(), "gg")?,
                    "throwWeapon",
                    c.get(c.get(me.clone(), "weapons")?, &c.text(local_id.clone()))?,
                )?;
                c.call(
                    c.get(c.get(me.clone(), "gg")?, "throwWeapon")?,
                    "setNull",
                    vec![],
                )?;
                c.call(
                    c.get(c.get(me.clone(), "gg")?, "throwWeapon")?,
                    "setPers",
                    vec![
                        c.get(me.clone(), "gg")?,
                        c.get(c.get(me.clone(), "gg")?, "pers")?,
                    ],
                )?;
                c.call(
                    c.get(c.get(me.clone(), "gg")?, "throwWeapon")?,
                    "addVisual",
                    vec![],
                )?;
                if c.equal(
                    c.get(c.get(c.get(me.clone(), "gg")?, "throwWeapon")?, "tip")?,
                    N(4.0),
                ) {
                    c.call(
                        c.get(c.get(me.clone(), "gg")?, "throwWeapon")?,
                        "remVisual",
                        vec![],
                    )?;
                }
            }
        }
        if c.equal(local_cell.clone(), N(30.0)) {
            if (get_bool(c, &c.get(me.clone(), "gg")?, "magicWeapon")?
                && c.equal(
                    local_id.clone(),
                    c.get(c.get(c.get(me.clone(), "gg")?, "magicWeapon")?, "id")?,
                ))
            {
                c.set(c.get(me.clone(), "gg")?, "magicWeapon", Null)?;
            } else {
                c.set(
                    c.get(me.clone(), "gg")?,
                    "magicWeapon",
                    c.get(c.get(me.clone(), "weapons")?, &c.text(local_id.clone()))?,
                )?;
                c.call(
                    c.get(c.get(me.clone(), "gg")?, "magicWeapon")?,
                    "setNull",
                    vec![],
                )?;
                c.call(
                    c.get(c.get(me.clone(), "gg")?, "magicWeapon")?,
                    "setPers",
                    vec![
                        c.get(me.clone(), "gg")?,
                        c.get(c.get(me.clone(), "gg")?, "pers")?,
                    ],
                )?;
                c.call(
                    c.get(c.get(me.clone(), "gg")?, "magicWeapon")?,
                    "addVisual",
                    vec![],
                )?;
                if c.equal(
                    c.get(c.get(c.get(me.clone(), "gg")?, "magicWeapon")?, "tip")?,
                    N(4.0),
                ) {
                    c.call(
                        c.get(c.get(me.clone(), "gg")?, "magicWeapon")?,
                        "remVisual",
                        vec![],
                    )?;
                }
            }
        }
    }
    if ((c.num(local_cell.clone()) < 29.0) && (c.num(local_cell.clone()) >= 25.0)) {
        local_xml = c.select(
            c.get(c.get(c.class("AllData"), "d")?, "item")?,
            |candidate| {
                Ok(c.truth(B(
                    c.equal(c.get(candidate.clone(), "@id")?, local_id.clone())
                )))
            },
        )?;
        if (c.equal(c.call(local_xml.clone(), "length", vec![])?, N(0.0))
            || !c.equal(c.get(local_xml.clone(), "@tip")?, s("spell")))
        {
            c.call(
                c.get(c.get(c.class("World"), "w")?, "gui")?,
                "infoText",
                vec![s("onlySpell")],
            )?;
            return Ok(U);
        }
    }
    local_prev_cell = c.get(c.get(me.clone(), "favIds")?, &c.text(local_id.clone()))?;
    local_prev_id = c.get(c.get(me.clone(), "fav")?, &c.text(local_cell.clone()))?;
    if get_bool(
        c,
        &c.get(me.clone(), "fav")?,
        &c.text(local_prev_cell.clone()),
    )? {
        c.set(
            c.get(me.clone(), "fav")?,
            &c.text(local_prev_cell.clone()),
            Null,
        )?;
    }
    if get_bool(
        c,
        &c.get(me.clone(), "favIds")?,
        &c.text(local_prev_id.clone()),
    )? {
        c.set(
            c.get(me.clone(), "favIds")?,
            &c.text(local_prev_id.clone()),
            Null,
        )?;
    }
    if !c.equal(local_prev_cell.clone(), local_cell.clone()) {
        c.set(
            c.get(me.clone(), "fav")?,
            &c.text(local_cell.clone()),
            local_id.clone(),
        )?;
        c.set(
            c.get(me.clone(), "favIds")?,
            &c.text(local_id.clone()),
            local_cell.clone(),
        )?;
    }
    Ok(U)
}

// @as3 ported fe.unit.Invent.retMass | Rust implementation with shared game objects.
pub(super) fn invent_ret_mass(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = N(f64::from(to_i32(c.num(arg(args, 0)))));
    let mut value_2 = c.coerce(Null, "String");
    let mut value_4 = N(f64::NAN);
    let mut value_5 = N(f64::NAN);
    let mut value_3 = s("mass");
    if ((c.num(arg_1.clone()) >= 1.0) && (c.num(arg_1.clone()) <= 3.0)) {
        value_2 = c.coerce(c.bin("+", s("allmass"), arg_1.clone()), "String");
        value_4 = N(get_num(
            c,
            &c.get(me.clone(), "mass")?,
            &c.text(arg_1.clone()),
        )?);
        value_5 = N(get_num(
            c,
            &c.get(c.get(me.clone(), "gg")?, "pers")?,
            &c.text(c.bin("+", s("maxm"), arg_1.clone())),
        )?);
    } else {
        if c.equal(arg_1.clone(), N(4.0)) {
            value_2 = s("allweap");
            value_4 = N(c.num(c.get(me.clone(), "massW")?));
            value_5 = N(c.num(c.get(c.get(c.get(me.clone(), "gg")?, "pers")?, "maxmW")?));
        } else {
            if c.equal(arg_1.clone(), N(5.0)) {
                value_2 = s("allmagic");
                value_4 = N(c.num(c.get(me.clone(), "massM")?));
                value_5 = N(c.num(c.get(c.get(c.get(me.clone(), "gg")?, "pers")?, "maxmM")?));
            }
        }
    }
    if c.truth(c.bin(">", value_4.clone(), value_5.clone())) {
        value_3 = s("red");
    }
    Ok(c.coerce(
        c.bin(
            "+",
            c.bin(
                "+",
                c.bin(
                    "+",
                    c.bin(
                        "+",
                        c.bin(
                            "+",
                            c.bin(
                                "+",
                                c.bin(
                                    "+",
                                    c.call(c.class("Res"), "pipText", vec![value_2.clone()])?,
                                    s(": <span class = '"),
                                ),
                                value_3.clone(),
                            ),
                            s("'>"),
                        ),
                        c.call(c.class("Res"), "numb", vec![value_4.clone()])?,
                    ),
                    s("/"),
                ),
                c.call(c.class("Math"), "round", vec![value_5.clone()])?,
            ),
            s("</span>"),
        ),
        "String",
    ))
}
