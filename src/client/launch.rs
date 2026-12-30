//! With a launcher raised to the eye, the way its rocket will fly and where it will burst.

use mod_api::{ClientHost, RenderLevelStageEvent, WorldDepth, WorldLine};

use super::guns;
use crate::engine::ballistics::{self, V3};
use crate::engine::rocket;
use crate::{rockets, spotting};

const GLOWS: u32 = 0xFF_B347;
/// Something alive is in its way.
const HITS: u32 = 0x8C_E86A;

pub fn draw(host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    let Some(aimed) = super::rocket_aimed() else {
        return;
    };
    let Some(me) = host.local_player().map(|p| p.entity()) else {
        return;
    };
    let (Some(level), Some(eye), Some([yaw, pitch])) =
        (me.level(host), me.eye_position(host), me.rotation(host))
    else {
        return;
    };
    let dir = ballistics::look(yaw.into(), pitch.into());
    let from = ballistics::along(eye, dir, rocket::STARTS);
    let met = std::cell::Cell::new(false);
    let hit = |a, b| {
        let wall = rockets::wall(host, level, a, b);
        let end = wall.unwrap_or(b);
        let body = spotting::crossed(host, level, [a, end], 0.25, me).next();
        met.set(body.is_some());
        let on = |t: f64| std::array::from_fn(|i| a[i] + (end[i] - a[i]) * t);
        body.map(|(t, _)| on(t)).or(wall)
    };
    let (points, ends) = rocket::way(&aimed, from, dir, hit);
    let mut lines = Vec::new();
    let clock = host.millis() as f64 / 1000.0;
    let colour = if met.get() { HITS } else { GLOWS };
    guns::trail(&mut lines, &points, colour, clock, 6.0);
    if let Some(at) = points.last().filter(|_| ends) {
        guns::ring(&mut lines, *at, aimed.radius, 0xD0 << 24 | colour, 3.0);
        diamond(&mut lines, *at, eye, colour);
    }
    let _ = event.draw.lines(&lines);
}

/// A ring lies flat and is hardly seen from afar or from below: a mark that faces the eye, as large
/// there as it is near by.
pub fn diamond(lines: &mut Vec<WorldLine>, at: V3, eye: V3, colour: u32) {
    let to: V3 = std::array::from_fn(|i| at[i] - eye[i]);
    let far = to.iter().map(|v| v * v).sum::<f64>().sqrt();
    let big = (far * 0.035).max(0.3);
    let flat = to[0].hypot(to[2]).max(1e-6);
    let side = [-to[2] / flat, 0.0, to[0] / flat];
    let point = |[x, y]: [f64; 2]| -> V3 {
        [
            at[0] + side[0] * x * big,
            at[1] + y * big,
            at[2] + side[2] * x * big,
        ]
    };
    let ends = [[0.0, 1.0], [1.0, 0.0], [0.0, -1.0], [-1.0, 0.0]];
    for n in 0..4 {
        lines.push(WorldLine::new(
            point(ends[n]),
            point(ends[(n + 1) % 4]),
            0xF0 << 24 | colour,
            3.0,
            WorldDepth::ThroughWalls,
        ));
    }
}
