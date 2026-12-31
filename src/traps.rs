//! Mines, traps, trip wires and charges on the server.
//!
//! A trap is a block without collision. The game tells its part who is in it, in the middle of that
//! one's move, when the world cannot be changed: so the part only notes it, and the next tick acts.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};

use mod_api::item::item_stack::ItemStack;
use mod_api::{
    BlockEntityPart, BlockKey, BlockPart, BlockUpdateFlags, Compound, EntityInsideEvent, EntityRef,
    EntityWrite, Hand, HostSide, InsideEffect, InteractionResult, ItemKey, ItemPart,
    LevelRandomHost, LevelRef, LivingRef, OnBlockExplodedEvent, OnDestroyedByPlayerEvent,
    ParticleKey, ParticleOptions, PlayerRef, PreRemoveSideEffectsEvent, Registrar, ServerHost,
    SetPlacedByEvent, SoundSource, Tag, Text, UseItemEvent, UseItemOnEvent, UseOnEvent,
    UseWithoutItemEvent,
};

use crate::engine::ballistics::V3;
use crate::engine::cloud::Kind as Cloud;
use crate::engine::trap::{self as rules, Kind, Step, TRAPS};
use crate::{ID, field, items, thrown, torpedo, vehicles};

type Pos = [i32; 3];

/// Ticks in which a fresh trap is safe for the one who laid it.
const ARMS: i64 = 40;
/// Ticks from the click of a jumping mine to its burst, and those a fuse burns.
const JUMPS: i64 = 10;
const FUSE: i64 = 80;
/// The most trip wires in one line, to each side.
const LINE: i32 = 8;
/// How far beside the middle of a car its wheels go, in blocks.
const WHEEL: f64 = 0.8;
/// The most charges on one Blasting Machine, and how far from it they may be.
const LINKS: usize = 8;
const FAR: f64 = 96.0;
/// How far a trip wire's bell is told, in blocks.
const BELL: f64 = 48.0;
/// Where a loaded trip wire keeps its load, and the Blasting Machine its charges.
const LOAD: &str = "load";
const CHARGES: &str = "trenchline_charges";
const DIMENSION: &str = "trenchline_dimension";

struct Keys {
    /// In the order of `TRAPS`.
    traps: Vec<BlockKey>,
    shut: BlockKey,
    /// What charges and cutters clear.
    wires: Vec<(BlockKey, ItemKey)>,
    items: Vec<ItemKey>,
    detector: ItemKey,
    lighters: [ItemKey; 2],
    bell: ItemKey,
    smoke: ParticleKey,
    spark: ParticleKey,
}

static KEYS: OnceLock<Keys> = OnceLock::new();

struct Stepped {
    dimension: String,
    pos: Pos,
    entity: i32,
    living: bool,
    sneaks: bool,
}

enum What {
    /// The trap there goes off, if it still stands.
    Trap,
    /// A trap that is gone from the world goes off where it was.
    Gone(Kind),
    /// A jumping mine bursts at the top of its jump.
    Burst(EntityRef),
}

struct Due {
    at: i64,
    level: LevelRef,
    pos: Pos,
    what: What,
    by: u128,
}

#[derive(Default)]
struct State {
    now: i64,
    due: Vec<Due>,
    /// Charges with a lit fuse, for their sparks.
    lit: Vec<(LevelRef, Pos, i64)>,
    /// When a trap laid in this session is armed, and by whom it was laid.
    laid: HashMap<(&'static str, Pos), (i64, u128)>,
    beeped: HashMap<u128, i64>,
    /// Where each car was in the last tick, by its driver.
    drove: HashMap<u128, V3>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);
static STEPPED: Mutex<Vec<Stepped>> = Mutex::new(Vec::new());

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

fn stepped() -> MutexGuard<'static, Vec<Stepped>> {
    STEPPED.lock().unwrap_or_else(|e| e.into_inner())
}

fn middle(pos: Pos) -> V3 {
    [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]),
        f64::from(pos[2]) + 0.5,
    ]
}

fn message(key: &str, with: Vec<Text>) -> Text {
    Text::translate(format!("message.{ID}.{key}"), with)
}

fn sound(host: &mut dyn ServerHost, level: LevelRef, name: &str, at: V3, volume: f32, pitch: f32) {
    level.play_sound(host, name, at, SoundSource::Blocks, volume, pitch);
}

/// Which trap stands there, by its place in `TRAPS`.
fn standing(host: &dyn mod_api::Host, level: LevelRef, pos: Pos) -> Option<usize> {
    let block = level.block(host, pos)?;
    KEYS.get()?.traps.iter().position(|b| *b == block)
}

fn is_charge(host: &dyn mod_api::Host, level: LevelRef, pos: Pos) -> bool {
    standing(host, level, pos).is_some_and(|n| TRAPS[n].1.is_charge())
}

/// Whether this is a trip wire on which something in hand can still be hung.
pub fn is_wire(block: BlockKey) -> bool {
    let traps = KEYS.get().map(|k| &k.traps);
    let n = traps.and_then(|t| t.iter().position(|b| *b == block));
    n.is_some_and(|n| TRAPS[n].0 == "trip_wire")
}

fn put(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, state: &str) -> bool {
    let Some(state) = host.block_state_id(state) else {
        return false;
    };
    // Its load is dealt with by whoever changes it.
    let flags = BlockUpdateFlags::NEIGHBORS
        | BlockUpdateFlags::CLIENTS
        | BlockUpdateFlags::SKIP_BLOCK_ENTITY_SIDE_EFFECTS;
    level.set_block(host, pos, state, flags) == Ok(true)
}

fn clear(host: &mut dyn ServerHost, level: LevelRef, pos: Pos) -> bool {
    state().laid.remove(&(level.dimension_id(), pos));
    put(host, level, pos, "minecraft:air")
}

fn wire_state(host: &dyn mod_api::Host, level: LevelRef, pos: Pos, name: &str) -> Option<String> {
    let facing = level.block_property(host, pos, "facing")?;
    Some(format!("{ID}:{name}[facing={facing}]"))
}

fn load(host: &dyn mod_api::Host, level: LevelRef, pos: Pos) -> Option<String> {
    let data = host.block_entity(level, pos)?.data(host)?;
    match data.get(&LOAD.into()) {
        Some(Tag::String(s)) => Some(s.to_string_lossy().to_string()),
        _ => None,
    }
}

// ---------------------------------------------------------------- the blocks

struct Trap(Kind);

#[mod_api::horizon_part]
impl BlockPart for Trap {
    fn entity_inside(&self, host: &mut dyn LevelRandomHost, event: &mut EntityInsideEvent<'_>) {
        if host.is_client_side() || self.0.is_charge() {
            return;
        }
        let Some(who) = host.swept_entity() else {
            return;
        };
        if !who.living && self.0 != Kind::Heavy {
            return;
        }
        stepped().push(Stepped {
            dimension: event.dimension.to_string(),
            pos: [event.pos.x, event.pos.y, event.pos.z],
            entity: event.entity,
            living: who.living,
            sneaks: who.shift_key_down,
        });
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let players = event.level.online_players(host).unwrap_or_default();
        let by = players
            .into_iter()
            .find(|p| Some(p.entity()) == event.placer);
        let mut st = state();
        let armed = st.now + ARMS;
        let by = by.map_or(0, |p| p.uuid());
        st.laid
            .insert((event.level.dimension_id(), event.pos), (armed, by));
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let held = click.stack?;
        let player = host.player(click.player)?;
        let level = player.level(host)?;
        let keys = KEYS.get()?;
        if self.0.is_charge() && keys.lighters.contains(&held.item()) {
            light(host, level, click.pos, player.uuid());
            return Some(InteractionResult::Success);
        }
        let done =
            self.0 == Kind::TripWire && hang(host, player, level, click.pos, click.hand, held);
        done.then_some(InteractionResult::Success)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        if player.entity().is_shift_key_down(host) != Some(true) {
            return None;
        }
        take(host, player, level, event.click.pos).then_some(InteractionResult::Success)
    }

    /// A mine that is dug up goes off, unless one sneaks and knows what one does.
    fn on_destroyed_by_player(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnDestroyedByPlayerEvent<'_>,
    ) -> Option<bool> {
        let player = host.player(event.player)?;
        let pipe = self.0 == Kind::Torpedo;
        if !(self.0.is_mine() || pipe) || player.is_creative(host) == Some(true) {
            return None;
        }
        let level = player.level(host)?;
        if pipe || player.entity().is_shift_key_down(host) == Some(true) {
            return take(host, player, level, event.pos).then_some(true);
        }
        go_off(host, level, event.pos, event.player);
        Some(true)
    }

    fn on_block_exploded(&self, host: &mut dyn ServerHost, event: &mut OnBlockExplodedEvent<'_>) {
        let _ = host;
        if self.0.blast().is_some() || self.0 == Kind::Gas {
            exploded().push((
                event.explosion.dimension.to_string(),
                [event.pos.x, event.pos.y, event.pos.z],
                self.0,
            ));
        }
    }
}

/// Traps that other explosions took from the world, which go off in the next tick.
static EXPLODED: Mutex<Vec<(String, Pos, Kind)>> = Mutex::new(Vec::new());

fn exploded() -> MutexGuard<'static, Vec<(String, Pos, Kind)>> {
    EXPLODED.lock().unwrap_or_else(|e| e.into_inner())
}

/// Jaws that hold what is in them, until someone opens them.
struct Shut;

#[mod_api::horizon_part]
impl BlockPart for Shut {
    fn entity_inside(&self, host: &mut dyn LevelRandomHost, event: &mut EntityInsideEvent<'_>) {
        if host.swept_entity().is_some_and(|who| who.living) {
            let hold = EntityWrite::StuckIn([0.01, 0.05, 0.01]);
            event.effects.run_before(InsideEffect::Freeze, hold);
        }
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        let pos = event.click.pos;
        if !put(host, level, pos, &format!("{ID}:bear_trap")) {
            return None;
        }
        let mut st = state();
        let armed = st.now + ARMS;
        st.laid
            .insert((level.dimension_id(), pos), (armed, player.uuid()));
        drop(st);
        sound(
            host,
            level,
            "minecraft:block.iron_trapdoor.open",
            middle(pos),
            0.8,
            0.8,
        );
        Some(InteractionResult::Success)
    }
}

/// What a loaded wire holds falls out when something else than the mod removes it.
struct Holds;

#[mod_api::horizon_part]
impl BlockPart for Holds {}

#[mod_api::horizon_part]
impl BlockEntityPart for Holds {
    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        if let Some(Tag::String(id)) = event.entity.nbt.get(&LOAD.into())
            && let Some(item) = load_item(&id.to_string_lossy())
        {
            event.drops.push(ItemStack::of(item));
        }
    }
}

/// The item of a trip wire's load.
fn load_item(id: &str) -> Option<ItemKey> {
    if id == "bell" {
        return KEYS.get().map(|k| k.bell);
    }
    let c = items::catalog()?;
    let grenade = c.grenades.iter().find(|(_, g)| g.id == id).map(|(i, _)| *i);
    grenade.or_else(|| items::path(id))
}

// ---------------------------------------------------------------- what players do

/// Gives one of `item` back to a player, who in creative has enough.
fn give(host: &mut dyn ServerHost, player: PlayerRef, item: ItemKey) {
    if player.is_creative(host) != Some(true) {
        let _ = player.give_stack(host, ItemStack::of(item));
    }
}

/// Hangs a grenade, a flare or a bell on a trip wire.
fn hang(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    level: LevelRef,
    pos: Pos,
    hand: Hand,
    held: &ItemStack,
) -> bool {
    let bare = standing(host, level, pos).is_some_and(|n| TRAPS[n].0 == "trip_wire");
    if !bare || player.may_build(host) == Some(false) {
        return false;
    }
    let bell = KEYS.get().is_some_and(|k| k.bell == held.item());
    let (name, id) = if let Some(g) = items::grenade(held).filter(|g| !g.rifle) {
        ("trip_wire_grenade", g.id)
    } else if items::flare(held).is_some() {
        let Some(id) = items::noted(held) else {
            return false;
        };
        ("trip_wire_flare", id)
    } else if bell {
        ("trip_wire_bell", "bell")
    } else {
        return false;
    };
    let Some(state) = wire_state(host, level, pos, name) else {
        return false;
    };
    if !put(host, level, pos, &state) {
        return false;
    }
    let data = Compound::from([(LOAD.into(), Tag::String(id.into()))]);
    let kept = host
        .block_entity(level, pos)
        .map(|e| e.merge_data(host, data));
    if !matches!(kept, Some(Ok(_))) {
        eprintln!("trenchline: a trip wire keeps no load: {kept:?}");
        return false;
    }
    if player.is_creative(host) != Some(true) {
        let left = held.clone().shrink(1);
        let _ = LivingRef::new(player.entity()).set_hand_item(host, hand, left);
    }
    let now = self::state().now;
    let laid = (now + ARMS, player.uuid());
    self::state().laid.insert((level.dimension_id(), pos), laid);
    sound(
        host,
        level,
        "minecraft:block.tripwire.attach",
        middle(pos),
        0.8,
        1.0,
    );
    true
}

/// Takes a trap up whole: from a loaded wire only its load.
fn take(host: &mut dyn ServerHost, player: PlayerRef, level: LevelRef, pos: Pos) -> bool {
    let Some(n) = standing(host, level, pos) else {
        return false;
    };
    if player.may_build(host) == Some(false) {
        return false;
    }
    let held = load(host, level, pos).and_then(|id| load_item(&id));
    let left = torpedo::leaves(host, level, pos);
    let (done, item) = match held {
        Some(item) => {
            let bare = wire_state(host, level, pos, "trip_wire");
            (bare.is_some_and(|s| put(host, level, pos, &s)), Some(item))
        }
        None => {
            let item = KEYS.get().and_then(|k| k.items.get(n).copied());
            (clear(host, level, pos), item)
        }
    };
    if let (true, Some(left)) = (done, left) {
        torpedo::left(host, level, pos, &left);
    }
    if let (true, Some(item)) = (done, item) {
        give(host, player, item);
        sound(
            host,
            level,
            "minecraft:block.tripwire.detach",
            middle(pos),
            0.8,
            1.0,
        );
    }
    done
}

fn light(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, by: u128) {
    {
        let mut st = state();
        if st.lit.iter().any(|(l, p, _)| *l == level && *p == pos) {
            return;
        }
        let at = st.now + FUSE;
        st.lit.push((level, pos, at));
        let what = What::Trap;
        st.due.push(Due {
            at,
            level,
            pos,
            what,
            by,
        });
    }
    sound(
        host,
        level,
        "minecraft:entity.tnt.primed",
        middle(pos),
        1.0,
        1.0,
    );
}

struct Cutters;

#[mod_api::horizon_part]
impl ItemPart for Cutters {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let keys = KEYS.get()?;
        let HostSide::Server(host) = host else {
            return None;
        };
        let player = host.player(event.player)?;
        let level = player.level(host)?;
        let block = level.block(host, event.pos)?;
        if player.may_build(host) == Some(false) {
            return Some(InteractionResult::Fail);
        }
        if let Some(n) = keys.traps.iter().position(|b| *b == block) {
            // The load first, then the wire.
            let wire = TRAPS[n].1 == Kind::TripWire;
            while standing(host, level, event.pos).is_some() {
                if !take(host, player, level, event.pos) || !wire {
                    break;
                }
            }
        } else {
            let (_, item) = keys.wires.iter().find(|(b, _)| *b == block)?;
            if !put(host, level, event.pos, "minecraft:air") {
                return Some(InteractionResult::Fail);
            }
            give(host, player, *item);
        }
        let snip = "minecraft:entity.sheep.shear";
        sound(host, level, snip, middle(event.pos), 1.0, 1.1);
        Some(InteractionResult::Success)
    }
}

struct Machine;

/// The charges linked to a Blasting Machine.
fn links(stack: &ItemStack) -> (Option<String>, Vec<Pos>) {
    let data = items::data(stack);
    let dimension = match data.get(&DIMENSION.into()) {
        Some(Tag::String(d)) => Some(d.to_string_lossy().to_string()),
        _ => None,
    };
    let all = match data.get(&CHARGES.into()) {
        Some(Tag::IntArray(v)) => v.as_chunks().0.to_vec(),
        _ => Vec::new(),
    };
    (dimension, all)
}

fn set_links(stack: &mut ItemStack, dimension: &str, all: &[Pos]) {
    let mut data = items::data(stack);
    data.insert(DIMENSION.into(), Tag::String(dimension.into()));
    let flat: Vec<i32> = all.iter().flatten().copied().collect();
    data.insert(CHARGES.into(), Tag::IntArray(flat));
    items::set_data(stack, data);
}

#[mod_api::horizon_part]
impl ItemPart for Machine {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let host = match host {
            HostSide::Server(host) => host,
            // Else the client would send that it was used in the air, too.
            HostSide::Client(host) => {
                let level = host.local_player()?.level(host)?;
                let charge = is_charge(host, level, event.pos);
                return charge.then_some(InteractionResult::Success);
            }
        };
        let player = host.player(event.player)?;
        let level = player.level(host)?;
        if !is_charge(host, level, event.pos) {
            return None;
        }
        let (dimension, mut all) = links(event.stack);
        if dimension.as_deref() != Some(level.dimension_id()) {
            all.clear();
        }
        let said = if let Some(n) = all.iter().position(|p| *p == event.pos) {
            all.remove(n);
            "charge_unlinked"
        } else if all.len() >= LINKS {
            "charge_full"
        } else {
            all.push(event.pos);
            "charge_linked"
        };
        let mut stack = event.stack.clone();
        set_links(&mut stack, level.dimension_id(), &all);
        let _ = LivingRef::new(player.entity()).set_hand_item(host, event.hand, Some(stack));
        let count = Text::literal(all.len().to_string());
        let _ = player.action_bar(host, message(said, vec![count]));
        sound(
            host,
            level,
            "minecraft:block.tripwire.attach",
            middle(event.pos),
            0.8,
            1.2,
        );
        Some(InteractionResult::Success)
    }

    fn use_item(
        &self,
        host: HostSide<'_>,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        let player = host.player(event.player)?;
        let level = player.level(host)?;
        let me = player.entity().position(host)?;
        let (dimension, all) = links(event.stack);
        let here = dimension.as_deref() == Some(level.dimension_id());
        let near = |p: &Pos| {
            let far: f64 = (0..3).map(|i| (middle(*p)[i] - me[i]).powi(2)).sum();
            far <= FAR * FAR
        };
        let (go, stay): (Vec<Pos>, Vec<Pos>) = all.into_iter().partition(|p| here && near(p));
        sound(host, level, "minecraft:block.lever.click", me, 1.0, 0.6);
        if go.is_empty() {
            let _ = player.action_bar(host, message("charge_none", Vec::new()));
            return Some(InteractionResult::Success);
        }
        {
            let mut st = state();
            let (now, by) = (st.now, player.uuid());
            // One after another, so that they roll.
            let due = go.into_iter().enumerate().map(|(i, pos)| Due {
                at: now + 2 + 3 * i as i64,
                level,
                pos,
                what: What::Trap,
                by,
            });
            st.due.extend(due);
        }
        let mut stack = event.stack.clone();
        set_links(&mut stack, dimension.as_deref().unwrap_or_default(), &stay);
        let _ = LivingRef::new(player.entity()).set_hand_item(host, event.hand, Some(stack));
        Some(InteractionResult::Success)
    }
}

// ---------------------------------------------------------------- going off

fn go_off(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, by: u128) {
    let Some(kind) = standing(host, level, pos).map(|n| TRAPS[n].1) else {
        return;
    };
    match kind {
        Kind::BearTrap => {
            put(host, level, pos, &format!("{ID}:bear_trap_shut"));
        }
        Kind::TripWire => trip(host, level, pos, by),
        _ => {
            // The blast runs down the pipes, one a tick.
            let joined = torpedo::joins(host, level, pos);
            if !joined.is_empty() {
                let mut st = state();
                let at = st.now + 1;
                st.due.extend(joined.into_iter().map(|pos| Due {
                    at,
                    level,
                    pos,
                    what: What::Trap,
                    by,
                }));
            }
            if clear(host, level, pos) {
                burst(host, level, pos, kind, by);
            }
        }
    }
}

/// What a trap does that is no longer in the world.
fn burst(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, kind: Kind, by: u128) {
    let at = middle(pos);
    match kind {
        Kind::Jumping => {
            sound(
                host,
                level,
                "minecraft:block.iron_trapdoor.open",
                at,
                1.0,
                1.8,
            );
            let n = TRAPS.iter().position(|(_, k)| *k == kind);
            let item = n.and_then(|n| KEYS.get()?.items.get(n).copied());
            let up = item.and_then(|item| {
                let from = [at[0], at[1] + 0.2, at[2]];
                thrown::launch(host, level, &ItemStack::of(item), from, [0.0, 0.32, 0.0])
            });
            let mut st = state();
            let at = st.now + JUMPS;
            let what = up.map_or(What::Gone(Kind::Mine), What::Burst);
            st.due.push(Due {
                at,
                level,
                pos,
                what,
                by,
            });
        }
        Kind::Gas => {
            sound(host, level, "minecraft:block.lever.click", at, 1.0, 1.5);
            let from = [at[0], at[1] + 0.5, at[2]];
            thrown::let_out(host, level, Cloud::Chlorine, from, by);
        }
        _ => {
            let Some((damage, radius)) = kind.blast() else {
                return;
            };
            if kind.is_charge() {
                clear_wire(host, level, pos, if kind == Kind::Satchel { 5 } else { 2 });
            }
            thrown::blast(host, level, [at[0], at[1] + 0.3, at[2]], damage, radius, by);
        }
    }
}

/// A charge cuts a way through wire, whether or not explosions break blocks here.
fn clear_wire(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, far: i32) {
    let Some(keys) = KEYS.get() else { return };
    for x in -far..=far {
        for y in -2..=2 {
            for z in -far..=far {
                let at = [pos[0] + x, pos[1] + y, pos[2] + z];
                let block = level.block(host, at);
                if x * x + z * z <= far * far && keys.wires.iter().any(|(b, _)| Some(*b) == block) {
                    put(host, level, at, "minecraft:air");
                }
            }
        }
    }
}

/// Everything that hangs on the line of wires through `pos` goes off.
fn trip(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, by: u128) {
    let Some(facing) = level.block_property(host, pos, "facing") else {
        return;
    };
    let along: usize = if matches!(&*facing, "north" | "south") {
        0
    } else {
        2
    };
    let mut line = vec![pos];
    for way in [-1, 1] {
        for n in 1..=LINE {
            let mut at = pos;
            at[along] += way * n;
            let same = level
                .block_property(host, at, "facing")
                .is_some_and(|f| (along == 0) == matches!(&*f, "north" | "south"));
            let wire = standing(host, level, at).is_some_and(|n| TRAPS[n].1 == Kind::TripWire);
            if !wire || !same {
                break;
            }
            line.push(at);
        }
    }
    {
        // It is not tripped again at once by the same foot.
        let mut st = state();
        let until = st.now + ARMS;
        for p in &line {
            let laid = st.laid.entry((level.dimension_id(), *p)).or_insert((0, 0));
            laid.0 = until;
        }
    }
    sound(
        host,
        level,
        "minecraft:block.tripwire.click_on",
        middle(pos),
        1.0,
        1.0,
    );
    for at in line {
        let Some(id) = load(host, level, at) else {
            continue;
        };
        let from = [middle(at)[0], middle(at)[1] + 0.4, middle(at)[2]];
        if id == "bell" {
            for pitch in [1.0, 1.05] {
                sound(host, level, "minecraft:block.bell.use", from, 4.0, pitch);
            }
            let line = message("trip_bell", Vec::new());
            field::tell_near(host, level, from, BELL, &line);
            continue;
        }
        if let Some(bare) = wire_state(host, level, at, "trip_wire") {
            put(host, level, at, &bare);
        }
        let Some(stack) = load_item(&id).map(ItemStack::of) else {
            continue;
        };
        if let Some(grenade) = items::grenade(&stack) {
            thrown::drop_live(host, level, grenade, &stack, from, by);
        } else if let Some(flare) = items::flare(&stack) {
            thrown::send_up(host, level, &stack, flare, from, [0.0, 1.5, 0.0]);
        }
    }
}

/// A blast sets off the mines and charges near it.
pub fn shaken(host: &mut dyn ServerHost, level: LevelRef, at: V3, radius: f64, by: u128) {
    let far = (radius * 0.45).min(4.0);
    let low = at.map(|v| (v - far).floor() as i32);
    let high = at.map(|v| (v + far).floor() as i32);
    let mut found = Vec::new();
    for x in low[0]..=high[0] {
        for y in low[1]..=high[1] {
            for z in low[2]..=high[2] {
                let kind = standing(host, level, [x, y, z]).map(|n| TRAPS[n].1);
                if kind.is_some_and(|k| k.is_mine() || k.is_charge()) {
                    found.push([x, y, z]);
                }
            }
        }
    }
    let mut st = state();
    let now = st.now;
    let due = found.into_iter().enumerate().map(|(i, pos)| Due {
        at: now + 3 + 2 * i as i64,
        level,
        pos,
        what: What::Trap,
        by,
    });
    st.due.extend(due);
}

/// What a hook that is dragged over the ground met.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Snag {
    Nothing,
    WentOff,
    /// It tore a piece of wire out.
    Tore,
}

/// Whether this is wire that slows whoever walks into it.
pub fn is_barbed(block: BlockKey) -> bool {
    KEYS.get()
        .is_some_and(|k| k.wires.iter().any(|(b, _)| *b == block))
}

/// A grappling hook is at a place: it sets off traps, and one that is pulled tears out wire.
pub fn snag(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: V3,
    player: PlayerRef,
    pulled: bool,
) -> Snag {
    let cell = |y: f64| [at[0], y, at[2]].map(|v| v.floor() as i32);
    let mut cells = vec![cell(at[1] + 0.05), cell(at[1] - 0.1)];
    cells.dedup();
    for pos in cells {
        if let Some(n) = standing(host, level, pos) {
            // A charge needs a fuse.
            if !TRAPS[n].1.is_charge() {
                go_off(host, level, pos, player.uuid());
                return Snag::WentOff;
            }
        }
        let Some(block) = level.block(host, pos) else {
            continue;
        };
        let wire = KEYS
            .get()
            .and_then(|k| k.wires.iter().find(|(b, _)| *b == block));
        let Some((_, item)) = wire.filter(|_| pulled) else {
            continue;
        };
        if player.may_build(host) != Some(false) && put(host, level, pos, "minecraft:air") {
            let [x, y, z] = middle(pos);
            let _ = level.spawn_item(host, x, y + 0.2, z, ItemStack::of(*item), 10);
            return Snag::Tore;
        }
    }
    Snag::Nothing
}

/// A bullet ended here: it sets off a mine or charge that it hit.
pub fn shot(host: &mut dyn ServerHost, level: LevelRef, end: V3, by: u128) {
    let pos = [end[0], end[1] + 0.05, end[2]].map(|v| v.floor() as i32);
    let kind = standing(host, level, pos).map(|n| TRAPS[n].1);
    if kind.is_some_and(|k| k.is_mine() || k.is_charge()) && rules::hits(end, pos) {
        go_off(host, level, pos, by);
    }
}

// ---------------------------------------------------------------- each tick

fn step(host: &mut dyn ServerHost, s: &Stepped) {
    let Some(level) = host.level(&s.dimension) else {
        return;
    };
    let Some(n) = standing(host, level, s.pos) else {
        return;
    };
    let kind = TRAPS[n].1;
    let (armed, by) = {
        let st = state();
        let laid = st.laid.get(&(level.dimension_id(), s.pos)).copied();
        let (at, by) = laid.unwrap_or_default();
        (at <= st.now, by)
    };
    let Some(who) = host.entity(s.entity as u32) else {
        return;
    };
    let wide = who.bounding_box(host).map_or(0.0, |[lo, hi]| hi[0] - lo[0]);
    let crowd = if kind == Kind::Heavy && s.living {
        let at = middle(s.pos);
        let low = at.map(|v| v - 2.0);
        let near = level.entities_in(host, low, at.map(|v| v + 2.0));
        let living = |e: &EntityRef| LivingRef::new(*e).health(host).is_some_and(|h| h > 0.0);
        near.unwrap_or_default()
            .iter()
            .filter(|e| living(e))
            .count()
    } else {
        1
    };
    let tonnes = vehicles::weight(host, who);
    let by_whom = Step {
        living: s.living,
        sneaks: s.sneaks,
        wide,
        crowd,
        tonnes,
    };
    if !armed || !kind.sets_off(by_whom) {
        return;
    }
    go_off(host, level, s.pos, by);
    if kind == Kind::BearTrap {
        sound(
            host,
            level,
            "minecraft:block.iron_trapdoor.close",
            middle(s.pos),
            1.2,
            0.6,
        );
        // Its teeth do nothing to a wheel.
        if tonnes == 0.0 {
            thrown::harm(host, who, "minecraft:generic", 5.0, by);
        }
    }
}

/// The game knows a car only by its driver, who sits in the middle of it. Its wheels go beside.
fn wheels(host: &mut dyn ServerHost) {
    if !vehicles::there() {
        return;
    }
    for player in host.players().server_players() {
        let who = player.entity();
        let (Some(level), Some([x, y, z])) = (player.level(host), who.position(host)) else {
            continue;
        };
        if vehicles::weight(host, who) == 0.0 {
            state().drove.remove(&player.uuid());
            continue;
        }
        let now = [x, y, z];
        let was = state().drove.insert(player.uuid(), now).unwrap_or(now);
        let mut cells = Vec::new();
        for [x, y, z] in rules::way(was, now) {
            for [a, b] in [[-1.0, -1.0], [-1.0, 1.0], [1.0, -1.0], [1.0, 1.0]] {
                let pos = [x + a * WHEEL, y + 0.1, z + b * WHEEL].map(|v| v.floor() as i32);
                if !cells.contains(&pos) {
                    cells.push(pos);
                }
            }
        }
        for pos in cells {
            let kind = standing(host, level, pos).map(|n| TRAPS[n].1);
            if kind.is_none_or(|k| k.is_charge()) {
                continue;
            }
            stepped().push(Stepped {
                dimension: level.dimension_id().to_string(),
                pos,
                entity: who.id() as i32,
                living: true,
                sneaks: false,
            });
        }
    }
}

/// The detector beeps for the one who holds it.
fn listen(host: &mut dyn ServerHost, player: PlayerRef, now: i64) {
    let Some(keys) = KEYS.get() else { return };
    let living = LivingRef::new(player.entity());
    let holds = |hand| {
        living
            .hand_item(host, hand)
            .is_some_and(|s| s.item() == keys.detector)
    };
    if !holds(Hand::Main) && !holds(Hand::Off) {
        return;
    }
    let (Some(level), Some(at)) = (player.level(host), player.entity().position(host)) else {
        return;
    };
    let feet = at.map(|v| v.floor() as i32);
    let mut nearest = f64::INFINITY;
    for x in -6..=6 {
        for y in -2..=1 {
            for z in -6..=6 {
                let pos = [feet[0] + x, feet[1] + y, feet[2] + z];
                let far = (0..3)
                    .map(|i| (middle(pos)[i] - at[i]).powi(2))
                    .sum::<f64>()
                    .sqrt();
                // The block is only read when it would matter.
                if far < nearest
                    && far <= rules::HEARD
                    && standing(host, level, pos).is_some_and(|n| TRAPS[n].1.is_mine())
                {
                    nearest = far;
                }
            }
        }
    }
    let Some(every) = rules::beeps(nearest) else {
        return;
    };
    {
        let mut st = state();
        let last = st.beeped.entry(player.uuid()).or_insert(i64::MIN / 2);
        if now - *last < every {
            return;
        }
        *last = now;
    }
    let pitch = (2.0 - nearest * 0.12) as f32;
    sound(
        host,
        level,
        "minecraft:block.note_block.bit",
        at,
        0.35,
        pitch,
    );
}

pub fn tick(host: &mut dyn ServerHost) {
    let (now, due, lit) = {
        let mut st = state();
        st.now += 1;
        let now = st.now;
        let due: Vec<Due> = st.due.extract_if(.., |d| d.at <= now).collect();
        st.lit.retain(|(_, _, until)| *until > now);
        if now % 200 == 0 {
            // Only what is still unarmed or has an owner here is worth knowing.
            st.laid.retain(|_, (at, by)| *at > now || *by != 0);
        }
        (now, due, st.lit.clone())
    };
    wheels(host);
    let all = std::mem::take(&mut *stepped());
    for s in &all {
        step(host, s);
    }
    let gone = std::mem::take(&mut *exploded());
    for (dimension, pos, kind) in gone {
        if let Some(level) = host.level(&dimension) {
            burst(host, level, pos, kind, 0);
        }
    }
    for d in due {
        match d.what {
            What::Trap => go_off(host, d.level, d.pos, d.by),
            What::Gone(kind) => burst(host, d.level, d.pos, kind, d.by),
            What::Burst(entity) => {
                let at = entity.position(host).unwrap_or(middle(d.pos));
                entity.discard(host);
                if let Some((damage, radius)) = Kind::Jumping.blast() {
                    thrown::blast(host, d.level, at, damage, radius, d.by);
                }
            }
        }
    }
    if let (Some(k), 0) = (KEYS.get(), now % 2) {
        for (level, pos, _) in lit {
            if standing(host, level, pos).is_some() {
                let at = [middle(pos)[0], middle(pos)[1] + 0.55, middle(pos)[2]];
                for (what, count) in [(k.smoke, 1), (k.spark, 1)] {
                    let what = ParticleOptions::simple(what);
                    level.send_particles(host, &what, None, at, [0.03; 3], 0.01, count);
                }
            }
        }
    }
    if now % 3 == 0 {
        for player in host.players().server_players() {
            listen(host, player, now);
        }
    }
}

pub fn logged_out(player: u128) {
    state().beeped.remove(&player);
}

/// The world closes. The next one must not get this one's fuses.
pub fn stop() {
    *state() = State::default();
    stepped().clear();
    exploded().clear();
}

pub fn register(r: &mut dyn Registrar) {
    let ours = |path: &str| format!("{ID}:{path}");
    let traps: Vec<BlockKey> = TRAPS.iter().map(|(id, _)| r.block_key(&ours(id))).collect();
    let items = TRAPS.iter().map(|(id, _)| r.item_key(&ours(id))).collect();
    let wires = [
        "barbed_wire",
        "wire_fence",
        "knife_rest",
        "concertina_wire",
        "low_wire",
    ];
    let wires = wires.map(|id| (r.block_key(&ours(id)), r.item_key(&ours(id))));
    let shut = r.block_key(&ours("bear_trap_shut"));
    let keys = Keys {
        shut,
        wires: wires.to_vec(),
        items,
        detector: r.item_key(&ours("mine_detector")),
        lighters: ["minecraft:flint_and_steel", "minecraft:fire_charge"].map(|i| r.item_key(i)),
        bell: r.item_key("minecraft:bell"),
        smoke: r.particle_key("minecraft:smoke"),
        spark: r.particle_key("minecraft:small_flame"),
        traps,
    };
    for ((_, kind), block) in TRAPS.iter().zip(&keys.traps) {
        r.block_part(*block, Trap(*kind));
    }
    r.block_part(keys.shut, Shut);
    let ids: Vec<String> = TRAPS
        .iter()
        .filter(|(id, _)| id.starts_with("trip_wire_"))
        .map(|(id, _)| ours(id))
        .collect();
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    let kind = r.block_entity_type("trip_wire").blocks(&ids).build();
    if let Err(e) = r.block_entity_part(&kind, Holds) {
        eprintln!("trenchline: trip wires hold nothing: {e:?}");
    }
    let cutters = r.item_key(&ours("wire_cutters"));
    r.item_part(cutters, Cutters);
    let machine = r.item_key(&ours("blasting_machine"));
    r.item_part(machine, Machine);
    let _ = KEYS.set(keys);
}
