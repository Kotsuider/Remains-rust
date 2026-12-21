//! Shared, decoded room data. Coordinates are in pixels, Y grows down.
pub const WIDTH: usize = 48;
pub const HEIGHT: usize = 25;
pub const CELL: f64 = 40.;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Tile {
    pub front: Option<char>,
    pub back: Option<char>,
    pub sprites: [u8; 2],
    pub rear: [bool; 3],
    pub material: u8,
    pub hp: u32,
    pub threshold: u32,
    pub indestructible: bool,
    pub lurk: u8,
    pub phis: u8,
    pub shelf: bool,
    pub slope: i8,
    pub stair: i8,
    pub water: bool,
    pub quarter: u8,
}

impl Tile {
    // @as3 partial fe.loc.Tile.getMaxY | Height inside the sloped cell. Flat tiles use top.
    pub fn slope_y(self, col: usize, row: usize, x: f64) -> Option<f64> {
        let fraction = (x / CELL - col as f64).clamp(0., 1.);
        let top = self.top(row);
        let bottom = (row + 1) as f64 * CELL;
        match self.slope.signum() {
            1 => Some(bottom - (bottom - top) * fraction),
            -1 => Some(top + (bottom - top) * fraction),
            _ => None,
        }
    }

    pub fn top(self, row: usize) -> f64 {
        (row as f64 + f64::from(self.quarter) * 0.25) * CELL
    }
}

#[derive(Clone, Debug)]
pub struct Grid(pub Box<[Tile; WIDTH * HEIGHT]>, pub RoomArt);
#[derive(Clone, Debug, Default)]
pub struct RoomArt {
    pub wall: String,
    pub color: String,
    pub water_kind: usize,
    pub decorations: Vec<Decoration>,
}

#[derive(Clone, Debug)]
pub struct Decoration {
    pub symbol: String,
    pub frame: usize,
    pub layer: i32,
    pub x: f32,
    pub y: f32,
    pub sx: f32,
    pub sy: f32,
    pub alpha: f32,
}
impl Default for Grid {
    fn default() -> Self {
        Self(
            Box::new([Tile::default(); WIDTH * HEIGHT]),
            RoomArt::default(),
        )
    }
}
impl Grid {
    pub fn sample(&self, x: f64, y: f64) -> Option<Tile> {
        if !(0.0..WIDTH as f64 * CELL).contains(&x) || !(0.0..HEIGHT as f64 * CELL).contains(&y) {
            return None;
        }
        Some(self.at((x / CELL) as usize, (y / CELL) as usize))
    }

    pub fn at(&self, col: usize, row: usize) -> Tile {
        self.0[row * WIDTH + col]
    }
}

/// Coordinates within a fixed-layout land. Y increases downwards.
pub type Coord = (i32, i32);
pub struct Room {
    pub name: String,
    pub grid: Grid,
}
pub type Land = std::collections::BTreeMap<Coord, Room>;
