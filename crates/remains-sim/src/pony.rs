//! UnitPon rules shared by the player and future pony units.
use super::{Grid, Point, Support, World};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gait {
    Trot,
    Run,
    Ladder,
    Walk,
}

impl Gait {
    /// Sound sample number on the current animation tick.
    // @as3 partial fe.unit.UnitPon.sndStep | Deterministic gait cues, before material and random variant selection.
    pub fn step(self, tick: u64) -> Option<u8> {
        let (period, frames) = match self {
            Self::Trot => (16, [5, 7, 13, 15]),
            Self::Run => (8, [1, 2, 5, 6]),
            Self::Ladder => (14, [4, 6, 10, 12]),
            Self::Walk => (24, [4, 9, 16, 21]),
        };
        let index = frames.iter().position(|&n| n == tick % period)?;
        Some(if !matches!(self, Self::Trot) {
            [4, 1, 2, 3][index]
        } else {
            [1, 4, 2, 3][index]
        })
    }
}

#[derive(Clone, Copy)]
pub enum Mount {
    Body,
    Floating,
    Lowered,
}

impl World {
    // @as3 partial fe.unit.UnitPon.setWeaponPos | Body and telekinetic anchors. No equipment rendering.
    pub fn weapon_anchor(&self, grid: &Grid, aim_x: f64, previous_y: f64, mount: Mount) -> Point {
        let b = &self.body;
        if matches!(mount, Mount::Body) {
            return Point {
                x: b.pos.x,
                y: b.pos.y - b.height * 0.5,
            };
        }
        let sign = f64::from(b.facing);
        let mut x = b.pos.x;
        if (aim_x - x) * sign > b.stats.width / 2. && b.support != Support::Ladder {
            let extended = x + sign * b.stats.width;
            if grid
                .sample(extended + sign * 15., previous_y)
                .is_some_and(|tile| tile.phis != 1)
            {
                x = extended;
            }
        }
        Point {
            x,
            y: b.pos.y
                - b.height
                    * if matches!(mount, Mount::Lowered) {
                        0.4
                    } else {
                        0.7
                    },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn anchor_retracts_at_wall() {
        let mut g = Grid::default();
        let w = World::default();
        assert_eq!(
            w.weapon_anchor(&g, 350., 251., Mount::Floating),
            Point { x: 270., y: 251. }
        );
        g.0[6 * super::super::WIDTH + 7].phis = 1;
        assert_eq!(
            w.weapon_anchor(&g, 350., 251., Mount::Lowered),
            Point { x: 220., y: 272. }
        );
    }
    #[test]
    fn steps_repeat_once_per_cycle() {
        assert_eq!(Gait::Trot.step(21), Some(1));
        assert_eq!(Gait::Run.step(13), Some(2));
        assert_eq!(Gait::Walk.step(16), Some(2));
        assert_eq!(Gait::Ladder.step(5), None);
    }
}
