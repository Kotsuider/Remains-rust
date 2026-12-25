//! Read-only base installation probe and first room preview.
use quick_xml::{Reader, events::Event};
use std::{error::Error, fs, io::Read, path::Path};

mod abc;
mod campaign;
pub use campaign::CampaignData;
mod materials;
mod objects;
pub mod player;
mod textures;
pub use materials::{Magazine, Materials};
pub use remains_data::{Coord, Grid, HEIGHT, Land, Room, RoomTrigger, TriggerKind, WIDTH};
pub use textures::Textures;
pub const ROOM: &str = "room_1_0";
type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// Bind the two embedded data banks to an isolated logic session.
pub fn bind_game_data(runtime: &remains_logic::Runtime, swf: &[u8]) -> Result<()> {
    for (name, xml) in [
        ("fe.AllData.d", abc::all_data(swf)?),
        ("fe.GameData.d", abc::game_data(swf)?),
    ] {
        let data = runtime.xml(xml).map_err(|e| format!("{name}: {e:?}"))?;
        runtime.bind_resource(name, data);
    }
    Ok(())
}

/// Bind `Res.d` from `lang.xml` and its matching `text_*.xml` table in `root`.
/// Returns the selected language ID (e.g. `"ru"` or `"en"`).
pub fn bind_localization(
    runtime: &remains_logic::Runtime,
    root: &Path,
    preferred_lang: &str,
) -> Result<String> {
    let lang_xml_path = root.join("lang.xml");
    let mut selected_id = preferred_lang.to_owned();
    let mut selected_file = format!("text_{preferred_lang}.xml");
    let mut default_id = None;
    let mut default_file = None;
    let mut first = None;
    if let Ok(raw) = fs::read_to_string(&lang_xml_path) {
        let mut reader = Reader::from_str(&raw);
        let mut fallback_id = String::new();
        loop {
            match reader.read_event()? {
                Event::Start(e) if e.name().as_ref() == b"all" => {
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == b"default" {
                            fallback_id = attr.unescape_value()?.into_owned();
                        }
                    }
                }
                Event::Start(e) | Event::Empty(e) if e.name().as_ref() == b"lang" => {
                    let mut id = None;
                    let mut file = None;
                    let mut off = false;
                    for attr in e.attributes().flatten() {
                        match attr.key.as_ref() {
                            b"id" => id = Some(attr.unescape_value()?.into_owned()),
                            b"file" => file = Some(attr.unescape_value()?.into_owned()),
                            b"off" => off = attr.unescape_value()? == "1",
                            _ => {}
                        }
                    }
                    if !off && let (Some(id), Some(file)) = (id, file) {
                        if first.is_none() {
                            first = Some((id.clone(), file.clone()));
                        }
                        if id == preferred_lang {
                            selected_id = id;
                            selected_file = file;
                            default_id = None;
                            break;
                        }
                        if id == fallback_id {
                            default_id = Some(id);
                            default_file = Some(file);
                        }
                    }
                }
                Event::Eof => break,
                _ => {}
            }
        }
        if let (Some(id), Some(file)) = (default_id, default_file)
            && !root.join(&selected_file).exists()
        {
            selected_id = id;
            selected_file = file;
        } else if !root.join(&selected_file).exists()
            && let Some((id, file)) = first
        {
            selected_id = id;
            selected_file = file;
        }
    }
    let text_path = root.join(&selected_file);
    let raw = fs::read_to_string(&text_path).map_err(|e| format!("{selected_file} — {e}"))?;
    let dict = runtime
        .xml(&raw)
        .map_err(|e| format!("{selected_file}: {e:?}"))?;
    let res = runtime.class("Res");
    runtime
        .set(res, "d", dict)
        .map_err(|e| format!("Res.d: {e:?}"))?;
    Ok(selected_id)
}

pub fn load(root: &Path) -> Result<Grid> {
    Ok(load_begin(root, &[ROOM])?.remove(0))
}

pub fn load_begin(root: &Path, names: &[&str]) -> Result<Vec<Grid>> {
    let (land, _) = load_land(root)?;
    names
        .iter()
        .map(|name| {
            land.values()
                .find(|room| room.name == *name)
                .map(|room| room.grid.clone())
                .ok_or_else(|| format!("Комната {name} не найдена").into())
        })
        .collect()
}

pub fn load_land(root: &Path) -> Result<(Land, Materials)> {
    let descriptor = fs::read_to_string(root.join("application.xml"))
        .map_err(|e| format!("application.xml — {e}"))?;
    let mut reader = Reader::from_str(&descriptor);
    loop {
        match reader.read_event()? {
            Event::Start(e) if e.name().as_ref() == b"content" => {
                let entry = reader.read_text(e.name())?;
                if entry.trim() != "pfe.swf" {
                    return Err(format!("Неизвестный профиль application.xml — {entry}").into());
                }
                break;
            }
            Event::Eof => return Err("В application.xml отсутствует content".into()),
            _ => (),
        }
    }
    for name in [
        "pfe",
        "texture",
        "texture1",
        "sprite",
        "sprite1",
        "sound",
        "sound_unit",
        "sound_weapon",
    ] {
        let file = format!("{name}.swf");
        let mut header = [0; 8];
        fs::File::open(root.join(&file))
            .and_then(|mut f| f.read_exact(&mut header))
            .map_err(|e| format!("{file} — {e}"))?;
        if !matches!(&header[..3], b"FWS" | b"CWS") {
            return Err(format!("Неподдерживаемый заголовок {file}").into());
        }
    }
    let materials = Materials::from_swf(&fs::read(root.join("pfe.swf"))?)
        .map_err(|e| format!("pfe.swf — {e}"))?;
    let path = root.join("Rooms/rooms_begin.xml");
    let data = fs::read_to_string(&path).map_err(|e| format!("{} — {e}", path.display()))?;
    let mut land = Land::new();
    let mut invalid = None;
    placed_rooms(&data, &materials, false, |name, coord, grid| {
        let Some(key) = coord else {
            invalid = Some(format!("Нет координат {name}"));
            return false;
        };
        if land
            .insert(
                key,
                Room {
                    name: name.to_owned(),
                    grid,
                },
            )
            .is_some()
        {
            invalid = Some(format!("Повтор координат {key:?}"));
            return false;
        }
        true
    })
    .map_err(|e| format!("{} — {e}", path.display()))?;
    if let Some(e) = invalid {
        return Err(e.into());
    }
    Ok((land, materials))
}

fn attributes(
    node: &quick_xml::events::BytesStart<'_>,
) -> Result<remains_data::classes::Attributes> {
    let mut attrs = remains_data::classes::Attributes::new();
    for attr in node.attributes() {
        let attr = attr?;
        attrs.insert(
            std::str::from_utf8(attr.key.into_inner())?.to_owned(),
            attr.unescape_value()?.into_owned(),
        );
    }
    Ok(attrs)
}

fn parse_trigger(
    a: &remains_data::classes::Attributes,
    mirror: bool,
) -> Option<remains_data::RoomTrigger> {
    use remains_data::{CELL, RoomTrigger, TriggerKind};
    let id = a.get("id")?.as_str();
    let uid = a.get("uid").cloned().unwrap_or_default();
    let mess = a.get("mess").cloned().unwrap_or_default();
    let kind = if id == "area" {
        TriggerKind::Area
    } else if id.starts_with("door") {
        TriggerKind::Door
    } else if uid.starts_with("trSign") || !mess.is_empty() {
        TriggerKind::Sign
    } else {
        return None;
    };
    let cx = a.get("x")?.parse::<f64>().ok()?;
    let cy = a.get("y")?.parse::<f64>().ok()?;
    let cells_w = a
        .get("w")
        .and_then(|v| v.parse::<f64>().ok())
        .unwrap_or(1.0)
        .max(1.0);
    let cells_h = a
        .get("h")
        .and_then(|v| v.parse::<f64>().ok())
        .unwrap_or(if kind == TriggerKind::Door { 2.0 } else { 1.0 })
        .max(1.0);
    let x_cells = if mirror {
        WIDTH as f64 - cx - cells_w
    } else {
        cx
    };
    let y_cells = if kind == TriggerKind::Door {
        (cy + 1.0 - cells_h).max(0.0)
    } else {
        cy
    };
    let locked = a
        .get("lock")
        .and_then(|v| v.parse::<i32>().ok())
        .is_some_and(|v| v > 0);
    let open = a
        .get("open")
        .and_then(|v| v.parse::<i32>().ok())
        .is_some_and(|v| v > 0);
    let down = a
        .get("down")
        .and_then(|v| v.parse::<i32>().ok())
        .is_some_and(|v| v > 0);
    Some(RoomTrigger {
        kind,
        id: id.to_owned(),
        uid,
        mess,
        x: x_cells * CELL,
        y: y_cells * CELL,
        w: cells_w * CELL,
        h: cells_h * CELL,
        down,
        locked,
        open,
    })
}

/// Visit room templates in XML order. Returning false stops after the current room.
// @as3 partial fe.loc.Location.buildLoc | Room coordinates, tiles, backdrops, water and decoration placement.
pub fn visit_rooms(
    xml: &str,
    materials: &Materials,
    mirror: bool,
    mut visit: impl FnMut(&str, Grid) -> bool,
) -> Result<()> {
    placed_rooms(xml, materials, mirror, |name, _, grid| visit(name, grid))
}
// @as3 partial fe.loc.Land.buildSpecifLand | Fixed opening rooms. No procedural generation.
fn placed_rooms(
    xml: &str,
    materials: &Materials,
    mirror: bool,
    mut visit: impl FnMut(&str, Option<Coord>, Grid) -> bool,
) -> Result<()> {
    let mut template = remains_data::classes::Node::default();
    let mut coord = None;
    let mut reader = Reader::from_str(xml);
    let mut name = None;
    let mut grid = Grid::default();
    let mut container = None;
    let mut water = HEIGHT;
    let mut row = 0;
    loop {
        let event = reader.read_event()?;
        let nested = matches!(event, Event::Start(_));
        match event {
            Event::Start(e) if e.name().as_ref() == b"room" => {
                coord = match (e.try_get_attribute("x")?, e.try_get_attribute("y")?) {
                    (Some(x), Some(y)) => {
                        Some((x.unescape_value()?.parse()?, y.unescape_value()?.parse()?))
                    }
                    _ => None,
                };
                template.attrs = attributes(&e)?;
                name = Some(
                    template
                        .attrs
                        .get("name")
                        .ok_or("Missing room.name")?
                        .clone(),
                );
                row = 0;
                water = HEIGHT;
            }
            Event::Start(e) | Event::Empty(e)
                if name.is_some() && e.name().as_ref() == b"options" =>
            {
                template.options = attributes(&e)?;
                if let Some(a) = e.try_get_attribute("color")? {
                    grid.1.color = a.unescape_value()?.into_owned();
                }
                if let Some(a) = e.try_get_attribute("backwall")? {
                    grid.1.wall = a.unescape_value()?.into_owned();
                }
                if let Some(a) = e.try_get_attribute("wtip")? {
                    grid.1.water_kind = a
                        .unescape_value()?
                        .parse::<usize>()
                        .unwrap_or_default()
                        .min(3);
                }
                if let Some(a) = e.try_get_attribute("wlevel")? {
                    water = a.unescape_value()?.parse::<i32>()?.max(0) as usize;
                }
                if let Some(a) = e.try_get_attribute("dark")? {
                    grid.1.darkness = a.unescape_value()?.parse::<i32>().unwrap_or_default();
                }
                if let Some(a) = e.try_get_attribute("wopac")? {
                    grid.1.water_opacity = a.unescape_value()?.parse::<f64>().unwrap_or_default();
                }
                if e.try_get_attribute("retdark")?.is_some() {
                    grid.1.ret_dark = true;
                }
                if e.try_get_attribute("noblack")?.is_some() {
                    grid.1.black = false;
                }
            }
            Event::Empty(e) | Event::Start(e) if name.is_some() && e.name().as_ref() == b"obj" => {
                container = None;
                let a = attributes(&e)?;
                if let Some(trigger) = parse_trigger(&a, mirror) {
                    grid.1.triggers.push(trigger);
                }
                if let Some(spawn) = objects::placement(&e, materials, mirror)? {
                    if nested
                        && e.try_get_attribute("lock")?
                            .is_none_or(|a| a.value.as_ref() == b"0")
                    {
                        container = Some(grid.1.boxes.len());
                    }
                    grid.1.boxes.push(spawn);
                }
            }
            Event::End(e) if e.name().as_ref() == b"obj" => container = None,
            Event::Empty(e) | Event::Start(e) if e.name().as_ref() == b"item" => {
                if let Some(index) = container {
                    let mut a = attributes(&e)?;
                    let id = a.remove("id").ok_or("missing item id")?;
                    let count = a
                        .get("kol")
                        .map(|v| v.parse::<u32>())
                        .transpose()?
                        .unwrap_or(1);
                    if count > 0 {
                        grid.1.boxes[index].contents.push((id, count));
                    }
                }
            }
            Event::Empty(e) | Event::Start(e) if name.is_some() && e.name().as_ref() == b"back" => {
                grid.1.decorations.push(materials.decoration(&e, mirror)?);
            }
            Event::Start(e) if name.is_some() && e.name().as_ref() == b"a" => {
                let raw = reader.read_text(e.name())?;
                let line = quick_xml::escape::unescape(raw.trim())?;
                let room = name.as_deref().unwrap_or_default();
                if row >= HEIGHT || line.split('.').count() != WIDTH {
                    return Err(format!("{room} — неверный размер строки {}", row + 1).into());
                }
                for (col, code) in line.split('.').enumerate() {
                    let x = if mirror { WIDTH - 1 - col } else { col };
                    let mut t = materials
                        .decode(code, mirror)
                        .map_err(|e| format!("{room} ({col},{row}) {code} — {e}"))?;
                    if t.stair != 0
                        && row > 0
                        && t.phis == 0
                        && !t.shelf
                        && grid.at(x, row - 1).stair != t.stair
                    {
                        t.shelf = true;
                        t.sprites[0] += 1;
                    }
                    if (x == 0 || x == WIDTH - 1 || row == 0 || row == HEIGHT - 1) && t.phis > 0 {
                        t.indestructible = true;
                    }
                    grid.0[row * WIDTH + x] = t;
                }
                row += 1;
            }
            Event::End(e) if e.name().as_ref() == b"room" => {
                let room = name.take().ok_or("Нет начала комнаты")?;
                if row != HEIGHT {
                    return Err(format!("{room} — ожидалось {HEIGHT} строк, получено {row}").into());
                }
                for t in grid.0.iter_mut().skip(water.min(HEIGHT) * WIDTH) {
                    t.water = true;
                }
                grid.1.template = remains_data::classes::Room::new(std::mem::take(&mut template));
                grid.1.decorations.sort_by_key(|d| d.layer);
                if !visit(&room, coord, std::mem::take(&mut grid)) {
                    return Ok(());
                }
            }
            Event::Eof if name.is_some() => return Err("Оборванный room".into()),
            Event::Eof => return Ok(()),
            _ => (),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_cells_and_mirror() {
        let line = format!("<a>{}</a>", ".".repeat(WIDTH - 1));
        let xml = format!(
            "<room name='r'>{}<options wlevel='2'/></room>",
            line.repeat(HEIGHT)
        );
        let mut count = 0;
        visit_rooms(&xml, &Materials::default(), true, |_, g| {
            assert!(!g.at(0, 1).water);
            assert!(g.at(47, 2).water);
            count += 1;
            true
        })
        .unwrap();
        assert_eq!(count, 1);
    }

    #[test]
    fn parses_area_door_and_sign_triggers() {
        let line = format!("<a>{}</a>", ".".repeat(WIDTH - 1));
        let xml = format!(
            "<room name='r'>{}<obj id='area' uid='trCont' mess='trCont' x='10' y='5' w='3'/><obj id='door1' x='20' y='15' lock='1'/><obj id='wallcab' uid='trSign1' x='5' y='10'/></room>",
            line.repeat(HEIGHT)
        );
        visit_rooms(&xml, &Materials::default(), false, |_, g| {
            assert_eq!(g.1.triggers.len(), 3);
            assert_eq!(g.1.triggers[0].kind, TriggerKind::Area);
            assert_eq!(g.1.triggers[0].uid, "trCont");
            assert_eq!(g.1.triggers[0].w, 120.0);
            assert_eq!(g.1.triggers[1].kind, TriggerKind::Door);
            assert!(g.1.triggers[1].locked);
            assert_eq!(g.1.triggers[1].h, 80.0);
            assert_eq!(g.1.triggers[2].kind, TriggerKind::Sign);
            assert_eq!(g.1.triggers[2].uid, "trSign1");
            true
        })
        .unwrap();
    }
    #[test]
    fn reject_incomplete_grid() {
        assert!(
            visit_rooms(
                "<room name='r'><a>C</a></room>",
                &Materials::default(),
                false,
                |_, _| true
            )
            .is_err()
        );
    }

    #[test]
    #[ignore = "requires REMAINS_GAME pointing to the base installation"]
    fn installed_campaign_and_items() {
        let root = std::path::PathBuf::from(std::env::var_os("REMAINS_GAME").unwrap());
        let bytes = fs::read(root.join("pfe.swf")).unwrap();
        let data = CampaignData::from_swf(&bytes).unwrap();
        let mut game = data.new_game(&Default::default());
        assert!(game.lands.contains_key("begin"));
        let index = data.add_quest(&mut game, "toExit", None).unwrap();
        assert_eq!(game.quests.entries[index].id.as_deref(), Some("toExit"));
        let runtime = remains_logic::Runtime::default();
        bind_game_data(&runtime, &bytes).unwrap();
        let item = runtime.instance("Item");
        runtime.set(item.clone(), "id", "bat".into()).unwrap();
        runtime.call(item.clone(), "itemTip", vec![]).unwrap();
        assert_eq!(runtime.get(item, "tip").unwrap(), "weapon".into());
    }

    #[test]
    #[ignore = "requires REMAINS_GAME pointing to the base installation"]
    fn installed_rooms() {
        let root = std::path::PathBuf::from(std::env::var_os("REMAINS_GAME").unwrap());
        let m = Materials::from_swf(&fs::read(root.join("pfe.swf")).unwrap()).unwrap();
        assert_eq!(m.count(), 67);
        let mut counts = [0, 0];
        for item in fs::read_dir(root.join("Rooms")).unwrap() {
            let path = item.unwrap().path();
            if !path
                .file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("rooms_")
            {
                continue;
            }
            let xml = fs::read_to_string(&path).unwrap();
            for mirror in [false, true] {
                visit_rooms(&xml, &m, mirror, |_, _| {
                    counts[mirror as usize] += 1;
                    true
                })
                .unwrap_or_else(|e| panic!("{} {e}", path.display()));
            }
        }
        assert_eq!(counts, [658, 658]);
        let g = load(&root).unwrap();
        assert_eq!(g.0.iter().filter(|t| t.phis > 0).count(), 788);
    }
}
