//! Build an isolated AIR fixture and run the same cases through the Rust VM.
use remains_logic::{Result as R, Runtime, V};
use std::{collections::HashMap, env, fs};
use swf::avm2::{read::Reader, types::*, write::Writer};

fn string(pool: &ConstantPool, index: Index<String>) -> &[u8] {
    if index.0 == 0 {
        b""
    } else {
        &pool.strings[index.0 as usize - 1]
    }
}
fn patch(data: &[u8], cases: &[u8]) -> Vec<u8> {
    let off = 5 + data[4..].iter().position(|v| *v == 0).unwrap();
    let mut abc = Reader::new(&data[off..]).read().unwrap();
    let pool = &mut abc.constant_pool;
    let mut changed = false;
    for s in &mut pool.strings {
        if s == b"MATRIX_CASES" {
            *s = cases.to_vec();
            changed = true;
        }
    }
    for cls in &mut abc.instances {
        let Multiname::QName { namespace, name } = pool.multinames[cls.name.0 as usize - 1] else {
            continue;
        };
        let Namespace::Package(ns) = pool.namespaces[namespace.0 as usize - 1] else {
            continue;
        };
        let pkg = string(pool, ns);
        // Keep the method intact but accept a file picker double in this fixture.
        if string(pool, name) == b"MainMenu"
            && std::str::from_utf8(cases).unwrap().contains("filePicker")
        {
            for field in &mut cls.traits {
                if let Multiname::QName { name, .. } = pool.multinames[field.name.0 as usize - 1]
                    && string(pool, name) == b"file"
                    && let TraitKind::Slot { type_name, .. } = &mut field.kind
                {
                    *type_name = Index::new(0);
                }
            }
        }
        if !(pkg == b"fe" || pkg.starts_with(b"fe."))
            || cls.is_interface
            || std::str::from_utf8(cases).unwrap().lines().any(|line| {
                let owner = std::str::from_utf8(string(pool, name)).unwrap();
                line.starts_with(&format!("{owner}.{owner}|"))
                    || (owner == "PipPageInv" && line.starts_with("PipPage.PipPage|"))
                    || (owner == "Script" && line.starts_with("GUI.GUI|"))
                    || (matches!(owner, "Location" | "Tile") && line.starts_with("Land.newLoc|"))
                    || (owner == "Tile" && line.starts_with("Location.Location|"))
                    || (owner == "Bonus" && line.starts_with("Location.createHealBonus|"))
            })
        {
            continue;
        }
        // Fixtures create bare typed receivers. Preserve every constructor under test.
        let m = &mut abc.methods[cls.init_method.0 as usize];
        let body = &mut abc.method_bodies[m.body.unwrap().0 as usize];
        if string(pool, name) != b"TextLoader" {
            m.params.clear();
            m.flags = MethodFlags::empty();
        }
        body.code = vec![0xd0, 0x30, 0xd0, 0x49, 0, 0x47]; // push scope, super(), return
        body.exceptions.clear();
        body.traits.clear();
        body.max_stack = 2;
        body.max_scope_depth = body.init_scope_depth + 1;
        changed = true;
    }
    if !changed {
        return data.to_vec();
    }
    let public = pool
        .namespaces
        .iter()
        .position(|ns| matches!(ns,Namespace::Package(i) if string(pool,*i).is_empty()))
        .unwrap();
    // Expose only selected non-public members in the temporary fixture.
    for q in &mut pool.multinames {
        if let Multiname::QName { namespace, name } = q
            && name.0 > 0
            && matches!(
                pool.namespaces[namespace.0 as usize - 1],
                Namespace::Private(_) | Namespace::Protected(_) | Namespace::StaticProtected(_)
            )
            && matches!(
                pool.strings[name.0 as usize - 1].as_slice(),
                b"weaponAttack"
                    | b"changeWeaponNow"
                    | b"rebuild"
                    | b"recalcWater"
                    | b"scr_t"
                    | b"shoot"
                    | b"getDist"
                    | b"onErrorLoadText"
                    | b"selectHandler"
                    | b"onRightMouse"
                    | b"isKol"
                    | b"addSignPost"
                    | b"addEnSpawn"
                    | b"setNoObj"
                    | b"isAct"
                    | b"insKontur"
                    | b"uslKontur"
                    | b"uslPontur"
                    | b"uslBontur"
                    | b"showSign"
                    | b"sndFall"
                    | b"isrnd"
                    | b"getVel"
                    | b"getRot"
                    | b"setBullet"
                    | b"digger"
                    | b"teleFilter"
                    | b"dieTransform"
                    | b"kR_t"
                    | b"kL_t"
                    | b"kD_t"
                    | b"completeHandler"
                    | b"checkAvail"
            )
        {
            *namespace = Index::new(public as u32 + 1);
        }
    }
    let ns_public = pool.namespaces[public].clone();
    for ns in &mut pool.namespaces {
        if let Namespace::PackageInternal(idx) = ns {
            let pkg = &pool.strings[idx.0.saturating_sub(1) as usize];
            if pkg == b"fe" || pkg.starts_with(b"fe.") {
                *ns = ns_public.clone()
            }
        }
    }
    let mut out = data[..off].to_vec();
    Writer::new(&mut out).write(abc).unwrap();
    out
}
fn transform(src: &[u8], mut edit: impl FnMut(&[u8]) -> Vec<u8>) -> Vec<u8> {
    assert_eq!(&src[..3], b"FWS");
    let mut pos = 12 + (5 + 4 * usize::from(src[8] >> 3)).div_ceil(8);
    let mut out = src[..pos].to_vec();
    while pos < src.len() {
        let start = pos;
        let h = u16::from_le_bytes(src[pos..pos + 2].try_into().unwrap());
        pos += 2;
        let mut size = (h & 63) as usize;
        if size == 63 {
            size = u32::from_le_bytes(src[pos..pos + 4].try_into().unwrap()) as usize;
            pos += 4;
        }
        if h >> 6 == 82 {
            let abc = edit(&src[pos..pos + size]);
            out.extend((h | 63).to_le_bytes());
            out.extend((abc.len() as u32).to_le_bytes());
            out.extend(abc);
        } else {
            out.extend(&src[start..pos + size]);
        }
        pos += size;
    }
    let len = out.len() as u32;
    out[4..8].copy_from_slice(&len.to_le_bytes());
    out
}

// Check the AVM2 instructions, including branch operands, independently of
// the changes to visibility and to unrelated constructors in the test copy.
fn bodies(src: &[u8], cases: &str) -> HashMap<String, Vec<u8>> {
    let wanted: std::collections::HashSet<_> = cases
        .lines()
        .map(|s| s.split('|').next().unwrap())
        .collect();
    let mut found = HashMap::new();
    transform(src, |data| {
        let off = 5 + data[4..].iter().position(|v| *v == 0).unwrap();
        let abc = Reader::new(&data[off..]).read().unwrap();
        let pool = &abc.constant_pool;
        let name = |q: Index<Multiname>| match pool.multinames[q.0 as usize - 1] {
            Multiname::QName { name, .. } => std::str::from_utf8(string(pool, name)).unwrap(),
            _ => "",
        };
        for (inst, cls) in abc.instances.iter().zip(&abc.classes) {
            let owner = name(inst.name);
            let mut add = |method: &str, id: Index<Method>| {
                let key = format!("{owner}.{method}");
                if wanted.contains(key.as_str()) {
                    let body = abc.methods[id.0 as usize].body.unwrap();
                    let code = &abc.method_bodies[body.0 as usize].code;
                    assert!(
                        found.insert(key.clone(), code.clone()).is_none(),
                        "duplicate {key}"
                    );
                }
            };
            add(owner, inst.init_method);
            for t in inst.traits.iter().chain(&cls.traits) {
                if let TraitKind::Method { method, .. } = t.kind {
                    add(name(t.name), method);
                }
            }
        }
        Vec::new()
    });
    assert_eq!(found.len(), wanted.len());
    found
}

fn read(c: &Runtime, vars: &HashMap<&str, V>, token: &str) -> R<V> {
    Ok(match token {
        "stageObject" => c.instance("Stage"),
        "room" => c.instance("Location"),
        "inputFile" => {
            let file = c.instance("FileReference");
            c.set(file.clone(), "name", "sample.txt".into())?;
            file
        }
        "attached" => {
            let clip = c.instance("MovieClip");
            c.call(c.instance("MovieClip"), "addChild", vec![clip.clone()])?;
            clip
        }
        "pony" => {
            let obj = c.instance("MovieClip");
            for name in ["tors", "head", "legs", "magic", "blood", "armor"] {
                c.set(obj.clone(), name, c.instance("MovieClip"))?;
            }
            obj
        }
        "settings" => c.object(&[("data", c.object(&[]))]),
        "keys" => c.array(vec![false.into(); 256]),
        "clipLookup" => c.instance("ClipLoader"),
        "emptyLookup" => c.instance("EmptyLoader"),
        "+visualGUI" => timeline(c, "visualGUI")?,
        "+visPipInv" => timeline(c, "visPipInv")?,
        "filePicker" => c.instance("FixturePicker"),
        "layers" => {
            let parent = c.get(vars["me"].clone(), "visual")?;
            let mut layers = vec![];
            for _ in 0..6 {
                layers.push(c.call(parent.clone(), "addChild", vec![c.instance("Sprite")])?);
            }
            c.array(layers)
        }
        "lookup" => c.instance("FixtureLoader"),
        "buttons" | "square" => {
            let clip = c.instance("MovieClip");
            if token == "buttons" {
                for i in 0..6 {
                    let b = c.instance("MovieClip");
                    c.set(b.clone(), "name", format!("but{i}").into())?;
                    c.call(clip.clone(), "addChild", vec![b])?;
                }
            } else {
                for (field, val) in [
                    ("width", 10),
                    ("height", 10),
                    ("scaleX", 1),
                    ("scaleY", 1),
                    ("rotation", 0),
                    ("numChildren", 0),
                ] {
                    c.set(clip.clone(), field, val.into())?;
                }
            }
            clip
        }
        "progress" => c.object(&[("bytesLoaded", 2.into()), ("bytesTotal", 8.into())]),
        "now" => c.instance("Date"),
        "favorites" => {
            let clip = c.instance("MovieClip");
            for i in 1..=50 {
                let b = c.instance("MovieClip");
                c.set(b.clone(), "name", format!("s{i}").into())?;
                c.call(clip.clone(), "addChild", vec![b])?;
            }
            clip
        }
        "stageClip" => {
            let main = c.instance("Sprite");
            c.set(
                main.clone(),
                "stage",
                c.object(&[("stageHeight", 800.into()), ("stageWidth", 1280.into())]),
            )?;
            main
        }
        "scrollBar" => c.instance("ScrollBar"),
        "graphics" => c.instance("Graphics"),
        "scroll" => c.object(&[("position", 37.into())]),
        "mouse" => c.object(&[("stageX", 0.into()), ("stageY", 0.into())]),
        "key" => c.object(&[("keyCode", 65.into())]),
        "bitmap" => c.bitmap(49, 28, 0)?,
        "opaque" => c.bitmap(49, 28, 0xff000000)?,
        "null" => V::Null,
        "true" => true.into(),
        "false" => false.into(),
        "undefined" => V::U,
        "[]" => c.array(vec![]),
        "{}" => c.object(&[]),
        s if s.starts_with('\'') => s[1..].into(),
        s if s.starts_with('<') => c.xml(s)?,
        s if s.starts_with('+') => {
            let name = s[1..].rsplit('.').next().unwrap();
            let obj = c.instance(name);
            if name == "Loader" {
                c.set(obj.clone(), "contentLoaderInfo", c.instance("LoaderInfo"))?;
            }
            if name == "visualPlayer" {
                c.set(obj.clone(), "osn", c.instance("MovieClip"))?;
            }
            if matches!(
                name,
                "MovieClip" | "Bitmap" | "TextField" | "Sprite" | "visualPlayer"
            ) {
                for (field, val) in [
                    ("x", 0),
                    ("y", 0),
                    ("rotation", 0),
                    ("numChildren", 0),
                    ("alpha", 1),
                    ("scaleX", 1),
                    ("scaleY", 1),
                ] {
                    c.set(obj.clone(), field, val.into())?;
                }
                c.set(obj.clone(), "visible", true.into())?;
                c.set(obj.clone(), "transform", c.object(&[]))?;
            }
            obj
        }
        s if s.starts_with('@') => c.class(s[1..].rsplit('.').next().unwrap()),
        s if s.parse::<f64>().is_ok() => s.parse::<f64>().unwrap().into(),
        s => {
            let mut path = s.split('.');
            let mut v = vars[path.next().unwrap()].clone();
            for key in path {
                v = c.get(v, key)?;
            }
            v
        }
    })
}
// Named display children used by the original Flash timeline.
fn timeline(c: &Runtime, class: &str) -> R<V> {
    let root = c.instance("MovieClip");
    let paths = match class {
        "visualGUI" => {
            "toptext.txt info.infoText odBar.bar odBar.bar2 odBar.maska odBar.maska2 odBar.txt sats textWeapon.weapon textWeapon.holder textWeapon.ammo celObj textItem.kolItem textMana.mana hp vItem mess.mess dial.txt inform.txt inform.but0.text imp.txt hpPet pr_bar levit_poss tharrow portCel selector fav status hpbarboss blood"
        }
        "visPipInv" => "pers skill item scBar butOk butDef cats info bottext nazv emptytext",
        "visPipInvItem" => "nazv ramka back id",
        _ => unreachable!(),
    };
    let mut paths: Vec<String> = paths.split_whitespace().map(str::to_owned).collect();
    if class == "visPipInv" {
        for index in 1..=5 {
            paths.extend([format!("but{index}.id"), format!("but{index}.text")]);
        }
    }
    for path in paths {
        let mut parent = root.clone();
        for field in path.split('.') {
            let mut child = c.get(parent.clone(), field)?;
            if matches!(child, V::U | V::Null) {
                child = c.instance(match field {
                    "infoText" | "weapon" | "holder" | "ammo" | "celObj" | "kolItem" | "mana"
                    | "hp" | "txt" | "text" | "id" => "TextField",
                    _ => "MovieClip",
                });
                c.set(child.clone(), "name", field.into())?;
                c.set(parent.clone(), field, child.clone())?;
                c.call(parent, "addChild", vec![child.clone()])?;
            }
            parent = child;
        }
    }
    Ok(root)
}

fn run(line: &str, game: &[u8]) -> R<String> {
    let c = Runtime::new(1, |c, obj, name, args| match name {
        "load" if c.class_name(obj.clone()) == "FileReference" => {
            let bytes = fs::read("extracted/matrix/air/sample.txt").unwrap();
            c.set(obj, "loaded", (bytes.len() as u32).into())?;
            Ok(V::U)
        }
        "new"
            if matches!(
                c.class_name(obj.clone()).as_str(),
                "visPipInv" | "visPipInvItem"
            ) =>
        {
            timeline(c, &c.class_name(obj))
        }
        "browse" if c.class_name(obj.clone()) == "FixturePicker" => Ok(true.into()),
        "getDefinitionByName"
            if matches!(
                c.text(args[0].clone()).as_str(),
                "vistrapspikes" | "vistrapspikes2"
            ) =>
        {
            Ok(c.class(&c.text(args[0].clone())))
        }
        "getDefinitionByName" => Err(remains_logic::Flow::Error("missing symbol".into())),
        "getObj" if c.class_name(obj.clone()) == "ClipLoader" => Ok(c.instance("MovieClip")),
        "getObj" if c.class_name(obj.clone()) == "EmptyLoader" => Ok(V::Null),
        "getObj" if c.class_name(obj.clone()) == "FixtureLoader" => {
            Ok(c.object(&[("id", args[0].clone())]))
        }
        "new" if c.class_name(obj.clone()) == "hpBar" => {
            let bar = c.instance("hpBar");
            c.set(bar.clone(), "goldstar", c.instance("MovieClip"))?;
            Ok(bar)
        }
        "new" if c.class_name(obj.clone()) == "itemArt" => {
            let item = c.instance("itemArt");
            for child in ["art", "id", "nazv"] {
                c.set(item.clone(), child, c.instance("MovieClip"))?;
            }
            Ok(item)
        }
        "getBounds" => Ok(c.object(&[("left", 0.into()), ("top", 0.into())])),
        "new"
            if matches!(
                c.class_name(obj.clone()).as_str(),
                "tileGwall"
                    | "signPost"
                    | "TextLoader"
                    | "visBlack"
                    | "visBodyStay"
                    | "Bitmap"
                    | "MovieClip"
                    | "MouseCursorData"
                    | "visCurArrow"
                    | "visCurTarget"
                    | "visCurTarget1"
                    | "visCurTarget2"
                    | "satsCel"
                    | "URLLoader"
                    | "lootShine"
                    | "vistrapspikes"
                    | "vistrapspikes2"
                    | "Trasser"
            ) =>
        {
            Ok(c.instance(&c.class_name(obj)))
        }
        "new"
            if matches!(
                c.class_name(obj.clone()).as_str(),
                "visualBonus" | "visualHealBonus"
            ) =>
        {
            let clip = c.instance(&c.class_name(obj));
            c.set(clip.clone(), "bonus", c.instance("MovieClip"))?;
            Ok(clip)
        }
        "clear"
        | "lineStyle"
        | "lineTo"
        | "moveTo"
        | "stopDrag"
        | "stop"
        | "play"
        | "startDrag"
        | "draw"
        | "copyPixels"
        | "copyChannel"
        | "fillRect"
        | "pauseForGCIfCollectionImminent"
        | "registerCursor" => Ok(V::U),
        _ => Err(remains_logic::Flow::Unbound(format!(
            "{}.{}",
            c.class_name(obj),
            name
        ))),
    });
    c.local_offset_minutes.set(
        env::var("MATRIX_OFFSET")
            .unwrap_or_default()
            .parse()
            .unwrap_or_default(),
    );
    c.elapsed_ms.set(1234.);
    let mut vars = HashMap::new();
    let mut parts = line.split('|');
    let key = parts.next().unwrap();
    if matches!(
        key,
        "BackObj.BackObj"
            | "Pers.perkPoss"
            | "Unit.initIcos"
            | "Effect.Effect"
            | "LandLoader.LandLoader"
            | "Item.itemTip"
            | "LootGen.init"
            | "Effect.getXmlParam"
            | "PipBuck.setArmor"
            | "Invent.getMed"
    ) {
        remains_import::bind_game_data(&c, game).unwrap();
    }
    for assign in parts.next().unwrap().split(';') {
        let (path, token) = assign.split_once('=').unwrap();
        let v = read(&c, &vars, token)?;
        if let Some((parent, field)) = path.rsplit_once('.') {
            c.set(read(&c, &vars, parent)?, field, v)?;
        } else {
            vars.insert(path, v);
        }
    }
    let mut args = parts
        .next()
        .unwrap()
        .split(',')
        .filter(|s| !s.is_empty())
        .map(|s| read(&c, &vars, s))
        .collect::<R<Vec<_>>>()?;
    if let Some(trigger) = vars.get("trigger") {
        if let Some(panel) = vars.get("panel") {
            c.call(panel.clone(), "addChild", vec![trigger.clone()])?;
        }
        args = vec![c.object(&[
            ("currentTarget", trigger.clone()),
            ("position", 37.into()),
            ("target", trigger.clone()),
        ])];
    }
    if let Some((owner, method)) = key.split_once('.')
        && owner == method
        && owner != "Part"
    {
        let receiver = c.instance(owner);
        if owner == "PipPage" {
            // PipPageInv supplies these fields before its super() call.
            c.set(receiver.clone(), "itemClass", c.class("visPipInvItem"))?;
            c.set(receiver.clone(), "isLC", true.into())?;
            c.set(receiver.clone(), "isRC", true.into())?;
        }
        vars.insert("me", receiver);
    }
    let event = args.first().cloned();
    let result = c.call(
        vars["me"].clone(),
        key.split('.').next_back().unwrap(),
        args,
    )?;
    if key.ends_with(".nsClick") {
        return Ok(c.text(c.get(event.unwrap(), "$stopped")?));
    }
    if key == "Location.drawMapObj" {
        return Ok((c.pixels(&vars["b"]).unwrap()[0] & 0xffffff).to_string());
    }
    if key.ends_with(".selectHandler") {
        let file = c.get(vars["me"].clone(), "file")?;
        println!("FILE sample.txt {}", c.text(c.get(file, "loaded")?));
    }
    if key == "World.time___metr" {
        let a = c.get(vars["me"].clone(), "d1")?;
        let b = c.get(vars["me"].clone(), "d2")?;
        if a == b && a == V::N(c.elapsed_ms.get()) {
            return Ok("synchronized".into());
        }
    }
    vars.insert("ret", result);
    let mut out = vec![];
    for path in parts.next().unwrap().split(',') {
        let v = read(&c, &vars, path)?;
        out.push(match v {
            V::S(text) => format!("s:{text}"),
            V::Id(_) if matches!(c.class_name(v.clone()).as_str(), "XML" | "XMLList") => {
                format!("xml:{}", c.text(v))
            }
            V::Id(_) => format!("@{}", c.class_name(v)),
            _ => c.text(v),
        });
    }
    Ok(out.join("|"))
}
fn main() {
    let args: Vec<_> = env::args().collect();
    let cases = fs::read_to_string(&args[1]).unwrap();
    let game = fs::read(&args[2]).unwrap();
    if args.len() == 4 {
        let base = fs::read(&args[3]).unwrap();
        let dir = std::path::Path::new(&args[1]).parent().unwrap().join("air");
        let mut verified = 0;
        // GUI, PipPage and Weapon also serve as bare receivers (or base classes).
        let split = cases.lines().any(|line| line.starts_with("GUI.GUI|"));
        let mut groups = [String::new(), String::new()];
        for line in cases.lines() {
            let (class, method) = line.split('|').next().unwrap().split_once('.').unwrap();
            let group = &mut groups
                [usize::from(split && (class == method || line.starts_with("Land.newLoc|")))];
            group.push_str(line);
            group.push('\n');
        }
        for (group, file) in groups.iter().zip(["probe.swf", "constructors.swf"]) {
            if group.is_empty() {
                continue;
            }
            let probe = transform(&base, |data| patch(data, group.as_bytes()));
            let original = bodies(&game, group);
            for (key, code) in bodies(&probe, group) {
                assert!(original[&key] == code, "changed method body {key}");
            }
            verified += original.len();
            fs::write(dir.join(file), probe).unwrap();
        }
        println!("AVM2 {verified}");
    }
    for line in cases.lines() {
        let key = line.split('|').next().unwrap();
        let result = std::panic::catch_unwind(|| run(line, &game));
        println!(
            "R {key} {}",
            match result {
                Ok(Ok(v)) => v,
                Ok(Err(e)) => format!("!{e:?}"),
                Err(_) => "!panic".into(),
            }
        );
    }
}
