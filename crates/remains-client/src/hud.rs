// Columns of a small built-in 5x7 diagnostic font, bit 0 at the top.
const GLYPHS: &[(u8, [u8; 5])] = &[
    (b'(', [0, 28, 34, 65, 0]),
    (b')', [0, 65, 34, 28, 0]),
    (b'+', [8, 8, 62, 8, 8]),
    (b'A', [126, 9, 9, 9, 126]),
    (b'B', [127, 73, 73, 73, 54]),
    (b'C', [62, 65, 65, 65, 34]),
    (b'D', [127, 65, 65, 34, 28]),
    (b'E', [127, 73, 73, 73, 65]),
    (b'F', [127, 9, 9, 9, 1]),
    (b'G', [62, 65, 73, 73, 122]),
    (b'H', [127, 8, 8, 8, 127]),
    (b'I', [0, 65, 127, 65, 0]),
    (b'J', [32, 64, 65, 63, 1]),
    (b'K', [127, 8, 20, 34, 65]),
    (b'L', [127, 64, 64, 64, 64]),
    (b'M', [127, 2, 12, 2, 127]),
    (b'N', [127, 4, 8, 16, 127]),
    (b'O', [62, 65, 65, 65, 62]),
    (b'P', [127, 9, 9, 9, 6]),
    (b'Q', [62, 65, 81, 33, 94]),
    (b'R', [127, 9, 25, 41, 70]),
    (b'S', [70, 73, 73, 73, 49]),
    (b'T', [1, 1, 127, 1, 1]),
    (b'U', [63, 64, 64, 64, 63]),
    (b'V', [31, 32, 64, 32, 31]),
    (b'W', [127, 32, 24, 32, 127]),
    (b'X', [99, 20, 8, 20, 99]),
    (b'Y', [3, 4, 120, 4, 3]),
    (b'Z', [97, 81, 73, 69, 67]),
    (b'0', [62, 81, 73, 69, 62]),
    (b'1', [0, 66, 127, 64, 0]),
    (b'2', [66, 97, 81, 73, 70]),
    (b'4', [24, 20, 18, 127, 16]),
    (b'3', [34, 65, 73, 73, 54]),
    (b'5', [39, 69, 69, 69, 57]),
    (b'6', [62, 73, 73, 73, 50]),
    (b'7', [1, 113, 9, 5, 3]),
    (b'8', [54, 73, 73, 73, 54]),
    (b'9', [38, 73, 73, 73, 62]),
    (b'/', [32, 16, 8, 4, 2]),
    (b'-', [8, 8, 8, 8, 8]),
    (b' ', [0; 5]),
];

pub fn scene_data(grid: &remains_import::Grid, label: &str) -> Vec<u32> {
    let mut data: Vec<u32> = grid
        .0
        .iter()
        .map(|t| {
            let base = match (t.phis, t.material, t.front) {
                (0, _, _) => 0,
                (_, 6, _) => 1,
                (_, _, Some('D')) => 3,
                _ => 2,
            };
            base | (u32::from(t.shelf) << 2)
                | (u32::from(t.stair != 0) << 3)
                | (u32::from(t.quarter) << 4)
                | (u32::from(t.slope > 0) << 6)
                | (u32::from(t.slope < 0) << 7)
                | (u32::from(t.water) << 8)
        })
        .collect();
    for text in [
        "REMAINS",
        label,
        "AD MOVE SHIFT RUN X DASH SPACE JUMP W UP S DOWN SS DROP P PAUSE",
        "LIVE / 30 HZ",
        "PAUSED      ",
        "F1-F4 F7-F11  F5 MAP F6 ZOOM G ARMORY",
    ] {
        let start = data.len();
        for byte in text.bytes() {
            let glyph = GLYPHS.iter().find(|g| g.0 == byte).expect("HUD glyph").1;
            data.extend(glyph.map(u32::from));
            data.push(0);
        }
        data.resize(start + 64 * 6, 0);
    }
    // Runtime object positions follow the tiles and six rows of glyphs.
    debug_assert_eq!(data.len(), OBJECT_OFFSET);
    data.resize(COMBAT_OFFSET + COMBAT_SIZE, 0);
    data
}
pub const OBJECT_OFFSET: usize = 1200 + 6 * 384;
pub const LIGHTS_OFFSET: usize = OBJECT_OFFSET + 1 + 32 * 4;
pub const MAX_LIGHTS: usize = 24;

pub const PANEL_OFFSET: usize = LIGHTS_OFFSET + 1 + MAX_LIGHTS * 6;
const PANEL_SIZE: usize = 1 + 384 * (3 + crate::inventory::PAGE);
pub const MAX_ENEMIES: usize = 8;
pub const MAX_BULLETS: usize = 16;
pub const MAX_FX: usize = 16;
pub const MAX_PARTICLES: usize = 48;
pub const MAX_DECALS: usize = 48;
pub const MAX_DMG_NUMS: usize = 12;
pub const COMBAT_OFFSET: usize = PANEL_OFFSET + PANEL_SIZE;
pub const COMBAT_SIZE: usize = 1
    + MAX_ENEMIES * 6
    + 1
    + MAX_BULLETS * 5
    + 1
    + MAX_FX * 4
    + 4
    + 8
    + 1
    + MAX_PARTICLES * 5
    + 1
    + MAX_DECALS * 4
    + 1
    + MAX_DMG_NUMS * 4;
pub fn panel_data(lines: &[String]) -> Vec<u32> {
    let mut data = vec![0; PANEL_SIZE];
    data[0] = lines.len() as u32;
    for (row, line) in data[1..].chunks_mut(384).zip(lines) {
        for (cell, ch) in row.chunks_mut(6).zip(line.bytes().take(32)) {
            let byte = ch.to_ascii_uppercase();
            let bits = GLYPHS.iter().find(|g| g.0 == byte).map_or([64; 5], |g| g.1);
            cell[..5].copy_from_slice(&bits.map(u32::from));
        }
    }
    data
}
