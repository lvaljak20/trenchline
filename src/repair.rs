//! The Pioneer Hammer: it shows what blasts broke near by, and puts it back block by block, for
//! the same block or for rubble of its kind.

use std::collections::HashMap;
use std::sync::OnceLock;

use mod_api::{
    BlockState, BlockUpdateFlags, Hand, HostSide, InteractionResult, ItemKey, ItemPart, ItemStack,
    LevelRef, LivingRef, PlayerRef, Registrar, ServerHost, SoundSource, Text, UseItemEvent,
    UseOnEvent,
};

use crate::engine::crater::Cell;
use crate::engine::ruin;
use crate::net::{self, Broken, Gap};
use crate::{ID, bench, ruins};

/// How far away one can mend, and how far one sees what is broken, in blocks.
const REACH: f64 = 5.5;
const SEES: f64 = 12.0;
/// The most gaps that are shown.
const MOST: usize = 160;
/// Ticks between two looks.
const LOOKS: i64 = 10;

static HAMMER: OnceLock<ItemKey> = OnceLock::new();

fn message(key: &str, with: Vec<Text>) -> Text {
    Text::translate(format!("message.{ID}.{key}"), with)
}

pub fn holds(host: &dyn mod_api::Host, player: PlayerRef) -> bool {
    let living = LivingRef::new(player.entity());
    let held = living.hand_item(host, Hand::Main).map(|s| s.item());
    held.is_some() && held == HAMMER.get().copied()
}

/// What a block costs: as many of its item, or as much rubble. None in both: nothing.
struct Cost {
    item: Option<ItemKey>,
    rubble: Option<ItemKey>,
    count: u32,
}

fn cost(host: &dyn ServerHost, level: LevelRef, cell: Cell, was: BlockState) -> Option<Cost> {
    let then = ruins::info(host, was)?;
    let (_, now) = ruins::at(host, level, cell)?;
    let mut out = Cost {
        item: None,
        rubble: None,
        count: 0,
    };
    // Cracks are only filled.
    if ruin::cracked(&then.id) != Some(now.id.as_str()) {
        out.item = host.block_item(was.block());
        out.rubble = ruin::rubble(&then.id).and_then(ruins::rubble_item);
        out.count = 1 + u32::from(then.text.contains("type=double"));
    }
    Some(out)
}

impl Cost {
    fn paid_by(&self, have: &HashMap<ItemKey, u32>) -> Option<ItemKey> {
        [self.item, self.rubble]
            .into_iter()
            .flatten()
            .find(|i| have.get(i).is_some_and(|n| *n >= self.count))
    }
}

fn carries(host: &dyn ServerHost, player: PlayerRef) -> HashMap<ItemKey, u32> {
    let mut out = HashMap::new();
    for (_, stack) in player.inventory_slots(host).unwrap_or_default() {
        *out.entry(stack.item()).or_insert(0) += stack.count();
    }
    out
}

/// Now and then: whoever holds a hammer is told what is broken near by.
pub fn tick(host: &mut dyn ServerHost) {
    let Some(ch) = net::channels() else { return };
    for player in host.players().server_players() {
        let me = player.entity();
        let (Some(level), Some(eye)) = (player.level(host), me.eye_position(host)) else {
            continue;
        };
        let turn = level.game_time(host).unwrap_or(0) + i64::from(player.uuid() as u8);
        if turn % LOOKS != 0 || !holds(host, player) {
            continue;
        }
        let free = player.is_creative(host) == Some(true);
        let have = carries(host, player);
        let mut cells = Vec::new();
        for (cell, was) in ruins::broken(host, level, eye, SEES).into_iter().take(MOST) {
            let paid = free
                || cost(host, level, cell, was)
                    .is_some_and(|c| c.count == 0 || c.paid_by(&have).is_some());
            let [x, y, z] = cell;
            cells.push(Gap { x, y, z, paid });
        }
        let _ = ch.broken.send(host, player, &Broken { cells });
    }
}

/// Puts back the gap that the player aims at.
fn mend(host: &mut dyn ServerHost, player: PlayerRef) -> Option<InteractionResult> {
    let me = player.entity();
    let (level, eye) = (player.level(host)?, me.eye_position(host)?);
    let look = me.view_vector(host)?;
    if player.may_build(host) == Some(false) {
        return Some(InteractionResult::Fail);
    }
    let gaps = ruins::broken(host, level, eye, SEES);
    let any = !gaps.is_empty();
    let mut near: Vec<(f64, Cell, BlockState)> = gaps
        .into_iter()
        .filter_map(|(c, was)| Some((ruin::aimed(eye, look, c, REACH)?, c, was)))
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    if near.is_empty() {
        let says = if any { "repair_aim" } else { "repair_nothing" };
        let _ = player.action_bar(host, message(says, Vec::new()));
        return Some(InteractionResult::Fail);
    }
    let free = player.is_creative(host) == Some(true);
    let have = carries(host, player);
    let mut lacks = None;
    for (_, cell, was) in near {
        let Some(price) = cost(host, level, cell, was) else {
            continue;
        };
        // Nobody is walled in.
        let (min, max) = (
            cell.map(|v| f64::from(v) + 0.05),
            cell.map(|v| f64::from(v) + 0.95),
        );
        let there = level.entities_in(host, min, max).unwrap_or_default();
        if price.count > 0 && there.iter().any(|e| host.living(*e).is_some()) {
            continue;
        }
        // The rubble in the gap itself comes out of it, and pays first.
        let heap = ruins::heap(host, level, cell);
        let own = heap.and_then(|(k, n)| Some((ruins::rubble_item(k)?, u32::from(n))));
        let with_own = own.filter(|(i, n)| Some(*i) == price.rubble && *n >= price.count);
        let pays = price.paid_by(&have);
        if !free && price.count > 0 && with_own.is_none() && pays.is_none() {
            lacks = lacks.or(price.item.or(price.rubble));
            continue;
        }
        let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
        if level.set_block(host, cell, was, flags) != Ok(true) {
            continue;
        }
        ruins::mended(level, cell);
        if !free {
            let spent = with_own.map_or(0, |_| price.count);
            if let Some((item, n)) = own.filter(|(_, n)| *n > spent) {
                bench::give(host, player, item, n - spent, 64);
            }
            if let (None, Some(item)) = (with_own, pays)
                && price.count > 0
            {
                bench::take(host, player, &[item], price.count);
            }
        }
        let at = cell.map(|v| f64::from(v) + 0.5);
        let wooden =
            ruins::info(host, was).and_then(|i| ruin::rubble(&i.id)) == Some(ruin::Kind::Wood);
        let place = if wooden {
            "minecraft:block.wood.place"
        } else {
            "minecraft:block.stone.place"
        };
        level.play_sound(host, place, at, SoundSource::Blocks, 1.0, 0.9);
        return Some(InteractionResult::Success);
    }
    let line = match lacks.and_then(|i| host.hover_name_text(&ItemStack::of(i)).ok()) {
        Some(name) => message("repair_needs", vec![name]),
        None => message("repair_nothing", Vec::new()),
    };
    let _ = player.action_bar(host, line);
    Some(InteractionResult::Fail)
}

struct Hammer;

#[mod_api::horizon_part]
impl ItemPart for Hammer {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let player = host.player(event.player)?;
        mend(host, player)
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let player = host.player(event.player)?;
        mend(host, player)
    }
}

pub fn register(r: &mut dyn Registrar) {
    let hammer = r.item_key(&format!("{ID}:pioneer_hammer"));
    r.item_part(hammer, Hammer);
    let _ = HAMMER.set(hammer);
}
