//! The grappling hook on the player's own screen: where a throw would hold, the ropes, and the climb.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard};

use mod_api::{
    CameraType, ClientHost, Hand, Holder, LevelRef, LightLayer, LivingRef, PlayerRef,
    RenderLevelStageEvent, WorldDepth, WorldLine,
};

use super::{guns, launch};
use crate::engine::ballistics::V3;
use crate::engine::grapple::{self as rules, Keys};
use crate::grapple::{self, HOLDS, Rope, Step};

/// It would hold there, or only lie there.
const HOLDS_THERE: u32 = 0x8C_E86A;
const LIES_THERE: u32 = 0xFF_B347;
const HEMP: [f64; 3] = [150.0, 122.0, 78.0];
const DARK: [f64; 3] = [108.0, 85.0, 52.0];
/// How wide the rope is, in pixels at a distance of one block.
const WIDE: f64 = 26.0;
/// The pieces of a rope that hangs.
const PARTS: u32 = 16;

/// Ticks between two looks for other players, and how far their ropes are seen.
const LOOKS: u32 = 5;
const SEEN: f64 = 64.0;

#[derive(Default)]
struct State {
    ticks: u32,
    /// The other players near by.
    others: Vec<PlayerRef>,
    /// A tick ago and now, of every player with a hook out.
    ropes: HashMap<u128, [Rope; 2]>,
    since: u64,
    /// The hand whose hook is out.
    empty: Option<Hand>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Before the player's own tick: the rope moves them.
pub fn tick(host: &mut dyn ClientHost, player: PlayerRef) {
    if host.local_player() != Some(player) {
        return;
    }
    let rope = grapple::rope(host, Holder::Player(player.uuid()));
    let Some(rope) = rope.filter(|r| r.phase == HOLDS) else {
        return;
    };
    let Some(feet) = player.entity().position(host) else {
        return;
    };
    if player.abilities(host).is_some_and(|a| a.flying) {
        return;
    }
    let down = |key: &str| matches!(host.mapping(key), Ok(Some(m)) if m.down);
    let keys = Keys {
        climb: down("key.jump"),
        slide: down("key.sneak"),
        stands: host.local_is_on_ground(),
    };
    if let Some(v) = rules::climb(feet, rope.at, rope.out, keys) {
        host.set_local_player_velocity(v);
    }
}

/// Once a tick: where the ropes are.
pub fn look(host: &mut dyn ClientHost) {
    let Some(me) = host.local_player() else {
        *state() = State::default();
        return;
    };
    let (ticks, mut others) = {
        let mut st = state();
        st.ticks = st.ticks.wrapping_add(1);
        (st.ticks, st.others.clone())
    };
    if ticks % LOOKS == 0
        && let (Some(level), Some(at)) = (me.level(host), me.entity().position(host))
    {
        let near = level.entities_in(host, at.map(|v| v - SEEN), at.map(|v| v + SEEN));
        let near = near.unwrap_or_default().into_iter();
        others = near
            .filter_map(|e| LivingRef::new(e).player(host))
            .filter(|p| *p != me)
            .collect();
    }
    let mut now = HashMap::new();
    for p in others.iter().chain([&me]) {
        let id = p.uuid();
        if let Some(r) = grapple::rope(host, Holder::Player(id)) {
            now.insert(id, r);
        }
    }
    let empty = now
        .contains_key(&me.uuid())
        .then(|| grapple::held(host, me))
        .flatten();
    let clock = host.millis();
    let mut st = state();
    let old = std::mem::take(&mut st.ropes);
    st.ropes = now
        .into_iter()
        .map(|(id, r)| (id, [old.get(&id).map_or(r, |o| o[1]), r]))
        .collect();
    (st.since, st.empty, st.others) = (clock, empty, others);
}

/// Whether the hook of this hand is out, so that the hand is empty.
pub fn is_out(hand: Hand) -> bool {
    state().empty == Some(hand)
}

pub fn draw(host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    let Some(me) = host.local_player() else {
        return;
    };
    let Some(level) = me.level(host) else { return };
    let (ropes, since, others) = {
        let st = state();
        (st.ropes.clone(), st.since, st.others.clone())
    };
    let mut lines = Vec::new();
    let t = (host.millis().saturating_sub(since) as f64 / 50.0).min(1.0);
    let camera = event.view.camera;
    for (id, [was, now]) in &ropes {
        let mine = *id == me.uuid();
        let from = if mine && host.camera_type() == CameraType::FirstPerson {
            own_hand(host, me, camera)
        } else {
            others
                .iter()
                .find(|p| p.uuid() == *id)
                .and_then(|p| p.entity().position(host))
                .map(|p| [p[0], p[1] + 1.1, p[2]])
        };
        let Some(from) = from else { continue };
        let at: V3 = std::array::from_fn(|i| was.at[i] + (now.at[i] - was.at[i]) * t);
        // The ring is at the lower end of the shaft.
        let low = if now.phase == HOLDS { 0.42 } else { -0.1 };
        let at = [
            at[0] + now.out[0] * 0.1,
            at[1] - low,
            at[2] + now.out[1] * 0.1,
        ];
        strand(host, level, &mut lines, from, at, camera);
    }
    if !ropes.contains_key(&me.uuid()) && grapple::held(host, me).is_some() {
        aim(host, me, level, &mut lines);
    }
    if !lines.is_empty() {
        let _ = event.draw.lines(&lines);
    }
}

/// Below and beside the eye, where the hand is.
fn own_hand(host: &dyn ClientHost, me: PlayerRef, eye: V3) -> Option<V3> {
    let [yaw, _] = me.entity().rotation(host)?;
    let (sin, cos) = f64::from(yaw).to_radians().sin_cos();
    let side = if state().empty == Some(Hand::Off) {
        -0.3
    } else {
        0.3
    };
    Some([
        eye[0] - sin * 0.35 - cos * side,
        eye[1] - 0.45,
        eye[2] + cos * 0.35 - sin * side,
    ])
}

/// How bright the rope is there, 0 to 1.
fn light(host: &dyn ClientHost, level: LevelRef, at: V3) -> f64 {
    let pos = at.map(|v| v.floor() as i32);
    let of = |layer| level.brightness(host, layer, pos).unwrap_or(0);
    let time = level.day_time(host).unwrap_or(6000).rem_euclid(24000);
    let dark = if (13_000..23_000).contains(&time) {
        11
    } else {
        0
    };
    let light = of(LightLayer::Block).max(of(LightLayer::Sky) - dark);
    (f64::from(light) / 15.0).clamp(0.12, 1.0)
}

/// A rope between two places, twisted from a light and a dark strand.
fn strand(
    host: &dyn ClientHost,
    level: LevelRef,
    lines: &mut Vec<WorldLine>,
    from: V3,
    to: V3,
    eye: V3,
) {
    let sag = 0.03 * rules::far(from, to).min(12.0);
    let point = |n: u32| -> V3 {
        let k = f64::from(n) / f64::from(PARTS);
        let mut p: V3 = std::array::from_fn(|i| from[i] + (to[i] - from[i]) * k);
        p[1] -= sag * 4.0 * k * (1.0 - k);
        p
    };
    let ends = [light(host, level, from), light(host, level, to)];
    for n in 0..PARTS {
        let (a, b) = (point(n), point(n + 1));
        let k = f64::from(n) / f64::from(PARTS);
        let bright = ends[0] + (ends[1] - ends[0]) * k;
        let hemp = if n % 2 == 0 { HEMP } else { DARK };
        let [r, g, b_] = hemp.map(|v| (v * bright) as u32);
        let colour = 0xFF << 24 | r << 16 | g << 8 | b_;
        let near = rules::far(a, eye).min(rules::far(b, eye)).max(0.4);
        let width = (WIDE / near).clamp(1.5, 14.0) as f32;
        lines.push(WorldLine::new(a, b, colour, width, WorldDepth::Tested));
    }
}

/// Marks where a throw would hold.
fn aim(host: &dyn ClientHost, me: PlayerRef, level: LevelRef, lines: &mut Vec<WorldLine>) {
    let body = me.entity();
    let (Some(feet), Some(eye), Some(look)) = (
        body.position(host),
        body.eye_position(host),
        body.rotation(host),
    ) else {
        return;
    };
    let mark = |lines: &mut Vec<WorldLine>, at: V3, colour: u32| {
        guns::ring(lines, at, 0.35, 0xE0 << 24 | colour, 3.0);
        launch::diamond(lines, at, eye, colour);
    };
    if body.is_shift_key_down(host) == Some(true) {
        if let Some((at, _)) = grapple::before(host, level, feet, look[0]) {
            mark(lines, at, HOLDS_THERE);
        }
        return;
    }
    let hand = [feet[0], feet[1] + 1.2, feet[2]];
    let (mut at, mut motion) = grapple::begins(eye, look);
    for _ in 0..80 {
        match grapple::step(host, level, hand, at, motion) {
            Step::Flies(to, next) => (at, motion) = (to, next),
            Step::Holds(at, _) => return mark(lines, at, HOLDS_THERE),
            Step::Lies(at) => return mark(lines, at, LIES_THERE),
        }
    }
}
