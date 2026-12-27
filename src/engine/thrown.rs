//! What a grenade does: how it flies on, what its blast does to whom, and who sees a hidden soldier.

use super::ballistics::V3;
use super::cloud::Kind;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Effect {
    /// The damage at its middle, and the blocks it reaches.
    Blast {
        damage: f64,
        radius: f64,
    },
    Cloud(Kind),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Grenade {
    /// The path of its item: `mills_bomb` for `trenchline:mills_bomb`.
    pub id: &'static str,
    pub effect: Effect,
    /// Ticks from the pin to the bang. It runs in the hand too, unless the grenade is an `impact` one.
    pub fuse: i64,
    /// Goes off at what it touches.
    pub impact: bool,
    /// Blocks a tick when thrown with force.
    pub speed: f64,
    /// Stays where it hits, on a wall or on someone.
    pub sticky: bool,
    /// Is fired from a grenade cup, and cannot be thrown.
    pub rifle: bool,
}

/// What part of a full throw a soft one has.
const SOFT: f64 = 0.45;

/// A throw's motion: along the look, a little upward, with half of what the thrower moves by.
pub fn throw(speed: f64, soft: bool, dir: V3, thrower: V3) -> V3 {
    let speed = if soft { speed * SOFT } else { speed };
    let lift = [0.0, 0.08, 0.0];
    std::array::from_fn(|i| {
        let own = if i == 1 { 0.0 } else { thrower[i] * 0.5 };
        dir[i] * speed + lift[i] + own
    })
}

/// The motion after a tick in which the way may have been barred: `now` is what the game left of
/// `last`. None when nothing was hit hard enough to bounce.
pub fn bounce(last: V3, now: V3) -> Option<V3> {
    let mut out = now;
    let mut hit = false;
    for i in 0..3 {
        // The game stops a thing on the axis that is barred.
        let (keep, least) = if i == 1 { (0.3, 0.25) } else { (0.4, 0.08) };
        let barred = now[i].abs() < 0.01 && last[i].abs() > least;
        // It is gravity, not a ceiling, that stops a rise.
        if barred && (i != 1 || last[1] < 0.0) {
            out[i] = -last[i] * keep;
            hit = true;
        }
    }
    hit.then_some(out)
}

/// The damage `distance` blocks away to one of whom `seen` (0 to 1) is not behind cover.
pub fn blast(damage: f64, radius: f64, distance: f64, seen: f64) -> f64 {
    let near = (1.0 - distance / radius).clamp(0.0, 1.0);
    // Full strength close by: whoever stands on a grenade does not live.
    damage * (near * 1.25).min(1.0) * seen
}

/// How much of the usual distance mobs see one from who wears `pieces` (0 to 3) of a ghillie suit.
pub fn seen_from(pieces: u32, hidden: bool) -> f64 {
    let full = if hidden { 0.8 } else { 0.3 };
    1.0 - full * f64::from(pieces.min(3)) / 3.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grenades::GRENADES;

    #[test]
    fn a_soft_throw_is_shorter() {
        let hard = throw(1.0, false, [0.0, 0.0, 1.0], [0.0; 3]);
        let soft = throw(1.0, true, [0.0, 0.0, 1.0], [0.0; 3]);
        assert!(hard[2] > soft[2] && soft[2] > 0.0);
        assert!(hard[1] > 0.0);
    }

    #[test]
    fn a_wall_turns_it_back_and_the_air_does_not() {
        let back = bounce([0.8, 0.1, 0.2], [0.0, 0.06, 0.19]).unwrap();
        assert!(back[0] < 0.0 && back[2] == 0.19);
        assert_eq!(bounce([0.8, 0.1, 0.2], [0.78, 0.06, 0.19]), None);
        // The top of its flight is no bounce, and it comes to rest on the ground.
        assert_eq!(bounce([0.0, 0.04, 0.0], [0.0; 3]), None);
        assert_eq!(bounce([0.0, -0.04, 0.0], [0.0; 3]), None);
        assert!(bounce([0.0, -0.6, 0.0], [0.0; 3]).unwrap()[1] > 0.0);
    }

    #[test]
    fn a_blast_fades_and_cover_helps() {
        assert_eq!(blast(20.0, 6.0, 0.0, 1.0), 20.0);
        assert_eq!(blast(20.0, 6.0, 6.0, 1.0), 0.0);
        assert_eq!(blast(20.0, 6.0, 9.0, 1.0), 0.0);
        assert!(blast(20.0, 6.0, 4.0, 1.0) < blast(20.0, 6.0, 2.0, 1.0));
        assert_eq!(blast(20.0, 6.0, 0.0, 0.5), 10.0);
    }

    #[test]
    fn a_whole_suit_hides_best_and_stillness_helps() {
        assert_eq!(seen_from(0, true), 1.0);
        assert!(seen_from(3, true) < seen_from(1, true));
        assert!(seen_from(3, true) < seen_from(3, false));
        assert!(seen_from(9, true) > 0.0);
    }

    #[test]
    fn every_grenade_can_be_thrown_clear_of_its_blast() {
        for g in GRENADES {
            assert!(g.fuse > 0 && g.speed > 0.0, "{}", g.id);
            if let Effect::Blast { damage, radius } = g.effect {
                assert!(damage > 0.0 && radius > 0.0);
                // Gravity 0.04 and drag 0.98 a tick, as the game has it for items, thrown at 45 degrees.
                let mut v = throw(g.speed, false, [0.0, 0.7071, 0.7071], [0.0; 3]);
                let mut at = [1.5, 0.0];
                while at[0] > 0.0 {
                    v[1] -= 0.04;
                    at = [at[0] + v[1], at[1] + v[2]];
                    v = v.map(|x| x * 0.98);
                }
                assert!(at[1] > radius, "{} lands {} away", g.id, at[1]);
            }
        }
    }
}
