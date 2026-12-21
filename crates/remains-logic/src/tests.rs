use super::*;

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
