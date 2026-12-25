use super::*;

#[test]
fn combat_music_respects_priority_and_paused_combat() -> Result<()> {
    let c = Runtime::default();
    let sound = c.class("Snd");
    let world = c.instance("World");
    let pip = c.instance("PipBuck");
    c.set(c.class("World"), "w", world.clone())?;
    c.set(world.clone(), "pip", pip.clone())?;
    c.set(world, "sats", c.instance("Sats"))?;
    c.set(pip.clone(), "active", B(true))?;
    c.set(sound.clone(), "currentMusicPrior", N(5.))?;
    c.call(
        sound.clone(),
        "combatMusic",
        vec![s("combat"), N(2.), N(3.)],
    )?;
    c.call(sound.clone(), "step", vec![])?;
    assert_eq!(c.get(sound.clone(), "currentMusicPrior")?, N(5.));
    assert_eq!(c.get(sound.clone(), "t_combat")?, N(3.));
    c.set(pip, "active", B(false))?;
    c.call(sound.clone(), "step", vec![])?;
    assert_eq!(c.get(sound, "t_combat")?, N(2.));
    Ok(())
}

#[test]
fn sats_near_range_penalty_precedes_caps() -> Result<()> {
    let c = Runtime::default();
    let skills = c.object(&[("rifle", N(1.))]);
    let pers = c.object(&[("weaponSkills", skills)]);
    let player = c.object(&[("pers", pers), ("mazil", N(0.))]);
    let gun = c.object(&[
        ("skill", s("rifle")),
        ("X", N(0.)),
        ("Y", N(0.)),
        ("antiprec", N(10.)),
        ("deviation", N(0.)),
        ("precision", N(0.)),
    ]);
    let mode = c.instance("Sats");
    c.set(mode.clone(), "weapon", gun)?;
    c.set(mode.clone(), "gg", player)?;
    c.set(mode.clone(), "skillConf", N(1.))?;
    let target = c.object(&[("X", N(3.)), ("Y", N(4.)), ("dexter", N(0.9))]);
    assert_eq!(
        c.call(mode.clone(), "getPrec", vec![target.clone()])?,
        N(0.625)
    );
    c.set(target.clone(), "Y", N(20.))?;
    assert_eq!(c.call(mode, "getPrec", vec![target])?, N(0.95));
    Ok(())
}

#[test]
fn menu_event_target_is_a_display_object() {
    let c = Runtime::default();
    let clip = c.instance("MovieClip");
    assert_eq!(c.cast(clip.clone(), "DisplayObject", false), clip);
    assert_eq!(c.cast(c.instance("Bitmap"), "MovieClip", false), Null);
}

#[test]
fn local_date_rolls_across_midnight() -> Result<()> {
    let c = Runtime::default();
    for (offset, expected) in [(180, "1970.01.01  3:00"), (-90, "1969.12.31  22:30")] {
        c.local_offset_minutes.set(offset);
        let value = c.call(c.class("Res"), "getDate", vec![N(2.)])?;
        assert_eq!(c.text(value), expected);
    }
    Ok(())
}

#[test]
fn vendor_cannot_remove_more_than_selected() -> Result<()> {
    let c = Runtime::default();
    let page = c.instance("PipPageVend");
    let vendor = c.object(&[("kolBou", N(80.))]);
    let item = c.object(&[("price", N(10.)), ("mp", N(2.)), ("bou", N(3.))]);
    c.set(page.clone(), "vend", vendor.clone())?;
    c.set(page.clone(), "page2", N(1.))?;
    c.call(page, "unselBuy", vec![item.clone(), N(5.)])?;
    assert_eq!(c.get(item, "bou")?, N(0.));
    assert_eq!(c.get(vendor, "kolBou")?, N(20.));
    Ok(())
}

#[test]
fn xml_fallback_distinguishes_zero_from_absence() -> Result<()> {
    let c = Runtime::default();
    let page = c.instance("PipPageInfo");
    let primary = c.xml("<item><com price='0'/></item>")?;
    let secondary = c.xml("<item><com price='10' sell='5'/></item>")?;
    for (attr, expected) in [("price", "0"), ("sell", "5")] {
        let v = c.call(
            page.clone(),
            "getParam",
            vec![primary.clone(), secondary.clone(), s("com"), s(attr)],
        )?;
        assert_eq!(c.text(v), expected);
    }
    Ok(())
}

#[test]
fn weapon_uses_mass_and_radians() -> Result<()> {
    let c = Runtime::default();
    let weapon = c.instance("Weapon");
    let definition = c.xml("<physics massa='25' drot='90'/>")?;
    c.call(weapon.clone(), "getPhisParam", vec![definition])?;
    assert_eq!(c.get(weapon.clone(), "massa")?, N(0.5));
    assert_eq!(c.get(weapon, "drot")?, N(std::f64::consts::FRAC_PI_2));
    Ok(())
}

#[test]
fn player_speeds_include_cap_and_water() -> Result<()> {
    let c = Runtime::default();
    let player = c.instance("UnitPlayer");
    let pers = c.instance("Pers");
    c.set(pers.clone(), "allSpeedMult", N(1.5))?;
    c.set(pers.clone(), "runSpeedMult", N(2.))?;
    c.set(pers.clone(), "maxSpeed", N(7.))?;
    c.set(player.clone(), "pers", pers)?;
    c.set(player.clone(), "osnSpeed", N(4.))?;
    c.call(player.clone(), "setSpeeds", vec![])?;
    for (key, n) in [
        ("walkSpeed", 6.),
        ("runSpeed", 7.),
        ("sitSpeed", 3.),
        ("plavSpeed", 4.5),
        ("lazSpeed", 4.5),
    ] {
        assert_eq!(c.get(player.clone(), key)?, N(n));
    }
    Ok(())
}

#[test]
fn room_filter_preserves_pet_and_order() -> Result<()> {
    let c = Runtime::default();
    let room = c.instance("Location");
    let gone = c.instance("Unit");
    let pet = c.instance("UnitPet");
    let player = c.instance("UnitPlayer");
    c.set(gone.clone(), "sost", N(4.))?;
    c.set(pet.clone(), "sost", N(4.))?;
    c.set(
        room.clone(),
        "units",
        c.array(vec![gone, pet.clone(), Null, player.clone()]),
    )?;
    c.call(room.clone(), "resetUnits", vec![])?;
    assert_eq!(c.items(c.get(room, "units")?, true)?, vec![pet, player]);
    Ok(())
}

#[test]
fn stairs_and_obstacle_bounds_are_distinct() -> Result<()> {
    let c = Runtime::default();
    let mut grid = remains_data::Grid::default();
    grid.0[1].phis = 1;
    assert!(!c.collision_unit(&grid, 30., 39., 18., 10.)?);
    assert!(c.collision_unit(&grid, 30., 39., 20., 10.)?);
    assert!(!c.collision_unit(&grid, -60., -20., 10., 15.)?);
    Ok(())
}

#[test]
fn input_and_listener_identity() -> Result<()> {
    let c = Runtime::default();
    let ctr = c.instance("Ctr");
    let target = c.instance("MovieClip");
    let key = c.object(&[("id", s("keyLeft"))]);
    c.set(ctr.clone(), "keyDowns", c.array(vec![]))?;
    c.set(ctr.clone(), "keys", c.array(vec![key]))?;
    c.set(ctr.clone(), "keyLeft", B(true))?;
    c.set(ctr.clone(), "kL_t", N(42.))?;
    let method = c.get(ctr.clone(), "onKeyboardUpEvent")?;
    c.call(
        target.clone(),
        "addEventListener",
        vec![s("keyup"), method.clone()],
    )?;
    c.emit(target.clone(), "keyup", c.object(&[("keyCode", N(0.))]))?;
    assert_eq!(c.get(ctr.clone(), "keyLeft")?, B(false));
    assert_eq!(c.get(ctr, "kL_t")?, N(0.));
    c.call(
        target.clone(),
        "removeEventListener",
        vec![s("keyup"), method],
    )?;
    assert_eq!(
        c.call(target, "hasEventListener", vec![s("keyup")])?,
        B(false)
    );
    Ok(())
}

#[test]
fn changing_ammo_resets_missing_modifiers() -> Result<()> {
    let c = Runtime::default();
    let gun = c.instance("Weapon");
    c.call(
        gun.clone(),
        "setAmmo",
        vec![s("piercing"), c.xml("<x damage='2' pier='3' tipdam='4'/>")?],
    )?;
    assert_eq!(c.get(gun.clone(), "ammoPier")?, N(3.));
    c.call(gun.clone(), "setAmmo", vec![s("standard"), c.xml("<x/>")?])?;
    for (key, n) in [("ammoPier", 0.), ("ammoDamage", 1.), ("ammoMod", -1.)] {
        assert_eq!(c.get(gun.clone(), key)?, N(n));
    }
    Ok(())
}

#[test]
fn sound_load_skips_missing_and_invalid_channels() -> Result<()> {
    let c = Runtime::default();
    let snd = c.class("Snd");
    c.set(snd.clone(), "globalVol", N(0.7))?;
    c.set(snd.clone(), "musicVol", N(0.6))?;
    let settings = c.object(&[("globalVol", N(f64::NAN)), ("stepVol", N(0.))]);
    c.call(snd.clone(), "load", vec![settings])?;
    assert_eq!(c.get(snd.clone(), "musicVol")?, N(0.6));
    assert_eq!(c.get(snd.clone(), "globalVol")?, N(0.7));
    assert_eq!(c.get(snd, "stepVol")?, N(0.));
    Ok(())
}

#[test]
fn numeric_sort_orders_skill_rows_by_value() -> Result<()> {
    let c = Runtime::default();
    let first = c.object(&[("sort", s("2"))]);
    let last = c.object(&[("sort", s("10"))]);
    let list = c.array(vec![last.clone(), first.clone()]);
    c.call(list.clone(), "sortOn", vec![s("sort"), N(16.)])?;
    assert_eq!(c.get(list.clone(), "0")?, first);
    assert_eq!(c.get(list, "1")?, last);
    Ok(())
}

#[test]
fn reload_caps_magazine_and_preserves_remaining_mass() -> Result<()> {
    let c = Runtime::default();
    let stack = c.object(&[("kol", N(12.)), ("mass", N(0.25))]);
    let mass = c.array(vec![N(0.), N(0.), N(3.)]);
    let inventory = c.object(&[
        ("items", c.object(&[("round", stack.clone())])),
        ("mass", mass.clone()),
    ]);
    c.set(c.class("World"), "w", c.object(&[("invent", inventory)]))?;
    let gun = c.instance("Weapon");
    c.set(gun.clone(), "owner", c.object(&[("player", B(true))]))?;
    for field in ["ammo", "ammoTarg"] {
        c.set(gun.clone(), field, s("round"))?;
    }
    c.set(gun.clone(), "holder", N(10.))?;
    c.set(gun.clone(), "hold", N(7.))?;
    for _ in 0..2 {
        c.call(gun.clone(), "reloadWeapon", vec![])?;
    }
    assert_eq!(c.get(gun, "hold")?, N(10.));
    assert_eq!(c.get(stack, "kol")?, N(9.));
    assert_eq!(c.get(mass, "2")?, N(2.25));
    Ok(())
}

#[test]
fn charging_weapon_clears_jam_without_loading_rounds() -> Result<()> {
    let c = Runtime::default();
    let gun = c.instance("Weapon");
    c.set(gun.clone(), "ammo", s("recharg"))?;
    c.set(gun.clone(), "jammed", B(true))?;
    c.set(gun.clone(), "hold", N(2.))?;
    c.call(gun.clone(), "reloadWeapon", vec![])?;
    assert_eq!(c.get(gun.clone(), "jammed")?, B(false));
    assert_eq!(c.get(gun, "hold")?, N(2.));
    Ok(())
}

#[test]
fn unit_xml_reads_body_overrides_and_motion() -> Result<()> {
    let c = Runtime::default();
    let data=c.xml("<all><unit id='test'><phis sX='36' sY='70' sitX='32' sitY='26' massa='100' massafix='150'/><move speed='4' run='7' jump='9'/></unit></all>")?;
    c.set(c.class("AllData"), "d", data)?;
    let unit = c.instance("Unit");
    c.set(unit.clone(), "inter", c.instance("Interact"))?;
    c.set(unit.clone(), "id", s("test"))?;
    c.set(unit.clone(), "vulner", c.array(vec![]))?;
    c.call(unit.clone(), "getXmlParam", vec![])?;
    for (field, expected) in [
        ("scX", 36.),
        ("scY", 70.),
        ("sitX", 32.),
        ("sitY", 26.),
        ("massaMove", 2.),
        ("massaFix", 3.),
        ("maxSpeed", 4.),
        ("runSpeed", 7.),
        ("jumpdy", 9.),
    ] {
        assert_eq!(c.get(unit.clone(), field)?, N(expected), "{field}");
    }
    Ok(())
}

#[test]
fn order_and_empty_state_survive_queue_removal() -> Result<()> {
    let c = Runtime::default();
    let queue = c.array(vec![N(3.), N(7.)]);
    for expected in [N(3.), N(7.), U] {
        assert_eq!(c.call(queue.clone(), "shift", vec![])?, expected);
    }
    assert_eq!(c.get(queue, "length")?, N(0.));
    Ok(())
}

#[test]
fn control_bindings_register_distinct_input_events() -> Result<()> {
    let c = Runtime::default();
    let stage = c.instance("Stage");
    c.set(
        c.class("World"),
        "w",
        c.object(&[("swfStage", stage.clone())]),
    )?;
    let controls = c.create("Ctr", vec![])?;
    for event in [
        "keyDown",
        "keyUp",
        "mouseWheel",
        "middleMouseDown",
        "rightMouseUp",
    ] {
        assert_eq!(
            c.call(stage.clone(), "hasEventListener", vec![s(event)])?,
            B(true),
            "{event}"
        );
    }
    let down = c.get(controls.clone(), "keyDowns")?;
    assert_eq!(c.get(down, "65")?, Null);
    let labels = c.get(controls, "keyNames")?;
    for (code, label) in [
        ("90", "Z"),
        ("105", "Numpad 9"),
        ("123", "F12"),
        ("219", "{"),
    ] {
        assert_eq!(c.get(labels.clone(), code)?, s(label));
    }
    Ok(())
}

#[test]
fn layers_preserve_order_when_replacing_a_child() -> Result<()> {
    let c = Runtime::default();
    let scene = c.instance("Sprite");
    let a = c.instance("Sprite");
    let b = c.instance("Sprite");
    c.call(scene.clone(), "addChild", vec![a.clone()])?;
    c.call(scene.clone(), "addChildAt", vec![b.clone(), N(0.)])?;
    assert_eq!(
        c.call(scene.clone(), "getChildIndex", vec![a.clone()])?,
        N(1.)
    );
    assert!(
        c.call(scene.clone(), "addChildAt", vec![b.clone(), N(3.)])
            .is_err()
    );
    assert_eq!(c.call(scene.clone(), "getChildAt", vec![N(0.)])?, b);
    c.call(scene.clone(), "removeChild", vec![a.clone()])?;
    assert!(c.call(scene, "getChildIndex", vec![a]).is_err());
    Ok(())
}

#[test]
fn favorite_reassignment_clears_both_old_links() -> Result<()> {
    let c = Runtime::default();
    let inv = c.instance("Invent");
    let slots = c.array(vec![]);
    let ids = c.array(vec![]);
    c.set(inv.clone(), "fav", slots.clone())?;
    c.set(inv.clone(), "favIds", ids.clone())?;
    for (name, slot) in [("a", 2.), ("b", 3.), ("a", 3.)] {
        c.call(inv.clone(), "favItem", vec![s(name), N(slot)])?;
    }
    assert_eq!(c.get(slots.clone(), "2")?, Null);
    assert_eq!(c.get(ids.clone(), "b")?, Null);
    assert_eq!(c.get(slots.clone(), "3")?, s("a"));
    assert_eq!(c.get(ids.clone(), "a")?, N(3.));
    c.call(inv, "favItem", vec![s("a"), N(3.)])?;
    assert_eq!(c.get(slots, "3")?, Null);
    assert_eq!(c.get(ids, "a")?, Null);
    Ok(())
}

#[test]
fn spell_selection_toggles_without_notifications() -> Result<()> {
    let c = Runtime::default();
    let player = c.instance("UnitPlayer");
    let spell = c.instance("Spell");
    let spells = c.object(&[("test", spell.clone())]);
    c.set(player.clone(), "invent", c.object(&[("spells", spells)]))?;
    for expected in [spell, Null] {
        c.call(player.clone(), "changeSpell", vec![s("test"), B(false)])?;
        assert_eq!(c.get(player.clone(), "currentSpell")?, expected);
    }
    Ok(())
}

#[test]
fn weapon_skill_penalties_are_discrete() -> Result<()> {
    let c = Runtime::default();
    let owner = c.instance("UnitPlayer");
    let weapon = c.instance("Weapon");
    c.set(owner.clone(), "pers", c.instance("Pers"))?;
    c.set(weapon.clone(), "owner", owner)?;
    c.set(weapon.clone(), "skill", N(0.))?;
    for (level, expected) in [(101., 0.8), (102., 0.6)] {
        c.set(weapon.clone(), "lvl", N(level))?;
        assert_eq!(c.call(weapon.clone(), "checkAvail", vec![])?, B(true));
        assert_eq!(c.get(weapon.clone(), "skillConf")?, N(expected));
    }
    Ok(())
}

#[test]
fn upper_levels_are_registered_in_dispatch() {
    for (class, method) in [
        ("World", "step"),
        ("World", "World"),
        ("Location", "step"),
        ("Location", "preStep"),
        ("Location", "createUnit"),
        ("Location", "hitTile"),
        ("Unit", "step"),
        ("Unit", "damage"),
        ("Unit", "die"),
        ("UnitPlayer", "control"),
        ("UnitPlayer", "actions"),
        ("Weapon", "attack"),
        ("Weapon", "weaponAttack"),
        ("Bullet", "Bullet"),
        ("Bullet", "run"),
    ] {
        assert!(
            lookup(class, method).is_some(),
            "missing dispatch entry for {class}.{method}"
        );
    }
}

#[test]
fn host_extensions_for_upper_levels() -> Result<()> {
    let c = Runtime::default();
    let arr = c.array(vec![s("b")]);
    assert_eq!(c.call(arr.clone(), "unshift", vec![s("a")])?, N(2.));
    assert_eq!(c.call(arr.clone(), "pop", vec![])?, s("b"));
    assert_eq!(c.call(arr.clone(), "pop", vec![])?, s("a"));
    assert_eq!(c.call(arr, "pop", vec![])?, U);

    let mc = c.create("MovieClip", vec![])?;
    c.call(mc.clone(), "play", vec![])?;
    assert_eq!(c.get(mc.clone(), "playing")?, B(true));
    c.call(mc.clone(), "stop", vec![])?;
    assert_eq!(c.get(mc, "playing")?, B(false));

    let glow = c.create("GlowFilter", vec![N(0xff0000 as f64), N(0.5)])?;
    assert_eq!(c.get(glow.clone(), "color")?, N(0xff0000 as f64));
    assert_eq!(c.get(glow, "alpha")?, N(0.5));

    let node = c.xml_element("obj", &[("prob", s("test")), ("n", N(2.))], Some(s("hi")))?;
    assert_eq!(c.text(c.get(node.clone(), "@prob")?), "test");
    assert_eq!(c.text(c.get(node.clone(), "@n")?), "2");
    assert_eq!(c.text(c.get(node, "#text")?), "hi");
    Ok(())
}
