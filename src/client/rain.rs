//! Rain and snow round the player where the mod's blocks are a roof. The game lets rain fall
//! through the blocks of mods, so near those the mod draws it instead, down to where it stops.
//! Everywhere else the game draws its own.

use std::sync::{Mutex, MutexGuard};

use mod_api::{
    BiomePrecipitation, ClientHost, Flow, Heightmap, Identifier, LevelRef, ParticleOptions,
    PipelineBlend, PipelineQuad, PipelineTexture, RenderLevelStageEvent, RenderPipeline,
    RenderPipelineRef, RenderWeatherEvent, SoundPlay, SoundSource, TickWeatherEffectsEvent,
    WorldDepth,
};

use crate::{ID, roofs};

/// How far round the camera it rains, in blocks, as in the game.
const REACH: i32 = 10;
/// Ticks between two looks at the roofs near by.
const LOOKS: u32 = 5;
/// Ticks between two sounds of rain, about.
const SOUNDS: u32 = 3;
const NAMES: [&str; 2] = ["rain", "snow"];

/// Where it rains or snows down to.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Column {
    x: i32,
    z: i32,
    /// It stops here.
    low: f64,
    snow: bool,
}

#[derive(Default)]
struct State {
    pipelines: [Option<RenderPipelineRef>; 2],
    ticks: u32,
    /// The camera's block at the last look.
    middle: Option<[i32; 3]>,
    /// Empty where the game's own rain is right.
    columns: Vec<Column>,
    /// This frame's rain, 0 to 1, and part of a tick.
    rain: f32,
    partial: f32,
    quiet: u32,
    seed: u32,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

/// Never held while the game is called, as the game may call the mod back.
fn with<T>(f: impl FnOnce(&mut State) -> T) -> T {
    let mut st: MutexGuard<'_, Option<State>> = STATE.lock().unwrap_or_else(|e| e.into_inner());
    f(st.get_or_insert_default())
}

fn id(name: &str) -> Option<Identifier> {
    Identifier::parse(&format!("{ID}:{name}")).ok()
}

pub fn pipelines(all: &mut Vec<RenderPipeline>) {
    for name in NAMES {
        let ids = (id(name), id("rain"), id(&format!("block/{name}")));
        if let (Some(own), Some(shader), Some(sprite)) = ids {
            let (blend, depth) = (PipelineBlend::Translucent, WorldDepth::Tested);
            let line = RenderPipeline::new(own, shader, blend, depth);
            all.push(line.optional().textured(PipelineTexture::Sprite(sprite)));
        }
    }
}

/// A number from 0 to 1 that is always the same for a column.
fn chance(x: i32, z: i32) -> f32 {
    let mixed = (x as u32).wrapping_mul(0x9E37_79B1) ^ (z as u32).wrapping_mul(0x85EB_CA77);
    let mixed = (mixed ^ (mixed >> 15)).wrapping_mul(0x2C1B_3C6D);
    ((mixed ^ (mixed >> 13)) & 0xFFFF) as f32 / 65536.0
}

/// How far a column's picture has moved down, in its own heights.
fn fallen(x: i32, z: i32, snow: bool, ticks: u32, partial: f32) -> f32 {
    let time = (ticks % 0x2_0000) as f32 + partial;
    let own = chance(x, z);
    if snow {
        time / 512.0 + own
    } else {
        // Each falls with a speed of its own.
        (time / 32.0 * (3.0 + own) + own * 8.0) % 32.0
    }
}

/// Looks where it rains down to. None: none of our blocks is a roof near by.
fn look(host: &dyn ClientHost, level: LevelRef, [mx, _, mz]: [i32; 3]) -> Option<Vec<Column>> {
    let near = -REACH..=REACH;
    let cells = near.clone().flat_map(|x| near.clone().map(move |z| (x, z)));
    let cells: Vec<(i32, i32)> = cells.map(|(x, z)| (mx + x, mz + z)).collect();
    let map = |kind| host.client_surface_heights(&cells, kind).ok();
    let (stops, all) = (
        map(Heightmap::MotionBlocking)?,
        map(Heightmap::WorldSurface)?,
    );
    let mut ours = false;
    let mut out = Vec::new();
    for ((x, z), (low, high)) in cells.into_iter().zip(stops.into_iter().zip(all)) {
        let (Some(low), Some(high)) = (low, high) else {
            continue;
        };
        // From the highest thing there is down to what the game knows.
        let roof = (low..high)
            .rev()
            .find(|y| level.block(host, [x, *y, z]).is_some_and(roofs::stops));
        ours |= roof.is_some();
        let low = roof.map_or(f64::from(low), |y| roofs::top(host, level, [x, y, z]));
        out.push((x, z, low));
    }
    ours.then(|| {
        let falls = |(x, z, low): (i32, i32, f64)| {
            let snow = match level.precipitation_at(host, [x, low.ceil() as i32, z])? {
                BiomePrecipitation::Rain => false,
                BiomePrecipitation::Snow => true,
                _ => return None,
            };
            Some(Column { x, z, low, snow })
        };
        out.into_iter().filter_map(falls).collect()
    })
}

/// Once a tick: looks for roofs, and makes the splashes and the sound where there are any.
pub fn tick(host: &mut dyn ClientHost, event: &TickWeatherEffectsEvent<'_>) -> Flow {
    let level = host.local_player().and_then(|p| p.level(host));
    let Some(level) = level.filter(|_| event.rain > 0.0) else {
        with(|st| {
            st.columns.clear();
            st.middle = None;
        });
        return Flow::Continue;
    };
    let middle = event.camera.map(|v| v.floor() as i32);
    let (late, missing) = with(|st| {
        st.ticks = st.ticks.wrapping_add(1);
        let late = st.middle != Some(middle) || st.ticks.is_multiple_of(LOOKS);
        (late, st.pipelines.iter().any(Option::is_none))
    });
    if missing {
        let assets = host.render_assets();
        let found = NAMES.map(|n| assets.render_pipeline(&id(n)?).ok());
        with(|st| st.pipelines = found);
    }
    if late {
        let columns = look(host, level, middle).unwrap_or_default();
        with(|st| {
            st.columns = columns;
            st.middle = Some(middle);
        });
    }
    let (drops, sound) = with(|st| splashes(st, event.camera, event.rain));
    let Some(drops) = drops else {
        return Flow::Continue;
    };
    if let Some(key) = roofs::splash() {
        let drop = ParticleOptions::simple(key);
        for at in drops {
            host.add_particle(&drop, at, [0.0; 3]);
        }
    }
    if let Some((at, above)) = sound {
        let (name, loud, pitch) = if above {
            ("minecraft:weather.rain.above", 0.1, 0.5)
        } else {
            ("minecraft:weather.rain", 0.2, 1.0)
        };
        let play = SoundPlay::at(name, SoundSource::Weather, at);
        host.play_local_sound(&play.with_volume(loud).with_pitch(pitch), 0);
    }
    Flow::Cancel
}

/// Where drops land in this tick, and the sound of one of them: where, and whether it is on a
/// roof over the listener. None where the game makes its own.
#[allow(clippy::type_complexity)]
fn splashes(
    st: &mut State,
    camera: [f64; 3],
    rain: f32,
) -> (Option<Vec<[f64; 3]>>, Option<([f64; 3], bool)>) {
    if st.columns.is_empty() {
        return (None, None);
    }
    let mut roll = || {
        st.seed = st.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f64::from(st.seed >> 8) / f64::from(1 << 24)
    };
    let mut out = Vec::new();
    for _ in 0..(100.0 * rain * rain) as u32 {
        let c = st.columns[(roll() * st.columns.len() as f64) as usize];
        if !c.snow && (c.low - camera[1]).abs() <= f64::from(REACH) {
            out.push([f64::from(c.x) + roll(), c.low, f64::from(c.z) + roll()]);
        }
    }
    st.quiet += 1;
    let mut sound = None;
    if let Some(last) = out.last().filter(|_| st.quiet > SOUNDS) {
        st.quiet = 0;
        let [x, z] = [camera[0], camera[2]].map(|v| v.floor() as i32);
        let covered = { st.columns.iter() }.any(|c| (c.x, c.z) == (x, z) && c.low > camera[1]);
        sound = Some((*last, covered && last[1] > camera[1] + 1.0));
    }
    (Some(out), sound)
}

/// Before the game draws its rain: not where the mod does.
pub fn frame(event: &RenderWeatherEvent<'_>) -> Flow {
    with(|st| {
        (st.rain, st.partial) = (event.rain, event.partial);
        let ready = st.pipelines.iter().all(Option::is_some);
        if event.rain > 0.0 && ready && !st.columns.is_empty() {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    })
}

/// A column as the game draws one: a sheet turned to the camera. None if it is all out of sight.
fn sheet(c: &Column, camera: [f64; 3], fallen: f32, rain: f32, light: f32) -> Option<PipelineQuad> {
    let reach = f64::from(REACH);
    let (low, high) = (c.low.max(camera[1] - reach), camera[1] + reach);
    let middle = [f64::from(c.x) + 0.5, f64::from(c.z) + 0.5];
    let (dx, dz) = (middle[0] - camera[0], middle[1] - camera[2]);
    let far = dx.hypot(dz);
    if low >= high || far < 1e-3 {
        return None;
    }
    let (wx, wz) = (-dz / far / 2.0, dx / far / 2.0);
    let (left, right) = (
        [middle[0] - wx, middle[1] - wz],
        [middle[0] + wx, middle[1] + wz],
    );
    let corners = [(left, high), (left, low), (right, low), (right, high)];
    // A picture is four blocks high.
    let v = |y: f64| ((-y / 4.0).rem_euclid(8.0) as f32) - fallen;
    let (top, bottom) = (v(high), v(high) + ((high - low) / 4.0) as f32);
    // It thins out with the distance.
    let near = 1.0 - ((far / reach) as f32).powi(2).min(1.0);
    let most = if c.snow { 0.8 } else { 1.0 };
    let alpha = (0.5 + (most - 0.5) * near) * rain.clamp(0.0, 1.0);
    let part = |v: f32| (v * 255.0) as u32;
    let grey = part(light);
    Some(PipelineQuad::new(
        corners.map(|([x, z], y)| [x, y, z]),
        [[0.0, top], [0.0, bottom], [1.0, bottom], [1.0, top]],
        part(alpha) << 24 | grey << 16 | grey << 8 | grey,
    ))
}

pub fn draw(host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    let level = host.local_player().and_then(|p| p.level(host));
    let dark = level.and_then(|l| l.get_sky_darken(host)).unwrap_or(0);
    let light = (1.0 - dark as f32 / 15.0).clamp(0.2, 1.0);
    let camera = event.view.camera;
    let (pipelines, sheets) = with(|st| {
        let mut sheets = [Vec::new(), Vec::new()];
        if st.rain > 0.0 {
            for c in &st.columns {
                let fallen = fallen(c.x, c.z, c.snow, st.ticks, st.partial);
                sheets[usize::from(c.snow)].extend(sheet(c, camera, fallen, st.rain, light));
            }
        }
        (st.pipelines, sheets)
    });
    for (i, quads) in sheets.iter().enumerate() {
        if let Some(line) = pipelines[i].filter(|_| !quads.is_empty())
            && event.draw.pipeline_quads(line, quads).is_err()
        {
            // The game's resources were loaded anew.
            with(|st| st.pipelines[i] = None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HERE: Column = Column {
        x: 3,
        z: 0,
        low: 66.0,
        snow: false,
    };

    #[test]
    fn rain_ends_at_the_roof() {
        let quad = sheet(&HERE, [0.5, 65.0, 0.5], 0.0, 1.0, 1.0).unwrap();
        let ys = quad.corners.map(|c| c[1]);
        assert_eq!(ys, [75.0, 66.0, 66.0, 75.0]);
        // A roof that is higher than it is drawn hides all of it.
        let high = Column { low: 80.0, ..HERE };
        assert!(sheet(&high, [0.5, 65.0, 0.5], 0.0, 1.0, 1.0).is_none());
    }

    #[test]
    fn a_sheet_is_a_block_wide_and_turned_to_the_camera() {
        let quad = sheet(&HERE, [0.5, 65.0, 0.5], 0.0, 1.0, 1.0).unwrap();
        let [a, _, b, _] = quad.corners;
        assert!((a[0] - b[0]).abs() < 1e-9 && ((a[2] - b[2]).abs() - 1.0).abs() < 1e-9);
    }

    #[test]
    fn rain_falls_down_and_faster_than_snow() {
        let speed = |snow| fallen(1, 2, snow, 11, 0.0) - fallen(1, 2, snow, 10, 0.0);
        assert!(speed(false) > 20.0 * speed(true) && speed(true) > 0.0);
        // What is lower in the picture has the greater v, so v must get less for it to come down.
        let top = |f| sheet(&HERE, [0.5, 65.0, 0.5], f, 1.0, 1.0).unwrap().uv[0][1];
        assert!(top(0.3) < top(0.2));
    }

    #[test]
    fn drops_land_on_the_roof() {
        let mut st = State {
            columns: vec![HERE],
            ..State::default()
        };
        let (drops, _) = splashes(&mut st, [0.5, 65.0, 0.5], 1.0);
        let drops = drops.unwrap();
        assert_eq!(drops.len(), 100);
        assert!(
            drops
                .iter()
                .all(|d| d[1] == 66.0 && (3.0..4.0).contains(&d[0]))
        );
        assert!(splashes(&mut State::default(), [0.0; 3], 1.0).0.is_none());
    }
}
