//! Bullets that go past: the crack they make by the ear, and the traces of tracer rounds.

use std::sync::{LazyLock, Mutex, MutexGuard};

use mod_api::{ClientHost, RenderLevelStageEvent, SoundPlay, WorldDepth, WorldLine};

use crate::engine::ballistics::{V3, along, passes};
use crate::net::Streak;

/// A trace is slower than a bullet, or it would not be seen: blocks a second.
const SPEED: f64 = 260.0;
const LONG: f64 = 7.0;
/// How near a bullet must pass to be heard, in blocks.
const NEAR: f64 = 5.0;
/// One's own trace begins at the barrel, below and to the right of the eye.
const MUZZLE: [f64; 3] = [0.14, -0.16, 1.2];
const GLOW: u32 = 0xFFFF_9A3C;
const CORE: u32 = 0xFFFF_F0C0;
/// No more than this are kept.
const MOST: usize = 64;

struct Trace {
    from: V3,
    dir: V3,
    far: f64,
    /// Milliseconds of the game's clock; none until it is first seen.
    born: Option<u64>,
}

#[derive(Default)]
struct State {
    heard: Vec<Streak>,
    traces: Vec<Trace>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn on_streak(s: Streak) {
    // The din of the gun at hand drowns the bullets that leave it.
    let deaf = super::guns::rapid().is_some();
    let mut st = state();
    if s.glows && st.traces.len() < MOST {
        let from = [s.x, s.y, s.z];
        let dir = [s.dx, s.dy, s.dz].map(f64::from);
        let far = f64::from(s.far);
        st.traces.push(if s.mine {
            mine(from, dir, far)
        } else {
            Trace {
                from,
                dir,
                far,
                born: None,
            }
        });
    }
    if !s.mine && !deaf && st.heard.len() < MOST {
        st.heard.push(s);
    }
}

/// From the barrel to where the bullet, which left from the eye, came to.
fn mine(eye: V3, dir: V3, far: f64) -> Trace {
    let flat = dir[0].hypot(dir[2]).max(1e-6);
    let right = [-dir[2] / flat, 0.0, dir[0] / flat];
    let [x, y, z] = MUZZLE;
    let from: V3 = std::array::from_fn(|i| eye[i] + right[i] * x + dir[i] * z);
    let from = [from[0], from[1] + y, from[2]];
    let end = along(eye, dir, far);
    let long = (0..3).map(|i| (end[i] - from[i]).powi(2)).sum::<f64>();
    let far = long.sqrt().max(1e-6);
    Trace {
        from,
        dir: std::array::from_fn(|i| (end[i] - from[i]) / far),
        far,
        born: None,
    }
}

pub fn tick(host: &mut dyn ClientHost) {
    let heard = std::mem::take(&mut state().heard);
    let Some(ear) = host
        .local_player()
        .and_then(|p| p.entity().eye_position(host))
    else {
        return;
    };
    // Of a burst, the nearest one is enough.
    let near = heard.iter().map(|s| {
        let dir = [s.dx, s.dy, s.dz].map(f64::from);
        passes([s.x, s.y, s.z], dir, s.far.into(), ear)
    });
    let near = near.fold(f64::INFINITY, f64::min);
    if near < NEAR {
        let loud = (1.0 - near / NEAR) as f32;
        let pitch = 0.9 + 0.25 * (host.millis() % 97) as f32 / 97.0;
        let sound = format!("{}:gun.crack", crate::ID);
        let play = SoundPlay::ui(&sound)
            .with_volume(0.25 + 0.75 * loud)
            .with_pitch(pitch);
        host.play_local_sound(&play, 0);
    }
}

/// The part of a trace that is seen after `seconds`, as ways along it. None once it is over.
fn seen(far: f64, seconds: f64) -> Option<[f64; 2]> {
    let head = seconds * SPEED;
    let tail = head - LONG;
    (tail < far).then_some([tail.max(0.0), head.min(far)])
}

pub fn draw(host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    let now = host.millis();
    let mut lines = Vec::new();
    state().traces.retain_mut(|t| {
        let born = *t.born.get_or_insert(now);
        // It is seen from its first frame on.
        let seconds = now.saturating_sub(born) as f64 / 1000.0 + 0.012;
        let Some([a, b]) = seen(t.far, seconds) else {
            return false;
        };
        let (from, to) = (along(t.from, t.dir, a), along(t.from, t.dir, b));
        lines.push(WorldLine::new(from, to, GLOW, 4.0, WorldDepth::Tested));
        lines.push(WorldLine::new(from, to, CORE, 1.6, WorldDepth::Tested));
        true
    });
    if !lines.is_empty() {
        let _ = event.draw.lines(&lines);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_trace_runs_to_its_end_and_is_gone() {
        assert_eq!(seen(100.0, 0.01), Some([0.0, 2.6]));
        let [a, b] = seen(100.0, 0.39).unwrap();
        assert!(b == 100.0 && a > 93.0);
        assert_eq!(seen(100.0, 0.5), None);
    }

    #[test]
    fn ones_own_trace_ends_where_the_bullet_did() {
        let t = mine([0.0, 70.0, 0.0], [0.0, 0.0, 1.0], 50.0);
        let end = along(t.from, t.dir, t.far);
        assert!((end[2] - 50.0).abs() < 1e-9 && (end[1] - 70.0).abs() < 1e-9);
        // Looking to +z, the right hand is at -x.
        assert!(t.from[0] < 0.0 && t.from[1] < 70.0);
    }
}
