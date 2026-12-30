//! Light that is added to what is behind it: tracers, flashes, flares and beams. They all go to the
//! game's own additive blending through one shader, `glow.wgsl`.

use std::sync::{LazyLock, Mutex, MutexGuard};

use mod_api::{
    ClientHost, Identifier, PipelineBlend, PipelineQuad, RenderLevelStageEvent, RenderPipeline,
    RenderPipelineRef, WorldDepth,
};

use super::night::Lamp;
use crate::ID;
use crate::engine::ballistics::V3;

const NAMES: [(&str, PipelineBlend); 2] = [
    ("fire", PipelineBlend::Translucent),
    ("glow", PipelineBlend::Additive),
];
/// The most quads of each kind in a frame. The game allows the whole view 4,096.
const MOST: usize = 1400;

#[derive(Default)]
struct State {
    pipelines: [Option<RenderPipelineRef>; 2],
    tried: u64,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

fn id(name: &str) -> Option<Identifier> {
    Identifier::parse(&format!("{ID}:{name}")).ok()
}

pub fn pipelines(all: &mut Vec<RenderPipeline>) {
    for (name, blend) in NAMES {
        if let (Some(own), Some(shader)) = (id(name), id(name)) {
            all.push(RenderPipeline::new(own, shader, blend, WorldDepth::Tested).optional());
        }
    }
}

pub fn argb([r, g, b]: [f64; 3], alpha: f64) -> u32 {
    let part = |v: f64| (v.clamp(0.0, 1.0) * 255.0) as u32;
    part(alpha) << 24 | part(r) << 16 | part(g) << 8 | part(b)
}

fn sub(a: V3, b: V3) -> V3 {
    std::array::from_fn(|i| a[i] - b[i])
}

fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub fn long(v: V3) -> f64 {
    v.iter().map(|v| v * v).sum::<f64>().sqrt()
}

fn unit(v: V3) -> Option<V3> {
    let far = long(v);
    (far > 1e-6).then(|| v.map(|v| v / far))
}

/// What shines in this frame, seen from one place.
pub struct Lights {
    pub camera: V3,
    /// How much of a light far off the mist lets through.
    pub mist: f64,
    fire: Vec<(f64, PipelineQuad)>,
    glow: Vec<PipelineQuad>,
}

impl Lights {
    pub fn new(camera: V3, mist: f64) -> Self {
        let (fire, glow) = (Vec::new(), Vec::new());
        Self {
            camera,
            mist,
            fire,
            glow,
        }
    }

    pub fn far(&self, at: V3) -> f64 {
        long(sub(at, self.camera))
    }

    /// What mist leaves of a light at this distance.
    fn dimmed(&self, far: f64) -> f64 {
        (-far * self.mist.powi(2) / 90.0).exp()
    }

    /// The corners of a square that faces the camera.
    fn facing(&self, at: V3, r: f64) -> Option<[V3; 4]> {
        let to = unit(sub(at, self.camera))?;
        let right = unit(cross(to, [0.0, 1.0, 0.0])).unwrap_or([1.0, 0.0, 0.0]);
        let up = cross(right, to);
        let corner = |x: f64, y: f64| -> V3 {
            std::array::from_fn(|i| at[i] + (right[i] * x + up[i] * y) * r)
        };
        Some([
            corner(-1.0, 1.0),
            corner(-1.0, -1.0),
            corner(1.0, -1.0),
            corner(1.0, 1.0),
        ])
    }

    /// A round light, white in its middle.
    pub fn round(&mut self, at: V3, r: f64, colour: [f64; 3], strength: f64) {
        let strength = strength * self.dimmed(self.far(at));
        if let Some(corners) = self.facing(at, r).filter(|_| strength > 0.004)
            && self.glow.len() < MOST
        {
            let uv = [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]];
            let quad = PipelineQuad::new(corners, uv, argb(colour, strength));
            self.glow.push(quad);
        }
    }

    /// A band of light from one place to another. `kind`: 1 a streak, 2 a beam. `part`: how far
    /// along the whole of it these two places are.
    fn band(
        &mut self,
        kind: u8,
        [a, b]: [V3; 2],
        [wa, wb]: [f64; 2],
        [pa, pb]: [f32; 2],
        colour: u32,
    ) {
        let way = sub(b, a);
        let side = |at: V3| unit(cross(way, sub(at, self.camera)));
        let (Some(sa), Some(sb)) = (side(a), side(b)) else {
            return;
        };
        let to = |at: V3, s: V3, w: f64| -> V3 { std::array::from_fn(|i| at[i] + s[i] * w) };
        let corners = [to(a, sa, -wa), to(b, sb, -wb), to(b, sb, wb), to(a, sa, wa)];
        let u = 2.0 * f32::from(kind);
        let uv = [[u, pa], [u, pb], [u + 1.0, pb], [u + 1.0, pa]];
        if self.glow.len() < MOST {
            self.glow.push(PipelineQuad::new(corners, uv, colour));
        }
    }

    /// A streak that is brightest at its head.
    pub fn streak(&mut self, tail: V3, head: V3, wide: f64, colour: [f64; 3], strength: f64) {
        let strength = strength * self.dimmed(self.far(head));
        // Never thinner than about a pixel and a half, however far off.
        let w = |at: V3| wide.max(self.far(at) * 0.0042);
        let wide = [w(tail) * 0.6, w(head)];
        self.band(1, [tail, head], wide, [0.0, 1.0], argb(colour, strength));
    }

    /// A widening beam, which its lamp's light fades along.
    pub fn beam(
        &mut self,
        lamp: &Lamp,
        wide: impl Fn(f64) -> f64,
        colour: [f64; 3],
        strength: f64,
    ) {
        // In pieces, or the picture would bend where its two triangles meet.
        const PIECES: usize = 14;
        let Lamp {
            at: from,
            dir,
            far,
            whole,
        } = *lamp;
        let at = |s: f64| -> V3 { std::array::from_fn(|i| from[i] + dir[i] * s) };
        for n in 0..PIECES {
            let part = |n: usize| (n as f64 / PIECES as f64).powf(1.6) * far;
            let (a, b) = (part(n), part(n + 1));
            let parts = [(a / whole) as f32, (b / whole) as f32];
            let colour = argb(colour, strength);
            self.band(2, [at(a), at(b)], [wide(a), wide(b)], parts, colour);
        }
    }

    /// A puff of burning fuel. `left`: how much of its fire is left.
    pub fn puff(&mut self, at: V3, r: f64, own: u32, colour: [f64; 3], left: f64) {
        if let Some(corners) = self.facing(at, r).filter(|_| left > 0.01)
            && self.fire.len() < MOST
        {
            let v = 2.0 * (own % 61) as f32;
            let uv = [[0.0, v], [0.0, v + 1.0], [1.0, v + 1.0], [1.0, v]];
            let quad = PipelineQuad::new(corners, uv, argb(colour, left));
            self.fire.push((self.far(at), quad));
        }
    }

    /// Draws it all. Where the shaders are missing nothing is.
    pub fn draw(mut self, host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
        if self.fire.is_empty() && self.glow.is_empty() {
            return;
        }
        // What is behind goes first.
        self.fire.sort_by(|a, b| b.0.total_cmp(&a.0));
        let fire: Vec<_> = self.fire.into_iter().map(|(_, q)| q).collect();
        let now = host.millis();
        let look = {
            let mut st = state();
            let look =
                st.pipelines.iter().any(Option::is_none) && now.saturating_sub(st.tried) > 500;
            if look {
                st.tried = now;
            }
            look
        };
        if look {
            let assets = host.render_assets();
            let found = NAMES.map(|(n, _)| assets.render_pipeline(&id(n)?).ok());
            state().pipelines = found;
        }
        let pipelines = state().pipelines;
        for (i, quads) in [fire, self.glow].iter().enumerate() {
            if let Some(line) = pipelines[i].filter(|_| !quads.is_empty())
                && event.draw.pipeline_quads(line, quads).is_err()
            {
                // The game's resources were loaded anew.
                state().pipelines[i] = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_round_light_faces_the_eye() {
        let mut l = Lights::new([0.0; 3], 0.0);
        l.round([0.0, 0.0, 10.0], 1.0, [1.0; 3], 1.0);
        assert!(l.glow[0].corners.iter().all(|c| (c[2] - 10.0).abs() < 1e-9));
    }

    #[test]
    fn a_far_streak_is_still_seen() {
        let mut l = Lights::new([0.0; 3], 0.0);
        l.streak([200.0, 0.0, 0.0], [200.0, 0.0, 9.0], 0.05, [1.0; 3], 1.0);
        let c = l.glow[0].corners;
        assert!((c[1][1] - c[2][1]).abs() > 1.5);
    }

    #[test]
    fn mist_dims_what_is_far() {
        let l = Lights::new([0.0; 3], 1.0);
        assert!(l.dimmed(10.0) > 0.85 && l.dimmed(200.0) < 0.15);
        assert_eq!(Lights::new([0.0; 3], 0.0).dimmed(200.0), 1.0);
    }

    #[test]
    fn colours_are_packed() {
        assert_eq!(argb([1.0, 0.0, 0.5], 1.0), 0xFFFF_007F);
    }
}
