//! Uniforms on the server: sews what a player put together at the Weapon Station, and tells the
//! others what everyone wears, as their games are not told of it.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};

use mod_api::item::item_stack::ItemStack;
use mod_api::{
    Component, EntityRef, EquipmentSlot, ItemKey, LivingRef, PlayerRef, Registrar, ServerHost, Tag,
};

use crate::cuts::{COLOURS, CUTS, WOOL};
use crate::engine::sewing::{CHEST, Order, SLOTS};
use crate::flags::{self, Saved};
use crate::net::{self, Dress, Picture, Sew, Worn};
use crate::{ID, base, bench, items};

/// The slots with raised parts, in the order of `Dress`.
pub const RAISED: [EquipmentSlot; 3] = [
    EquipmentSlot::Chest,
    EquipmentSlot::Legs,
    EquipmentSlot::Feet,
];
/// Ticks between two looks at what the players wear, and after which it is said again for those who
/// came since.
const LOOKS: u32 = 5;
/// How far from a player the clothes on stands are told, in blocks.
const NEAR: f64 = 48.0;
const SAYS: u32 = 100;
/// White: what is not dyed is drawn as it is.
pub const NO_TINT: u32 = 0xFF_FFFF;

pub struct Keys {
    /// As in `CUTS`.
    pub cuts: [Vec<ItemKey>; SLOTS],
    /// Wool, leather, iron ingots and gold nuggets: for each, the items that will do.
    pub goods: [Vec<ItemKey>; 4],
    /// The dyes' ids and items.
    pub dyes: Vec<(&'static str, ItemKey)>,
}

#[derive(Default)]
struct State {
    ticks: u32,
    asked: Vec<(u128, Sew)>,
    /// What was last said of each player, and when.
    told: HashMap<u128, (Dress, u32)>,
    /// The same of uniform stands.
    stands: HashMap<EntityRef, (Dress, u32)>,
}

static KEYS: OnceLock<Keys> = OnceLock::new();
static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn keys() -> Option<&'static Keys> {
    KEYS.get()
}

/// `minecraft:dyed_color`.
struct Dyed;

impl Component for Dyed {
    type Value = u32;

    fn id(&self) -> &str {
        "minecraft:dyed_color"
    }

    fn decode(&self, value: &Tag) -> Option<u32> {
        match value {
            Tag::Int(rgb) => Some(*rgb as u32 & 0xFF_FFFF),
            _ => None,
        }
    }

    fn encode(&self, value: u32) -> Tag {
        Tag::Int(value as i32)
    }
}

/// What the cloth of a piece is coloured with.
pub fn tint(stack: &ItemStack) -> u32 {
    let own = || {
        let keys = keys()?;
        let places = keys.cuts.iter().zip(&CUTS);
        let cut = { places }.find_map(|(keys, cuts)| {
            let place = keys.iter().position(|k| *k == stack.item())?;
            cuts.get(place)
        })?;
        Some(COLOURS.get(usize::from(cut.colour?))?.tint)
    };
    stack.get(&Dyed).or_else(own).unwrap_or(NO_TINT)
}

/// The flag on the sleeves.
pub fn badge(stack: &ItemStack) -> Option<Saved> {
    flags::saved(&items::data(stack))
}

/// One piece of an order, as it is made. The badge goes on what is worn on the chest.
pub fn piece(
    host: &dyn mod_api::Host,
    order: &Order,
    slot: usize,
    badge: Option<&Saved>,
) -> Option<ItemStack> {
    let place = usize::from(order.cuts[slot]).checked_sub(1)?;
    let mut stack = ItemStack::of(*keys()?.cuts[slot].get(place)?);
    if let Some(colour) = order.colour(slot) {
        stack.set_leather_color(host, Some(colour.tint));
    }
    if slot == CHEST
        && let Some(badge) = badge
    {
        items::set_data(&mut stack, flags::data(badge));
    }
    Some(stack)
}

pub fn asked(player: PlayerRef, ask: Sew) {
    let mut st = state();
    if st.asked.len() < 64 {
        st.asked.push((player.uuid(), ask));
    }
}

/// Once a tick: sews what was asked for, and says who wears what.
pub fn tick(host: &mut dyn ServerHost) {
    let (asked, now) = {
        let mut st = state();
        st.ticks = st.ticks.wrapping_add(1);
        (std::mem::take(&mut st.asked), st.ticks)
    };
    for (player, ask) in asked {
        if let Some(player) = host.player(player) {
            sew(host, player, &ask);
        }
    }
    if now.is_multiple_of(LOOKS) {
        say(host, now);
    }
    if now.is_multiple_of(4 * LOOKS) {
        say_stands(host, now);
    }
}

fn sew(host: &mut dyn ServerHost, player: PlayerRef, ask: &Sew) -> Option<()> {
    let order = Order::read(&ask.cuts, &ask.colours).filter(|o| !o.is_empty())?;
    let badge = ask.badge.as_ref().map(Picture::saved);
    // Whoever sent it, it must be a picture.
    let badge = badge.filter(|b| b.read().is_some());
    if !bench::at_bench(host, player, ask.at.into(), net::OPEN_STATION) {
        return None;
    }
    let keys = keys()?;
    if player.is_creative(host) != Some(true) {
        let bill = order.bill();
        let mut costs: Vec<(Vec<ItemKey>, u32)> = Vec::new();
        for (items, n) in keys.goods.iter().zip(bill.goods) {
            costs.push((items.clone(), n));
        }
        for (dye, n) in bill.dyes {
            let (_, item) = keys.dyes.iter().find(|(id, _)| *id == dye)?;
            costs.push((vec![*item], n));
        }
        if { costs.iter() }.any(|(items, n)| bench::carried(host, player, items) < *n) {
            return None;
        }
        for (items, n) in costs {
            if !bench::take(host, player, &items, n) {
                return None;
            }
        }
    }
    for slot in 0..SLOTS {
        let Some(stack) = piece(&*host, &order, slot, badge.as_ref()) else {
            continue;
        };
        if let Err(e) = player.give_stack(host, stack) {
            eprintln!("{ID}: could not give a uniform: {e:?}");
        }
    }
    bench::sound(host, player, "minecraft:ui.loom.take_result");
    Some(())
}

/// What a player or a stand wears, for the others.
fn dress(host: &dyn ServerHost, who: EntityRef) -> Dress {
    let living = LivingRef::new(who);
    let mut badge = None;
    let worn = RAISED.iter().map(|slot| {
        let stack = living.equipment(host, *slot);
        let Some((stack, piece)) = stack.and_then(|s| items::clothes(&s).map(|n| (s, n))) else {
            return Worn {
                piece: -1,
                tint: NO_TINT as i32,
            };
        };
        if *slot == EquipmentSlot::Chest {
            badge = self::badge(&stack).map(|b| Picture::of(&b));
        }
        Worn {
            piece: piece as i32,
            tint: tint(&stack) as i32,
        }
    });
    let worn = worn.collect();
    Dress {
        who: who.id() as i32,
        worn,
        badge,
    }
}

fn say(host: &mut dyn ServerHost, now: u32) {
    let Some(ch) = net::channels() else { return };
    let players: Vec<PlayerRef> = host.players().server_players().into_iter().collect();
    for player in &players {
        let dress = dress(&*host, player.entity());
        let new = {
            let mut st = state();
            let known = st.told.get(&player.uuid());
            let same = known.is_some_and(|(d, _)| *d == dress);
            let late = known.is_none_or(|(_, when)| now.wrapping_sub(*when) >= SAYS);
            let bare = dress.worn.iter().all(|w| w.piece < 0);
            // That one wears nothing of ours need only be said once.
            let new = !same || (late && !bare);
            if new {
                st.told.insert(player.uuid(), (dress.clone(), now));
            }
            new
        };
        let Some(level) = player.level(host).filter(|_| new) else {
            continue;
        };
        for other in level.online_players(host).unwrap_or_default() {
            if other.uuid() != player.uuid() {
                let _ = ch.dress.send(host, other, &dress);
            }
        }
    }
}

/// Says what the uniform stands near players wear.
fn say_stands(host: &mut dyn ServerHost, now: u32) {
    let Some(ch) = net::channels() else { return };
    let players: Vec<PlayerRef> = host.players().server_players().into_iter().collect();
    let mut near: HashMap<EntityRef, Vec<PlayerRef>> = HashMap::new();
    for player in players {
        let (Some(level), Some(at)) = (player.level(host), player.entity().position(host)) else {
            continue;
        };
        let (low, high) = (at.map(|v| v - NEAR), at.map(|v| v + NEAR));
        for e in level.entities_in(host, low, high).unwrap_or_default() {
            if base::is_stand(&*host, e) {
                near.entry(e).or_default().push(player);
            }
        }
    }
    let old = std::mem::take(&mut state().stands);
    let mut told = HashMap::new();
    for (stand, players) in near {
        let dress = dress(&*host, stand);
        let known = old.get(&stand);
        let bare = dress.worn.iter().all(|w| w.piece < 0);
        let late = known.is_none_or(|(_, when)| now.wrapping_sub(*when) >= SAYS);
        let new = known.is_none_or(|(d, _)| *d != dress) || (late && !bare);
        let when = known.filter(|_| !new).map_or(now, |k| k.1);
        if new {
            for player in players {
                let _ = ch.dress.send(host, player, &dress);
            }
        }
        told.insert(stand, (dress, when));
    }
    state().stands = told;
}

pub fn logged_out(player: u128) {
    state().told.remove(&player);
}

pub fn stop() {
    *state() = State::default();
}

pub fn register(r: &mut dyn Registrar) {
    let mut all = |ids: &[&str]| -> Vec<ItemKey> { ids.iter().map(|id| r.item_key(id)).collect() };
    let goods = [
        all(WOOL),
        all(&["minecraft:leather"]),
        all(&["minecraft:iron_ingot"]),
        all(&["minecraft:gold_nugget"]),
    ];
    let dyes = COLOURS.iter().filter_map(|c| c.dye);
    let dyes = dyes.map(|id| (id, r.item_key(id))).collect();
    let cuts = CUTS.map(|cuts| {
        let ids = cuts.iter().map(|c| format!("{ID}:{}", c.id));
        ids.map(|id| r.item_key(&id)).collect()
    });
    let _ = KEYS.set(Keys { cuts, goods, dyes });
}
