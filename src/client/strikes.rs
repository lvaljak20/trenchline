//! What was called in and is on its way: a ring where it comes down, how long it still takes, and
//! a warning to whoever stands too near.

use std::sync::{LazyLock, Mutex, MutexGuard};

use mod_api::{ClientHost, DrawContext, RenderLevelStageEvent, WorldDepth, WorldText};

use super::guns;
use crate::ID;
use crate::engine::ballistics::V3;
use crate::net::{Strike, Strikes};
use crate::radio::{MISSIONS, WARNS};

const HURTS: u32 = 0xFF_5A3C;
const HELPS: u32 = 0x8C_D86A;

#[derive(Default)]
struct State {
    all: Vec<Strike>,
    /// The game's clock when they were told, or 0 until the next frame.
    came: u64,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn on_strikes(m: Strikes) {
    let mut st = state();
    st.all = m.all;
    st.came = 0;
}

/// Each with the seconds that it still takes.
fn coming(clock: u64) -> Vec<(Strike, f64)> {
    let mut st = state();
    if st.came == 0 {
        st.came = clock;
    }
    let since = clock.saturating_sub(st.came) as f64 / 1000.0;
    // The server tells twice a second. A lost connection must not leave rings behind.
    if since > 4.0 {
        st.all.clear();
    }
    let left = |s: &Strike| (f64::from(s.left) / 20.0 - since).max(0.0);
    st.all.iter().map(|s| (s.clone(), left(s))).collect()
}

fn hurts(s: &Strike) -> bool {
    MISSIONS.get(usize::from(s.what)).is_some_and(|m| m.hurts)
}

pub fn draw(host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    let all = coming(host.millis());
    let me = host.local_player().map(|p| p.entity());
    let Some(eye) = me.and_then(|e| e.eye_position(host)) else {
        return;
    };
    let mut lines = Vec::new();
    for (s, left) in &all {
        let at: V3 = [s.x, s.y, s.z].map(f64::from);
        let colour = if hurts(s) { HURTS } else { HELPS };
        let wide = f64::from(s.wide);
        guns::ring(&mut lines, at, wide, 0xF0 << 24 | colour, 3.5);
        // One that closes in as the time runs out.
        let closes = (left / 6.0).clamp(0.03, 1.0);
        guns::ring(&mut lines, at, wide * closes, 0x90 << 24 | colour, 2.0);
        let far = (0..3).map(|i| (at[i] - eye[i]).powi(2)).sum::<f64>().sqrt();
        let name = MISSIONS.get(usize::from(s.what)).map_or("", |m| m.id);
        let key = format!("radio.{ID}.{name}");
        let name = host.translate(&key).unwrap_or(key);
        let time = format!("{left:.0} s");
        // Behind a glass they would be as many times larger.
        let zoom = super::kit::zoom();
        for (up, text, scale) in [(3.0, time, 2.6), (4.2, name, 1.7)] {
            let at = [at[0], at[1] + 2.3 + up * 0.055 * far.max(6.0) / zoom, at[2]];
            let text = WorldText::new(at, text, 0xFF << 24 | colour, WorldDepth::ThroughWalls);
            let _ = event
                .draw
                .text(&text.scale(scale / zoom as f32).scale_with_distance());
        }
    }
    if !lines.is_empty() {
        let _ = event.draw.lines(&lines);
    }
}

/// The time until the worst that comes down near `here`, if anything does.
fn danger(all: &[(Strike, f64)], here: V3) -> Option<f64> {
    let near = all.iter().filter(|(s, _)| {
        let far = (f64::from(s.x) - here[0]).hypot(f64::from(s.z) - here[2]);
        hurts(s) && far <= f64::from(s.wide) + WARNS
    });
    near.map(|(_, left)| *left).min_by(f64::total_cmp)
}

pub fn hud(host: &dyn ClientHost, draw: &mut dyn DrawContext) {
    let all = coming(host.millis());
    let me = host.local_player().map(|p| p.entity());
    let Some(left) = me
        .and_then(|e| e.position(host))
        .and_then(|p| danger(&all, p))
    else {
        return;
    };
    let words = |key: &str| {
        let key = format!("hud.{ID}.{key}");
        host.translate(&key).unwrap_or(key)
    };
    let line = format!("{}   {left:.0} s", words("danger").to_uppercase());
    let beat = 0.72 + 0.28 * (host.millis() as f64 / 130.0).sin();
    let colour = ((beat * 255.0) as u32) << 24 | HURTS;
    let [w, h] = draw.size();
    let scale = 1.5;
    let wide = draw.text_width(&line) * scale;
    let at = [((w - wide) / 2.0).floor(), (h * 0.24).floor()];
    draw.text_scaled(&line, at, colour, true, scale);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_hurts_and_is_near_is_a_danger() {
        let what = |id: &str| MISSIONS.iter().position(|m| m.id == id).unwrap() as u8;
        let strike = |id: &str, x: f32, left: f64| {
            let what = what(id);
            let wide = MISSIONS[usize::from(what)].wide as f32;
            let (y, z) = (64.0, 0.0);
            let s = Strike {
                what,
                x,
                y,
                z,
                wide,
                left: 0,
            };
            (s, left)
        };
        assert_eq!(danger(&[strike("smoke", 0.0, 3.0)], [0.0; 3]), None);
        assert_eq!(danger(&[strike("barrage", 90.0, 3.0)], [0.0; 3]), None);
        let two = [strike("barrage", 9.0, 3.0), strike("heavy", 9.0, 2.0)];
        assert_eq!(danger(&two, [0.0; 3]), Some(2.0));
    }
}
