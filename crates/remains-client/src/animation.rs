//! UnitPlayer.animate and getStayFrame. Advance once per simulation tick.
//! Indices here are zero-based, unlike MovieClip.currentFrame.
use remains_import::player::Clip;
use remains_sim::{Point, Support, Water, World};

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pose {
    pub clip: Clip,
    pub index: usize,
    pub left: bool,
    pub blink: bool,
}

impl Pose {
    pub fn tick(&mut self, world: &World) {
        // Four ticks closed. Use a fixed interval until AIR random playback is available.
        self.blink = world.ticks >= 295 && (world.ticks - 295) % 150 < 4;
        let previous = *self;
        let mut delta = world.displacement();
        delta.x -= world.carry().x;
        delta.y -= world.carry().y;
        self.advance(
            world.support(),
            world.water(),
            world.height() < 50.,
            delta,
            world.velocity(),
        );
        if self.clip == Clip::Ladder && world.ladder_side() != 0 {
            self.left = world.ladder_side() < 0;
        }
        if self.clip == Clip::Trot && world.running() && world.velocity().x.abs() > 7. {
            self.clip = Clip::Run;
            self.index = if previous.clip == Clip::Run {
                (previous.index + 1) % 8
            } else {
                0
            };
        }
    }

    // @as3 partial fe.unit.UnitPlayer.animate fe.unit.UnitPlayer.getStayFrame | Locomotion and stance changes. No combat, aim or idle variants.
    fn advance(&mut self, support: Support, water: Water, crouch: bool, delta: Point, v: Point) {
        use Clip::*;
        if v.x.abs() > 0.1 {
            self.left = v.x < 0.;
        }
        let moving = delta.x.abs() > 0.1;
        let clip = match support {
            Support::Ladder => Ladder,
            _ if water == Water::Swimming => Swim,
            Support::Air => Jump,
            _ if !moving => Stay,
            _ if crouch => Crawl,
            Support::Slope if delta.y < 0. => Up,
            Support::Slope if delta.y > 0. => Down,
            _ => Trot,
        };
        let previous = self.clip;
        let i = if previous == clip { self.index } else { 0 };
        self.index = match clip {
            Jump => (15. + v.y).round().clamp(0., 31.) as usize,
            Ladder if delta.y == 0. => 0,
            Ladder if delta.y < 0. => i % 12 + 1,
            Ladder if i < 2 => 12,
            Ladder => i - 1,
            // body_stay_441 frame scripts stop on stay or sit.
            Stay if crouch => match (previous, i) {
                (Jump, _) => 20,
                (Crawl, _) | (_, 1 | 9 | 24) => 1,
                (_, 2..=8 | 20..=23) => i + 1,
                _ => 2,
            },
            Stay => match (previous, i) {
                (Jump, _) => 70,
                (Crawl, _) | (_, 1..=9 | 20..=24) => 11,
                (_, 11..=17 | 70..=73) => i + 1,
                _ => 0,
            },
            _ if previous != clip => 0,
            // The final frame redirects to the second frame.
            Trot | Up | Down => i % 16 + 1,
            Run => (i + 1) % 8,
            Swim => (i + 1) % 32,
            Crawl => (i + 1) % 14,
        };
        self.clip = clip;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crouch_stops_and_reverses() {
        let mut pose = Pose::default();
        for sit in [true, false] {
            for _ in 0..12 {
                pose.advance(
                    Support::Solid,
                    Water::Dry,
                    sit,
                    Point::default(),
                    Point::default(),
                );
            }
            assert_eq!(pose.index, usize::from(sit));
        }
    }
    #[test]
    fn ladder_reverses_and_stops() {
        let mut pose = Pose::default();
        for (y, i) in [(-1., 1), (-1., 2), (1., 1), (1., 12), (0., 0)] {
            pose.advance(
                Support::Ladder,
                Water::Dry,
                false,
                Point { x: 0., y },
                Point::default(),
            );
            assert_eq!((pose.clip, pose.index), (Clip::Ladder, i));
        }
    }
    #[test]
    fn locomotion_selects_clips_and_keeps_facing() {
        let mut pose = Pose::default();
        for (support, water, x, y, sit, clip) in [
            (Support::Solid, Water::Dry, -7., 0., false, Clip::Trot),
            (Support::Slope, Water::Dry, -5., -5., false, Clip::Up),
            (Support::Slope, Water::Dry, -5., 5., false, Clip::Down),
            (Support::Solid, Water::Dry, -3., 0., true, Clip::Crawl),
            (Support::Air, Water::Dry, 0., -18., false, Clip::Jump),
            (Support::Air, Water::Swimming, 0., 1., false, Clip::Swim),
        ] {
            let v = Point { x, y };
            pose.advance(support, water, sit, v, v);
            assert_eq!(pose.clip, clip);
            assert!(pose.left);
            assert_eq!(pose.index, 0);
        }
    }
}
