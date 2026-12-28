//! A uniform that a player puts together: which cut in which slot, in which colour, and what that
//! costs. This knows nothing of the game.

use crate::cuts::{COLOURS, CUTS};

/// Head, chest, legs, feet, and a horse.
pub const SLOTS: usize = 5;
pub const CHEST: usize = 1;
pub const HORSE: usize = 4;
/// Wool, leather, iron ingots and gold nuggets.
pub const GOODS: usize = 4;

pub struct Cut {
    pub id: &'static str,
    /// The colour it has while nobody dyed it, by its place in `COLOURS`. None cannot be dyed.
    pub colour: Option<u8>,
    pub cost: [u8; GOODS],
}

pub struct Colour {
    pub id: &'static str,
    /// As it looks.
    pub rgb: u32,
    /// What the grey cloth is coloured with to look like that.
    pub tint: u32,
    pub dye: Option<&'static str>,
}

/// One to start from.
pub struct Outfit {
    pub id: &'static str,
    pub cuts: [u8; SLOTS],
    pub colours: [u8; SLOTS],
}

/// What a player chose. A cut is 0 for none, or one more than its place in its slot's `CUTS`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Order {
    pub cuts: [u8; SLOTS],
    pub colours: [u8; SLOTS],
}

/// What all of it takes: the goods, and how many of each colour's dye.
#[derive(Debug, PartialEq)]
pub struct Bill {
    pub goods: [u32; GOODS],
    pub dyes: Vec<(&'static str, u32)>,
}

impl Order {
    pub fn of(outfit: &Outfit) -> Self {
        Self {
            cuts: outfit.cuts,
            colours: outfit.colours,
        }
    }

    /// None when no such cuts or colours are, whoever sent them.
    pub fn read(cuts: &[u8], colours: &[u8]) -> Option<Self> {
        let order = Self {
            cuts: cuts.try_into().ok()?,
            colours: colours.try_into().ok()?,
        };
        let known = (0..SLOTS).all(|slot| {
            usize::from(order.cuts[slot]) <= CUTS[slot].len()
                && usize::from(order.colours[slot]) < COLOURS.len()
        });
        known.then_some(order)
    }

    pub fn cut(&self, slot: usize) -> Option<&'static Cut> {
        CUTS[slot].get(usize::from(self.cuts[slot]).checked_sub(1)?)
    }

    /// The colour of a slot, if what is in it has one.
    pub fn colour(&self, slot: usize) -> Option<&'static Colour> {
        self.cut(slot)?.colour?;
        COLOURS.get(usize::from(self.colours[slot]))
    }

    /// Another cut in a slot: the next, or the one before. After the last comes none.
    pub fn turn(&mut self, slot: usize, by: isize) {
        let all = CUTS[slot].len() as isize + 1;
        self.cuts[slot] = (isize::from(self.cuts[slot] as i8) + by).rem_euclid(all) as u8;
    }

    pub fn is_empty(&self) -> bool {
        self.cuts == [0; SLOTS]
    }

    pub fn bill(&self) -> Bill {
        let mut bill = Bill {
            goods: [0; GOODS],
            dyes: Vec::new(),
        };
        for slot in 0..SLOTS {
            let Some(cut) = self.cut(slot) else { continue };
            for (sum, cost) in bill.goods.iter_mut().zip(cut.cost) {
                *sum += u32::from(cost);
            }
            let Some(dye) = self.colour(slot).and_then(|c| c.dye) else {
                continue;
            };
            match bill.dyes.iter_mut().find(|(d, _)| *d == dye) {
                Some((_, n)) => *n += 1,
                None => bill.dyes.push((dye, 1)),
            }
        }
        bill
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cuts::READY;

    fn place(id: &str) -> u8 {
        COLOURS.iter().position(|c| c.id == id).unwrap() as u8
    }

    #[test]
    fn a_cloth_of_the_time_is_free_and_dyes_are_counted() {
        let mut order = Order {
            cuts: [1, 1, 1, 0, 0],
            colours: [place("khaki"); SLOTS],
        };
        assert!(order.bill().dyes.is_empty());
        let goods = order.bill().goods;
        assert!(goods[0] >= 9 && goods[2] >= 3, "{goods:?}");
        order.colours = [place("red"), place("red"), place("blue"), 0, 0];
        let dyes = order.bill().dyes;
        assert_eq!(dyes, [("minecraft:red_dye", 2), ("minecraft:blue_dye", 1)]);
        // The same goods, whatever the colour
        assert_eq!(order.bill().goods, goods);
    }

    #[test]
    fn what_has_no_cloth_takes_no_dye() {
        let boots = CUTS[3].iter().position(|c| c.id == "uniform_jackboots");
        let mut order = Order::default();
        order.cuts[3] = boots.unwrap() as u8 + 1;
        order.colours[3] = place("pink");
        assert!(order.colour(3).is_none() && order.bill().dyes.is_empty());
    }

    #[test]
    fn choosing_goes_round_and_passes_none() {
        for (slot, cuts) in CUTS.iter().enumerate() {
            let mut order = Order::default();
            order.turn(slot, -1);
            assert_eq!(usize::from(order.cuts[slot]), cuts.len());
            order.turn(slot, 1);
            assert!(order.is_empty());
        }
    }

    #[test]
    fn only_what_there_is_can_be_ordered() {
        assert!(Order::read(&[1, 1, 1, 1, 1], &[0; 5]).is_some());
        assert!(Order::read(&[200, 1, 1, 1, 1], &[0; 5]).is_none());
        assert!(Order::read(&[1; 5], &[COLOURS.len() as u8; 5]).is_none());
        assert!(Order::read(&[1; 4], &[0; 5]).is_none());
    }

    #[test]
    fn every_outfit_can_be_made_and_has_its_words() {
        let lang = include_str!("../../assets/trenchline/lang/en_us.json");
        for o in READY {
            assert!(Order::read(&o.cuts, &o.colours).is_some(), "{}", o.id);
            assert!(o.cuts[..4].iter().all(|c| *c > 0), "{}", o.id);
            assert!(lang.contains(&format!("\"outfit.trenchline.{}\"", o.id)));
        }
        for c in &COLOURS {
            assert!(lang.contains(&format!("\"colour.trenchline.{}\"", c.id)));
        }
        for c in CUTS.iter().copied().flatten() {
            assert!(lang.contains(&format!("\"item.trenchline.{}\"", c.id)));
            assert!(c.cost.iter().any(|n| *n > 0), "{}", c.id);
        }
    }
}
