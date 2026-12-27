//! The kinds of round a gun can be loaded with. A magazine holds one kind at a time.

use super::spec::GunSpec;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Load {
    #[default]
    Ball,
    /// Its path is seen.
    Tracer,
    /// Goes through armour, a body, and thin wood or glass.
    Piercing,
    /// Sets on fire what it hits.
    Incendiary,
}

/// What an armour-piercing bullet still does past the first thing it went through.
pub const THROUGH: f64 = 0.6;

impl Load {
    pub const ALL: [Load; 4] = [Load::Ball, Load::Tracer, Load::Piercing, Load::Incendiary];

    /// How the item of such a round is called: this, after the plain round's.
    pub fn suffix(self) -> &'static str {
        match self {
            Load::Ball => "",
            Load::Tracer => "_tracer",
            Load::Piercing => "_piercing",
            Load::Incendiary => "_incendiary",
        }
    }

    pub fn from_number(n: i32) -> Self {
        let n = usize::try_from(n).unwrap_or(0);
        Self::ALL.get(n).copied().unwrap_or_default()
    }

    pub fn number(self) -> i32 {
        self as i32
    }

    /// The kind after this one of those the player `has`.
    pub fn next(self, has: impl Fn(Load) -> bool) -> Option<Load> {
        let all = Self::ALL;
        (1..all.len())
            .map(|i| all[(self as usize + i) % all.len()])
            .find(|l| has(*l))
    }

    pub fn change(self, gun: &mut GunSpec) {
        gun.load = self;
        // Less lead in the one and more than lead in the other.
        if matches!(self, Load::Piercing | Load::Incendiary) {
            gun.damage *= 0.85;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_goes_round_the_kinds_one_has() {
        assert_eq!(Load::Ball.next(|_| true), Some(Load::Tracer));
        assert_eq!(Load::Incendiary.next(|_| true), Some(Load::Ball));
        assert_eq!(
            Load::Tracer.next(|l| l == Load::Ball || l == Load::Tracer),
            Some(Load::Ball)
        );
        assert_eq!(Load::Ball.next(|l| l == Load::Ball), None);
    }

    #[test]
    fn a_number_comes_back_as_its_kind() {
        for l in Load::ALL {
            assert_eq!(Load::from_number(l.number()), l);
        }
        assert_eq!(Load::from_number(-1), Load::Ball);
        assert_eq!(Load::from_number(99), Load::Ball);
    }
}
