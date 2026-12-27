//! With a launcher raised to the eye, the way its rocket will fly and where it will burst.

use mod_api::{ClientHost, LivingRef, RenderLevelStageEvent, WorldDepth, WorldLine};

use super::guns;
use crate::engine::{ballistics, rocket};
use crate::rockets;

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
        let near = level.ray_trace_entities(host, a, wall.unwrap_or(b), 0.25, Some(me));
        let body = near.unwrap_or_default().into_iter().find(|h| {
            let health = LivingRef::new(h.entity).health(host);
            health.is_some_and(|h| h > 0.0)
        });
        met.set(body.is_some());
        body.map(|h| h.location).or(wall)
    };
    let (points, ends) = rocket::way(&aimed, from, dir, hit);
    let mut lines = Vec::new();
    let clock = host.millis() as f64 / 1000.0;
    let colour = if met.get() { HITS } else { GLOWS };
    guns::trail(&mut lines, &points, colour, clock, 6.0);
    if let Some(at) = points.last().filter(|_| ends) {
        guns::ring(&mut lines, *at, aimed.radius, 0xD0 << 24 | colour, 3.0);
        // The ring lies flat and is hardly seen from afar: a mark that faces the eye, as large there
        // as it is near by.
        let far = (0..3).map(|i| (at[i] - eye[i]).powi(2)).sum::<f64>().sqrt();
        let big = (far * 0.035).max(0.3);
        let flat = dir[0].hypot(dir[2]).max(1e-6);
        let side = [-dir[2] / flat, 0.0, dir[0] / flat];
        let point = |x: f64, y: f64| -> [f64; 3] {
            [
                at[0] + side[0] * x * big,
                at[1] + y * big,
                at[2] + side[2] * x * big,
            ]
        };
        let ends = [[0.0, 1.0], [1.0, 0.0], [0.0, -1.0], [-1.0, 0.0]];
        for n in 0..4 {
            let ([x, y], [u, v]) = (ends[n], ends[(n + 1) % 4]);
            lines.push(WorldLine::new(
                point(x, y),
                point(u, v),
                0xF0 << 24 | colour,
                3.0,
                WorldDepth::ThroughWalls,
            ));
        }
    }
    let _ = event.draw.lines(&lines);
}
