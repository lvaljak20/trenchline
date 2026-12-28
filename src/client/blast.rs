//! A blast as this player has it: the flash at once, the bang when it gets here, the ground that
//! shakes, and the ringing in the ears after one near by.

use std::sync::{LazyLock, Mutex, MutexGuard};

use mod_api::{CameraPoseEvent, ClientHost, DrawContext, SoundPlay, SoundSource};

use crate::ID;
use crate::engine::crater::{felt, heard_after};
use crate::net::Boom;

/// Seconds until the view is still again, and until the eyes see after a flash.
const STILLS: f64 = 0.55;
const FADES: f64 = 0.22;
/// Seconds in which ears do not ring anew.
const RINGS: f64 = 5.0;
/// From this far on, only a rumble is heard.
const FAR: f64 = 110.0;
/// No more than this wait to be heard.
const MOST: usize = 48;

struct Coming {
    boom: Boom,
    /// When it went off, by this file's clock. None until the first tick after.
    began: Option<f64>,
}

#[derive(Default)]
struct State {
    coming: Vec<Coming>,
    clock: u64,
    now: f64,
    /// Degrees that the view shakes by.
    shakes: f64,
    /// How white the screen is, 0 to 1.
    flash: f64,
    rang: Option<f64>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn on_boom(boom: Boom) {
    let mut st = state();
    if st.coming.len() < MOST {
        st.coming.push(Coming { boom, began: None });
    }
}

pub fn frame(clock: u64) {
    let mut st = state();
    let dt = clock.saturating_sub(st.clock).min(250) as f64 / 1000.0;
    st.clock = clock;
    st.now += dt;
    st.shakes *= (-dt / STILLS * 3.0).exp();
    st.flash = (st.flash - dt / FADES).max(0.0);
}

/// Once a tick.
pub fn tick(host: &mut dyn ClientHost) {
    let me = host.local_player().map(|p| p.entity());
    let Some(ear) = me.and_then(|e| e.eye_position(host)) else {
        return state().coming.clear();
    };
    let far = |b: &Boom| {
        let at = [b.x, b.y, b.z].map(f64::from);
        (0..3).map(|i| (at[i] - ear[i]).powi(2)).sum::<f64>().sqrt()
    };
    let mut plays = Vec::new();
    {
        let mut st = state();
        let st = &mut *st;
        let now = st.now;
        for c in &mut st.coming {
            if c.began.is_none() {
                c.began = Some(now);
                let near = 1.0 - far(&c.boom) / (f64::from(c.boom.power) * 6.0 + 4.0);
                st.flash = st.flash.max(near.clamp(0.0, 1.0) * 0.5);
            }
        }
        let due = |c: &Coming| {
            c.began
                .is_some_and(|b| now - b >= heard_after(far(&c.boom)))
        };
        let heard: Vec<Boom> = st
            .coming
            .extract_if(.., |c| due(c))
            .map(|c| c.boom)
            .collect();
        for b in heard {
            let (far, power) = (far(&b), f64::from(b.power));
            let (shakes, rings) = felt(power, far);
            st.shakes = (st.shakes + shakes).min(2.6);
            let at = [b.x, b.y, b.z].map(f64::from);
            let (name, loud, pitch) = if far > FAR {
                (
                    format!("{ID}:blast.far"),
                    6.0 + power * 3.0,
                    1.1 - power * 0.04,
                )
            } else {
                let name = "minecraft:entity.generic.explode".to_owned();
                (name, 4.0 + power * 1.5, 1.15 - power * 0.06)
            };
            let play = SoundPlay::at(&name, SoundSource::Blocks, at);
            plays.push(play.with_volume(loud as f32).with_pitch(pitch as f32));
            if rings > 0.05 && st.rang.is_none_or(|r| now - r > RINGS) {
                st.rang = Some(now);
                let ring = SoundPlay::ui(&format!("{ID}:blast.ring"));
                plays.push(ring.with_volume((0.25 + 0.75 * rings) as f32));
            }
        }
    }
    for play in plays {
        host.play_local_sound(&play, 0);
    }
}

pub fn shake(host: &dyn ClientHost, event: &mut CameraPoseEvent<'_>) {
    let much = state().shakes;
    if much > 0.01 {
        let t = host.millis() as f64 / 1000.0;
        event.yaw += (much * ((t * 31.0).sin() + (t * 53.0).sin()) / 2.0) as f32;
        event.pitch += (much * ((t * 37.0).cos() + (t * 47.0).sin()) / 2.0) as f32;
    }
}

pub fn draw(draw: &mut dyn DrawContext) {
    let much = state().flash;
    if much > 0.01 {
        let [w, h] = draw.size();
        draw.fill([0.0, 0.0, w, h], ((much * 255.0) as u32) << 24 | 0xFF_F4DC);
    }
}
