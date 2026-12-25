//! Rasterize original UI vector skins (`visualGUI`, `visPipBuck`, `visMainMenu`) from `pfe.swf`.
use super::{shapes, sprites::SpriteImage, timeline};
use crate::{
    Result,
    abc::{Cursor, visit_tags},
    textures::{Bitmap, inflate},
};
use std::{
    collections::{HashMap, HashSet},
    path::Path,
};
use swf::{ColorTransform, Matrix, Tag};
use tiny_skia::{Mask, MaskType, Pixmap, Transform};

/// A rasterized SWF UI clip with its origin offset in pixels relative to the clip's (0, 0).
#[derive(Clone, Debug)]
pub struct UiSprite {
    pub image: SpriteImage,
    pub origin_x: i32,
    pub origin_y: i32,
}

/// Exact SWF-derived widget rectangles `[x, y, w, h]` inside `visPipBuck` (`1080x608`).
#[derive(Clone, Debug, Default)]
pub struct PipLayout {
    pub but0: [i32; 4], // Close [TAB]
    pub but1: [i32; 4], // Status
    pub but2: [i32; 4], // Inventory
    pub but3: [i32; 4], // Info / Map
    pub but4: [i32; 4], // Context
    pub but5: [i32; 4], // Menu / Options
    pub right_panel: [i32; 4],
}

/// Real original UI skins extracted from `pfe.swf`.
#[derive(Clone, Debug, Default)]
pub struct UiSkins {
    pub pipbuck: Option<UiSprite>,
    /// Screen glass rectangle `[x, y, w, h]` inside `pipbuck` image coordinates.
    pub pip_screen: Option<[i32; 4]>,
    pub pip_layout: Option<PipLayout>,
    pub selector: Option<UiSprite>,
    pub hp_bar: Option<UiSprite>,
    pub mana_bar: Option<UiSprite>,
    pub od_bar: Option<UiSprite>,
    pub xp_bar: Option<UiSprite>,
    pub v_item: Option<UiSprite>,
    pub menu_bg: Option<UiSprite>,
}

struct Part {
    id: u16,
    name: String,
    matrix: Matrix,
    tint: ColorTransform,
    clip_depth: Option<u16>,
    depth: u16,
}

fn read_swf_bytes(path: &Path) -> Result<Vec<u8>> {
    let mut bytes = std::fs::read(path)?;
    if bytes.starts_with(b"CWS") {
        let mut header = Cursor(bytes.get(4..).ok_or("Missing CWS header")?);
        let len = (header.u32()? as usize)
            .checked_sub(8)
            .ok_or("Invalid SWF length")?;
        let body = inflate(header.0, len)?;
        bytes.truncate(8);
        bytes[0] = b'F';
        bytes.extend(body);
    }
    Ok(bytes)
}

struct SwfLib<'a> {
    clips: HashMap<u16, &'a [Tag<'a>]>,
    shapes_map: HashMap<u16, &'a swf::Shape>,
    compiled: HashMap<u16, Vec<shapes::Layer>>,
    images: HashMap<u16, Pixmap>,
}

impl<'a> SwfLib<'a> {
    fn collect_bitmap_ids(&mut self, id: u16, depth: u8, out: &mut HashSet<u16>) {
        if depth > 18 {
            return;
        }
        if let Some(shape) = self.shapes_map.get(&id) {
            let layers = self
                .compiled
                .entry(id)
                .or_insert_with(|| shapes::compile(shape));
            out.extend(layers.iter().filter_map(shapes::Layer::bitmap_id));
        } else if let Some(tags) = self.clips.get(&id)
            && let Some((_, scene)) = timeline(tags, 1).last()
        {
            for child in scene.values() {
                self.collect_bitmap_ids(child.id, depth + 1, out);
            }
        }
    }

    fn bounds_of(&self, id: u16, matrix: Matrix, depth: u8, out: &mut Option<[f32; 4]>) {
        if depth > 18 {
            return;
        }
        if let Some(shape) = self.shapes_map.get(&id) {
            let b = &shape.shape_bounds;
            let corners = [
                (b.x_min.to_pixels() as f32, b.y_min.to_pixels() as f32),
                (b.x_max.to_pixels() as f32, b.y_min.to_pixels() as f32),
                (b.x_min.to_pixels() as f32, b.y_max.to_pixels() as f32),
                (b.x_max.to_pixels() as f32, b.y_max.to_pixels() as f32),
            ];
            let (ma, mb, mc, md) = (
                matrix.a.to_f32(),
                matrix.b.to_f32(),
                matrix.c.to_f32(),
                matrix.d.to_f32(),
            );
            let (tx, ty) = (matrix.tx.to_pixels() as f32, matrix.ty.to_pixels() as f32);
            for (cx, cy) in corners {
                let x = ma * cx + mc * cy + tx;
                let y = mb * cx + md * cy + ty;
                *out = Some(match *out {
                    None => [x, y, x, y],
                    Some([x0, y0, x1, y1]) => [x0.min(x), y0.min(y), x1.max(x), y1.max(y)],
                });
            }
        } else if let Some(tags) = self.clips.get(&id)
            && let Some((_, scene)) = timeline(tags, 1).last()
        {
            for child in scene.values() {
                if child.name == b"maska" || child.name == b"maska2" {
                    continue;
                }
                self.bounds_of(child.id, matrix * child.matrix, depth + 1, out);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw(
        &mut self,
        dst: &mut Pixmap,
        id: u16,
        parent_m: Matrix,
        parent_c: ColorTransform,
        base: Transform,
        skip_names: &[&[u8]],
        depth: u8,
    ) {
        if depth > 18 {
            return;
        }
        if let Some(shape) = self.shapes_map.get(&id) {
            let tr = base.pre_concat(Transform::from_row(
                parent_m.a.to_f32(),
                parent_m.b.to_f32(),
                parent_m.c.to_f32(),
                parent_m.d.to_f32(),
                parent_m.tx.to_pixels() as f32,
                parent_m.ty.to_pixels() as f32,
            ));
            let layers = self
                .compiled
                .entry(id)
                .or_insert_with(|| shapes::compile(shape));
            for layer in layers {
                let img = layer.bitmap_id().and_then(|bid| self.images.get(&bid));
                layer.render(dst, tr, parent_c, img);
            }
        } else if let Some(tags) = self.clips.get(&id)
            && let Some((_, scene)) = timeline(tags, 1).last()
        {
            let parts: Vec<Part> = scene
                .iter()
                .map(|(&z, p)| Part {
                    id: p.id,
                    name: String::from_utf8_lossy(p.name).into_owned(),
                    matrix: p.matrix,
                    tint: p.tint,
                    clip_depth: p.clip_depth,
                    depth: z,
                })
                .collect();
            let mut mask: Option<(u16, Mask)> = None;
            for p in parts {
                if skip_names.contains(&p.name.as_bytes()) {
                    continue;
                }
                let m = parent_m * p.matrix;
                let c = parent_c * p.tint;
                if let Some(end) = p.clip_depth {
                    if let Some(mut layer) = Pixmap::new(dst.width(), dst.height()) {
                        self.draw(&mut layer, p.id, m, c, base, skip_names, depth + 1);
                        mask = Some((end, Mask::from_pixmap(layer.as_ref(), MaskType::Alpha)));
                    }
                } else if let Some((end, active_mask)) = &mask
                    && p.depth <= *end
                {
                    if let Some(mut layer) = Pixmap::new(dst.width(), dst.height()) {
                        self.draw(&mut layer, p.id, m, c, base, skip_names, depth + 1);
                        dst.draw_pixmap(
                            0,
                            0,
                            layer.as_ref(),
                            &Default::default(),
                            Transform::identity(),
                            Some(active_mask),
                        );
                    }
                } else {
                    self.draw(dst, p.id, m, c, base, skip_names, depth + 1);
                }
            }
        }
    }

    fn rasterize_fit(
        &mut self,
        id: u16,
        max_w: u32,
        max_h: u32,
        skip_names: &[&[u8]],
    ) -> Option<UiSprite> {
        let mut bounds = None;
        self.bounds_of(id, Matrix::IDENTITY, 0, &mut bounds);
        let [x0, y0, x1, y1] = bounds?;
        let raw_w = (x1 - x0).max(1.0);
        let raw_h = (y1 - y0).max(1.0);
        let scale = (max_w as f32 / raw_w).min(max_h as f32 / raw_h).min(1.5);
        let w = (raw_w * scale).ceil().clamp(4.0, max_w as f32) as u32;
        let h = (raw_h * scale).ceil().clamp(4.0, max_h as f32) as u32;
        let mut dst = Pixmap::new(w, h)?;
        let base = Transform::from_row(scale, 0.0, 0.0, scale, -x0 * scale, -y0 * scale);
        self.draw(
            &mut dst,
            id,
            Matrix::IDENTITY,
            ColorTransform::IDENTITY,
            base,
            skip_names,
            0,
        );
        Some(UiSprite {
            image: SpriteImage {
                width: w,
                height: h,
                rgba: dst.take(),
            },
            origin_x: (-x0 * scale).round() as i32,
            origin_y: (-y0 * scale).round() as i32,
        })
    }

    fn child_rect_in_sprite(
        &self,
        clip_id: u16,
        child_name: &[u8],
        max_w: u32,
        max_h: u32,
    ) -> Option<[i32; 4]> {
        let mut parent_bounds = None;
        self.bounds_of(clip_id, Matrix::IDENTITY, 0, &mut parent_bounds);
        let [px0, py0, px1, py1] = parent_bounds?;
        let raw_w = (px1 - px0).max(1.0);
        let raw_h = (py1 - py0).max(1.0);
        let scale = (max_w as f32 / raw_w).min(max_h as f32 / raw_h).min(1.5);

        let tags = self.clips.get(&clip_id)?;
        let frames = timeline(tags, 1);
        let (_, scene) = frames.last()?;
        let child = scene.values().find(|p| p.name == child_name)?;
        let mut cb = None;
        self.bounds_of(child.id, child.matrix, 0, &mut cb);
        let [cx0, cy0, cx1, cy1] = cb?;
        Some([
            ((cx0 - px0) * scale).round() as i32,
            ((cy0 - py0) * scale).round() as i32,
            ((cx1 - cx0) * scale).round() as i32,
            ((cy1 - cy0) * scale).round() as i32,
        ])
    }

    fn find_child(&self, clip_id: u16, child_name: &[u8]) -> Option<u16> {
        let tags = self.clips.get(&clip_id)?;
        let frames = timeline(tags, 1);
        let (_, scene) = frames.last()?;
        scene.values().find(|p| p.name == child_name).map(|p| p.id)
    }
}

/// Load original UI vector skins (`visPipBuck`, `visualGUI` bars, `visMainMenu`) from `pfe.swf`.
pub fn load_ui_skins(root: &Path) -> Result<UiSkins> {
    let bytes = read_swf_bytes(&root.join("pfe.swf"))?;
    let buf = swf::decompress_swf(&bytes[..])?;
    let movie = swf::parse_swf(&buf)?;

    let mut lib = SwfLib {
        clips: HashMap::new(),
        shapes_map: HashMap::new(),
        compiled: HashMap::new(),
        images: HashMap::new(),
    };
    let mut sym_gui = None;
    let mut sym_pip = None;
    let mut sym_menu = None;

    for tag in &movie.tags {
        match tag {
            Tag::DefineSprite(s) => {
                lib.clips.insert(s.id, s.tags.as_slice());
            }
            Tag::DefineShape(s) => {
                lib.shapes_map.insert(s.id, s);
            }
            Tag::SymbolClass(entries) => {
                for e in entries {
                    match std::str::from_utf8(e.class_name.as_bytes()).unwrap_or("") {
                        "visualGUI" => sym_gui = Some(e.id),
                        "visPipBuck" => sym_pip = Some(e.id),
                        "visMainMenu" => sym_menu = Some(e.id),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    // Collect any bitmap fills referenced by UI clips.
    let mut wanted = HashSet::new();
    for id in [sym_gui, sym_pip, sym_menu].into_iter().flatten() {
        lib.collect_bitmap_ids(id, 0, &mut wanted);
    }
    if !wanted.is_empty() {
        let mut tables = &[][..];
        visit_tags(&bytes[8..], |kind, data| {
            if kind == 8 {
                tables = data;
            }
            if matches!(kind, 6 | 20 | 21 | 35 | 36) {
                let mut c = Cursor(data);
                let id = c.u16()?;
                if wanted.contains(&id) {
                    let img = Bitmap::decode(kind, c.0, tables)?.pixmap()?;
                    lib.images.insert(id, img);
                }
            }
            Ok(())
        })?;
    }

    let mut skins = UiSkins::default();
    if let Some(pip_id) = sym_pip {
        // Hide runtime error/progress overlays & keep the authentic PipBuck frame + screen + buttons.
        skins.pip_screen = lib.child_rect_in_sprite(pip_id, b"fon", 1080, 740);
        let r = |name: &[u8], fallback: [i32; 4]| {
            lib.child_rect_in_sprite(pip_id, name, 1080, 740)
                .unwrap_or(fallback)
        };
        skins.pip_layout = Some(PipLayout {
            but0: r(b"but0", [219, 467, 73, 37]),
            but1: r(b"but1", [212, 153, 73, 37]),
            but2: r(b"but2", [212, 197, 73, 37]),
            but3: r(b"but3", [212, 242, 73, 37]),
            but4: r(b"but4", [212, 287, 73, 37]),
            but5: r(b"but5", [212, 332, 73, 37]),
            right_panel: r(b"pr", [824, 153, 91, 288]),
        });
        skins.pipbuck = lib.rasterize_fit(pip_id, 1080, 740, &[b"pipError", b"pr", b"toptext"]);
    }
    if let Some(gui_id) = sym_gui {
        if let Some(sel) = lib.find_child(gui_id, b"selector") {
            skins.selector = lib.rasterize_fit(sel, 160, 160, &[]);
        }
        if let Some(hp) = lib.find_child(gui_id, b"hpBar") {
            skins.hp_bar = lib.rasterize_fit(hp, 360, 64, &[]);
        }
        if let Some(mana) = lib.find_child(gui_id, b"manaBar") {
            skins.mana_bar = lib.rasterize_fit(mana, 360, 64, &[]);
        }
        if let Some(od) = lib.find_child(gui_id, b"odBar") {
            skins.od_bar = lib.rasterize_fit(od, 320, 64, &[b"txt"]);
        }
        if let Some(xp) = lib.find_child(gui_id, b"xpBar") {
            skins.xp_bar = lib.rasterize_fit(xp, 360, 48, &[]);
        }
        if let Some(vi) = lib.find_child(gui_id, b"vItem") {
            skins.v_item = lib.rasterize_fit(vi, 120, 120, &[]);
        }
    }
    if let Some(menu_id) = sym_menu {
        // Hide runtime dialogs and button text overlays so our clean buttons sit on the real art.
        skins.menu_bg = lib.rasterize_fit(
            menu_id,
            1280,
            800,
            &[
                b"dialAbout",
                b"dialLoad",
                b"dialNew",
                b"butContGame",
                b"butNewGame",
                b"butLoadGame",
                b"butOpt",
                b"butAbout",
                b"lang",
                b"link",
            ],
        );
    }

    Ok(skins)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires local SWF assets in W:\\Remains-rust\\swf or REMAINS_GAME"]
    fn loads_original_ui_skins_from_pfe() {
        let root = std::env::var_os("REMAINS_GAME")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| {
                std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../swf")
            });
        let skins = load_ui_skins(&root).unwrap();
        let report = |name: &str, s: &Option<UiSprite>| {
            if let Some(u) = s {
                let opaque = u
                    .image
                    .rgba
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .filter(|p| p[3] > 32)
                    .count();
                eprintln!(
                    "{name}: {}x{}, origin=({},{}), opaque={opaque}",
                    u.image.width, u.image.height, u.origin_x, u.origin_y
                );
                assert!(opaque > 50, "{name} is nearly empty");
            } else {
                eprintln!("{name}: MISSING");
            }
        };
        report("pipbuck", &skins.pipbuck);
        eprintln!("pip_screen: {:?}", skins.pip_screen);
        eprintln!("pip_layout: {:?}", skins.pip_layout);
        report("selector", &skins.selector);
        report("hp_bar", &skins.hp_bar);
        report("mana_bar", &skins.mana_bar);
        report("od_bar", &skins.od_bar);
        report("xp_bar", &skins.xp_bar);
        report("v_item", &skins.v_item);
        report("menu_bg", &skins.menu_bg);
        assert!(skins.pipbuck.is_some());
        assert!(skins.hp_bar.is_some());
    }
}
