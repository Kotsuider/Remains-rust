//! Read bitmap symbols from the local texture bank, without running Flash.
use super::{
    Grid, HEIGHT, Materials, Result, WIDTH,
    abc::{Cursor, visit_tags},
};
use flate2::read::ZlibDecoder;
use std::{collections::HashMap, io::Read};
use zune_jpeg::{JpegDecoder, zune_core::bytestream::ZCursor};

const TILE: usize = remains_data::CELL as usize;
const LIMIT: usize = 128 * 1024 * 1024;

pub(crate) fn inflate(bytes: &[u8], len: usize) -> Result<Vec<u8>> {
    if len > LIMIT {
        return Err("Слишком большой блок SWF".into());
    }
    let mut buf = Vec::new();
    ZlibDecoder::new(bytes)
        .take(len as u64 + 1)
        .read_to_end(&mut buf)?;
    if buf.len() != len {
        return Err("Неверная длина распакованного блока SWF".into());
    }
    Ok(buf)
}

pub(crate) struct Bitmap {
    width: usize,
    height: usize,
    rgba: Vec<u8>,
}

impl Bitmap {
    pub(crate) fn pixmap(self) -> Result<tiny_skia::Pixmap> {
        let size = tiny_skia::IntSize::from_wh(self.width as u32, self.height as u32)
            .ok_or("Bad image size")?;
        tiny_skia::Pixmap::from_vec(self.rgba, size).ok_or_else(|| "Bad RGBA length".into())
    }
    pub(crate) fn decode(kind: u16, bytes: &[u8], tables: &[u8]) -> Result<Self> {
        let mut c = Cursor(bytes);
        if matches!(kind, 20 | 36) {
            if c.take(1)?[0] != 5 {
                return Err("Ожидался формат RGB32".into());
            }
            let width = c.u16()? as usize;
            let height = c.u16()? as usize;
            if width == 0 || height == 0 {
                return Err("Пустое изображение".into());
            }
            let mut rgba = inflate(c.0, width * height * 4)?;
            for px in rgba.as_chunks_mut::<4>().0 {
                px.rotate_left(1);
                if kind == 20 {
                    px[3] = 255;
                }
            }
            return Ok(Self {
                width,
                height,
                rgba,
            });
        }
        let combined;
        let jpeg = if kind == 35 {
            let size = c.u32()? as usize;
            c.take(size)?
        } else if kind == 6 && !tables.is_empty() {
            let start = tables.strip_suffix(&[255, 217]).unwrap_or(tables);
            combined = [start, bytes.strip_prefix(&[255, 216]).unwrap_or(bytes)].concat();
            &combined
        } else {
            bytes
        };
        let mut decoder = JpegDecoder::new(ZCursor::new(jpeg));
        decoder.decode_headers()?;
        let info = decoder.info().ok_or("Нет размеров JPEG")?;
        let (width, height) = (info.width as usize, info.height as usize);
        let count = width * height;
        if count == 0 || count > LIMIT / 4 {
            return Err("Недопустимый размер JPEG".into());
        }
        let rgb = decoder.decode()?;
        if rgb.len() != count * 3 {
            return Err("Ожидался RGB JPEG".into());
        }
        let alpha = if kind == 35 {
            Some(inflate(c.0, count)?)
        } else {
            None
        };
        let mut rgba = Vec::with_capacity(count * 4);
        for (i, pixel) in rgb.as_chunks::<3>().0.iter().enumerate() {
            let a = alpha.as_ref().map_or(255, |v| v[i]);
            // Lossless2 stores premultiplied colors. Use the same layout here.
            for &ch in pixel {
                rgba.push((u16::from(ch) * u16::from(a) / 255) as u8);
            }
            rgba.push(a);
        }
        Ok(Self {
            width,
            height,
            rgba,
        })
    }

    fn pixel(&self, x: usize, y: usize) -> &[u8] {
        let offset = 4 * ((y % self.height) * self.width + x % self.width);
        &self.rgba[offset..offset + 4]
    }
}

pub struct LightEmitter {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub color: [f32; 3],
}

pub struct Textures {
    scenery: Option<crate::player::scenery::Scenery>,
    walls: HashMap<String, Bitmap>,
    images: HashMap<(bool, char), Bitmap>,
}
// @as3 ported fe.loc.Location.colorFilter | RGB multipliers for all named presets and the identity fallback.
fn color_filter(name: &str) -> [f32; 3] {
    match name {
        "green" => [0.8, 1.16, 0.8],
        "red" => [1.1, 0.9, 0.7],
        "fire" => [1.1, 0.7, 0.5],
        "lab" => [0.9, 1.1, 0.7],
        "black" => [0.5, 0.6, 0.7],
        "blue" => [0.8, 0.8, 1.16],
        "sky" => [0.85, 1.12, 1.12],
        "yellow" => [1.25, 1.2, 0.9],
        "purple" => [1.08, 0.8, 1.12],
        "pink" => [1.1, 0.9, 1.],
        "blood" => [1.08, 0.6, 0.6],
        "blood2" => [1., 0.1, 0.1],
        "dark" => [0.; 3],
        "mf" => [0.5, 0.5, 1.08],
        _ => [1.; 3],
    }
}

fn tint(mut rgba: Vec<u8>, name: &str) -> Vec<u8> {
    let factors = color_filter(name);
    if factors != [1.; 3] {
        for px in rgba.as_chunks_mut::<4>().0 {
            for i in 0..3 {
                px[i] = ((f32::from(px[i]) * factors[i]) as u8).min(px[3]);
            }
        }
    }
    rgba
}

impl Textures {
    pub const WIDTH: u32 = (WIDTH * TILE) as u32;
    pub const HEIGHT: u32 = (HEIGHT * TILE) as u32;

    pub fn read(swf: &[u8], materials: &Materials) -> Result<Self> {
        let mut c = Cursor(swf);
        let signature = c.take(3)?;
        c.take(1)?;
        let size = (c.u32()? as usize)
            .checked_sub(8)
            .ok_or("Неверный размер SWF")?;
        let inflated;
        let body = match signature {
            b"CWS" => {
                inflated = inflate(c.0, size)?;
                &inflated[..]
            }
            b"FWS" if c.0.len() == size => c.0,
            _ => return Err("Неподдерживаемый банк текстур".into()),
        };
        let mut tags = HashMap::new();
        let mut symbols = HashMap::new();
        let mut tables = &[][..];
        visit_tags(body, |kind, bytes| {
            let mut c = Cursor(bytes);
            match kind {
                8 => tables = bytes,
                6 | 20 | 21 | 35 | 36 => {
                    tags.insert(c.u16()?, (kind, c.0));
                }
                76 => {
                    for _ in 0..c.u16()? {
                        let id = c.u16()?;
                        let n =
                            c.0.iter()
                                .position(|&v| v == 0)
                                .ok_or("Неполный SymbolClass")?;
                        let name = std::str::from_utf8(c.take(n)?)?;
                        c.take(1)?;
                        symbols.insert(name, id);
                    }
                }
                _ => (),
            }
            Ok(())
        })?;
        let mut images = HashMap::new();
        for (&key, name) in &materials.textures {
            let Some(&(kind, raw)) = symbols.get(name.as_str()).and_then(|id| tags.get(id)) else {
                continue;
            };
            let bitmap = Bitmap::decode(kind, raw, tables).map_err(|e| format!("{name} — {e}"))?;
            images.insert(key, bitmap);
        }
        if images.is_empty() {
            return Err("В texture.swf нет текстур материалов".into());
        }
        let mut walls = HashMap::new();
        for name in [
            "tBackWall",
            "tConcreteDirt",
            "tMossy",
            "tLeaking",
            "tDirt",
            "tCave",
        ] {
            if let Some(&(kind, raw)) = symbols.get(name).and_then(|id| tags.get(id)) {
                walls.insert(name.to_owned(), Bitmap::decode(kind, raw, tables)?);
            }
        }
        Ok(Self {
            images,
            walls,
            scenery: None,
        })
    }

    pub fn load_scenery(&mut self, root: &std::path::Path, land: &crate::Land) -> Result<()> {
        self.scenery = Some(crate::player::scenery::Scenery::load(root, land)?);
        Ok(())
    }

    pub fn object_atlas(&self, grid: &Grid) -> Vec<u8> {
        tint(
            self.scenery
                .as_ref()
                .map_or_else(|| vec![0; 1024 * 512 * 4], |s| s.objects(grid)),
            &grid.1.color,
        )
    }
    pub fn water(&self, grid: &Grid) -> Vec<u8> {
        tint(
            self.scenery
                .as_ref()
                .map_or_else(|| vec![0; 40 * 80 * 4], |s| s.water(grid.1.water_kind)),
            &grid.1.color,
        )
    }

    // @as3 partial fe.graph.Grafon.drawBackWall | Repeat the room wall or default concrete, excluding sky and cutout variants.
    fn backdrop(&self, grid: &Grid) -> tiny_skia::Pixmap {
        let mut dst =
            tiny_skia::Pixmap::new(Self::WIDTH, Self::HEIGHT).expect("constant room size");
        let wall = self
            .walls
            .get(&grid.1.wall)
            .or_else(|| self.walls.get("tBackWall"));
        let base_dark = (170 + grid.1.darkness).clamp(0, 255) as f32 / 255.0;
        let back_dim = (1.0 - base_dark * 0.52).clamp(0.15, 1.0);
        for (i, t) in grid.0.iter().enumerate() {
            let tex = t.back.and_then(|key| self.images.get(&(true, key)));
            let dim = if tex.is_some() {
                (back_dim * 1.25).min(1.0)
            } else {
                back_dim * 0.82
            };
            let Some(tex) = tex.or(wall) else { continue };
            let x0 = i % WIDTH * TILE;
            let y0 = i / WIDTH * TILE;
            for y in y0..y0 + TILE {
                let start = (y * WIDTH * TILE + x0) * 4;
                for (dx, out) in dst.data_mut()[start..start + TILE * 4]
                    .as_chunks_mut::<4>()
                    .0
                    .iter_mut()
                    .enumerate()
                {
                    let c = tex.pixel(x0 + dx, y);
                    for j in 0..3 {
                        out[j] = (f32::from(c[j]) * dim) as u8;
                    }
                    out[3] = c[3];
                }
            }
        }
        if let Some(s) = &self.scenery {
            s.background(&mut dst, grid);
            s.lights(&mut dst, grid);
            s.tiles(&mut dst, grid, true);
        }
        dst
    }

    /// Extract up to 24 tinted room light emitters from `back_*_l` decoration clips.
    pub fn light_emitters(&self, grid: &Grid) -> Vec<LightEmitter> {
        let tint = color_filter(&grid.1.color);
        self.scenery
            .as_ref()
            .map_or_else(Vec::new, |s| s.light_emitters(grid))
            .into_iter()
            .map(|mut l| {
                for (c, t) in l.color.iter_mut().zip(tint) {
                    *c *= t;
                }
                l
            })
            .collect()
    }

    // @as3 partial fe.graph.Grafon.drawLoc | Material fills, back objects, layered stair and ladder clips. Border masks pending.
    pub fn compose(&self, grid: &Grid) -> Vec<u8> {
        let mut dst = self.backdrop(grid);
        for (i, t) in grid.0.iter().enumerate() {
            let Some(tex) = t.front.and_then(|k| self.images.get(&(false, k))) else {
                continue;
            };
            let x0 = i % WIDTH * TILE;
            let y0 = i / WIDTH * TILE;
            let height = if t.shelf && t.phis == 0 { 12 } else { TILE };
            for y in y0 + usize::from(t.quarter) * TILE / 4..y0 + height {
                let start = (y * WIDTH * TILE + x0) * 4;
                for (dx, out) in dst.data_mut()[start..start + TILE * 4]
                    .as_chunks_mut::<4>()
                    .0
                    .iter_mut()
                    .enumerate()
                {
                    let p = tex.pixel(x0 + dx, y);
                    let inv = 255 - u16::from(p[3]);
                    for j in 0..4 {
                        out[j] = p[j].saturating_add((u16::from(out[j]) * inv / 255) as u8);
                    }
                }
            }
        }
        if let Some(s) = &self.scenery {
            s.tiles(&mut dst, grid, false);
        }
        tint(dst.take(), &grid.1.color)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn malformed_bank_is_rejected() {
        assert!(Textures::read(b"CWS\x0f\xff\xff\xff\xff", &Materials::default()).is_err());
        assert!(Bitmap::decode(36, &[5, 0, 0, 0, 0], &[]).is_err());
    }

    #[test]
    #[ignore = "requires REMAINS_GAME pointing to the base installation"]
    fn installed_textures() {
        let root = std::path::PathBuf::from(std::env::var_os("REMAINS_GAME").unwrap());
        let (land, mats) = crate::load_land(&root).unwrap();
        let mut bank =
            Textures::read(&std::fs::read(root.join("texture.swf")).unwrap(), &mats).unwrap();
        assert_eq!(land.len(), 20);
        bank.load_scenery(&root, &land).unwrap();
        let mut missing = std::collections::BTreeSet::new();
        for room in land.values() {
            let atlas = bank.object_atlas(&room.grid);
            for (i, b) in room.grid.1.boxes.iter().enumerate() {
                let x = i % 8 * 128;
                let y = i / 8 * 128;
                if !(y..y + 128)
                    .any(|row| (x..x + 128).any(|col| atlas[4 * (row * 1024 + col) + 3] > 0))
                {
                    missing.insert(b.spec.id.clone());
                }
            }
        }
        assert!(missing.is_empty(), "{missing:?}");
        assert_eq!(bank.images.len(), mats.textures.len());
        let grid = &land[&(1, 0)].grid;
        let image = bank.compose(grid);
        assert_eq!(image.len(), 1920 * 1000 * 4);
        assert!(image.as_chunks::<4>().0.iter().filter(|p| p[3] > 0).count() > 788 * 1600);
        assert_ne!(
            bank.images[&(false, 'C')].rgba,
            bank.images[&(true, 'C')].rgba
        );
    }
}
