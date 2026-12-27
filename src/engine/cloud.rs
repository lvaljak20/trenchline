//! Clouds of gas, smoke and fire: where they spread, how long they last and what they do.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

pub type Cell = [i32; 3];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Smoke,
    Fire,
    Tear,
    Chlorine,
    Phosgene,
    Mustard,
}

/// Ticks in which a cloud grows to its full size.
const GROWS: i64 = 50;
/// The share of its life in which it fades.
const FADES: f64 = 0.3;

impl Kind {
    /// The ticks it lasts.
    pub fn lasts(self) -> i64 {
        match self {
            Kind::Smoke | Kind::Tear => 400,
            Kind::Fire => 240,
            Kind::Chlorine | Kind::Phosgene => 500,
            Kind::Mustard => 1800,
        }
    }

    /// The most blocks it fills.
    pub fn size(self) -> usize {
        match self {
            Kind::Fire => 45,
            Kind::Mustard => 160,
            _ => 260,
        }
    }

    /// Whether a gas mask is of use.
    pub fn is_gas(self) -> bool {
        !matches!(self, Kind::Smoke | Kind::Fire)
    }

    /// What it costs to go a block down, sideways and up. Heavy gas sinks into trenches.
    fn costs(self) -> [u32; 3] {
        match self {
            Kind::Smoke => [2, 2, 2],
            Kind::Fire => [1, 2, 40],
            _ => [1, 2, 5],
        }
    }

    /// How many of its blocks, nearest first, are filled at this age.
    pub fn filled(self, cells: usize, age: i64) -> usize {
        let (age, lasts) = (age as f64, self.lasts() as f64);
        let grown = ((age + 5.0) / GROWS as f64).min(1.0);
        let left = ((lasts - age) / (lasts * FADES)).clamp(0.0, 1.0);
        (cells as f64 * grown.min(left)).ceil() as usize
    }
}

/// The blocks a cloud let out at `from` fills, in the order it reaches them. `open` tells whether
/// it can pass from one block to the next one.
pub fn spread(kind: Kind, from: Cell, open: impl Fn(Cell, Cell) -> bool) -> Vec<Cell> {
    let [down, side, up] = kind.costs();
    let ways = [
        ([0, -1, 0], down),
        ([1, 0, 0], side),
        ([-1, 0, 0], side),
        ([0, 0, 1], side),
        ([0, 0, -1], side),
        ([0, 1, 0], up),
    ];
    let mut best = HashMap::from([(from, 0)]);
    let mut next = BinaryHeap::from([Reverse((0, from))]);
    let mut out = Vec::new();
    while let Some(Reverse((cost, at))) = next.pop() {
        if cost > best[&at] {
            continue;
        }
        out.push(at);
        if out.len() >= kind.size() {
            break;
        }
        for (way, more) in ways {
            let to: Cell = std::array::from_fn(|i| at[i] + way[i]);
            let cost = cost + more;
            if best.get(&to).is_none_or(|b| cost < *b) && open(at, to) {
                best.insert(to, cost);
                next.push(Reverse((cost, to)));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const GASES: [Kind; 4] = [Kind::Tear, Kind::Chlorine, Kind::Phosgene, Kind::Mustard];

    #[test]
    fn gas_sinks_into_a_trench() {
        // Flat ground at y = 0 with a trench three deep at x from 2 to 3.
        let air = |c: Cell| c[1] >= if (2..=3).contains(&c[0]) { -3 } else { 0 };
        for kind in GASES {
            let cells = spread(kind, [0, 0, 0], |_, to| air(to));
            assert!(cells.contains(&[2, -3, 0]));
            assert!(cells.iter().all(|c| air(*c)));
            let highest = cells.iter().map(|c| c[1]).max().unwrap();
            assert!(highest <= 4, "{kind:?} rises to {highest}");
        }
    }

    #[test]
    fn walls_hold_it() {
        let room = |c: Cell| c.iter().all(|v| (0..3).contains(v));
        let cells = spread(Kind::Smoke, [1, 1, 1], |_, to| room(to));
        assert_eq!(cells.len(), 27);
        assert_eq!(cells[0], [1, 1, 1]);
    }

    #[test]
    fn it_stops_at_its_size_with_no_block_twice() {
        let cells = spread(Kind::Chlorine, [0; 3], |_, _| true);
        assert_eq!(cells.len(), Kind::Chlorine.size());
        let once: std::collections::HashSet<_> = cells.iter().collect();
        assert_eq!(once.len(), cells.len());
    }

    #[test]
    fn it_grows_stays_and_fades() {
        for kind in [Kind::Smoke, Kind::Fire].into_iter().chain(GASES) {
            assert!(kind.filled(100, 0) > 0);
            assert!(kind.filled(100, 0) < 100);
            assert_eq!(kind.filled(100, GROWS), 100);
            assert!(kind.filled(100, kind.lasts() - 10) < 50);
            assert_eq!(kind.filled(100, kind.lasts()), 0);
        }
    }
}
