//! How hot a machine gun is. The server and the client each keep it, from the same shots.

/// Seconds after a shot before it cools, and what it loses in a second from then on.
const RESTS: f64 = 0.5;
const COOLS: f64 = 0.14;
/// A gun that got too hot fires again below this.
const READY: f64 = 0.6;

/// What is left of a gun's heat so many seconds after its last shot.
pub fn cooled(level: f64, since: f64) -> f64 {
    (level - (since - RESTS).max(0.0) * COOLS).max(0.0)
}

/// Whether a gun that got too hot has to cool further.
pub fn waits(level: f64) -> bool {
    level > READY
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Heat {
    gun: &'static str,
    level: f64,
    at: f64,
    stopped: bool,
}

impl Heat {
    /// From 0, cold, to 1, too hot.
    pub fn level(&self, gun: &str, now: f64) -> f64 {
        if gun != self.gun {
            return 0.0;
        }
        cooled(self.level, now - self.at)
    }

    /// Whether the gun has to cool down first.
    pub fn stopped(&self, gun: &str, now: f64) -> bool {
        self.stopped && waits(self.level(gun, now))
    }

    /// A shot. `by` is its part of the heat a gun can take. Whether that was one too many.
    pub fn shot(&mut self, gun: &'static str, by: f64, now: f64) -> bool {
        if by <= 0.0 {
            return false;
        }
        let level = self.level(gun, now) + by;
        *self = Self {
            gun,
            level: level.min(1.0),
            at: now,
            stopped: level >= 1.0 - 1e-9,
        };
        self.stopped
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_stops_when_too_hot_and_fires_again_once_cooler() {
        let mut h = Heat::default();
        for n in 1..50 {
            assert!(!h.shot("lewis", 0.02, f64::from(n) * 0.1), "{n}");
        }
        assert!(h.shot("lewis", 0.02, 5.0));
        assert!(h.stopped("lewis", 5.4));
        assert!(h.stopped("lewis", 8.0));
        assert!(!h.stopped("lewis", 8.5));
        assert_eq!(h.level("lewis", 20.0), 0.0);
        assert!(!h.stopped("bren", 5.1));
    }

    #[test]
    fn short_bursts_never_stop_it() {
        let mut h = Heat::default();
        let mut now = 0.0;
        for _ in 0..40 {
            for _ in 0..6 {
                now += 0.1;
                assert!(!h.shot("bren", 1.0 / 42.0, now));
            }
            now += 1.5;
        }
    }

    /// A heat no one can reach would only be a line on the screen.
    #[test]
    fn every_machine_gun_gets_too_hot_within_two_magazines() {
        for gun in crate::weapons::GUNS.iter().filter(|g| g.heat > 0.0) {
            let mut h = Heat::default();
            let shot = gun.bolt_ticks as f64 / 20.0;
            let r = &gun.reload;
            let reload = (r.open_ticks + r.clip_ticks + r.close_ticks) as f64 / 20.0;
            let mut now = 0.0;
            let mut hot = false;
            for _ in 0..2 {
                for _ in 0..gun.magazine {
                    now += shot;
                    hot |= h.shot(gun.id, gun.heat, now);
                }
                now += reload;
            }
            assert!(hot, "{}", gun.id);
        }
    }

    #[test]
    fn a_rifle_stays_cold() {
        let mut h = Heat::default();
        assert!(!h.shot("lee_enfield", 0.0, 1.0));
        assert_eq!(h.level("lee_enfield", 1.0), 0.0);
    }
}
