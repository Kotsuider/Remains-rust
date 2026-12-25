//! SWF weapon vector clips (`vis*` in `pfe.swf`) and unit sprite sheets (`spr*` in `sprite.swf`).
use super::{shapes, timeline};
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
use tiny_skia::{Pixmap, Transform};

/// Premultiplied RGBA image ready for GPU upload.
#[derive(Clone, Debug)]
pub struct SpriteImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

struct DrawPart {
    shape: u16,
    transform: Matrix,
    color: ColorTransform,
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

fn collect_parts(
    clips: &HashMap<u16, &[Tag<'_>]>,
    shapes_map: &HashMap<u16, &swf::Shape>,
    part: DrawPart,
    depth: u8,
    out: &mut Vec<DrawPart>,
) -> Result<()> {
    if depth > 24 || out.len() > 4096 {
        return Err("Invalid weapon clip timeline".into());
    }
    if shapes_map.contains_key(&part.shape) {
        out.push(part);
    } else if let Some(tags) = clips.get(&part.shape) {
        let frames = timeline(tags, 1);
        if let Some((_, scene)) = frames.last() {
            for child in scene.values() {
                collect_parts(
                    clips,
                    shapes_map,
                    DrawPart {
                        shape: child.id,
                        transform: part.transform * child.matrix,
                        color: part.color * child.tint,
                    },
                    depth + 1,
                    out,
                )?;
            }
        }
    }
    Ok(())
}

/// Reusable loader that keeps decompressed `pfe.swf` bytes in memory so switching weapons
/// (`visr32` -> `visp10mm` -> `visshotgun`, etc.) is fast without re-reading disk.
pub struct WeaponBank {
    bytes: Vec<u8>,
}

impl WeaponBank {
    pub fn open(root: &Path) -> Result<Self> {
        Ok(Self {
            bytes: read_swf_bytes(&root.join("pfe.swf"))?,
        })
    }

    /// Rasterize frame 0 of `vis{id}` (falling back to `visp10mm`) centered at `(size/2, size/2)`.
    pub fn render(&self, id: &str, size: u32, scale: f32) -> Result<SpriteImage> {
        render_weapon_from_bytes(&self.bytes, id, size, scale)
    }
}

/// Rasterize frame 0 of a weapon clip (`vis{id}`, falling back to `visp10mm`) from `pfe.swf`
/// centered at the grip/pivot `(size / 2, size / 2)` at `scale` pixels per SWF pixel.
pub fn load_weapon_sprite(root: &Path, id: &str, size: u32, scale: f32) -> Result<SpriteImage> {
    let bytes = read_swf_bytes(&root.join("pfe.swf"))?;
    render_weapon_from_bytes(&bytes, id, size, scale)
}

fn render_weapon_from_bytes(bytes: &[u8], id: &str, size: u32, scale: f32) -> Result<SpriteImage> {
    let buf = swf::decompress_swf(bytes)?;
    let movie = swf::parse_swf(&buf)?;

    let mut clips: HashMap<u16, &[Tag<'_>]> = HashMap::new();
    let mut shapes_map: HashMap<u16, &swf::Shape> = HashMap::new();
    let mut primary = None;
    let mut fallback = None;
    let target = format!("vis{id}");

    for tag in &movie.tags {
        match tag {
            Tag::DefineSprite(s) => {
                clips.insert(s.id, s.tags.as_slice());
            }
            Tag::DefineShape(s) => {
                shapes_map.insert(s.id, s);
            }
            Tag::SymbolClass(entries) => {
                for e in entries {
                    let name = std::str::from_utf8(e.class_name.as_bytes())?;
                    if name == target {
                        primary = Some(e.id);
                    } else if name == "visp10mm" {
                        fallback = Some(e.id);
                    }
                }
            }
            _ => (),
        }
    }

    let sym = primary
        .or(fallback)
        .ok_or_else(|| format!("Missing weapon symbol {target} / visp10mm"))?;

    let mut parts = Vec::new();
    collect_parts(
        &clips,
        &shapes_map,
        DrawPart {
            shape: sym,
            transform: Matrix::IDENTITY,
            color: ColorTransform::IDENTITY,
        },
        0,
        &mut parts,
    )?;

    let mut compiled: HashMap<u16, Vec<shapes::Layer>> = HashMap::new();
    let mut wanted_bitmaps: HashSet<u16> = HashSet::new();
    for part in &parts {
        let layers = compiled
            .entry(part.shape)
            .or_insert_with(|| shapes::compile(shapes_map[&part.shape]));
        wanted_bitmaps.extend(layers.iter().filter_map(shapes::Layer::bitmap_id));
    }

    let mut images: HashMap<u16, Pixmap> = HashMap::new();
    if !wanted_bitmaps.is_empty() {
        let mut tables = &[][..];
        visit_tags(&bytes[8..], |kind, data| {
            if kind == 8 {
                tables = data;
            }
            if matches!(kind, 6 | 20 | 21 | 35 | 36) {
                let mut c = Cursor(data);
                let bmp_id = c.u16()?;
                if wanted_bitmaps.contains(&bmp_id) {
                    let image = Bitmap::decode(kind, c.0, tables)?.pixmap()?;
                    images.insert(bmp_id, image);
                }
            }
            Ok(())
        })?;
    }

    let mut dst = Pixmap::new(size, size).ok_or("Invalid weapon sprite size")?;
    let center = size as f32 * 0.5;
    let base = Transform::from_row(scale, 0.0, 0.0, scale, center, center);

    for part in &parts {
        let m = part.transform;
        let tr = base.pre_concat(Transform::from_row(
            m.a.to_f32(),
            m.b.to_f32(),
            m.c.to_f32(),
            m.d.to_f32(),
            m.tx.to_pixels() as f32,
            m.ty.to_pixels() as f32,
        ));
        for layer in &compiled[&part.shape] {
            let image = layer.bitmap_id().and_then(|bid| images.get(&bid));
            layer.render(&mut dst, tr, part.color, image);
        }
    }

    Ok(SpriteImage {
        width: size,
        height: size,
        rgba: dst.take(),
    })
}

fn decode_sprite_sheet(root: &Path, symbol_name: &str) -> Result<Pixmap> {
    let bytes = read_swf_bytes(&root.join("sprite.swf"))?;
    let mut target_id = None;
    let mut tables = &[][..];
    let mut sheet: Option<Pixmap> = None;

    // First pass: find SymbolClass ID for `symbol_name`.
    visit_tags(&bytes[8..], |kind, data| {
        if kind == 76 {
            let mut c = Cursor(data);
            let count = c.u16()? as usize;
            for _ in 0..count {
                let id = c.u16()?;
                let end =
                    c.0.iter()
                        .position(|&b| b == 0)
                        .ok_or("Unterminated SymbolClass name")?;
                let name = std::str::from_utf8(&c.0[..end])?;
                c.0 = &c.0[end + 1..];
                if name == symbol_name {
                    target_id = Some(id);
                }
            }
        }
        Ok(())
    })?;

    let target_id = target_id.ok_or_else(|| format!("Missing sprite symbol {symbol_name}"))?;

    // Second pass: decode the matching bitmap tag.
    visit_tags(&bytes[8..], |kind, data| {
        if kind == 8 {
            tables = data;
        }
        if matches!(kind, 6 | 20 | 21 | 35 | 36) {
            let mut c = Cursor(data);
            let id = c.u16()?;
            if id == target_id {
                sheet = Some(Bitmap::decode(kind, c.0, tables)?.pixmap()?);
            }
        }
        Ok(())
    })?;

    sheet.ok_or_else(|| format!("Bitmap data missing for {symbol_name}").into())
}

/// Extract the top `rows` animation rows (`cols = sheet.width() / frame_w`, height `rows * frame_h`)
/// from a bitmap sprite sheet inside `sprite.swf` (e.g. `sprRaider1`, `120x120`, `6` rows = `2880x720`).
pub fn load_unit_sheet(
    root: &Path,
    symbol_name: &str,
    frame_w: u32,
    frame_h: u32,
    rows: u32,
) -> Result<SpriteImage> {
    let sheet = decode_sprite_sheet(root, symbol_name)?;
    let cols = sheet.width() / frame_w;
    if cols == 0 {
        return Err(format!(
            "Sheet {symbol_name} narrower than frame width {frame_w} ({}x{})",
            sheet.width(),
            sheet.height()
        )
        .into());
    }
    let out_w = cols * frame_w;
    let out_h = (rows * frame_h).min((sheet.height() / frame_h) * frame_h);
    if out_h == 0 {
        return Err(format!(
            "Sheet {symbol_name} shorter than frame height {frame_h} ({}x{})",
            sheet.width(),
            sheet.height()
        )
        .into());
    }
    let sw = sheet.width() as usize;
    let src = sheet.data();
    let mut rgba = Vec::with_capacity((out_w * out_h * 4) as usize);
    for y in 0..out_h as usize {
        let start = y * sw * 4;
        rgba.extend_from_slice(&src[start..start + out_w as usize * 4]);
    }
    Ok(SpriteImage {
        width: out_w,
        height: out_h,
        rgba,
    })
}

/// Extract a single `(col * frame_w, row * frame_h, frame_w, frame_h)` cell from a bitmap symbol
/// inside `sprite.swf` (e.g. `sprRaider1`, `120x120`, row `0`, col `0`).
pub fn load_unit_frame(
    root: &Path,
    symbol_name: &str,
    frame_w: u32,
    frame_h: u32,
    row: u32,
    col: u32,
) -> Result<SpriteImage> {
    let sheet = decode_sprite_sheet(root, symbol_name)?;
    let src_x = col * frame_w;
    let src_y = row * frame_h;
    if src_x + frame_w > sheet.width() || src_y + frame_h > sheet.height() {
        return Err(format!(
            "Frame ({row},{col}) out of bounds for {symbol_name} ({}x{})",
            sheet.width(),
            sheet.height()
        )
        .into());
    }

    let sw = sheet.width() as usize;
    let src = sheet.data();
    let mut rgba = Vec::with_capacity((frame_w * frame_h * 4) as usize);
    for y in 0..frame_h as usize {
        let start = ((src_y as usize + y) * sw + src_x as usize) * 4;
        rgba.extend_from_slice(&src[start..start + frame_w as usize * 4]);
    }

    Ok(SpriteImage {
        width: frame_w,
        height: frame_h,
        rgba,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires local SWF assets in W:\\Remains-rust\\swf or REMAINS_GAME"]
    fn loads_weapon_and_raider_from_swf() {
        let root = std::env::var_os("REMAINS_GAME")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| {
                std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../swf")
            });
        let r32 = load_weapon_sprite(&root, "r32", 96, 1.0).unwrap();
        let (mut min_x, mut min_y, mut max_x, mut max_y, mut opaque_r32) = (96, 96, 0, 0, 0);
        for (i, p) in r32.rgba.as_chunks::<4>().0.iter().enumerate() {
            if p[3] > 128 {
                let x = i % 96;
                let y = i / 96;
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
                opaque_r32 += 1;
            }
        }
        eprintln!("visr32: opaque={opaque_r32}, bbox=({min_x},{min_y})..({max_x},{max_y})");
        assert!(opaque_r32 > 100, "visr32 too empty: {opaque_r32}");

        let raider = load_unit_frame(&root, "sprRaider1", 120, 120, 0, 0).unwrap();
        let (mut rmin_x, mut rmin_y, mut rmax_x, mut rmax_y, mut opaque_raider) =
            (120, 120, 0, 0, 0);
        for (i, p) in raider.rgba.as_chunks::<4>().0.iter().enumerate() {
            if p[3] > 128 {
                let x = i % 120;
                let y = i / 120;
                rmin_x = rmin_x.min(x);
                rmin_y = rmin_y.min(y);
                rmax_x = rmax_x.max(x);
                rmax_y = rmax_y.max(y);
                opaque_raider += 1;
            }
        }
        eprintln!(
            "sprRaider1[0,0]: opaque={opaque_raider}, bbox=({rmin_x},{rmin_y})..({rmax_x},{rmax_y})"
        );
        assert!(
            opaque_raider > 500,
            "sprRaider1 frame 0 too empty: {opaque_raider}"
        );

        let sheet = load_unit_sheet(&root, "sprRaider1", 120, 120, 6).unwrap();
        assert_eq!((sheet.width, sheet.height), (2880, 720));
        let bank = WeaponBank::open(&root).unwrap();
        let p10 = bank.render("p10mm", 96, 1.0).unwrap();
        assert!(p10.rgba.as_chunks::<4>().0.iter().any(|p| p[3] > 128));
    }
}
