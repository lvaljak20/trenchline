//! The Weapon Station and the Attachment Bench on the server: who may use one, and what it does.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};

use mod_api::item::item_stack::ItemStack;
use mod_api::{
    BlockEntityPart, BlockEntityRenderBoundingBoxEvent, BlockEntitySubmitEvent,
    BlockEntityUpdateTagEvent, BlockKey, BlockPart, BlockUpdateFlags, ClientHost, Compound, Hand,
    Host, HostBlockStates, InteractionResult, ItemKey, LevelRef, LevelWriteHost, LivingRef,
    NeighborChangedV2Event, PlayerRef, Registrar, ServerHost, SetPlacedByEvent, SoundSource, Tag,
    Text, UseWithoutItemEvent,
};

use crate::engine::craft;
use crate::engine::fit::fitted;
use crate::engine::powder::{GIVES, TAKES};
use crate::items::{self, Catalog};
use crate::net::{self, Craft, Fit, Open};
use crate::server::put;
use crate::{ID, base, client, powder};

/// Blocks from the eye to the middle of the bench, a little past a player's reach.
const REACH: f64 = 8.0;
/// The most one press of the button makes.
pub const MOST: u32 = 8;

/// How long the gun that the Weapon Station made last lies on it, in ticks.
const SHOWN: i64 = 1200;
/// The gun on the Attachment Bench is told of anew this often, and lies there a little longer.
const TOLD: i64 = 100;
/// Until when a bench shows what lies on it.
const UNTIL: &str = "until";
/// A bench that was placed with its other half.
const WHOLE: &str = "whole";
const END: &str = "bench_end";

type Pos = [i32; 3];

/// Someone at an Attachment Bench.
struct Working {
    level: LevelRef,
    pos: Pos,
    /// The gun that lies there, and when the clients were told.
    gun: Option<ItemStack>,
    told: i64,
    gone: bool,
}

#[derive(Default)]
struct State {
    working: HashMap<u128, Working>,
    /// Benches whose other half is gone.
    halves: Vec<(String, Pos)>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);
static END_KEY: OnceLock<BlockKey> = OnceLock::new();

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Whether this is the half of a bench that has none of its own model.
pub fn is_end(block: BlockKey) -> bool {
    END_KEY.get() == Some(&block)
}

/// From a bench to its other half, to the right of who stands before it.
fn aside(facing: &str) -> Pos {
    match facing {
        "east" => [0, 0, -1],
        "south" => [1, 0, 0],
        "west" => [0, 0, 1],
        _ => [-1, 0, 0],
    }
}

fn moved(pos: Pos, by: Pos, times: i32) -> Pos {
    std::array::from_fn(|i| pos[i] + by[i] * times)
}

fn is_bench(id: &str) -> bool {
    matches!(
        id,
        "trenchline:weapon_station" | "trenchline:attachment_bench"
    )
}

/// One of the `net::OPEN_` numbers.
struct Bench(u8);

/// The other half: it only stands there, and passes clicks on.
struct End;

#[mod_api::horizon_part]
impl BlockPart for End {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        let facing = level.block_property(host, event.click.pos, "facing")?;
        let pos = moved(event.click.pos, aside(&facing), -1);
        let (block, c) = (level.block(host, pos)?, items::catalog()?);
        let kind = match block {
            b if b == c.station => net::OPEN_STATION,
            b if b == c.bench => net::OPEN_BENCH,
            _ => return None,
        };
        open(host, player, level, pos, kind);
        Some(InteractionResult::Success)
    }

    fn neighbor_changed_v2(
        &self,
        host: &mut dyn LevelWriteHost,
        event: &mut NeighborChangedV2Event,
    ) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let facing = host
            .state_property(event.state, "facing")
            .unwrap_or("north")
            .to_owned();
        let bench = host.block_state(moved(pos, aside(&facing), -1));
        let stands = bench.is_some_and(|b| {
            host.state_block(b).is_some_and(is_bench)
                && host.state_property(b, "facing") == Some(&facing)
        });
        if !stands {
            host.remove_block(pos, false);
        }
    }
}

/// What lies on a bench, if it still does.
pub fn shown(host: &dyn Host, data: &Compound, now: i64) -> Option<ItemStack> {
    match data.get(&UNTIL.into()) {
        Some(Tag::Long(until)) if *until > now => base::held(host, data, 1).pop()?,
        _ => None,
    }
}

fn show(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, gun: Option<ItemStack>, until: i64) {
    let mut data = base::holding(host, &[gun]);
    data.insert(UNTIL.into(), Tag::Long(until));
    if let Some(entity) = host.block_entity(level, pos) {
        let _ = entity.merge_data(host, data);
    }
}

fn open(host: &mut dyn ServerHost, player: PlayerRef, level: LevelRef, pos: Pos, kind: u8) {
    let Some(ch) = net::channels() else { return };
    let _ = ch.open.send(
        host,
        player,
        &Open {
            at: pos.into(),
            kind,
        },
    );
    if kind == net::OPEN_BENCH {
        let working = Working {
            level,
            pos,
            gun: None,
            told: 0,
            gone: false,
        };
        state().working.insert(player.uuid(), working);
    }
}

/// What the game asks of a bench by the type of its block entity.
struct Tells;

#[mod_api::horizon_part]
impl BlockPart for Tells {}

#[mod_api::horizon_part]
impl BlockEntityPart for Tells {
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        Some(event.entity.nbt.clone())
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Bench {
    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        client::base::bench(host, event, self.0 == net::OPEN_BENCH);
    }

    fn block_entity_render_bounding_box(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityRenderBoundingBoxEvent<'_>,
    ) {
        *event.bounds = [-1.5, 0.0, -1.5, 2.5, 2.0, 2.5];
    }
}

/// Once a tick: what the guns' owners do with them shows on the benches.
pub fn tick(host: &mut dyn ServerHost) {
    let halves = std::mem::take(&mut state().halves);
    for (dimension, pos) in halves {
        let Some(level) = host.level(&dimension) else {
            continue;
        };
        let bench = level.block(host, pos);
        if items::catalog().is_some_and(|c| bench == Some(c.station) || bench == Some(c.bench)) {
            let _ = level.destroy_block(host, pos, true, None, false);
        }
    }
    let working = std::mem::take(&mut state().working);
    let mut still = HashMap::new();
    for (uuid, mut w) in working {
        let player = host.player(uuid);
        let there = player.filter(|p| !w.gone && at_bench(host, *p, w.pos, net::OPEN_BENCH));
        let Some(player) = there else {
            show(host, w.level, w.pos, None, 0);
            continue;
        };
        let now = w.level.game_time(host).unwrap_or(0);
        let hand = LivingRef::new(player.entity()).hand_item(host, Hand::Main);
        let gun = hand.filter(|s| items::gun(s).is_some());
        if gun != w.gun || (gun.is_some() && now - w.told >= TOLD) {
            show(host, w.level, w.pos, gun.clone(), now + 2 * TOLD);
            (w.gun, w.told) = (gun, now);
        }
        still.insert(uuid, w);
    }
    let mut st = state();
    for (uuid, w) in still {
        st.working.entry(uuid).or_insert(w);
    }
}

/// The player closed the bench's screen.
pub fn left(player: PlayerRef, at: Pos) {
    let player = player.uuid();
    let here = state().working.get(&player).is_some_and(|w| w.pos == at);
    if here {
        left_by(player);
    }
}

pub fn left_by(player: u128) {
    // The next tick takes the gun off it.
    if let Some(w) = state().working.get_mut(&player) {
        w.gone = true;
    }
}

pub fn stop() {
    *state() = State::default();
}

#[mod_api::horizon_part]
impl BlockPart for Bench {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        open(host, player, level, event.click.pos, self.0);
        Some(InteractionResult::Success)
    }

    /// The other half goes beside it. Where there is no room for that, the bench comes back.
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let (level, pos) = (event.level, event.pos);
        let Some(facing) = level.block_property(host, pos, "facing") else {
            return;
        };
        let beside = moved(pos, aside(&facing), 1);
        let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
        let there = level.block_state(host, beside);
        let room = there.and_then(|s| host.block_states().replaceable(s));
        if room == Some(true)
            && let Some(end) = host.block_state_id(&format!("{ID}:{END}[facing={facing}]"))
            && level.set_block(host, beside, end, flags) == Ok(true)
        {
            if let Some(entity) = host.block_entity(level, pos) {
                let _ = entity.merge_data(host, Compound::from([(WHOLE.into(), Tag::Byte(1))]));
            }
            return;
        }
        let players = level.online_players(host).unwrap_or_default();
        let by = players
            .into_iter()
            .find(|p| Some(p.entity()) == event.placer);
        let creative = by.is_some_and(|p| p.is_creative(host) == Some(true));
        let _ = level.destroy_block(host, pos, !creative, None, false);
        if let Some(by) = by {
            let line = Text::translate(format!("message.{ID}.bench_room"), Vec::new());
            let _ = by.action_bar(host, line);
        }
    }

    /// Without its other half it falls apart. One from before there were halves stays.
    fn neighbor_changed_v2(
        &self,
        host: &mut dyn LevelWriteHost,
        event: &mut NeighborChangedV2Event,
    ) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let data = host.block_entity_data_at(pos);
        if data.is_none_or(|d| !d.contains_key(&WHOLE.into())) {
            return;
        }
        let facing = host
            .state_property(event.state, "facing")
            .unwrap_or("north");
        let beside = host.block_state(moved(pos, aside(facing), 1));
        let id = beside.and_then(|s| host.state_block(s));
        if id != Some("trenchline:bench_end") {
            state()
                .halves
                .push((event.dimension.key().to_string(), pos));
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    let end = r.block_key(&format!("{ID}:{END}"));
    r.block_part(end, End);
    let _ = END_KEY.set(end);
    let ids = ["weapon_station", "attachment_bench"];
    let kind = r.block_entity_type("bench").blocks(&ids).build();
    if let Err(e) = r.block_entity_part(&kind, Tells) {
        eprintln!("trenchline: the benches will show nothing: {e:?}");
    }
    if let Some(c) = items::catalog() {
        for (block, kind) in [(c.station, net::OPEN_STATION), (c.bench, net::OPEN_BENCH)] {
            r.block_part(block, Bench(kind));
            r.block_entity_part_on_block(block, Bench(kind));
        }
    }
}

/// Whether the player stands at such a bench and may use it.
pub fn at_bench(host: &dyn ServerHost, player: PlayerRef, pos: [i32; 3], kind: u8) -> bool {
    let entity = player.entity();
    let alive = LivingRef::new(entity).health(host).is_some_and(|h| h > 0.0);
    if !alive || player.is_spectator(host) == Some(true) {
        return false;
    }
    let (Some(eye), Some(level)) = (entity.eye_position(host), player.level(host)) else {
        return false;
    };
    let far: f64 = (0..3)
        .map(|i| (eye[i] - f64::from(pos[i]) - 0.5).powi(2))
        .sum();
    // Far away is asked first: it also keeps a client from reading blocks it cannot see.
    far <= REACH * REACH
        && items::catalog().is_some_and(|c| {
            let block = level.block(host, pos);
            match kind {
                net::OPEN_BENCH => block == Some(c.bench),
                net::OPEN_PRESS => block.is_some_and(powder::is_press),
                _ => block == Some(c.station),
            }
        })
}

pub fn carried(host: &dyn ServerHost, player: PlayerRef, items: &[ItemKey]) -> u32 {
    let slots = player.inventory_slots(host).unwrap_or_default();
    let ours = slots.iter().filter(|(_, s)| items.contains(&s.item()));
    ours.map(|(_, s)| s.count()).sum()
}

/// Takes `count` of `items` from the player. False, with some perhaps taken, if a slot refuses.
pub fn take(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    items: &[ItemKey],
    mut count: u32,
) -> bool {
    for (slot, stack) in player.inventory_slots(host).unwrap_or_default() {
        if count == 0 {
            break;
        }
        if items.contains(&stack.item()) {
            let n = stack.count().min(count);
            if !put(host, player, slot, stack.shrink(n)) {
                return false;
            }
            count -= n;
        }
    }
    count == 0
}

pub fn give(host: &mut dyn ServerHost, player: PlayerRef, item: ItemKey, count: u32, most: u32) {
    for stack in items::stacks(item, count, most) {
        if let Err(e) = player.give_stack(host, stack) {
            eprintln!("trenchline: could not give an item: {e:?}");
        }
    }
}

pub fn sound(host: &mut dyn ServerHost, player: PlayerRef, name: &str) {
    if let (Some(level), Some(at)) = (player.level(host), player.entity().eye_position(host)) {
        level.play_sound_except(host, name, at, SoundSource::Blocks, 0.7, 1.0, None);
    }
}

pub fn craft(host: &mut dyn ServerHost, player: PlayerRef, ask: &Craft) {
    let Some(making) = items::catalog().and_then(|c| c.makings.get(usize::from(ask.recipe))) else {
        return;
    };
    let at = ask.at.into();
    // The press takes and gives more at a time.
    let press = powder::pressed(making) && at_bench(host, player, at, net::OPEN_PRESS);
    if !press && !at_bench(host, player, at, net::OPEN_STATION) {
        return;
    }
    let (takes, gives) = if press { (TAKES, GIVES) } else { (1, 1) };
    let recipe = making.recipe;
    let mut times = u32::from(ask.times).min(MOST);
    if player.is_creative(host) != Some(true) {
        let have: Vec<u32> = making
            .cost
            .iter()
            .map(|items| carried(host, player, items) / takes)
            .collect();
        times = craft::times(recipe.cost, &have, times);
        for (items, cost) in making.cost.iter().zip(recipe.cost) {
            if times > 0 && !take(host, player, items, cost.count * takes * times) {
                return;
            }
        }
    }
    if times == 0 {
        return;
    }
    let gun = items::catalog().is_some_and(|c| c.guns.iter().any(|g| g.item == making.result));
    let most = if gun { 1 } else { 16 };
    let count = recipe.count * gives * times;
    if press {
        give(host, player, making.result, count, 16);
        if let Some(level) = player.level(host) {
            powder::struck(host, level, at, making);
        }
        return;
    }
    give(host, player, making.result, count, most);
    if gun && let Some(level) = player.level(host) {
        let until = level.game_time(host).unwrap_or(0) + SHOWN;
        show(host, level, at, Some(ItemStack::of(making.result)), until);
    }
    sound(host, player, "minecraft:block.smithing_table.use");
}

pub fn fit(host: &mut dyn ServerHost, player: PlayerRef, ask: &Fit) {
    let Some(Catalog { guns, parts, .. }) = items::catalog() else {
        return;
    };
    let Some(part) = parts.get(usize::from(ask.part)) else {
        return;
    };
    if !at_bench(host, player, ask.at.into(), net::OPEN_BENCH)
        || player.selected_slot(host) != Some(ask.slot.into())
    {
        return;
    }
    let Some(mut stack) = LivingRef::new(player.entity()).hand_item(host, Hand::Main) else {
        return;
    };
    let Some(gun) = guns.iter().find(|g| g.item == stack.item()) else {
        return;
    };
    let stack_was = stack.clone();
    let mut on = items::attachments(&stack);
    let fitted_now = on.iter().any(|a| a.id == part.spec.id);
    if fitted_now == ask.on || !part.spec.goes_on(gun.base) {
        return;
    }
    let creative = player.is_creative(host) == Some(true);
    if ask.on && !creative && !take(host, player, &[part.item], 1) {
        return;
    }
    // What was in the slot comes off, and rounds that no longer fit come out.
    let off: Vec<_> = on.extract_if(.., |a| a.slot == part.spec.slot).collect();
    let before = items::rounds(&stack, &fitted(gun.base, off.iter().chain(&on).copied()));
    if ask.on {
        on.push(part.spec);
    }
    let after = before.min(fitted(gun.base, on.iter().copied()).magazine);
    items::set_attachments(&mut stack, &on);
    items::set_rounds(&mut stack, after);
    if !put(host, player, ask.slot.into(), Some(stack)) {
        if ask.on && !creative {
            give(host, player, part.item, 1, 1);
        }
        return;
    }
    if !creative {
        for old in off {
            if let Some(p) = parts.iter().find(|p| p.spec.id == old.id) {
                give(host, player, p.item, 1, 1);
            }
        }
        let load = items::fitted(&stack_was).map_or(Default::default(), |(_, s)| s.load);
        if let Some(rounds) = gun.rounds_of(load) {
            give(host, player, rounds, before - after, 64);
        }
    }
    sound(host, player, "minecraft:item.armor.equip_iron");
}
