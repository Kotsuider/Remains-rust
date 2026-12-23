use super::Result;
use quick_xml::{
    Reader,
    events::{BytesStart, Event},
};
use remains_data::{PlayerStats, Tile};
use std::collections::HashMap;

use remains_data::classes::{Form, Tile as RoomTile};

#[derive(Default, Debug)]
pub struct Magazine {
    pub ammo: String,
    pub capacity: u32,
    pub skill: i32,
    pub level: i32,
    pub kind: i32,
    pub hp: f64,
}

#[derive(Default)]
pub struct Materials {
    pub magazines: HashMap<String, Magazine>,
    pub ammo_mass: HashMap<String, f64>,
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
    // @as3 ported fe.loc.Form.setForms | Index full material definitions by layer and id.
    fn from_xml(xml: &str) -> Result<Self> {
        let mut result = Self::default();
        let mut reader = Reader::from_str(xml);
        let mut depth = 0;
        let mut material = None;
        let mut weapon = None;
        loop {
            let event = reader.read_event()?;
            match &event {
                Event::Start(node) if depth == 1 && node.name().as_ref() == b"weapon" => {
                    let mut attrs = super::attributes(node)?;
                    let value = |k: &str| {
                        attrs
                            .get(k)
                            .map(|s| s.parse::<i32>())
                            .transpose()
                            .map(|v| v.unwrap_or_default())
                    };
                    let spec = Magazine {
                        skill: value("skill")?,
                        level: value("lvl")?,
                        kind: value("tip")?,
                        ..Default::default()
                    };
                    weapon = attrs.remove("id").map(|id| (id, spec));
                }
                Event::End(node) if depth == 2 && node.name().as_ref() == b"weapon" => {
                    if let Some((id, spec)) = weapon.take()
                        && spec.capacity > 0
                        && spec.hp > 0.
                        && !spec.ammo.is_empty()
                    {
                        result.magazines.insert(id, spec);
                    }
                }
                Event::Start(node) | Event::Empty(node)
                    if depth == 1 && node.name().as_ref() == b"item" =>
                {
                    let mut a = super::attributes(node)?;
                    if a.get("tip").is_some_and(|s| s == "a")
                        && let Some(id) = a.remove("id")
                    {
                        result
                            .ammo_mass
                            .insert(id, a.get("m").map(|m| m.parse()).transpose()?.unwrap_or(0.));
                    }
                }
                Event::Start(node) | Event::Empty(node) if depth == 2 && weapon.is_some() => {
                    let (_, spec) = weapon.as_mut().unwrap();
                    match node.name().as_ref() {
                        b"ammo" => {
                            if let Some(v) = node.try_get_attribute("holder")? {
                                spec.capacity = v.unescape_value()?.parse()?;
                            }
                        }
                        b"char" if spec.hp == 0. => {
                            if let Some(v) = node.try_get_attribute("maxhp")? {
                                spec.hp = v.unescape_value()?.parse()?;
                            }
                        }
                        b"a" if spec.ammo.is_empty() && matches!(event, Event::Start(_)) => {
                            spec.ammo = reader.read_text(node.name())?.trim().to_owned();
                            continue;
                        }
                        _ => (),
                    }
                }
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
                    let f = Form::new(Some(&super::attributes(node)?));
                    let key =
                        f.id.clone()
                            .filter(|s| !s.is_empty())
                            .ok_or("Missing mat.id")?;
                    material = if f.tip == 1 || f.tip == 2 || f.tip == 4 {
                        key.chars().next().map(|id| (f.tip == 2, id))
                    } else {
                        None
                    };
                    let map = if f.tip == 1 {
                        &mut result.bases
                    } else {
                        &mut result.overlays
                    };
                    map.insert(key, f);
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
        let t = self.decode_cell(code, mirror, 0, 0)?;
        Ok(Tile {
            front: t.front.and_then(|s| s.chars().next()),
            back: t.back.and_then(|s| s.chars().next()),
            sprites: [t.vid.try_into()?, t.vid2.try_into()?],
            rear: [t.fRear, t.vRear, t.v2Rear],
            material: t.mat.try_into()?,
            hp: t.hp.try_into()?,
            threshold: t.thre.try_into()?,
            indestructible: t.indestruct,
            lurk: t.lurk.try_into()?,
            phis: t.phis.try_into()?,
            shelf: t.shelf,
            slope: t.diagon.try_into()?,
            stair: t.stair.try_into()?,
            water: t.water != 0,
            quarter: t.zForm.try_into()?,
        })
    }

    pub fn decode_cell(&self, code: &str, mirror: bool, x: i32, y: i32) -> Result<RoomTile> {
        let mut t = RoomTile::new(x, y);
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
            t.apply_form(Some(base));
        }
        for c in symbols {
            match c {
                '*' => t.water = 1,
                ',' => t.set_quarter(1),
                ';' => t.set_quarter(2),
                ':' => t.set_quarter(3),
                _ => {
                    let mut f = self
                        .overlays
                        .get(&*c.encode_utf8(&mut buf))
                        .ok_or_else(|| format!("Неизвестный слой {c}"))?;
                    if mirror && let Some(id) = &f.idMirror {
                        f = self
                            .overlays
                            .get(id)
                            .ok_or_else(|| format!("Нет отражения {id}"))?;
                    }
                    t.apply_form(Some(f));
                }
            }
        }
        if t.zForm == 0 && t.zad.as_ref().is_some_and(|s| !s.is_empty()) {
            t.back = t.zad.clone();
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
