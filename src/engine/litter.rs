//! What a gun throws out: empty cases, and the clips they came in. Lengths are in the gun's model
//! units, some 32 to a block, and times in seconds.

use super::anim::BOLT_CLOSES;
use super::ballistics::Rng;
use super::spec::{Action, GunSpec};

const LASTS: f64 = 0.8;
/// A block is taken for a metre.
const GRAVITY: f64 = 9.8 * 32.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Piece {
    Case(&'static str),
    /// A clip that held the rounds in the gun.
    Clip,
    /// One they were pushed off.
    Strip,
}

impl Piece {
    #[cfg(test)]
    pub const ALL: [Self; 6] = [
        Self::Case("rifle_round"),
        Self::Case("pistol_round"),
        Self::Case("shotgun_shell"),
        Self::Case("anti_tank_round"),
        Self::Clip,
        Self::Strip,
    ];

    /// The name of its model.
    pub fn model(self) -> String {
        match self {
            Self::Case(ammo) => format!("spent_{ammo}"),
            Self::Clip => "spent_clip".to_owned(),
            Self::Strip => "spent_strip".to_owned(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Litter {
    pub piece: Piece,
    born: f64,
    from: [f64; 3],
    speed: [f64; 3],
    /// Degrees a second about x and y.
    spin: [f64; 2],
}

/// Where a piece is, and how far it has turned about x and y.
pub type Flying = (Piece, [f64; 3], [f64; 2]);

impl Litter {
    fn new(piece: Piece, born: f64, from: [f64; 3], speed: [f64; 3], rng: &mut Rng) -> Self {
        let mut near = |v: f64, by: f64| v + (rng.unit() * 2.0 - 1.0) * by;
        Self {
            piece,
            born,
            from,
            speed: speed.map(|v| near(v, 7.0)),
            spin: [near(0.0, 700.0), near(500.0, 400.0)],
        }
    }

    pub fn over(&self, now: f64) -> bool {
        now > self.born + LASTS
    }

    /// None before it is thrown and after it is gone.
    pub fn at(&self, now: f64) -> Option<Flying> {
        let t = now - self.born;
        if !(0.0..=LASTS).contains(&t) {
            return None;
        }
        let mut at: [f64; 3] = std::array::from_fn(|i| self.from[i] + self.speed[i] * t);
        at[1] -= GRAVITY * t * t / 2.0;
        Some((self.piece, at, self.spin.map(|v| v * t)))
    }
}

/// What a shot throws out that leaves `rounds` in the gun.
pub fn after_shot(gun: &GunSpec, rounds: u32, now: f64, rng: &mut Rng) -> Vec<Litter> {
    let g = &gun.geometry;
    let bolt = gun.bolt_ticks as f64 * 0.05;
    let case = Piece::Case(gun.ammo);
    let mut out = Vec::new();
    let opens = match gun.action {
        Action::Revolver | Action::Fixed => None,
        Action::SelfLoading => Some(0.25),
        _ if rounds > 0 || gun.holds_open => Some(0.5),
        // The case stays in until the gun is opened to be loaded.
        _ => None,
    };
    if let Some(opens) = opens {
        out.push(Litter::new(case, now + opens * bolt, g.port, g.throws, rng));
    }
    if gun.pings && rounds == 0 {
        let up = [6.0, 118.0, 14.0];
        let at = now + 0.3 * bolt;
        out.push(Litter::new(Piece::Clip, at, [0.0, 0.9, 4.4], up, rng));
    }
    if gun.drops_clip && rounds == 1 {
        let at = now + (BOLT_CLOSES + 0.15) * bolt;
        let down = [0.0, -14.0, 0.0];
        out.push(Litter::new(Piece::Clip, at, [0.0, -2.9, 4.4], down, rng));
    }
    out
}

/// What falls out as the gun is opened, which takes `lasts`.
pub fn on_open(gun: &GunSpec, rounds: u32, now: f64, lasts: f64, rng: &mut Rng) -> Vec<Litter> {
    let g = &gun.geometry;
    let case = Piece::Case(gun.ammo);
    if g.breaks.is_some() {
        // The ejector throws out all of them, fired or not.
        let throw = |_| {
            let up = [12.0 * (rng.unit() * 2.0 - 1.0), 62.0, 42.0];
            Litter::new(case, now + 0.7 * lasts, [0.0, 0.9, 0.2], up, rng)
        };
        return (0..gun.magazine).map(throw).collect();
    }
    if rounds == 0 && gun.action.by_hand() && !gun.holds_open {
        return vec![Litter::new(case, now + lasts, g.port, g.throws, rng)];
    }
    Vec::new()
}

/// What a clip or a round leaves behind as it goes in.
pub fn on_load(gun: &GunSpec, clip: bool, now: f64, lasts: f64, rng: &mut Rng) -> Vec<Litter> {
    let g = &gun.geometry;
    if clip && !gun.reload.whole {
        let away = [58.0, 48.0, 6.0];
        let at = now + 0.70 * lasts;
        return vec![Litter::new(Piece::Strip, at, [0.0, 1.0, 4.7], away, rng)];
    }
    if gun.action == Action::Revolver && g.breaks.is_none() {
        // Each case is pushed out before its chamber is filled.
        let case = Piece::Case(gun.ammo);
        return vec![Litter::new(case, now, g.load_at, [16.0, 6.0, 46.0], rng)];
    }
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::weapons::{CARCANO, GUNS, LEE_ENFIELD, M1_GARAND, WEBLEY_MK6};

    fn thrown(gun: &GunSpec, rounds: u32) -> Vec<Piece> {
        let shot = after_shot(gun, rounds, 0.0, &mut Rng::new(1));
        shot.iter().map(|l| l.piece).collect()
    }

    #[test]
    fn a_shot_throws_out_its_case() {
        for gun in GUNS {
            let cases = thrown(gun, 2).len();
            let some = usize::from(!matches!(gun.action, Action::Revolver | Action::Fixed));
            assert_eq!(cases, some, "{}", gun.id);
        }
    }

    #[test]
    fn clips_leave_when_they_should() {
        assert!(thrown(&M1_GARAND, 0).contains(&Piece::Clip));
        assert!(!thrown(&M1_GARAND, 1).contains(&Piece::Clip));
        assert!(thrown(&CARCANO, 1).contains(&Piece::Clip));
        let strip = on_load(&LEE_ENFIELD, true, 0.0, 1.0, &mut Rng::new(1));
        assert_eq!(strip[0].piece, Piece::Strip);
    }

    #[test]
    fn the_last_case_comes_out_with_the_reload() {
        assert!(thrown(&LEE_ENFIELD, 0).is_empty());
        let rng = &mut Rng::new(1);
        assert_eq!(on_open(&LEE_ENFIELD, 0, 0.0, 1.0, rng).len(), 1);
        assert_eq!(on_open(&WEBLEY_MK6, 3, 0.0, 1.0, rng).len(), 6);
    }

    #[test]
    fn what_is_thrown_falls_and_is_gone() {
        let up = [0.0, 50.0, 0.0];
        let l = Litter::new(Piece::Clip, 1.0, [0.0; 3], up, &mut Rng::new(1));
        assert!(l.at(0.9).is_none() && l.at(1.0).is_some());
        let height = |t| l.at(t).unwrap().1[1];
        assert!(height(1.1) > 0.0 && height(1.7) < -20.0);
        assert!(l.at(1.9).is_none() && l.over(1.9));
    }
}
