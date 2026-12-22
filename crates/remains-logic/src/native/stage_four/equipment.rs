use super::*;

// @as3 ported fe.unit.Armor.getXmlParam | Rust implementation with shared game objects.
pub(super) fn armor_get_xml_param(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    if c.truth(c.call(c.get(arg_1.clone(), "@armor")?, "length", vec![])?) {
        c.set(me.clone(), "armor", c.get(arg_1.clone(), "@armor")?)?;
    }
    if c.truth(c.call(c.get(arg_1.clone(), "@marmor")?, "length", vec![])?) {
        c.set(me.clone(), "marmor", c.get(arg_1.clone(), "@marmor")?)?;
    }
    if c.truth(c.call(c.get(arg_1.clone(), "@qual")?, "length", vec![])?) {
        c.set(me.clone(), "armor_qual", c.get(arg_1.clone(), "@qual")?)?;
    }
    if c.truth(c.call(c.get(arg_1.clone(), "@bul")?, "length", vec![])?) {
        c.set(
            c.get(me.clone(), "resist")?,
            &c.text(c.get(c.class("Unit"), "D_BUL")?),
            c.get(arg_1.clone(), "@bul")?,
        )?;
    }
    if c.truth(c.call(c.get(arg_1.clone(), "@phis")?, "length", vec![])?) {
        c.set(
            c.get(me.clone(), "resist")?,
            &c.text(c.get(c.class("Unit"), "D_PHIS")?),
            c.get(arg_1.clone(), "@phis")?,
        )?;
    }
    if c.truth(c.call(c.get(arg_1.clone(), "@blade")?, "length", vec![])?) {
        c.set(
            c.get(me.clone(), "resist")?,
            &c.text(c.get(c.class("Unit"), "D_BLADE")?),
            c.get(arg_1.clone(), "@blade")?,
        )?;
    }
    if c.truth(c.call(c.get(arg_1.clone(), "@expl")?, "length", vec![])?) {
        c.set(
            c.get(me.clone(), "resist")?,
            &c.text(c.get(c.class("Unit"), "D_EXPL")?),
            c.get(arg_1.clone(), "@expl")?,
        )?;
    }
    if c.truth(c.call(c.get(arg_1.clone(), "@fang")?, "length", vec![])?) {
        c.set(
            c.get(me.clone(), "resist")?,
            &c.text(c.get(c.class("Unit"), "D_FANG")?),
            c.get(arg_1.clone(), "@fang")?,
        )?;
    }
    if c.truth(c.call(c.get(arg_1.clone(), "@fire")?, "length", vec![])?) {
        c.set(
            c.get(me.clone(), "resist")?,
            &c.text(c.get(c.class("Unit"), "D_FIRE")?),
            c.get(arg_1.clone(), "@fire")?,
        )?;
    }
    if c.truth(c.call(c.get(arg_1.clone(), "@cryo")?, "length", vec![])?) {
        c.set(
            c.get(me.clone(), "resist")?,
            &c.text(c.get(c.class("Unit"), "D_CRIO")?),
            c.get(arg_1.clone(), "@cryo")?,
        )?;
    }
    if c.truth(c.call(c.get(arg_1.clone(), "@laser")?, "length", vec![])?) {
        c.set(
            c.get(me.clone(), "resist")?,
            &c.text(c.get(c.class("Unit"), "D_LASER")?),
            c.get(arg_1.clone(), "@laser")?,
        )?;
    }
    if c.truth(c.call(c.get(arg_1.clone(), "@plasma")?, "length", vec![])?) {
        c.set(
            c.get(me.clone(), "resist")?,
            &c.text(c.get(c.class("Unit"), "D_PLASMA")?),
            c.get(arg_1.clone(), "@plasma")?,
        )?;
    }
    if c.truth(c.call(c.get(arg_1.clone(), "@spark")?, "length", vec![])?) {
        c.set(
            c.get(me.clone(), "resist")?,
            &c.text(c.get(c.class("Unit"), "D_SPARK")?),
            c.get(arg_1.clone(), "@spark")?,
        )?;
    }
    if c.truth(c.call(c.get(arg_1.clone(), "@acid")?, "length", vec![])?) {
        c.set(
            c.get(me.clone(), "resist")?,
            &c.text(c.get(c.class("Unit"), "D_ACID")?),
            c.get(arg_1.clone(), "@acid")?,
        )?;
    }
    if c.truth(c.call(c.get(arg_1.clone(), "@necro")?, "length", vec![])?) {
        c.set(
            c.get(me.clone(), "resist")?,
            &c.text(c.get(c.class("Unit"), "D_NECRO")?),
            c.get(arg_1.clone(), "@necro")?,
        )?;
    }
    if c.truth(c.call(c.get(arg_1.clone(), "@venom")?, "length", vec![])?) {
        c.set(
            c.get(me.clone(), "resist")?,
            &c.text(c.get(c.class("Unit"), "D_VENOM")?),
            c.get(arg_1.clone(), "@venom")?,
        )?;
    }
    if c.truth(c.call(c.get(arg_1.clone(), "@radx")?, "length", vec![])?) {
        c.set(me.clone(), "radVul", N(1.0 - get_num(c, &arg_1, "@radx")?))?;
    }
    if c.truth(c.call(c.get(arg_1.clone(), "@dexter")?, "length", vec![])?) {
        c.set(me.clone(), "dexter", c.get(arg_1.clone(), "@dexter")?)?;
    }
    if c.truth(c.call(c.get(arg_1.clone(), "@sneak")?, "length", vec![])?) {
        c.set(me.clone(), "sneak", c.get(arg_1.clone(), "@sneak")?)?;
        c.set(me.clone(), "showObsInd", B(true))?;
    }
    if c.truth(c.call(c.get(arg_1.clone(), "@mana")?, "length", vec![])?) {
        c.set(me.clone(), "maxmana", c.get(arg_1.clone(), "@mana")?)?;
    }
    if c.truth(c.call(c.get(arg_1.clone(), "@act")?, "length", vec![])?) {
        c.set(me.clone(), "dmana_act", c.get(arg_1.clone(), "@act")?)?;
    }
    if c.truth(c.call(c.get(arg_1.clone(), "@used")?, "length", vec![])?) {
        c.set(me.clone(), "dmana_use", c.get(arg_1.clone(), "@used")?)?;
    }
    if c.truth(c.call(c.get(arg_1.clone(), "@res")?, "length", vec![])?) {
        c.set(me.clone(), "dmana_res", c.get(arg_1.clone(), "@res")?)?;
    }
    c.set(
        me.clone(),
        "nazv",
        c.call(
            c.class("Res"),
            "txt",
            vec![s("a"), c.get(me.clone(), "id")?],
        )?,
    )?;
    if (get_num(c, &me, "lvl")? > 0.0) {
        {
            let receiver = me.clone();
            let field = "nazv";
            let old = c.get(receiver.clone(), field)?;
            c.set(
                receiver,
                field,
                c.bin("+", old, c.bin("+", s(" - "), c.get(me.clone(), "lvl")?)),
            )?;
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.Spell.Spell | Rust implementation with shared game objects.
pub(super) fn spell_spell(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    let arg_2 = c.coerce(arg(args, 1), "String");
    let local_own = arg_1.clone();
    let local_nid = c.coerce(arg_2.clone(), "String");
    c.set(me.clone(), "id", local_nid.clone())?;
    c.set(me.clone(), "owner", local_own.clone())?;
    if (get_bool(c, &me, "owner")? && get_bool(c, &c.get(me.clone(), "owner")?, "player")?) {
        c.set(me.clone(), "player", B(true))?;
        c.set(
            me.clone(),
            "gg",
            c.cast(c.get(me.clone(), "owner")?, "UnitPlayer", false),
        )?;
    }
    c.set(
        me.clone(),
        "xml",
        c.get(
            c.select(
                c.get(c.get(c.class("AllData"), "d")?, "item")?,
                |candidate| {
                    Ok(c.truth(B(
                        c.equal(c.get(candidate.clone(), "@id")?, c.get(me.clone(), "id")?)
                    )))
                },
            )?,
            "0",
        )?,
    )?;
    if c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "@hp")?, "length", vec![])?) {
        c.set(me.clone(), "hp", c.get(c.get(me.clone(), "xml")?, "@hp")?)?;
    }
    if c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "@mana")?, "length", vec![])?) {
        c.set(
            me.clone(),
            "mana",
            c.get(c.get(me.clone(), "xml")?, "@mana")?,
        )?;
    }
    if c.truth(c.call(
        c.get(c.get(me.clone(), "xml")?, "@magic")?,
        "length",
        vec![],
    )?) {
        c.set(
            me.clone(),
            "magic",
            c.get(c.get(me.clone(), "xml")?, "@magic")?,
        )?;
    }
    if c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "@culd")?, "length", vec![])?) {
        c.set(
            me.clone(),
            "culd",
            N(get_num(c, &c.get(me.clone(), "xml")?, "@culd")?
                * get_num(c, &c.class("World"), "fps")?),
        )?;
    }
    if c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "@dist")?, "length", vec![])?) {
        c.set(
            me.clone(),
            "dist",
            c.get(c.get(me.clone(), "xml")?, "@dist")?,
        )?;
    }
    if c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "@line")?, "length", vec![])?) {
        c.set(
            me.clone(),
            "line",
            c.get(c.get(me.clone(), "xml")?, "@line")?,
        )?;
    }
    if c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "@rad")?, "length", vec![])?) {
        c.set(me.clone(), "rad", c.get(c.get(me.clone(), "xml")?, "@rad")?)?;
    }
    if c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "@dam")?, "length", vec![])?) {
        c.set(me.clone(), "dam", c.get(c.get(me.clone(), "xml")?, "@dam")?)?;
    }
    if c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "@prod")?, "length", vec![])?) {
        c.set(me.clone(), "prod", B(true))?;
    }
    if c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "@tele")?, "length", vec![])?) {
        c.set(me.clone(), "teleSpell", B(true))?;
    }
    if c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "@atk")?, "length", vec![])?) {
        c.set(me.clone(), "atk", B(true))?;
    }
    c.set(
        me.clone(),
        "nazv",
        c.call(
            c.class("Res"),
            "txt",
            vec![s("i"), c.get(me.clone(), "id")?],
        )?,
    )?;
    if c.truth(c.call(c.get(c.get(me.clone(), "xml")?, "@snd")?, "length", vec![])?) {
        c.set(me.clone(), "snd", c.get(c.get(me.clone(), "xml")?, "@snd")?)?;
    }
    if c.equal(c.get(me.clone(), "id")?, s("sp_mwall")) {
        c.set(me.clone(), "cf", c.get(me.clone(), "cast_mwall")?)?;
    }
    if c.equal(c.get(me.clone(), "id")?, s("sp_mshit")) {
        c.set(me.clone(), "cf", c.get(me.clone(), "cast_mshit")?)?;
    }
    if c.equal(c.get(me.clone(), "id")?, s("sp_blast")) {
        c.set(me.clone(), "cf", c.get(me.clone(), "cast_blast")?)?;
    }
    if c.equal(c.get(me.clone(), "id")?, s("sp_kdash")) {
        c.set(me.clone(), "cf", c.get(me.clone(), "cast_kdash")?)?;
    }
    if c.equal(c.get(me.clone(), "id")?, s("sp_slow")) {
        c.set(me.clone(), "cf", c.get(me.clone(), "cast_slow")?)?;
    }
    if c.equal(c.get(me.clone(), "id")?, s("sp_cryst")) {
        c.set(me.clone(), "cf", c.get(me.clone(), "cast_cryst")?)?;
    }
    if c.equal(c.get(me.clone(), "id")?, s("sp_moon")) {
        c.set(me.clone(), "cf", c.get(me.clone(), "cast_moon")?)?;
    }
    if c.equal(c.get(me.clone(), "id")?, s("sp_gwall")) {
        c.set(me.clone(), "cf", c.get(me.clone(), "cast_gwall")?)?;
    }
    if c.equal(c.get(me.clone(), "id")?, s("sp_invulner")) {
        c.set(me.clone(), "cf", c.get(me.clone(), "cast_invulner")?)?;
    }
    Ok(U)
}
