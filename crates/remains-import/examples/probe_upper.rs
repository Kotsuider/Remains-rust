//! Live probe running upper-level AS3 logic against real local game data (`pfe.swf`, `text_ru.xml`).
use remains_logic::{Flow, Runtime, V};
use std::{fs, path::Path};

fn step(label: &str, rt: &Runtime, f: impl FnOnce() -> remains_logic::Result<V>) {
    rt.drain_host_events();
    match f() {
        Ok(v) => println!("[OK]   {label} -> {}", rt.text(v)),
        Err(Flow::Unbound(s)) => println!("[UNBND] {label}: {s}"),
        Err(Flow::Error(e)) => println!("[ERR]  {label}: {e}"),
        Err(Flow::Limit) => println!("[LIMIT] {label}"),
        Err(Flow::Return(v)) => println!("[RET]  {label} -> {}", rt.text(v)),
    }
    let events = rt.drain_host_events();
    for ev in events.iter().take(12) {
        println!("   host: {ev:?}");
    }
    if events.len() > 12 {
        println!("   host: ... (+{} more)", events.len() - 12);
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new("extracted/external");
    let swf = fs::read("swf/pfe.swf")?;
    let rt = Runtime::new_recording(42);
    remains_import::bind_game_data(&rt, &swf)?;
    let lang = remains_import::bind_localization(&rt, root, "ru")?;
    println!("Loaded game data + localization: lang={lang}");
    run(&rt, root).map_err(|e| format!("{e:?}"))?;
    Ok(())
}

fn run(rt: &Runtime, root: &Path) -> remains_logic::Result<()> {
    // 1. Verify real localization lookup via Res.txt
    step("Res.txt(u, littlepip)", rt, || {
        rt.call(rt.class("Res"), "txt", vec!["u".into(), "littlepip".into()])
    });
    step("Res.txt(w, r32)", rt, || {
        rt.call(rt.class("Res"), "txt", vec!["w".into(), "r32".into()])
    });

    // 2. Build minimal live World + Land + Location + Player + GUI + Grafon + Camera + Invent
    let world = rt.instance("World");
    rt.set(rt.class("World"), "w", world.clone())?;
    let player = rt.instance("UnitPlayer");
    let invent = rt.instance("Invent");
    let gui = rt.instance("GUI");
    let land = rt.instance("Land");
    let pers = rt.instance("Pers");
    let cam = rt.instance("Camera");
    let game = rt.instance("Game");
    let sats = rt.instance("Sats");
    let grafon = rt.instance("Grafon");
    let visual = rt.instance("Sprite");
    let vscene = rt.instance("MovieClip");
    let ctr = rt.instance("Ctr");
    let loc = rt.instance("Location");
    let pip = rt.instance("PipBuck");
    let verror = rt.instance("MovieClip");
    rt.set(verror.clone(), "visible", false.into())?;
    rt.set(verror.clone(), "txt", rt.instance("TextField"))?;
    let swf_stage = rt.instance("Stage");
    rt.set(world.clone(), "verror", verror)?;
    rt.set(world.clone(), "pip", pip)?;
    rt.set(world.clone(), "swfStage", swf_stage)?;
    rt.set(world.clone(), "allStat", 1.into())?;
    rt.set(world.clone(), "onPause", false.into())?;
    rt.set(world.clone(), "onConsol", false.into())?;
    rt.set(world.clone(), "t_exit", 0.into())?;
    rt.set(world.clone(), "ng_wait", 0.into())?;

    rt.set(world.clone(), "gg", player.clone())?;
    rt.set(world.clone(), "invent", invent.clone())?;
    rt.set(world.clone(), "gui", gui.clone())?;
    rt.set(world.clone(), "land", land.clone())?;
    rt.set(world.clone(), "pers", pers.clone())?;
    rt.set(world.clone(), "cam", cam.clone())?;
    rt.set(world.clone(), "game", game.clone())?;
    rt.set(world.clone(), "sats", sats.clone())?;
    rt.set(world.clone(), "grafon", grafon.clone())?;
    rt.set(world.clone(), "emit", rt.instance("Emitter"))?;
    // Bind empty weapon-anchor tables so spawned units can initialize before sprite sheets load.
    for key in [
        "fe.serv.BlitAnim.wPosRaider1",
        "fe.serv.BlitAnim.wPosRaider2",
        "fe.serv.BlitAnim.wPosGutsy",
        "fe.serv.BlitAnim.wPosAlicorn",
        "fe.serv.BlitAnim.wPosAlicornBoss",
        "fe.serv.BlitAnim.wPosGriffon1",
        "fe.serv.BlitAnim.wPosZebra1",
        "fe.serv.BlitAnim.wPosRanger1",
    ] {
        rt.bind_resource(key, rt.array(vec![]));
    }
    rt.set(world.clone(), "visual", visual)?;
    rt.set(world.clone(), "vscene", vscene)?;
    rt.set(world.clone(), "ctr", ctr.clone())?;
    rt.set(world.clone(), "loc", loc.clone())?;
    rt.set(world.clone(), "inGame", true.into())?;
    rt.set(world.clone(), "paused", false.into())?;
    rt.set(world.clone(), "d1", 0.into())?;
    rt.set(world.clone(), "d2", 33.into())?;
    rt.set(cam.clone(), "w", world.clone())?;
    rt.set(cam.clone(), "screenX", 1280.into())?;
    rt.set(cam.clone(), "screenY", 800.into())?;
    rt.set(sats.clone(), "vis", rt.instance("MovieClip"))?;
    rt.set(sats.clone(), "que", rt.array(vec![]))?;
    rt.set(player.clone(), "sats", sats)?;
    rt.set(player.clone(), "dashFilter", rt.instance("BlurFilter"))?;
    rt.set(player.clone(), "reloadbar", rt.instance("MovieClip"))?;
    for k in ["ramL", "ramR", "ramT", "ramB"] {
        rt.set(grafon.clone(), k, rt.instance("MovieClip"))?;
    }
    for k in ["info", "holder", "weapon", "ammo"] {
        rt.set(gui.clone(), k, rt.instance("TextField"))?;
    }
    for k in ["hp", "od", "xp", "rad", "hpBoss", "pet", "item"] {
        let mc = rt.instance("MovieClip");
        rt.set(mc.clone(), "polosa", rt.instance("MovieClip"))?;
        rt.set(mc.clone(), "txt", rt.instance("TextField"))?;
        rt.set(gui.clone(), k, mc)?;
    }
    let gui_vis = rt.instance("MovieClip");
    rt.set(gui_vis.clone(), "textWeapon", rt.instance("MovieClip"))?;
    let hp_bar = rt.instance("MovieClip");
    for bar in ["hp", "healhp", "rad", "drad"] {
        rt.set(hp_bar.clone(), bar, rt.instance("MovieClip"))?;
    }
    rt.set(gui_vis.clone(), "hpBar", hp_bar)?;
    rt.set(gui.clone(), "vis", gui_vis)?;
    for o in [&land, &gui, &pers, &invent] {
        rt.set(o.clone(), "gg", player.clone())?;
    }
    rt.set(pers.clone(), "skills", rt.array(vec![]))?;
    rt.set(pers.clone(), "effects", rt.array(vec![]))?;
    rt.set(pers.clone(), "addictions", rt.array(vec![]))?;
    rt.set(player.clone(), "childObjs", rt.array(vec![]))?;
    rt.set(player.clone(), "effects", rt.array(vec![]))?;
    rt.set(player.clone(), "spells", rt.array(vec![]))?;
    rt.set(player.clone(), "radBlur", rt.instance("BlurFilter"))?;
    rt.set(player.clone(), "blurFilter", rt.instance("BlurFilter"))?;
    rt.set(invent.clone(), "owner", player.clone())?;
    rt.set(invent.clone(), "items", rt.array(vec![]))?;
    rt.set(invent.clone(), "weapons", rt.array(vec![]))?;
    rt.set(invent.clone(), "mass", rt.array(vec![0.into(); 4]))?;
    rt.set(player.clone(), "player", true.into())?;
    rt.set(player.clone(), "id", "littlepip".into())?;
    rt.set(player.clone(), "invent", invent.clone())?;
    rt.set(player.clone(), "pers", pers)?;
    rt.set(player.clone(), "hp", 100.into())?;
    rt.set(player.clone(), "maxhp", 100.into())?;
    rt.set(player.clone(), "loc", loc.clone())?;
    rt.set(player.clone(), "X", 200.into())?;
    rt.set(player.clone(), "Y", 200.into())?;
    rt.set(player.clone(), "scX", 50.into())?;
    rt.set(player.clone(), "scY", 70.into())?;
    rt.set(player.clone(), "ctr", ctr.clone())?;
    rt.set(player.clone(), "childObjs", rt.array(vec![]))?;
    rt.set(player.clone(), "effects", rt.array(vec![]))?;
    rt.set(loc.clone(), "land", land.clone())?;
    rt.set(loc.clone(), "gg", player.clone())?;
    rt.set(loc.clone(), "limX", 1600.into())?;
    rt.set(loc.clone(), "limY", 1000.into())?;
    rt.set(loc.clone(), "spaceX", 40.into())?;
    rt.set(loc.clone(), "spaceY", 30.into())?;
    rt.set(loc.clone(), "units", rt.array(vec![]))?;
    rt.set(loc.clone(), "objs", rt.array(vec![]))?;
    rt.set(loc.clone(), "tiles", rt.array(vec![]))?;
    rt.set(loc.clone(), "boxes", rt.array(vec![]))?;
    rt.set(loc.clone(), "loots", rt.array(vec![]))?;
    rt.set(loc.clone(), "areas", rt.array(vec![]))?;
    rt.set(loc.clone(), "bullets", rt.array(vec![]))?;
    rt.set(loc.clone(), "allObj", rt.array(vec![]))?;
    rt.set(loc.clone(), "parts", rt.array(vec![]))?;
    rt.set(loc.clone(), "vis", rt.instance("Sprite"))?;
    rt.set(loc.clone(), "visUnits", rt.instance("Sprite"))?;
    rt.set(loc.clone(), "visBullets", rt.instance("Sprite"))?;
    rt.set(loc.clone(), "visObj", rt.instance("Sprite"))?;
    rt.set(loc.clone(), "visPart", rt.instance("Sprite"))?;
    rt.set(loc.clone(), "inter", rt.instance("Interact"))?;
    rt.set(land.clone(), "loc", loc.clone())?;
    rt.set(player.clone(), "ctr", ctr.clone())?;
    rt.set(player.clone(), "childObjs", rt.array(vec![]))?;
    rt.set(player.clone(), "effects", rt.array(vec![]))?;
    rt.set(player.clone(), "vulner", rt.array(vec![1.into(); 16]))?;
    rt.set(rt.class("World"), "tileX", 40.into())?;
    rt.set(rt.class("World"), "tileY", 40.into())?;
    let emit_arr = rt.object(&[]);
    for key in ["numb", "blood", "smoke", "spark", "dust", "bullet"] {
        rt.set(emit_arr.clone(), key, rt.instance("Emitter"))?;
    }
    rt.set(rt.class("Emitter"), "arr", emit_arr)?;
    rt.set(game.clone(), "objs", rt.object(&[]))?;
    rt.set(game.clone(), "triggers", rt.object(&[]))?;
    rt.set(game.clone(), "notes", rt.array(vec![]))?;

    // Build a 48x25 Tile grid matching room dimensions inside loc.space
    let mut rows = Vec::with_capacity(48);
    for x in 0..48 {
        let mut col = Vec::with_capacity(25);
        for y in 0..25 {
            let t = rt.instance("Tile");
            rt.set(t.clone(), "X", x.into())?;
            rt.set(t.clone(), "Y", y.into())?;
            rt.set(t.clone(), "phis", if y >= 15 { 1 } else { 0 }.into())?;
            col.push(t);
        }
        rows.push(rt.array(col));
    }
    rt.set(loc.clone(), "space", rt.array(rows))?;
    rt.set(loc.clone(), "otstoy", rt.instance("Tile"))?;
    rt.set(loc.clone(), "spaceX", 48.into())?;
    rt.set(loc.clone(), "spaceY", 25.into())?;
    rt.set(grafon.clone(), "sprites", rt.object(&[]))?;
    rt.set(rt.class("Grafon"), "spriteLists", rt.object(&[]))?;
    let loaders = (0..4)
        .map(|_| {
            let l = rt.instance("GrLoader");
            rt.set(l.clone(), "res", rt.object(&[])).unwrap();
            l
        })
        .collect();
    rt.set(grafon.clone(), "grLoaders", rt.array(loaders))?;
    let pvis = rt.instance("visualPlayer");
    let posn = rt.instance("MovieClip");
    let pbody = rt.instance("MovieClip");
    let phead = rt.instance("MovieClip");
    let pmorda = rt.instance("MovieClip");
    rt.set(pmorda.clone(), "eye", rt.instance("MovieClip"))?;
    rt.set(pmorda.clone(), "konec", rt.instance("MovieClip"))?;
    rt.set(pmorda.clone(), "magic", rt.instance("MovieClip"))?;
    rt.set(phead.clone(), "morda", pmorda)?;
    rt.set(pbody.clone(), "head", phead)?;
    for part in ["pip1", "pip2", "rwing", "lwing"] {
        rt.set(pbody.clone(), part, rt.instance("MovieClip"))?;
    }
    rt.set(posn.clone(), "body", pbody)?;
    for part in ["hvost", "griva", "legs", "wings", "horn"] {
        rt.set(posn.clone(), part, rt.instance("MovieClip"))?;
    }
    rt.set(pvis.clone(), "osn", posn)?;
    rt.set(pvis.clone(), "shit", rt.instance("MovieClip"))?;
    rt.set(pvis.clone(), "fetter", rt.instance("MovieClip"))?;
    rt.set(pvis.clone(), "transform", rt.instance("Transform"))?;
    rt.set(player.clone(), "vis", pvis)?;
    rt.set(player.clone(), "blur", rt.instance("BlurFilter"))?;
    rt.set(player.clone(), "radFilter", rt.instance("BlurFilter"))?;
    let gui_vis_obj = rt.get(gui.clone(), "vis")?;
    rt.set(gui_vis_obj.clone(), "transform", rt.instance("Transform"))?;
    rt.set(
        rt.get(gui_vis_obj, "hpBar")?,
        "transform",
        rt.instance("Transform"),
    )?;
    rt.set(player.clone(), "X", 200.into())?;
    rt.set(player.clone(), "Y", 200.into())?;

    // 3. Probe Weapon creation & Invent.addWeapon (level 15 G1!)
    step("Weapon.create(player, r32, 0)", rt, || {
        let w = rt.call(
            rt.class("Weapon"),
            "create",
            vec![player.clone(), "r32".into(), 0.into()],
        )?;
        rt.set(player.clone(), "currentWeapon", w.clone())?;
        Ok(w)
    });
    step("Invent.addWeapon(r32)", rt, || {
        rt.call(invent.clone(), "addWeapon", vec!["r32".into(), 100.into()])
    });
    step("Invent.take(p32, 12)", rt, || {
        rt.call(invent.clone(), "take", vec!["p32".into(), 12.into()])
    });
    let w = rt.get(player.clone(), "currentWeapon")?;
    if w != V::Null && w != V::U {
        println!(
            "   weapon: id={} nazv={} ammo={} holder={} dmg={}",
            rt.text(rt.get(w.clone(), "id")?),
            rt.text(rt.get(w.clone(), "nazv")?),
            rt.text(rt.get(w.clone(), "ammo")?),
            rt.text(rt.get(w.clone(), "holder")?),
            rt.text(rt.get(w.clone(), "damage")?),
        );
        rt.set(w.clone(), "hold", 5.into())?;
        rt.set(w.clone(), "hp", 100.into())?;
        rt.set(w.clone(), "maxhp", 100.into())?;
        rt.set(w.clone(), "koldur", 0.into())?;
    }

    // 4. Probe enemy creation (Location.createUnit, level 15 G1!)
    step("Item.new(p32)", rt, || {
        let it = rt.instance("Item");
        rt.call(it.clone(), "Item", vec!["p32".into()])?;
        Ok(it)
    });
    step("Unit.create(raider)", rt, || {
        rt.call(rt.class("Unit"), "create", vec!["raider".into(), 1.into()])
    });
    step("Location.createUnit(raider)", rt, || {
        rt.call(
            loc.clone(),
            "createUnit",
            vec!["raider".into(), 400.into(), 200.into()],
        )
    });
    step("UnitPlayer.step", rt, || {
        rt.call(player.clone(), "step", vec![])
    });
    step("UnitPlayer.forces", rt, || {
        rt.call(player.clone(), "forces", vec![])
    });
    step("UnitPlayer.control", rt, || {
        rt.call(player.clone(), "control", vec![])
    });
    step("UnitPlayer.run", rt, || {
        rt.call(player.clone(), "run", vec![])
    });
    step("UnitPlayer.checkWater", rt, || {
        rt.call(player.clone(), "checkWater", vec![])
    });
    step("UnitPlayer.actions", rt, || {
        rt.call(player.clone(), "actions", vec![])
    });
    step("UnitPlayer.setVisPos", rt, || {
        rt.call(player.clone(), "setVisPos", vec![])
    });
    step("UnitPlayer.animate", rt, || {
        rt.call(player.clone(), "animate", vec![])
    });
    step("UnitRaider.ctor", rt, || {
        let u = rt.instance("UnitRaider");
        rt.call(u.clone(), "UnitRaider", vec![V::Null, 1.into()])?;
        Ok(u)
    });
    step("UnitRaider.initBlit", rt, || {
        let u = rt.instance("UnitRaider");
        rt.call(u.clone(), "initBlit", vec![])?;
        Ok(u)
    });
    let unit_count = rt.num(rt.get(rt.get(loc.clone(), "units")?, "length")?);
    println!("   loc.units.length = {unit_count}");

    // 5. Probe Unit.damage on a spawned unit or dummy
    let target = if unit_count > 0.0 {
        rt.get(rt.get(loc.clone(), "units")?, "0")?
    } else {
        let d = rt.instance("Unit");
        rt.set(d.clone(), "hp", 50.into())?;
        rt.set(d.clone(), "maxhp", 50.into())?;
        rt.set(d.clone(), "loc", loc.clone())?;
        rt.set(d.clone(), "X", 300.into())?;
        rt.set(d.clone(), "Y", 200.into())?;
        rt.set(d.clone(), "id", "raider".into())?;
        rt.set(d.clone(), "fraction", 1.into())?;
        rt.set(d.clone(), "vulner", rt.array(vec![1.into(); 16]))?;
        rt.set(d.clone(), "resists", rt.array(vec![0.into(); 16]))?;
        rt.set(d.clone(), "sost", 0.into())?;
        rt.set(d.clone(), "effects", rt.array(vec![]))?;
        d
    };
    println!(
        "   target before: id={} hp={}",
        rt.text(rt.get(target.clone(), "id")?),
        rt.text(rt.get(target.clone(), "hp")?)
    );
    step("Unit.damage(20)", rt, || {
        rt.call(target.clone(), "damage", vec![20.into(), 0.into(), V::Null])
    });
    println!(
        "   target after:  hp={}",
        rt.text(rt.get(target.clone(), "hp")?)
    );

    // 6. Probe Weapon.attack (level 9)
    step("Weapon.attack", rt, || {
        let w = rt.get(player.clone(), "currentWeapon")?;
        rt.call(w, "attack", vec![400.into(), 200.into()])
    });

    // Also test real `rooms_begin.xml` parsing (objects/enemies/triggers count)
    let rooms_xml = fs::read_to_string(root.join("Rooms/rooms_begin.xml"))
        .map_err(|e| Flow::Error(e.to_string()))?;
    let parsed_rooms = rt.xml(&rooms_xml)?;
    let room_list = rt.get(parsed_rooms.clone(), "room")?;
    let room_count = rt.keys(room_list)?.len();
    println!("Loaded {room_count} rooms from Rooms/rooms_begin.xml");

    // 7. Probe Location.step (level 19)
    step("Location.step", rt, || rt.call(loc.clone(), "step", vec![]));

    // 8. Probe World.step (level 26)
    rt.elapsed_ms.set(33.0);
    step("World.step", rt, || rt.call(world.clone(), "step", vec![]));

    Ok(())
}
