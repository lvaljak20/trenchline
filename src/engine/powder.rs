//! How saltpetre grows and gunpowder is made of it.

/// Ticks in a Minecraft day.
const DAY: u32 = 24_000;
/// The saltpetre that one filling of a Nitre Bed gives.
pub const YIELD: u32 = 12;
/// What a filling takes of dirt, of straw and of rot, each.
pub const FILLING: u32 = 2;

/// A Nitre Bed.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Bed {
    /// The saltpetre that is still to come of this filling.
    pub left: u32,
    /// The saltpetre that a bucket's water is still enough for.
    pub water: u32,
    /// How far the next one is, in parts of a day.
    pub part: u32,
}

/// What came of a bed's time.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Grown {
    /// It took a new filling.
    pub filled: bool,
    pub saltpetre: u32,
}

impl Bed {
    /// Lets `ticks` pass. `ready`: there is a filling to begin; `wet`: water stands near by;
    /// `room`: how much saltpetre can still lie on it.
    pub fn grow(&mut self, ticks: u32, per_day: u32, ready: bool, wet: bool, room: u32) -> Grown {
        let mut out = Grown::default();
        if !wet && self.water == 0 {
            return out;
        }
        if self.left == 0 {
            if !ready {
                return out;
            }
            self.left = YIELD;
            self.part = 0;
            out.filled = true;
        }
        self.part = (self.part + ticks * per_day).min(DAY * YIELD);
        while self.part >= DAY && self.left > 0 && out.saltpetre < room {
            self.part -= DAY;
            self.left -= 1;
            out.saltpetre += 1;
            if !wet {
                self.water = self.water.saturating_sub(1);
            }
        }
        out
    }
}

/// What one grinding takes of saltpetre and of charcoal.
pub const SALTPETRE: u32 = 3;
pub const CHARCOAL: u32 = 1;
/// Ticks of turning for one grinding, and for how many one push of the crank is enough.
pub const GRINDING: u32 = 100;
pub const PUSH: i64 = 30;

/// The gunpowder of one grinding.
pub fn powder(sulfur: bool) -> u32 {
    if sulfur { 4 } else { 2 }
}

/// The gunpowder that a mill can still make of what is in it.
pub fn to_come(saltpetre: u32, charcoal: u32, sulfur: u32) -> u32 {
    let all = (saltpetre / SALTPETRE).min(charcoal / CHARCOAL);
    let good = all.min(sulfur);
    good * powder(true) + (all - good) * powder(false)
}

/// The damage and the radius of a mill that goes up with this much gunpowder in it.
pub fn burst(gunpowder: u32) -> (f64, f64) {
    let full = f64::from(gunpowder.min(64)) / 64.0;
    (14.0 + 36.0 * full, 3.0 + 4.0 * full)
}

/// The Shell Press takes this many times a recipe's cost, and gives this many times its result.
pub const TAKES: u32 = 4;
pub const GIVES: u32 = 5;
/// Ticks between two strokes that hoppers feed.
pub const STROKE: u32 = 100;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bed_grows_twelve_in_a_day_from_one_filling() {
        let mut bed = Bed {
            water: YIELD,
            ..Bed::default()
        };
        let mut sum = 0;
        for tick in 0..2400 {
            let grown = bed.grow(10, 12, tick == 0, false, 64);
            assert_eq!(grown.filled, tick == 0);
            sum += grown.saltpetre;
        }
        assert_eq!((sum, bed.left, bed.water), (12, 0, 0));
        // Dry and empty, nothing comes any more.
        assert_eq!(bed.grow(24_000, 12, true, false, 64), Grown::default());
    }

    #[test]
    fn a_dry_or_full_bed_waits() {
        let mut bed = Bed::default();
        assert_eq!(bed.grow(24_000, 12, true, false, 64), Grown::default());
        let all = bed.grow(24_000, 12, true, true, 5);
        assert_eq!((all.saltpetre, bed.left), (5, 7));
        assert_eq!(bed.grow(10, 12, true, true, 0).saltpetre, 0);
        assert_eq!(bed.grow(10, 12, false, true, 64).saltpetre, 7);
        // Water near by uses up no bucket.
        assert_eq!(bed.water, 0);
    }

    #[test]
    fn sulfur_doubles_the_powder() {
        assert_eq!(to_come(3, 1, 1), 4);
        assert_eq!(to_come(3, 1, 0), 2);
        assert_eq!(to_come(12, 4, 1), 10);
        assert_eq!(to_come(12, 1, 9), 4);
        assert_eq!(to_come(2, 9, 9), 0);
    }

    #[test]
    fn more_powder_is_a_bigger_bang() {
        assert!(burst(64).0 > burst(4).0 && burst(64).1 > burst(4).1);
        assert_eq!(burst(64), burst(500));
    }
}
