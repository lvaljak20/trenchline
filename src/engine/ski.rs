//! How skis glide. Speeds are in blocks a tick, along the ground.

pub type Way = [f64; 2];

/// What the skier does and stands on this tick.
#[derive(Debug, Clone, Copy)]
pub struct Run {
    /// The way the skier looks, flat and one long.
    pub look: Way,
    pub push: bool,
    pub brake: bool,
    /// Ski poles in hand, up to two.
    pub poles: usize,
    pub snow: bool,
    /// Blocks climbed since the skis last touched the ground: below 0 going downhill. None in the
    /// air.
    pub climbed: Option<f64>,
}

/// The speed a drop gives: half of what it would without the snow's drag. A climb takes less, or
/// every block of a hill would stop skis dead.
const DROP: f64 = 0.08;
const CLIMB: f64 = 0.03;
const DRAG: f64 = 0.992;
/// What the drag takes at any speed, so that a glide ends.
const STICTION: f64 = 0.0008;
const OFF_SNOW: f64 = 0.7;
const BRAKE: f64 = 0.86;
/// How far skis turn in a tick, in radians, and what a radian costs of the speed.
const TURN: f64 = 0.12;
const TURN_COST: f64 = 0.12;
/// Pushing helps up to this speed, by the poles in hand: on foot one walks 0.22 and runs 0.28.
const PUSHED: [f64; 3] = [0.30, 0.40, 0.50];
const PUSH: [f64; 3] = [0.014, 0.020, 0.028];
/// How fast one shuffles over bare ground.
const SHUFFLE: f64 = 0.07;
pub const FASTEST: f64 = 1.2;
const STILL: f64 = 0.004;

pub fn glide(speed: Way, run: &Run) -> Way {
    let fast = speed[0].hypot(speed[1]);
    let Some(climbed) = run.climbed else {
        return speed; // in the air nothing pushes and nothing brakes
    };
    let slope = if climbed > 0.0 { CLIMB } else { DROP };
    let mut v = (fast * fast - 2.0 * slope * climbed).max(0.0).sqrt();
    let push = run.push && !run.brake;
    if run.snow {
        v = v * DRAG - STICTION;
        let k = run.poles.min(2);
        if push && v < PUSHED[k] {
            v = (v + PUSH[k]).min(PUSHED[k]);
        }
    } else {
        v *= OFF_SNOW;
        if push {
            v = v.max(SHUFFLE);
        }
    }
    if run.brake {
        v *= BRAKE;
    }
    // From a standstill skis go the way they are pointed.
    let (now, want) = (speed[1].atan2(speed[0]), run.look[1].atan2(run.look[0]));
    let mut heading = want;
    if fast > STILL {
        let off = (want - now + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU)
            - std::f64::consts::PI;
        let turn = off.clamp(-TURN, TURN);
        heading = now + turn;
        v *= 1.0 - TURN_COST * turn.abs();
    }
    if v < STILL {
        return [0.0; 2];
    }
    let v = v.min(FASTEST);
    [heading.cos() * v, heading.sin() * v]
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLAT: Run = Run {
        look: [1.0, 0.0],
        push: false,
        brake: false,
        poles: 0,
        snow: true,
        climbed: Some(0.0),
    };

    fn fast(v: Way) -> f64 {
        v[0].hypot(v[1])
    }

    fn after(ticks: u32, mut v: Way, run: Run) -> Way {
        for _ in 0..ticks {
            v = glide(v, &run);
        }
        v
    }

    #[test]
    fn a_skier_who_does_nothing_on_the_flat_stays() {
        assert_eq!(after(20, [0.0; 2], FLAT), [0.0; 2]);
    }

    #[test]
    fn each_pole_pushes_faster_and_a_glide_ends() {
        let push = Run { push: true, ..FLAT };
        let [slow, one, quick] = [0, 1, 2].map(|poles| after(100, [0.0; 2], Run { poles, ..push }));
        assert!(fast(slow) > 0.25 && fast(one) > 1.2 * fast(slow) && fast(quick) > 1.2 * fast(one));
        assert_eq!(after(1200, quick, FLAT), [0.0; 2]);
    }

    #[test]
    fn downhill_is_fast_but_never_too_fast_and_uphill_slows() {
        let down = Run {
            climbed: Some(-0.3),
            ..FLAT
        };
        let v = after(200, [0.0; 2], down);
        assert!(fast(v) > 0.8 && fast(v) <= FASTEST);
        let up = Run {
            climbed: Some(1.0),
            ..FLAT
        };
        assert!(fast(glide([0.6, 0.0], &up)) < 0.56);
        assert_eq!(glide([0.2, 0.0], &up), [0.0; 2]);
    }

    #[test]
    fn a_pushing_skier_gets_up_a_hill_and_off_bare_ground() {
        let push = Run { push: true, ..FLAT };
        let top = after(100, [0.0; 2], push);
        let up = Run {
            climbed: Some(1.0),
            ..push
        };
        assert!(fast(glide(top, &up)) > 0.1);
        let grass = Run {
            snow: false,
            ..push
        };
        let slow = fast(after(20, [0.0; 2], grass));
        assert!(slow > 0.05 && slow < 0.1);
    }

    #[test]
    fn braking_and_bare_ground_stop_skis_soon() {
        let brake = Run {
            brake: true,
            ..FLAT
        };
        let grass = Run {
            snow: false,
            ..FLAT
        };
        assert_eq!(after(45, [1.0, 0.0], brake), [0.0; 2]);
        assert_eq!(after(20, [1.0, 0.0], grass), [0.0; 2]);
    }

    #[test]
    fn skis_turn_a_little_at_a_time_and_keep_going_in_the_air() {
        let left = Run {
            look: [0.0, 1.0],
            ..FLAT
        };
        let v = glide([0.5, 0.0], &left);
        assert!(v[0] > 0.45 && v[1] > 0.0);
        let v = after(20, v, left);
        assert!(v[1] > 0.3 && v[0].abs() < 0.02);
        let air = Run {
            climbed: None,
            look: [-1.0, 0.0],
            ..FLAT
        };
        assert_eq!(glide([0.5, 0.1], &air), [0.5, 0.1]);
    }
}
