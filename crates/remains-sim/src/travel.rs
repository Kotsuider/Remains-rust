//! Static room exits, following Land.gotoLoc and Location.collisionUnit.
use super::{Body, CELL, HEIGHT, Input, Point, Support, WIDTH, World};
use remains_data::{Coord, Grid, Land};

#[derive(Clone, Copy)]
pub(super) enum Side {
    Left,
    Right,
    Up,
    Down,
}

pub(super) struct Exit {
    side: Side,
    origin: Point,
    speed: Point,
    climbing: bool,
}

impl Body {
    pub(super) fn request_exit(&mut self, side: Side) {
        self.exit.get_or_insert(Exit {
            side,
            origin: self.pos,
            speed: self.speed,
            climbing: self.support == Support::Ladder,
        });
    }
}

impl Exit {
    fn destination(&self, (x, y): Coord, half_width: f64, height: f64) -> Option<(Coord, Point)> {
        let (px, py) = (self.origin.x, self.origin.y);
        Some(match self.side {
            Side::Left => (
                (x.checked_sub(1)?, y),
                Point {
                    x: WIDTH as f64 * CELL - half_width - 9.,
                    y: py - 1.,
                },
            ),
            Side::Right => (
                (x.checked_add(1)?, y),
                Point {
                    x: half_width + 9.,
                    y: py - 1.,
                },
            ),
            Side::Down => (
                (x, y.checked_add(1)?),
                Point {
                    x: px,
                    y: height + 10.,
                },
            ),
            Side::Up => (
                (x, y.checked_sub(1)?),
                Point {
                    x: px,
                    y: HEIGHT as f64 * CELL - 10.,
                },
            ),
        })
    }
}

// The original probes the destination with a box four pixels narrower than the body.
// It tests the entire physical cell, even for a partial tile.
// @as3 partial fe.loc.Location.collisionUnit | Destination probe for static exits only.
fn entry_clear(half_width: f64, grid: &Grid, p: Point, height: f64) -> bool {
    let radius = half_width - 2.;
    let left = ((p.x - radius) / CELL).floor() as usize;
    let right = ((p.x + radius) / CELL).floor() as usize;
    let top = ((p.y - height) / CELL).floor() as usize;
    let bottom = (p.y / CELL).floor() as usize;
    (left..=right.min(WIDTH - 1))
        .all(|x| (top..=bottom.min(HEIGHT - 1)).all(|y| grid.at(x, y).phis == 0))
}

impl World {
    /// Advance one tick. A missing or blocked neighbour keeps the original edge solid.
    // @as3 partial fe.loc.Land.gotoLoc fe.unit.Unit.outLoc fe.unit.UnitPlayer.outLoc | Open XY exits only. Doors and scripted restrictions pending.
    pub fn tick_land(&mut self, land: &Land, current: &mut Coord, input: Input) -> bool {
        let Some(room) = land.get(current) else {
            return false;
        };
        self.tick(&room.grid, input);
        let Some(exit) = self.body.exit.take() else {
            return false;
        };
        let Some((key, pos)) =
            exit.destination(*current, self.body.stats.width / 2., self.body.height)
        else {
            return false;
        };
        let Some(target) = land.get(&key) else {
            return false;
        };
        let grid = &target.grid;
        if !entry_clear(self.body.stats.width / 2., grid, pos, self.body.height) {
            return false;
        }
        let b = &mut self.body;
        b.pos = pos;
        b.platform = None;
        b.carry = Point::default();
        b.speed = exit.speed;
        b.support = Support::Air;
        b.pass_shelf = false;
        b.drop_top = None;
        if exit.climbing && matches!(exit.side, Side::Up | Side::Down) {
            for dx in [0., -CELL, CELL] {
                if grid
                    .sample(pos.x + dx, pos.y - 1.)
                    .is_some_and(|t| t.stair != 0 && t.phis == 0)
                    && entry_clear(
                        b.stats.width / 2.,
                        grid,
                        Point {
                            x: pos.x + dx,
                            ..pos
                        },
                        b.height,
                    )
                {
                    b.pos.x += dx;
                    b.support = Support::Ladder;
                    break;
                }
            }
        }
        if matches!(exit.side, Side::Up) && b.support != Support::Ladder {
            b.speed.y = -super::JUMP_SPEED;
            b.speed.x = if b.walk < 0 {
                -b.stats.speed
            } else {
                b.stats.speed
            };
        }
        b.check_water(grid);
        self.prev = b.pos;
        *current = key;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use remains_data::Room;

    fn rooms() -> Land {
        [(0, 0), (1, 0), (0, 1)]
            .into_iter()
            .map(|key| {
                (
                    key,
                    Room {
                        name: format!("{key:?}"),
                        grid: Grid::default(),
                    },
                )
            })
            .collect()
    }

    #[test]
    fn no_teleport_into_a_wall_or_missing_room() {
        let mut land = rooms();
        let mut key = (0, 0);
        land.get_mut(&(1, 0)).unwrap().grid.0[6 * WIDTH].phis = 1;
        for (x, horizontal) in [(1895., 1), (25., -1)] {
            let mut w = World::at(Point { x, y: 300. });
            assert!(!w.tick_land(
                &land,
                &mut key,
                Input {
                    horizontal,
                    ..Default::default()
                }
            ));
            assert_eq!(key, (0, 0));
            assert_eq!(w.sample(1.).x, x);
        }
    }

    #[test]
    fn vertical_entries_use_height_and_reset_interpolation() {
        let land = rooms();
        let mut key = (0, 0);
        let mut w = World::at(Point { x: 200., y: 999. });
        w.body.speed.y = 18.;
        assert!(w.tick_land(&land, &mut key, Input::default()));
        assert_eq!(key, (0, 1));
        assert_eq!(w.sample(0.), Point { x: 200., y: 80. });
        assert_eq!(w.sample(1.), w.sample(0.));
        w.body.speed.y = -15.;
        assert!(w.tick_land(&land, &mut key, Input::default()));
        assert_eq!(key, (0, 0));
        assert_eq!(w.sample(0.).y, 990.);
    }
}
