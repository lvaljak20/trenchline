//! What shines in the dark on this player's screen: the flashes of others' guns, blasts, flares
//! under their parachutes and searchlights, and the mist that hides them.

use std::sync::{LazyLock, Mutex, MutexGuard};

use mod_api::{
    ClientHost, ClipBlock, ClipFluid, ComputeFogColorEvent, DrawContext, FogType, RenderFogEvent,
    RenderLevelStageEvent, WorldDepth, WorldLine, WorldQuad,
};

use super::glow::{Lights, argb, long};
use super::{flame, shots};
use crate::engine::ballistics::{V3, along};
use crate::engine::mist;
use crate::net::{Air, Boom, Flash, GlowAt, Glows};

/// Seconds that a flash and the light of a blast are seen.
const FLASHES: f64 = 0.075;
const BLASTS: f64 = 0.38;
/// Milliseconds between two words of where flares are.
const TOLD: f64 = 100.0;
/// Seconds that mist takes to change.
const CHANGES: f64 = 5.0;
const FIRE: [f64; 3] = [1.0, 0.72, 0.34];
const LAMP: [f64; 3] = [0.92, 0.96, 1.0];
/// No more than this many flashes are kept.
const MOST: usize = 80;

struct Burst {
    at: V3,
    power: f64,
    blast: bool,
    born: Option<u64>,
}

struct Flare {
    id: u16,
    from: V3,
    to: V3,
    colour: [f64; 3],
    lit: bool,
    told: Option<u64>,
}

/// A searchlight that is on: where its light begins, where it points and how far it is clear.
pub struct Lamp {
    pub at: V3,
    pub dir: V3,
    pub far: f64,
    pub whole: f64,
}

#[derive(Default)]
struct State {
    bursts: Vec<Burst>,
    flares: Vec<Flare>,
    lamps: Vec<Lamp>,
    mist: f64,
    comes: f64,
    clock: u64,
    /// How much lamps blind this player, 0 to 1, and how much they are about to.
    glare: f64,
    dazzles: f64,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

fn burst(at: V3, power: f64, blast: bool) {
    let mut st = state();
    if st.bursts.len() < MOST {
        let born = None;
        st.bursts.push(Burst {
            at,
            power,
            blast,
            born,
        });
    }
}

pub fn on_flash(f: &Flash) {
    burst([f.x, f.y, f.z].map(f64::from), f64::from(f.power), false);
}

pub fn on_boom(b: &Boom) {
    burst([b.x, b.y, b.z].map(f64::from), f64::from(b.power), true);
}

pub fn on_air(a: &Air) {
    state().comes = f64::from(a.mist) / 255.0;
}

pub fn on_glows(g: Glows) {
    let mut st = state();
    let old = std::mem::take(&mut st.flares);
    let flare = |g: GlowAt| {
        let to = [g.x, g.y, g.z].map(f64::from);
        // On from where it was going.
        let from = old.iter().find(|f| f.id == g.id).map_or(to, |f| f.to);
        Flare {
            id: g.id,
            from,
            to,
            colour: [g.r, g.g, g.b].map(|v| f64::from(v) / 255.0),
            lit: g.lit,
            told: None,
        }
    };
    st.flares = g.all.into_iter().map(flare).collect();
}

pub fn lamp(lamp: Lamp) {
    let mut st = state();
    if st.lamps.len() < 32 {
        st.lamps.push(lamp);
    }
}

/// Once a frame.
pub fn frame(clock: u64) {
    let mut st = state();
    let dt = clock.saturating_sub(st.clock).min(250) as f64 / 1000.0;
    st.clock = clock;
    let step = dt / CHANGES;
    st.mist += (st.comes - st.mist).clamp(-step, step);
    // Eyes are blinded at once and see again slowly.
    let to = st.dazzles;
    st.glare = if to > st.glare {
        (st.glare + dt * 6.0).min(to)
    } else {
        (st.glare - dt * 0.7).max(to)
    };
}

pub fn fog(event: &mut RenderFogEvent<'_>) {
    let Some(sight) = mist::sight(state().mist) else {
        return;
    };
    if event.fog_type != FogType::Atmospheric {
        return;
    }
    let (sight, fog) = (sight as f32, &mut *event.fog);
    fog.environmental_start = fog.environmental_start.min(sight * 0.04);
    fog.environmental_end = fog.environmental_end.min(sight);
    fog.sky_end = fog.sky_end.min(sight * 1.6);
    fog.cloud_end = fog.cloud_end.min(sight * 1.6);
}

pub fn fog_colour(event: &mut ComputeFogColorEvent<'_>) {
    let much = (state().mist * 0.6) as f32;
    if much > 0.0 && event.fog_type == FogType::Atmospheric {
        let [r, g, b] = *event.rgb;
        let grey = r * 0.3 + g * 0.5 + b * 0.2;
        *event.rgb = [r, g, b].map(|v| v + (grey - v) * much);
    }
}

/// How bright a flare is now: magnesium never burns evenly.
fn flicker(now: u64, id: u16) -> f64 {
    let t = now as f64 / 1000.0 + f64::from(id) * 3.7;
    0.86 + 0.08 * (t * 21.0).sin() + 0.06 * (t * 47.0).sin()
}

/// The silk over a flare and its lines.
fn parachute(at: V3, now: u64, event: &mut RenderLevelStageEvent<'_>) {
    let t = now as f64 / 1000.0;
    let (sx, sz) = ((t * 0.9).sin() * 0.25, (t * 0.7).cos() * 0.25);
    let ring = |x: f64, z: f64| [at[0] + sx + x * 0.85, at[1] + 2.1, at[2] + sz + z * 0.85];
    let top = |x: f64, z: f64| [at[0] + sx + x * 0.4, at[1] + 2.6, at[2] + sz + z * 0.4];
    let square = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let mut quads = Vec::new();
    let mut lines = Vec::new();
    for n in 0..4 {
        let ((ax, az), (bx, bz)) = (square[n], square[(n + 1) % 4]);
        let corners = [top(ax, az), ring(ax, az), ring(bx, bz), top(bx, bz)];
        let shade = if n % 2 == 0 { 0xF0E8_E4D6 } else { 0xF0CF_CABB };
        quads.push(WorldQuad::new(corners, shade, WorldDepth::Tested));
        lines.push(WorldLine::new(
            ring(ax, az),
            at,
            0xC0B0_AC9C,
            1.0,
            WorldDepth::Tested,
        ));
    }
    let lid = square.map(|(x, z)| top(x, z));
    quads.push(WorldQuad::new(lid, 0xF0F4_F0E4, WorldDepth::Tested));
    let _ = event.draw.quads(&quads);
    let _ = event.draw.lines(&lines);
}

/// How much a lamp shines into eyes that look along `look`, 0 to 1.
fn dazzle(lamp: &Lamp, eye: V3, look: V3) -> f64 {
    let to: V3 = std::array::from_fn(|i| eye[i] - lamp.at[i]);
    let far = long(to);
    if far < 1.0 || far > lamp.far + 2.0 {
        return 0.0;
    }
    let dot = |a: V3, b: V3| (0..3).map(|i| a[i] * b[i]).sum::<f64>();
    let inside = ((dot(to, lamp.dir) / far - 0.985) / 0.012).clamp(0.0, 1.0);
    let sees = ((-dot(to, look) / far - 0.45) / 0.5).clamp(0.0, 1.0);
    inside * sees * (1.0 - far / (lamp.whole * 1.3)).max(0.0)
}

pub fn draw(host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    let now = host.millis();
    let camera = event.view.camera;
    let (mist, lamps) = {
        let mut st = state();
        (st.mist, std::mem::take(&mut st.lamps))
    };
    let mut l = Lights::new(camera, mist);
    shots::shine(host, now, &mut l);
    flame::shine(now, &mut l);
    let mut hung = Vec::new();
    {
        let mut st = state();
        st.bursts.retain_mut(|b| {
            let born = *b.born.get_or_insert(now);
            let lasts = if b.blast { BLASTS } else { FLASHES };
            let t = now.saturating_sub(born) as f64 / 1000.0 / lasts;
            if t >= 1.0 {
                return false;
            }
            let left = 1.0 - t;
            if b.blast {
                let r = 1.5 + b.power * 1.6;
                l.round(b.at, r * (0.7 + 0.5 * t), FIRE, left * left);
                l.round(b.at, r * 3.5, FIRE, 0.35 * left);
            } else {
                let far = l.far(b.at);
                // From afar it is a spark that is still seen.
                let r = (0.42 * b.power).max(far * 0.008);
                l.round(b.at, r * 1.3, FIRE, left);
                l.round(b.at, r * 4.5, FIRE, 0.30 * left);
            }
            true
        });
        for f in &mut st.flares {
            let told = *f.told.get_or_insert(now);
            let part = (now.saturating_sub(told) as f64 / TOLD).min(1.0);
            let at: V3 = std::array::from_fn(|i| f.from[i] + (f.to[i] - f.from[i]) * part);
            let bright = flicker(now, f.id) * if f.lit { 1.0 } else { 0.7 };
            let r = (if f.lit { 0.8 } else { 0.35 }) + l.far(at) * 0.022;
            l.round(at, r * bright, f.colour, 1.0);
            l.round(at, r * 5.0, f.colour, 0.34 * bright);
            if f.lit {
                hung.push(at);
            }
        }
    }
    let me = host.local_player();
    let eye = me.and_then(|p| p.entity().eye_position(host));
    let look = me.and_then(|p| p.entity().rotation(host));
    let level = me.and_then(|p| p.level(host));
    let mut dazzled: f64 = 0.0;
    for lamp in &lamps {
        let wide = |s: f64| 0.24 + 0.05 * s;
        // Mist and rain make a beam plain to see.
        let strength = 0.20 + 0.35 * mist;
        l.beam(lamp, wide, LAMP, strength);
        let end = along(lamp.at, lamp.dir, lamp.far - 0.4);
        if lamp.far < lamp.whole {
            l.round(end, wide(lamp.far) * 1.6, LAMP, 0.22);
        }
        let (Some(eye), Some([yaw, pitch])) = (eye, look) else {
            continue;
        };
        let look = crate::base::way([yaw, -pitch]);
        let mut much = dazzle(lamp, eye, look);
        if much > 0.0 {
            let from = along(lamp.at, lamp.dir, 0.3);
            let clip =
                level.and_then(|v| v.clip(host, from, eye, ClipBlock::Collider, ClipFluid::None));
            if clip.is_none_or(|c| !c.miss) {
                much = 0.0;
            }
        }
        dazzled = dazzled.max(much);
        // The lens itself, and more of it for whom it points at.
        let toward: V3 = std::array::from_fn(|i| camera[i] - lamp.at[i]);
        let far = long(toward).max(1e-6);
        let cos = (0..3).map(|i| toward[i] * lamp.dir[i]).sum::<f64>() / far;
        if cos > 0.0 {
            let r = 0.5 + far * 0.03 * cos.powi(6);
            l.round(lamp.at, r, LAMP, 0.35 + 0.65 * cos.powi(6));
        }
    }
    state().dazzles = dazzled;
    for at in hung {
        parachute(at, now, event);
    }
    l.draw(host, event);
}

/// Whoever looks into a searchlight sees little else.
pub fn hud(draw: &mut dyn DrawContext) {
    let much = state().glare;
    if much > 0.01 {
        let [w, h] = draw.size();
        draw.fill([0.0, 0.0, w, h], argb([1.0, 0.99, 0.94], much * 0.88));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lamp_blinds_only_who_looks_into_it() {
        let lamp = Lamp {
            at: [0.0; 3],
            dir: [0.0, 0.0, 1.0],
            far: 90.0,
            whole: 90.0,
        };
        let ahead = [0.0, 0.0, 20.0];
        assert!(dazzle(&lamp, ahead, [0.0, 0.0, -1.0]) > 0.7);
        assert_eq!(dazzle(&lamp, ahead, [0.0, 0.0, 1.0]), 0.0);
        assert_eq!(dazzle(&lamp, [9.0, 0.0, 20.0], [0.0, 0.0, -1.0]), 0.0);
        let wall = Lamp { far: 10.0, ..lamp };
        assert_eq!(dazzle(&wall, ahead, [0.0, 0.0, -1.0]), 0.0);
    }

    #[test]
    fn a_flare_flickers_but_never_goes_out() {
        assert!((0..5000).all(|t| (0.7..=1.01).contains(&flicker(t, 3))));
    }
}
