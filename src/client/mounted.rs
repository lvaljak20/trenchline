//! At a gun that fires for as long as the trigger is held: the view over its sights, its trigger, and
//! its belt on the screen.

use std::sync::{LazyLock, Mutex, MutexGuard};

use mod_api::{CameraPoseEvent, CameraType, ClientHost, DrawContext};

use super::RELOAD_KEY;
use super::guns::{self, Manned};
use super::hud::{self, Belt};
use crate::engine::artillery as rules;
use crate::net::{self, WorkGun};
use crate::{ID, items, mounted};

/// How much closer things look with the use key held, and how fast that comes, in a second.
const CLOSER: f64 = 1.8;
const COMES: f64 = 7.0;
/// Degrees that a shot lifts the view.
const KICK: f64 = 0.35;

#[derive(Default)]
struct State {
    /// The round to load next, by its place in `mounted::kinds`, and how many are carried of each.
    kind: usize,
    carried: Vec<Option<u32>>,
    ticks: u32,
    held: bool,
    looks: bool,
    zoom: f64,
    /// The game's clock at the last look, in milliseconds.
    clock: u64,
    /// The whole time of the reload that is going on.
    whole: i64,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// The next kind that is carried, `by` steps on.
fn next(all: usize, now: usize, carried: &[Option<u32>], by: i32) -> usize {
    let has = |n: &usize| carried.get(*n).is_none_or(|c| *c != Some(0));
    let kinds: Vec<usize> = (0..all).filter(has).collect();
    let Some(first) = kinds.first() else {
        return now.min(all.saturating_sub(1));
    };
    match kinds.iter().position(|n| *n == now) {
        Some(at) => kinds[(at as i32 + by).rem_euclid(kinds.len() as i32) as usize],
        None => *first,
    }
}

/// Once a tick, at such a gun. `by`: steps of the wheel.
pub fn tick(host: &mut dyn ClientHost, by: i32, acts: &[u8]) {
    let (Some(gun), Some(player)) = (guns::rapid(), host.local_player()) else {
        return;
    };
    let kinds = mounted::kinds(gun.piece);
    let count = state().ticks % 8 == 0;
    let carried = count.then(|| {
        if player.is_creative(host) == Some(true) {
            return vec![None; kinds.len()];
        }
        let stacks = player.inventory(host).unwrap_or_default();
        let many = |id: &&'static str| {
            let item = items::path(id);
            let ours = stacks.iter().filter(|s| Some(s.item()) == item);
            Some(ours.map(|s| s.count()).sum())
        };
        kinds.iter().map(many).collect()
    });
    let free = host.current_screen().is_none();
    let down = |key: &str| free && matches!(host.mapping(key), Ok(Some(m)) if m.down);
    let (fire, looks) = (down("key.attack"), down("key.use"));
    let reload = super::clicked(host, RELOAD_KEY) || acts.contains(&net::GUN_LOAD);
    let time = gun.level.game_time(host).unwrap_or(0);
    let mut asks = Vec::new();
    let kind = {
        let mut st = state();
        st.ticks = st.ticks.wrapping_add(1);
        if let Some(carried) = carried {
            st.carried = carried;
        }
        st.kind = next(kinds.len(), st.kind, &st.carried, by);
        st.looks = looks;
        let wait = (gun.saved.ready - time).max(0);
        st.whole = if wait == 0 { 0 } else { st.whole.max(wait) };
        if fire != st.held {
            st.held = fire;
            asks.push(if fire { net::GUN_HOLD } else { net::GUN_REST });
        }
        st.kind as u8
    };
    if reload || by != 0 {
        asks.push(net::GUN_LOAD);
    }
    let Some(ch) = net::channels() else { return };
    for what in asks {
        let _ = ch.work_gun.send(host, &WorkGun { what, kind });
    }
}

/// The gun was taken hold of, or let go.
pub fn begin() {
    *state() = State::default();
}

pub fn zoom() -> f64 {
    1.0 + (CLOSER - 1.0) * super::ease(state().zoom)
}

/// The gunner looks over the barrel. Whether there is a gunner.
pub fn look(host: &dyn ClientHost, event: &mut CameraPoseEvent<'_>) -> bool {
    let Some(gun) = guns::rapid() else {
        state().zoom = 0.0;
        return false;
    };
    let clock = host.millis();
    {
        let mut st = state();
        let step = clock.saturating_sub(st.clock).min(100) as f64 / 1000.0 * COMES;
        st.clock = clock;
        let on = if st.looks { step } else { -step };
        st.zoom = (st.zoom + on).clamp(0.0, 1.0);
    }
    let Some(rapid) = gun
        .piece
        .rapid
        .filter(|_| host.camera_type() == CameraType::FirstPerson)
    else {
        return true;
    };
    let way = rules::way([f64::from(event.yaw), -f64::from(event.pitch)]);
    *event.position = mounted::eye(gun.pos, gun.piece, &rapid, way);
    let time = gun.level.game_time(host).unwrap_or(0);
    let age = (time - gun.saved.fired) as f64 + f64::from(event.partial);
    if gun.saved.fired != 0 && age >= 0.0 {
        event.pitch -= (KICK * (-age / 1.2).exp()) as f32;
    }
    true
}

pub fn hud(host: &dyn ClientHost, draw: &mut dyn DrawContext, gun: &Manned) {
    let Some(rapid) = gun.piece.rapid else { return };
    let time = gun.level.game_time(host).unwrap_or(0);
    let wait = (gun.saved.ready - time).max(0);
    let (kind, reserve, whole) = {
        let st = state();
        let n = st.carried.get(st.kind).copied().flatten();
        (st.kind, n, st.whole.max(wait))
    };
    let kinds = mounted::kinds(gun.piece);
    // Plain rounds go without saying.
    let named = kinds.get(kind).filter(|_| kind > 0);
    let name = match named {
        Some(id) => host.translate(&format!("item.{ID}.{id}")),
        None => host.translate(&format!("block.{ID}.{}", gun.piece.id)),
    };
    let (heat, stopped) = mounted::heat(&gun.saved, time);
    let [right, y] = hud::belt(
        host,
        draw,
        Belt {
            rounds: gun.saved.rounds,
            full: rapid.belt,
            reserve,
            reload: (wait > 0).then(|| 1.0 - wait as f64 / whole.max(1) as f64),
            heat,
            stopped,
            name: name.unwrap_or_default(),
            reload_key: hud::own_key(host, RELOAD_KEY, "R"),
        },
    );
    let key = |name: &str, usual: &str| hud::key_label(host, name, usual);
    let mut all = vec![
        (key("key.attack", "LMB"), "gun_fire"),
        (key("key.use", "RMB"), "gun_zoom"),
        (hud::own_key(host, RELOAD_KEY, "R"), "gun_reload"),
        (key("key.sneak", "Shift"), "gun_leave"),
    ];
    if kinds.len() > 1 {
        let wheel = format!("hud.{ID}.wheel");
        all.insert(3, (host.translate(&wheel).unwrap_or(wheel), "gun_rounds"));
    }
    guns::hints(host, draw, [right, y - 5.0], all);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wheel_skips_rounds_that_are_not_carried() {
        let carried = [Some(5), Some(0), Some(7), Some(0)];
        assert_eq!(next(4, 0, &carried, 1), 2);
        assert_eq!(next(4, 2, &carried, 1), 0);
        assert_eq!(next(4, 1, &carried, 0), 0);
        assert_eq!(next(4, 1, &[Some(0); 4], 1), 1);
        assert_eq!(next(4, 3, &[None; 4], 1), 0);
        assert_eq!(next(1, 3, &[Some(0)], 0), 0);
    }
}
