//! The grappling hook. Thrown at a wall it catches on the edge and its rope can be climbed; lying on
//! the ground it is pulled back, and sets off or tears out what is in its way.
//!
//! The server throws and holds it. The climbing is the client's (`client::grapple`), as walking is.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};

use mod_api::{
    AttachmentCodec, AttachmentError, AttachmentStore, AttachmentType, AttributeModifier,
    AttributeOperation, BlockFace, ClipBlock, ClipFluid, Compound, EntityRef, Hand, Holder, Host,
    HostSide, Identifier, InteractionResult, ItemKey, ItemPart, LevelRef, LivingRef,
    ModifierLifetime, PlayerRef, Registrar, ServerHost, SoundSource, Tag, Text, UseItemEvent,
};

use crate::engine::ballistics::{self, V3};
use crate::engine::grapple::{self as rules, LONG};
use crate::traps::{self, Snag};
use crate::{ID, downed};

/// A held key uses the hook again and again: only the first counts until it is let go this long.
const HELD: i64 = 7;
/// Blocks a tick at which it is pulled back, and how near the hand it is home.
const PULLS: f64 = 0.3;
const HOME: f64 = 1.6;
/// How much wire it tears out before it is full.
const TEARS: u8 = 4;
/// How far over the place that was hit an edge may be, and how much room there must be on it.
const REACH: f64 = 3.0;
const ROOM: f64 = 1.8;
/// An edge is where it goes down at least this far.
const DROP: f64 = 1.2;

static ITEM: OnceLock<ItemKey> = OnceLock::new();

pub const FLIES: u8 = 0;
pub const HOLDS: u8 = 1;
pub const LIES: u8 = 2;

/// Where a player's hook is, for every client.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rope {
    pub at: V3,
    pub phase: u8,
    /// Away from the wall that it holds on to.
    pub out: [f64; 2],
}

static ROPE: AttachmentType<Option<Rope>> = AttachmentType {
    namespace: ID,
    name: "rope",
    default: || None,
    codec: Some(AttachmentCodec { encode, decode }),
    copy_on_death: false,
    sync: true,
};

fn encode(rope: &Option<Rope>) -> Result<Compound, AttachmentError> {
    let mut out = Compound::default();
    if let Some(r) = rope {
        let all = [r.at[0], r.at[1], r.at[2], r.out[0], r.out[1]];
        let all = all.iter().map(|v| Tag::Double(v.to_bits())).collect();
        out.insert("at".into(), Tag::List(all));
        out.insert("phase".into(), Tag::Byte(r.phase as i8));
    }
    Ok(out)
}

fn decode(data: &Compound) -> Result<Option<Rope>, AttachmentError> {
    let Some(at) = data.get(&"at".into()) else {
        return Ok(None);
    };
    let (Tag::List(all), Some(Tag::Byte(phase))) = (at, data.get(&"phase".into())) else {
        return Err(AttachmentError::Decode);
    };
    let read = |i: usize| match all.get(i) {
        Some(Tag::Double(v)) => Ok(f64::from_bits(*v)),
        _ => Err(AttachmentError::Decode),
    };
    Ok(Some(Rope {
        at: [read(0)?, read(1)?, read(2)?],
        phase: *phase as u8,
        out: [read(3)?, read(4)?],
    }))
}

/// This one's hook, if it is out, on either side.
pub fn rope<S: AttachmentStore + ?Sized>(store: &mut S, who: Holder) -> Option<Rope> {
    ROPE.get_existing(store, who).ok().flatten().flatten()
}

enum Phase {
    Flying(V3),
    /// Whether its owner has hung on it yet.
    Holding(bool),
    Lying,
    Pulled(u8),
}

struct Out {
    level: LevelRef,
    at: V3,
    out: [f64; 2],
    phase: Phase,
    shown: Option<EntityRef>,
}

#[derive(Default)]
struct State {
    now: i64,
    used: Vec<u128>,
    /// When each player's use last came in.
    last: HashMap<u128, i64>,
    ropes: HashMap<u128, Out>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

struct Item;

#[mod_api::horizon_part]
impl ItemPart for Item {
    fn use_item(
        &self,
        host: HostSide<'_>,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if let HostSide::Server(_) = host {
            state().used.push(event.player);
        }
        Some(InteractionResult::Success)
    }
}

/// The hand in which this player has the hook.
pub fn held(host: &dyn Host, player: PlayerRef) -> Option<Hand> {
    let living = LivingRef::new(player.entity());
    let ours = |hand: &Hand| {
        let stack = living.hand_item(host, *hand);
        stack.is_some_and(|s| Some(&s.item()) == ITEM.get())
    };
    [Hand::Main, Hand::Off].into_iter().find(ours)
}

// ---------------------------------------------------------------- where it goes

/// The last place before the ground goes down, from `top` along `way`, and the way out over the edge.
fn edge(
    host: &dyn Host,
    level: LevelRef,
    top: V3,
    way: [f64; 2],
    most: f64,
) -> Option<(V3, [f64; 2])> {
    const STEP: f64 = 0.25;
    let clip = |a, b| level.clip(host, a, b, ClipBlock::Collider, ClipFluid::None);
    let mut y = top[1];
    for n in 1..=(most / STEP) as u32 {
        let on = f64::from(n) * STEP;
        let (x, z) = (top[0] + way[0] * on, top[2] + way[1] * on);
        let down = clip([x, y + 0.6, z], [x, y - DROP, z])?;
        if down.inside {
            return None;
        }
        if !down.miss {
            y = down.location[1];
            continue;
        }
        // Back against the side of what it holds on to.
        let low = y - 0.2;
        let back = clip([x, low, z], [x - way[0], low, z - way[1]])?;
        let out = side(back.face).filter(|_| !back.miss && !back.inside)?;
        return Some(([back.location[0], y, back.location[2]], out));
    }
    None
}

fn side(face: BlockFace) -> Option<[f64; 2]> {
    match face {
        BlockFace::North => Some([0.0, -1.0]),
        BlockFace::South => Some([0.0, 1.0]),
        BlockFace::West => Some([-1.0, 0.0]),
        BlockFace::East => Some([1.0, 0.0]),
        _ => None,
    }
}

/// The edge over a place on a wall, if one can climb onto it.
fn above(host: &dyn Host, level: LevelRef, hit: V3, out: [f64; 2]) -> Option<V3> {
    let clip = |a, b| level.clip(host, a, b, ClipBlock::Collider, ClipFluid::None);
    let on = |y: f64, off: f64| [hit[0] + out[0] * off, y, hit[2] + out[1] * off];
    let down = clip(on(hit[1] + REACH, -0.15), on(hit[1] - 0.05, -0.15))?;
    if down.miss || down.inside {
        return None;
    }
    let top = down.location[1];
    let room = clip(on(top + 0.05, -0.3), on(top + ROOM, -0.3))?;
    let way = clip(on(hit[1], 0.2), on(top + 0.4, 0.2))?;
    (room.miss && way.miss).then(|| on(top, 0.0))
}

pub enum Step {
    Flies(V3, V3),
    Holds(V3, [f64; 2]),
    Lies(V3),
}

/// A tick of its flight.
pub fn step(host: &dyn Host, level: LevelRef, hand: V3, at: V3, motion: V3) -> Step {
    let (to, next) = rules::fly(hand, at, motion);
    let hit = level.clip(host, at, to, ClipBlock::Collider, ClipFluid::None);
    let Some(hit) = hit.filter(|h| !h.miss) else {
        return Step::Flies(to, next);
    };
    let spot = hit.location;
    if let Some(out) = side(hit.face) {
        if let Some(top) = above(host, level, spot, out) {
            return Step::Holds(top, out);
        }
        // Nothing to hold on to: it drops along the wall.
        let off = [spot[0] + out[0] * 0.1, spot[1], spot[2] + out[1] * 0.1];
        return Step::Flies(off, [0.0, -0.1, 0.0]);
    }
    if hit.face == BlockFace::Down {
        return Step::Flies([spot[0], spot[1] - 0.1, spot[2]], [0.0, -0.1, 0.0]);
    }
    if level.block(host, hit.block).is_some_and(traps::is_barbed) {
        return Step::Lies(spot);
    }
    let back = [hand[0] - spot[0], hand[2] - spot[2]];
    let flat = back[0].hypot(back[1]).max(1e-6);
    match edge(host, level, spot, back.map(|v| v / flat), flat.min(3.0)) {
        Some((at, out)) => Step::Holds(at, out),
        None => Step::Lies(spot),
    }
}

/// Where a throw leaves the hand, and how fast.
pub fn begins(eye: V3, [yaw, pitch]: [f32; 2]) -> (V3, V3) {
    let dir = ballistics::look(yaw.into(), pitch.into());
    (
        ballistics::along(eye, dir, 0.3),
        dir.map(|v| v * rules::SPEED),
    )
}

/// The edge before the feet of one who sneaks, to climb down from.
pub fn before(host: &dyn Host, level: LevelRef, feet: V3, yaw: f32) -> Option<(V3, [f64; 2])> {
    let way = ballistics::look(yaw.into(), 0.0);
    edge(host, level, feet, [way[0], way[2]], 2.5)
}

// ---------------------------------------------------------------- the server

fn sound(host: &mut dyn ServerHost, level: LevelRef, name: &str, at: V3, volume: f32, pitch: f32) {
    level.play_sound(host, name, at, SoundSource::Players, volume, pitch);
}

/// The hook in the world: upright on an edge or in the air, on its side on the ground.
fn show(host: &mut dyn ServerHost, o: &mut Out, yaw: f32, lies: bool) {
    if let Some(old) = o.shown.take() {
        old.discard(host);
    }
    let floats = |v: &[f32]| Tag::List(v.iter().map(|v| Tag::Float(v.to_bits())).collect());
    let mut item = Compound::default();
    item.insert("id".into(), Tag::String("trenchline:grappling_hook".into()));
    item.insert("count".into(), Tag::Int(1));
    let half = std::f32::consts::FRAC_1_SQRT_2;
    let turn = if lies {
        [half, 0.0, 0.0, half]
    } else {
        [0.0, 0.0, 0.0, 1.0]
    };
    let mut set = Compound::default();
    set.insert("left_rotation".into(), floats(&turn));
    set.insert("right_rotation".into(), floats(&[0.0, 0.0, 0.0, 1.0]));
    set.insert(
        "translation".into(),
        floats(&[0.0, if lies { 0.12 } else { -0.12 }, 0.0]),
    );
    set.insert("scale".into(), floats(&[1.0; 3]));
    let mut data = Compound::default();
    data.insert("item".into(), Tag::Compound(item));
    data.insert("item_display".into(), Tag::String("none".into()));
    data.insert("transformation".into(), Tag::Compound(set));
    data.insert("Rotation".into(), floats(&[yaw, 0.0]));
    data.insert("teleport_duration".into(), Tag::Int(2));
    let made = host.summon(o.level.dimension_id(), "minecraft:item_display", o.at, data);
    o.shown = made.and_then(|id| host.entity(id));
    if let Some(e) = o.shown {
        // Saved with the world, it would hang there for ever.
        e.set_saved(host, false);
    }
}

fn tell(host: &mut dyn ServerHost, player: PlayerRef, key: &str) {
    let line = Text::translate(format!("message.{ID}.{key}"), Vec::new());
    let _ = player.action_bar(host, line);
}

/// While one hangs, the game must not think that they fly or fall.
fn hang(host: &mut dyn ServerHost, player: PlayerRef, hangs: bool) {
    let living = LivingRef::new(player.entity());
    let Ok(id) = Identifier::parse(&format!("{ID}:on_rope")) else {
        return;
    };
    if hangs {
        let none = AttributeModifier::new(id, -1.0, AttributeOperation::AddMultipliedTotal);
        living.replace_attribute_modifier(
            host,
            "minecraft:gravity",
            none,
            ModifierLifetime::Transient,
        );
        player.entity().reset_fall_distance(host);
    } else {
        living.remove_attribute_modifier(host, "minecraft:gravity", &id);
    }
}

fn yaw_of(out: [f64; 2]) -> f32 {
    (-out[0]).atan2(out[1]).to_degrees() as f32
}

/// The hook is back in its owner's hand.
fn home(host: &mut dyn ServerHost, player: PlayerRef, o: Out) {
    if let Some(e) = o.shown {
        e.discard(host);
    }
    let _ = ROPE.remove(host, Holder::Player(player.uuid()));
    hang(host, player, false);
    if let (Some(level), Some(at)) = (player.level(host), player.entity().eye_position(host)) {
        sound(host, level, "minecraft:item.lead.untied", at, 0.7, 0.9);
    }
}

/// The hook was used: it is thrown, let go of, or pulled back.
fn used(host: &mut dyn ServerHost, player: PlayerRef) {
    let me = player.uuid();
    let fresh = {
        let mut st = state();
        let now = st.now;
        st.last.insert(me, now).is_none_or(|t| now - t > HELD)
    };
    if !fresh || !able(host, player) {
        return;
    }
    let out = state().ropes.remove(&me);
    if let Some(mut o) = out {
        match o.phase {
            Phase::Lying => {
                o.phase = Phase::Pulled(0);
                state().ropes.insert(me, o);
            }
            Phase::Pulled(_) => {
                state().ropes.insert(me, o);
            }
            _ => home(host, player, o),
        }
        return;
    }
    let body = player.entity();
    let (Some(level), Some(feet), Some(eye), Some(look)) = (
        player.level(host),
        body.position(host),
        body.eye_position(host),
        body.rotation(host),
    ) else {
        return;
    };
    let mut o = Out {
        level,
        at: eye,
        out: [0.0; 2],
        phase: Phase::Lying,
        shown: None,
    };
    if body.is_shift_key_down(host) == Some(true) {
        let Some((at, out)) = before(host, level, feet, look[0]) else {
            return tell(host, player, "hook_no_edge");
        };
        (o.at, o.out) = (at, out);
        catch(host, player, &mut o);
    } else {
        let (at, motion) = begins(eye, look);
        (o.at, o.phase) = (at, Phase::Flying(motion));
        show(host, &mut o, look[0], false);
        sound(
            host,
            level,
            "minecraft:entity.fishing_bobber.throw",
            eye,
            0.8,
            0.6,
        );
    }
    tell_all(host, me, &o);
    state().ropes.insert(me, o);
}

fn catch(host: &mut dyn ServerHost, player: PlayerRef, o: &mut Out) {
    o.phase = Phase::Holding(false);
    show(host, o, yaw_of(o.out), false);
    sound(host, o.level, "minecraft:block.chain.place", o.at, 1.2, 0.8);
    tell(host, player, "hook_holds");
}

/// Tells every client where the hook is.
fn tell_all(host: &mut dyn ServerHost, player: u128, o: &Out) {
    let phase = match o.phase {
        Phase::Flying(_) => FLIES,
        Phase::Holding(_) => HOLDS,
        Phase::Lying | Phase::Pulled(_) => LIES,
    };
    let rope = Rope {
        at: o.at,
        phase,
        out: o.out,
    };
    if let Err(e) = ROPE.set(host, Holder::Player(player), Some(rope)) {
        eprintln!("trenchline: a rope is not seen: {e:?}");
    }
}

fn able(host: &dyn Host, player: PlayerRef) -> bool {
    player.is_spectator(host) != Some(true)
        && LivingRef::new(player.entity()).alive(host) != Some(false)
        && !downed::is(player.uuid())
}

pub fn tick(host: &mut dyn ServerHost) {
    let all = {
        let mut st = state();
        st.now += 1;
        std::mem::take(&mut st.used)
    };
    for player in all {
        if let Some(player) = host.player(player) {
            used(host, player);
        }
    }
    let ropes: Vec<(u128, Out)> = state().ropes.drain().collect();
    for (id, mut o) in ropes {
        let Some(player) = host.player(id) else {
            if let Some(e) = o.shown {
                e.discard(host);
            }
            continue;
        };
        if tick_rope(host, player, &mut o) {
            state().ropes.insert(id, o);
        } else {
            home(host, player, o);
        }
    }
    // One that was saved with a player who left with it out.
    if state().now % 20 == 0 {
        for player in host.players().server_players() {
            let who = Holder::Player(player.uuid());
            if rope(host, who).is_some() && !state().ropes.contains_key(&player.uuid()) {
                let _ = ROPE.remove(host, who);
            }
        }
    }
}

/// False once the hook comes back.
fn tick_rope(host: &mut dyn ServerHost, player: PlayerRef, o: &mut Out) -> bool {
    let body = player.entity();
    let (Some(feet), Some(level)) = (body.position(host), player.level(host)) else {
        return false;
    };
    let hand = [feet[0], feet[1] + 1.2, feet[2]];
    let gone = level != o.level || rules::far(hand, o.at) > LONG + 4.0;
    if gone || held(host, player).is_none() || !able(host, player) {
        return false;
    }
    match o.phase {
        Phase::Flying(motion) => {
            match step(host, level, hand, o.at, motion) {
                Step::Flies(at, motion) => {
                    (o.at, o.phase) = (at, Phase::Flying(motion));
                    if let Some(e) = o.shown {
                        let _ = e.teleport_to(host, at, None);
                    }
                }
                Step::Holds(at, out) => {
                    (o.at, o.out) = (at, out);
                    catch(host, player, o);
                }
                Step::Lies(at) => {
                    (o.at, o.phase) = (at, Phase::Lying);
                    let to = [hand[0] - at[0], hand[2] - at[2]];
                    show(host, o, yaw_of(to), true);
                    sound(host, level, "minecraft:block.chain.fall", at, 0.8, 0.9);
                    tell(host, player, "hook_lies");
                    if traps::snag(host, level, at, player, false) == Snag::WentOff {
                        o.phase = Phase::Pulled(TEARS);
                    }
                }
            }
            tell_all(host, player.uuid(), o);
        }
        Phase::Holding(hung) => {
            let inside = |y: f64| [o.at[0] - o.out[0] * 0.15, y, o.at[2] - o.out[1] * 0.15];
            let (a, b) = (inside(o.at[1] + 0.2), inside(o.at[1] - 0.3));
            let under = level.clip(host, a, b, ClipBlock::Collider, ClipFluid::None);
            if under.is_none_or(|c| c.miss) {
                return false;
            }
            let stands = body.on_ground(host) == Some(true);
            let below = feet[1] < o.at[1] - 0.1;
            if stands && !below && hung {
                return false;
            }
            let hangs = !stands && feet[1] < o.at[1] + 0.6 && (below || hung);
            if hangs || hung {
                hang(host, player, hangs);
            }
            // Back on the ground below, the next climb begins anew.
            o.phase = Phase::Holding(hangs || hung && !below);
        }
        Phase::Lying => {}
        Phase::Pulled(torn) => return pull(host, player, o, hand, torn),
    }
    true
}

fn pull(host: &mut dyn ServerHost, player: PlayerRef, o: &mut Out, hand: V3, torn: u8) -> bool {
    let to = [hand[0] - o.at[0], hand[2] - o.at[2]];
    let flat = to[0].hypot(to[1]);
    if flat < HOME || torn >= TEARS {
        return false;
    }
    let next = [
        o.at[0] + to[0] / flat * PULLS,
        o.at[1],
        o.at[2] + to[1] / flat * PULLS,
    ];
    match traps::snag(host, o.level, next, player, true) {
        Snag::Nothing => {}
        Snag::WentOff => return false,
        Snag::Tore => {
            sound(host, o.level, "minecraft:block.chain.break", next, 1.0, 0.8);
            o.phase = Phase::Pulled(torn + 1);
            return true;
        }
    }
    let (a, b) = (
        [next[0], next[1] + 1.1, next[2]],
        [next[0], next[1] - 4.0, next[2]],
    );
    let ground = o
        .level
        .clip(host, a, b, ClipBlock::Collider, ClipFluid::None);
    let Some(ground) = ground.filter(|c| !c.miss && !c.inside) else {
        return false;
    };
    o.at = [next[0], ground.location[1], next[2]];
    if let Some(e) = o.shown {
        let _ = e.teleport_to(host, o.at, None);
    }
    if state().now % 5 == 0 {
        sound(host, o.level, "minecraft:block.chain.step", o.at, 0.5, 0.9);
    }
    tell_all(host, player.uuid(), o);
    true
}

pub fn logged_out(host: &mut dyn ServerHost, player: u128) {
    let out = {
        let mut st = state();
        st.last.remove(&player);
        st.ropes.remove(&player)
    };
    if let Some(e) = out.and_then(|o| o.shown) {
        e.discard(host);
    }
}

pub fn stop() {
    *state() = State::default();
}

pub fn register(r: &mut dyn Registrar) {
    let item = r.item_key(&format!("{ID}:grappling_hook"));
    r.item_part(item, Item);
    let _ = ITEM.set(item);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rope_is_sent_whole() {
        let rope = Rope {
            at: [1.5, 70.0, -3.25],
            phase: HOLDS,
            out: [0.0, -1.0],
        };
        for r in [None, Some(rope)] {
            assert_eq!(decode(&encode(&r).unwrap()).unwrap(), r);
        }
    }
}
