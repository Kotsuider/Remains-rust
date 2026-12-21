//! Compare a level-zero AIR capture with the Rust constructors. See tools/trace-air.ps1.
use quick_xml::{Reader, events::Event};
use remains_data::classes::*;
use std::{collections::BTreeMap, env, fs, path::Path};

type Result<T> = std::result::Result<T, std::boxed::Box<dyn std::error::Error>>;
type Rows = BTreeMap<String, String>;
trait Air {
    fn air(&self) -> String;
}
macro_rules! scalar {($($ty:ty),*)=>{$(impl Air for $ty {fn air(&self)->String{self.to_string()}})*}}
scalar!(bool, i32, f64);
impl Air for Option<String> {
    fn air(&self) -> String {
        self.clone().unwrap_or_else(|| "null".into())
    }
}
impl Air for Value {
    fn air(&self) -> String {
        match self {
            Value::Number(n) => n.to_string(),
            Value::Text(s) => s.clone(),
            _ => panic!("expected scalar {self:?}"),
        }
    }
}
macro_rules! fields {($out:ident,$label:expr,$obj:expr,$($key:ident),+)=>{{
 let obj=&$obj;
 $($out.insert(format!("{} {}",$label,stringify!($key)),obj.$key.air());)+
}}}
fn cases() -> Result<Vec<(String, Node)>> {
    let mut reader = Reader::from_str(include_str!("../../../tools/level0.xml"));
    let mut rows: Vec<(String, Node)> = vec![];
    loop {
        match reader.read_event()? {
            Event::Start(e) | Event::Empty(e) => {
                let mut attrs = Attributes::new();
                for a in e.attributes() {
                    let a = a?;
                    attrs.insert(
                        std::str::from_utf8(a.key.as_ref())?.to_owned(),
                        a.unescape_value()?.into_owned(),
                    );
                }
                match e.name().as_ref() {
                    b"cases" => {}
                    b"options" => rows.last_mut().unwrap().1.options = attrs,
                    b"q" => rows.last_mut().unwrap().1.quests.push(Node {
                        attrs,
                        ..Default::default()
                    }),
                    name => rows.push((
                        std::str::from_utf8(name)?.into(),
                        Node {
                            attrs,
                            ..Default::default()
                        },
                    )),
                }
            }
            Event::Eof => return Ok(rows),
            _ => {}
        }
    }
}
fn snapshot(root: &Path) -> Result<Rows> {
    let mut out = Rows::new();
    macro_rules! put {
        ($label:expr,$field:expr,$v:expr) => {
            out.insert(format!("{} {}", $label, $field), ($v).to_string())
        };
    }
    macro_rules! construct {($($name:ident),*)=>{$(let _=$name::new();put!("Construct",stringify!($name),true);)*}}
    construct!(
        AllData,
        GameData,
        Res,
        Snd,
        LootGen,
        RoomsCamp,
        RoomsCanter,
        RoomsEncl,
        RoomsMane,
        RoomsMbase,
        RoomsPi,
        RoomsPlant,
        RoomsProb,
        RoomsSerial,
        RoomsSerial2,
        RoomsSewer,
        RoomsStable
    );
    for (i, (kind, node)) in cases()?.into_iter().enumerate() {
        let label = format!("{kind}{i}");
        match kind.as_str() {
            "Room" => fields!(
                out,
                label,
                Room::new(node),
                id,
                tip,
                rx,
                ry,
                rz,
                lvl,
                back,
                kol,
                rnd
            ),
            "Form" => fields!(
                out,
                label,
                Form::new(Some(&node.attrs)),
                id,
                idMirror,
                tip,
                vid,
                front,
                back,
                rear,
                mat,
                hp,
                thre,
                indestruct,
                phis,
                shelf,
                diagon,
                stair,
                lurk
            ),
            "BlitAnim" => fields!(
                out,
                label,
                BlitAnim::new(&node.attrs),
                id,
                firstf,
                maxf,
                retf,
                replay,
                st,
                stab,
                f,
                df
            ),
            "LandAct" => fields!(
                out,
                label,
                LandAct::new(node),
                id,
                tip,
                begLocX,
                begLocY,
                mLocX,
                mLocY,
                dif,
                biom,
                conf,
                gameStage,
                lootLimit,
                list,
                rnd,
                autoLevel,
                test,
                fin,
                prob,
                exitProb,
                loadScr,
                xp,
                rad,
                wrad,
                wdam,
                wtipdam,
                tipWater,
                color,
                sndMusic,
                postMusic,
                fon,
                backwall,
                border,
                visMult,
                opacWater,
                darkness,
                artFire,
                access,
                visited,
                passed
            ),
            "Quest" => {
                let mut log = QuestLog::default();
                let save = QuestSave {
                    id: None,
                    state: 2,
                    est: 3,
                    gived: 4,
                    invis: Some(false),
                    subs: [(
                        "child".into(),
                        QuestSave {
                            state: 1,
                            est: 2,
                            ..Default::default()
                        },
                    )]
                    .into(),
                };
                let saved = node.attrs["id"] == "probeSaved";
                let mut triggers = BTreeMap::new();
                let idx = log.add(&mut triggers, &node, saved.then_some(&save), None);
                let q = &log.entries[idx];
                fields!(
                    out, label, q, id, nazv, info, empl, main, sub, nsub, auto, isCheck, nn,
                    collect, colTip, isDel, give, est, kol, canBeUse, gived, pay, hidden, invis,
                    result, report, begDial, endDial, endScript, state, sp, xp, rep, trigger,
                    triggerSet
                );
                let Value::Array(children) = &q.subs else {
                    return Err("missing children".into());
                };
                put!(label, "children", children.len());
                if saved {
                    let child = &log.entries[1];
                    fields!(
                        out, "Child", child, id, nazv, sub, nsub, collect, kol, est, colTip, isDel,
                        result, state
                    );
                    put!(
                        label,
                        "link",
                        matches!(&q.subsId,Value::Object(m) if matches!(m["child"],Value::Handle(1)))
                            && matches!(children[0], Value::Handle(1))
                            && matches!(child.par, Value::Handle(0))
                    );
                    put!(label, "triggerValue", triggers["probeTrigger"].air());
                }
            }
            _ => return Err(kind.into()),
        }
    }
    fields!(
        out,
        "Tile",
        Tile::new(-2, 24),
        X,
        Y,
        phX1,
        phX2,
        phY1,
        phY2,
        hp,
        place,
        grav,
        shelf,
        phis
    );
    fields!(out, "Pt", Pt::new(), X, Y, dx, dy, sloy, stay, in_chain);
    fields!(
        out,
        "Trasser",
        Trasser::new(),
        X,
        Y,
        dx,
        dy,
        ddx,
        ddy,
        stay,
        liv,
        explRadius
    );
    let camera = Camera::new(77);
    fields!(
        out, "Camera", camera, X, Y, screenX, screenY, moved, maxsx, maxsy, maxvx, maxvy, scaleV,
        scaleS, showX
    );
    put!("Camera", "owner", matches!(camera.w, Value::Handle(77)));
    let mut scene = Scene::default();
    let root_view = scene.clip();
    let sats = scene.sats(root_view);
    fields!(out, "Sats", sats, od, odv, odd, limOd, active, skillConf);
    put!("Sats", "visible", scene.clips[0].visible);
    put!(
        "Sats",
        "order",
        matches!((sats.trasser,sats.radius),(Value::Handle(a),Value::Handle(b)) if scene.clips[0].children==[a,b])
    );
    let (Value::Array(a), Value::Array(b)) = (sats.que, sats.units) else {
        return Err("missing SATS queue".into());
    };
    put!("Sats", "queues", a.len() + b.len());
    let v = remains_import::player::Player::load(root)?.visual;
    macro_rules! visual {($($name:ident),*)=>{$(put!("Visual",stringify!($name),matches!(v.$name,Value::Handle(_)));)*}}
    visual!(cryst, fetter, inh, osn, rat, shit, svet);
    let mut ui = Scene::default();
    let views = ConsoleViews {
        root: ui.clip(),
        input: ui.clip(),
        enter: ui.clip(),
        close: ui.clip(),
        help: ui.clip(),
        weapons: ui.clip(),
        items: ui.clip(),
    };
    let console = ui.console(views, Some("seed".into()), &ConsoleData::default());
    put!(
        "Console",
        "hidden",
        [0, 4, 5, 6].iter().all(|&i| !ui.clips[i].visible)
    );
    let Value::Array(history) = console.ist else {
        return Err("missing history".into());
    };
    put!("Console", "history", history[0].air());
    put!(
        "Console",
        "handlers",
        matches!(ui.clips[1].actions[..], [Action::KeyDown])
            && matches!(ui.clips[2].actions[..], [Action::Enter])
            && matches!(ui.clips[3].actions[..], [Action::Close])
    );
    let menu = Menu {
        root: ui.clip(),
        target: [0.; 2],
        origin: [0.; 2],
        pistol: [0.; 2],
    };
    let sky = Clouds {
        root: ui.clip(),
        image: ui.clip(),
        mask: ui.clip(),
    };
    let (image, mask) = (sky.image, sky.mask);
    let _ = ui.displacement(menu, Some(sky), || 0.5);
    let clip = &ui.clips[image as usize];
    put!("Displ", "mask", clip.mask == Some(mask));
    put!("Displ", "screen", clip.screen_blend);
    put!(
        "Displ",
        "cache",
        clip.cached && ui.clips[mask as usize].cached
    );
    let mut loads = Loads::default();
    fields!(
        out,
        "Text",
        loads.text("lang.xml".into(), true, None),
        textFile,
        progressLoad,
        loaded,
        errLoad,
        n
    );
    fields!(
        out,
        "Graphics",
        loads.graphics(42, "texture.swf".into(), 0),
        id,
        isLoad,
        progressLoad
    );
    put!("Graphics", "delta", loads.graphics.kol);
    Ok(out)
}

fn main() -> Result<()> {
    let mut args = env::args_os().skip(1);
    let root = args.next().ok_or("missing game directory")?;
    let log = fs::read_to_string(args.next().ok_or("missing AIR log")?)?;
    if !log.lines().any(|l| l.trim_end() == "DONE")
        || log
            .lines()
            .any(|l| l.starts_with("ERROR") || l.contains("Error: Error #"))
    {
        return Err("incomplete or failed AIR capture".into());
    }
    let mut rust = snapshot(Path::new(&root))?;
    let count = rust.len();
    let mut failed = 0;
    for line in log.lines().filter_map(|s| s.strip_prefix("L0 ")) {
        let mut parts = line.splitn(3, ' ');
        let key = format!(
            "{} {}",
            parts.next().unwrap(),
            parts.next().ok_or("missing key")?
        );
        let expected = parts.next().ok_or("missing value")?.trim_end_matches('\r');
        let actual = rust
            .remove(&key)
            .ok_or_else(|| format!("unexpected or duplicate {key}"))?;
        if actual != expected {
            eprintln!("{key} AIR={expected:?} Rust={actual:?}");
            failed += 1;
        }
    }
    if !rust.is_empty() {
        return Err(format!("missing AIR rows: {:?}", rust.keys()).into());
    }
    if failed != 0 {
        return Err(format!("{failed} of {count} observations differ").into());
    }
    println!("Level 0: {count} matching observations including 17 construction-only checks");
    Ok(())
}
