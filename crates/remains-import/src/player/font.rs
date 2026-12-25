//! Original embedded SWF vector font loader (`DefineFont3` `"Lucida Console"` from `pfe.swf`).
use crate::{Result, abc::Cursor, textures::inflate};
use std::{cell::RefCell, collections::HashMap, path::Path};
use swf::{ShapeRecord, Tag};
use tiny_skia::{FillRule, Paint, Path as SkiaPath, PathBuilder, Pixmap, Transform};

/// Anti-aliased single-glyph alpha coverage bitmap.
#[derive(Clone, Debug)]
pub struct RasterGlyph {
    pub width: u32,
    pub height: u32,
    pub offset_x: i32,
    pub offset_y: i32,
    pub advance: i32,
    pub alpha: Vec<u8>,
}

struct VectorGlyph {
    path: Option<SkiaPath>,
    advance_em: f32,
}

/// Embedded vector font rasterized smoothly via `tiny-skia` at any pixel size.
pub struct SwfFont {
    pub name: String,
    ascent_em: f32,
    glyphs: HashMap<char, VectorGlyph>,
    cache: RefCell<HashMap<(char, u16), RasterGlyph>>,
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

fn compile_glyph_path(records: &[ShapeRecord], inv_em: f32) -> Option<SkiaPath> {
    let mut pb = PathBuilder::new();
    let mut x = 0.0f32;
    let mut y = 0.0f32;
    let mut moved = false;

    for rec in records {
        match rec {
            ShapeRecord::StyleChange(sc) => {
                if let Some(pos) = sc.move_to {
                    x = pos.x.get() as f32 * inv_em;
                    y = pos.y.get() as f32 * inv_em;
                    pb.move_to(x, y);
                    moved = true;
                }
            }
            ShapeRecord::StraightEdge { delta } => {
                if !moved {
                    pb.move_to(x, y);
                    moved = true;
                }
                x += delta.dx.get() as f32 * inv_em;
                y += delta.dy.get() as f32 * inv_em;
                pb.line_to(x, y);
            }
            ShapeRecord::CurvedEdge {
                control_delta,
                anchor_delta,
            } => {
                if !moved {
                    pb.move_to(x, y);
                    moved = true;
                }
                let cx = x + control_delta.dx.get() as f32 * inv_em;
                let cy = y + control_delta.dy.get() as f32 * inv_em;
                x = cx + anchor_delta.dx.get() as f32 * inv_em;
                y = cy + anchor_delta.dy.get() as f32 * inv_em;
                pb.quad_to(cx, cy, x, y);
            }
        }
    }
    pb.finish()
}

impl SwfFont {
    /// Load the original `"Lucida Console"` embedded vector font (`DefineFont3`, id 1) from `pfe.swf`.
    pub fn load_from_pfe(root: &Path) -> Result<Self> {
        let bytes = read_swf_bytes(&root.join("pfe.swf"))?;
        let buf = swf::decompress_swf(&bytes[..])?;
        let movie = swf::parse_swf(&buf)?;

        let mut chosen: Option<&swf::Font<'_>> = None;
        for tag in &movie.tags {
            if let Tag::DefineFont2(font) = tag {
                let name = String::from_utf8_lossy(font.name.as_bytes());
                if name.starts_with("Lucida Console") && font.glyphs.len() > 100 {
                    chosen = Some(font.as_ref());
                    break;
                }
                if chosen.is_none() && font.glyphs.len() > 100 {
                    chosen = Some(font.as_ref());
                }
            }
        }

        let font = chosen.ok_or("No full embedded vector font found in pfe.swf")?;
        let em = if font.version >= 3 { 20480.0 } else { 1024.0 };
        let inv_em = 1.0 / em;
        let ascent_em = font
            .layout
            .as_ref()
            .map(|l| f32::from(l.ascent) * inv_em)
            .unwrap_or(0.82)
            .clamp(0.5, 1.2);

        let mut glyphs = HashMap::with_capacity(font.glyphs.len());
        for g in &font.glyphs {
            if let Some(ch) = char::from_u32(u32::from(g.code)) {
                let path = compile_glyph_path(&g.shape_records, inv_em);
                let advance_em = if g.advance > 0 {
                    f32::from(g.advance) * inv_em
                } else {
                    0.60
                };
                glyphs.insert(ch, VectorGlyph { path, advance_em });
            }
        }

        Ok(Self {
            name: String::from_utf8_lossy(font.name.as_bytes())
                .trim_end_matches('\0')
                .to_owned(),
            ascent_em,
            glyphs,
            cache: RefCell::new(HashMap::new()),
        })
    }

    pub fn glyph_count(&self) -> usize {
        self.glyphs.len()
    }

    pub fn advance_of(&self, ch: char, px_size: u16) -> i32 {
        let adv = self
            .glyphs
            .get(&ch)
            .or_else(|| self.glyphs.get(&'?'))
            .map_or(0.6, |g| g.advance_em);
        (adv * f32::from(px_size)).round().max(1.0) as i32
    }

    pub fn measure_width(&self, text: &str, px_size: u16) -> i32 {
        text.chars().map(|ch| self.advance_of(ch, px_size)).sum()
    }

    /// Rasterize and cache a single glyph relative to the top of the line box (`y = 0`).
    pub fn rasterize(&self, ch: char, px_size: u16) -> RasterGlyph {
        let key = (ch, px_size);
        if let Some(hit) = self.cache.borrow().get(&key) {
            return hit.clone();
        }
        let Some(vg) = self.glyphs.get(&ch).or_else(|| self.glyphs.get(&'?')) else {
            return RasterGlyph {
                width: 0,
                height: 0,
                offset_x: 0,
                offset_y: 0,
                advance: (f32::from(px_size) * 0.6).round().max(1.0) as i32,
                alpha: Vec::new(),
            };
        };
        let scale = f32::from(px_size);
        let advance = (vg.advance_em * scale).round().max(1.0) as i32;
        let Some(path) = &vg.path else {
            let empty = RasterGlyph {
                width: 0,
                height: 0,
                offset_x: 0,
                offset_y: 0,
                advance,
                alpha: Vec::new(),
            };
            self.cache.borrow_mut().insert(key, empty.clone());
            return empty;
        };

        let bounds = path.bounds();
        let pad = 1.0f32;
        let x0 = (bounds.left() * scale - pad).floor();
        let y0 = (bounds.top() * scale - pad).floor();
        let x1 = (bounds.right() * scale + pad).ceil();
        let y1 = (bounds.bottom() * scale + pad).ceil();
        let w = (x1 - x0).clamp(1.0, 128.0) as u32;
        let h = (y1 - y0).clamp(1.0, 128.0) as u32;
        let baseline_y = (self.ascent_em * scale).round() as i32;

        let mut pixmap = match Pixmap::new(w, h) {
            Some(p) => p,
            None => {
                return RasterGlyph {
                    width: 0,
                    height: 0,
                    offset_x: 0,
                    offset_y: 0,
                    advance,
                    alpha: Vec::new(),
                };
            }
        };
        let tr = Transform::from_row(scale, 0.0, 0.0, scale, -x0, -y0);
        let mut paint = Paint::default();
        paint.set_color_rgba8(255, 255, 255, 255);
        paint.anti_alias = true;
        pixmap.fill_path(path, &paint, FillRule::EvenOdd, tr, None);

        let alpha: Vec<u8> = pixmap
            .data()
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| p[3])
            .collect();
        let glyph = RasterGlyph {
            width: w,
            height: h,
            offset_x: x0 as i32,
            offset_y: baseline_y + y0 as i32,
            advance,
            alpha,
        };
        self.cache.borrow_mut().insert(key, glyph.clone());
        glyph
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires local SWF assets in W:\\Remains-rust\\swf or REMAINS_GAME"]
    fn loads_lucida_console_from_pfe() {
        let root = std::env::var_os("REMAINS_GAME")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| {
                std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../swf")
            });
        let font = SwfFont::load_from_pfe(&root).unwrap();
        eprintln!(
            "Loaded font: {:?}, glyphs={}",
            font.name,
            font.glyph_count()
        );
        assert!(font.name.contains("Lucida Console"));
        assert!(font.glyph_count() >= 200);
        let g = font.rasterize('Ш', 16);
        let coverage: u32 = g.alpha.iter().map(|&a| u32::from(a)).sum();
        eprintln!(
            "Glyph 'Ш' @ 16px: {}x{}, off=({},{}), adv={}, cov={coverage}",
            g.width, g.height, g.offset_x, g.offset_y, g.advance
        );
        assert!(coverage > 2000);
    }
}
