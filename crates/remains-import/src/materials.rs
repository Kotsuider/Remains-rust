use super::Result;
use quick_xml::{
    Reader,
    events::{BytesStart, Event},
};
use remains_data::Tile;
use std::collections::HashMap;

struct Form {
    id: String,
    mirror: Option<String>,
    layer: u8,
    vid: u8,
    back: Option<char>,
    rear: bool,
    properties: Tile,
}

impl Form {
    fn read(node: &BytesStart<'_>) -> Result<Self> {
        let mut a = HashMap::new();
        for attr in node.attributes() {
            let attr = attr?;
            a.insert(
                std::str::from_utf8(attr.key.into_inner())?.to_owned(),
                attr.unescape_value()?.into_owned(),
            );
        }
        let get = |key: &str| a.get(key).map(String::as_str).unwrap_or("0");
        Ok(Self {
            id: a.get("id").ok_or("mat без id")?.clone(),
            mirror: a.get("m").cloned(),
            layer: get("ed").parse()?,
            vid: get("vid").parse()?,
            back: a.get("back").and_then(|s| s.chars().next()),
            rear: a.contains_key("rear"),
            properties: Tile {
                material: get("mat").parse()?,
                hp: get("hp").parse()?,
                threshold: get("thre").parse()?,
                indestructible: get("indestruct").parse::<i32>()? > 0,
                lurk: get("lurk").parse()?,
                phis: get("phis").parse()?,
                stair: get("stair").parse()?,
                shelf: a.contains_key("shelf"),
                slope: get("diagon").parse()?,
                ..Default::default()
            },
        })
    }

    // Tile.inForm only overrides numeric properties with nonzero values.
    fn apply(&self, t: &mut Tile, fallback: &mut Option<char>) {
        if self.vid > 0 {
            let slot = usize::from(t.sprites[0] != 0);
            t.sprites[slot] = self.vid;
            t.rear[1 + slot] |= self.rear;
        } else if self.layer == 2 {
            t.back = self.id.chars().next();
        } else {
            t.front = self.id.chars().next();
            t.rear[0] |= self.rear;
        }
        if self.layer != 2 && self.back.is_some() {
            *fallback = self.back;
        }
        let p = self.properties;
        if p.material != 0 {
            t.material = p.material;
        }
        if p.hp != 0 {
            t.hp = p.hp;
        }
        if p.threshold != 0 {
            t.threshold = p.threshold;
        }
        if p.lurk != 0 {
            t.lurk = p.lurk;
        }
        if p.phis != 0 {
            t.phis = p.phis;
        }
        if p.stair != 0 {
            t.stair = p.stair;
        }
        if p.slope != 0 {
            t.slope = p.slope;
        }
        t.indestructible |= p.indestructible;
        t.shelf |= p.shelf;
    }
}

#[derive(Default)]
pub struct Materials {
    bases: HashMap<String, Form>,
    overlays: HashMap<String, Form>,
}

impl Materials {
    pub fn from_swf(bytes: &[u8]) -> Result<Self> {
        Self::from_xml(super::abc::all_data(bytes)?)
    }
    fn from_xml(xml: &str) -> Result<Self> {
        let mut result = Self::default();
        let mut reader = Reader::from_str(xml);
        let mut depth = 0;
        loop {
            let event = reader.read_event()?;
            match &event {
                Event::Start(node) | Event::Empty(node)
                    if depth == 1 && node.name().as_ref() == b"mat" =>
                {
                    let f = Form::read(node)?;
                    let map = if f.layer == 1 {
                        &mut result.bases
                    } else {
                        &mut result.overlays
                    };
                    if map.insert(f.id.clone(), f).is_some() {
                        return Err("Повторный id mat в одном слое".into());
                    }
                }
                Event::Eof => break,
                _ => (),
            }
            match event {
                Event::Start(_) => depth += 1,
                Event::End(_) => depth -= 1,
                _ => (),
            }
        }
        if result.bases.is_empty() || result.overlays.is_empty() {
            return Err("Неполная таблица mat".into());
        }
        Ok(result)
    }

    pub fn count(&self) -> usize {
        self.bases.len() + self.overlays.len()
    }

    pub fn decode(&self, code: &str, mirror: bool) -> Result<Tile> {
        let mut t = Tile::default();
        let mut fallback = None;
        let mut symbols = code.chars();
        let mut buf = [0; 4];
        if let Some(c) = symbols.next()
            && c > '@'
            && c != '_'
        {
            let base = self
                .bases
                .get(&*c.encode_utf8(&mut buf))
                .ok_or_else(|| format!("Неизвестная основа {c}"))?;
            base.apply(&mut t, &mut fallback);
        }
        for c in symbols {
            match c {
                '*' => t.water = true,
                ',' => t.quarter = 1,
                ';' => t.quarter = 2,
                ':' => t.quarter = 3,
                _ => {
                    let mut f = self
                        .overlays
                        .get(&*c.encode_utf8(&mut buf))
                        .ok_or_else(|| format!("Неизвестный слой {c}"))?;
                    if mirror && let Some(id) = &f.mirror {
                        f = self
                            .overlays
                            .get(id)
                            .ok_or_else(|| format!("Нет отражения {id}"))?;
                    }
                    f.apply(&mut t, &mut fallback);
                }
            }
        }
        if t.quarter == 0 {
            t.back = fallback.or(t.back);
        }
        Ok(t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layers_and_mirrors() {
        let m=Materials::from_xml("<all><mat ed='1' id='C' back='A' phis='1' hp='200'/><mat ed='2' id='C'/><mat ed='3' id='А' vid='3' m='Б' stair='1'/><mat ed='3' id='Б' vid='1' stair='-1'/><mat ed='4' id='-' shelf='1'/></all>").unwrap();
        assert_eq!(m.decode("CC", false).unwrap().back, Some('A'));
        let t = m.decode("CCА-*;", true).unwrap();
        assert_eq!(
            (t.back, t.front, t.hp, t.stair, t.sprites),
            (Some('C'), Some('-'), 200, -1, [1, 0])
        );
        assert!(t.shelf && t.water && t.phis == 1);
        assert_eq!(t.top(2), 100.);
        assert!(m.decode("_?", false).is_err());
    }
}
