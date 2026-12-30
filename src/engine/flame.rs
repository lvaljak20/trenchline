//! The stream of a flamethrower: burning fuel that flies like water from a hose.

use super::ballistics::V3;

/// Blocks a second that the fuel leaves the wand at.
pub const SPEED: f64 = 26.0;
/// How far it has sunk after `REACH` blocks.
const SINKS: f64 = 3.2;
const REACH: f64 = 20.0;
/// The straight pieces it is followed in.
const PIECES: usize = 8;

/// Where fuel is that has gone `far` blocks.
pub fn at(from: V3, dir: V3, far: f64) -> V3 {
    let sunk = SINKS * (far / REACH).powi(2);
    std::array::from_fn(|i| from[i] + dir[i] * far - if i == 1 { sunk } else { 0.0 })
}

/// How wide the fire is there, from its middle.
pub fn wide(far: f64) -> f64 {
    0.12 + 0.05 * far
}

/// How far along it each piece of the stream begins and ends.
pub fn pieces(range: f64) -> impl Iterator<Item = [f64; 2]> {
    let each = range / PIECES as f64;
    (0..PIECES).map(move |n| [n as f64 * each, (n + 1) as f64 * each])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_falls_faster_the_farther_it_goes() {
        let y = |far| at([0.0; 3], [0.0, 0.0, 1.0], far)[1];
        assert!(y(5.0) > -0.3 && y(20.0) < -3.0);
        assert!(y(10.0) - y(15.0) < y(15.0) - y(20.0));
    }

    #[test]
    fn the_pieces_join() {
        let all: Vec<_> = pieces(20.0).collect();
        assert_eq!((all[0][0], all[all.len() - 1][1]), (0.0, 20.0));
        assert!(all.windows(2).all(|w| w[0][1] == w[1][0]));
    }
}
