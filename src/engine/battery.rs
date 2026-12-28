//! Guns that fire by radio: how far off the first round lands, and how it is corrected.

use super::ballistics::V3;

/// The first round on a new target misses by this part of the way to it, but by no less and no
/// more than so many blocks.
const OFF: f64 = 0.05;
const LEAST: f64 = 5.0;
const MOST: f64 = 14.0;
/// A call this near to the last target, in blocks, is meant for the same one.
pub const SAME: f64 = 14.0;
/// How far a creeping barrage goes on from one volley to the next.
pub const CREEPS: f64 = 7.0;
/// How far from what was aimed at the rounds of a barrage fall.
pub const SPREAD: f64 = 2.6;

/// What a player's guns were last laid on.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Aimed {
    /// What was asked for.
    pub at: V3,
    /// By how much the guns are off, over the ground.
    pub off: [f64; 2],
    /// What the observer added to that.
    pub by: [f64; 2],
}

/// How far off a new target the first round falls. `turn` and `much` are from 0 to 1.
pub fn off(far: f64, turn: f64, much: f64) -> [f64; 2] {
    let wide = (far * OFF).clamp(LEAST, MOST) * (0.7 + 0.3 * much);
    let (s, c) = (turn * std::f64::consts::TAU).sin_cos();
    [c * wide, s * wide]
}

/// The way from the observer to the target over the ground, and the way to the right of it.
pub fn ways(from: V3, at: V3) -> [[f64; 2]; 2] {
    let (x, z) = (at[0] - from[0], at[2] - from[2]);
    let far = x.hypot(z);
    let on = if far < 1e-6 {
        [0.0, 1.0]
    } else {
        [x / far, z / far]
    };
    [on, [-on[1], on[0]]]
}

impl Aimed {
    pub fn new(at: V3, off: [f64; 2]) -> Self {
        Self {
            at,
            off,
            by: [0.0; 2],
        }
    }

    pub fn same(&self, at: V3) -> bool {
        (self.at[0] - at[0]).hypot(self.at[2] - at[2]) <= SAME
    }

    /// The observer at `from` wants it so much further to the right, and so much further away.
    pub fn correct(&mut self, from: V3, right: f64, add: f64) {
        let [on, side] = ways(from, self.at);
        for i in 0..2 {
            self.by[i] += on[i] * add + side[i] * right;
        }
    }

    /// Where the rounds fall.
    pub fn falls(&self) -> V3 {
        let [x, y, z] = self.at;
        [
            x + self.off[0] + self.by[0],
            y,
            z + self.off[1] + self.by[1],
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_round_misses_but_not_wildly() {
        for far in [20.0, 150.0, 900.0] {
            for n in 0..20 {
                let n = f64::from(n) / 20.0;
                let [x, z] = off(far, n, 1.0 - n);
                assert!((3.4..=14.1).contains(&x.hypot(z)), "{far}");
            }
        }
    }

    #[test]
    fn corrections_are_seen_from_the_observer() {
        // Looking south, right is west.
        let mut a = Aimed::new([0.0, 64.0, 100.0], [6.0, -8.0]);
        assert_eq!(a.falls(), [6.0, 64.0, 92.0]);
        a.correct([0.0, 70.0, 0.0], 6.0, 8.0);
        let [x, _, z] = a.falls();
        assert!(x.abs() < 1e-9 && (z - 100.0).abs() < 1e-9);
        // From the other side it is the other way round.
        let mut b = Aimed::new([0.0, 64.0, 100.0], [6.0, -8.0]);
        b.correct([0.0, 70.0, 200.0], -6.0, -8.0);
        assert!(b.falls()[0].abs() < 1e-9);
    }

    #[test]
    fn a_call_near_the_last_one_is_the_same() {
        let a = Aimed::new([0.0; 3], [0.0; 2]);
        assert!(a.same([9.0, 40.0, 9.0]) && !a.same([20.0, 0.0, 0.0]));
    }
}
