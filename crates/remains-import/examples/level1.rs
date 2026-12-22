//! Compare the independent level-one AIR capture with native Rust method dispatch.
use remains_data::classes::{BlitAnim, Game, Obj, Tile};
use remains_logic::{
    Runtime,
    V::{self, *},
};
use std::{collections::BTreeMap, env, fs, path::Path};

fn capture(root: &Path, extended: bool) -> remains_logic::Result<BTreeMap<String, String>> {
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
    if !extended {
        return Ok(out);
    }
    set!(world,"t_battle":0);
    set!(land,"loc_t":120);
    put!("timeout", call!(world, "possiblyOut"));
    set!(loc,"t_alarm":1);
    put!("alarm", call!(world, "possiblyOut"));
    let weapon = c.instance("Weapon");
    let magic = c.instance("WMagic");
    set!(weapon,"damAdd":4,"damMult":1.5,"skillPlusDam":1.25);
    set!(magic,"damAdd":4,"damMult":1.5,"precision":8,"precMult":1.5);
    for i in 0..=12 {
        let multiplier = f64::from(i) / 4.;
        put!(format!("xpOld{i}"), call!(pers, "xpProgress06", i));
        put!(
            format!("prec{i}"),
            call!(magic, "resultPrec", multiplier, 2)
        );
        put!(
            format!("bat{i}"),
            call!(weapon, "resultDamage", i - 4, multiplier)
        );
        put!(
            format!("spell{i}"),
            call!(magic, "resultDamage", i - 4, multiplier)
        );
    }
    put!("yel", call!(c.class("PipPage"), "yel", "12"));
    put!("blue", call!(c.class("PipPage"), "blue", "12"));
    put!("pink", call!(c.class("PipPage"), "pink", "12"));
    for (i, t) in [0, 499, 500, 59499, 59500, 3599499, 3599500, 86400000]
        .into_iter()
        .enumerate()
    {
        put!(format!("time{i}"), call!(c.class("Res"), "gameTime", t));
    }
    for i in -1..=49 {
        for j in -1..=26 {
            let (x, y) = (i * 40, j * 40);
            let hit = call!(loc, "collisionUnit", x, y, 36, 55);
            let fast = remains_logic::collision_unit_grid(grid, x.into(), y.into(), 36., 55.);
            if hit != V::from(fast) {
                return Err(remains_logic::Flow::Error(format!(
                    "grid {x},{y}: collisionUnit={hit:?}, fast={fast}"
                )));
            }
            put!(format!("grid{i}_{j}"), hit);
        }
    }
    for i in 1..=47 {
        for j in 1..=24 {
            let cell = call!(loc, "getTile", i, j);
            set!(cell,"visi":f64::from((i*24+j)%257)/256.);
        }
    }
    call!(gfx, "setLight");
    let pixels = c.pixels(&light).unwrap();
    for i in 1..=47 {
        for j in 1..=24 {
            put!(format!("pixel{i}_{j}"), pixels[(j + 1) * 49 + i]);
        }
    }
    let info = c.instance("PipPageInfo");
    let view = c.object(&[]);
    let tag = c.object(&[]);
    let background = c.object(&[("width", N(700.)), ("height", N(570.))]);
    let map = c.object(&[("vmap", view.clone()), ("fon", background)]);
    set!(info,"visMap":map,"plTag":tag.clone());
    for i in -1..=1 {
        set!(tag,"x":100*i,"y":50*i);
        call!(info, "funCenter", Null);
        put!(format!("mapX{i}"), c.get(view.clone(), "x")?);
        put!(format!("mapY{i}"), c.get(view.clone(), "y")?);
    }
    for i in -1..=21 {
        put!(format!("skill{i}"), call!(pers, "getSkLevel", i));
        put!(format!("bonus{i}"), call!(pers, "getSkBonus", i));
    }
    for (i, key) in ["attack", "defense", "knowl", "other", ""]
        .into_iter()
        .enumerate()
    {
        put!(format!("post{i}"), call!(pers, "skillIsPost", key));
    }
    set!(pers,"lockPick":7,"hacker":9,"remine":11,"unlockMaster":3,"hackerMaster":5,
        "torsHP":3,"legsHP":3,"bloodHP":3);
    set!(pers,"signal":15);
    for i in 0..7 {
        set!(pers,"repair":i);
        put!(format!("repair{i}"), call!(pers, "getLockTip", 4));
        set!(pers,"headHP":i,"possLockPick":0);
        put!(format!("health{i}"), call!(pers, "dopusk"));
        put!(format!("lock{i}"), call!(pers, "getLockTip", i));
        set!(pers,"possLockPick":1);
        put!(format!("pick{i}"), call!(pers, "getLockTip", i));
        put!(format!("master{i}"), call!(pers, "getLockMaster", i));
    }
    set!(weapon,"precision":8,"precMult":1.5,"owner":player.clone());
    set!(player,"precMultCont":1.25);
    put!("precision", call!(weapon, "resultPrec", 0.5, 2));
    put!("rapid", call!(weapon, "resultRapid", 7, 2));
    let actors = [
        "UnitAIRobot",
        "UnitAlicorn",
        "UnitAnt",
        "UnitBossNecr",
        "UnitBossRaider",
        "UnitGutsy",
        "UnitHellhound",
        "UnitMonstrik",
        "UnitMsp",
        "UnitProtect",
        "UnitRaider",
        "UnitRoller",
        "UnitSentinel",
        "UnitZombie",
        "UnitFish",
    ];
    for (i, class) in actors.into_iter().enumerate() {
        let actor = c.instance(class);
        for j in 0..4 {
            // Fish use random velocities on the ground. Only compare deterministic states.
            set!(actor,"stay":j==0 && class!="UnitFish","isFly":j==1,"isLaz":i32::from(j==2),
                "isPlav":j==3,"plavdy":3,"jumpdy":12,"accel":2,"storona":-1,
                "dx":5,"dy":if j==1{-13}else{2});
            if class == "UnitFish" {
                call!(actor, "jump");
            } else {
                call!(actor, "jump", 0.75);
            }
            for (key, field) in [
                ("dx", "dx"),
                ("dy", "dy"),
                ("fly", "isFly"),
                ("climb", "isLaz"),
            ] {
                put!(format!("{key}{i}_{j}"), c.get(actor.clone(), field)?);
            }
        }
    }
    Ok(out)
}

fn main() -> Result<(), String> {
    let mut args = env::args_os().skip(1);
    let root = args.next().ok_or("missing game directory")?;
    let text = fs::read_to_string(args.next().ok_or("missing log")?).map_err(|e| e.to_string())?;
    // Keep recordings made before the expanded probe usable.
    let extended = text.lines().any(|line| line.starts_with("L1 timeout "));
    let mut expected = capture(Path::new(&root), extended).map_err(|e| format!("{e:?}"))?;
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
