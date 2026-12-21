//! Movement-related Pers modifiers, independent of the inventory UI.
use super::PlayerStats;

#[derive(Clone, Copy, Debug)]
pub struct Pers {
    pub speed_mult: f64,
    pub run_mult: f64,
    pub swim_mult: f64,
    pub able_fly: bool,
    pub in_battle: bool,
    pub load: u8,
}

impl Default for Pers {
    fn default() -> Self {
        Self {
            speed_mult: 1.,
            run_mult: 2.,
            swim_mult: 1.,
            able_fly: false,
            in_battle: false,
            load: 0,
        }
    }
}

impl Pers {
    // @as3 partial fe.unit.Pers.invMassParam | Movement thresholds outside base and training rooms.
    pub fn burden(weapons: f64, other: [f64; 2], limits: [f64; 3]) -> u8 {
        let weapons_over = [0., 2., 4.]
            .into_iter()
            .filter(|d| weapons > limits[0] + d)
            .count();
        let other_over = other
            .into_iter()
            .zip(&limits[1..])
            .map(|(mass, limit)| usize::from(mass > *limit) + usize::from(mass > limit * 1.2))
            .sum::<usize>();
        (weapons_over + other_over) as u8
    }
    fn cap(self) -> f64 {
        match self.load {
            0 => 100.,
            1 => 7.,
            2 => 3.5,
            _ => 0.,
        }
    }
    pub(super) fn accel(self) -> f64 {
        match self.load {
            0 => 1.,
            1 => 0.7,
            2 => 0.5,
            _ => 0.1,
        }
    }
    pub(super) fn jump(self) -> f64 {
        match self.load {
            0 | 1 => 1.,
            2 => 0.5,
            _ => 0.,
        }
    }
    // @as3 partial fe.unit.UnitPlayer.setSpeeds | Walking and running caps, before equipment effects.
    pub(super) fn walk(self, stats: PlayerStats) -> f64 {
        (stats.speed * self.speed_mult).min(self.cap())
    }
    pub(super) fn run(self, stats: PlayerStats) -> f64 {
        (self.walk(stats) * self.run_mult).min(self.cap())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_limits_are_not_overweight() {
        let limits = [10., 10., 10.];
        assert_eq!(Pers::burden(10., [10., 10.], limits), 0);
        assert_eq!(Pers::burden(12., [12., 10.], limits), 2);
        assert_eq!(Pers::burden(14.1, [12.1, 13.], limits), 7);
    }
}
