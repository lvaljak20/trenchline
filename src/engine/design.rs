//! What a flag looks like: a small picture in the colours of the game's dyes, and the tools it is
//! painted with. This knows nothing of the game.

/// A flag that flies to the side is so many points wide and high. One that hangs down is the same,
/// stood on its end. Both have the shape of a vanilla banner's cloth.
pub const LONG: usize = 80;
pub const SHORT: usize = 40;
pub const POINTS: usize = LONG * SHORT;
/// The dyes, each in three shades: dark, plain and light.
pub const COLOURS: usize = 48;

/// The game's dyes as it colours things with them, in the order of its own list.
pub const DYES: [(&str, u32); 16] = [
    ("white", 0xF9_FFFE),
    ("light_gray", 0x9D_9D97),
    ("gray", 0x47_4F52),
    ("black", 0x1D_1D21),
    ("brown", 0x83_5432),
    ("red", 0xB0_2E26),
    ("orange", 0xF9_801D),
    ("yellow", 0xFE_D83D),
    ("lime", 0x80_C71F),
    ("green", 0x5E_7C16),
    ("cyan", 0x16_9C9C),
    ("light_blue", 0x3A_B3DA),
    ("blue", 0x3C_44AA),
    ("purple", 0x89_32B8),
    ("magenta", 0xC7_4EBD),
    ("pink", 0xF3_8BAA),
];

/// The colour by its place: three shades of each dye, one dye after another.
pub fn colour(n: u8) -> [u8; 3] {
    let (_, dye) = DYES[(n as usize / 3).min(DYES.len() - 1)];
    let channel = |shift: u32| {
        let v = (dye >> shift & 0xFF) as f32;
        let v = match n % 3 {
            0 => v * 0.62,
            1 => v,
            _ => v + (255.0 - v) * 0.4,
        };
        v.round() as u8
    };
    [channel(16), channel(8), channel(0)]
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Design {
    /// It hangs down from a bar, as a banner does, and does not fly to the side.
    pub upright: bool,
    /// Twice as wide and as high.
    pub big: bool,
    /// Row by row from the upper left, seen from the front. Always `POINTS` of them.
    pub points: Vec<u8>,
}

/// Its picture is plain white.
impl Default for Design {
    fn default() -> Self {
        Self {
            upright: false,
            big: false,
            points: vec![1; POINTS],
        }
    }
}

impl Design {
    pub fn size(&self) -> [usize; 2] {
        if self.upright {
            [SHORT, LONG]
        } else {
            [LONG, SHORT]
        }
    }

    /// The other way up or down. As with real flags the corner at the pole stays where it is, and
    /// what ran along the flag now runs down.
    pub fn turned(&self) -> Self {
        let [w, h] = self.size();
        let mut points = Vec::with_capacity(POINTS);
        for x in 0..w {
            points.extend((0..h).map(|y| self.points[y * w + x]));
        }
        Self {
            upright: !self.upright,
            big: self.big,
            points,
        }
    }

    /// The picture in squares of `CELL` points, for the flag in a hand: the colour that fills most
    /// of each.
    pub fn cells(&self) -> Vec<u8> {
        let [w, h] = self.size();
        let mut out = Vec::with_capacity(POINTS / (CELL * CELL));
        for y in (0..h).step_by(CELL) {
            for x in (0..w).step_by(CELL) {
                let mut counts = [0_u8; COLOURS];
                for i in 0..CELL * CELL {
                    let p = self.points[(y + i / CELL) * w + x + i % CELL];
                    counts[usize::from(p) % COLOURS] += 1;
                }
                let most = (0..COLOURS).max_by_key(|c| counts[*c]).unwrap_or(0);
                out.push(most as u8);
            }
        }
        out
    }

    /// The picture alone, in as few bytes as is simple: how many, and of which colour.
    pub fn packed(&self) -> Vec<u8> {
        let mut out: Vec<u8> = Vec::new();
        for p in &self.points {
            match out.as_chunks_mut::<2>().0.last_mut() {
                Some([n, last]) if last == p && *n < u8::MAX => *n += 1,
                _ => out.extend([1, *p]),
            }
        }
        out
    }

    /// None when that is no picture of a flag, whoever sent it.
    pub fn unpacked(upright: bool, big: bool, packed: &[u8]) -> Option<Self> {
        let (pairs, []) = packed.as_chunks::<2>() else {
            return None;
        };
        let mut points = Vec::with_capacity(POINTS);
        for [n, c] in pairs {
            if *c as usize >= COLOURS || points.len() + *n as usize > POINTS {
                return None;
            }
            points.extend(std::iter::repeat_n(*c, *n as usize));
        }
        (points.len() == POINTS).then_some(Self {
            upright,
            big,
            points,
        })
    }

    /// For a texture: four bytes a point.
    pub fn pixels(&self) -> Vec<u8> {
        let table: Vec<[u8; 3]> = (0..COLOURS as u8).map(colour).collect();
        let of = |p: &u8| {
            let [r, g, b] = table[*p as usize % COLOURS];
            [r, g, b, 255]
        };
        self.points.iter().flat_map(of).collect()
    }

    pub fn at(&self, [x, y]: [i32; 2]) -> Option<u8> {
        self.place([x, y]).map(|i| self.points[i])
    }

    fn place(&self, [x, y]: [i32; 2]) -> Option<usize> {
        let [w, h] = self.size().map(|v| v as i32);
        ((0..w).contains(&x) && (0..h).contains(&y)).then_some((y * w + x) as usize)
    }

    fn set(&mut self, at: [i32; 2], c: u8) {
        if let Some(i) = self.place(at) {
            self.points[i] = c;
        }
    }

    /// A square dab of the brush about a point.
    pub fn dab(&mut self, [x, y]: [i32; 2], brush: i32, c: u8) {
        let from = -(brush / 2);
        for dy in from..from + brush {
            for dx in from..from + brush {
                self.set([x + dx, y + dy], c);
            }
        }
    }

    /// Dabs all along a straight line.
    pub fn line(&mut self, a: [i32; 2], b: [i32; 2], brush: i32, c: u8) {
        let long = (b[0] - a[0]).abs().max((b[1] - a[1]).abs()).max(1);
        for i in 0..=long {
            let along = |k: usize| {
                let t = f64::from(i) / f64::from(long);
                (f64::from(a[k]) + f64::from(b[k] - a[k]) * t).round() as i32
            };
            self.dab([along(0), along(1)], brush, c);
        }
    }

    /// A filled box between two corners.
    pub fn slab(&mut self, a: [i32; 2], b: [i32; 2], c: u8) {
        let ([x0, x1], [y0, y1]) = (sorted(a[0], b[0]), sorted(a[1], b[1]));
        // A drag may end far off the flag.
        let [w, h] = self.size().map(|v| v as i32);
        for y in y0.max(0)..=y1.min(h - 1) {
            for x in x0.max(0)..=x1.min(w - 1) {
                self.set([x, y], c);
            }
        }
    }

    /// A filled disc in the box between two corners.
    pub fn disc(&mut self, a: [i32; 2], b: [i32; 2], c: u8) {
        let ([x0, x1], [y0, y1]) = (sorted(a[0], b[0]), sorted(a[1], b[1]));
        let middle = [x0 + x1, y0 + y1].map(|v| f64::from(v) / 2.0);
        let half = [x1 - x0 + 1, y1 - y0 + 1].map(|v| f64::from(v) / 2.0);
        let [w, h] = self.size().map(|v| v as i32);
        for y in y0.max(0)..=y1.min(h - 1) {
            for x in x0.max(0)..=x1.min(w - 1) {
                let u = (f64::from(x) - middle[0]) / half[0];
                let v = (f64::from(y) - middle[1]) / half[1];
                if u * u + v * v <= 1.0 {
                    self.set([x, y], c);
                }
            }
        }
    }

    /// All of one colour that hangs together with this point.
    pub fn fill(&mut self, at: [i32; 2], c: u8) {
        let Some(old) = self.at(at).filter(|old| *old != c) else {
            return;
        };
        let mut open = vec![at];
        while let Some([x, y]) = open.pop() {
            if self.at([x, y]) != Some(old) {
                continue;
            }
            self.set([x, y], c);
            open.extend([[x + 1, y], [x - 1, y], [x, y + 1], [x, y - 1]]);
        }
    }

    /// An emblem about a point, each of its own points `scale` wide.
    pub fn stamp(&mut self, emblem: &Emblem, [x, y]: [i32; 2], scale: i32, c: u8) {
        let half = EMBLEM * scale / 2;
        for (row, bits) in (0..).zip(emblem.rows) {
            for col in (0..EMBLEM).filter(|col| bits >> (EMBLEM - 1 - col) & 1 == 1) {
                let (x, y) = (x - half + col * scale, y - half + row * scale);
                self.slab([x, y], [x + scale - 1, y + scale - 1], c);
            }
        }
    }
}

fn sorted(a: i32, b: i32) -> [i32; 2] {
    [a.min(b), a.max(b)]
}

/// An emblem is so many points wide and high.
pub const EMBLEM: i32 = 16;

pub struct Emblem {
    pub id: &'static str,
    /// The highest bit is the left one.
    pub rows: [u16; EMBLEM as usize],
}

/// A flag to begin with, packed as `Design::packed` does.
pub struct Ready {
    pub id: &'static str,
    pub packed: &'static [u8],
    /// As it hangs, where that is not only the picture turned: an emblem stays upright.
    pub tall: &'static [u8],
}

impl Ready {
    /// It flies to the side.
    pub fn design(&self) -> Design {
        Design::unpacked(false, false, self.packed).unwrap_or_default()
    }

    /// It hangs down.
    pub fn hanging(&self) -> Design {
        if self.tall.is_empty() {
            return self.design().turned();
        }
        Design::unpacked(true, false, self.tall).unwrap_or_default()
    }
}

/// Points along each side of a square in the hand's picture.
pub const CELL: usize = 4;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_picture_in_the_hand_is_the_flag_in_squares() {
        let mut d = Design::default();
        d.slab([0, 0], [3, 3], 16);
        d.slab([8, 4], [10, 7], 20);
        let cells = d.cells();
        assert_eq!(cells.len(), 200);
        assert_eq!((cells[0], cells[1], cells[22]), (16, 1, 20));
        assert_eq!(d.turned().cells()[21], 20);
    }

    #[test]
    fn a_hanging_flag_keeps_its_emblem_upright() {
        let mut upright = 0;
        for r in READY {
            let hangs = r.hanging();
            assert!(hangs.upright && hangs.points.len() == POINTS, "{}", r.id);
            upright += usize::from(hangs != r.design().turned());
        }
        assert_eq!(upright, 6);
    }
    use crate::designs::{EMBLEMS, READY};

    #[test]
    fn a_picture_is_the_same_after_packing_and_turning() {
        let mut d = Design::default();
        d.line([0, 0], [79, 39], 3, 16);
        d.slab([60, 2], [70, 9], 20);
        let again = Design::unpacked(false, false, &d.packed()).unwrap();
        assert_eq!(again, d);
        assert_eq!(d.turned().size(), [40, 80]);
        assert_ne!(d.turned().points, d.points);
        assert_eq!(d.turned().turned(), d);
        // The corner at the pole stays.
        d.dab([0, 0], 1, 30);
        assert_eq!(d.turned().at([0, 0]), Some(30));
        // A picture without two like points beside each other still packs.
        d.points = (0..POINTS).map(|i| (i % 7) as u8).collect();
        assert_eq!(Design::unpacked(false, false, &d.packed()).unwrap(), d);
    }

    #[test]
    fn nothing_but_a_whole_picture_is_taken() {
        let good = Design::default().packed();
        assert!(Design::unpacked(true, true, &good).is_some());
        assert!(Design::unpacked(false, false, &[]).is_none());
        assert!(Design::unpacked(false, false, &good[2..]).is_none());
        assert!(Design::unpacked(false, false, &good[1..]).is_none());
        let more = [good.as_slice(), &[1, 1]].concat();
        assert!(Design::unpacked(false, false, &more).is_none());
        let mut strange = good.clone();
        strange[1] = COLOURS as u8;
        assert!(Design::unpacked(false, false, &strange).is_none());
    }

    #[test]
    fn tools_paint_what_they_should_and_never_off_the_flag() {
        let mut d = Design::default();
        d.dab([0, 0], 4, 5);
        d.slab([-500, 38], [500, 900], 6);
        d.disc([30, 10], [40, 20], 7);
        d.line([-20, -20], [200, 90], 4, 8);
        d.stamp(&EMBLEMS[0], [79, 39], 2, 9);
        assert_eq!(d.points.len(), POINTS);
        assert_eq!(d.at([0, 39]), Some(6));
        assert_eq!((d.at([35, 15]), d.at([30, 10])), (Some(7), Some(1)));
        assert_eq!(d.at([80, 0]), None);
        // What is closed in is filled, and no more.
        let mut d = Design::default();
        d.slab([10, 10], [20, 20], 3);
        d.slab([11, 11], [19, 19], 4);
        d.fill([15, 15], 5);
        assert_eq!((d.at([11, 11]), d.at([10, 10])), (Some(5), Some(3)));
        assert_eq!(d.points.iter().filter(|p| **p == 5).count(), 81);
        d.fill([0, 0], 5);
        assert_eq!(d.at([79, 39]), Some(5));
    }

    #[test]
    fn every_flag_to_begin_with_is_whole_and_unlike_the_others() {
        let marks: Vec<Vec<u8>> = READY.iter().map(|r| r.design().points).collect();
        for (n, r) in READY.iter().enumerate() {
            assert!(
                Design::unpacked(false, false, r.packed).is_some(),
                "{}",
                r.id
            );
            assert!(!marks[..n].contains(&marks[n]), "{}", r.id);
        }
        let lang = include_str!("../../assets/trenchline/lang/en_us.json");
        let ids = READY.iter().map(|r| format!("design.trenchline.{}", r.id));
        for key in ids.chain(
            EMBLEMS
                .iter()
                .map(|e| format!("emblem.trenchline.{}", e.id)),
        ) {
            assert!(lang.contains(&format!("\"{key}\"")), "{key}");
        }
        assert!(EMBLEMS.iter().all(|e| e.rows.iter().any(|r| *r != 0)));
    }
}
