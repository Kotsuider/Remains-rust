//! Fog-of-war visibility raycasting matching `Location.lighting`, `Location.lighting2`,
//! `Tile.updVisi`, and `Grafon.setLight` (`49x28` bilinear alpha map).

use remains_data::{CELL, Grid, HEIGHT, WIDTH};

/// Width of the `Grafon.lightBmp` alpha texture (`spaceX + 1`).
pub const LIGHT_WIDTH: usize = WIDTH + 1;
/// Height of the `Grafon.lightBmp` alpha texture (`spaceY + 3`).
pub const LIGHT_HEIGHT: usize = HEIGHT + 3;

const DEFAULT_DIST_INNER: f64 = 300.0;
const DEFAULT_DIST_OUTER: f64 = 1000.0;
const FADE_IN_STEP: f64 = 0.1;
const FADE_OUT_STEP: f64 = 0.025;
const HYSTERESIS: f64 = 0.01;

/// Per-room visibility map storing smooth (`visi`) and target (`t_visi`) light levels
/// plus the packed `49x28` `R8Unorm` darkness alpha texture (`0` = lit, `255` = black).
#[derive(Clone)]
pub struct LightMap {
    visi: Box<[f64; WIDTH * HEIGHT]>,
    target: Box<[f64; WIDTH * HEIGHT]>,
    alpha: Box<[u8; LIGHT_WIDTH * LIGHT_HEIGHT]>,
    dirty: bool,
    black: bool,
}

impl Default for LightMap {
    fn default() -> Self {
        Self::new(true)
    }
}

impl LightMap {
    /// Create a new visibility map (`black = true` starts fully darkened).
    pub fn new(black: bool) -> Self {
        let initial = if black { 0.0 } else { 1.0 };
        let mut map = Self {
            visi: Box::new([initial; WIDTH * HEIGHT]),
            target: Box::new([initial; WIDTH * HEIGHT]),
            alpha: Box::new([255; LIGHT_WIDTH * LIGHT_HEIGHT]),
            dirty: true,
            black,
        };
        map.rebuild_alpha();
        map
    }

    /// Return the current darkness alpha bytes (`LIGHT_WIDTH * LIGHT_HEIGHT`).
    #[inline]
    pub fn pixels(&self) -> &[u8] {
        &self.alpha[..]
    }

    /// Return whether `pixels()` changed since the last `take_dirty()`.
    #[inline]
    pub fn take_dirty(&mut self) -> bool {
        std::mem::take(&mut self.dirty)
    }

    /// Return the smoothed visibility `[0.0, 1.0]` at cell `(col, row)`.
    #[inline]
    pub fn visibility(&self, col: usize, row: usize) -> f64 {
        self.visi[row * WIDTH + col]
    }

    /// Cast visibility from `(origin_x, origin_y)` using default radii (`300`, `1000`).
    // @as3 ported fe.loc.Location.lighting | Grid-based raycast fog-of-war using tile opacity and water attenuation.
    pub fn cast(&mut self, grid: &Grid, origin_x: f64, origin_y: f64) {
        self.cast_with_radii(
            grid,
            origin_x,
            origin_y,
            DEFAULT_DIST_INNER,
            DEFAULT_DIST_OUTER,
        );
    }

    /// Cast visibility from `(origin_x, origin_y)` with explicit inner/outer falloff radii.
    pub fn cast_with_radii(
        &mut self,
        grid: &Grid,
        origin_x: f64,
        origin_y: f64,
        inner: f64,
        outer: f64,
    ) {
        if !self.black {
            return;
        }
        let ret_dark = grid.1.ret_dark;
        let opac_water = grid.1.water_opacity;
        let outer_sq = outer * outer;
        let span = outer - inner;

        for col in 0..WIDTH {
            let tile_x = col as f64 * CELL;
            for row in 0..HEIGHT {
                let idx = row * WIDTH + col;
                let cur = self.visi[idx];
                if !ret_dark && cur >= 1.0 {
                    continue;
                }
                let dx = tile_x - origin_x;
                let mut dy = row as f64 * CELL - origin_y;
                let dist_sq = dx * dx + dy * dy;
                if dist_sq >= outer_sq {
                    if ret_dark && self.target[idx] > 0.0 {
                        self.target[idx] = (self.target[idx] - FADE_OUT_STEP).max(0.0);
                        self.step_cell(col, row, idx);
                    }
                    continue;
                }

                let dist = dist_sq.sqrt();
                let mut light = if dist <= inner || span <= 0.0 {
                    1.0
                } else {
                    (outer - dist) / span
                };

                // Match Location.as:3139-3188 stepping along the dominant axis.
                if dx.abs() == dy.abs() {
                    dy += 1.0;
                }
                let (step_x, step_y, steps) = if dx.abs() >= dy.abs() {
                    let sx = if dx > 0.0 { CELL } else { -CELL };
                    let sy = if dx > 0.0 {
                        dy / dx * CELL
                    } else {
                        -dy / dx * CELL
                    };
                    (sx, sy, (dx / sx) as i32)
                } else {
                    let sy = if dy > 0.0 { CELL } else { -CELL };
                    let sx = if dy > 0.0 {
                        dx / dy * CELL
                    } else {
                        -dx / dy * CELL
                    };
                    (sx, sy, (dy / sy) as i32)
                };

                for s in 1..=steps {
                    let sx = origin_x + s as f64 * step_x;
                    let sy = origin_y + s as f64 * step_y;
                    let mut opac = grid.sample(sx, sy).map_or(1.0, |t| {
                        let base = t.opacity();
                        if opac_water > 0.0 && t.water && opac_water > base {
                            opac_water
                        } else {
                            base
                        }
                    });
                    if opac > 0.0 {
                        // A cell blocking the final step still receives partial edge illumination
                        // only when the step stops before it; otherwise subtract its opacity.
                        if s == steps && grid.at(col, row).opacity() > 0.0 {
                            opac = 0.0;
                        }
                        light -= opac;
                        if light <= 0.0 {
                            light = 0.0;
                            break;
                        }
                    }
                }

                let target = light.min(1.0);
                if target > cur + HYSTERESIS {
                    self.target[idx] = target;
                    self.step_cell(col, row, idx);
                } else if ret_dark && target < cur - HYSTERESIS {
                    self.target[idx] = (self.target[idx] - FADE_OUT_STEP).max(target);
                    self.step_cell(col, row, idx);
                }
            }
        }
    }

    /// Advance smooth visibility transitions (`Location.lighting2` + `Tile.updVisi`).
    pub fn step_fade(&mut self) {
        if !self.black {
            return;
        }
        for col in 0..WIDTH {
            for row in 0..HEIGHT {
                let idx = row * WIDTH + col;
                if self.visi[idx] != self.target[idx] {
                    self.step_cell(col, row, idx);
                }
            }
        }
    }

    /// Reveal immediately around the player's eye position on room entry.
    pub fn reveal_instant(&mut self, grid: &Grid, eye_x: f64, eye_y: f64) {
        self.cast(grid, eye_x, eye_y);
        if self.black {
            self.visi.copy_from_slice(&self.target[..]);
            self.rebuild_alpha();
        }
    }

    /// Cast visibility for a list of static world light sources (`Location.lightAll`).
    // @as3 ported fe.loc.Location.lightAll | Illuminate around each light-emitting room object.
    pub fn light_sources(&mut self, grid: &Grid, sources: &[(f64, f64)]) {
        for &(x, y) in sources {
            self.cast(grid, x - 10.0, y);
            self.cast(grid, x, y);
            self.cast(grid, x + 10.0, y);
        }
    }

    #[inline]
    fn step_cell(&mut self, col: usize, row: usize, idx: usize) {
        // Match Tile.updVisi(): ease upward by 0.1 and snap down immediately if target fell.
        let mut next = self.visi[idx] + FADE_IN_STEP;
        let target = self.target[idx];
        if next > target {
            next = target;
        }
        self.visi[idx] = next;
        let a = alpha_for_visibility(next);
        let px_idx = (row + 1) * LIGHT_WIDTH + col;
        if self.alpha[px_idx] != a {
            self.alpha[px_idx] = a;
            self.dirty = true;
        }
    }

    fn rebuild_alpha(&mut self) {
        self.alpha.fill(if self.black { 255 } else { 0 });
        for row in 0..HEIGHT {
            for col in 0..WIDTH {
                let v = self.visi[row * WIDTH + col];
                self.alpha[(row + 1) * LIGHT_WIDTH + col] = alpha_for_visibility(v);
            }
        }
        self.dirty = true;
    }
}

/// Convert tile visibility `[0.0, 1.0]` to the `Grafon.setLight` darkness alpha byte.
#[inline]
pub fn alpha_for_visibility(visi: f64) -> u8 {
    ((1.0 - visi) * 255.0).floor().clamp(0.0, 255.0) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solid_wall_blocks_raycast_and_open_room_fades_smoothly() {
        let mut grid = Grid::default();
        // Vertical opaque wall at column 10.
        for row in 0..HEIGHT {
            grid.0[row * WIDTH + 10].phis = 1;
        }
        let mut map = LightMap::new(true);
        map.cast(&grid, 5.0 * CELL, 10.0 * CELL);
        assert!(map.visibility(5, 10) > 0.0);
        // After stepping fade, lit side reaches 1.0 while far side of wall stays 0.0.
        for _ in 0..12 {
            map.step_fade();
        }
        assert_eq!(map.visibility(5, 10), 1.0);
        assert_eq!(map.visibility(10, 10), 1.0);
        assert_eq!(map.visibility(14, 10), 0.0);
        assert_eq!(alpha_for_visibility(1.0), 0);
        assert_eq!(alpha_for_visibility(0.0), 255);
        assert_eq!(alpha_for_visibility(0.25), 191);
    }

    #[test]
    fn noblack_room_stays_fully_lit() {
        let grid = Grid::default();
        let mut map = LightMap::new(false);
        map.reveal_instant(&grid, 200.0, 200.0);
        assert_eq!(map.pixels()[LIGHT_WIDTH + 5], 0);
        assert_eq!(map.visibility(5, 0), 1.0);
    }
}
