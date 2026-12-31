//! The engineer's work: a Digging Spade that digs a piece of trench or tunnel, wire off a roll,
//! bridges over trenches, props that hold tunnels up, and a Geophone that hears what is below.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};

use mod_api::{
    BlockKey, BlockPart, BlockState, BlockUpdateFlags, EntityRef, Hand, Host, HostBlockStates,
    HostSide, InteractionResult, ItemKey, ItemPart, LevelHost, LevelRef, LivingRef, PlayerRef,
    Registrar, ServerHost, SoundSource, StateForPlacementEvent, Text, UseItemEvent, UseItemOnEvent,
    UseOnEvent, UseWithoutItemEvent,
};

use crate::engine::ballistics::{Rng, V3};
use crate::engine::crater::Cell;
use crate::engine::sapper::{self as rules, Ground, HOLDS};
use crate::{ID, bench, radio, stealth, torpedo};

/// How far a Geophone hears, in blocks, how long digging is heard, in ticks, and how often it says.
const HEARS: f64 = 40.0;
/// Ticks between two blocks of a trench, and how far from it one may walk meanwhile.
const DIGS: i64 = 2;
const FOLLOWS: f64 = 8.0;
const ECHOES: i64 = 100;
const SAYS: i64 = 15;
/// How long one listens, in ticks, and what moves less than this meanwhile makes no noise.
const LISTENS: i64 = 10;
const STEPS: f64 = 0.35;
/// How weak a blast may be that brings earth down, and how far one reaches for its power.
const SHAKES: f64 = 2.5;
const REACHES: f64 = 1.5;
const FARTHEST: f64 = 9.0;
/// How deep under a blast a tunnel is felt.
const DEPTH: i32 = 16;
/// The most blocks that come down at once, and the most over one place.
const FALLEN: usize = 90;
/// How far along the wire that lies there a roll goes on.
const FOLLOWED: usize = 32;
const SLAB: i32 = 3;
/// The wires on a new roll, as weapons/kit.json has it.
const ROLL: u32 = 64;

struct Keys {
    spade: ItemKey,
    wire_roll: ItemKey,
    wire: BlockKey,
    deck: BlockKey,
    deck_item: ItemKey,
    prop: BlockKey,
    prop_item: ItemKey,
}

static KEYS: OnceLock<Keys> = OnceLock::new();

/// A piece of trench that a player digs, block by block.
struct Job {
    player: PlayerRef,
    level: LevelRef,
    /// The next one last.
    cells: Vec<Cell>,
}

/// A player listens: where all was that could walk below when they began.
struct Listening {
    player: PlayerRef,
    level: LevelRef,
    before: Vec<(EntityRef, V3)>,
    until: i64,
}

struct State {
    now: i64,
    /// Where somebody dug, who, and when.
    digs: Vec<(LevelRef, Cell, u128, i64)>,
    /// What spades are at.
    jobs: Vec<Job>,
    listening: Vec<Listening>,
    /// When each player last listened.
    heard: HashMap<u128, i64>,
    rng: Rng,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(|| {
    Mutex::new(State {
        now: 0,
        digs: Vec::new(),
        jobs: Vec::new(),
        listening: Vec::new(),
        heard: HashMap::new(),
        rng: Rng::new(0x5A9),
    })
});

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

fn told() -> BlockUpdateFlags {
    BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS
}

fn say(host: &mut dyn ServerHost, player: PlayerRef, key: &str, with: Vec<Text>) {
    let _ = player.action_bar(host, Text::translate(format!("message.{ID}.{key}"), with));
}

/// Something can be put there.
fn open(host: &dyn Host, level: LevelRef, cell: Cell) -> bool {
    let now = level.block_state(host, cell);
    now.is_some_and(|s| host.block_states().replaceable(s) == Some(true))
}

fn earth(host: &dyn Host, level: LevelRef, cell: Cell) -> bool {
    let block = level.block(host, cell);
    block.is_some_and(|b| host.block_in_tag(b, "minecraft:mineable/shovel") == Some(true))
}

/// What the thing in hand would do where the player points: a spade digs, a roll lays wire, and
/// decks go over a gap. The client draws it before, and the server does it.
pub fn plan(
    host: &dyn Host,
    player: PlayerRef,
    item: ItemKey,
    aimed: Option<(Cell, [i32; 3])>,
) -> Option<Vec<Cell>> {
    if torpedo::is(item) {
        return torpedo::shown(host, player, aimed?);
    }
    let keys = KEYS.get()?;
    let level = player.level(host)?;
    let e = player.entity();
    let ([yaw, _], feet) = (e.rotation(host)?, e.position(host)?);
    let to = rules::facing(f64::from(yaw));
    if item == keys.deck_item {
        let free = |c: Cell| open(host, level, c);
        // From the edge that one looks at, or, for who looks into the gap, from under the feet.
        let edge = aimed.and_then(|(at, face)| {
            let to = if face[1] == 0 { [face[0], face[2]] } else { to };
            rules::span(at, to, free)
        });
        let under = feet.map(|v| (v - 0.2).floor() as i32);
        return edge
            .filter(|_| aimed.is_some_and(|(at, _)| at[1] >= under[1]))
            .or_else(|| rules::span(under, to, free));
    }
    let (at, face) = aimed?;
    if item == keys.prop_item {
        let from = std::array::from_fn(|i| at[i] + face[i]);
        let from = if open(host, level, at) { at } else { from };
        return rules::column(from, |c| open(host, level, c));
    }
    if item == keys.spade {
        // From below it is no trench.
        if face[1] < 0 || !earth(host, level, at) {
            return None;
        }
        // Against a face it goes the way of that face, however one stands.
        let to = if face[1] > 0 {
            to
        } else {
            [-face[0], -face[2]]
        };
        let mut top = at;
        while top[1] < at[1] + 3 && !open(host, level, top) {
            top[1] += 1;
        }
        let sky = level.can_see_sky(host, top) == Some(true);
        let feet = (feet[1] + 0.2).floor() as i32;
        let mut cells = rules::trench(at, face[1] > 0, feet, to, sky);
        cells.retain(|c| earth(host, level, *c));
        return Some(cells);
    }
    if item == keys.wire_roll {
        let from = std::array::from_fn(|i| at[i] + face[i]);
        let mut from = if open(host, level, at) { at } else { from };
        // Used on wire it goes on from the wire's end.
        if level.block(host, at) == Some(keys.wire) {
            from = at;
            for _ in 0..FOLLOWED {
                let next = [0, 1, -1].map(|up| [from[0] + to[0], from[1] + up, from[2] + to[1]]);
                let wire = |c: &Cell| level.block(host, *c) == Some(keys.wire);
                match next.into_iter().find(wire) {
                    Some(c) => from = c,
                    None => break,
                }
            }
            from = [from[0] + to[0], from[1], from[2] + to[1]];
        }
        // Wire is no ground for wire.
        let free = |c: Cell| open(host, level, c) && level.block(host, c) != Some(keys.wire);
        let solid =
            |c: Cell| !open(host, level, c) && level.block(host, c).is_some_and(|b| b != keys.wire);
        return Some(rules::run(from, to, rules::RUN, free, solid));
    }
    None
}

/// Whether the thing in hand has a plan that is worth to be seen.
pub fn plans(item: ItemKey) -> bool {
    KEYS.get()
        .is_some_and(|k| [k.spade, k.wire_roll, k.deck_item, k.prop_item].contains(&item))
        || torpedo::is(item)
}

fn sound(host: &mut dyn ServerHost, level: LevelRef, name: &str, at: Cell, pitch: f32) {
    let at = at.map(|v| f64::from(v) + 0.5);
    level.play_sound(host, name, at, SoundSource::Blocks, 1.0, pitch);
}

struct Spade;

#[mod_api::horizon_part]
impl ItemPart for Spade {
    /// One use digs the whole piece. While sneaking it makes a path, as any shovel does.
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let keys = KEYS.get()?;
        let sneaks = |host: &dyn Host| {
            let player = host.player(event.player);
            player.and_then(|p| p.entity().is_shift_key_down(host)) == Some(true)
        };
        let host = match host {
            HostSide::Server(host) => host,
            HostSide::Client(host) => {
                let player = host.player(event.player)?;
                let cells = plan(host, player, keys.spade, Some((event.pos, event.face)));
                let digs = !sneaks(host) && cells.is_some();
                return digs.then_some(InteractionResult::Success);
            }
        };
        if sneaks(host) {
            return None;
        }
        let player = host.player(event.player)?;
        if state().jobs.iter().any(|j| j.player == player) {
            return Some(InteractionResult::Consume);
        }
        let level = player.level(host)?;
        let mut cells = plan(host, player, keys.spade, Some((event.pos, event.face)))?;
        cells.reverse();
        state().jobs.push(Job {
            player,
            level,
            cells,
        });
        Some(InteractionResult::Success)
    }
}

/// The next block of each piece that is dug. It ends when the spade is put away or the player
/// leaves.
fn dig(host: &mut dyn ServerHost, spade: ItemKey) {
    let jobs = std::mem::take(&mut state().jobs);
    let mut still = Vec::new();
    for mut job in jobs {
        let e = job.player.entity();
        let near = |at: V3, c: Cell| {
            let far = (0..3).map(|i| (at[i] - f64::from(c[i]) - 0.5).powi(2));
            far.sum::<f64>() <= FOLLOWS * FOLLOWS
        };
        let Some(cell) = job.cells.pop() else {
            continue;
        };
        let holds = held_plan(host, job.player) == Some(spade);
        let here = job.player.level(host) == Some(job.level);
        if !holds || !here || !e.position(host).is_some_and(|at| near(at, cell)) {
            continue;
        }
        // It is the player's own break: with its drops, its wear, and what protects the land.
        if earth(host, job.level, cell) {
            let _ = job.player.destroy_block(host, cell, true);
        }
        still.push(job);
    }
    let mut st = state();
    still.append(&mut st.jobs);
    st.jobs = still;
}

struct WireRoll;

#[mod_api::horizon_part]
impl ItemPart for WireRoll {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let keys = KEYS.get()?;
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        let player = host.player(event.player)?;
        let level = player.level(host)?;
        if player.may_build(host) == Some(false) {
            return Some(InteractionResult::Fail);
        }
        let left = ROLL.saturating_sub(event.stack.damage());
        let mut cells = plan(host, player, keys.wire_roll, Some((event.pos, event.face)))?;
        if player.is_creative(host) != Some(true) {
            cells.truncate(left.max(1) as usize);
        }
        let wire = host.block_state_id(&format!("{ID}:barbed_wire"))?;
        let mut laid = 0;
        for cell in &cells {
            laid += i32::from(level.set_block(host, *cell, wire, told()) == Ok(true));
        }
        if laid == 0 {
            return Some(InteractionResult::Fail);
        }
        if let Ok(worn) = event.stack.hurt_and_break(host, level, laid, Some(player)) {
            let living = LivingRef::new(player.entity());
            let _ = living.set_hand_item(host, event.hand, worn);
        }
        sound(host, level, "minecraft:block.chain.place", cells[0], 0.8);
        Some(InteractionResult::Success)
    }
}

struct Deck;

#[mod_api::horizon_part]
impl BlockPart for Deck {
    /// Sneaking with an empty hand, one takes the whole bridge up again.
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let keys = KEYS.get()?;
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        let sneaks = player.entity().is_shift_key_down(host) == Some(true);
        if !sneaks || player.may_build(host) == Some(false) {
            return None;
        }
        let mut all = vec![event.click.pos];
        let mut next = 0;
        while next < all.len() && all.len() < 64 {
            let [x, y, z] = all[next];
            next += 1;
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let c = [x + dx, y, z + dz];
                if !all.contains(&c) && level.block(host, c) == Some(keys.deck) {
                    all.push(c);
                }
            }
        }
        let air = host.block_state_id("minecraft:air")?;
        let mut taken = 0;
        for c in &all {
            taken += u32::from(level.set_block(host, *c, air, told()) == Ok(true));
        }
        if player.is_creative(host) != Some(true) {
            bench::give(host, player, keys.deck_item, taken, 64);
        }
        sound(host, level, "minecraft:block.wood.break", all[0], 0.9);
        Some(InteractionResult::Success)
    }
}

struct DeckItem;

fn lay_bridge(
    host: &mut dyn ServerHost,
    player_id: u128,
    aimed: Option<(Cell, [i32; 3])>,
) -> Option<InteractionResult> {
    let player = host.player(player_id)?;
    let keys = KEYS.get()?;
    let level = player.level(host)?;
    let looks = rules::facing(f64::from(player.entity().rotation(host)?[0]));
    if player.may_build(host) == Some(false) {
        return Some(InteractionResult::Fail);
    }
    let Some(cells) = plan(host, player, keys.deck_item, aimed) else {
        let most = Text::literal(rules::SPAN.to_string());
        say(host, player, "bridge_far", vec![most]);
        return Some(InteractionResult::Fail);
    };
    let free = player.is_creative(host) == Some(true);
    let needs = cells.len() as u32;
    if !free && bench::carried(host, player, &[keys.deck_item]) < needs {
        let needs = Text::literal(needs.to_string());
        say(host, player, "bridge_needs", vec![needs]);
        return Some(InteractionResult::Fail);
    }
    let along = match cells.get(..2) {
        Some([a, b]) if a[0] != b[0] => "east",
        Some(_) => "north",
        None if looks[0] != 0 => "east",
        None => "north",
    };
    let deck = host.block_state_id(&format!("{ID}:bridge_deck[facing={along}]"))?;
    let mut laid = 0;
    for c in &cells {
        laid += u32::from(level.set_block(host, *c, deck, told()) == Ok(true));
    }
    if !free && laid > 0 {
        bench::take(host, player, &[keys.deck_item], laid);
    }
    sound(host, level, "minecraft:block.wood.place", cells[0], 0.8);
    Some(InteractionResult::Success)
}

#[mod_api::horizon_part]
impl ItemPart for DeckItem {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        lay_bridge(host, event.player, Some((event.pos, event.face)))
    }

    /// The other side may be out of reach.
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        lay_bridge(host, event.player, None)
    }
}

/// Posts, and on them a beam under the earth.
struct Prop;

struct PropItem;

#[mod_api::horizon_part]
impl ItemPart for PropItem {
    /// Under a roof one use sets props all the way up to it. In the open one prop is placed, as
    /// any block.
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let keys = KEYS.get()?;
        let aimed = Some((event.pos, event.face));
        let host = match host {
            HostSide::Server(host) => host,
            HostSide::Client(host) => {
                let player = host.player(event.player)?;
                plan(host, player, keys.prop_item, aimed)?;
                return Some(InteractionResult::Success);
            }
        };
        let player = host.player(event.player)?;
        let level = player.level(host)?;
        let cells = plan(host, player, keys.prop_item, aimed)?;
        if player.may_build(host) == Some(false) {
            return Some(InteractionResult::Fail);
        }
        let free = player.is_creative(host) == Some(true);
        let needs = cells.len() as u32;
        if !free && bench::carried(host, player, &[keys.prop_item]) < needs {
            say(
                host,
                player,
                "prop_needs",
                vec![Text::literal(needs.to_string())],
            );
            return Some(InteractionResult::Fail);
        }
        // One walks on between the posts.
        let looks = rules::facing(f64::from(player.entity().rotation(host)?[0]));
        let facing = if looks[0] != 0 { "east" } else { "north" };
        let mut set = 0;
        for (n, cell) in cells.iter().enumerate() {
            let part = part(n + 1 == cells.len());
            let name = format!("{ID}:tunnel_prop[facing={facing},part={part}]");
            let state = host.block_state_id(&name)?;
            set += u32::from(level.set_block(host, *cell, state, told()) == Ok(true));
        }
        if !free && set > 0 {
            bench::take(host, player, &[keys.prop_item], set);
        }
        sound(host, level, "minecraft:block.wood.place", cells[0], 0.9);
        Some(InteractionResult::Success)
    }
}

/// Which part of a prop stands there: a beam if there is something over it.
fn part(over: bool) -> &'static str {
    if over { "beam" } else { "posts" }
}

#[mod_api::horizon_part]
impl BlockPart for Prop {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let at = event.context.pos;
        let over = level.block_state([at.x, at.y + 1, at.z]);
        let states = level.block_states();
        let over = over.is_some_and(|s| states.replaceable(s) == Some(false));
        let state = event.state.with(&states, "part", part(over)).ok()?;
        Some(Some(state))
    }

    /// A prop used on a prop goes on top of it.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let keys = KEYS.get()?;
        let click = event.click;
        let held = click.stack.filter(|s| s.item() == keys.prop_item)?;
        let player = host.player(click.player)?;
        let level = player.level(host)?;
        if player.may_build(host) == Some(false) {
            return None;
        }
        let facing = level.block_property(host, click.pos, "facing")?;
        let mut at = click.pos;
        while level.block(host, at) == Some(keys.prop) {
            at[1] += 1;
        }
        if at[1] - click.pos[1] > 4 || !open(host, level, at) {
            return None;
        }
        let over = !open(host, level, [at[0], at[1] + 1, at[2]]);
        let part = part(over);
        let state = host.block_state_id(&format!("{ID}:tunnel_prop[facing={facing},part={part}]"));
        if level.set_block(host, at, state?, told()) != Ok(true) {
            return None;
        }
        if player.is_creative(host) != Some(true) {
            let living = LivingRef::new(player.entity());
            let _ = living.set_hand_item(host, click.hand, held.clone().shrink(1));
        }
        sound(host, level, "minecraft:block.wood.place", at, 0.9);
        Some(InteractionResult::Success)
    }
}

/// A blast shakes the ground: earth over a hollow comes down where no prop holds it.
pub fn shake(host: &mut dyn ServerHost, level: LevelRef, from: V3, power: f64) {
    let Some(keys) = KEYS.get() else { return };
    if power < SHAKES {
        return;
    }
    let reach = (power * REACHES).min(FARTHEST);
    let middle = from.map(|v| v.floor() as i32);
    let wide = reach.ceil() as i32;
    let mut roofs = Vec::new();
    {
        let host = &*host;
        let at = |c: Cell| {
            if open(host, level, c) {
                Ground::Open
            } else if earth(host, level, c) {
                Ground::Earth
            } else {
                Ground::Holds
            }
        };
        for dx in -wide..=wide {
            for dz in -wide..=wide {
                let far = f64::from(dx).hypot(f64::from(dz));
                let top = [middle[0] + dx, middle[1] + 3, middle[2] + dz];
                if far < reach
                    && let Some((low, thick)) = rules::roof(top, DEPTH + 3, at)
                {
                    roofs.push((far, low, thick));
                }
            }
        }
    }
    roofs.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut fallen = 0;
    let mut first = None;
    for (far, low, thick) in roofs {
        if fallen >= FALLEN {
            break;
        }
        let chance = state().rng.unit();
        if chance >= rules::falls(far, reach) || held(host, level, low, keys.prop) {
            continue;
        }
        for n in 0..thick.min(SLAB) {
            let c = [low[0], low[1] + n, low[2]];
            fallen += usize::from(drop_block(host, level, c));
        }
        first = first.or(Some(low));
    }
    if let Some(at) = first {
        for (name, pitch) in [
            ("minecraft:block.rooted_dirt.break", 0.5),
            ("minecraft:entity.generic.big_fall", 0.5),
            ("minecraft:block.gravel.fall", 0.6),
        ] {
            let at = at.map(|v| f64::from(v) + 0.5);
            level.play_sound(host, name, at, SoundSource::Blocks, 3.0, pitch);
        }
    }
}

/// Whether a prop near holds the earth at `low` up.
fn held(host: &dyn ServerHost, level: LevelRef, low: Cell, prop: BlockKey) -> bool {
    (-HOLDS..=HOLDS).any(|dx| {
        (-HOLDS..=HOLDS).any(|dz| {
            (-2..=0).any(|dy| {
                let c = [low[0] + dx, low[1] + dy, low[2] + dz];
                let over = [c[0], c[1] + 1, c[2]];
                let is = |c| level.block(host, c) == Some(prop);
                is(c) && !is(over) && !open(host, level, over)
            })
        })
    })
}

/// A block leaves its place and falls on whoever is below.
fn drop_block(host: &mut dyn ServerHost, level: LevelRef, cell: Cell) -> bool {
    let (Some(was), Some(air)) = (
        level.block_state(host, cell),
        host.block_state_id("minecraft:air"),
    ) else {
        return false;
    };
    if level.set_block(host, cell, air, told()) != Ok(true) {
        return false;
    }
    let at = [
        f64::from(cell[0]) + 0.5,
        f64::from(cell[1]),
        f64::from(cell[2]) + 0.5,
    ];
    let mut falling = mod_api::Falling::default();
    falling.drop_item = false;
    falling.hurts = true;
    let _ = host.spawn_falling_block(level.dimension_id(), was, at, [0.0; 3], falling);
    true
}

/// A player broke a block: a Geophone near hears it.
pub fn dug(level: LevelRef, pos: Cell, by: u128) {
    let mut st = state();
    let now = st.now;
    st.digs.retain(|(_, _, _, at)| now - at < ECHOES);
    if st.digs.len() < 256 {
        st.digs.push((level, pos, by, now));
    }
}

struct Geophone;

/// What could walk below, and where it is. Who sneaks is not heard, and what walks under the open
/// sky is no miner.
fn walkers(
    host: &dyn ServerHost,
    player: PlayerRef,
    level: LevelRef,
    me: V3,
) -> Vec<(EntityRef, V3)> {
    let (min, max) = (
        me.map(|v| v - HEARS),
        [me[0] + HEARS, me[1] - 2.0, me[2] + HEARS],
    );
    let all = level.entities_in(host, min, max).unwrap_or_default();
    all.into_iter()
        .filter(|e| *e != player.entity() && host.living(*e).is_some())
        .filter(|e| e.is_shift_key_down(host) != Some(true) && !stealth::is_quiet_entity(*e))
        .filter_map(|e| Some((e, e.position(host)?)))
        .filter(|(_, at)| level.can_see_sky(host, at.map(|v| v.floor() as i32)) != Some(true))
        .collect()
}

fn listen(host: &mut dyn ServerHost, player: PlayerRef) -> Option<InteractionResult> {
    let level = player.level(host)?;
    let me = player.entity().position(host)?;
    if player.entity().on_ground(host) == Some(false) {
        return Some(InteractionResult::Fail);
    }
    let last = state().heard.get(&player.uuid()).copied();
    let now = state().now;
    if last.is_some_and(|at| now - at < SAYS) {
        return Some(InteractionResult::Consume);
    }
    let before = walkers(host, player, level, me);
    let mut st = state();
    st.heard.insert(player.uuid(), now);
    st.listening.push(Listening {
        player,
        level,
        before,
        until: now + LISTENS,
    });
    Some(InteractionResult::Consume)
}

/// Says what was heard: the nearest that digs, or else the nearest that walks.
fn hear(host: &mut dyn ServerHost, l: &Listening) {
    let (player, level) = (l.player, l.level);
    let here = player.level(host) == Some(level);
    let Some(me) = player.entity().position(host).filter(|_| here) else {
        return;
    };
    let far = |a: &V3| (0..3).map(|i| (a[i] - me[i]).powi(2)).sum::<f64>().sqrt();
    let nearest = |all: Vec<V3>| {
        let below = all
            .into_iter()
            .filter(|a| a[1] < me[1] - 2.0 && far(a) <= HEARS);
        below.min_by(|a, b| far(a).total_cmp(&far(b)))
    };
    let digs: Vec<V3> = {
        let st = state();
        let ours = |(at, _, by, when): &&(LevelRef, Cell, u128, i64)| {
            *at == level && *by != player.uuid() && st.now - when < ECHOES
        };
        let all = st.digs.iter().filter(ours);
        all.map(|(_, c, _, _)| c.map(|v| f64::from(v) + 0.5))
            .collect()
    };
    let digs = nearest(digs);
    let digging = digs.is_some();
    let steps = || {
        let now = walkers(host, player, level, me);
        let moved = now.into_iter().filter(|(e, at)| {
            let was = l.before.iter().find(|(o, _)| o == e);
            was.is_some_and(|(_, was)| (at[0] - was[0]).hypot(at[2] - was[2]) > STEPS)
        });
        nearest(moved.map(|(_, at)| at).collect())
    };
    let Some(at) = digs.or_else(steps) else {
        return say(host, player, "geophone_quiet", Vec::new());
    };
    let d = [at[0] - me[0], at[2] - me[2]];
    let number = |v: f64| Text::literal(format!("{v:.0}"));
    let way = format!("compass.{ID}.{}", radio::compass(d));
    let with = vec![
        number(d[0].hypot(d[1])),
        Text::translate(way, Vec::new()),
        number(me[1] - at[1]),
    ];
    let (key, name) = if digging {
        ("geophone_digs", "minecraft:block.gravel.hit")
    } else {
        ("geophone_steps", "minecraft:entity.warden.heartbeat")
    };
    say(host, player, key, with);
    let loud = (1.1 - far(&at) / HEARS).clamp(0.15, 1.0) as f32;
    level.play_sound(host, name, me, SoundSource::Players, loud, 0.6);
}

#[mod_api::horizon_part]
impl ItemPart for Geophone {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Consume);
        };
        let player = host.player(event.player)?;
        listen(host, player)
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Consume);
        };
        let player = host.player(event.player)?;
        listen(host, player)
    }
}

/// What a player has in hand, if it plans.
pub fn held_plan(host: &dyn Host, player: PlayerRef) -> Option<ItemKey> {
    let stack = LivingRef::new(player.entity()).hand_item(host, Hand::Main)?;
    Some(stack.item()).filter(|i| plans(*i))
}

pub fn tick(host: &mut dyn ServerHost) {
    let now = {
        let mut st = state();
        st.now += 1;
        st.now
    };
    if now % DIGS == 0
        && let Some(keys) = KEYS.get()
    {
        dig(host, keys.spade);
    }
    let done: Vec<Listening> = {
        let mut st = state();
        let all = std::mem::take(&mut st.listening);
        let (done, still) = all.into_iter().partition(|l| l.until <= now);
        st.listening = still;
        done
    };
    for l in done {
        hear(host, &l);
    }
}

pub fn stop() {
    let mut st = state();
    st.digs.clear();
    st.jobs.clear();
    st.listening.clear();
    st.heard.clear();
}

pub fn register(r: &mut dyn Registrar) {
    let ours = |name: &str| format!("{ID}:{name}");
    let keys = Keys {
        spade: r.item_key(&ours("digging_spade")),
        wire_roll: r.item_key(&ours("wire_roll")),
        wire: r.block_key(&ours("barbed_wire")),
        deck: r.block_key(&ours("bridge_deck")),
        deck_item: r.item_key(&ours("bridge_deck")),
        prop: r.block_key(&ours("tunnel_prop")),
        prop_item: r.item_key(&ours("tunnel_prop")),
    };
    r.item_part(keys.spade, Spade);
    r.item_part(keys.wire_roll, WireRoll);
    r.item_part(keys.deck_item, DeckItem);
    r.item_part(keys.prop_item, PropItem);
    let geophone = r.item_key(&ours("geophone"));
    r.item_part(geophone, Geophone);
    r.block_part(keys.deck, Deck);
    r.block_part(keys.prop, Prop);
    let _ = KEYS.set(keys);
}
