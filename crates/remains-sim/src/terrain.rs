use super::{Body, CELL, Grid, HEIGHT, Input, Point, Support, WIDTH, Water, blocked};

// The centre of the feet determines contact, not the leading edge of the box.
pub(super) fn slope_near(grid: &Grid, pos: Point, lo: f64, hi: f64) -> Option<f64> {
    let col = (pos.x / CELL) as usize;
    let first = (lo / CELL).floor() as usize;
    let last = ((hi / CELL).floor() as usize).min(HEIGHT - 1);
    (first..=last).find_map(|row| {
        let y = grid.at(col, row).slope_y(col, row, pos.x)?;
        (lo <= y && y <= hi).then_some(y)
    })
}

impl Body {
    // Unit.checkWater runs after movement. Forces see this state on the next tick.
    // @as3 partial fe.unit.Unit.checkWater | Two immersion probes. Oxygen and hazards pending.
    pub(super) fn check_water(&mut self, grid: &Grid) {
        let wet = |fraction: f64| {
            grid.sample(self.pos.x, self.pos.y - self.height * fraction)
                .is_some_and(|t| t.water)
        };
        self.water = if wet(0.75) {
            if self.support != Support::Ladder {
                self.support = Support::Air;
            }
            if !blocked(self.stats.width / 2., grid, self.pos, self.stats.height) {
                self.height = self.stats.height;
            }
            Water::Swimming
        } else if self.height > CELL && wet(0.25) {
            Water::Wading
        } else {
            Water::Dry
        };
    }

    pub(super) fn follow_slope(&mut self, grid: &Grid, last_x: f64) -> bool {
        if self.support == Support::Air
            || self.speed.y < 0.
            || self.pass_shelf
            || self.height == self.stats.height / 2.
        {
            return false;
        }
        // A 45-degree incline moves the support by at most the distance travelled.
        let dx = self.pos.x - last_x;
        let reach = dx.abs() + 1e-7;
        if self.support == Support::Slope {
            // Unit.run advances along the old diagonal before checking its end.
            let slope = grid.sample(last_x, self.pos.y).map_or(0, |t| t.slope);
            if slope != 0 {
                let next = Point {
                    x: self.pos.x,
                    y: self.pos.y - dx * f64::from(slope),
                };
                if blocked(self.stats.width / 2., grid, next, self.height) {
                    self.pos.x = last_x;
                    self.support = Support::Shelf;
                } else {
                    self.pos = next;
                    self.speed.y = 0.;
                    if grid.sample(next.x, next.y).is_none_or(|t| t.slope == 0) {
                        self.support = Support::Shelf;
                    }
                }
                return true;
            }
        }
        if !self.up {
            return false;
        }
        if let Some(y) = slope_near(grid, self.pos, self.pos.y - reach, self.pos.y + reach)
            && !blocked(
                self.stats.width / 2.,
                grid,
                Point { y, ..self.pos },
                self.height,
            )
        {
            self.pos.y = y;
            self.speed.y = 0.;
            self.support = Support::Slope;
            return true;
        }
        false
    }

    // @as3 partial fe.unit.Unit.checkStairs fe.unit.UnitPlayer.control | Ladder alignment, ascent, descent and release.
    pub(super) fn climb(&mut self, grid: &Grid, input: Input) -> bool {
        let attached = self.support == Support::Ladder;
        if attached && input.jump && !input.up {
            self.support = Support::Air;
            self.jump_left = if input.horizontal != 0 { 8 } else { 0 };
            self.speed.x = self.stats.accel * f64::from(input.horizontal);
            self.speed.y = 1.;
            return false;
        }
        if !input.up && !input.down {
            return attached;
        }
        if !attached
            && input.down
            && (input.jump
                || self.water != Water::Dry
                || !matches!(self.support, Support::Solid | Support::Shelf))
        {
            return false;
        }
        let y = self.pos.y + if input.down { 2. } else { -1. };
        // Unit.checkStairs probes the centre. UnitPlayer retries beside
        // the feet only when descending through a shelf.
        let offsets: &[f64] = if input.down && self.support == Support::Shelf {
            &[0., -20., 20.]
        } else {
            &[0.]
        };
        for &offset in offsets {
            let x = self.pos.x + offset;
            let Some(tile) = grid.sample(x, y) else {
                continue;
            };
            if tile.stair == 0 || tile.phis != 0 {
                continue;
            }
            let left = (x / CELL).floor() * CELL;
            let x = if tile.stair < 0 {
                left + self.stats.width / 2.
            } else {
                left + CELL - self.stats.width / 2.
            };
            if !(self.stats.width / 2.0..=WIDTH as f64 * CELL - self.stats.width / 2.).contains(&x)
                || blocked(
                    self.stats.width / 2.,
                    grid,
                    Point { x, ..self.pos },
                    self.stats.height,
                )
            {
                continue;
            }
            if !attached && (x - self.pos.x).abs() > self.stats.width / 2. + CELL / 2. {
                continue;
            }
            // Avoid dragging the body through a wall during the snap.
            if blocked(
                self.stats.width / 2.,
                grid,
                Point {
                    x: (self.pos.x + x) * 0.5,
                    ..self.pos
                },
                self.stats.height,
            ) {
                continue;
            }
            self.pos.x = x;
            self.ladder_side = tile.stair;
            self.speed.x = 0.;
            self.height = self.stats.height;
            self.walk = 0;
            self.jump_left = 0;
            self.drop_top = None;
            self.pass_shelf = true;
            self.support = Support::Ladder;
            self.speed.y = if input.down {
                self.pers.walk(self.stats) * 0.75 * if attached { 1.5 } else { 1. }
            } else {
                -self.pers.walk(self.stats) * 0.75
            };
            return true;
        }
        if attached {
            self.support = Support::Air;
            self.speed.y = 0.;
        }
        false
    }

    pub(super) fn move_ladder(&mut self, grid: &Grid) {
        let dy = self.speed.y;
        if dy == 0. {
            return;
        }
        self.move_y(grid, dy);
        // Detach on the next control tick, once the feet have cleared the rail.
        if self.support != Support::Solid
            && (dy < 0.
                || grid
                    .sample(self.pos.x, self.pos.y - 0.001)
                    .is_some_and(|t| t.stair != 0))
        {
            self.support = Support::Ladder;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Input, WIDTH, World};

    #[test]
    fn water_is_measured_after_motion_and_changes_next_tick() {
        let mut grid = Grid::default();
        for tile in &mut grid.0[8 * WIDTH..] {
            tile.water = true;
        }
        let mut w = World::at(Point { x: 220., y: 371. });
        w.tick(&grid, Input::default());
        assert_eq!(w.water(), Water::Wading);
        w.tick(&grid, Input::default());
        assert_eq!(w.water(), Water::Swimming);
        assert_eq!(w.body.speed.y, 2.);
        w.tick(
            &grid,
            Input {
                up: true,
                ..Default::default()
            },
        );
        assert!((w.body.speed.y - 0.65).abs() < 1e-8);
    }

    #[test]
    fn mirrored_ladder_and_release() {
        let mut g = Grid::default();
        for row in 5..10 {
            g.0[row * WIDTH + 6].stair = -1;
        }
        let mut w = World::at(Point { x: 260., y: 350. });
        w.tick(
            &g,
            Input {
                up: true,
                ..Default::default()
            },
        );
        assert_eq!(w.support(), Support::Ladder);
        assert_eq!(w.sample(1.).x, 265.);
        w.tick(
            &g,
            Input {
                jump: true,
                horizontal: -1,
                ..Default::default()
            },
        );
        assert_eq!(w.support(), Support::Air);
        assert!(w.sample(1.).x < 265. && w.sample(1.).y < 344.75);
    }

    #[test]
    fn land_on_either_incline_and_drop_through() {
        for (sign, y) in [(1, 350.), (-1, 330.)] {
            let mut g = Grid::default();
            g.0[8 * WIDTH + 5].slope = sign;
            let mut w = World::at(Point { x: 210., y: 280. });
            for _ in 0..18 {
                w.tick(&g, Input::default());
            }
            assert_eq!(w.support(), Support::Slope);
            assert_eq!(w.sample(1.).y, y);
            w.tick(
                &g,
                Input {
                    down: true,
                    jump: true,
                    ..Default::default()
                },
            );
            for _ in 0..6 {
                w.tick(&g, Input::default());
            }
            assert!(w.sample(1.).y > y + 10.);
        }
    }
}
