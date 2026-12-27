//! Guns that stand on the ground: how they turn, how far they reach and how their shells fly.

use super::ballistics::{self, V3};
use super::cloud::Kind;

/// What a piece can be loaded with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Class {
    Small,
    Field,
    Mortar,
    Heavy,
}

impl Class {
    pub fn name(self) -> &'static str {
        match self {
            Class::Small => "small",
            Class::Field => "field",
            Class::Mortar => "mortar",
            Class::Heavy => "heavy",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Load {
    Blast {
        damage: f64,
        radius: f64,
    },
    /// Bursts before it lands and hits what is in a cone ahead, as far as `reach`.
    Shrapnel {
        damage: f64,
        reach: f64,
    },
    Cloud(Kind),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Shell {
    pub id: &'static str,
    pub class: Class,
    pub load: Load,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Piece {
    pub id: &'static str,
    pub class: Class,
    /// How far down and up the barrel goes, in degrees above level.
    pub low: f64,
    pub high: f64,
    /// Degrees a tick.
    pub turn: f64,
    /// Blocks a tick.
    pub speed: f64,
    /// Ticks to load, when someone else loads for the gunner.
    pub reload: i64,
    /// What the barrel tilts about is so high, in blocks, and the muzzle so far from there.
    pub height: f64,
    pub muzzle: f64,
}

/// Blocks a tick a shell's fall grows by each tick.
pub const GRAVITY: f64 = 0.05;
/// A shell that has flown for so many ticks is lost.
pub const LOST: i64 = 400;
/// The gunner alone needs so much longer to load.
const ALONE: f64 = 1.5;
/// Shrapnel bursts so many blocks before it would land.
pub const BURSTS_BEFORE: f64 = 9.0;
/// Half the angle of shrapnel's cone, as a cosine.
const CONE: f64 = 0.82;

/// Ticks until a piece that is being loaded can fire.
pub fn reload(piece: &Piece, helped: bool) -> i64 {
    if helped {
        piece.reload
    } else {
        (piece.reload as f64 * ALONE) as i64
    }
}

/// An angle from -180 to 180.
pub fn wrap(degrees: f64) -> f64 {
    (degrees + 180.0).rem_euclid(360.0) - 180.0
}

/// Where the barrel points a tick later: (yaw, elevation), towards what the gunner looks at.
pub fn follow(piece: &Piece, now: [f64; 2], look: [f64; 2]) -> [f64; 2] {
    let turn = |by: f64| by.clamp(-piece.turn, piece.turn);
    let up = look[1].clamp(piece.low, piece.high);
    let tilted = now[1] + turn(up - now[1]);
    [
        wrap(now[0] + turn(wrap(look[0] - now[0]))),
        tilted.clamp(piece.low, piece.high),
    ]
}

/// The way the barrel points.
pub fn way([yaw, up]: [f64; 2]) -> V3 {
    ballistics::look(yaw, -up)
}

/// A shell's motion after a tick.
pub fn fall(motion: V3) -> V3 {
    [motion[0], motion[1] - GRAVITY, motion[2]]
}

/// How far from the piece a shell lands on level ground.
pub fn range(piece: &Piece, up: f64) -> f64 {
    let dir = way([0.0, up]);
    let mut at = [
        0.0,
        piece.height + dir[1] * piece.muzzle,
        dir[2] * piece.muzzle,
    ];
    let mut motion = dir.map(|v| v * piece.speed);
    for _ in 0..LOST {
        let next = [0.0, at[1] + motion[1], at[2] + motion[2]];
        if next[1] <= 0.0 {
            let part = at[1] / (at[1] - next[1]).max(1e-9);
            return at[2] + motion[2] * part;
        }
        at = next;
        motion = fall(motion);
    }
    at[2]
}

/// The damage of shrapnel that bursts at `from`, flying along `dir`, to one at `to`.
pub fn shrapnel(damage: f64, reach: f64, from: V3, dir: V3, to: V3) -> f64 {
    let way: V3 = std::array::from_fn(|i| to[i] - from[i]);
    let length = |v: V3| v.iter().map(|a| a * a).sum::<f64>().sqrt();
    let far = length(way);
    if far > reach {
        return 0.0;
    }
    let dot: f64 = (0..3).map(|i| way[i] * dir[i]).sum();
    // Right under the burst everything is hit.
    if far > 2.0 && dot < CONE * far * length(dir) {
        return 0.0;
    }
    damage * (1.0 - 0.6 * far / reach)
}

/// How far back the barrel is, 0 to 1, so many ticks after a shot.
pub fn recoil(age: f64) -> f64 {
    const BACK: f64 = 1.5;
    const HOME: f64 = 16.0;
    if !(0.0..HOME).contains(&age) {
        0.0
    } else if age < BACK {
        age / BACK
    } else {
        let left = (HOME - age) / (HOME - BACK);
        left * left * (3.0 - 2.0 * left)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pieces::{PIECES, SHELLS};

    fn piece(id: &str) -> &'static Piece {
        PIECES.iter().find(|p| p.id == id).unwrap()
    }

    #[test]
    fn every_piece_has_a_shell_and_sane_numbers() {
        for p in PIECES {
            assert!(SHELLS.iter().any(|s| s.class == p.class), "{}", p.id);
            assert!(p.low < p.high && p.high < 90.0 && p.turn > 0.0 && p.reload > 0);
            assert!(reload(p, true) < reload(p, false));
        }
    }

    #[test]
    fn pieces_reach_as_far_as_their_kind_should() {
        let most = |id: &str| {
            let p = piece(id);
            let steps = (0..=100).map(|i| p.low + (p.high - p.low) * f64::from(i) / 100.0);
            steps.map(|up| range(p, up)).fold(0.0, f64::max)
        };
        for p in PIECES {
            let far = most(p.id);
            assert!((80.0..320.0).contains(&far), "{} {far}", p.id);
        }
        assert!(most("minenwerfer") > most("stokes_mortar"));
        assert!(most("big_bertha") > most("minenwerfer"));
        // A mortar aimed higher lands nearer.
        let m = piece("stokes_mortar");
        assert!(range(m, 80.0) < range(m, 60.0) && range(m, 60.0) < range(m, 45.0));
    }

    #[test]
    fn a_barrel_turns_the_short_way_and_stays_in_its_limits() {
        let p = piece("french_75");
        let mut at = [170.0, 0.0];
        at = follow(p, at, [-170.0, 90.0]);
        assert!((at[0] - (170.0 + p.turn)).abs() < 1e-9);
        for _ in 0..200 {
            at = follow(p, at, [-170.0, 90.0]);
        }
        assert!((at[0] + 170.0).abs() < 1e-6 && at[1] == p.high);
        for _ in 0..200 {
            at = follow(p, at, [-170.0, -90.0]);
        }
        assert_eq!(at[1], p.low);
    }

    #[test]
    fn a_barrel_points_where_a_player_with_that_look_does() {
        let south = way([0.0, 0.0]);
        assert!(south[2] > 0.999);
        assert!(way([0.0, 45.0])[1] > 0.7);
    }

    #[test]
    fn shrapnel_flies_forward() {
        let down = [0.7, -0.7, 0.0];
        let from = [0.0, 8.0, 0.0];
        let at = |to| shrapnel(20.0, 16.0, from, down, to);
        assert!(at([8.0, 0.0, 0.0]) > 5.0);
        assert_eq!(at([-8.0, 0.0, 0.0]), 0.0);
        assert_eq!(at([30.0, -22.0, 0.0]), 0.0);
        assert!(at([-0.5, 7.0, 0.0]) > 15.0);
    }

    #[test]
    fn recoil_ends_where_it_began() {
        assert_eq!(recoil(0.0), 0.0);
        assert_eq!(recoil(1.5), 1.0);
        assert!(recoil(9.0) > 0.2 && recoil(9.0) < 0.8);
        assert_eq!(recoil(16.0), 0.0);
        assert_eq!(recoil(-3.0), 0.0);
    }
}
