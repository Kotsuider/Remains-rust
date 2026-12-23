//! One tick of movable room objects. Coordinates are bottom-centre, as for Unit.
use super::{Grid, Point, Shelf, subdivisions};
use remains_data::{BoxSpec, CELL, HEIGHT, WIDTH};

#[derive(Clone, Debug)]
pub struct CrateBody {
    pub spec: BoxSpec,
    pub pos: Point,
    pub prev: Point,
    pub speed: Point,
    pub grounded: bool,
    pub wet: bool,
    pub submerged: bool,
    pub floating: bool,
}
impl CrateBody {
    pub fn new(spec: BoxSpec, pos: Point) -> Self {
        Self {
            grounded: spec.fixed,
            spec,
            pos,
            prev: pos,
            speed: Point::default(),
            wet: false,
            submerged: false,
            floating: false,
        }
    }
    pub fn top(&self) -> Shelf {
        Shelf {
            left: self.pos.x - self.spec.width / 2.,
            right: self.pos.x + self.spec.width / 2.,
            top: self.pos.y - self.spec.height,
        }
    }
    pub fn land_on(&mut self, velocity: f64, mass: f64) {
        if !self.grounded && velocity > 0. {
            self.speed.y += velocity * mass / (mass + self.spec.mass);
            self.floating = false;
        }
    }
    // @as3 partial fe.loc.Box.step fe.loc.Box.forces fe.loc.Box.checkWater | Physical motion, excluding levitation, damage and effects.
    pub fn tick(&mut self, grid: &Grid, supports: &[Shelf]) {
        self.prev = self.pos;
        if self.spec.fixed || self.floating || (self.grounded && self.speed.x == 0.) {
            return;
        }
        if !self.wet && self.speed.y < 20. {
            self.speed.y += 1.;
        }
        if self.wet {
            if self.submerged {
                self.speed.y += self.spec.buoyancy;
            }
            self.speed.y *= 0.65;
            self.speed.x *= 0.65;
        }
        let count = subdivisions(self.speed);
        for _ in 0..count {
            self.run(grid, supports, f64::from(count));
        }
        let wet = |fraction: f64| {
            grid.sample(self.pos.x, self.pos.y - self.spec.height * fraction)
                .is_some_and(|t| t.water)
        };
        self.wet = wet(0.45);
        self.submerged = wet(0.55);
        if self.wet && !self.submerged && self.speed.y.abs() < 2. && self.spec.buoyancy < 0. {
            self.floating = true;
            self.speed = Point::default();
        }
    }

    // @as3 partial fe.loc.Box.run fe.loc.Box.collisionTile fe.loc.Box.checkShelf | Solid cells, one-way tops and resting boxes.
    fn run(&mut self, grid: &Grid, supports: &[Shelf], n: f64) {
        let half = self.spec.width / 2.;
        let height = self.spec.height;
        self.pos.x += self.speed.x / n;
        if self.pos.x < half {
            self.pos.x = half;
            self.speed.x = self.speed.x.abs();
        }
        if self.pos.x + half >= WIDTH as f64 * CELL {
            self.pos.x = WIDTH as f64 * CELL - 1. - half;
            self.speed.x = -self.speed.x.abs();
        }
        let dir = self.speed.x.signum();
        if self.speed.x != 0. {
            let edge = self.pos.x + dir * half;
            let col = (edge / CELL) as usize;
            for row in ((self.pos.y - height) / CELL) as usize..=(self.pos.y / CELL) as usize {
                if row >= HEIGHT {
                    break;
                }
                let t = grid.at(col, row);
                let face = (col + usize::from(dir < 0.)) as f64 * CELL;
                if !matches!(t.phis, 0 | 3)
                    && (edge - face) * dir > 0.
                    && self.pos.y > t.top(row)
                    && self.pos.y - height < (row + 1) as f64 * CELL
                {
                    self.pos.x = face - dir * half;
                    self.speed.x = if self.speed.x.abs() > 10. {
                        -0.2 * self.speed.x
                    } else {
                        0.
                    };
                    break;
                }
            }
        }
        self.vertical(grid, supports, n);
    }
    fn vertical(&mut self, grid: &Grid, supports: &[Shelf], n: f64) {
        let height = self.spec.height;
        if self.speed.y == 0. {
            return;
        }
        self.grounded = false;
        let down = self.speed.y > 0.;
        let y = self.pos.y + self.speed.y / n;
        let edge = if down { y } else { y - height };
        let row = (edge / CELL) as usize;
        let span = self.top();
        let mut hit = None;
        if row < HEIGHT {
            for col in (span.left / CELL) as usize..=((span.right / CELL) as usize).min(WIDTH - 1) {
                let t = grid.at(col, row);
                if span.right <= col as f64 * CELL || span.left >= (col + 1) as f64 * CELL {
                    continue;
                }
                let solid = !matches!(t.phis, 0 | 3);
                if down && y > t.top(row) && (solid || t.shelf && self.pos.y <= t.top(row)) {
                    hit = Some(t.top(row));
                    break;
                }
                if !down && solid && edge < (row + 1) as f64 * CELL && y > t.top(row) {
                    hit = Some((row + 1) as f64 * CELL + height);
                    break;
                }
            }
        }
        if down && hit.is_none() {
            hit = supports
                .iter()
                .find(|s| {
                    self.pos.x >= s.left
                        && self.pos.x <= s.right
                        && self.pos.y <= s.top
                        && y > s.top
                })
                .map(|s| s.top);
            if self.pos.y >= (HEIGHT - 1) as f64 * CELL {
                hit = Some((HEIGHT - 1) as f64 * CELL);
            }
        }
        self.pos.y = hit.unwrap_or(y.max(height));
        if hit.is_some() {
            if down {
                self.speed.y = if self.speed.y < 5. || self.spec.mass > 1. {
                    0.
                } else {
                    -0.2 * self.speed.y
                };
                self.speed.x = if self.speed.x.abs() < 5. {
                    0.
                } else {
                    0.92 * self.speed.x
                };
                self.grounded = !self.wet || self.spec.buoyancy > 0.;
                // AIR tests rising motion again within the same substep after a bounce.
                if self.speed.y < 0. {
                    self.vertical(grid, supports, n);
                }
            } else {
                self.speed.y = 0.;
            }
        }
    }
}

#[derive(Default)]
pub struct Objects {
    pub bodies: Vec<CrateBody>,
    first: usize,
    slots: Vec<usize>,
}
impl Objects {
    // @as3 partial fe.loc.Location.preStep | Settle the room before the first visible frame.
    pub fn spawn(grid: &mut Grid) -> Self {
        let mut scene = Self {
            first: grid.2.len(),
            ..Default::default()
        };
        for spawn in &grid.1.boxes {
            let body = CrateBody::new(
                spawn.spec.clone(),
                Point {
                    x: spawn.x,
                    y: spawn.y,
                },
            );
            if body.spec.shelf {
                scene.slots.push(scene.bodies.len());
                grid.2.push(body.top());
            }
            scene.bodies.push(body);
        }
        for _ in 0..30 {
            scene.tick(grid);
        }
        for b in &mut scene.bodies {
            b.prev = b.pos;
        }
        scene
    }
    pub fn tick(&mut self, grid: &mut Grid) {
        // A later box can land on one that already settled during this tick.
        let mut tops = Vec::new();
        for i in 0..self.bodies.len() {
            if !self.bodies[i].grounded || self.bodies[i].speed.x != 0. {
                tops.clear();
                tops.extend(
                    self.bodies
                        .iter()
                        .enumerate()
                        .filter(|(index, b)| *index != i && b.grounded && b.spec.shelf)
                        .map(|(_, b)| b.top()),
                );
            }
            self.bodies[i].tick(grid, &tops);
        }
        for (i, &index) in self.slots.iter().enumerate() {
            grid.2[self.first + i] = self.bodies[index].top();
        }
    }
    pub fn impact(&mut self, index: usize, dy: f64, mass: f64) {
        if let Some(slot) = index
            .checked_sub(self.first)
            .and_then(|i| self.slots.get(i))
        {
            self.bodies[*slot].land_on(dy, mass);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use remains_data::BoxSpawn;

    fn spawn(y: f64, fixed: bool) -> BoxSpawn {
        BoxSpawn {
            contents: Vec::new(),
            spec: BoxSpec {
                id: "box".into(),
                width: 60.,
                height: 60.,
                cells: 2.,
                mass: 0.3,
                buoyancy: -0.5,
                fixed,
                shelf: true,
            },
            x: 300.,
            y,
        }
    }

    #[test]
    fn boxes_stack_and_rest_on_a_fixed_base() {
        let mut grid = Grid::default();
        grid.1.boxes = vec![spawn(500., true), spawn(435., false), spawn(375., false)];
        let mut boxes = Objects::spawn(&mut grid);
        boxes.impact(0, 8., 1.);
        boxes.tick(&mut grid);
        for (index, b) in boxes.bodies.iter().enumerate() {
            assert!(b.grounded);
            assert_eq!(b.pos.y, 500. - 60. * index as f64);
            assert_eq!(grid.2[index].top, b.pos.y - 60.);
        }
    }

    #[test]
    fn only_a_downward_impact_releases_a_floating_box() {
        let mut b = CrateBody::new(spawn(400., false).spec, Point { x: 300., y: 400. });
        b.floating = true;
        b.land_on(-4., 1.);
        assert!(b.floating);
        b.land_on(9., 1.);
        assert!(!b.floating);
        assert!((b.speed.y - 9. / 1.3).abs() < 1e-6);
    }
}
