//! Guns that nobody stands at and that fire by radio. Every gun that a player placed or worked is
//! remembered, and answers whoever is on that player's side: it turns by itself, loads from the
//! shell crates beside it, and fires. A gun with a gunner is laid on the target for them instead.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard};

use mod_api::{
    AttachmentCodec, AttachmentError, AttachmentType, ChunkRequestTicket, ClipBlock, ClipFluid,
    Compound, Holder, LevelRef, PlayerRef, ServerHost, Tag, Text,
};

use crate::engine::artillery::{self as rules, Reach};
use crate::engine::ballistics::{Rng, V3};
use crate::engine::battery::{self, Aimed, CREEPS, SPREAD};
use crate::net::{self, Battery, Correct};
use crate::{ID, artillery, radio, spotting};

type Pos = [i32; 3];

/// What can be ordered, after `radio::MISSIONS`.
pub const ORDERS: [&str; 4] = ["guns_one", "guns_all", "guns_creep", "guns_stop"];
const ONE: usize = 0;
const CREEP: usize = 2;
const STOP: usize = 3;
/// The rounds that each gun fires for each order.
const ROUNDS: [u32; 4] = [1, 3, 4, 0];
/// The most guns that answer one call.
const GUNS: usize = 12;
/// Ticks that a gun waits for its land to load, and all wait for the slowest to be laid.
const LOADS: i64 = 200;
const TOGETHER: i64 = 160;
/// Ticks after which guns forget what they were laid on.
const FORGETS: i64 = 20 * 300;
/// How near a gun must point to where it should, in degrees.
const LAID: f64 = 0.05;
const FAR: f64 = 2000.0;
/// A shell that ends further than this from its target met something on its way.
const NEAR: f64 = 6.0;
/// Nearer than this to the gun itself nothing may be hit.
const SAFE: f64 = 24.0;
/// How much higher or lower than the target the first round may fall, and how often that is tried.
const LEVEL: f64 = 4.0;
const TRIES: usize = 24;
/// Ticks between two words to who has a radio.
const TELLS: i64 = 40;
/// How many guns have their shells counted in a tick, and how many have their aim worked out. Both
/// take long, there may be any number of guns, and the game stops a mod that takes too long.
const COUNTED: usize = 2;
const LAYS: usize = 2;
/// How many fire in a tick, so that their shells do not all come down in the same one.
const SHOTS: usize = 2;
/// How many guns are tried for an order right when it is given.
const TRIED: usize = 4;
/// How far around the target rounds are felt.
const WIDE: f64 = 12.0;

#[derive(Debug, Clone, PartialEq)]
struct Known {
    pos: Pos,
    owner: u128,
    /// The shells it had when it was last looked at.
    shells: u32,
}

struct Task {
    pos: Pos,
    left: u32,
    land: Option<ChunkRequestTicket>,
    waited: i64,
    /// Where this round is to fall, and how the gun must point for it.
    aim: Option<[f64; 2]>,
    laid: bool,
}

struct Order {
    caller: u128,
    level: LevelRef,
    what: usize,
    /// The way that a barrage creeps.
    on: [f64; 2],
    tasks: Vec<Task>,
    began: i64,
    /// All are laid, and fire.
    open: bool,
    /// The caller has heard of the first round.
    shot: bool,
}

#[derive(Default)]
struct Guns {
    all: Vec<Known>,
    /// Which of them is looked at next.
    next: usize,
    dirty: bool,
}

struct State {
    now: i64,
    guns: HashMap<String, Guns>,
    asks: Vec<(PlayerRef, Correct)>,
    orders: Vec<Order>,
    aimed: HashMap<u128, (LevelRef, Aimed, i64)>,
    told: HashMap<u128, Battery>,
    /// The dimensions where someone has a radio.
    heard: Vec<LevelRef>,
    rng: Rng,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(|| {
    Mutex::new(State {
        now: 0,
        guns: HashMap::new(),
        asks: Vec::new(),
        orders: Vec::new(),
        aimed: HashMap::new(),
        told: HashMap::new(),
        heard: Vec::new(),
        rng: Rng::new(0xBA77),
    })
});

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

fn chance() -> f64 {
    state().rng.unit()
}

static GUNS_KNOWN: AttachmentType<Vec<Known>> = AttachmentType {
    namespace: ID,
    name: "guns",
    default: Vec::new,
    codec: Some(AttachmentCodec { encode, decode }),
    copy_on_death: false,
    sync: false,
};

#[allow(clippy::ptr_arg, clippy::unnecessary_wraps)]
fn encode(all: &Vec<Known>) -> Result<Compound, AttachmentError> {
    let one = |k: &Known| {
        let who = |n: u32| (k.owner >> (96 - 32 * n)) as u32 as i32;
        let [x, y, z] = k.pos;
        [x, y, z, k.shells as i32, who(0), who(1), who(2), who(3)]
    };
    let flat = all.iter().flat_map(one).collect();
    Ok(Compound::from([("guns".into(), Tag::IntArray(flat))]))
}

#[allow(clippy::unnecessary_wraps)]
fn decode(data: &Compound) -> Result<Vec<Known>, AttachmentError> {
    let Some(Tag::IntArray(flat)) = data.get(&"guns".into()) else {
        return Ok(Vec::new());
    };
    let one = |[x, y, z, shells, who @ ..]: &[i32; 8]| Known {
        pos: [*x, *y, *z],
        shells: (*shells).max(0) as u32,
        owner: who
            .iter()
            .fold(0, |all, v| all << 32 | u128::from(*v as u32)),
    };
    Ok(flat.as_chunks().0.iter().map(one).collect())
}

/// A player placed or took hold of the gun there: from now on it answers their side.
pub fn joined(level: LevelRef, pos: Pos, owner: u128) {
    let mut st = state();
    // Before the level's guns were read there is nothing to add to: a moment later there is.
    let guns = st.guns.entry(level.dimension_id().to_owned()).or_default();
    match guns.all.iter_mut().find(|k| k.pos == pos) {
        Some(k) if k.owner == owner => return,
        Some(k) => k.owner = owner,
        None => guns.all.push(Known {
            pos,
            owner,
            shells: 0,
        }),
    }
    guns.dirty = true;
}

fn left(level: LevelRef, pos: Pos) {
    if let Some(guns) = state().guns.get_mut(level.dimension_id()) {
        guns.all.retain(|k| k.pos != pos);
        guns.dirty = true;
    }
}

/// The guns that answer this player.
fn answer(host: &dyn ServerHost, player: PlayerRef, level: LevelRef) -> Vec<Known> {
    let all: Vec<Known> = {
        let st = state();
        let guns = st.guns.get(level.dimension_id());
        guns.map(|g| g.all.clone()).unwrap_or_default()
    };
    let ours = |k: &Known| {
        let same = |o| spotting::same_side(host, player, o);
        k.owner == player.uuid() || host.player(k.owner).is_some_and(same)
    };
    all.into_iter().filter(ours).collect()
}

fn say(host: &mut dyn ServerHost, player: PlayerRef, key: &str, with: Vec<Text>) {
    let _ = player.action_bar(host, artillery::message(key, with));
}

fn number(n: impl std::fmt::Display) -> Text {
    Text::literal(n.to_string())
}

fn flat(a: V3, b: V3) -> f64 {
    (a[0] - b[0]).hypot(a[2] - b[2])
}

/// A player with a radio gives an order.
pub fn order(host: &mut dyn ServerHost, player: PlayerRef, what: usize, target: Option<V3>) {
    if what >= ORDERS.len() {
        return;
    }
    let id = player.uuid();
    if what == STOP {
        let stopped = stand_down(host, id);
        let key = if stopped { "guns_stopped" } else { "guns_idle" };
        return say(host, player, key, Vec::new());
    }
    let Some((level, target)) = player.level(host).zip(target) else {
        return say(host, player, "radio_no_target", Vec::new());
    };
    let now = state().now;
    let last = state().aimed.get(&id).copied();
    let last = last.filter(|(l, a, at)| *l == level && now - at < FORGETS && a.same(target));
    let aimed = match last {
        Some((_, old, _)) => Aimed { at: target, ..old },
        None => {
            let guns = answer(host, player, level);
            let far = guns
                .iter()
                .map(|k| flat(k.pos.map(f64::from), target))
                .fold(FAR, f64::min);
            miss(host, player, level, target, far)
        }
    };
    state().aimed.insert(id, (level, aimed, now));
    begin(host, player, level, what, aimed);
}

/// Where the first round goes: beside the target, and where the observer sees it fall if there is
/// such a place.
fn miss(host: &dyn ServerHost, player: PlayerRef, level: LevelRef, target: V3, far: f64) -> Aimed {
    let eye = player.entity().eye_position(host);
    let seen = |at: V3| {
        let clip = eye.and_then(|e| level.clip(host, e, at, ClipBlock::Visual, ClipFluid::None));
        clip.is_none_or(|c| c.miss)
    };
    let mut aimed = Aimed::new(target, battery::off(far, chance(), chance()));
    for _ in 0..TRIES {
        let at = aimed.falls();
        let y = artillery::ground(host, level, at[0], at[2], at[1]);
        if y.is_none_or(|y| (y - target[1]).abs() <= LEVEL && seen([at[0], y + 1.0, at[2]])) {
            break;
        }
        aimed = Aimed::new(target, battery::off(far, chance(), chance()));
    }
    aimed
}

fn begin(host: &mut dyn ServerHost, player: PlayerRef, level: LevelRef, what: usize, aimed: Aimed) {
    let id = player.uuid();
    stand_down(host, id);
    let mut guns = answer(host, player, level);
    if guns.is_empty() {
        return say(host, player, "guns_none", Vec::new());
    }
    let at = aimed.falls();
    guns.retain(|k| flat(k.pos.map(f64::from), at) <= FAR);
    // Those that surely have shells first, then the nearest.
    let far = |k: &Known| flat(k.pos.map(f64::from), at) as i64;
    guns.sort_by_key(|k| (k.shells == 0, far(k)));
    let mut tasks: Vec<Task> = Vec::new();
    let mut busy = false;
    let mut tried = 0;
    for k in guns {
        let most = if what == ONE { 1 } else { GUNS };
        if tasks.len() >= most {
            break;
        }
        // Another observer's guns are not taken away.
        let taken = state()
            .orders
            .iter()
            .any(|o| o.level == level && o.tasks.iter().any(|t| t.pos == k.pos));
        if taken {
            busy = true;
            continue;
        }
        // What is loaded is asked now, so that a gun out of range is not counted.
        if level.is_loaded(host, k.pos) {
            let Some((piece, _)) = artillery::standing(host, level, k.pos) else {
                left(level, k.pos);
                continue;
            };
            if piece.rapid.is_some() || !reaches(k.pos, piece, at) {
                continue;
            }
            // Whether something is in its way is seen for the first ones. The others find out when
            // it is their turn.
            tried += 1;
            if tried <= TRIED && lay(host, level, k.pos, piece, at).is_none() {
                continue;
            }
        }
        tasks.push(Task {
            pos: k.pos,
            left: ROUNDS[what],
            land: None,
            waited: 0,
            aim: None,
            laid: false,
        });
    }
    if tasks.is_empty() {
        let key = if busy { "guns_busy" } else { "guns_far" };
        return say(host, player, key, Vec::new());
    }
    let key = if tasks.len() == 1 {
        "guns_answer_one"
    } else {
        "guns_answer"
    };
    say(host, player, key, vec![number(tasks.len())]);
    radio::warn_near(host, player, level, aimed.at, WIDE);
    let from = player.entity().position(host).unwrap_or(at);
    let [on, _] = battery::ways(from, aimed.at);
    let mut st = state();
    let began = st.now;
    st.orders.push(Order {
        caller: id,
        level,
        what,
        on,
        tasks,
        began,
        open: false,
        shot: false,
    });
}

/// How a gun must point so that its shell comes down there: flat if nothing is in the way, or else
/// high over it. If something is in every way, the one that ends nearest. None if it cannot reach
/// that far, or would hit what is close to the gun.
fn lay(
    host: &dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    piece: &'static rules::Piece,
    at: V3,
) -> Option<[f64; 2]> {
    let from = artillery::pivot(pos, piece);
    let y = artillery::ground(host, level, at[0], at[2], at[1]);
    let at = [at[0], y.unwrap_or(at[1]), at[2]];
    let mut best: Option<(f64, [f64; 2])> = None;
    for steep in [false, true] {
        let Some((aim, Reach::Good)) = artillery::aim_at(piece, from, at, steep) else {
            continue;
        };
        let end = artillery::comes_down(host, level, piece, from, aim).map(|(end, _)| end);
        let far = end.map_or(0.0, |end| flat(end, at));
        if far <= NEAR {
            return Some(aim);
        }
        let safe = end.is_some_and(|end| flat(end, from) >= SAFE);
        if safe && best.is_none_or(|(b, _)| far < b) {
            best = Some((far, aim));
        }
    }
    best.map(|(_, aim)| aim)
}

/// Whether a gun can throw a shell that far at all.
fn reaches(pos: Pos, piece: &'static rules::Piece, at: V3) -> bool {
    let from = artillery::pivot(pos, piece);
    let good = |steep| {
        matches!(
            artillery::aim_at(piece, from, at, steep),
            Some((_, Reach::Good))
        )
    };
    good(false) || good(true)
}

/// The observer wants the next round elsewhere. It is fired at once.
fn correct(host: &mut dyn ServerHost, player: PlayerRef, m: &Correct) {
    let id = player.uuid();
    if !radio::has_radio(host, player) {
        return say(host, player, "radio_needed", Vec::new());
    }
    let from = player.entity().position(host);
    let (Some(from), Some(level)) = (from, player.level(host)) else {
        return;
    };
    let aimed = {
        let mut st = state();
        let now = st.now;
        let last = st.aimed.get_mut(&id);
        last.filter(|(l, _, at)| *l == level && now - *at < FORGETS)
            .map(|(_, aimed, at)| {
                let much = |v: i16| f64::from(v.clamp(-200, 200));
                aimed.correct(from, much(m.right), much(m.add));
                *at = now;
                *aimed
            })
    };
    let Some(aimed) = aimed else {
        return say(host, player, "guns_no_target", Vec::new());
    };
    begin(host, player, level, ONE, aimed);
}

pub fn asked(player: PlayerRef, m: Correct) {
    state().asks.push((player, m));
}

/// The guns of this caller fire no more. False if none did.
fn stand_down(host: &mut dyn ServerHost, caller: u128) -> bool {
    let ended: Vec<Order> = {
        let mut st = state();
        let all = std::mem::take(&mut st.orders);
        let (ended, rest) = all.into_iter().partition(|o| o.caller == caller);
        st.orders = rest;
        ended
    };
    for t in ended.iter().flat_map(|o| &o.tasks) {
        if let Some(land) = &t.land {
            land.release(host);
        }
    }
    !ended.is_empty()
}

enum Step {
    Goes,
    /// It is laid and loaded, and waits for the others.
    Ready,
    Done,
    Empty,
    /// It cannot hit there.
    Far,
}

/// How many more guns may have their aim worked out, and may fire, in this tick.
struct Can {
    lay: usize,
    fire: usize,
}

/// One gun does its part of an order.
fn work(
    host: &mut dyn ServerHost,
    o: &Order,
    t: &mut Task,
    aimed: Aimed,
    can: &mut Can,
) -> (Step, Option<f64>) {
    let level = o.level;
    if !level.is_loaded(host, t.pos) {
        t.waited += 1;
        if t.land.is_none() {
            t.land = artillery::ask_land(host, level, t.pos.map(f64::from));
        }
        let step = if t.waited > LOADS {
            Step::Done
        } else {
            Step::Goes
        };
        return (step, None);
    }
    let Some((piece, mut saved)) = artillery::standing(host, level, t.pos) else {
        left(level, t.pos);
        return (Step::Done, None);
    };
    if let Some(gunner) = artillery::gunner_of(host, level, t.pos) {
        saved.laid = Some(aimed.falls());
        artillery::save(host, level, t.pos, &saved);
        say(host, gunner, "guns_yours", vec![number(t.left)]);
        return (Step::Done, None);
    }
    if t.aim.is_none() {
        if can.lay == 0 {
            return (Step::Goes, None);
        }
        can.lay -= 1;
        let n = f64::from(ROUNDS[o.what].saturating_sub(t.left));
        let mut at = aimed.falls();
        if o.what == CREEP {
            at[0] += o.on[0] * CREEPS * n;
            at[2] += o.on[1] * CREEPS * n;
        }
        if o.what != ONE {
            at[0] += (chance() * 2.0 - 1.0) * SPREAD;
            at[2] += (chance() * 2.0 - 1.0) * SPREAD;
        }
        t.aim = lay(host, level, t.pos, piece, at);
        t.laid = false;
    }
    let Some(aim) = t.aim else {
        return (Step::Far, None);
    };
    let old = saved.clone();
    if !t.laid {
        saved.aim = rules::follow(piece, saved.aim, aim);
        saved.laid = None;
        t.laid = (0..2).all(|i| rules::wrap(saved.aim[i] - aim[i]).abs() <= LAID);
    }
    if saved != old {
        artillery::save(host, level, t.pos, &saved);
    }
    if saved.load().is_none() {
        let free = host
            .player(o.caller)
            .is_some_and(|p| p.is_creative(host) == Some(true));
        if !artillery::load_alone(host, level, t.pos, free) {
            return (Step::Empty, None);
        }
        return (Step::Goes, None);
    }
    let ready = level.game_time(host).unwrap_or(0) >= saved.ready;
    if !t.laid || !ready || artillery::flies(level, t.pos) {
        return (Step::Goes, None);
    }
    if !o.open {
        return (Step::Ready, None);
    }
    let from = artillery::pivot(t.pos, piece);
    if can.fire == 0 {
        return (Step::Goes, None);
    }
    can.fire -= 1;
    // Only the first round is announced.
    let falls = (!o.shot)
        .then(|| artillery::comes_down(host, level, piece, from, saved.aim))
        .flatten();
    if artillery::shoot(host, level, t.pos, o.caller) {
        t.left = t.left.saturating_sub(1);
        t.aim = None;
        let step = if t.left == 0 { Step::Done } else { Step::Goes };
        return (step, Some(falls.map_or(0.0, |(_, ticks)| f64::from(ticks))));
    }
    (Step::Goes, None)
}

fn tick_orders(host: &mut dyn ServerHost, now: i64) {
    let orders = std::mem::take(&mut state().orders);
    let mut still = Vec::new();
    let mut can = Can {
        lay: LAYS,
        fire: SHOTS,
    };
    for mut o in orders {
        let aimed = state().aimed.get(&o.caller).map(|(_, a, _)| *a);
        let mut tasks = std::mem::take(&mut o.tasks);
        let (mut ready, mut empty, mut far, mut keeps) = (0, 0, 0, Vec::new());
        let total = tasks.len();
        for mut t in tasks.drain(..) {
            let (step, flies) = match aimed {
                Some(aimed) => work(host, &o, &mut t, aimed, &mut can),
                None => (Step::Done, None),
            };
            if let (Some(ticks), false) = (flies, o.shot)
                && let Some(caller) = host.player(o.caller)
            {
                o.shot = true;
                say(
                    host,
                    caller,
                    "guns_shot",
                    vec![number((ticks / 20.0).ceil())],
                );
            }
            match step {
                Step::Goes => keeps.push(t),
                Step::Ready => {
                    ready += 1;
                    keeps.push(t);
                }
                Step::Done | Step::Empty | Step::Far => {
                    empty += usize::from(matches!(step, Step::Empty));
                    far += usize::from(matches!(step, Step::Far));
                    if let Some(land) = &t.land {
                        land.release(host);
                    }
                }
            }
        }
        let why = match total {
            n if n == empty => Some("guns_empty"),
            n if n == far => Some("guns_far"),
            _ => None,
        };
        if let Some(why) = why.filter(|_| !o.shot)
            && let Some(caller) = host.player(o.caller)
        {
            say(host, caller, why, Vec::new());
        }
        // A barrage begins with all at once.
        o.open |= ready == keeps.len() || now - o.began > TOGETHER;
        o.tasks = keeps;
        if !o.tasks.is_empty() {
            still.push(o);
        }
    }
    state().orders.append(&mut still);
}

/// Counts the shells of a few guns, one after the other, where someone has a radio to hear of it.
fn count(host: &mut dyn ServerHost) {
    let levels = state().heard.clone();
    for level in levels {
        let few: Vec<Pos> = {
            let mut st = state();
            let Some(guns) = st.guns.get_mut(level.dimension_id()) else {
                continue;
            };
            let from = if guns.next < guns.all.len() {
                guns.next
            } else {
                0
            };
            guns.next = from + COUNTED;
            let few = guns.all.iter().skip(from).take(COUNTED);
            few.map(|k| k.pos).collect()
        };
        for pos in few {
            if !level.is_loaded(host, pos) {
                continue;
            }
            let Some(shells) = artillery::shells_at(host, level, pos) else {
                left(level, pos);
                continue;
            };
            let mut st = state();
            if let Some(guns) = st.guns.get_mut(level.dimension_id())
                && let Some(k) = guns.all.iter_mut().find(|k| k.pos == pos)
                && k.shells != shells
            {
                k.shells = shells;
                guns.dirty = true;
            }
        }
    }
}

/// Who has a radio knows how many guns answer, and what they have left.
fn tell(host: &mut dyn ServerHost) {
    let Some(ch) = net::channels() else { return };
    let mut heard = Vec::new();
    for player in host.players().server_players() {
        let Some(level) = player.level(host) else {
            continue;
        };
        let guns = if radio::has_radio(host, player) {
            if !heard.contains(&level) {
                heard.push(level);
            }
            answer(host, player, level)
        } else {
            Vec::new()
        };
        let mut all = Battery::default();
        for k in guns {
            all.guns += 1;
            all.shells += k.shells as i32;
        }
        let id = player.uuid();
        let same = state().told.get(&id).unwrap_or(&Battery::default()) == &all;
        if !same {
            let _ = ch.battery.send(host, player, &all);
            state().told.insert(id, all);
        }
    }
    state().heard = heard;
}

pub fn tick(host: &mut dyn ServerHost) {
    let (now, asks) = {
        let mut st = state();
        st.now += 1;
        (st.now, std::mem::take(&mut st.asks))
    };
    for (player, m) in asks {
        correct(host, player, &m);
    }
    tick_orders(host, now);
    count(host);
    if now % TELLS == 0 {
        tell(host);
    }
}

static READ: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// After a dimension's tick: its guns are read from it once, and saved when they change.
pub fn keep(host: &mut dyn ServerHost, level: LevelRef) {
    let dimension = level.dimension_id().to_owned();
    let read = READ.lock().unwrap_or_else(|e| e.into_inner());
    let known = read.contains(&dimension);
    drop(read);
    if !known {
        let saved = GUNS_KNOWN.get_existing(host, Holder::Level);
        let saved = saved.ok().flatten().unwrap_or_default();
        let mut st = state();
        let guns = st.guns.entry(dimension.clone()).or_default();
        for k in saved {
            if !guns.all.iter().any(|o| o.pos == k.pos) {
                guns.all.push(k);
            }
        }
        drop(st);
        let mut read = READ.lock().unwrap_or_else(|e| e.into_inner());
        read.push(dimension);
        return;
    }
    let all = {
        let mut st = state();
        let Some(guns) = st.guns.get_mut(&dimension).filter(|g| g.dirty) else {
            return;
        };
        guns.dirty = false;
        guns.all.clone()
    };
    if let Err(e) = GUNS_KNOWN.set(host, Holder::Level, all) {
        eprintln!("trenchline: the guns that answer are not saved: {e:?}");
    }
}

pub fn logged_out(player: u128) {
    state().told.remove(&player);
}

pub fn stop() {
    let mut st = state();
    st.guns.clear();
    st.asks.clear();
    st.orders.clear();
    st.aimed.clear();
    st.told.clear();
    st.heard.clear();
    drop(st);
    READ.lock().unwrap_or_else(|e| e.into_inner()).clear();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_guns_are_saved_and_read_back() {
        let all = vec![
            Known {
                pos: [-5, 70, 1200],
                owner: 0xFFEE_DDCC_BBAA_9988_7766_5544_3322_1100,
                shells: 27,
            },
            Known {
                pos: [0, -60, 1],
                owner: 7,
                shells: 0,
            },
        ];
        assert_eq!(decode(&encode(&all).unwrap()).unwrap(), all);
    }

    #[test]
    fn each_order_has_its_rounds() {
        assert_eq!((ROUNDS[ONE], ROUNDS[STOP]), (1, 0));
        assert_eq!(ORDERS[CREEP], "guns_creep");
    }
}
