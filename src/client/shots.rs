//! Bullets that go past: the crack they make by the ear, and the light of tracer rounds, which bounce off hard ground.

use std::sync::{LazyLock, Mutex, MutexGuard};

use mod_api::{BlockFace, CameraPoseEvent, ClientHost, ClipBlock, ClipFluid, SoundPlay};

use super::glow::Lights;
use crate::engine::ballistics::{V3, along, passes};
use crate::engine::load::{TRACES, bounce};
use crate::net::Streak;

/// A trace is slower than a bullet, or it would not be seen: blocks a second.
const SPEED: f64 = 230.0;
const LONG: f64 = 9.0;
/// How wide a trace is, and the glow round its head, in blocks.
const WIDE: f64 = 0.10;
const HALO: f64 = 0.75;
/// Seconds that one still burns after it bounced, and how fast it falls.
const BOUNCES: f64 = 0.95;
const FALLS: f64 = 11.0;
/// How near a bullet must pass to be heard, in blocks.
const NEAR: f64 = 5.0;
/// One's own trace begins at the barrel, below and to the right of the eye.
const MUZZLE: [f64; 3] = [0.14, -0.16, 1.2];
/// No more than this are kept.
const MOST: usize = 64;

struct Trace {
    from: V3,
    dir: V3,
    far: f64,
    /// Milliseconds of the game's clock; none until it is first seen.
    born: Option<u64>,
    colour: [f64; 3],
}

/// A trace that bounced: from where, how fast, and since when.
struct Bounced {
    at: V3,
    motion: V3,
    born: u64,
    colour: [f64; 3],
}

#[derive(Default)]
struct State {
    heard: Vec<Streak>,
    traces: Vec<Trace>,
    bounced: Vec<Bounced>,
    /// How much near misses press on this player, 0 to 1.
    pressed: f64,
    clock: u64,
}

/// A bullet this near presses, and each a little more.
const PRESSES: f64 = 3.0;
const EACH: f64 = 0.5;
/// Seconds until one is calm again.
const CALMS: f64 = 3.5;
/// The most that the view shakes, in degrees.
const SHAKE: f64 = 0.55;

pub fn pressed() -> f64 {
    state().pressed
}

pub fn frame(clock: u64) {
    let mut st = state();
    let seconds = clock.saturating_sub(st.clock).min(100) as f64 / 1000.0;
    st.clock = clock;
    st.pressed = (st.pressed - seconds / CALMS).max(0.0);
}

/// Under fire, the view does not stay still.
pub fn shake(host: &dyn ClientHost, event: &mut CameraPoseEvent<'_>) {
    let much = pressed().powi(2) * SHAKE;
    if much > 0.0 {
        let t = host.millis() as f64 / 1000.0;
        event.yaw += (much * ((t * 23.0).sin() + (t * 41.0).sin()) / 2.0) as f32;
        event.pitch += (much * ((t * 29.0).cos() + (t * 37.0).sin()) / 2.0) as f32;
    }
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
        let colour = TRACES[usize::from(s.tint) % TRACES.len()];
        let trace = if s.mine {
            mine(from, dir, far)
        } else {
            Trace {
                from,
                dir,
                far,
                born: None,
                colour,
            }
        };
        st.traces.push(Trace { colour, ..trace });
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
        colour: TRACES[0],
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
    if near < PRESSES {
        let mut st = state();
        st.pressed = (st.pressed + EACH * (1.0 - 0.5 * near / PRESSES)).min(1.0);
    }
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

/// Which way a face looks.
fn normal(face: BlockFace) -> V3 {
    match face {
        BlockFace::Down => [0.0, -1.0, 0.0],
        BlockFace::Up => [0.0, 1.0, 0.0],
        BlockFace::North => [0.0, 0.0, -1.0],
        BlockFace::South => [0.0, 0.0, 1.0],
        BlockFace::West => [-1.0, 0.0, 0.0],
        _ => [1.0, 0.0, 0.0],
    }
}

/// A trace came to its end: off what it met, if that was a wall or the ground.
fn off(host: &dyn ClientHost, t: &Trace, now: u64) -> Option<Bounced> {
    let level = host.local_player().and_then(|p| p.level(host))?;
    let (a, b) = (
        along(t.from, t.dir, t.far - 0.4),
        along(t.from, t.dir, t.far + 0.3),
    );
    let hit = level.clip(host, a, b, ClipBlock::Collider, ClipFluid::None)?;
    let lot = |by: u64| ((now / 3).wrapping_mul(by) % 101) as f64 / 101.0;
    let lots = [lot(7919), lot(104_729), lot(15_485)];
    let motion = (!hit.miss).then(|| bounce(t.dir, normal(hit.face), lots))??;
    let at = along(hit.location, normal(hit.face), 0.05);
    let (born, colour) = (now, t.colour);
    Some(Bounced {
        at,
        motion,
        born,
        colour,
    })
}

pub fn shine(host: &dyn ClientHost, now: u64, l: &mut Lights) {
    let traces = std::mem::take(&mut state().traces);
    let (mut still, mut off_now) = (Vec::new(), Vec::new());
    for mut t in traces {
        let first = t.born.is_none();
        let born = *t.born.get_or_insert(now);
        // It is seen from its first frame on.
        let seconds = now.saturating_sub(born) as f64 / 1000.0 + if first { 0.012 } else { 0.0 };
        let Some([a, b]) = seen(t.far, seconds) else {
            off_now.extend(off(host, &t, now));
            continue;
        };
        let (from, to) = (along(t.from, t.dir, a), along(t.from, t.dir, b));
        l.streak(from, to, WIDE, t.colour, 1.0);
        // From behind or before, the streak is only a point: its head is what glows.
        // Right before the eyes it would fill the view.
        let far = l.far(to);
        let r = HALO.min(far * 0.07).max(far * 0.016);
        l.round(to, r, t.colour, 0.85);
        still.push(t);
    }
    let mut st = state();
    still.append(&mut st.traces);
    st.traces = still;
    if st.bounced.len() < MOST {
        st.bounced.append(&mut off_now);
    }
    st.bounced.retain(|b| {
        let t = now.saturating_sub(b.born) as f64 / 1000.0;
        if t >= BOUNCES {
            return false;
        }
        let at = |t: f64| -> V3 {
            let fall = |i| if i == 1 { FALLS * t * t / 2.0 } else { 0.0 };
            std::array::from_fn(|i| b.at[i] + b.motion[i] * t - fall(i))
        };
        let left = (1.0 - t / BOUNCES).powf(0.6);
        l.streak(at((t - 0.05).max(0.0)), at(t), WIDE * 0.7, b.colour, left);
        l.round(at(t), HALO * 0.7, b.colour, 0.7 * left);
        if t < 0.08 {
            l.round(b.at, 0.6, b.colour, 0.8 - t * 10.0);
        }
        true
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_trace_runs_to_its_end_and_is_gone() {
        let [a, b] = seen(100.0, 0.01).unwrap();
        assert!(a == 0.0 && (b - 2.3).abs() < 1e-9);
        let [a, b] = seen(100.0, 0.44).unwrap();
        assert!(b == 100.0 && a > 91.0);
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
