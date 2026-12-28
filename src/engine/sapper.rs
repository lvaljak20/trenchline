//! What an engineer builds and digs: which blocks a spade takes, where wire and a bridge go, and
//! which earth over a tunnel comes down.

use super::crater::Cell;

/// Blocks that a spade digs forward in one go, and how deep and wide.
const FORWARD: i32 = 3;
const DEEP: i32 = 2;
/// The most wires of one use, and the most decks of a bridge.
pub const RUN: usize = 8;
pub const SPAN: usize = 12;
/// The highest tunnel that props reach the roof of.
pub const TALL: usize = 4;
/// How far to each side a prop holds the earth up.
pub const HOLDS: i32 = 2;
/// Under more earth than this a tunnel is safe.
const THICK: i32 = 9;

/// The way of the compass that one looks.
pub fn facing(yaw: f64) -> [i32; 2] {
    match (yaw / 90.0).round().rem_euclid(4.0) as i32 {
        0 => [0, 1],
        1 => [-1, 0],
        2 => [0, -1],
        _ => [1, 0],
    }
}

/// The blocks that a spade takes that is used on `at`, in their order. From above it digs a piece
/// of trench, two wide and two deep; against a face it digs forward from the height of the `feet`,
/// as wide as a trench under the sky, and as narrow as a tunnel under the ground.
pub fn trench(at: Cell, above: bool, feet: i32, to: [i32; 2], sky: bool) -> Vec<Cell> {
    let side = [-to[1], to[0]];
    let wide = if above || sky { 2 } else { 1 };
    let heights: Vec<i32> = if above {
        (0..DEEP).map(|d| at[1] - d).collect()
    } else {
        (0..DEEP).rev().map(|d| feet + d).collect()
    };
    let mut out = Vec::new();
    for n in 0..FORWARD {
        for y in &heights {
            for w in 0..wide {
                let (x, z) = (n * to[0] + w * side[0], n * to[1] + w * side[1]);
                out.push([at[0] + x, *y, at[2] + z]);
            }
        }
    }
    out
}

/// Where a run of wire lies from `from` on: up and down the ground by one block at a time.
pub fn run(
    from: Cell,
    to: [i32; 2],
    most: usize,
    open: impl Fn(Cell) -> bool,
    solid: impl Fn(Cell) -> bool,
) -> Vec<Cell> {
    let mut out = Vec::new();
    let mut y = from[1];
    for n in 0..most.min(RUN) as i32 {
        let (x, z) = (from[0] + n * to[0], from[2] + n * to[1]);
        let lies = |y: &i32| open([x, *y, z]) && solid([x, *y - 1, z]);
        let Some(at) = [y, y + 1, y - 1].into_iter().find(lies) else {
            break;
        };
        y = at;
        out.push([x, y, z]);
    }
    out
}

/// The decks of a bridge from the edge at `edge` on. None if there is no other side near enough.
pub fn span(edge: Cell, to: [i32; 2], open: impl Fn(Cell) -> bool) -> Option<Vec<Cell>> {
    let at = |n: i32| [edge[0] + n * to[0], edge[1], edge[2] + n * to[1]];
    // From a little behind the edge it is still meant.
    let first = (0..=2).find(|n| open(at(*n)))?;
    let cells: Vec<Cell> = (first..)
        .map(at)
        .take_while(|c| open(*c))
        .take(SPAN + 1)
        .collect();
    (cells.len() <= SPAN).then_some(cells)
}

/// The props that stand between the floor and the roof at `from`, from below. None if there is no
/// roof within reach.
pub fn column(from: Cell, open: impl Fn(Cell) -> bool) -> Option<Vec<Cell>> {
    let at = |y: i32| [from[0], from[1] + y, from[2]];
    let most = TALL as i32;
    if !open(from) {
        return None;
    }
    let low = (1..=most).find(|n| !open(at(-n)))?;
    let high = (1..=most).find(|n| !open(at(*n)))?;
    let cells: Vec<Cell> = (1 - low..high).map(at).collect();
    (cells.len() <= TALL).then_some(cells)
}

/// What there is at a place, for the earth over a tunnel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ground {
    Open,
    Earth,
    /// Stone, and what is built.
    Holds,
}

/// The lowest earth over the first hollow below `from`, and how many blocks of it there are up to
/// the open. None if there is no hollow, or something else than earth over it.
pub fn roof(from: Cell, depth: i32, at: impl Fn(Cell) -> Ground) -> Option<(Cell, i32)> {
    let [x, top, z] = from;
    let mut thick = 0;
    for y in (top - depth..=top).rev() {
        match at([x, y, z]) {
            Ground::Open if thick > 0 => {
                return (thick <= THICK).then_some(([x, y + 1, z], thick));
            }
            Ground::Open => {}
            Ground::Earth => thick += 1,
            Ground::Holds => return None,
        }
    }
    None
}

/// How likely earth comes down that is so far from a blast that reaches so far.
pub fn falls(far: f64, reach: f64) -> f64 {
    ((1.0 - far / reach.max(1e-6)) * 1.7).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spade_digs_a_piece_of_trench() {
        let all = trench([0, 64, 0], true, 65, [0, 1], true);
        assert_eq!((all.len(), all[0]), (12, [0, 64, 0]));
        assert!(all.iter().all(|c| (63..=64).contains(&c[1])));
        // Looking south, right is west.
        assert!(all.contains(&[-1, 63, 2]));
    }

    #[test]
    fn under_the_ground_it_digs_a_tunnel() {
        let all = trench([5, 41, 0], false, 40, [1, 0], false);
        assert_eq!(all.len(), 6);
        assert!(all.iter().all(|c| c[2] == 0 && (40..=41).contains(&c[1])));
        assert_eq!(trench([5, 41, 0], false, 40, [1, 0], true).len(), 12);
    }

    #[test]
    fn wire_follows_the_ground() {
        // Steps of one up at x 2, and a drop of three at x 5.
        let floor = |x: i32| {
            if x < 2 {
                63
            } else if x < 5 {
                64
            } else {
                60
            }
        };
        let all = run(
            [0, 64, 0],
            [1, 0],
            99,
            |c| c[1] > floor(c[0]),
            |c| c[1] <= floor(c[0]),
        );
        assert_eq!(
            all,
            [[0, 64, 0], [1, 64, 0], [2, 65, 0], [3, 65, 0], [4, 65, 0]]
        );
    }

    #[test]
    fn a_bridge_needs_another_side() {
        let gap = |wide: i32| move |c: Cell| (1..=wide).contains(&c[0]);
        assert_eq!(span([0; 3], [1, 0], gap(4)).unwrap().len(), 4);
        assert_eq!(span([-1, 0, 0], [1, 0], gap(4)).unwrap().len(), 4);
        assert!(span([0; 3], [1, 0], gap(13)).is_none());
        assert!(span([0; 3], [1, 0], |_| false).is_none());
    }

    #[test]
    fn props_stand_from_the_floor_to_the_roof() {
        let hall = |tall: i32| move |c: Cell| (0..tall).contains(&c[1]);
        for y in 0..3 {
            let all = column([5, y, 5], hall(3)).unwrap();
            assert_eq!(all, [[5, 0, 5], [5, 1, 5], [5, 2, 5]]);
        }
        assert_eq!(column([5, 0, 5], hall(4)).unwrap().len(), 4);
        assert_eq!(column([5, 0, 5], hall(5)), None);
        assert_eq!(column([5, 3, 5], hall(3)), None);
    }

    #[test]
    fn earth_over_a_hollow_is_found() {
        let at = |c: Cell| match c[1] {
            60..=63 => Ground::Earth,
            50..=59 | 64.. => Ground::Open,
            _ => Ground::Holds,
        };
        assert_eq!(roof([0, 66, 0], 14, at), Some(([0, 60, 0], 4)));
        // Planks under it hold it up.
        let held = |c: Cell| if c[1] == 60 { Ground::Holds } else { at(c) };
        assert_eq!(roof([0, 66, 0], 14, held), None);
        assert_eq!(roof([0, 63, 0], 2, at), None);
        assert_eq!((falls(0.0, 6.0), falls(6.0, 6.0)), (1.0, 0.0));
    }
}
