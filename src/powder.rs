//! Where gunpowder and shells come from: the Nitre Bed that grows saltpetre, the Powder Mill that
//! grinds it with charcoal and sulfur, and the Shell Press that makes ammunition in bulk.
//!
//! What lies in them is in real slots that the game keeps, so hoppers fill and empty them. What
//! they are at is in their block entity: the client draws them from it (`client::powder`).

use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};

use mod_api::item::item_stack::ItemStack;
use mod_api::{
    BlockEntityPart, BlockEntityRenderBoundingBoxEvent, BlockEntitySubmitEvent,
    BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent, BlockEntityUpdateTagEvent,
    BlockKey, BlockPart, BlockUpdateFlags, CanPlaceItemEvent, ClientHost, Compound, Hand, Host,
    HostTransaction, InteractionResult, ItemKey, ItemPlace, ItemResource, LevelRef, LivingRef,
    ModContainer, OnBlockExplodedEvent, PlayerRef, Registrar, ServerHost, SoundSource, Tag, Text,
    UseItemOnEvent, UseWithoutItemEvent,
};

use crate::engine::ballistics::V3;
use crate::engine::powder::{self as rules, Bed};
use crate::items::{self, Making};
use crate::net::{self, Open};
use crate::{ID, client, config, thrown};

type Pos = [i32; 3];

/// Ticks between two looks of a station at itself.
const STEP: i64 = 10;
/// Ticks between two looks for water, and how far from the bed it may be.
const WATER_LOOK: i64 = 200;
const WATER_NEAR: i32 = 4;
/// The most a hand puts in one slot. Hoppers fill it up.
const BY_HAND: u32 = 16;

/// Of the block entities.
const LEFT: &str = "left";
const WATER: &str = "water";
const PART: &str = "part";
const WET: &str = "wet";
/// How far a grinding or a stroke is, in ticks.
const WORK: &str = "work";
/// Until when a push keeps the crank turning.
const UNTIL: &str = "until";
/// How many ticks the wheels have turned in all, and since when they turn now. 0: they stand.
const TURNED: &str = "turned";
const SINCE: &str = "since";
/// What the press makes, and when it last came down.
const MAKES: &str = "makes";
const STRUCK: &str = "struck";
/// How much is in each slot, for the client.
const COUNTS: &str = "counts";

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Works {
    Bed,
    Mill,
    Press,
}

impl Works {
    const ALL: [(Self, &'static str); 3] = [
        (Self::Bed, "nitre_bed"),
        (Self::Mill, "powder_mill"),
        (Self::Press, "shell_press"),
    ];

    /// How many slots things go into. What is made comes out of the ones after them.
    fn inputs(self) -> usize {
        match self {
            Self::Bed | Self::Mill => 3,
            Self::Press => 8,
        }
    }

    fn slots(self) -> usize {
        match self {
            Self::Bed | Self::Mill => 4,
            Self::Press => 12,
        }
    }
}

struct Keys {
    blocks: [BlockKey; 3],
    /// What goes in each of the mill's slots.
    mill: [Vec<ItemKey>; 3],
    saltpetre: ItemKey,
    gunpowder: ItemKey,
    bucket: [ItemKey; 2],
    lighter: ItemKey,
    water: BlockKey,
    fires: [BlockKey; 3],
}

static KEYS: OnceLock<Keys> = OnceLock::new();
/// What rots in a Nitre Bed: all that a composter takes, and what comes of the dead.
static ROTS: OnceLock<HashSet<ItemKey>> = OnceLock::new();

#[derive(Default)]
struct State {
    /// The mills that are loaded: how much powder lies in each, and when that was looked at.
    mills: HashMap<(LevelRef, Pos), (i64, u32)>,
    /// Mills that go up in the next tick, with this much powder.
    bursts: Vec<(LevelRef, Pos, u32)>,
    /// What the clients were last told of each station.
    shown: HashMap<(LevelRef, Pos), Vec<i64>>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

fn message(key: &str, with: Vec<Text>) -> Text {
    Text::translate(format!("message.{ID}.{key}"), with)
}

fn number(n: u32) -> Text {
    Text::literal(n.to_string())
}

fn tell(host: &mut dyn ServerHost, player: PlayerRef, line: Text) {
    let _ = player.action_bar(host, line);
}

fn sound(
    host: &mut dyn ServerHost,
    level: LevelRef,
    name: &str,
    pos: Pos,
    volume: f32,
    pitch: f32,
) {
    let at = pos.map(|v| f64::from(v) + 0.5);
    level.play_sound(host, name, at, SoundSource::Blocks, volume, pitch);
}

fn long(data: &Compound, key: &str) -> i64 {
    match data.get(&key.into()) {
        Some(Tag::Long(n)) => *n,
        Some(Tag::Int(n)) => i64::from(*n),
        _ => 0,
    }
}

fn whole(data: &Compound, key: &str) -> u32 {
    u32::try_from(long(data, key)).unwrap_or(0)
}

fn set(data: &mut Compound, key: &str, n: i64) {
    data.insert(key.into(), Tag::Long(n));
}

fn text(data: &Compound, key: &str) -> Option<String> {
    match data.get(&key.into()) {
        Some(Tag::String(s)) => Some(s.to_string_lossy().to_string()),
        _ => None,
    }
}

fn kind_of(block: BlockKey) -> Option<Works> {
    let at = KEYS.get()?.blocks.iter().position(|b| *b == block)?;
    Some(Works::ALL[at].0)
}

/// Whether a click works this block, whatever is in the hand.
pub fn is_works(block: BlockKey) -> bool {
    kind_of(block).is_some()
}

pub fn is_press(block: BlockKey) -> bool {
    kind_of(block) == Some(Works::Press)
}

/// Whether this click tells the press what to make: sneaking, the game would not ask the block.
pub fn chooses(block: BlockKey, held: Option<&ItemStack>) -> bool {
    let round = |s: &ItemStack| {
        let all = items::catalog().map(|c| &c.makings);
        all.is_some_and(|all| all.iter().any(|m| m.result == s.item() && pressed(m)))
    };
    is_press(block) && held.is_some_and(round)
}

/// What the Shell Press can make: all ammunition.
pub fn pressed(making: &Making) -> bool {
    making.recipe.tab == 0
}

fn making(id: &str) -> Option<&'static Making> {
    let all = &items::catalog()?.makings;
    all.iter().find(|m| m.recipe.result == id && pressed(m))
}

/// The slots that an item goes into.
fn slots_for(works: Works, data: &Compound, item: ItemKey) -> Vec<usize> {
    let Some(keys) = KEYS.get() else {
        return Vec::new();
    };
    let own = match works {
        Works::Bed => {
            let rots = ROTS.get().is_some_and(|all| all.contains(&item));
            return if rots { (0..3).collect() } else { Vec::new() };
        }
        Works::Mill => &keys.mill,
        Works::Press => {
            let making = text(data, MAKES).and_then(|id| making(&id));
            let place = making.and_then(|m| m.cost.iter().position(|c| c.contains(&item)));
            return place.map_or(Vec::new(), |n| vec![n * 2, n * 2 + 1]);
        }
    };
    (0..3).filter(|i| own[*i].contains(&item)).collect()
}

// ---------------------------------------------------------------- what they do by themselves

type Slots = Vec<Option<ItemStack>>;

fn count(items: &[Option<ItemStack>], slot: usize) -> u32 {
    items
        .get(slot)
        .and_then(Option::as_ref)
        .map_or(0, ItemStack::count)
}

fn use_up(items: &mut Slots, slot: usize, n: u32) {
    if let Some(stack) = items.get_mut(slot) {
        *stack = stack.take().and_then(|s| s.shrink(n));
    }
}

/// Puts `n` of an item into the slots from `first` on. What does not fit is lost: ask `room` first.
fn put(host: &dyn Host, items: &mut Slots, first: usize, item: ItemKey, mut n: u32) {
    let most = host.max_stack_size(item).unwrap_or(1);
    for slot in items.iter_mut().skip(first) {
        let has = match slot {
            Some(stack) if stack.item() == item => stack.count(),
            Some(_) => continue,
            None => 0,
        };
        let add = most.saturating_sub(has).min(n);
        if add > 0 {
            *slot = ItemStack::new(item, has + add);
            n -= add;
        }
    }
}

fn room(host: &dyn Host, items: &[Option<ItemStack>], first: usize, item: ItemKey) -> u32 {
    let most = host.max_stack_size(item).unwrap_or(1);
    let of = |slot: &Option<ItemStack>| match slot {
        Some(stack) if stack.item() == item => most.saturating_sub(stack.count()),
        Some(_) => 0,
        None => most,
    };
    items.iter().skip(first).map(of).sum()
}

/// Asks the game what rots, the first time.
fn learn(host: &dyn Host) {
    ROTS.get_or_init(|| {
        let dead = ["minecraft:rotten_flesh", "minecraft:bone_meal"];
        let ids = host.item_ids().into_iter();
        let keys = ids.filter_map(|id| Some((host.item_key(&id)?, id)));
        let rots = keys.filter(|(key, id)| {
            dead.contains(&id.to_string().as_str()) || host.item_compost_chance(*key).is_some()
        });
        rots.map(|(key, _)| key).collect()
    });
}

/// How many things that rot are in a bed.
fn rotting(items: &[Option<ItemStack>]) -> u32 {
    let Some(rots) = ROTS.get() else { return 0 };
    let own = items.iter().take(3).flatten();
    own.filter(|s| rots.contains(&s.item()))
        .map(ItemStack::count)
        .sum()
}

fn near_water(host: &dyn ServerHost, level: LevelRef, [x, y, z]: Pos) -> bool {
    let Some(keys) = KEYS.get() else { return false };
    let near = -WATER_NEAR..=WATER_NEAR;
    let mut all = near
        .clone()
        .flat_map(|dx| near.clone().map(move |dz| (dx, dz)));
    all.any(|(dx, dz)| {
        (-1..=0).any(|dy| level.block(host, [x + dx, y + dy, z + dz]) == Some(keys.water))
    })
}

fn bed(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    now: i64,
    data: &mut Compound,
    items: &mut Slots,
) {
    let Some(keys) = KEYS.get() else { return };
    learn(&*host);
    let mut wet = long(data, WET) != 0;
    if now % WATER_LOOK < STEP || data.get(&WET.into()).is_none() {
        wet = near_water(host, level, pos);
        set(data, WET, i64::from(wet));
    }
    let mut bed = Bed {
        left: whole(data, LEFT),
        water: whole(data, WATER),
        part: whole(data, PART),
    };
    let ready = rotting(items) >= rules::FILLING;
    let space = room(host, items, 3, keys.saltpetre);
    let grown = bed.grow(STEP as u32, config::nitre_bed_per_day(), ready, wet, space);
    if grown.filled {
        let mut most = rules::FILLING;
        for slot in 0..3 {
            let n = rotting(&items[slot..=slot]).min(most);
            use_up(items, slot, n);
            most -= n;
        }
    }
    put(host, items, 3, keys.saltpetre, grown.saltpetre);
    set(data, LEFT, bed.left.into());
    set(data, WATER, bed.water.into());
    set(data, PART, bed.part.into());
}

fn mill(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    now: i64,
    data: &mut Compound,
    items: &mut Slots,
) {
    let Some(keys) = KEYS.get() else { return };
    let ready = count(items, 0) >= rules::SALTPETRE
        && count(items, 1) >= rules::CHARCOAL
        && room(host, items, 3, keys.gunpowder) >= rules::powder(true);
    let pushed = long(data, UNTIL) > now || level.has_neighbor_signal(host, pos);
    let turns = ready && pushed;
    let since = long(data, SINCE);
    if turns != (since != 0) {
        if !turns {
            let turned = long(data, TURNED) + (now - since).max(0);
            set(data, TURNED, turned % 100_000);
        }
        set(data, SINCE, if turns { now } else { 0 });
    }
    if turns {
        let mut work = whole(data, WORK) + STEP as u32;
        if work >= rules::GRINDING {
            work = 0;
            let sulfur = count(items, 2) > 0;
            use_up(items, 0, rules::SALTPETRE);
            use_up(items, 1, rules::CHARCOAL);
            use_up(items, 2, u32::from(sulfur));
            put(host, items, 3, keys.gunpowder, rules::powder(sulfur));
            sound(host, level, "minecraft:block.sand.break", pos, 0.8, 0.8);
        }
        set(data, WORK, work.into());
        if now % (2 * STEP) < STEP {
            sound(host, level, "minecraft:block.grindstone.use", pos, 0.3, 0.5);
        }
    }
    let powder = count(items, 3)
        + if whole(data, WORK) > 0 {
            rules::powder(true)
        } else {
            0
        };
    state().mills.insert((level, pos), (now, powder));
    if powder > 0 {
        let [x, y, z] = pos;
        let beside = [
            [x + 1, y, z],
            [x - 1, y, z],
            [x, y, z + 1],
            [x, y, z - 1],
            [x, y + 1, z],
            [x, y - 1, z],
        ];
        let burns = |p: &Pos| {
            level
                .block(host, *p)
                .is_some_and(|b| keys.fires.contains(&b))
        };
        if beside.iter().any(burns) {
            light(level, pos);
        }
    }
}

fn press(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    now: i64,
    data: &mut Compound,
    items: &mut Slots,
) {
    let Some(making) = text(data, MAKES).and_then(|id| making(&id)) else {
        return;
    };
    let given = making.recipe.count * rules::GIVES;
    let costs = making
        .recipe
        .cost
        .iter()
        .map(|c| c.count * rules::TAKES)
        .enumerate();
    let costs: Vec<_> = costs.collect();
    let has = |n: usize| -> u32 {
        let own = [n * 2, n * 2 + 1].into_iter();
        let fits = |i: &usize| {
            items[*i]
                .as_ref()
                .is_some_and(|s| making.cost[n].contains(&s.item()))
        };
        own.filter(fits).map(|i| count(items, i)).sum()
    };
    let ready = costs.iter().all(|(n, cost)| has(*n) >= *cost)
        && room(host, items, Works::Press.inputs(), making.result) >= given;
    let work = if ready {
        whole(data, WORK) + STEP as u32
    } else {
        0
    };
    if work < rules::STROKE {
        return set(data, WORK, work.into());
    }
    for (n, mut cost) in costs {
        for slot in [n * 2, n * 2 + 1] {
            let taken = count(items, slot).min(cost);
            use_up(items, slot, taken);
            cost -= taken;
        }
    }
    put(host, items, Works::Press.inputs(), making.result, given);
    set(data, WORK, 0);
    set(data, STRUCK, now);
    sound(host, level, "minecraft:block.piston.extend", pos, 0.5, 0.7);
}

/// What the game asks of the stations by the type of their block entity.
struct Runs;

#[mod_api::horizon_part]
impl BlockPart for Runs {}

#[mod_api::horizon_part]
impl BlockEntityPart for Runs {
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let mut out = event.entity.nbt.clone();
        let counts =
            (0..event.entity.items.len()).map(|i| Tag::Int(count(&event.entity.items, i) as i32));
        out.insert(COUNTS.into(), Tag::List(counts.collect()));
        Some(out)
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        let works = kind_of(event.state.block())?;
        let slots = slots_for(works, &event.entity.nbt, event.stack.item());
        Some(slots.contains(&(event.slot as usize)))
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let pos = event.pos;
        let Some(level) = host.level(host.dimension()) else {
            return;
        };
        let Some(now) = level.game_time(host) else {
            return;
        };
        // Not all of them in the same tick.
        if (now + i64::from(pos[0]) + i64::from(pos[2])).rem_euclid(STEP) != 0 {
            return;
        }
        let Some(works) = level.block(host, pos).and_then(kind_of) else {
            return;
        };
        let (mut data, mut items) = (event.entity.nbt.clone(), event.entity.items.clone());
        if items.len() != works.slots() {
            return;
        }
        let run = match works {
            Works::Bed => bed,
            Works::Mill => mill,
            Works::Press => press,
        };
        run(host, level, pos, now, &mut data, &mut items);
        let mut seen: Vec<i64> = (0..items.len()).map(|i| count(&items, i).into()).collect();
        seen.extend([LEFT, WET, SINCE, STRUCK].map(|key| long(&data, key)));
        seen.push(i64::from(long(&data, WATER) > 0));
        if data != event.entity.nbt || items != event.entity.items {
            event.entity.nbt = data;
            event.entity.items = items;
            *event.reply = BlockEntityTickReply::Changed;
        }
        let old = state().shown.insert((level, pos), seen.clone());
        if old.as_ref() != Some(&seen) {
            host.block_entity_sync(pos);
        }
    }
}

// ---------------------------------------------------------------- what hands do with them

struct Station(Works);

fn place(level: LevelRef, pos: Pos, slot: usize) -> ItemPlace {
    ItemPlace::BlockEntity {
        level,
        pos,
        side: None,
        slot,
    }
}

fn counts(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, slots: usize) -> Vec<u32> {
    let one = |slot| place(level, pos, slot).stack(host).map_or(0, |s| s.count());
    (0..slots).map(one).collect()
}

/// Several things that are missing, as one text.
fn listed(mut all: Vec<Text>) -> Option<Text> {
    let mut out = all.pop()?;
    while let Some(one) = all.pop() {
        out = message("and", vec![one, out]);
    }
    Some(out)
}

impl Station {
    /// What it is at, or what it lacks.
    fn status(&self, host: &mut dyn ServerHost, level: LevelRef, pos: Pos) -> Option<Text> {
        let data = host.block_entity(level, pos)?.data(host)?;
        let has = counts(host, level, pos, self.0.slots());
        let need = |key: &str| message(&format!("need_{key}"), Vec::new());
        match self.0 {
            Works::Bed => {
                if has[3] >= 64 {
                    return Some(message("bed_full", Vec::new()));
                }
                let left = whole(&data, LEFT);
                let mut needs = Vec::new();
                if left == 0 {
                    let slots = (0..3).map(|i| place(level, pos, i).stack(host));
                    let more = rules::FILLING.saturating_sub(rotting(&slots.collect::<Vec<_>>()));
                    if more > 0 {
                        needs.push(message("need_compost", vec![number(more)]));
                    }
                }
                if whole(&data, WATER) == 0 && !near_water(host, level, pos) {
                    needs.push(need("water"));
                }
                let left = if left == 0 { rules::YIELD } else { left };
                Some(match listed(needs) {
                    Some(needs) => message("bed_needs", vec![needs]),
                    None => message("bed_grows", vec![number(left)]),
                })
            }
            Works::Mill => {
                let mut needs = Vec::new();
                if has[0] < rules::SALTPETRE {
                    needs.push(message(
                        "need_saltpetre",
                        vec![number(rules::SALTPETRE - has[0])],
                    ));
                }
                if has[1] < rules::CHARCOAL {
                    needs.push(need("charcoal"));
                }
                if let Some(needs) = listed(needs) {
                    return Some(message("mill_needs", vec![needs]));
                }
                if has[3] + rules::powder(true) > 64 {
                    return Some(message("mill_full", Vec::new()));
                }
                let key = if has[2] == 0 {
                    "mill_poor"
                } else {
                    "mill_ready"
                };
                Some(message(
                    key,
                    vec![number(rules::to_come(has[0], has[1], has[2]))],
                ))
            }
            Works::Press => {
                let making = making(&text(&data, MAKES)?)?;
                let name =
                    Text::translate(format!("item.{ID}.{}", making.recipe.result), Vec::new());
                Some(message("press_makes", vec![name]))
            }
        }
    }

    fn say(&self, host: &mut dyn ServerHost, player: PlayerRef, level: LevelRef, pos: Pos) {
        if let Some(line) = self.status(host, level, pos) {
            tell(host, player, line);
        }
    }

    /// Puts some of the hand's stack in.
    fn fill(
        &self,
        host: &mut dyn ServerHost,
        player: PlayerRef,
        level: LevelRef,
        pos: Pos,
        hand: Hand,
        stack: &ItemStack,
    ) -> bool {
        let Some(data) = host.block_entity(level, pos).and_then(|e| e.data(host)) else {
            return false;
        };
        let living = LivingRef::new(player.entity());
        let keeps = player.is_creative(host) == Some(true);
        let mut left = stack.clone();
        let mut put = 0;
        for slot in slots_for(self.0, &data, stack.item()) {
            let at = place(level, pos, slot);
            let has = at.stack(host).map_or(0, |s| s.count());
            let most = if self.0 == Works::Press { 64 } else { BY_HAND };
            let ask = most.saturating_sub(has).min(stack.count() - put);
            if ask == 0 {
                continue;
            }
            let kind = ItemResource::of(stack);
            let went = host.transaction(|host, tx| Ok::<u32, ()>(at.insert(host, tx, &kind, ask)));
            put += went.unwrap_or(0);
        }
        if put == 0 {
            return false;
        }
        if !keeps {
            let rest = left.count() - put;
            let rest = if rest == 0 {
                None
            } else {
                left.set_count(rest).ok().map(|()| left)
            };
            let _ = living.set_hand_item(host, hand, rest);
        }
        sound(host, level, "minecraft:block.composter.fill", pos, 0.8, 1.0);
        true
    }

    /// Gives what is in these slots to the player.
    fn take(
        &self,
        host: &mut dyn ServerHost,
        player: PlayerRef,
        level: LevelRef,
        pos: Pos,
        slots: std::ops::Range<usize>,
    ) -> bool {
        let mut any = false;
        for slot in slots {
            let at = place(level, pos, slot);
            let Some(stack) = at.stack(host) else {
                continue;
            };
            let kind = ItemResource::of(&stack);
            let given = host.transaction(|host, tx| {
                let n = at.extract(host, tx, &kind, stack.count());
                let out = kind.to_stack(n).ok_or(())?;
                player.give_stack(host, out).map_err(|_| ())
            });
            any |= given.is_ok();
        }
        if any {
            sound(host, level, "minecraft:entity.item.pickup", pos, 0.5, 1.0);
        }
        any
    }
}

#[mod_api::horizon_part]
impl BlockPart for Station {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let (stack, pos) = (click.stack?.clone(), click.pos);
        let keys = KEYS.get()?;
        let player = host.player(click.player)?;
        let level = player.level(host)?;
        if player.may_build(host) == Some(false) {
            return Some(InteractionResult::Fail);
        }
        if self.0 == Works::Bed {
            learn(&*host);
        }
        if self.0 == Works::Bed && stack.item() == keys.bucket[1] {
            let entity = host.block_entity(level, pos)?;
            let water = Tag::Long(rules::YIELD.into());
            let _ = entity.merge_data(host, Compound::from([(WATER.into(), water)]));
            if player.is_creative(host) != Some(true) {
                let living = LivingRef::new(player.entity());
                let _ = living.set_hand_item(host, click.hand, Some(ItemStack::of(keys.bucket[0])));
            }
            sound(host, level, "minecraft:item.bucket.empty", pos, 1.0, 1.0);
            self.say(host, player, level, pos);
            return Some(InteractionResult::Success);
        }
        if self.0 == Works::Mill && stack.item() == keys.lighter {
            sound(
                host,
                level,
                "minecraft:item.flintandsteel.use",
                pos,
                1.0,
                1.0,
            );
            light(level, pos);
            return Some(InteractionResult::Success);
        }
        let sneaks = player.entity().is_shift_key_down(host) == Some(true);
        if self.0 == Works::Press && sneaks {
            let all = &items::catalog()?.makings;
            let Some(making) = all.iter().find(|m| m.result == stack.item() && pressed(m)) else {
                tell(host, player, message("press_not", Vec::new()));
                return Some(InteractionResult::Success);
            };
            self.take(host, player, level, pos, 0..self.0.slots());
            choose(host, level, pos, making);
            self.say(host, player, level, pos);
            return Some(InteractionResult::Success);
        }
        if self.fill(host, player, level, pos, click.hand, &stack) {
            if self.0 != Works::Press {
                self.say(host, player, level, pos);
            }
            return Some(InteractionResult::Success);
        }
        None
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let pos = event.click.pos;
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        let (inputs, slots) = (self.0.inputs(), self.0.slots());
        let sneaks = player.entity().is_shift_key_down(host) == Some(true);
        let hand = LivingRef::new(player.entity()).hand_item(host, Hand::Main);
        if sneaks {
            // What it made first, then what is in it.
            if !self.take(host, player, level, pos, inputs..slots) {
                self.take(host, player, level, pos, 0..inputs);
            }
            return Some(InteractionResult::Success);
        }
        match self.0 {
            Works::Bed => {
                // Whatever is in the hand, there is nothing else to do with it.
                if !self.take(host, player, level, pos, inputs..slots) {
                    self.say(host, player, level, pos);
                }
            }
            Works::Mill => {
                let has = counts(host, level, pos, slots);
                let some = rules::to_come(has[0], has[1], has[2]) > 0;
                let turns = some && has[3] + rules::powder(true) <= 64;
                if hand.is_none() && turns {
                    let now = level.game_time(host)?;
                    let until = Tag::Long(now + rules::PUSH);
                    let entity = host.block_entity(level, pos)?;
                    let _ = entity.merge_data(host, Compound::from([(UNTIL.into(), until)]));
                    sound(
                        host,
                        level,
                        "minecraft:block.wooden_button.click_on",
                        pos,
                        0.4,
                        0.6,
                    );
                } else if hand.is_some() || !self.take(host, player, level, pos, inputs..slots) {
                    self.say(host, player, level, pos);
                }
            }
            Works::Press => {
                let open = Open {
                    at: pos.into(),
                    kind: net::OPEN_PRESS,
                };
                let _ = net::channels()?.open.send(host, player, &open);
            }
        }
        Some(InteractionResult::Success)
    }

    /// A blast that takes the mill away sets off what is in it.
    fn on_block_exploded(&self, host: &mut dyn ServerHost, event: &mut OnBlockExplodedEvent<'_>) {
        if self.0 == Works::Mill
            && let Some(level) = host.level(host.dimension())
        {
            light(level, [event.pos.x, event.pos.y, event.pos.z]);
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Station {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        client::powder::draw(host, event, self.0);
    }

    fn block_entity_render_bounding_box(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityRenderBoundingBoxEvent<'_>,
    ) {
        *event.bounds = [-0.5, 0.0, -0.5, 1.5, 2.0, 1.5];
    }
}

/// From now on hoppers make this at the press.
fn choose(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, making: &Making) {
    if let Some(entity) = host.block_entity(level, pos) {
        let id = Tag::String(making.recipe.result.into());
        let _ = entity.merge_data(host, Compound::from([(MAKES.into(), id)]));
    }
}

/// Someone made this at the press: it comes down, and goes on with it if hoppers feed it.
pub fn struck(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, making: &Making) {
    let now = level.game_time(host).unwrap_or(0);
    let Some(entity) = host.block_entity(level, pos) else {
        return;
    };
    let _ = entity.merge_data(host, Compound::from([(STRUCK.into(), Tag::Long(now))]));
    // What is in it for something else stays until it is taken out.
    if counts(host, level, pos, Works::Press.inputs())
        .iter()
        .all(|n| *n == 0)
    {
        choose(host, level, pos, making);
    }
    sound(host, level, "minecraft:block.piston.extend", pos, 0.5, 0.7);
}

// ---------------------------------------------------------------- what the client shows

/// How much is in a slot, from what the server told.
pub fn seen(data: &Compound, slot: usize) -> u32 {
    let Some(Tag::List(all)) = data.get(&COUNTS.into()) else {
        return 0;
    };
    match all.get(slot) {
        Some(Tag::Int(n)) => *n as u32,
        _ => 0,
    }
}

/// How full of what rots the bed is, 0 to 1, and whether it is wet.
pub fn bed_state(data: &Compound) -> (f32, bool) {
    let wet = long(data, WET) != 0 || long(data, WATER) > 0;
    let waits = (0..3).map(|i| seen(data, i)).sum::<u32>() as f32 / rules::FILLING as f32;
    let rots = whole(data, LEFT) as f32 / rules::YIELD as f32;
    (waits.max(rots).min(1.0), wet)
}

/// How many ticks the wheels have turned until `now`.
pub fn wheels(data: &Compound, now: f64) -> f64 {
    let since = long(data, SINCE);
    let more = if since == 0 { 0.0 } else { now - since as f64 };
    long(data, TURNED) as f64 + more.max(0.0)
}

/// How far down the press is, 0 to 1.
pub fn down(data: &Compound, now: f64) -> f32 {
    let struck = long(data, STRUCK);
    let since = now - struck as f64;
    if struck == 0 || !(0.0..14.0).contains(&since) {
        return 0.0;
    }
    let since = since as f32;
    if since < 4.0 {
        since / 4.0
    } else {
        1.0 - (since - 4.0) / 10.0
    }
}

// ---------------------------------------------------------------- mills that go up

/// Fire is at this mill. It goes up in the next tick, if there is powder in it.
fn light(level: LevelRef, pos: Pos) {
    let mut st = state();
    let powder = st.mills.get(&(level, pos)).map_or(0, |(_, powder)| *powder);
    if powder > 0 && !st.bursts.iter().any(|(l, p, _)| (*l, *p) == (level, pos)) {
        st.bursts.push((level, pos, powder));
    }
}

/// A bullet hit a block.
pub fn shot(level: LevelRef, pos: Pos) {
    light(level, pos);
}

/// A blast or a fire reaches this far around `at`.
pub fn reached(level: LevelRef, at: V3, radius: f64) {
    let near = |pos: &Pos| {
        let far = (0..3).map(|i| (f64::from(pos[i]) + 0.5 - at[i]).powi(2));
        far.sum::<f64>() <= radius * radius
    };
    let mills: Vec<Pos> = {
        let st = state();
        let here = st.mills.keys().filter(|(l, pos)| *l == level && near(pos));
        here.map(|(_, pos)| *pos).collect()
    };
    for pos in mills {
        light(level, pos);
    }
}

fn go_up(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, powder: u32) {
    state().mills.remove(&(level, pos));
    if !config::powder_mills_explode() {
        return;
    }
    if level.block(host, pos).and_then(kind_of) == Some(Works::Mill) {
        for slot in 0..Works::Mill.slots() {
            let at = place(level, pos, slot);
            if let Some(stack) = at.stack(host) {
                let kind = ItemResource::of(&stack);
                let _ = host.transaction(|host, tx| {
                    at.extract(host, tx, &kind, stack.count());
                    Ok::<(), ()>(())
                });
            }
        }
        if let Some(air) = host.block_state_id("minecraft:air") {
            let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
            let _ = level.set_block(host, pos, air, flags);
        }
    }
    let (damage, radius) = rules::burst(powder);
    let at = pos.map(|v| f64::from(v) + 0.5);
    thrown::blast(host, level, at, damage, radius, 0);
}

/// Once a tick.
pub fn tick(host: &mut dyn ServerHost) {
    let bursts = std::mem::take(&mut state().bursts);
    for (level, pos, powder) in bursts {
        go_up(host, level, pos, powder);
        // Those that are not loaded any more, or gone.
        let now = level.game_time(host).unwrap_or(0);
        let old = |(at, _): &(i64, u32)| now - at > 4 * STEP;
        state()
            .mills
            .retain(|(l, _), seen| *l != level || !old(seen));
    }
}

pub fn stop() {
    *state() = State::default();
}

pub fn register(r: &mut dyn Registrar) {
    let blocks = Works::ALL.map(|(works, id)| {
        let block = r.block_key(&format!("{ID}:{id}"));
        let (inputs, slots) = (works.inputs(), works.slots());
        let fed: Vec<usize> = (0..inputs).collect();
        // Out at the bottom, in everywhere else.
        let faces = std::array::from_fn(|face| match face {
            0 => (inputs..slots).collect(),
            _ => fed.clone(),
        });
        r.block_container(
            &block,
            ModContainer {
                slots,
                faces,
                inputs: fed,
                // A hand takes anything back.
                outputs: (0..slots).collect(),
                menu: None,
            },
        );
        r.block_part(block, Station(works));
        r.block_entity_part_on_block(block, Station(works));
        block
    });
    let kind = r
        .block_entity_type("powder_works")
        .blocks(&Works::ALL.map(|(_, id)| id))
        .build();
    if let Err(e) = r.block_entity_part(&kind, Runs) {
        eprintln!("trenchline: the gunpowder stations will not work: {e:?}");
    }
    let mut all = |ids: &[&str]| -> Vec<ItemKey> {
        let keys = ids.iter().map(|id| r.item_key(id));
        keys.collect()
    };
    let mill = [
        all(&["trenchline:saltpetre"]),
        all(&["minecraft:charcoal"]),
        all(&["minecraft:sulfur"]),
    ];
    let _ = KEYS.set(Keys {
        blocks,
        mill,
        saltpetre: r.item_key("trenchline:saltpetre"),
        gunpowder: r.item_key("minecraft:gunpowder"),
        bucket: ["minecraft:bucket", "minecraft:water_bucket"].map(|id| r.item_key(id)),
        lighter: r.item_key("minecraft:flint_and_steel"),
        water: r.block_key("minecraft:water"),
        fires: ["minecraft:fire", "minecraft:soul_fire", "minecraft:lava"]
            .map(|id| r.block_key(id)),
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_press_comes_down_and_up_again() {
        let data = Compound::from([(STRUCK.into(), Tag::Long(100))]);
        assert_eq!(down(&data, 99.0), 0.0);
        assert!(down(&data, 104.0) > 0.99);
        assert_eq!(down(&data, 120.0), 0.0);
    }

    #[test]
    fn the_wheels_stand_where_they_stopped() {
        let turning = Compound::from([
            (TURNED.into(), Tag::Long(40)),
            (SINCE.into(), Tag::Long(100)),
        ]);
        assert_eq!(wheels(&turning, 110.0), 50.0);
        let still = Compound::from([(TURNED.into(), Tag::Long(50)), (SINCE.into(), Tag::Long(0))]);
        assert_eq!(wheels(&still, 9000.0), 50.0);
    }

    /// A stroke's costs must fit two slots each, and what it makes the four slots for that.
    #[test]
    fn every_stroke_fits_the_press() {
        for r in crate::recipes::RECIPES.iter().filter(|r| r.tab == 0) {
            assert!(r.cost.len() * 2 <= Works::Press.inputs(), "{}", r.result);
            assert!(
                r.cost.iter().all(|c| c.count * rules::TAKES <= 128),
                "{}",
                r.result
            );
            assert!(r.count * rules::GIVES <= 4 * 64, "{}", r.result);
        }
    }
}
