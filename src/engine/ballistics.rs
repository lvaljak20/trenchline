//! Where a bullet goes and what it does.

use super::spec::{GunSpec, SpreadSpec};

pub type V3 = [f64; 3];

/// How the shooter stands. The server reads it from its own copy of the player.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Stance {
    pub aiming: bool,
    pub moving: bool,
    pub airborne: bool,
    pub crouching: bool,
}

/// Degrees a bullet may leave the line of sight.
pub fn spread(s: &SpreadSpec, stance: Stance) -> f64 {
    let mut degrees = if stance.aiming { s.aim } else { s.hip };
    if stance.moving {
        // Sights steady a walk, not a jump.
        degrees += s.moving * if stance.aiming { 0.25 } else { 1.0 };
    }
    if stance.airborne {
        degrees += s.airborne;
    }
    if stance.crouching {
        degrees *= s.crouch_multiplier;
    }
    degrees
}

/// Minecraft's look vector: yaw 0 is +z and turns clockwise from above, pitch 90 is down.
pub fn look(yaw: f64, pitch: f64) -> V3 {
    let (sy, cy) = yaw.to_radians().sin_cos();
    let (sp, cp) = pitch.to_radians().sin_cos();
    [-sy * cp, -sp, cy * cp]
}

/// A direction within `degrees` of the look, even over the disc. `u` and `v` are from 0 to 1.
pub fn scatter(yaw: f64, pitch: f64, degrees: f64, u: f64, v: f64) -> V3 {
    let forward = look(yaw, pitch);
    // Level with the ground whatever the pitch, so looking straight up or down is no special case.
    let right = look(yaw + 90.0, 0.0);
    let up = [
        right[1] * forward[2] - right[2] * forward[1],
        right[2] * forward[0] - right[0] * forward[2],
        right[0] * forward[1] - right[1] * forward[0],
    ];
    let r = degrees.to_radians().tan() * u.sqrt();
    let (s, c) = (v * std::f64::consts::TAU).sin_cos();
    let d: V3 = std::array::from_fn(|i| forward[i] + right[i] * r * c + up[i] * r * s);
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    d.map(|x| x / len)
}

pub fn along(from: V3, dir: V3, distance: f64) -> V3 {
    std::array::from_fn(|i| from[i] + dir[i] * distance)
}

/// Whether a hit at height `y` is on the head of a body from `feet` to `top` with eyes at `eyes`.
/// The head reaches as far below the eyes as it does above them.
pub fn is_head(y: f64, feet: f64, eyes: f64, top: f64) -> bool {
    let above = (top - eyes).max(0.0);
    // A creature with its eyes low in its body (a cow, a spider) has no head to tell apart.
    if eyes - feet < (top - feet) * 0.75 {
        return false;
    }
    y >= eyes - above.max(0.18)
}

pub fn damage(gun: &GunSpec, distance: f64, head: bool) -> f64 {
    let span = (gun.range - gun.falloff_start).max(f64::EPSILON);
    let t = ((distance - gun.falloff_start) / span).clamp(0.0, 1.0);
    let base = gun.damage * (1.0 - t * (1.0 - gun.falloff_end_multiplier));
    if head {
        base * gun.headshot_multiplier
    } else {
        base
    }
}

/// SplitMix64: small, and good enough to scatter bullets.
#[derive(Debug, Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::weapons::LEE_ENFIELD as GUN;

    fn angle(a: V3, b: V3) -> f64 {
        (a[0] * b[0] + a[1] * b[1] + a[2] * b[2])
            .clamp(-1.0, 1.0)
            .acos()
            .to_degrees()
    }

    fn near(a: V3, b: V3) {
        assert!((0..3).all(|i| (a[i] - b[i]).abs() < 1e-9), "{a:?} {b:?}");
    }

    #[test]
    fn looks_as_minecraft_does() {
        near(look(0.0, 0.0), [0.0, 0.0, 1.0]);
        near(look(90.0, 0.0), [-1.0, 0.0, 0.0]);
        near(look(0.0, 90.0), [0.0, -1.0, 0.0]);
    }

    #[test]
    fn bullets_stay_inside_the_spread_at_every_pitch() {
        let mut rng = Rng::new(7);
        for pitch in [-90.0, -45.0, 0.0, 30.0, 90.0] {
            let mut widest: f64 = 0.0;
            for _ in 0..2000 {
                let d = scatter(33.0, pitch, 3.0, rng.unit(), rng.unit());
                widest = widest.max(angle(d, look(33.0, pitch)));
            }
            assert!(
                widest <= 3.0 + 1e-6 && widest > 2.8,
                "{widest} at pitch {pitch}"
            );
        }
    }

    #[test]
    fn aiming_is_steadier_and_jumping_is_not() {
        let s = |aiming, moving, airborne, crouching| {
            spread(
                &GUN.spread,
                Stance {
                    aiming,
                    moving,
                    airborne,
                    crouching,
                },
            )
        };
        assert!(s(true, false, false, false) < 0.2);
        assert!(s(false, false, false, true) < s(false, false, false, false));
        assert!(s(false, true, false, false) > s(false, false, false, false));
        assert!(s(true, false, true, false) > 3.0);
    }

    #[test]
    fn damage_falls_with_distance() {
        assert_eq!(damage(&GUN, 10.0, false), GUN.damage);
        assert_eq!(
            damage(&GUN, 10.0, true),
            GUN.damage * GUN.headshot_multiplier
        );
        let far = damage(&GUN, GUN.range, false);
        assert!((far - GUN.damage * GUN.falloff_end_multiplier).abs() < 1e-9);
        assert_eq!(damage(&GUN, 9999.0, false), far);
    }

    #[test]
    fn two_body_shots_or_one_head_shot_kill_an_unarmoured_player() {
        assert!(damage(&GUN, 20.0, false) < 20.0);
        assert!(2.0 * damage(&GUN, 20.0, false) >= 20.0);
        assert!(damage(&GUN, 20.0, true) >= 20.0);
    }

    #[test]
    fn heads() {
        // A player: 1.8 tall, eyes at 1.62.
        assert!(is_head(1.7, 0.0, 1.62, 1.8));
        assert!(is_head(1.5, 0.0, 1.62, 1.8));
        assert!(!is_head(1.3, 0.0, 1.62, 1.8));
        // A spider: 0.9 tall, eyes at 0.65.
        assert!(!is_head(0.85, 0.0, 0.65, 0.9));
    }

    #[test]
    fn random_numbers_are_spread_out() {
        let mut rng = Rng::new(1);
        let mean = (0..10_000).map(|_| rng.unit()).sum::<f64>() / 10_000.0;
        assert!((mean - 0.5).abs() < 0.02, "{mean}");
    }
}
