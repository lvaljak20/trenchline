//! The kinds of round a gun can be loaded with. A magazine holds one kind at a time.

use super::ballistics::V3;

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

/// The colours of tracer rounds: orange, red, green and pale yellow.
pub const TRACES: [[f64; 3]; 4] = [
    [1.0, 0.45, 0.10],
    [1.0, 0.20, 0.10],
    [0.25, 1.0, 0.35],
    [1.0, 0.84, 0.42],
];

/// The colour of a country's tracer rounds, by its place in `TRACES`.
pub fn trace_of(country: &str) -> u8 {
    match country {
        "united_states" | "britain" => 1,
        "russia" => 2,
        "germany" | "austria_hungary" => 3,
        _ => 0,
    }
}

/// How a tracer goes on, in blocks a second, after it met something with this `normal`. Most that
/// meet it steeply stay in it. `lots`: three numbers from 0 to 1.
pub fn bounce(dir: V3, normal: V3, lots: [f64; 3]) -> Option<V3> {
    let into: f64 = (0..3).map(|i| dir[i] * normal[i]).sum();
    if into >= 0.0 || lots[0] > 1.15 + into {
        return None;
    }
    let speed = 48.0 * (1.0 + 0.6 * into) * (0.7 + 0.5 * lots[1]);
    let stray = |i: usize| (lots[(i + 1) % 3] - 0.5) * 0.45;
    let out: V3 = std::array::from_fn(|i| {
        // A little of the way in is lost.
        dir[i] - 1.7 * into * normal[i] + stray(i) + normal[i] * 0.12
    });
    Some(out.map(|v| v * speed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracers_bounce_off_the_ground_and_mostly_stay_in_walls() {
        let up = [0.0, 1.0, 0.0];
        let low = [0.995, -0.1, 0.0];
        for n in 0..20 {
            let lots = [n as f64 / 20.0, 0.3, 0.8];
            assert!(bounce(low, up, lots).unwrap()[1] > 0.0);
        }
        assert!(bounce([0.0, -1.0, 0.0], up, [0.5; 3]).is_none());
        assert!(bounce([0.0, 1.0, 0.0], up, [0.0; 3]).is_none());
    }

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
