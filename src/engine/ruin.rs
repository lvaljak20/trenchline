//! What is left of what a blast broke: rubble of walls, and trees that come down.

use std::collections::HashSet;

use super::ballistics::V3;
use super::crater::Cell;

/// What rubble is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Stone,
    Brick,
    Wood,
}

pub const KINDS: [Kind; 3] = [Kind::Stone, Kind::Brick, Kind::Wood];

impl Kind {
    pub fn block(self) -> &'static str {
        match self {
            Kind::Stone => "stone_rubble",
            Kind::Brick => "brick_rubble",
            Kind::Wood => "wood_rubble",
        }
    }
}

/// The woods whose trunks splinter.
pub const WOODS: [&str; 9] = [
    "oak", "spruce", "birch", "jungle", "acacia", "dark_oak", "mangrove", "cherry", "pale_oak",
];
/// As many layers fill a block.
pub const FULL: u8 = 4;
/// How many of the blocks that broke lie there as rubble. With what a blast drops this stays below
/// all of them, so nobody gains by blowing up walls.
pub const LEFT: f64 = 0.6;
/// More logs than this are no tree.
const BIGGEST: usize = 220;
/// Ticks that a tree takes to come down.
pub const FALLS: u32 = 28;

/// Whether the land is made of it. Nobody built that, or no one can tell.
pub fn natural(id: &str) -> bool {
    const IS: [&str; 38] = [
        "air",
        "cave_air",
        "void_air",
        "water",
        "lava",
        "stone",
        "granite",
        "diorite",
        "andesite",
        "deepslate",
        "tuff",
        "calcite",
        "dirt",
        "coarse_dirt",
        "rooted_dirt",
        "grass_block",
        "podzol",
        "mycelium",
        "mud",
        "clay",
        "gravel",
        "sand",
        "red_sand",
        "sandstone",
        "red_sandstone",
        "terracotta",
        "netherrack",
        "end_stone",
        "basalt",
        "blackstone",
        "soul_sand",
        "soul_soil",
        "magma_block",
        "obsidian",
        "ice",
        "snow",
        "snow_block",
        "bedrock",
    ];
    const ENDS: [&str; 13] = [
        "_ore",
        "_leaves",
        "_sapling",
        "_grass",
        "_fern",
        "_nylium",
        "_ice",
        "_mushroom",
        "_mushroom_block",
        "_rubble",
        "_tulip",
        "fire",
        "_coral_block",
    ];
    const HAS: [&str; 9] = [
        "vine",
        "kelp",
        "amethyst",
        "dripstone",
        "sculk",
        "seagrass",
        "moss_carpet",
        "cactus",
        "bamboo_sapling",
    ];
    IS.contains(&id)
        || ENDS.iter().any(|e| id.ends_with(e))
        || HAS.iter().any(|h| id.contains(h))
        || id == "splintered_trunk"
}

/// The rubble that a built block makes, by its id. None: it leaves none, as glass or cloth.
pub fn rubble(id: &str) -> Option<Kind> {
    let has = |all: &[&str]| all.iter().any(|p| id.contains(p));
    if natural(id)
        || has(&[
            "glass", "iron", "wool", "carpet", "torch", "lantern", "redstone",
        ])
    {
        return None;
    }
    if has(&[
        "stone_brick",
        "deepslate_brick",
        "tuff_brick",
        "blackstone_brick",
        "quartz_brick",
    ]) {
        return Some(Kind::Stone);
    }
    if has(&["brick", "terracotta"]) {
        return Some(Kind::Brick);
    }
    if has(&["concrete_powder"]) {
        return None;
    }
    if has(&[
        "stone",
        "cobble",
        "concrete",
        "polished",
        "deepslate",
        "quartz",
        "bunker",
        "tooth",
    ]) || has(&["_tiles", "andesite", "diorite", "granite", "tuff"])
    {
        return Some(Kind::Stone);
    }
    let wooden = has(&[
        "planks",
        "_log",
        "_wood",
        "trench_boards",
        "duckboards",
        "wattle",
        "firestep",
    ]) || (WOODS
        .iter()
        .chain(&["bamboo", "crimson", "warped"])
        .any(|w| id.starts_with(w))
        && has(&[
            "_stairs",
            "_slab",
            "_fence",
            "_trapdoor",
            "_block",
            "_mosaic",
        ]));
    wooden.then_some(Kind::Wood)
}

/// What a wall that was hit but still stands looks like.
pub fn cracked(id: &str) -> Option<&'static str> {
    Some(match id {
        "stone_bricks" => "cracked_stone_bricks",
        "deepslate_bricks" => "cracked_deepslate_bricks",
        "deepslate_tiles" => "cracked_deepslate_tiles",
        "nether_bricks" => "cracked_nether_bricks",
        "polished_blackstone_bricks" => "cracked_polished_blackstone_bricks",
        _ => return None,
    })
}

/// The wood of a log, by its id.
pub fn wood(id: &str) -> Option<&'static str> {
    let bare = id.strip_prefix("stripped_").unwrap_or(id);
    let name = bare.strip_suffix("_log").or(bare.strip_suffix("_wood"))?;
    WOODS.iter().find(|w| **w == name).copied()
}

/// The groups of logs that hang together with one of `from`, and what each one stands on: true if
/// it still stands. `holds`: whether a block that is no log would carry it.
pub fn trunks(
    from: impl IntoIterator<Item = Cell>,
    log: impl Fn(Cell) -> bool,
    holds: impl Fn(Cell) -> bool,
) -> Vec<(Vec<Cell>, bool)> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for start in from {
        if seen.contains(&start) || !log(start) {
            continue;
        }
        seen.insert(start);
        let (mut group, mut next) = (vec![start], 0);
        while next < group.len() && group.len() <= BIGGEST {
            let [x, y, z] = group[next];
            next += 1;
            for n in 0..27 {
                let cell = [x + n % 3 - 1, y + n / 3 % 3 - 1, z + n / 9 - 1];
                if !seen.contains(&cell) && log(cell) {
                    seen.insert(cell);
                    group.push(cell);
                }
            }
        }
        if group.len() > BIGGEST {
            continue;
        }
        let stands = group.iter().any(|[x, y, z]| holds([*x, y - 1, *z]));
        out.push((group, stands));
    }
    out
}

/// The way of the compass that something falls which is pushed from `from`.
pub fn away(from: V3, at: Cell) -> [i32; 2] {
    let (dx, dz) = (
        f64::from(at[0]) + 0.5 - from[0],
        f64::from(at[2]) + 0.5 - from[2],
    );
    if dx.abs() >= dz.abs() {
        [if dx < 0.0 { -1 } else { 1 }, 0]
    } else {
        [0, if dz < 0.0 { -1 } else { 1 }]
    }
}

/// Where a block of a tree comes to lie that breaks at `foot` and falls `to` that side.
pub fn lies(foot: Cell, to: [i32; 2], cell: Cell) -> Cell {
    let [dx, up, dz]: Cell = std::array::from_fn(|i| cell[i] - foot[i]);
    let ahead = dx * to[0] + dz * to[1];
    // What is beside the line of the fall stays beside it.
    let side = [dx - ahead * to[0], dz - ahead * to[1]];
    [
        foot[0] + (1 + up) * to[0] + side[0],
        foot[1] - ahead,
        foot[2] + (1 + up) * to[1] + side[1],
    ]
}

/// The way that a log's grain lies after the fall.
pub fn grain(axis: &str, to: [i32; 2]) -> &'static str {
    let along = if to[0] != 0 { "x" } else { "z" };
    match axis {
        "y" => along,
        a if a == along => "y",
        "x" => "x",
        _ => "z",
    }
}

/// How far over a tree is after so many ticks, in radians: slow at first, then all at once.
pub fn leans(tick: u32) -> f64 {
    (f64::from(tick.min(FALLS)) / f64::from(FALLS)).powf(2.4) * std::f64::consts::FRAC_PI_2
}

/// The hinge that a tree turns on: the edge of its foot, on the side it falls to.
pub fn hinge(foot: Cell, to: [i32; 2]) -> V3 {
    [
        f64::from(foot[0]) + 0.5 + 0.5 * f64::from(to[0]),
        f64::from(foot[1]),
        f64::from(foot[2]) + 0.5 + 0.5 * f64::from(to[1]),
    ]
}

/// The turn of a tree that leans so far, as a quaternion.
pub fn turn(to: [i32; 2], lean: f64) -> [f64; 4] {
    let (s, c) = (lean / 2.0).sin_cos();
    [f64::from(to[1]) * s, 0.0, -f64::from(to[0]) * s, c]
}

/// A point turned so.
pub fn turned([x, y, z, w]: [f64; 4], v: V3) -> V3 {
    let cross = |a: V3, b: V3| -> V3 {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let q = [x, y, z];
    let t = cross(q, v).map(|v| v * 2.0);
    let u = cross(q, t);
    std::array::from_fn(|i| v[i] + w * t[i] + u[i])
}

/// How well one aims at a block: less is better. None: it is out of reach, or beside the point.
pub fn aimed(eye: V3, look: V3, cell: Cell, reach: f64) -> Option<f64> {
    let to: V3 = std::array::from_fn(|i| f64::from(cell[i]) + 0.5 - eye[i]);
    let along: f64 = (0..3).map(|i| to[i] * look[i]).sum();
    let far2: f64 = to.iter().map(|v| v * v).sum();
    let beside = (far2 - along * along).max(0.0).sqrt();
    (along > 0.0 && far2.sqrt() <= reach && beside <= 1.1).then_some(beside + along * 0.25)
}

/// The edges around these blocks taken together, without the ones inside.
pub fn outline(cells: &HashSet<Cell>) -> Vec<[Cell; 2]> {
    let mut out = HashSet::new();
    for cell in cells {
        for axis in 0..3 {
            let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
            for corner in 0..4 {
                let mut from = *cell;
                from[a] += corner & 1;
                from[b] += corner >> 1;
                // The four blocks that meet at this edge.
                let meets: [bool; 4] = std::array::from_fn(|n| {
                    let mut c = from;
                    c[a] -= n as i32 & 1;
                    c[b] -= n as i32 >> 1;
                    cells.contains(&c)
                });
                let n = meets.iter().filter(|m| **m).count();
                if n == 1 || n == 3 || (n == 2 && meets[0] == meets[3]) {
                    let mut to = from;
                    to[axis] += 1;
                    out.insert([from, to]);
                }
            }
        }
    }
    let mut out: Vec<_> = out.into_iter().collect();
    out.sort_unstable();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walls_leave_rubble_of_their_own_kind() {
        for (id, kind) in [
            ("cobblestone", Some(Kind::Stone)),
            ("stone_brick_stairs", Some(Kind::Stone)),
            ("bunker_concrete", Some(Kind::Stone)),
            ("bricks", Some(Kind::Brick)),
            ("oak_planks", Some(Kind::Wood)),
            ("dark_oak_stairs", Some(Kind::Wood)),
            ("stone", None),
            ("grass_block", None),
            ("oak_leaves", None),
            ("glass", None),
            ("stone_rubble", None),
        ] {
            assert_eq!(rubble(id), kind, "{id}");
        }
        assert!(natural("iron_ore") && !natural("glass") && !natural("oak_planks"));
    }

    #[test]
    fn a_log_tells_its_wood() {
        assert_eq!(wood("dark_oak_log"), Some("dark_oak"));
        assert_eq!(wood("stripped_birch_wood"), Some("birch"));
        assert_eq!(wood("oak_planks"), None);
    }

    /// A trunk from y 0 to 7 that is broken at `gone`.
    fn cut(gone: i32) -> Vec<(Vec<Cell>, bool)> {
        let log = |[x, y, z]: Cell| x == 0 && z == 0 && (0..8).contains(&y) && y != gone;
        trunks([[0, gone + 1, 0], [0, gone - 1, 0]], log, |c| c[1] < 0)
    }

    #[test]
    fn what_is_above_the_break_falls_and_the_rest_stands() {
        let parts = cut(2);
        assert_eq!(parts.len(), 2);
        assert_eq!((parts[0].0.len(), parts[0].1), (5, false));
        assert_eq!((parts[1].0.len(), parts[1].1), (2, true));
    }

    #[test]
    fn a_forest_of_logs_is_no_tree() {
        let log = |c: Cell| c.iter().all(|v| (0..9).contains(v));
        assert!(trunks([[0; 3]], log, |_| false).is_empty());
    }

    #[test]
    fn a_tree_lies_where_its_turn_ends() {
        let foot = [4, 70, -3];
        for to in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
            for cell in [[4, 70, -3], [4, 75, -3], [5, 74, -3], [4, 73, -5]] {
                let h = hinge(foot, to);
                let from: V3 = std::array::from_fn(|i| f64::from(cell[i]) + 0.5 - h[i]);
                let end = turned(turn(to, leans(FALLS)), from);
                let there = lies(foot, to, cell);
                for i in 0..3 {
                    let far = h[i] + end[i] - f64::from(there[i]) - 0.5;
                    assert!(far.abs() < 1e-9, "{to:?} {cell:?} {far}");
                }
            }
        }
    }

    #[test]
    fn logs_lie_along_the_fall() {
        assert_eq!(grain("y", [1, 0]), "x");
        assert_eq!(grain("y", [0, -1]), "z");
        assert_eq!(grain("x", [1, 0]), "y");
        assert_eq!(grain("z", [1, 0]), "z");
    }

    #[test]
    fn trees_fall_away_from_the_blast() {
        assert_eq!(away([0.0, 0.0, 0.0], [5, 0, 1]), [1, 0]);
        assert_eq!(away([0.0, 0.0, 9.0], [1, 0, 2]), [0, -1]);
        assert!(leans(4) < 0.05 && leans(99) > 1.57);
    }

    #[test]
    fn one_aims_at_the_nearest_gap() {
        let eye = [0.5, 1.6, 0.5];
        let near = aimed(eye, [0.0, 0.0, 1.0], [0, 1, 3], 5.0).unwrap();
        assert!(near < aimed(eye, [0.0, 0.0, 1.0], [0, 1, 4], 5.0).unwrap());
        assert!(aimed(eye, [0.0, 0.0, 1.0], [0, 1, 9], 5.0).is_none());
        assert!(aimed(eye, [0.0, 0.0, 1.0], [0, 1, -3], 5.0).is_none());
    }

    #[test]
    fn edges_inside_are_not_drawn() {
        assert_eq!(outline(&HashSet::from([[0; 3]])).len(), 12);
        // Two together make one long box: four of its edges are in two parts.
        assert_eq!(outline(&HashSet::from([[0; 3], [1, 0, 0]])).len(), 16);
    }
}
