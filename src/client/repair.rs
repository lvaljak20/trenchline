//! What a Pioneer Hammer shows: the outline of what is broken, and the block one aims at.

use std::collections::HashSet;
use std::sync::{Mutex, MutexGuard};

use mod_api::{ClientHost, RenderLevelStageEvent, WorldDepth, WorldLine};

use crate::engine::crater::Cell;
use crate::engine::ruin;
use crate::net::Broken;
use crate::repair;

/// Lines that can be paid for, that cannot, and the block that comes next.
const PAID: u32 = 0xC0F2_E6C0;
const UNPAID: u32 = 0xA0E0_6A50;
const NEXT: u32 = 0xFFFF_FFFF;
const REACH: f64 = 5.5;

static KNOWN: Mutex<Broken> = Mutex::new(Broken { cells: Vec::new() });

fn known() -> MutexGuard<'static, Broken> {
    KNOWN.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn on_broken(m: Broken) {
    *known() = m;
}

pub fn draw(host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    let gaps = known().cells.clone();
    if gaps.is_empty() {
        return;
    }
    let Some(player) = host.local_player() else {
        return;
    };
    if !repair::holds(host, player) {
        // An old answer must not flash up when the hammer comes out again.
        known().cells.clear();
        return;
    }
    let me = player.entity();
    let (Some(eye), Some(look)) = (me.eye_position(host), me.view_vector(host)) else {
        return;
    };
    let set = |paid: bool| -> HashSet<Cell> {
        let of = gaps.iter().filter(|g| g.paid == paid);
        of.map(|g| [g.x, g.y, g.z]).collect()
    };
    let next = gaps
        .iter()
        .filter(|g| g.paid)
        .filter_map(|g| {
            let cell = [g.x, g.y, g.z];
            Some((ruin::aimed(eye, look, cell, REACH)?, cell))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0));
    let mut lines = Vec::new();
    let mut add = |cells: &HashSet<Cell>, colour, width| {
        for [from, to] in ruin::outline(cells) {
            let [from, to] = [from, to].map(|c| c.map(f64::from));
            let line = |colour, depth| WorldLine::new(from, to, colour, width, depth);
            lines.push(line(colour, WorldDepth::Tested));
        }
    };
    add(&set(true), PAID, 1.5);
    add(&set(false), UNPAID, 1.5);
    if let Some((_, cell)) = next {
        add(&HashSet::from([cell]), NEXT, 3.0);
    }
    let _ = event.draw.lines(&lines);
}
