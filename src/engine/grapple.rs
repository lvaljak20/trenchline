//! The grappling hook's rules: how it flies, and how its owner moves on the rope.

use super::ballistics::V3;

/// The rope's length, in blocks.
pub const LONG: f64 = 24.0;
/// Blocks a tick at which it leaves the hand.
pub const SPEED: f64 = 1.35;
const FALLS: f64 = 0.06;
const DRAG: f64 = 0.99;
/// How far over the feet the hands hold the rope, and how far from the wall one hangs.
pub const HANDS: f64 = 1.7;
const ASIDE: f64 = 0.4;
/// Blocks a tick: up the rope, down it, over the edge, and in to the wall while hanging.
const CLIMBS: f64 = 0.13;
const SLIDES: f64 = 0.24;
const OVER: f64 = 0.25;
const SWINGS: f64 = 0.12;

/// Where the hook is after a tick, and its motion then. The rope ends its flight at its length.
pub fn fly(hand: V3, at: V3, motion: V3) -> (V3, V3) {
    let to: V3 = std::array::from_fn(|i| at[i] + motion[i]);
    if far(hand, to) > LONG {
        // It falls from where the rope held it.
        let down = [0.0, motion[1].min(0.0) - FALLS, 0.0];
        return (std::array::from_fn(|i| at[i] + down[i]), down);
    }
    let next = [
        motion[0] * DRAG,
        (motion[1] - FALLS) * DRAG,
        motion[2] * DRAG,
    ];
    (to, next)
}

pub fn far(a: V3, b: V3) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt()
}

/// What the one on the rope does.
#[derive(Debug, Clone, Copy, Default)]
pub struct Keys {
    pub climb: bool,
    pub slide: bool,
    /// Stands on something.
    pub stands: bool,
}

/// How the rope moves its owner this tick. `out` is the way from the wall that the hook holds.
/// None when they walk or fall as ever.
pub fn climb(feet: V3, hook: V3, out: [f64; 2], keys: Keys) -> Option<V3> {
    if keys.stands && (!keys.climb || feet[1] > hook[1] - 0.6) {
        return None;
    }
    let to = [
        hook[0] + out[0] * ASIDE - feet[0],
        hook[2] + out[1] * ASIDE - feet[2],
    ];
    let flat = to[0].hypot(to[1]);
    if feet[1] >= hook[1] {
        // Over the edge, and down onto it.
        let on = keys.climb && flat < 2.0;
        return on.then(|| [-out[0] * OVER, -0.04, -out[1] * OVER]);
    }
    let aside = |most: f64| {
        let k = (flat * 0.3).min(most) / flat.max(1e-6);
        [to[0] * k, to[1] * k]
    };
    let up = hook[1] - HANDS - feet[1];
    if keys.climb {
        if up < 0.4 && flat < 0.7 {
            let [x, z] = aside(CLIMBS);
            return Some([x, CLIMBS, z]);
        }
        // To a place where the hands reach the hook.
        let long = flat.hypot(up).max(1e-6);
        let k = CLIMBS.min(long) / long;
        return Some([to[0] * k, up.max(0.05) * k, to[1] * k]);
    }
    let [x, z] = aside(SWINGS);
    let slack = far([feet[0], feet[1] + HANDS, feet[2]], hook) < LONG;
    let down = if keys.slide && slack { -SLIDES } else { 0.0 };
    Some([x, down, z])
}

#[cfg(test)]
mod tests {
    use super::*;

    const UP: Keys = Keys {
        climb: true,
        slide: false,
        stands: false,
    };

    #[test]
    fn a_throw_ends_within_the_rope() {
        let hand = [0.0, 70.0, 0.0];
        for pitch in [0.0_f64, 20.0, 45.0, 70.0, 89.0] {
            let (sin, cos) = pitch.to_radians().sin_cos();
            let (mut at, mut v) = (hand, [cos * SPEED, sin * SPEED, 0.0]);
            for _ in 0..200 {
                (at, v) = fly(hand, at, v);
                if at[1] < 68.0 {
                    break;
                }
                assert!(far(hand, at) < LONG + 2.0, "{pitch}: {at:?}");
            }
            assert!(at[1] < 68.0, "{pitch} comes down");
        }
    }

    /// From the ground beside a wall, or from some way off, the climber ends on top of it.
    #[test]
    fn a_climber_gets_over_the_edge() {
        let hook = [10.0, 80.0, 0.5];
        for start in [9.3, 2.0] {
            let mut feet = [start, 64.0, 0.5];
            let mut stands = true;
            let mut ticks = 0;
            while !(feet[0] > 9.9 && feet[1] <= 80.0) {
                let v = climb(feet, hook, [-1.0, 0.0], Keys { stands, ..UP }).unwrap();
                // The wall, for a body 0.6 wide: it holds up who is over it and stops who is beside it.
                let over = feet[0] > 9.7;
                feet = std::array::from_fn(|i| feet[i] + v[i]);
                if over {
                    feet[1] = feet[1].max(80.0);
                } else if feet[1] < 80.0 {
                    feet[0] = feet[0].min(9.7);
                }
                stands = false;
                ticks += 1;
                assert!(ticks < 400, "stuck at {feet:?}");
            }
            assert!(ticks > 60, "no rocket: {ticks}");
        }
    }

    #[test]
    fn one_hangs_slides_and_stands() {
        let hook = [10.0, 80.0, 0.5];
        let still = Keys::default();
        let v = climb([9.6, 72.0, 0.5], hook, [-1.0, 0.0], still).unwrap();
        assert_eq!(v[1], 0.0);
        let slides = Keys {
            slide: true,
            ..still
        };
        assert!(climb([9.6, 72.0, 0.5], hook, [-1.0, 0.0], slides).unwrap()[1] < 0.0);
        // At the end of the rope one goes no further.
        let low = [9.6, 80.0 - LONG - HANDS, 0.5];
        assert_eq!(climb(low, hook, [-1.0, 0.0], slides).unwrap()[1], 0.0);
        let stands = Keys {
            stands: true,
            ..still
        };
        assert_eq!(climb([9.0, 64.0, 0.5], hook, [-1.0, 0.0], stands), None);
        // On top, jumping is jumping.
        let jumps = Keys { stands: true, ..UP };
        assert_eq!(climb([10.5, 80.0, 0.5], hook, [-1.0, 0.0], jumps), None);
    }
}
