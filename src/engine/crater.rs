//! What a blast tears out of the ground: how strong it is, which blocks it is too weak for, and
//! which it reaches.

use std::collections::HashMap;

use super::ballistics::{Rng, V3};

pub type Cell = [i32; 3];

/// How strong a blast is, and the hardest block that it breaks (the game's explosion resistance).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dig {
    pub power: f64,
    pub hardest: f64,
}

/// By the damage at a blast's middle. A grenade moves loose earth, glass and leaves. A field shell
/// digs a crater and breaks walls. Only the heaviest get through a bunker.
pub fn dig(damage: f64) -> Dig {
    if damage <= 30.0 {
        return Dig {
            power: 1.5,
            hardest: 0.65,
        };
    }
    const BY: [[f64; 2]; 5] = [
        [30.0, 2.0],
        [40.0, 3.8],
        [80.0, 5.4],
        [110.0, 8.0],
        [160.0, 9.0],
    ];
    let damage = damage.min(160.0);
    let step = BY.windows(2).find(|w| damage <= w[1][0]);
    let power = step.map_or(BY[4][1], |w| {
        let t = (damage - w[0][0]) / (w[1][0] - w[0][0]);
        w[0][1] + (w[1][1] - w[0][1]) * t
    });
    let hardest = match damage {
        d if d < 65.0 => 10.0,
        d if d < 100.0 => 20.0,
        _ => 70.0,
    };
    Dig { power, hardest }
}

/// What a blast loses in a block of open air.
const THINS: f64 = 0.6;
const STEP: f64 = 0.3;
/// No blast is felt by blocks further off.
pub const MOST: i32 = 13;
/// Right at it, a blast breaks what is this many times as hard.
const DIRECT: f64 = 1.5;
const CLOSE: f64 = 1.6;

/// What it loses in a block of this resistance. Hard ones take a lot, though not as much more as
/// their number says.
fn takes(resistance: f64) -> f64 {
    resistance.max(0.0).powf(0.6)
}

/// How far blocks have to be known.
pub fn reach(dig: Dig) -> i32 {
    ((dig.power * 1.15 / THINS).ceil() as i32 + 1).min(MOST)
}

/// The blocks that a blast at `at` breaks, the nearest first. `resists`: None for air.
pub fn crater(rng: &mut Rng, at: V3, dig: Dig, resists: impl Fn(Cell) -> Option<f64>) -> Vec<Cell> {
    const SIDE: i32 = 16;
    let mut found: HashMap<Cell, f64> = HashMap::new();
    let far = f64::from(reach(dig));
    for i in 0..SIDE * SIDE * SIDE {
        let on = [i % SIDE, i / SIDE % SIDE, i / SIDE / SIDE];
        if on.iter().all(|v| (1..SIDE - 1).contains(v)) {
            continue;
        }
        let dir = on.map(|v| f64::from(v) / f64::from(SIDE - 1) * 2.0 - 1.0);
        let long = dir.iter().map(|v| v * v).sum::<f64>().sqrt();
        let dir = dir.map(|v| v / long);
        let mut left = dig.power * (0.85 + 0.3 * rng.unit());
        let mut gone = 0.0;
        while left > 0.0 && gone < far {
            let cell: Cell = std::array::from_fn(|k| (at[k] + dir[k] * gone).floor() as i32);
            if let Some(r) = resists(cell) {
                let near = if gone < CLOSE { DIRECT } else { 1.0 };
                if r > dig.hardest * near {
                    break;
                }
                left -= takes(r) * STEP;
                if left > 0.0 {
                    let first = found.entry(cell).or_insert(gone);
                    *first = first.min(gone);
                }
            }
            left -= THINS * STEP;
            gone += STEP;
        }
    }
    let mut cells: Vec<_> = found.into_iter().collect();
    cells.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
    cells.into_iter().map(|(cell, _)| cell).collect()
}

/// How far a blast shakes the view, in degrees, and how loud ears ring after it, 0 to 1.
pub fn felt(power: f64, far: f64) -> (f64, f64) {
    let shakes = (power * 1.6 / far.max(3.0)).min(2.4);
    let rings = 1.0 - far / (power * 2.2 + 1.5);
    (if shakes < 0.03 { 0.0 } else { shakes }, rings.max(0.0))
}

/// Seconds until a blast is heard. Slower than in the air we know, or no one would notice.
pub fn heard_after(far: f64) -> f64 {
    far / 220.0
}

#[cfg(test)]
mod tests {
    use super::*;

    const GRASS: f64 = 0.6;
    const PLANKS: f64 = 3.0;
    const STONE: f64 = 6.0;
    const SANDBAGS: f64 = 14.0;
    const CONCRETE: f64 = 60.0;
    const OBSIDIAN: f64 = 1200.0;

    /// Flat ground of one kind, hit from above.
    fn on(resistance: f64, damage: f64) -> Vec<Cell> {
        let ground = |[_, y, _]: Cell| (y < 0).then_some(resistance);
        crater(&mut Rng::new(7), [0.5, 0.25, 0.5], dig(damage), ground)
    }

    fn deep(cells: &[Cell]) -> i32 {
        -cells.iter().map(|c| c[1]).min().unwrap_or(0)
    }

    #[test]
    fn a_grenade_only_moves_what_is_loose() {
        assert!((1..30).contains(&on(GRASS, 26.0).len()));
        for hard in [PLANKS, STONE, SANDBAGS] {
            assert!(on(hard, 26.0).is_empty(), "{hard}");
        }
    }

    #[test]
    fn a_shell_digs_a_crater_to_take_cover_in() {
        let field = on(GRASS, 40.0);
        assert!((2..=4).contains(&deep(&field)), "{}", deep(&field));
        let heavy = on(GRASS, 110.0);
        assert!((5..=8).contains(&deep(&heavy)), "{}", deep(&heavy));
        assert!(heavy.len() > field.len() * 4);
        assert!(on(STONE, 40.0).len() * 3 < field.len());
    }

    #[test]
    fn building_with_the_right_things_helps() {
        // Side by side with it, a field shell breaks a sandbag, but none behind.
        assert!(deep(&on(SANDBAGS, 40.0)) <= 1);
        assert!(on(SANDBAGS, 32.0).len() < on(PLANKS, 32.0).len());
        assert!(on(CONCRETE, 80.0).is_empty());
        let breached = on(CONCRETE, 110.0);
        assert!(!breached.is_empty() && deep(&breached) <= 2);
        assert!(on(OBSIDIAN, 160.0).is_empty());
    }

    #[test]
    fn behind_a_strong_wall_nothing_breaks() {
        let wall = |[x, _, _]: Cell| match x {
            2 => Some(CONCRETE),
            3.. => Some(GRASS),
            _ => None,
        };
        let cells = crater(&mut Rng::new(3), [0.5, 0.5, 0.5], dig(40.0), wall);
        assert!(cells.is_empty(), "{cells:?}");
    }

    #[test]
    fn a_crater_stays_within_what_was_looked_at() {
        for damage in [20.0, 31.0, 40.0, 80.0, 110.0, 500.0] {
            let far = reach(dig(damage));
            assert!(far <= MOST);
            let all = crater(&mut Rng::new(1), [0.5; 3], dig(damage), |_| Some(0.0));
            let on = |c: &Cell| c.iter().all(|v| v.abs() <= far);
            assert!(all.iter().all(on) && all.len() < 12_000, "{damage}");
        }
    }

    #[test]
    fn a_blast_far_off_is_only_heard() {
        assert_eq!(felt(3.8, 400.0), (0.0, 0.0));
        let ((near, rings), (far, none)) = (felt(3.8, 3.0), felt(3.8, 30.0));
        assert!(near > far && rings > 0.5 && none == 0.0);
        assert!(heard_after(200.0) > 0.8);
    }
}
