//! Deterministic stepping, independent of windowing and wall-clock time.
mod terrain;
mod travel;
use std::time::Duration;
use terrain::slope_near;
use travel::{Exit, Side};

pub const HZ: u32 = 30;
const SECOND: u128 = 1_000_000_000;
const MAX_STALL: Duration = Duration::from_millis(250);

#[derive(Default)]
pub struct Clock {
    // Nanoseconds multiplied by HZ. No rounding of 1/30 to whole nanoseconds.
    phase: u128,
}

impl Clock {
    pub fn advance(&mut self, elapsed: Duration) -> u32 {
        self.phase += elapsed.min(MAX_STALL).as_nanos() * HZ as u128;
        let ticks = self.phase / SECOND;
        self.phase %= SECOND;
        ticks as u32
    }

    pub fn alpha(&self) -> f64 {
        self.phase as f64 / SECOND as f64
    }
}

#[derive(Clone, Copy, Default)]
pub struct Input {
    pub horizontal: i8,
    pub run: bool,
    pub up: bool,
    pub jump: bool,
    pub down: bool,
    pub reset: bool,
}

use remains_data::{CELL, Grid, HEIGHT, WIDTH};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

const START: Point = Point { x: 220., y: 300. };
pub const HALF_WIDTH: f64 = 25.;
const STANDING: f64 = 70.;
const CROUCH: f64 = 35.;
const SPEED: f64 = 7.;
const ACCEL: f64 = 3.5;

#[derive(Default, Copy, Clone, Debug, PartialEq, Eq)]
pub enum Support {
    #[default]
    Air,
    Solid,
    Shelf,
    Slope,
    Ladder,
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Water {
    #[default]
    Dry,
    Wading,
    Swimming,
}

pub struct World {
    start: Point,
    pub ticks: u64,
    body: Body,
    prev: Point,
}

struct Body {
    pos: Point,
    speed: Point,
    height: f64,
    support: Support,
    water: Water,
    walk: i8,
    ladder_side: i8,
    climbing_input: bool,
    running: bool,
    walk_ticks: u8,
    jump_left: u8,
    pass_shelf: bool,
    drop_top: Option<f64>,
    exit: Option<Exit>,
}

impl Default for Body {
    fn default() -> Self {
        Self {
            pos: START,
            speed: Point::default(),
            height: STANDING,
            support: Support::Air,
            water: Water::Dry,
            walk: 0,
            ladder_side: 0,
            climbing_input: false,
            running: false,
            walk_ticks: 0,
            jump_left: 0,
            pass_shelf: false,
            drop_top: None,
            exit: None,
        }
    }
}

impl Default for World {
    fn default() -> Self {
        Self::at(START)
    }
}
impl World {
    pub fn at(start: Point) -> Self {
        Self {
            start,
            body: Body {
                pos: start,
                ..Default::default()
            },
            prev: start,
            ticks: 0,
        }
    }
    pub fn water(&self) -> Water {
        self.body.water
    }
    // @as3 partial fe.World.step fe.unit.Unit.step | Fixed player tick only, no entity scheduling or effects.
    pub fn tick(&mut self, grid: &Grid, input: Input) {
        self.ticks += 1;
        if input.reset {
            self.body = Body {
                pos: self.start,
                ..Default::default()
            };
            self.prev = self.start;
            return;
        }
        self.prev = self.body.pos;
        self.body.exit = None;
        self.body.forces();
        self.body.control(grid, input);
        self.body.run(grid);
        self.body.check_water(grid);
        if self.body.support != Support::Air && !input.jump {
            self.body.jump_left = 8;
        }
    }
    pub fn running(&self) -> bool {
        self.body.running
    }
    pub fn ladder_side(&self) -> i8 {
        self.body.ladder_side
    }
    pub fn velocity(&self) -> Point {
        self.body.speed
    }
    pub fn displacement(&self) -> Point {
        Point {
            x: self.body.pos.x - self.prev.x,
            y: self.body.pos.y - self.prev.y,
        }
    }
    pub fn height(&self) -> f64 {
        self.body.height
    }
    pub fn support(&self) -> Support {
        self.body.support
    }
    pub fn sample(&self, alpha: f64) -> Point {
        let prev = self.prev;
        Point {
            x: prev.x + (self.body.pos.x - prev.x) * alpha,
            y: prev.y + (self.body.pos.y - prev.y) * alpha,
        }
    }
}

fn subdivisions(v: Point) -> u32 {
    (v.x.abs().max(v.y.abs()) / 9.).floor() as u32 + 1
}

// Unit coordinates use the centre of the bottom edge. Visit only the nearby
// cells, keeping the original strict inequalities at all four boundaries.
fn overlaps(grid: &Grid, p: Point, h: f64, mut hit: impl FnMut(usize, usize, f64, bool)) {
    let left = p.x - HALF_WIDTH;
    let right = p.x + HALF_WIDTH;
    let head = p.y - h;
    for x in (left / CELL).floor() as usize..=((right / CELL).floor() as usize).min(WIDTH - 1) {
        if right <= x as f64 * CELL || left >= (x + 1) as f64 * CELL {
            continue;
        }
        for y in (head / CELL).floor() as usize..=((p.y / CELL).floor() as usize).min(HEIGHT - 1) {
            let tile = grid.at(x, y);
            if tile.phis == 0 && !tile.shelf {
                continue;
            }
            let top = tile.top(y);
            if p.y > top && head < ((y + 1) as f64) * CELL {
                hit(x, y, top, tile.phis != 0);
            }
        }
    }
}

// @as3 partial fe.unit.Unit.collisionAll fe.unit.Unit.collisionTile | Solid geometry only, no interactive objects.
fn blocked(grid: &Grid, p: Point, h: f64) -> bool {
    let mut result = p.y < h;
    overlaps(grid, p, h, |_, _, _, solid| result |= solid);
    result
}

impl Body {
    // @as3 partial fe.unit.Unit.forces fe.unit.UnitPlayer.forces | Gravity, drag and water. External forces and perks pending.
    fn forces(&mut self) {
        if self.support == Support::Ladder {
            self.speed.y = 0.;
            self.speed.x *= 0.8;
            return;
        }
        if self.water == Water::Wading {
            self.speed.x *= 0.5;
        }
        if self.water == Water::Swimming {
            self.speed.y = (self.speed.y + 1.) * 0.8;
        } else if self.speed.y < 20. {
            self.speed.y += 1.;
        }
        let brake = if self.support == Support::Air {
            0.2
        } else if self.height == CROUCH {
            0.8
        } else {
            2.
        };
        let limit = if self.running {
            SPEED * 2.
        } else if self.support == Support::Slope || self.water == Water::Swimming {
            SPEED * 0.75
        } else if self.height == CROUCH {
            SPEED * 0.5
        } else {
            SPEED
        };
        let vx = self.speed.x;
        if self.walk == 0 {
            self.speed.x = vx.signum() * (vx.abs() - brake).max(0.);
        } else if vx * f64::from(self.walk) > limit {
            self.speed.x -= f64::from(self.walk) * brake;
        }
    }

    // @as3 partial fe.unit.UnitPlayer.control fe.unit.Unit.sit fe.unit.UnitPlayer.sit fe.unit.Unit.unsit | Movement, sprint and clearance. No dash, flight or stat modifiers.
    fn control(&mut self, grid: &Grid, mut input: Input) {
        self.running = false;
        if !input.up {
            self.climbing_input = false;
        }
        if input.up && self.climbing_input {
            input.jump = false;
        }
        if self.climb(grid, input) {
            self.climbing_input = input.up;
            self.walk_ticks = 0;
            return;
        }
        let grounded = self.support != Support::Air;
        let swimming = self.water == Water::Swimming;
        if input.down
            && grounded
            && !input.jump
            && self.support != Support::Slope
            && self.water == Water::Dry
        {
            self.height = CROUCH;
        } else if (!input.down || input.jump) && !blocked(grid, self.pos, STANDING) {
            self.height = STANDING;
        }
        // UnitPlayer.control counts continuous horizontal input even before Shift.
        // Stamina drain is restricted to combat in UnitPlayer.actions.
        let moving = input.horizontal != 0;
        let winding_up = input.run && self.walk_ticks < 4;
        self.walk_ticks = if moving {
            self.walk_ticks.saturating_add(1)
        } else {
            0
        };
        self.running = input.run
            && moving
            && grounded
            && self.height == STANDING
            && self.support != Support::Slope
            && !swimming
            && !winding_up;
        let speed = if self.running {
            SPEED * 2.
        } else if swimming || self.support == Support::Slope {
            SPEED * 0.75
        } else if self.height == CROUCH && grounded {
            SPEED * 0.5
        } else {
            SPEED
        };
        let accel = if swimming {
            ACCEL * 0.3
        } else if grounded {
            ACCEL
        } else {
            ACCEL * 0.1
        };
        let dir = f64::from(input.horizontal);
        if !winding_up && dir != 0. && self.speed.x * dir < speed {
            self.speed.x = dir * (self.speed.x * dir + accel).min(speed);
        }
        self.walk = input.horizontal;
        if swimming {
            self.jump_left = 0;
            self.pass_shelf = true;
            if input.up || input.jump {
                self.speed.y -= ACCEL * 0.5;
            }
            if input.down {
                self.speed.y += ACCEL * 0.25;
            }
            return;
        }
        if !input.jump {
            self.jump_left = 0;
        }
        if matches!(self.support, Support::Shelf | Support::Slope) && input.down && input.jump {
            self.drop_top = Some(self.pos.y);
            self.jump_left = 0;
        } else if input.jump && self.jump_left > 0 && self.height == STANDING {
            self.speed.y = -15.;
            self.jump_left -= 1;
            self.support = Support::Air;
        }
        if self.drop_top.is_some_and(|top| self.pos.y > top + 4.) {
            self.drop_top = None;
        }
        self.pass_shelf = self.drop_top.is_some() || (input.down && !grounded);
    }

    // @as3 partial fe.unit.Unit.run | Substeps and axis resolution for the player.
    fn run(&mut self, grid: &Grid) {
        if self.support == Support::Ladder {
            self.move_ladder(grid);
            return;
        }
        let count = subdivisions(self.speed);
        for _ in 0..count {
            let dx = self.speed.x / f64::from(count);
            let last_x = self.pos.x;
            if dx != 0. {
                self.move_x(grid, dx);
            }
            if self.follow_slope(grid, (self.pos.x - last_x).abs()) {
                continue;
            }
            let dy = self.speed.y / f64::from(count);
            if dy != 0. {
                self.move_y(grid, dy);
            }
        }
        if self.support != Support::Air && self.speed.y == 0. {
            self.drop_top = None;
        }
    }

    fn move_x(&mut self, grid: &Grid, dx: f64) {
        let mut next = Point {
            x: self.pos.x + dx,
            ..self.pos
        };
        if next.x < HALF_WIDTH {
            self.request_exit(Side::Left);
        } else if next.x >= WIDTH as f64 * CELL - HALF_WIDTH {
            self.request_exit(Side::Right);
        }
        let mut x = next.x.clamp(HALF_WIDTH, WIDTH as f64 * CELL - HALF_WIDTH);
        let mut highest = next.y;
        overlaps(grid, next, self.height, |col, _, top, solid| {
            if !solid {
                return;
            }
            highest = highest.min(top);
            if dx > 0. {
                x = x.min(col as f64 * CELL - HALF_WIDTH);
            } else {
                x = x.max((col + 1) as f64 * CELL + HALF_WIDTH);
            }
        });
        let tolerance = if self.support == Support::Air {
            4.
        } else {
            20.
        };
        if highest < next.y
            && next.y - highest <= tolerance
            && !blocked(
                grid,
                Point {
                    x: next.x + 20. * dx.signum(),
                    y: highest,
                },
                self.height,
            )
            && !blocked(
                grid,
                Point {
                    x: next.x,
                    y: highest,
                },
                self.height,
            )
        {
            next.y = highest;
        } else if x != next.x {
            next.x = x;
            self.speed.x = 0.;
        }
        self.pos = next;
    }

    fn move_y(&mut self, grid: &Grid, dy: f64) {
        let next = Point {
            y: self.pos.y + dy,
            ..self.pos
        };
        if next.y < self.height {
            self.request_exit(Side::Up);
        } else if next.y > HEIGHT as f64 * CELL {
            self.request_exit(Side::Down);
        }
        let mut y = next.y.clamp(self.height, HEIGHT as f64 * CELL);
        let mut support = if next.y > y {
            Support::Solid
        } else {
            Support::Air
        };
        let shelf_tolerance = if self.support == Support::Slope {
            SPEED
        } else {
            4.
        };
        overlaps(grid, next, self.height, |_, row, top, solid| {
            if dy < 0. {
                if solid {
                    y = y.max((row + 1) as f64 * CELL + self.height);
                }
            } else if (solid || (!self.pass_shelf && self.pos.y <= top + shelf_tolerance))
                && (top < y || (top == y && solid))
            {
                y = top;
                support = if solid {
                    Support::Solid
                } else {
                    Support::Shelf
                };
            }
        });
        if dy > 0.
            && support == Support::Air
            && !self.pass_shelf
            && let Some(top) = slope_near(grid, self.pos, self.pos.y - 4., y)
            && top < y
            && !blocked(grid, Point { y: top, ..self.pos }, self.height)
        {
            y = top;
            support = Support::Slope;
        }
        self.support = support;
        if next.y != y {
            self.speed.y = 0.;
            if dy < 0. {
                self.jump_left = 0;
            }
        }
        self.pos.y = y;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn floor() -> Grid {
        let mut grid = Grid::default();
        for tile in &mut grid.0[WIDTH * 8..WIDTH * 9] {
            tile.phis = 1;
        }
        grid
    }
    fn settle(grid: &Grid) -> World {
        let mut w = World::default();
        for _ in 0..12 {
            w.tick(grid, Input::default());
        }
        w
    }
    #[test]
    fn same_trace_at_different_refresh_rates() {
        let grid = floor();
        for fps in [30, 60, 144, 165] {
            let mut w = World::default();
            let mut clock = Clock::default();
            let mut last = Duration::ZERO;
            for frame in 1..=fps * 5 {
                let now = Duration::from_nanos(frame * 1_000_000_000 / fps);
                for _ in 0..clock.advance(now - last) {
                    w.tick(
                        &grid,
                        Input {
                            horizontal: i8::from(w.ticks >= 10),
                            ..Default::default()
                        },
                    );
                }
                assert!((0.0..1.0).contains(&clock.alpha()));
                last = now;
            }
            assert_eq!(w.ticks, 150);
            assert_eq!(
                w.body.pos,
                Point {
                    x: START.x + 140. * 7. - 3.5,
                    y: 320.
                }
            );
            assert_eq!(clock.alpha(), 0.);
        }
    }
    #[test]
    fn caps_backlog_and_preserves_fraction() {
        let mut clock = Clock::default();
        assert_eq!(clock.advance(Duration::from_secs(20)), 7);
        assert_eq!(clock.alpha(), 0.5);
        assert_eq!(clock.advance(Duration::from_millis(17)), 1);
    }
    #[test]
    fn reset_does_not_interpolate_across_teleport() {
        let g = floor();
        let mut w = settle(&g);
        w.tick(
            &g,
            Input {
                reset: true,
                ..Default::default()
            },
        );
        assert_eq!(w.sample(0.), START);
        assert_eq!(w.sample(1.), START);
    }
    #[test]
    fn strict_contact_and_partial_floor() {
        let mut g = floor();
        g.0[8 * WIDTH..9 * WIDTH]
            .iter_mut()
            .for_each(|t| t.quarter = 2);
        let p = Point { x: 220., y: 340. };
        assert!(!blocked(&g, p, 70.));
        assert!(blocked(&g, Point { y: 340.1, ..p }, 70.));
        assert_eq!(settle(&g).body.pos, p);
    }
    #[test]
    fn wall_and_ceiling() {
        let mut g = floor();
        for y in 0..8 {
            g.0[y * WIDTH + 8].phis = 1;
        }
        for x in 0..8 {
            g.0[4 * WIDTH + x].phis = 1;
        }
        let mut w = settle(&g);
        for _ in 0..20 {
            w.tick(
                &g,
                Input {
                    horizontal: 1,
                    ..Default::default()
                },
            );
        }
        assert_eq!(w.body.pos.x, 295.);
        for _ in 0..4 {
            w.tick(
                &g,
                Input {
                    jump: true,
                    ..Default::default()
                },
            );
        }
        assert_eq!(w.body.pos.y, 270.);
        assert_eq!(w.body.speed.y, 0.);
    }
    #[test]
    fn one_way_platform() {
        let mut g = floor();
        for t in &mut g.0[8 * WIDTH..9 * WIDTH] {
            t.phis = 0;
            t.shelf = true;
        }
        let mut w = settle(&g);
        assert_eq!(w.support(), Support::Shelf);
        w.tick(
            &g,
            Input {
                jump: true,
                down: true,
                ..Default::default()
            },
        );
        for _ in 0..6 {
            w.tick(&g, Input::default());
        }
        assert!(w.body.pos.y > 330.);
        w.body.pos.y = 365.;
        w.body.move_y(&g, -8.);
        assert_eq!(w.body.pos.y, 357.);
    }
    #[test]
    fn cannot_stand_inside_low_passage() {
        let mut g = floor();
        g.0[6 * WIDTH + 7].phis = 1;
        let mut w = settle(&g);
        for _ in 0..20 {
            w.tick(
                &g,
                Input {
                    horizontal: 1,
                    down: true,
                    ..Default::default()
                },
            );
        }
        w.tick(&g, Input::default());
        assert_eq!(w.height(), CROUCH);
        assert!(w.body.pos.x > 280.);
    }
    #[test]
    fn substeps_and_jump_duration() {
        assert_eq!(
            [8.99, 9., 17.99, 18.].map(|x| subdivisions(Point { x, y: 0. })),
            [1, 2, 2, 3]
        );
        let grid = floor();
        let height = |hold| {
            let mut w = settle(&grid);
            for i in 0..10 {
                w.tick(
                    &grid,
                    Input {
                        jump: i < hold,
                        ..Default::default()
                    },
                );
            }
            w.body.pos.y
        };
        assert!(height(8) < height(1));
    }
}
