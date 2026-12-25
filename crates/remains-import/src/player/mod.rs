//! The base visualPlayer MovieClip, rasterized locally without executing ABC.
pub mod font;
pub(crate) mod scenery;
mod shapes;
pub mod sprites;
pub mod ui_skins;
use super::Result;
use remains_data::classes::{AppearStatics, Clip as DisplayClip, Value};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    path::Path,
};
use swf::{ColorTransform, Matrix, PlaceObjectAction, Tag};
use tiny_skia::{Pixmap, Transform};

pub const SIZE: u32 = 160;
pub const ANCHOR: [f32; 2] = [80., 120.];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Clip {
    #[default]
    Stay,
    Trot,
    Run,
    Up,
    Down,
    Crawl,
    Jump,
    Ladder,
    Swim,
}
const CLIPS: [(Clip, &str, usize); 9] = [
    (Clip::Stay, "stay", 76),
    (Clip::Trot, "trot", 18),
    (Clip::Run, "run", 8),
    (Clip::Up, "trot_up", 18),
    (Clip::Down, "trot_down", 18),
    (Clip::Crawl, "polz", 14),
    (Clip::Jump, "jump", 32),
    (Clip::Ladder, "laz", 13),
    (Clip::Swim, "plav", 32),
];

#[derive(Default, Clone, Copy)]
struct Part<'a> {
    name: &'a [u8],
    id: u16,
    clip_depth: Option<u16>,
    matrix: Matrix,
    tint: ColorTransform,
}
type Scene<'a> = BTreeMap<u16, Part<'a>>;

// A Modify record only replaces the fields it supplies. Depth is the draw order.
fn timeline<'a>(tags: &'a [Tag<'a>], limit: usize) -> Vec<(&'a [u8], Scene<'a>)> {
    let mut scene = Scene::new();
    let mut label: &[u8] = b"";
    let mut frames = Vec::new();
    for tag in tags {
        match tag {
            Tag::PlaceObject(p) => {
                let obj = scene.entry(p.depth).or_default();
                match p.action {
                    PlaceObjectAction::Place(id) => {
                        *obj = Part {
                            id,
                            ..Default::default()
                        }
                    }
                    PlaceObjectAction::Replace(id) => obj.id = id,
                    PlaceObjectAction::Modify => (),
                }
                if p.clip_depth.is_some() {
                    obj.clip_depth = p.clip_depth;
                }
                if let Some(m) = p.matrix {
                    obj.matrix = m;
                }
                if let Some(c) = p.color_transform {
                    obj.tint = c;
                }
                if let Some(n) = p.name {
                    obj.name = n.as_bytes();
                }
            }
            Tag::RemoveObject(r) => {
                scene.remove(&r.depth);
            }
            Tag::FrameLabel(l) => label = l.label.as_bytes(),
            Tag::ShowFrame => {
                frames.push((label, scene.clone()));
                if frames.len() == limit {
                    break;
                }
                label = b"";
            }
            _ => (),
        }
    }
    frames
}

// AS3: Appear.colorToTransform and Obj.setColor. Use the default appearance.
// @as3 partial fe.inter.Appear.colorToTransform fe.inter.Appear.setTransforms | Default RGB multipliers without the appearance editor.
fn palette(rgb: u32) -> ColorTransform {
    let component =
        |shift: u32| swf::Fixed8::from_f32(((rgb >> shift) & 255) as f32 / 290. + 35. / 255.);
    ColorTransform {
        r_multiply: component(16),
        g_multiply: component(8),
        b_multiply: component(0),
        ..Default::default()
    }
}

fn layer_tints(appearance: &AppearStatics) -> [Option<ColorTransform>; 5] {
    std::array::from_fn(|layer| {
        let mut clip = DisplayClip {
            visible: true,
            ..Default::default()
        };
        clip.set_color(appearance, layer as i32);
        if !clip.visible {
            return None;
        }
        let Some(Value::Native("ColorTransform", values)) = clip.tint else {
            return Some(ColorTransform::default());
        };
        let component = |i: usize, default: f64| match values.get(i) {
            Some(Value::Number(n)) => *n,
            _ => default,
        };
        let mult = |i| swf::Fixed8::from_f32(component(i, 1.) as f32);
        let add = |i| component(i, 0.) as i16;
        Some(ColorTransform {
            r_multiply: mult(0),
            g_multiply: mult(1),
            b_multiply: mult(2),
            a_multiply: mult(3),
            r_add: add(4),
            g_add: add(5),
            b_add: add(6),
            a_add: add(7),
        })
    })
}

struct Library<'a> {
    blink: bool,
    eyes: HashSet<u16>,
    layers: HashMap<u16, usize>,
    tints: [Option<ColorTransform>; 5],
    magic: bool,
    tags: HashMap<u16, &'a [Tag<'a>]>,
    shapes: HashMap<u16, &'a swf::Shape>,
    compiled: HashMap<u16, Vec<shapes::Layer>>,
}

impl<'a> Library<'a> {
    fn frames(&self, id: u16, count: usize) -> Result<Vec<(&'a [u8], Scene<'a>)>> {
        let tags = self
            .tags
            .get(&id)
            .ok_or_else(|| format!("Missing MovieClip {id}"))?;
        Ok(timeline(tags, count))
    }

    // AS3: UnitPlayer.otherVisual — base appearance without equipment or spells.
    fn draw(&mut self, dst: &mut Pixmap, part: Part<'a>, left: bool, depth: u8) -> Result<()> {
        if depth > 24 {
            return Err("Cyclic player clip".into());
        }
        if let Some(shape) = self.shapes.get(&part.id) {
            let m = part.matrix;
            let tr = Transform::from_row(
                m.a.to_f32(),
                m.b.to_f32(),
                m.c.to_f32(),
                m.d.to_f32(),
                ANCHOR[0] + m.tx.to_pixels() as f32,
                ANCHOR[1] + m.ty.to_pixels() as f32,
            );
            for layer in self
                .compiled
                .entry(part.id)
                .or_insert_with(|| shapes::compile(shape))
            {
                layer.draw(dst, tr, part.tint);
            }
        } else if self.tags.contains_key(&part.id) {
            let n = if self.blink && self.eyes.contains(&part.id) {
                3
            } else {
                1
            };
            if let Some((_, scene)) = self.frames(part.id, n)?.last() {
                self.scene(dst, part, scene, left, depth + 1)?;
            }
        } else {
            return Err(format!("Unknown player part {}", part.id).into());
        }
        Ok(())
    }

    // @as3 partial fe.unit.UnitPlayer.otherVisual | Colored layers and PipBuck attachment. Equipment pending.
    fn scene(
        &mut self,
        dst: &mut Pixmap,
        parent: Part<'a>,
        scene: &Scene<'a>,
        left: bool,
        depth: u8,
    ) -> Result<()> {
        let mut mask: Option<(u16, tiny_skia::Mask)> = None;
        for (&z, mut child) in scene.iter().map(|(z, p)| (z, *p)) {
            match child.name {
                b"lwing" | b"rwing" => continue,
                b"magic" if !self.magic => continue,
                b"pip1" if left => continue,
                b"pip2" if !left => continue,
                b"pip1" | b"pip2" => {
                    let leg = if left { b"flleg3" } else { b"frleg3" };
                    if let Some(p) = scene.values().find(|p| p.name == leg) {
                        child.matrix = p.matrix;
                    }
                }
                _ => (),
            }
            let layer = match child.name {
                b"h0" => Some(1),
                b"h1" => Some(2),
                b"magic" => Some(4),
                _ => self.layers.get(&child.id).copied(),
            };
            if let Some(index) = layer {
                let Some(tint) = self.tints[index] else {
                    continue;
                };
                child.tint = tint;
            }
            child.matrix = parent.matrix * child.matrix;
            child.tint = parent.tint * child.tint;
            if let Some(end) = child.clip_depth {
                let mut layer = Pixmap::new(SIZE, SIZE).ok_or("Invalid mask size")?;
                self.draw(&mut layer, child, left, depth)?;
                mask = Some((
                    end,
                    tiny_skia::Mask::from_pixmap(layer.as_ref(), tiny_skia::MaskType::Alpha),
                ));
            } else if let Some((end, mask)) = &mask
                && z <= *end
            {
                let mut layer = Pixmap::new(SIZE, SIZE).ok_or("Invalid layer size")?;
                self.draw(&mut layer, child, left, depth)?;
                dst.draw_pixmap(
                    0,
                    0,
                    layer.as_ref(),
                    &Default::default(),
                    Transform::identity(),
                    Some(mask),
                );
            } else {
                self.draw(dst, child, left, depth)?;
            }
        }
        Ok(())
    }
}

pub struct Player {
    pub visual: remains_data::classes::visualPlayer,
    clips: HashMap<Clip, Vec<[Vec<u8>; 2]>>,
    closed: Vec<[Vec<u8>; 2]>,
}
impl Player {
    // @as3 partial fe.unit.UnitPlayer.UnitPlayer | Base visual only, loaded from the local SWF.
    pub fn load(root: &Path) -> Result<Self> {
        Self::load_with_magic(root, false)
    }

    pub fn load_with_magic(root: &Path, magic: bool) -> Result<Self> {
        let rgb = |color| {
            let t = palette(color);
            Value::Native(
                "ColorTransform",
                [t.r_multiply, t.g_multiply, t.b_multiply]
                    .map(|v| Value::Number(v.to_f32().into()))
                    .to_vec(),
            )
        };
        let appearance = AppearStatics {
            trFur: rgb(10724259),
            trHair: rgb(8734217),
            trEye: rgb(1504067),
            ..Default::default()
        };
        Self::load_with_appearance(root, &appearance, magic)
    }

    pub fn load_with_appearance(
        root: &Path,
        appearance: &AppearStatics,
        magic: bool,
    ) -> Result<Self> {
        let file = std::fs::File::open(root.join("pfe.swf"))?;
        let buffer = swf::decompress_swf(file)?;
        let movie = swf::parse_swf(&buffer)?;
        let mut lib = Library {
            blink: false,
            eyes: HashSet::new(),
            layers: HashMap::new(),
            tints: layer_tints(appearance),
            magic,
            tags: HashMap::new(),
            shapes: HashMap::new(),
            compiled: HashMap::new(),
        };
        let mut symbol = None;
        for t in &movie.tags {
            match t {
                Tag::DefineSprite(s) => {
                    lib.tags.insert(s.id, &s.tags);
                }
                Tag::DefineShape(s) => {
                    lib.shapes.insert(s.id, s);
                }
                Tag::SymbolClass(names) => {
                    for n in names {
                        let name = std::str::from_utf8(n.class_name.as_bytes())?;
                        if name == "visualPlayer" {
                            symbol = Some(n.id);
                        }
                        if let Some(name) = name.strip_prefix("pfe_fla.") {
                            let base = name.split('_').next().unwrap_or("");
                            match base {
                                "ear0" | "fleg10" | "fleg20" | "fleg30" | "fleg3a0" | "horn"
                                | "korpus0" | "morda0" | "neck0" | "sleg10" | "sleg20"
                                | "sleg2a0" => {
                                    lib.layers.insert(n.id, 0);
                                }
                                "eye" => {
                                    lib.eyes.insert(n.id);
                                }
                                "zrak" => {
                                    lib.layers.insert(n.id, 3);
                                }
                                _ => (),
                            }
                        }
                    }
                }
                _ => (),
            }
        }
        let root = lib.frames(symbol.ok_or("Missing visualPlayer")?, 1)?;
        let visual = remains_data::classes::visualPlayer::new(|name| {
            root.first()?.1.values().find(|p| p.name == name)?.id.into()
        });
        let osn = root
            .first()
            .and_then(|(_, s)| s.values().find(|p| p.name == b"osn"))
            .ok_or("Missing osn")?;
        let poses = lib.frames(osn.id, 64)?;
        let mut clips = HashMap::new();
        let mut closed = Vec::new();
        for (clip, label, len) in CLIPS {
            let mut body = *poses
                .iter()
                .find(|(name, _)| *name == label.as_bytes())
                .and_then(|(_, s)| s.values().find(|p| p.name == b"body"))
                .ok_or_else(|| format!("Missing pose {label}"))?;
            body.matrix = osn.matrix * body.matrix;
            body.tint = osn.tint * body.tint;
            let frames = lib.frames(body.id, len)?;
            if frames.len() != len {
                return Err(format!("Incomplete pose {label}").into());
            }
            let mut images = Vec::new();
            for (_, scene) in frames {
                let mut render = |left, blink| {
                    lib.blink = blink;
                    let mut dst = Pixmap::new(SIZE, SIZE).ok_or("Invalid sprite size")?;
                    lib.scene(&mut dst, body, &scene, left, 0)?;
                    Ok::<_, Box<dyn std::error::Error>>(dst.take())
                };
                if clip == Clip::Stay && images.len() < 2 {
                    closed.push([render(false, true)?, render(true, true)?]);
                }
                images.push([render(false, false)?, render(true, false)?]);
            }
            clips.insert(clip, images);
        }
        Ok(Self {
            visual,
            clips,
            closed,
        })
    }

    pub fn pixels(&self, clip: Clip, index: usize, left: bool, blink: bool) -> &[u8] {
        if blink && clip == Clip::Stay && index < 2 {
            return &self.closed[index][usize::from(left)];
        }
        let frames = &self.clips[&clip];
        &frames[index % frames.len()][usize::from(left)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires REMAINS_GAME"]
    fn installed_player_clips() {
        let game = std::env::var_os("REMAINS_GAME").unwrap();
        let player = Player::load(Path::new(&game)).unwrap();
        for (clip, label, len) in CLIPS {
            for left in [false, true] {
                let first = player.pixels(clip, 0, left, false);
                assert!(
                    (1..len).any(|i| player.pixels(clip, i, left, false) != first),
                    "{label} is static"
                );
                for i in 0..len {
                    let frame = player.pixels(clip, i, left, false);
                    let visible = frame
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .filter(|p| p[3] > 128)
                        .count();
                    assert!(visible > 500, "empty {label} {i}");
                    assert!(
                        frame
                            .as_chunks::<4>()
                            .0
                            .iter()
                            .all(|p| p[..3].iter().all(|v| *v <= p[3]))
                    );
                }
            }
        }
        assert_ne!(
            player.pixels(Clip::Stay, 0, false, true),
            player.pixels(Clip::Stay, 0, false, false)
        );
        assert_ne!(
            player.pixels(Clip::Stay, 0, true, false),
            player.pixels(Clip::Stay, 0, false, false)
        );
    }
}
