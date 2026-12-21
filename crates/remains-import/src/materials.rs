use super::Result;
use quick_xml::{
    Reader,
    events::{BytesStart, Event},
};
use remains_data::{PlayerStats, Tile};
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
    // @as3 partial fe.loc.Tile.inForm | Geometry, water and texture layers.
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
    pub boxes: HashMap<String, remains_data::BoxSpec>,
    pub player_stats: PlayerStats,
    pub(crate) textures: HashMap<(bool, char), String>,
    scenery: HashMap<String, HashMap<String, String>>,
    bases: HashMap<String, Form>,
    overlays: HashMap<String, Form>,
}

fn player_stats(xml: &str) -> Result<PlayerStats> {
    fn value(node: &BytesStart<'_>, key: &str) -> Result<f64> {
        let v: f64 = node
            .try_get_attribute(key)?
            .ok_or_else(|| format!("littlepip missing {key}"))?
            .unescape_value()?
            .parse()?;
        if !v.is_finite() || v <= 0. {
            return Err(format!("invalid littlepip {key}").into());
        }
        Ok(v)
    }
    let mut reader = Reader::from_str(xml);
    let mut player = false;
    let (mut size, mut movement, mut hp) = (None, None, None);
    loop {
        match reader.read_event()? {
            Event::Start(n) if n.name().as_ref() == b"unit" => {
                player = n
                    .try_get_attribute("id")?
                    .is_some_and(|a| a.value.as_ref() == b"littlepip");
            }
            Event::Empty(n) | Event::Start(n) if player => match n.name().as_ref() {
                b"phis" => size = Some((value(&n, "sX")?, value(&n, "sY")?, value(&n, "massa")?)),
                b"move" => movement = Some((value(&n, "speed")?, value(&n, "accel")?)),
                b"comb" => hp = Some(value(&n, "hp")?),
                _ => {}
            },
            Event::End(n) if player && n.name().as_ref() == b"unit" => break,
            Event::Eof => return Err("missing unit littlepip".into()),
            _ => {}
        }
    }
    let (width, height, mass) = size.ok_or("missing littlepip phis")?;
    let (speed, accel) = movement.ok_or("missing littlepip move")?;
    Ok(PlayerStats {
        width,
        height,
        mass,
        speed,
        accel,
        hp: hp.ok_or("missing littlepip comb")?,
    })
}

impl Materials {
    pub fn from_swf(bytes: &[u8]) -> Result<Self> {
        let xml = super::abc::all_data(bytes)?;
        let mut result = Self::from_xml(xml)?;
        result.player_stats = player_stats(xml)?;
        Ok(result)
    }
    // @as3 partial fe.loc.Form.setForms fe.loc.Form.Form | Base and modifier definitions. No destruction parameters.
    fn from_xml(xml: &str) -> Result<Self> {
        let mut result = Self::default();
        let mut reader = Reader::from_str(xml);
        let mut depth = 0;
        let mut material = None;
        loop {
            let event = reader.read_event()?;
            match &event {
                Event::Start(node) | Event::Empty(node)
                    if depth == 1 && matches!(node.name().as_ref(), b"back" | b"obj") =>
                {
                    let mut attrs = HashMap::new();
                    for a in node.attributes() {
                        let a = a?;
                        attrs.insert(
                            std::str::from_utf8(a.key.as_ref())?.to_owned(),
                            a.unescape_value()?.into_owned(),
                        );
                    }
                    if let Some(id) = attrs.remove("id") {
                        if node.name().as_ref() == b"back" {
                            result.scenery.insert(id, attrs);
                        } else if let Some(spec) = crate::objects::definition(&id, &attrs)? {
                            result.boxes.insert(id, spec);
                        }
                    }
                }
                Event::Start(node) | Event::Empty(node)
                    if depth == 1 && node.name().as_ref() == b"mat" =>
                {
                    let f = Form::read(node)?;
                    material = if f.layer == 1 || f.layer == 2 || f.layer == 4 {
                        f.id.chars().next().map(|id| (f.layer == 2, id))
                    } else {
                        None
                    };
                    let map = if f.layer == 1 {
                        &mut result.bases
                    } else {
                        &mut result.overlays
                    };
                    if map.insert(f.id.clone(), f).is_some() {
                        return Err("Повторный id mat в одном слое".into());
                    }
                }
                Event::Start(node) | Event::Empty(node)
                    if depth == 2 && node.name().as_ref() == b"main" =>
                {
                    if let (Some(key), Some(tex)) = (material, node.try_get_attribute("tex")?) {
                        result
                            .textures
                            .insert(key, tex.unescape_value()?.into_owned());
                    }
                }
                Event::End(node) if depth == 2 && node.name().as_ref() == b"mat" => material = None,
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

    // @as3 partial fe.graph.BackObj.BackObj | XML positions, layer, scale, opacity and fixed frame. No randomized mirroring or light switches.
    pub(super) fn decoration(
        &self,
        node: &BytesStart<'_>,
        mirror: bool,
    ) -> Result<remains_data::Decoration> {
        let id = node
            .try_get_attribute("id")?
            .ok_or("Missing back.id")?
            .unescape_value()?
            .into_owned();
        let def = self.scenery.get(&id);
        let attr = |key: &str| def.and_then(|a| a.get(key)).map(String::as_str);
        let number = |key: &str, fallback: f32| -> Result<f32> {
            Ok(match node.try_get_attribute(key)? {
                Some(a) => a.unescape_value()?.parse()?,
                None => fallback,
            })
        };
        let x = number("x", 0.)?;
        let flip = mirror && attr("mirr") == Some("1");
        let width = number("w", attr("x2").and_then(|v| v.parse().ok()).unwrap_or(1.))?;
        let x = if mirror {
            remains_data::WIDTH as f32 - x - if flip { 0. } else { width }
        } else {
            x
        };
        Ok(remains_data::Decoration {
            symbol: format!("back_{}_t", attr("tid").unwrap_or(&id)),
            frame: (number("fr", attr("fr").and_then(|v| v.parse().ok()).unwrap_or(1.))? as usize)
                .saturating_sub(1),
            layer: attr("s").and_then(|v| v.parse().ok()).unwrap_or(0),
            x: x * 40.,
            y: number("y", 0.)? * 40.,
            sx: number("w", 1.)? * if flip { -1. } else { 1. },
            sy: number("h", 1.)?,
            alpha: number(
                "a",
                attr("alpha").and_then(|v| v.parse().ok()).unwrap_or(1.),
            )?
            .clamp(0., 1.),
        })
    }

    pub fn count(&self) -> usize {
        self.bases.len() + self.overlays.len()
    }

    // @as3 partial fe.loc.Tile.dec | Tile codes and mirror variants.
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
    fn player_data() {
        let xml = "<all><unit id='npc'><move speed='99'/></unit><unit id='littlepip'><phis sX='50' sY='70' massa='50'/><move speed='7' accel='3.5'/><comb hp='40'/></unit></all>";
        assert_eq!(player_stats(xml).unwrap(), PlayerStats::default());
        assert!(player_stats(&xml.replace("3.5", "NaN")).is_err());
        assert!(player_stats(&xml.replace("littlepip", "npc")).is_err());
    }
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
