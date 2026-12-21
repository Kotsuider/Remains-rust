//! Compare the independent level-one AIR capture with native Rust method dispatch.
use remains_data::classes::{BlitAnim, Game, Obj, Tile};
use remains_logic::{
    Runtime,
    V::{self, *},
};
use std::{collections::BTreeMap, env, fs, path::Path};

fn capture(root: &Path) -> remains_logic::Result<BTreeMap<String, String>> {
    let c = Runtime::default();
    let mut out = BTreeMap::new();
    macro_rules! put {
        ($key:expr,$v:expr) => {{
            let v: V = ($v).into();
            out.insert(($key).to_string(), c.text(v));
        }};
    }
    macro_rules! set{($obj:expr, $($key:literal:$val:expr),+)=>{$(c.set($obj.clone(),$key,($val).into())?;)+}}
    macro_rules! call{($obj:expr,$name:literal $(,$val:expr)*)=>{c.call($obj.clone(),$name,vec![$(($val).into()),*])?}}
    let mut game = Game::default();
    game.add_limit("rust_probe", 2);
    game.add_limit("rust_probe", 2);
    put!("limit", game.limit("rust_probe"));
    game.add_limit("rust_probe", 1);
    put!("cached", game.limit("rust_probe"));
    let mut anim = BlitAnim {
        firstf: 2,
        maxf: 4,
        df: 1.5,
        retf: 1,
        replay: true,
        ..Default::default()
    };
    anim.restart();
    for i in 0..5 {
        anim.step();
        put!(format!("frame{i}"), anim.f);
    }
    let mut a = Obj::new();
    a.scX = 40.;
    a.scY = 60.;
    a.bind_move(20., 80.);
    let mut b = a.clone();
    b.bind_move(60., 80.);
    put!("edge", a.overlaps(Some(&b)));
    b.bind_move(59., 80.);
    put!("inside", a.overlaps(Some(&b)));
    put!("distance", a.distance_squared(Some(&b), &Obj::new()));
    let mut tile = Tile::new(3, 5);
    tile.diagon = 1;
    tile.set_quarter(2);
    tile.thre = 3;
    put!("height", tile.surface_y(130.));
    put!("threshold", tile.damage(2));
    put!("hit", tile.damage(3));
    put!("hp", tile.hp);
    let (land, _) =
        remains_import::load_land(root).map_err(|e| remains_logic::Flow::Error(e.to_string()))?;
    let first = land
        .get(&(0, 0))
        .ok_or_else(|| remains_logic::Flow::Error("missing starting room".into()))?;
    put!("room", first.name.replacen("room_", "loc", 1));
    let grid = &first.grid;
    let loc = c.location(grid)?;
    let world = c.instance("World");
    let pers = c.instance("Pers");
    let player = c.instance("UnitPlayer");
    let land = c.instance("Land");
    set!(c.class("World"),"w":world.clone());
    set!(world,"gg":player.clone(),"loc":loc.clone(),"land":land.clone(),"pers":pers.clone());
    set!(player,"pers":pers.clone(),"loc":loc.clone());
    for i in 0..8 {
        put!(
            format!("solid{i}"),
            call!(loc, "collisionUnit", i * 190 + 35, i * 117, 36, 55)
        );
    }
    let bx = c.instance("Box");
    set!(bx,"X1":121,"X2":154,"Y1":180,"Y2":219);
    let t = c.instance("Tile");
    set!(t,"phis":1,"phX1":tile.phX1,"phX2":tile.phX2,"phY1":tile.phY1,"phY2":tile.phY2);
    put!("box", call!(bx, "collisionTile", t.clone()));
    put!("boxEdge", call!(bx, "collisionTile", t, 0, 1));
    let action = c.instance("Interact");
    for i in -3..=5 {
        put!(format!("chance{i}"), call!(action, "getChance", i));
    }
    set!(pers,"upChance":1);
    put!("boost", call!(action, "getChance", 0));
    for i in (0..=30).step_by(3) {
        put!(format!("xp{i}"), call!(pers, "xpProgress", i));
    }
    put!("self", call!(player, "isMeet", player.clone()));
    put!("missing", call!(player, "isMeet", Null));
    put!("force", call!(player, "throwForceRelat"));
    for (class, key) in [("Weapon", "damage"), ("WMagic", "magic")] {
        let weapon = c.instance(class);
        set!(weapon,"damAdd":4,"damMult":1.5,"skillPlusDam":1.25);
        put!(key, call!(weapon, "resultDamage", 20, 2));
    }
    let ant = c.instance("UnitAnt");
    set!(ant,"stay":true,"dx":2,"jumpdy":10,"accel":3,"storona":1);
    call!(ant, "jump", 0.5);
    put!("antX", c.get(ant.clone(), "dx")?);
    put!("antY", c.get(ant, "dy")?);
    let bot = c.instance("UnitAIRobot");
    set!(bot,"stay":true,"jumpdy":10);
    call!(bot, "jump", 0.75);
    put!("robot", c.get(bot, "dy")?);
    let boss = c.instance("UnitBossNecr");
    set!(boss,"stay":true,"jumpdy":15);
    call!(boss, "jump");
    put!("boss", c.get(boss, "dy")?);
    for i in -4..=4 {
        put!(
            format!("number{i}"),
            call!(c.class("Res"), "numb", i as f64 * 1.25)
        );
        put!(format!("pan{i}"), call!(c.class("Snd"), "pan", i * 125));
    }
    let gfx = c.instance("Grafon");
    let light = c.bitmap(49, 28, 0)?;
    set!(gfx,"lightBmp":light.clone(),"loc":loc.clone());
    let cell = call!(loc, "getTile", 2, 3);
    set!(cell,"visi":0.25);
    call!(gfx, "setLight");
    put!("light", c.pixels(&light).unwrap()[4 * 49 + 2]);
    let ctr = c.instance("Ctr");
    for i in 0..=90 {
        put!(format!("key{i}"), call!(ctr, "permissKey", i));
    }
    let sats = c.instance("Sats");
    let queue = c.array(vec![]);
    set!(sats,"que":queue.clone());
    put!("empty", call!(sats, "getReady"));
    call!(queue, "push", c.object(&[("un", Null)]));
    put!("ready", call!(sats, "getReady"));
    put!("mass", call!(c.class("PipPage"), "mass", "12"));
    put!("red", call!(c.class("PipPage"), "red", "a"));
    set!(land,"loc_t":121);
    put!("out", call!(world, "possiblyOut"));
    set!(world,"t_battle":1);
    put!("battle", call!(world, "possiblyOut"));
    Ok(out)
}

fn main() -> Result<(), String> {
    let mut args = env::args_os().skip(1);
    let root = args.next().ok_or("missing game directory")?;
    let text = fs::read_to_string(args.next().ok_or("missing log")?).map_err(|e| e.to_string())?;
    let mut expected = capture(Path::new(&root)).map_err(|e| format!("{e:?}"))?;
    let mut count = 0;
    let mut errors = 0;
    let mut done = false;
    for raw in text.lines() {
        let line = raw.trim_end_matches('\r');
        if line.starts_with("ERROR") || line.contains("Error: Error #") {
            return Err(line.into());
        }
        if line == "DONE" {
            done = true;
        }
        let Some(row) = line.strip_prefix("L1 ") else {
            continue;
        };
        let (key, value) = row.split_once(' ').ok_or("bad observation")?;
        let got = expected
            .remove(key)
            .ok_or_else(|| format!("unexpected or duplicate {key}"))?;
        if got != value {
            eprintln!("{key}: AIR={value:?}, Rust={got:?}");
            errors += 1;
        }
        count += 1;
    }
    if !expected.is_empty() || !done || errors > 0 {
        return Err(format!(
            "{errors} mismatches, {} missing, DONE={done}",
            expected.len()
        ));
    }
    println!("Level 1: {count} observations match AIR");
    Ok(())
}
