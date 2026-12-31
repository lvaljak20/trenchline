//! A barrage balloon on its cable: what flies into it, and what hits it.

use super::ballistics::V3;

/// How high over the winch the cable ends, in blocks.
pub const HIGH: f64 = 30.0;
/// From the end of the cable to the middle of the balloon, and half the balloon's length and height.
pub const MIDDLE: f64 = 4.0;
const LONG: f64 = 5.0;
const TALL: f64 = 2.0;
/// Who flies past the cable this near is caught in it.
const CATCHES: f64 = 1.7;
/// The low end of the cable that one can walk under, in blocks.
const LOW: f64 = 2.5;
/// Bullets that bring it down.
pub const HOLES: f64 = 14.0;

/// How near the line from `a` to `b` comes to the middle of a balloon this large, 1 at its skin.
/// `more` makes it larger, in blocks.
fn nearest(a: V3, b: V3, middle: V3, more: f64) -> f64 {
    let size = [LONG + more, TALL + more, LONG + more];
    let [a, b]: [V3; 2] = [a, b].map(|p| std::array::from_fn(|i| (p[i] - middle[i]) / size[i]));
    let way: V3 = std::array::from_fn(|i| b[i] - a[i]);
    let long: f64 = way.iter().map(|v| v * v).sum();
    let on: f64 = -(0..3).map(|i| a[i] * way[i]).sum::<f64>();
    let t = if long < 1e-12 {
        0.0
    } else {
        (on / long).clamp(0.0, 1.0)
    };
    (0..3)
        .map(|i| (a[i] + way[i] * t).powi(2))
        .sum::<f64>()
        .sqrt()
}

fn middle(winch: V3, high: f64) -> V3 {
    [winch[0], winch[1] + high + MIDDLE, winch[2]]
}

/// Whether a bullet on this line goes through the balloon.
pub fn hit(a: V3, b: V3, winch: V3, high: f64) -> bool {
    nearest(a, b, middle(winch, high), 0.0) <= 1.0
}

/// Whether a blast reaches it.
pub fn reached(at: V3, radius: f64, winch: V3, high: f64) -> bool {
    nearest(at, at, middle(winch, high), radius * 0.6) <= 1.0
}

/// Whether one who flew from `a` to `b` in a tick is caught in the cable or on the balloon.
pub fn caught(a: V3, b: V3, winch: V3, high: f64) -> bool {
    if nearest(a, b, middle(winch, high), 0.5) <= 1.0 {
        return true;
    }
    let way = [b[0] - a[0], b[2] - a[2]];
    let to = [winch[0] - a[0], winch[2] - a[2]];
    let long = way[0] * way[0] + way[1] * way[1];
    let t = if long < 1e-12 {
        0.0
    } else {
        ((way[0] * to[0] + way[1] * to[1]) / long).clamp(0.0, 1.0)
    };
    let off = (to[0] - way[0] * t).hypot(to[1] - way[1] * t);
    let y = a[1] + (b[1] - a[1]) * t - winch[1];
    off <= CATCHES && (LOW..=high + MIDDLE).contains(&y)
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINCH: V3 = [0.0, 64.0, 0.0];

    #[test]
    fn the_cable_catches_who_flies_through_it() {
        let y = 80.0;
        assert!(caught([-1.0, y, 0.5], [1.0, y, 0.5], WINCH, HIGH));
        // Two ticks of a fast flight lie on both sides of it.
        assert!(caught([-9.0, y, 0.0], [9.0, y, 0.0], WINCH, HIGH));
        assert!(!caught([-9.0, y, 4.0], [9.0, y, 4.0], WINCH, HIGH));
        assert!(!caught([-1.0, 65.0, 0.0], [1.0, 65.0, 0.0], WINCH, HIGH));
        assert!(!caught([-1.0, 120.0, 0.0], [1.0, 120.0, 0.0], WINCH, HIGH));
    }

    #[test]
    fn a_bullet_must_go_through_the_balloon() {
        let up = 64.0 + HIGH + MIDDLE;
        assert!(hit(
            [-40.0, 64.0, 0.0],
            [40.0, 2.0 * up - 64.0, 0.0],
            WINCH,
            HIGH
        ));
        assert!(!hit([-40.0, 64.0, 0.0], [40.0, 64.0, 0.0], WINCH, HIGH));
        // One that ends before it does nothing.
        assert!(!hit([-40.0, up, 0.0], [-20.0, up, 0.0], WINCH, HIGH));
        assert!(reached([0.0, up - 4.0, 0.0], 5.0, WINCH, HIGH));
        assert!(!reached([0.0, 64.0, 0.0], 5.0, WINCH, HIGH));
    }
}
