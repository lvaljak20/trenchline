//! What an engineer's tool would do where one points, drawn before it is done.

use std::collections::HashSet;

use mod_api::{ClientHost, CrosshairTarget, RenderLevelStageEvent, WorldDepth, WorldLine};

use crate::engine::ruin;
use crate::sapper;

const PLAN: u32 = 0xD0F2_E6C0;

pub fn draw(host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    let Some(player) = host.local_player() else {
        return;
    };
    let Some(item) = sapper::held_plan(host, player) else {
        return;
    };
    let aimed = match host.crosshair_target() {
        Some(CrosshairTarget::Block { pos, hit, .. }) => Some(([pos.x, pos.y, pos.z], hit.face)),
        _ => None,
    };
    let Some(cells) = sapper::plan(host, player, item, aimed) else {
        return;
    };
    let cells: HashSet<_> = cells.into_iter().collect();
    let lines = ruin::outline(&cells).into_iter().map(|line| {
        let [from, to] = line.map(|c| c.map(f64::from));
        WorldLine::new(from, to, PLAN, 2.0, WorldDepth::Tested)
    });
    let _ = event.draw.lines(&lines.collect::<Vec<_>>());
}
