//! The view's kick. It is added to the player's own aim a little each frame, so the player can pull
//! against it.

use super::spec::RecoilSpec;

const RISE: f64 = 0.06;
const SETTLE: f64 = 0.35;

#[derive(Debug, Clone, Default)]
pub struct Recoil {
    kick: Option<Kick>,
}

#[derive(Debug, Clone)]
struct Kick {
    /// Seconds since the shot.
    age: f64,
    pitch: f64,
    yaw: f64,
    recovery: f64,
}

impl Recoil {
    /// `side` is from -1 to 1: how far, and which way, the kick goes sideways.
    pub fn shoot(&mut self, spec: &RecoilSpec, aiming: bool, side: f64) {
        let k = if aiming { spec.aim_multiplier } else { 1.0 };
        self.kick = Some(Kick {
            age: 0.0,
            pitch: -spec.pitch * k,
            yaw: spec.yaw * k * side,
            recovery: spec.recovery,
        });
    }

    /// How far to turn the view this frame, `[yaw, pitch]` in degrees, or none when it is still.
    pub fn step(&mut self, dt: f64) -> Option<[f64; 2]> {
        let k = self.kick.as_mut()?;
        let before = curve(k.age, k.recovery);
        k.age += dt.max(0.0);
        let by = curve(k.age, k.recovery) - before;
        let turn = [k.yaw * by, k.pitch * by];
        if k.age >= RISE + SETTLE {
            self.kick = None;
        }
        Some(turn)
    }
}

/// The part of the kick applied `t` seconds after the shot.
fn curve(t: f64, recovery: f64) -> f64 {
    if t < RISE {
        ease(t / RISE)
    } else {
        1.0 - recovery * ease((t - RISE) / SETTLE)
    }
}

pub fn ease(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::weapons::LEE_ENFIELD as GUN;

    /// The highest point of the kick and where it ends, at `fps`.
    fn run(fps: f64) -> (f64, f64) {
        let mut r = Recoil::default();
        r.shoot(&GUN.recoil, false, 0.0);
        let (mut pitch, mut top) = (0.0, 0.0f64);
        while let Some([_, by]) = r.step(1.0 / fps) {
            pitch += by;
            top = top.min(pitch);
        }
        (top, pitch)
    }

    #[test]
    fn kicks_up_then_settles_partly() {
        let (top, end) = run(240.0);
        assert!((top + GUN.recoil.pitch).abs() < 0.1, "{top}");
        assert!((end + GUN.recoil.pitch * (1.0 - GUN.recoil.recovery)).abs() < 1e-9);
    }

    #[test]
    fn ends_in_the_same_place_at_any_frame_rate() {
        for fps in [15.0, 30.0, 144.0, 1000.0] {
            assert!((run(fps).1 - run(60.0).1).abs() < 1e-9, "{fps}");
        }
    }

    #[test]
    fn still_without_a_shot() {
        assert!(Recoil::default().step(0.1).is_none());
    }
}
