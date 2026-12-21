//! Read-only base installation probe and first room preview.
use quick_xml::{Reader, events::Event};
use std::{error::Error, fs, io::Read, path::Path};

mod abc;
mod materials;
pub use materials::Materials;
pub use remains_data::{Grid, HEIGHT, WIDTH};
pub const ROOM: &str = "room_1_0";
type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub fn load(root: &Path) -> Result<Grid> {
    Ok(load_begin(root, &[ROOM])?.remove(0))
}

pub fn load_begin(root: &Path, names: &[&str]) -> Result<Vec<Grid>> {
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
    let mut found = std::collections::HashMap::new();
    visit_rooms(&data, &materials, false, |name, grid| {
        if names.contains(&name) {
            found.insert(name.to_owned(), grid);
        }
        true
    })
    .map_err(|e| format!("{} — {e}", path.display()))?;
    names
        .iter()
        .map(|name| {
            found
                .get(*name)
                .cloned()
                .ok_or_else(|| format!("Комната {name} не найдена").into())
        })
        .collect()
}

/// Visit room templates in XML order. Returning false stops after the current room.
pub fn visit_rooms(
    xml: &str,
    materials: &Materials,
    mirror: bool,
    mut visit: impl FnMut(&str, Grid) -> bool,
) -> Result<()> {
    let mut reader = Reader::from_str(xml);
    let mut name = None;
    let mut grid = Grid::default();
    let mut water = HEIGHT;
    let mut row = 0;
    loop {
        match reader.read_event()? {
            Event::Start(e) if e.name().as_ref() == b"room" => {
                name = Some(
                    e.try_get_attribute("name")?
                        .ok_or("Нет room.name")?
                        .unescape_value()?
                        .into_owned(),
                );
                row = 0;
                water = HEIGHT;
            }
            Event::Start(e) | Event::Empty(e)
                if name.is_some() && e.name().as_ref() == b"options" =>
            {
                if let Some(a) = e.try_get_attribute("wlevel")? {
                    water = a.unescape_value()?.parse::<i32>()?.max(0) as usize;
                }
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
                if !visit(&room, std::mem::take(&mut grid)) {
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
