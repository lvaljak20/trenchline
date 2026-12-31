//! What sets off a mine or a trap, and what the mine detector says of it.

use super::ballistics::V3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Mine,
    Jumping,
    Heavy,
    Gas,
    BearTrap,
    Dynamite,
    Satchel,
    Torpedo,
    TripWire,
}

/// The blocks, by their paths.
pub const TRAPS: [(&str, Kind); 12] = [
    ("mine", Kind::Mine),
    ("s_mine", Kind::Jumping),
    ("heavy_mine", Kind::Heavy),
    ("gas_mine", Kind::Gas),
    ("bear_trap", Kind::BearTrap),
    ("dynamite", Kind::Dynamite),
    ("satchel_charge", Kind::Satchel),
    ("bangalore_torpedo", Kind::Torpedo),
    ("trip_wire", Kind::TripWire),
    ("trip_wire_grenade", Kind::TripWire),
    ("trip_wire_flare", Kind::TripWire),
    ("trip_wire_bell", Kind::TripWire),
];

/// Who touches a trap.
#[derive(Debug, Clone, Copy)]
pub struct Step {
    pub living: bool,
    pub sneaks: bool,
    /// Blocks across.
    pub wide: f64,
    /// The living things close around the trap, this one too.
    pub crowd: usize,
    /// What a vehicle weighs, or 0 for anything else.
    pub tonnes: f64,
}

/// A horse is 1.4 blocks wide, a cart 0.98 and a player 0.6.
const HEAVY: f64 = 0.95;
const CROWD: usize = 3;

impl Kind {
    pub fn is_mine(self) -> bool {
        matches!(self, Kind::Mine | Kind::Jumping | Kind::Heavy | Kind::Gas)
    }

    pub fn is_charge(self) -> bool {
        matches!(self, Kind::Dynamite | Kind::Satchel | Kind::Torpedo)
    }

    /// The damage at the middle of its blast, and the blocks it reaches.
    pub fn blast(self) -> Option<(f64, f64)> {
        Some(match self {
            Kind::Mine => (26.0, 4.0),
            Kind::Jumping => (30.0, 8.0),
            Kind::Heavy => (70.0, 7.0),
            Kind::Dynamite => (45.0, 7.0),
            Kind::Satchel => (80.0, 11.0),
            // One pipe of it.
            Kind::Torpedo => (30.0, 6.0),
            Kind::Gas | Kind::BearTrap | Kind::TripWire => return None,
        })
    }

    pub fn sets_off(self, by: Step) -> bool {
        match self {
            Kind::Heavy => by.tonnes >= 1.0 || by.wide >= HEAVY || (by.living && by.crowd >= CROWD),
            Kind::Dynamite | Kind::Satchel | Kind::Torpedo => false,
            // One who sneaks sees where the feet go.
            _ => by.living && (!by.sneaks || by.tonnes > 0.0),
        }
    }
}

/// The places a car went through from one tick to the next, so close together that no mine lies
/// between them. Farther than this it did not drive.
pub fn way(from: V3, to: V3) -> Vec<V3> {
    const JUMPED: f64 = 8.0;
    let far = (0..3)
        .map(|i| (to[i] - from[i]).powi(2))
        .sum::<f64>()
        .sqrt();
    if far > JUMPED {
        return vec![to];
    }
    let steps = (far / 0.6).ceil().max(1.0) as u32;
    let part = |n: u32| f64::from(n) / f64::from(steps);
    let at = |n: u32| std::array::from_fn(|i| from[i] + (to[i] - from[i]) * part(n));
    (1..=steps).map(at).collect()
}

/// How far the detector hears a mine, in blocks.
pub const HEARD: f64 = 6.5;

/// Ticks between two beeps with a mine this far away.
pub fn beeps(distance: f64) -> Option<i64> {
    (distance <= HEARD).then(|| (distance * 5.0).round().clamp(3.0, 30.0) as i64)
}

/// Whether a bullet that ends at `end` hits the small thing in this block.
pub fn hits(end: V3, pos: [i32; 3]) -> bool {
    let off = |i: usize| (end[i] - f64::from(pos[i]) - 0.5).abs();
    off(0) <= 0.38 && off(2) <= 0.38 && (-0.05..0.5).contains(&(end[1] - f64::from(pos[1])))
}

#[cfg(test)]
mod tests {
    use super::*;

    const WALKS: Step = Step {
        living: true,
        sneaks: false,
        wide: 0.6,
        crowd: 1,
        tonnes: 0.0,
    };

    #[test]
    fn a_careful_step_is_safe() {
        let sneaks = Step {
            sneaks: true,
            ..WALKS
        };
        for (_, kind) in TRAPS {
            assert!(!kind.sets_off(sneaks), "{kind:?}");
        }
        assert!(Kind::Mine.sets_off(WALKS) && Kind::BearTrap.sets_off(WALKS));
    }

    #[test]
    fn a_heavy_mine_waits_for_weight() {
        assert!(!Kind::Heavy.sets_off(WALKS));
        assert!(Kind::Heavy.sets_off(Step { crowd: 3, ..WALKS }));
        let cart = Step {
            living: false,
            wide: 0.98,
            ..WALKS
        };
        assert!(Kind::Heavy.sets_off(cart) && !Kind::Mine.sets_off(cart));
    }

    #[test]
    fn whoever_drives_sets_off_every_mine() {
        let car = Step {
            sneaks: true,
            tonnes: 4.0,
            ..WALKS
        };
        assert!(Kind::Heavy.sets_off(car) && Kind::Mine.sets_off(car));
        let light = Step {
            tonnes: 0.6,
            ..WALKS
        };
        assert!(!Kind::Heavy.sets_off(light));
    }

    #[test]
    fn a_fast_car_misses_no_mine() {
        let all = way([0.0; 3], [0.0, 0.0, 4.0]);
        assert_eq!(all.last(), Some(&[0.0, 0.0, 4.0]));
        for z in 0..4 {
            assert!(all.iter().any(|p| p[2].floor() as i32 == z), "{z}");
        }
        assert_eq!(way([0.0; 3], [0.0; 3]).len(), 1);
        assert_eq!(way([0.0; 3], [90.0, 0.0, 0.0]).len(), 1);
    }

    #[test]
    fn the_detector_beeps_faster_near_by() {
        assert!(beeps(1.0) < beeps(5.0));
        assert_eq!(beeps(7.0), None);
        assert_eq!(beeps(0.0), Some(3));
    }

    #[test]
    fn a_bullet_must_hit_the_mine() {
        assert!(hits([0.5, 64.0, 0.6], [0, 64, 0]));
        assert!(!hits([0.05, 64.0, 0.5], [0, 64, 0]));
    }

    #[test]
    fn every_trap_has_its_block_and_words() {
        let lang = include_str!("../../assets/trenchline/lang/en_us.json");
        for (id, _) in TRAPS {
            assert!(lang.contains(&format!("\"block.trenchline.{id}\"")), "{id}");
        }
    }
}
