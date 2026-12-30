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
    /// Fires rifle rounds from a belt.
    Belt,
    /// Fires small shells at what flies.
    Flak,
    /// Fires larger ones.
    Bofors,
    /// Fires rockets, a whole nest of them one after another.
    Rocket,
}

impl Class {
    /// Whether its guns fire small shells at what flies.
    pub fn is_flak(self) -> bool {
        matches!(self, Class::Flak | Class::Bofors)
    }

    pub fn name(self) -> &'static str {
        match self {
            Class::Small => "small",
            Class::Field => "field",
            Class::Mortar => "mortar",
            Class::Heavy => "heavy",
            Class::Belt => "belt",
            Class::Flak => "flak",
            Class::Bofors => "bofors",
            Class::Rocket => "rocket",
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
    /// Goes through bodies and so many blocks of wall.
    Pierce {
        damage: f64,
        blocks: f64,
    },
    /// Bursts at the muzzle and sweeps all before the gun.
    Canister {
        damage: f64,
        reach: f64,
    },
    /// Hangs over the ground and lights it.
    Star,
    Leaflets,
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
    /// How hard its shells hit: times what the shell does.
    pub power: f64,
    /// Its high explosive bursts beside what flies.
    pub fuse: bool,
    /// The rockets it holds; 1 for a gun.
    pub salvo: u32,
    /// What the barrel tilts about is so high, in blocks, and the muzzle so far from there.
    pub height: f64,
    pub muzzle: f64,
    /// For guns that fire as long as the trigger is held.
    pub rapid: Option<Rapid>,
}

/// What such a gun has besides. Its bullets fly straight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rapid {
    /// The rounds of a full belt.
    pub belt: u32,
    /// Ticks from one shot to the next.
    pub every: i64,
    pub damage: f64,
    pub range: f64,
    /// Degrees a shot strays at most.
    pub spread: f64,
    /// The part of the heat it can take that one shot brings.
    pub heat: f64,
    /// How far over the pivot and behind it the gunner's eye is, in blocks.
    pub sight: [f64; 2],
}

/// How to point at a place that is hit in a straight line. None for one right at the pivot.
pub fn straight(from: V3, to: V3) -> Option<[f64; 2]> {
    let [yaw, far] = bearing(from, to);
    let rise = to[1] - from[1];
    (far.hypot(rise) > 1.5).then(|| [yaw, rise.atan2(far).to_degrees()])
}

/// Blocks a tick a shell's fall grows by each tick.
pub const GRAVITY: f64 = 0.05;
/// A shell that has flown for so many ticks is lost.
pub const LOST: i64 = 400;
/// The gunner alone needs so much longer to load.
const ALONE: f64 = 1.5;
/// Shrapnel bursts so many blocks before it would land.
pub const BURSTS_BEFORE: f64 = 9.0;
/// Star shells burst so far before they would land and the light opens so high over that, and
/// leaflets are let out so far before.
pub const STAR_BEFORE: f64 = 6.0;
pub const STAR_ABOVE: f64 = 20.0;
const LEAFLETS_BEFORE: f64 = 12.0;
/// The cosine of half the angle that canister sweeps.
const SWEEP: f64 = 0.985;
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

/// How a target lies to a piece.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    Good,
    TooFar,
    TooNear,
}

/// The elevations at which a shell meets a target, from the flattest shot to the steepest. Where it
/// cannot, the one that comes nearest.
#[derive(Debug, Clone, PartialEq)]
pub struct Lay {
    pub ups: Vec<f64>,
    pub reach: Reach,
}

/// Degrees between two elevations that are looked at.
const LOOK_STEP: f64 = 0.5;

/// How high above the pivot a shell is where it is `far` away over the ground.
fn height_at(piece: &Piece, up: f64, far: f64) -> f64 {
    let (sin, cos) = up.to_radians().sin_cos();
    let ticks = (far - piece.muzzle * cos) / (piece.speed * cos).max(1e-6);
    if ticks <= 0.0 {
        return far * up.to_radians().tan();
    }
    let at = |n: f64| (piece.muzzle + n * piece.speed) * sin - GRAVITY * n * (n - 1.0) / 2.0;
    let whole = ticks.floor();
    at(whole) + (at(whole + 1.0) - at(whole)) * (ticks - whole)
}

/// How to lay a piece on what is `far` away over the ground and `rise` above its pivot.
pub fn lay(piece: &Piece, far: f64, rise: f64) -> Lay {
    let over = |up: f64| height_at(piece, up, far) - rise;
    let steps = ((piece.high - piece.low) / LOOK_STEP).ceil().max(1.0) as u32;
    let up = |n: u32| piece.low + (piece.high - piece.low) * f64::from(n) / f64::from(steps);
    let mut ups = Vec::new();
    let mut last = over(up(0));
    let (mut most, mut least) = ((last, up(0)), (last, up(0)));
    for n in 1..=steps {
        let now = over(up(n));
        if (last <= 0.0) != (now <= 0.0) {
            let (mut a, mut b) = (up(n - 1), up(n));
            for _ in 0..24 {
                let middle = (a + b) / 2.0;
                if (over(middle) <= 0.0) == (last <= 0.0) {
                    a = middle;
                } else {
                    b = middle;
                }
            }
            ups.push((a + b) / 2.0);
        }
        if now > most.0 {
            most = (now, up(n));
        }
        if now < least.0 {
            least = (now, up(n));
        }
        last = now;
    }
    if !ups.is_empty() {
        return Lay {
            ups,
            reach: Reach::Good,
        };
    }
    let (nearest, reach) = if most.0 < 0.0 {
        (most.1, Reach::TooFar)
    } else {
        (least.1, Reach::TooNear)
    };
    Lay {
        ups: vec![nearest],
        reach,
    }
}

/// The yaw from one place to another, and how far that is over the ground.
pub fn bearing(from: V3, to: V3) -> [f64; 2] {
    let (x, z) = (to[0] - from[0], to[2] - from[2]);
    [(-x).atan2(z).to_degrees(), x.hypot(z)]
}

/// A shell's way, tick by tick, and where it ends when `hit` stops it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Flight {
    pub points: Vec<V3>,
    pub ends: bool,
}

/// `hit` is asked for each tick's part of the way. Below `floor` nobody looks any more.
pub fn fly(
    from: V3,
    mut motion: V3,
    floor: f64,
    mut hit: impl FnMut(V3, V3) -> Option<V3>,
) -> Flight {
    let mut points = vec![from];
    let mut at = from;
    for _ in 0..LOST {
        let to: V3 = std::array::from_fn(|i| at[i] + motion[i]);
        if let Some(end) = hit(at, to) {
            points.push(end);
            return Flight { points, ends: true };
        }
        points.push(to);
        if to[1] < floor && motion[1] < 0.0 {
            break;
        }
        at = to;
        motion = fall(motion);
    }
    Flight {
        points,
        ends: false,
    }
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

/// The damage of canister fired at `from` along `dir` to one at `to`.
pub fn canister(damage: f64, reach: f64, from: V3, dir: V3, to: V3) -> f64 {
    let way: V3 = std::array::from_fn(|i| to[i] - from[i]);
    let far = way.iter().map(|a| a * a).sum::<f64>().sqrt();
    let ahead: f64 = (0..3).map(|i| way[i] * dir[i]).sum();
    // Right before the muzzle the angle says little.
    let wide = (far * far - ahead * ahead).max(0.0).sqrt();
    if far > reach || ahead <= 0.0 || wide > 0.8 && ahead < SWEEP * far {
        return 0.0;
    }
    damage * (1.0 - 0.75 * far / reach)
}

/// How far before the ground a shell bursts, if it does not burst on it.
pub fn bursts_before(load: Load) -> Option<f64> {
    match load {
        Load::Shrapnel { .. } => Some(BURSTS_BEFORE),
        Load::Star => Some(STAR_BEFORE),
        Load::Leaflets => Some(LEAFLETS_BEFORE),
        _ => None,
    }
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
    fn a_straight_shot_points_at_its_target() {
        let (from, to) = ([1.0, 70.0, 2.0], [31.0, 90.0, -18.0]);
        let way = way(straight(from, to).unwrap());
        let far = (0..3)
            .map(|i| f64::powi(to[i] - from[i], 2))
            .sum::<f64>()
            .sqrt();
        for i in 0..3 {
            assert!((from[i] + way[i] * far - to[i]).abs() < 1e-6);
        }
        assert_eq!(straight(from, from), None);
    }

    #[test]
    fn every_piece_has_a_shell_and_sane_numbers() {
        for p in PIECES {
            let shells = SHELLS.iter().any(|s| s.class == p.class);
            assert!(shells || p.class == Class::Belt, "{}", p.id);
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
        for p in PIECES.iter().filter(|p| p.rapid.is_none()) {
            let far = most(p.id);
            // The Eighty-Eight must reach what flies high, and the Paris Gun is for just this.
            let limit = match p.id {
                "paris_gun" => 2100.0,
                _ if p.fuse => 700.0,
                _ => 320.0,
            };
            assert!((80.0..limit).contains(&far), "{} {far}", p.id);
        }
        assert!(most("minenwerfer") > most("stokes_mortar"));
        assert!(most("big_bertha") > most("minenwerfer"));
        assert!(most("paris_gun") > 2000.0);
        // A mortar aimed higher lands nearer.
        let m = piece("stokes_mortar");
        assert!(range(m, 80.0) < range(m, 60.0) && range(m, 60.0) < range(m, 45.0));
    }

    #[test]
    fn a_shell_lands_where_the_piece_was_laid() {
        for p in PIECES {
            for (far, rise) in [(70.0, 0.0), (95.0, 12.0), (110.0, -15.0)] {
                let lay = lay(p, far, rise);
                if lay.reach != Reach::Good {
                    continue;
                }
                for up in &lay.ups {
                    assert!((p.low..=p.high).contains(up));
                    let dir = way([-90.0, *up]);
                    let from = dir.map(|v| v * p.muzzle);
                    let mut near = f64::INFINITY;
                    fly(from, dir.map(|v| v * p.speed), rise - 40.0, |a, b| {
                        for k in 0..=20 {
                            let t = f64::from(k) / 20.0;
                            let at: V3 = std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t);
                            near = near.min((at[0] - far).hypot(at[1] - rise));
                        }
                        None
                    });
                    assert!(near < 0.3, "{} at {up} misses {far} by {near}", p.id);
                }
            }
        }
    }

    #[test]
    fn a_target_out_of_reach_is_said_to_be() {
        let mortar = piece("stokes_mortar");
        assert_eq!(lay(mortar, 900.0, 0.0).reach, Reach::TooFar);
        // As far as it can: at its flattest.
        assert!(lay(mortar, 900.0, 0.0).ups[0] < 50.0);
        assert_eq!(lay(mortar, 4.0, 0.0).reach, Reach::TooNear);
        assert_eq!(lay(piece("french_75"), 5000.0, 0.0).reach, Reach::TooFar);
        assert!(
            PIECES
                .iter()
                .any(|p| lay(p, 120.0, 0.0).reach == Reach::Good)
        );
    }

    #[test]
    fn a_bearing_is_a_yaw() {
        let [yaw, far] = bearing([0.0; 3], [0.0, 9.0, 10.0]);
        assert!(yaw.abs() < 1e-9 && far == 10.0);
        for yaw in [-130.0, -20.0, 45.0, 170.0] {
            let d = way([yaw, 0.0]);
            assert!((bearing([0.0; 3], d)[0] - yaw).abs() < 1e-6);
        }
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
    fn canister_sweeps_what_is_before_the_gun() {
        let at = |to| canister(30.0, 40.0, [0.0; 3], [0.0, 0.0, 1.0], to);
        assert!(at([0.0, 0.0, 5.0]) > at([1.0, 0.0, 30.0]));
        assert!(at([1.0, 0.0, 30.0]) > 5.0);
        assert_eq!(at([0.0, 0.0, -3.0]), 0.0);
        assert_eq!(at([10.0, 0.0, 20.0]), 0.0);
        assert_eq!(at([0.0, 0.0, 41.0]), 0.0);
    }

    #[test]
    fn only_rocket_launchers_hold_more_than_one() {
        for p in PIECES {
            assert_eq!(p.salvo > 1, p.class == Class::Rocket, "{}", p.id);
            assert!(p.power > 0.5 && p.power < 2.0, "{}", p.id);
        }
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
