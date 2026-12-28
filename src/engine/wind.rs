//! The wind: the same everywhere, turning slowly, stronger in rain. It carries gas and smoke.

use std::collections::HashSet;
use std::f64::consts::TAU;

use super::cloud::Cell;

/// Where it blows to at this time of the world, x and z, in blocks a second.
/// `wet`: 0 when dry, 1 in rain, 2 in a thunderstorm.
pub fn wind(time: i64, wet: u8) -> [f64; 2] {
    let t = time as f64;
    let turn = 0.5 * (t / 19_000.0).sin() + 0.21 * (t / 5_300.0).sin() + 0.06 * (t / 900.0).sin();
    let gust = 0.24 + 0.10 * (t / 2_700.0).sin() + 0.04 * (t / 210.0).sin();
    let speed = gust * (1.0 + f64::from(wet));
    let (z, x) = (TAU * turn).sin_cos();
    [x * speed, z * speed]
}

pub fn speed([x, z]: [f64; 2]) -> f64 {
    x.hypot(z)
}

/// The point of the compass it blows to. North is -z.
pub fn point([x, z]: [f64; 2]) -> &'static str {
    const POINTS: [&str; 8] = ["n", "ne", "e", "se", "s", "sw", "w", "nw"];
    let part = (x.atan2(-z) / TAU * 8.0).round().rem_euclid(8.0);
    POINTS[part as usize % 8]
}

/// A cloud's blocks, one step on. What has no way on stays, so it gathers before a wall.
pub fn pushed(cells: &[Cell], step: [i32; 2], open: impl Fn(Cell, Cell) -> bool) -> Vec<Cell> {
    let mut order: Vec<usize> = (0..cells.len()).collect();
    // Those farthest downwind go first and make room.
    order.sort_by_key(|i| -(cells[*i][0] * step[0] + cells[*i][2] * step[1]));
    let mut taken: HashSet<Cell> = cells.iter().copied().collect();
    let mut out = cells.to_vec();
    for i in order {
        let from = cells[i];
        let to = [from[0] + step[0], from[1], from[2] + step[1]];
        if !taken.contains(&to) && open(from, to) {
            taken.remove(&from);
            taken.insert(to);
            out[i] = to;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_never_stops_and_never_storms_off() {
        for time in (0..200_000).step_by(700) {
            let dry = speed(wind(time, 0));
            assert!((0.09..0.4).contains(&dry), "{dry}");
            assert!(speed(wind(time, 2)) > dry * 2.9);
        }
    }

    #[test]
    fn it_turns_slowly() {
        for time in (0..100_000).step_by(100) {
            let [a, b] = [wind(time, 0), wind(time + 100, 0)];
            let cos = (a[0] * b[0] + a[1] * b[1]) / speed(a) / speed(b);
            assert!(cos > 0.97, "{cos}");
        }
    }

    #[test]
    fn the_compass_is_right() {
        assert_eq!(point([0.0, -1.0]), "n");
        assert_eq!(point([1.0, 0.0]), "e");
        assert_eq!(point([-1.0, 1.0]), "sw");
        assert_eq!(point([-0.05, -1.0]), "n");
    }

    #[test]
    fn a_cloud_moves_whole_and_gathers_at_a_wall() {
        let row: Vec<Cell> = (0..4).map(|x| [x, 5, 0]).collect();
        let on = pushed(&row, [1, 0], |_, _| true);
        assert_eq!(on, [[1, 5, 0], [2, 5, 0], [3, 5, 0], [4, 5, 0]]);
        let stopped = pushed(&row, [1, 0], |_, to| to[0] < 4);
        assert_eq!(stopped, row);
    }
}
