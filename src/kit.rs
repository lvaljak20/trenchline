//! What a player wears besides clothes: a backpack, a pouch, binoculars, a parachute, medals. It is
//! kept in one hidden item, the gear roll, in the player's own data, so that the game's container
//! code moves things in and out of it and undoes what fails.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use mod_api::item::item_stack::{Component, ItemStack};
use mod_api::{
    ActiveEffect, AttachmentCodec, AttachmentError, AttachmentStore, AttachmentType, ClipBlock,
    ClipFluid, ComponentId, Compound, EffectKey, FluidKey, GameRuleValue, Hand, Holder, Host,
    HostSide, HostTransaction, ITEM_ITEMS, InteractionResult, ItemDrop, ItemKey, ItemPart,
    ItemPlace, ItemResource, LevelRef, LivingDropsEvent, LivingRef, MenuButtonClickEvent,
    MenuContainer, MenuPart, MenuRef, MenuReplace, MenuSlotPlace, MenuSlotRulesEvent,
    PlaceProvider, PlayerRef, Registrar, ResourceHandler, Screen, ScreenExtras, ServerHost,
    SoundSource, Tag, Text, Transaction, UseItemEvent,
};

use crate::engine::spec::GunSpec;
use crate::net::GearClick;
use crate::{ID, server};

/// What each slot of the gear window takes, in order: new ones go at the end, as what is worn is
/// saved by its place. The names are those of its pictures.
pub const SLOTS: [&str; 10] = [
    "backpack", "pouch", "optic", "chute", "tag", "medal", "medal", "medal", "face", "feet",
];
const BACKPACK: usize = 0;
const POUCH: usize = 1;
const CHUTE: usize = 3;
const TAG: usize = 4;
const MEDALS: std::ops::Range<usize> = 5..8;
const PACK_SLOTS: usize = 27;

pub const GEAR_MENU: &str = "trenchline:gear";
pub const PACK_MENU: &str = "trenchline:backpack";
/// The button of the gear window that opens the backpack.
pub const OPEN_PACK: i32 = 1;

/// The items that go into each kind of slot.
pub const FITS: [(&str, &[&str]); 8] = [
    (
        "backpack",
        &[
            "backpack",
            "field_radio",
            "fuel_tank",
            "night_battery",
            "m2_mortar",
        ],
    ),
    ("pouch", &["ammo_pouch", "medics_bag"]),
    ("optic", &["binoculars", "trench_periscope"]),
    ("chute", &["parachute"]),
    ("tag", &["dog_tag"]),
    (
        "medal",
        &[
            "victoria_cross",
            "croix_de_guerre",
            "st_george_cross",
            "medal_of_honor",
            "medal_of_valor",
            "iron_cross",
            "bravery_medal",
            "gold_star",
            "golden_kite",
        ],
    ),
    ("face", &["face_paint"]),
    ("feet", &["cloth_boots"]),
];

const ROLL_PLACE: &str = "trenchline:gear_roll";
const PACK_PLACE: &str = "trenchline:worn_backpack";
/// In the player's data. The game keeps what is below the first through a death.
const KEPT: &str = "PlayerPersisted";
const DATA: &str = "trenchline_gear";

/// Ticks between two looks at what everyone wears.
const LOOK: u64 = 10;
const WHISTLE_REACH: f64 = 24.0;
const WHISTLE_TICKS: i32 = 160;
const WHISTLE_WAIT: i32 = 600;
/// How far one must have fallen before a parachute opens.
const OPENS_AFTER: f64 = 3.0;
/// A pouch at hand makes a reload this much shorter.
const POUCH_SPEED: f64 = 0.8;

struct Keys {
    roll: ItemKey,
    /// By the slots' kinds, the items that go there.
    fits: Vec<(&'static str, Vec<(ItemKey, &'static str)>)>,
    canteen: ItemKey,
    slow_falling: EffectKey,
    speed: EffectKey,
    water: FluidKey,
}

static KEYS: OnceLock<Keys> = OnceLock::new();

/// What is worn, by slot: known to every client, to draw it. Empty names are empty slots.
static WORN: AttachmentType<Vec<String>> = AttachmentType {
    namespace: ID,
    name: "gear",
    default: Vec::new,
    codec: Some(AttachmentCodec {
        encode: encode_worn,
        decode: decode_worn,
    }),
    copy_on_death: false,
    sync: true,
};

/// Whether the parachute is open.
static OPEN: AttachmentType<bool> = AttachmentType {
    namespace: ID,
    name: "parachute_open",
    default: || false,
    codec: Some(AttachmentCodec {
        encode: encode_open,
        decode: decode_open,
    }),
    copy_on_death: false,
    sync: true,
};

#[allow(clippy::ptr_arg)] // The codec hands over exactly what is kept.
fn encode_worn(worn: &Vec<String>) -> Result<Compound, AttachmentError> {
    let mut out = Compound::default();
    let names = worn.iter().map(|w| Tag::String(w.as_str().into()));
    out.insert("worn".into(), Tag::List(names.collect::<Vec<_>>()));
    Ok(out)
}

fn decode_worn(data: &Compound) -> Result<Vec<String>, AttachmentError> {
    let Some(Tag::List(all)) = data.get(&"worn".into()) else {
        return Err(AttachmentError::Decode);
    };
    let names = all.iter().map(|t| match t {
        Tag::String(s) => s.to_string_lossy().to_string(),
        _ => String::new(),
    });
    Ok(names.take(SLOTS.len()).collect())
}

fn encode_open(open: &bool) -> Result<Compound, AttachmentError> {
    let mut out = Compound::default();
    out.insert("open".into(), Tag::Byte(i8::from(*open)));
    Ok(out)
}

fn decode_open(data: &Compound) -> Result<bool, AttachmentError> {
    match data.get(&"open".into()) {
        Some(Tag::Byte(v)) => Ok(*v != 0),
        _ => Err(AttachmentError::Decode),
    }
}

#[derive(Default)]
struct State {
    /// Clicks on the columns beside inventories, since the last tick.
    asks: Vec<(u128, GearClick)>,
    /// Who holds out a medal.
    awards: Vec<u128>,
    /// Parachutes to open (true) or let go of.
    pulls: Vec<(u128, bool)>,
    now: u64,
    /// By player, what the server last saw them wear.
    worn: HashMap<u128, Vec<String>>,
    open: HashSet<u128>,
    /// Who dropped their gear when they died, so that it does not come back with them.
    dropped: HashSet<u128>,
    /// The game's places have a short key; this says whose it is.
    owners: HashMap<u64, u128>,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

/// Never held while the game is called, as the game may call the mod back.
fn state<T>(act: impl FnOnce(&mut State) -> T) -> T {
    let mut st: MutexGuard<'_, Option<State>> = STATE.lock().unwrap_or_else(|e| e.into_inner());
    act(st.get_or_insert_default())
}

/// What this one wears, by slot, on either side.
pub fn worn<S: AttachmentStore + ?Sized>(store: &mut S, who: Holder) -> Vec<String> {
    match WORN.get_existing(store, who) {
        Ok(Some(worn)) => worn,
        _ => Vec::new(),
    }
}

/// Whether this one hangs from an open parachute, on either side.
pub fn floats<S: AttachmentStore + ?Sized>(store: &mut S, who: Holder) -> bool {
    matches!(OPEN.get_existing(store, who), Ok(Some(true)))
}

pub fn has_pouch(worn: &[String]) -> bool {
    worn.get(POUCH).is_some_and(|w| w == "ammo_pouch")
}

/// How many of the worn things are medals.
pub fn medals(worn: &[String]) -> usize {
    let medals = worn.get(MEDALS).unwrap_or_default();
    medals.iter().filter(|w| !w.is_empty()).count()
}

/// The gun as someone with a pouch handles it.
pub fn quicker(spec: &mut GunSpec) {
    let r = &mut spec.reload;
    for ticks in [
        &mut r.open_ticks,
        &mut r.clip_ticks,
        &mut r.round_ticks,
        &mut r.close_ticks,
    ] {
        *ticks = (*ticks as f64 * POUCH_SPEED).ceil() as i64;
    }
}

/// Whether the server knows this player to wear it.
pub fn wears(player: u128, id: &str) -> bool {
    state(|st| {
        let worn = st.worn.get(&player);
        worn.is_some_and(|w| w.iter().any(|w| w == id))
    })
}

/// What the server knows to be true of this player's gun.
pub fn handled(player: u128, spec: &mut GunSpec) {
    if state(|st| st.worn.get(&player).is_some_and(|w| has_pouch(w))) {
        quicker(spec);
    }
}

// ---------------------------------------------------------------- the gear roll

/// `minecraft:container`: what lies in an item.
struct Contents;

impl Component for Contents {
    type Value = Tag;

    fn id(&self) -> &str {
        "minecraft:container"
    }

    fn decode(&self, value: &Tag) -> Option<Tag> {
        Some(value.clone())
    }

    fn encode(&self, value: Tag) -> Tag {
        value
    }
}

/// What lies in the gear roll, by slot.
fn contents(host: &dyn Host, roll: &ItemStack) -> Vec<Option<ItemStack>> {
    inside(host, roll, SLOTS.len())
}

/// What lies in the first `size` slots of an item.
fn inside(host: &dyn Host, roll: &ItemStack, size: usize) -> Vec<Option<ItemStack>> {
    let mut slots = vec![None; size];
    let Some(Tag::List(listed)) = roll.get(&Contents) else {
        return slots;
    };
    for entry in listed.iter() {
        let Tag::Compound(entry) = entry else {
            continue;
        };
        let (Some(Tag::Int(slot)), Some(Tag::Compound(item))) =
            (entry.get(&"slot".into()), entry.get(&"item".into()))
        else {
            continue;
        };
        if let Some(place) = usize::try_from(*slot).ok().and_then(|i| slots.get_mut(i)) {
            *place = ItemStack::from_saved_nbt(host, item);
        }
    }
    slots
}

/// The stack with one of its slots changed.
fn with(host: &dyn Host, stack: &ItemStack, slot: usize, put: Option<ItemStack>) -> ItemStack {
    let size = match fits(stack) {
        Some("backpack") => PACK_SLOTS,
        _ => SLOTS.len(),
    };
    let mut slots = inside(host, stack, size);
    if let Some(place) = slots.get_mut(slot) {
        *place = put;
    }
    let listed = slots.iter().enumerate().filter_map(|(i, s)| {
        let mut entry = Compound::default();
        entry.insert("slot".into(), Tag::Int(i as i32));
        entry.insert(
            "item".into(),
            Tag::Compound(s.as_ref()?.to_saved_nbt(host)?),
        );
        Some(Tag::Compound(entry))
    });
    let listed: Vec<Tag> = listed.collect();
    let mut out = stack.clone();
    if let Err(e) = out.set(&Contents, Tag::List(listed)) {
        eprintln!("trenchline: could not change what is worn: {e:?}");
    }
    out
}

/// None only while the game has it in hand, between taking it and putting it back.
fn roll(host: &dyn Host, player: PlayerRef) -> Option<ItemStack> {
    let new = || Some(ItemStack::of(KEYS.get()?.roll));
    let data = player.persistent_data(host)?;
    let Some(Tag::Compound(kept)) = data.get(&KEPT.into()) else {
        return new();
    };
    match kept.get(&DATA.into()) {
        Some(Tag::Compound(c)) => ItemStack::from_saved_nbt(host, c),
        Some(_) => None,
        None => new(),
    }
}

fn set_roll(host: &mut dyn ServerHost, player: PlayerRef, roll: Option<&ItemStack>) -> bool {
    let Some(mut data) = player.persistent_data(host) else {
        return false;
    };
    let mut kept = match data.get(&KEPT.into()) {
        Some(Tag::Compound(c)) => c.clone(),
        _ => Compound::default(),
    };
    let tag = match roll {
        Some(roll) => match roll.to_saved_nbt(host) {
            Some(c) => Tag::Compound(c),
            None => return false,
        },
        None => Tag::Byte(0),
    };
    kept.insert(DATA.into(), tag);
    data.insert(KEPT.into(), Tag::Compound(kept));
    player.set_persistent_data(host, data).is_ok()
}

/// The roll itself, or the backpack in it, as a place of the game.
struct Place {
    pack: bool,
}

impl Place {
    fn owner(host: &dyn ServerHost, key: u64) -> Option<PlayerRef> {
        host.player(state(|st| st.owners.get(&key).copied())?)
    }

    fn put(&self, host: &mut dyn ServerHost, key: u64, stack: Option<ItemStack>) -> bool {
        let Some(player) = Self::owner(host, key) else {
            return false;
        };
        if !self.pack {
            return set_roll(host, player, stack.as_ref());
        }
        let Some(roll) = roll(host, player) else {
            return false;
        };
        let roll = with(host, &roll, BACKPACK, stack);
        set_roll(host, player, Some(&roll))
    }
}

impl PlaceProvider for Place {
    fn stack(&self, host: &mut dyn ServerHost, key: u64) -> Option<ItemStack> {
        let roll = roll(host, Self::owner(host, key)?)?;
        match self.pack {
            true => contents(host, &roll).swap_remove(BACKPACK),
            false => Some(roll),
        }
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        _: &Transaction,
        key: u64,
        resource: &ItemResource,
        amount: u32,
    ) -> u32 {
        if amount == 0 || self.stack(host, key).is_some() {
            return 0;
        }
        let stack = resource.to_stack(1);
        u32::from(stack.is_some() && self.put(host, key, stack))
    }

    fn extract(
        &self,
        host: &mut dyn ServerHost,
        _: &Transaction,
        key: u64,
        resource: &ItemResource,
        amount: u32,
    ) -> u32 {
        let here = self.stack(host, key);
        if amount == 0 || !here.is_some_and(|s| resource.matches(&s)) {
            return 0;
        }
        u32::from(self.put(host, key, None))
    }
}

/// The slots in a gear roll or a backpack. The game's own would put a thing in the first free
/// slot, whichever was asked for.
struct Inside {
    place: ItemPlace,
    pack: bool,
}

impl Inside {
    fn at(&self, host: &mut dyn ServerHost, index: usize) -> Option<ItemStack> {
        let stack = self.place.stack(host)?;
        let size = self.size(host);
        inside(host, &stack, size).into_iter().nth(index)?
    }

    fn put(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        index: usize,
        put: Option<ItemStack>,
    ) -> bool {
        let Some(holder) = self.place.stack(host) else {
            return false;
        };
        let changed = with(host, &holder, index, put);
        self.place.edit(host, tx, |stack| *stack = changed)
    }
}

impl ResourceHandler<ItemResource> for Inside {
    fn size(&self, _: &mut dyn ServerHost) -> usize {
        if self.pack { PACK_SLOTS } else { SLOTS.len() }
    }

    fn resource(&self, host: &mut dyn ServerHost, index: usize) -> Option<ItemResource> {
        Some(ItemResource::of(&self.at(host, index)?))
    }

    fn amount(&self, host: &mut dyn ServerHost, index: usize) -> u32 {
        self.at(host, index).map_or(0, |s| s.count())
    }

    fn capacity(&self, host: &mut dyn ServerHost, index: usize, resource: &ItemResource) -> u32 {
        let kind = fits(resource.as_stack());
        match self.pack {
            true if kind == Some("backpack") || index >= PACK_SLOTS => 0,
            true => match resource.value(host, &most()) {
                Some(Tag::Int(n)) => n as u32,
                _ => 64,
            },
            false => u32::from(SLOTS.get(index).is_some_and(|k| kind == Some(k))),
        }
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        index: usize,
        resource: &ItemResource,
        amount: u32,
    ) -> u32 {
        let here = self.at(host, index);
        if here.as_ref().is_some_and(|s| !resource.matches(s)) {
            return 0;
        }
        let had = here.map_or(0, |s| s.count());
        let goes = amount.min(self.capacity(host, index, resource).saturating_sub(had));
        let whole = resource.to_stack(had + goes);
        let done = goes > 0 && whole.is_some() && self.put(host, tx, index, whole);
        if done { goes } else { 0 }
    }

    fn extract(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        index: usize,
        resource: &ItemResource,
        amount: u32,
    ) -> u32 {
        let Some(here) = self.at(host, index).filter(|s| resource.matches(s)) else {
            return 0;
        };
        let comes = amount.min(here.count());
        let left = resource.to_stack(here.count() - comes);
        let done = comes > 0 && self.put(host, tx, index, left);
        if done { comes } else { 0 }
    }
}

fn most() -> ComponentId {
    ComponentId::new("minecraft:max_stack_size").expect("a component's name")
}

/// The game's short key for this player's places.
fn key(player: PlayerRef) -> u64 {
    let uuid = player.uuid();
    let key = uuid as u64;
    state(|st| st.owners.insert(key, uuid));
    key
}

// ---------------------------------------------------------------- the windows

/// The other thing for the back is the radio, which holds nothing.
fn is_pack(worn: &Option<ItemStack>) -> bool {
    worn.as_ref().and_then(name) == Some("backpack")
}

/// Opens the gear window, or the backpack if one is worn.
pub fn open(host: &mut dyn ServerHost, player: PlayerRef, pack: bool) {
    let alive = LivingRef::new(player.entity()).health(host);
    if player.is_spectator(host) == Some(true) || alive.is_none_or(|h| h <= 0.0) {
        return;
    }
    let Some(roll) = roll(host, player) else {
        return;
    };
    let key = key(player);
    let worn = contents(host, &roll);
    let pack = pack && worn.get(BACKPACK).is_some_and(is_pack);
    let (menu, title, provider, slots) = match pack {
        true => (
            PACK_MENU,
            "item.trenchline.backpack",
            PACK_PLACE,
            PACK_SLOTS,
        ),
        false => (GEAR_MENU, "screen.trenchline.gear", ROLL_PLACE, SLOTS.len()),
    };
    let places = (0..slots).map(|slot| MenuSlotPlace::ModItem {
        provider,
        key,
        slot,
    });
    show(host, player, menu, title, places.collect());
}

fn show(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    menu: &str,
    title: &str,
    places: Vec<MenuSlotPlace>,
) {
    let menus = host.menu_keys();
    let Some(found) = menus.into_iter().find(|k| k.id(host) == menu) else {
        eprintln!("trenchline: there is no menu {menu}");
        return;
    };
    let title = Text::translate(title, Vec::new());
    let window = player.open_mod_menu(host, found, title, Vec::new(), None, MenuReplace::InPlace);
    match window {
        Ok(Some(window)) => {
            if let Err(e) = player.back_mod_menu_slots(host, window, places) {
                eprintln!("trenchline: {menu} shows nothing: {e:?}");
            }
        }
        Ok(None) => {}
        Err(e) => eprintln!("trenchline: {menu} did not open: {e:?}"),
    }
}

/// A click on the column is kept for the tick: while a message is read, the player's own
/// inventory is no open menu yet.
pub fn asked(player: PlayerRef, ask: GearClick) {
    state(|st| {
        // No hand is this fast.
        if st.asks.len() < 256 {
            st.asks.push((player.uuid(), ask));
        }
    });
}

/// A click on a slot beside the inventory, or on a thing in the inventory that is to go there.
fn click(host: &mut dyn ServerHost, player: PlayerRef, ask: &GearClick) {
    let alive = LivingRef::new(player.entity()).health(host);
    if player.is_spectator(host) == Some(true) || alive.is_none_or(|h| h <= 0.0) {
        return;
    }
    let (Some(menu), Some(roll)) = (player.container_menu(host), roll(host, player)) else {
        return;
    };
    let worn = contents(host, &roll);
    let done = if ask.from_inventory {
        put_on(host, player, menu, usize::from(ask.slot), &roll, &worn)
    } else {
        let slot = usize::from(ask.slot);
        let Some(here) = worn.get(slot).cloned() else {
            return;
        };
        let carried = menu.carried(host).flatten();
        if ask.right && slot == BACKPACK && carried.is_none() && is_pack(&here) {
            open(host, player, true);
            return;
        }
        if ask.shift {
            here.is_some_and(|here| {
                let left = with(host, &roll, slot, None);
                let took = host.transaction(|host, _| {
                    let gone = set_roll(host, player, Some(&left));
                    let given = gone && player.give_stack(host, here).is_ok();
                    given.then_some(()).ok_or(())
                });
                took.is_ok()
            })
        } else {
            swap(host, player, menu, slot, &roll, here, carried)
        }
    };
    if done {
        look(host, player);
    }
}

/// What the mouse carries goes in the slot, and what was there goes to the mouse.
fn swap(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    menu: MenuRef,
    slot: usize,
    roll: &ItemStack,
    here: Option<ItemStack>,
    carried: Option<ItemStack>,
) -> bool {
    if carried
        .as_ref()
        .is_some_and(|c| fits(c) != Some(SLOTS[slot]))
        || here.is_some() && carried.as_ref().is_some_and(|c| c.count() > 1)
        || here.is_none() && carried.is_none()
    {
        return false;
    }
    let cursor = ItemPlace::PlayerCursor { menu };
    let one = carried.as_ref().map(ItemResource::of);
    let next = with(host, roll, slot, one.as_ref().and_then(|c| c.to_stack(1)));
    let done = host.transaction(|host, tx| {
        let taken = one
            .as_ref()
            .is_none_or(|c| cursor.extract(host, tx, c, 1) == 1);
        let put = here
            .as_ref()
            .is_none_or(|h| cursor.insert(host, tx, &ItemResource::of(h), 1) == 1);
        let kept = taken && put && set_roll(host, player, Some(&next));
        kept.then_some(()).ok_or(())
    });
    done.is_ok()
}

/// Moves one thing out of a slot of the inventory to where it is worn.
fn put_on(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    menu: MenuRef,
    from: usize,
    roll: &ItemStack,
    worn: &[Option<ItemStack>],
) -> bool {
    let Some(stack) = menu.slot(host, from).flatten() else {
        return false;
    };
    let Some(slot) = free(&stack, worn) else {
        return false;
    };
    let one = ItemResource::of(&stack);
    let next = with(host, roll, slot, one.to_stack(1));
    let place = ItemPlace::MenuSlot { menu, slot: from };
    let done = host.transaction(|host, tx| {
        let taken = place.extract(host, tx, &one, 1) == 1;
        let kept = taken && set_roll(host, player, Some(&next));
        kept.then_some(()).ok_or(())
    });
    done.is_ok()
}

/// Whether there is room for this among what is worn, as a client knows it.
pub fn free_for(stack: &ItemStack, worn: &[String]) -> bool {
    let empty = |i: usize| worn.get(i).is_none_or(String::is_empty);
    fits(stack).is_some_and(|kind| (0..SLOTS.len()).any(|i| SLOTS[i] == kind && empty(i)))
}

/// The first empty slot that takes this.
fn free(stack: &ItemStack, worn: &[Option<ItemStack>]) -> Option<usize> {
    let kind = fits(stack)?;
    (0..SLOTS.len()).find(|i| SLOTS[*i] == kind && worn.get(*i).is_some_and(Option::is_none))
}

struct GearMenu;

#[mod_api::horizon_part]
impl MenuPart for GearMenu {
    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container != MenuContainer::Main {
            return;
        }
        event.may_place &= SLOTS
            .get(event.slot)
            .is_some_and(|kind| fits(event.stack) == Some(kind));
        event.max_stack = 1;
    }

    fn menu_button_click(&self, host: &mut dyn ServerHost, event: &mut MenuButtonClickEvent<'_>) {
        if event.context.id == OPEN_PACK
            && let Some(player) = host.player(event.context.player)
        {
            open(host, player, true);
        }
    }

    fn menu_screen(
        &self,
        _: &dyn mod_api::ClientHost,
        _: &mut mod_api::MenuScreenEvent<'_>,
    ) -> Option<Screen> {
        Some(crate::client::kit::gear_screen())
    }

    fn menu_screen_click(
        &self,
        host: &dyn mod_api::ClientHost,
        event: &mut mod_api::MenuScreenClickEvent<'_>,
    ) -> Option<i32> {
        crate::client::kit::gear_click(host, event)
    }

    fn menu_screen_draw(
        &self,
        host: &dyn mod_api::ClientHost,
        event: &mut mod_api::MenuScreenDrawEvent<'_>,
    ) {
        crate::client::kit::gear_draw(host, event);
    }

    fn menu_screen_tooltip(
        &self,
        host: &dyn mod_api::ClientHost,
        event: &mut mod_api::MenuScreenTooltipEvent<'_>,
    ) {
        crate::client::kit::gear_tooltip(host, event);
    }
}

struct PackMenu;

#[mod_api::horizon_part]
impl MenuPart for PackMenu {
    /// A backpack in a backpack would never end.
    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container == MenuContainer::Main {
            event.may_place &= fits(event.stack) != Some("backpack");
        }
    }

    fn menu_screen(
        &self,
        _: &dyn mod_api::ClientHost,
        _: &mut mod_api::MenuScreenEvent<'_>,
    ) -> Option<Screen> {
        Some(crate::client::kit::pack_screen())
    }
}

/// The kind of slot that takes this item.
fn fits(stack: &ItemStack) -> Option<&'static str> {
    find(stack).map(|(kind, _)| kind)
}

/// The kind of slot an item goes in, and the item's name.
fn find(stack: &ItemStack) -> Option<(&'static str, &'static str)> {
    let item = stack.item();
    KEYS.get()?.fits.iter().find_map(|(kind, items)| {
        let (_, id) = items.iter().find(|(i, _)| *i == item)?;
        Some((*kind, *id))
    })
}

/// The item of this name that is worn.
pub fn item(id: &str) -> Option<ItemKey> {
    let mut all = KEYS.get()?.fits.iter().flat_map(|(_, items)| items);
    all.find(|(_, i)| *i == id).map(|(item, _)| *item)
}

/// Whether the player has this in a hand.
pub fn holds(host: &dyn ServerHost, player: PlayerRef, id: &str) -> bool {
    let living = LivingRef::new(player.entity());
    [Hand::Main, Hand::Off]
        .into_iter()
        .filter_map(|hand| living.hand_item(host, hand))
        .any(|stack| name(&stack) == Some(id))
}

pub fn name(stack: &ItemStack) -> Option<&'static str> {
    find(stack).map(|(_, name)| name)
}

// ---------------------------------------------------------------- things used in the hand

struct Backpack;

#[mod_api::horizon_part]
impl ItemPart for Backpack {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        if let HostSide::Server(host) = host {
            let player = host.player(event.player)?;
            let hand = event.hand;
            let places = (0..PACK_SLOTS).map(|slot| MenuSlotPlace::HeldItem { hand, slot });
            let places = places.collect();
            show(host, player, PACK_MENU, "item.trenchline.backpack", places);
        }
        Some(InteractionResult::Success)
    }
}

struct Whistle;

#[mod_api::horizon_part]
impl ItemPart for Whistle {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        let group = format!("{ID}:officers_whistle");
        let player = host.player(event.player)?;
        if player
            .item_cooldown_percent(host, &group)
            .is_some_and(|p| p > 0.0)
        {
            return Some(InteractionResult::Fail);
        }
        let (level, at) = (player.level(host)?, player.entity().position(host)?);
        player.set_item_cooldown(host, &group, WHISTLE_WAIT);
        let sound = "trenchline:kit.whistle";
        level.play_sound(host, sound, at, SoundSource::Players, 3.0, 1.0);
        let speed = KEYS.get()?.speed;
        for other in host.players().server_players() {
            let near = other.level(host) == Some(level)
                && other.entity().position(host).is_some_and(|p| {
                    let far = (0..3).map(|i| (p[i] - at[i]).powi(2)).sum::<f64>();
                    far <= WHISTLE_REACH.powi(2)
                });
            if near {
                let faster = ActiveEffect::new(speed, WHISTLE_TICKS, 1, false, false, true);
                LivingRef::new(other.entity()).add_effect(host, &faster);
                let line = Text::translate("message.trenchline.over_the_top", Vec::new());
                let _ = other.action_bar(host, line);
            }
        }
        Some(InteractionResult::Success)
    }
}

struct Medal;

#[mod_api::horizon_part]
impl ItemPart for Medal {
    // The game does not tell mods when one player clicks another, so this looks who is in front.
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        if let HostSide::Server(_) = host {
            let from = event.player;
            state(|st| st.awards.push(from));
        }
        Some(InteractionResult::Success)
    }
}

struct EmptyCanteen;

#[mod_api::horizon_part]
impl ItemPart for EmptyCanteen {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let player = host.player(event.player)?;
        let level = player.level(host)?;
        let eye = player.entity().eye_position(host)?;
        let [yaw, pitch] = player.entity().rotation(host)?.map(f64::from);
        let (yaw, pitch) = (yaw.to_radians(), pitch.to_radians());
        let look = [
            -yaw.sin() * pitch.cos(),
            -pitch.sin(),
            yaw.cos() * pitch.cos(),
        ];
        let end = std::array::from_fn(|i| eye[i] + look[i] * 5.0);
        let hit = level.clip(host, eye, end, ClipBlock::Outline, ClipFluid::SourceOnly)?;
        // A little further in, or the place would be on the line between two blocks.
        let inside = std::array::from_fn(|i| (hit.location[i] + look[i] * 0.02).floor() as i32);
        if hit.miss || !wet(host, level, inside) {
            return None;
        }
        let full = ItemStack::of(KEYS.get()?.canteen);
        let _ = LivingRef::new(player.entity()).set_hand_item(host, event.hand, Some(full));
        let sound = "minecraft:item.bottle.fill";
        level.play_sound(host, sound, eye, SoundSource::Players, 1.0, 0.9);
        Some(InteractionResult::Success)
    }
}

fn wet(host: &dyn Host, level: LevelRef, at: [i32; 3]) -> bool {
    let water = KEYS.get().map(|k| k.water);
    let there = level.fluid_state(host, at);
    there.is_some_and(|f| f.is_source() && Some(f.fluid) == water)
}

/// A medal in the hand, used on another player, is awarded to them.
fn award(host: &mut dyn ServerHost, giver: PlayerRef) -> Option<()> {
    let hand = LivingRef::new(giver.entity()).hand_item(host, Hand::Main)?;
    if fits(&hand) != Some("medal") {
        return None;
    }
    let to = server::pointed_at(host, giver)?;
    let names = [giver, to].map(|p| Text::literal(p.name(host).unwrap_or_default()));
    let [from, whom] = names;
    let worn = roll(host, to)?;
    let slots = contents(host, &worn);
    let Some(free) = MEDALS
        .into_iter()
        .find(|i| slots.get(*i).is_some_and(Option::is_none))
    else {
        let line = Text::translate("message.trenchline.medals_full", vec![whom]);
        let _ = giver.action_bar(host, line);
        return None;
    };
    let mut one = hand.clone();
    one.set_count(1).ok()?;
    let medal = format!("item.{ID}.{}", name(&one)?);
    let worn = with(host, &worn, free, Some(one));
    if !set_roll(host, to, Some(&worn)) {
        return None;
    }
    if giver.is_creative(host) != Some(true) {
        let _ = LivingRef::new(giver.entity()).set_hand_item(host, Hand::Main, hand.shrink(1));
    }
    let what = Text::translate(medal, Vec::new());
    let line = Text::translate("message.trenchline.awarded", vec![from, whom, what]);
    for player in host.players().server_players() {
        let _ = player.tell(host, line.clone());
    }
    if let (Some(level), Some(at)) = (to.level(host), to.entity().position(host)) {
        let sound = "minecraft:entity.player.levelup";
        level.play_sound(host, sound, at, SoundSource::Players, 1.0, 1.1);
    }
    Some(())
}

// ---------------------------------------------------------------- the parachute

/// The player pressed jump as they fell: the parachute opens. Or sneak: it goes.
pub fn pulled(player: PlayerRef, open: bool) {
    state(|st| {
        if st.pulls.len() < 256 {
            st.pulls.push((player.uuid(), open));
        }
    });
}

fn chute(host: &mut dyn ServerHost, player: PlayerRef, open: bool) {
    let me = player.entity();
    if !open {
        close(host, player);
        return;
    }
    let has = roll(host, player)
        .map(|r| contents(host, &r))
        .is_some_and(|s| s.get(CHUTE).is_some_and(Option::is_some));
    let falls = me.fall_distance(host).is_some_and(|d| d >= OPENS_AFTER);
    let free = me.on_ground(host) == Some(false)
        && me.is_in_water(host) != Some(true)
        && me.is_passenger(host) != Some(true);
    if !has || !falls || !free || state(|st| !st.open.insert(player.uuid())) {
        return;
    }
    if let Err(e) = OPEN.set(host, Holder::Player(player.uuid()), true) {
        eprintln!("trenchline: the parachute stays shut: {e:?}");
    }
    if let (Some(level), Some(at)) = (player.level(host), me.position(host)) {
        let sound = "trenchline:kit.canopy";
        level.play_sound(host, sound, at, SoundSource::Players, 1.2, 1.0);
    }
    hang(host, player);
}

/// Slows the fall for as long as the parachute is open.
fn hang(host: &mut dyn ServerHost, player: PlayerRef) {
    let Some(keys) = KEYS.get() else { return };
    let slow = ActiveEffect::new(keys.slow_falling, 12, 0, true, false, false);
    LivingRef::new(player.entity()).add_effect(host, &slow);
    player.entity().set_fall_distance(host, 0.0);
}

fn close(host: &mut dyn ServerHost, player: PlayerRef) {
    let uuid = player.uuid();
    if !state(|st| st.open.remove(&uuid)) && !floats(host, Holder::Player(uuid)) {
        return;
    }
    let _ = OPEN.set(host, Holder::Player(uuid), false);
    if let Some(keys) = KEYS.get() {
        LivingRef::new(player.entity()).remove_effect(host, keys.slow_falling);
    }
}

// ---------------------------------------------------------------- the game's events

pub fn tick(host: &mut dyn ServerHost) {
    let now = state(|st| {
        st.now += 1;
        st.now
    });
    for (uuid, open) in state(|st| std::mem::take(&mut st.pulls)) {
        let mut all = host.players().server_players().into_iter();
        if let Some(player) = all.find(|p| p.uuid() == uuid) {
            chute(host, player, open);
        }
    }
    for (uuid, ask) in state(|st| std::mem::take(&mut st.asks)) {
        let mut all = host.players().server_players().into_iter();
        if let Some(player) = all.find(|p| p.uuid() == uuid) {
            click(host, player, &ask);
        }
    }
    for uuid in state(|st| std::mem::take(&mut st.awards)) {
        let mut all = host.players().server_players().into_iter();
        if let Some(player) = all.find(|p| p.uuid() == uuid) {
            award(host, player);
        }
    }
    for player in host.players().server_players() {
        let uuid = player.uuid();
        if now.is_multiple_of(4) && state(|st| st.open.contains(&uuid)) {
            let me = player.entity();
            let down = me.on_ground(host) != Some(false)
                || me.is_in_water(host) == Some(true)
                || me.is_passenger(host) == Some(true);
            match down {
                true => close(host, player),
                false => hang(host, player),
            }
        }
        if now.is_multiple_of(LOOK) {
            look(host, player);
        }
    }
}

/// Tells everyone what this player wears, when that changed.
fn look(host: &mut dyn ServerHost, player: PlayerRef) {
    let Some(roll) = roll(host, player) else {
        return;
    };
    let slots = contents(host, &roll);
    let names = slots.iter().map(|s| s.as_ref().and_then(name));
    let names: Vec<String> = names.map(|n| n.unwrap_or_default().to_owned()).collect();
    let uuid = player.uuid();
    if state(|st| st.worn.get(&uuid) == Some(&names)) {
        return;
    }
    match WORN.set(host, Holder::Player(uuid), names.clone()) {
        Ok(_) => _ = state(|st| st.worn.insert(uuid, names)),
        Err(e) => eprintln!("trenchline: nobody sees what is worn: {e:?}"),
    }
}

fn keeps_inventory(host: &dyn ServerHost) -> bool {
    matches!(
        host.game_rule("keep_inventory"),
        Ok(GameRuleValue::Bool(true))
    )
}

/// A dead player's gear falls with everything else, and the dog tag says who they were.
pub fn drops(host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    let Some(uuid) = event.player else { return };
    if keeps_inventory(host) {
        return;
    }
    let Some(player) = host.player(uuid) else {
        return;
    };
    let Some((roll, at)) = roll(host, player).zip(player.entity().position(host)) else {
        return;
    };
    if state(|st| !st.dropped.insert(uuid)) {
        return;
    }
    let who = player.name(host).unwrap_or_default();
    let by = host.entity(event.source.causing as u32);
    let by = by.and_then(|e| e.name(host)).filter(|n| *n != who);
    for (slot, stack) in contents(host, &roll).into_iter().enumerate() {
        let Some(mut stack) = stack else { continue };
        if slot == TAG {
            stamp(host, &mut stack, &who, by.as_deref());
        }
        event
            .drops
            .push(ItemDrop::new(stack, at, [0.0, 0.2, 0.0], 20));
    }
}

/// Writes on a dog tag whose it was. One that has a name keeps it.
fn stamp(host: &dyn Host, tag: &mut ItemStack, who: &str, by: Option<&str>) {
    let words = |key: &str, with: &[&str]| {
        let mut text = Compound::default();
        let key = format!("message.{ID}.{key}");
        text.insert("translate".into(), Tag::String(key.as_str().into()));
        let with = with.iter().map(|w| Tag::String((*w).into()));
        text.insert("with".into(), Tag::List(with.collect::<Vec<_>>()));
        text.insert("italic".into(), Tag::Byte(0));
        Tag::Compound(text)
    };
    let Some(mut item) = tag.to_saved_nbt(host) else {
        return;
    };
    let mut parts = match item.get(&"components".into()) {
        Some(Tag::Compound(c)) => c.clone(),
        _ => Compound::default(),
    };
    if parts.contains_key(&"minecraft:custom_name".into()) {
        return;
    }
    let how = by.map_or_else(|| words("tag_fell", &[]), |by| words("tag_by", &[by]));
    parts.insert("minecraft:custom_name".into(), words("tag_name", &[who]));
    parts.insert("minecraft:lore".into(), Tag::List(vec![how]));
    item.insert("components".into(), Tag::Compound(parts));
    match ItemStack::from_saved_nbt(host, &item) {
        Some(stamped) => *tag = stamped,
        None => eprintln!("trenchline: a dog tag stays blank"),
    }
}

/// Someone comes back from the dead: without what they dropped.
pub fn back(host: &mut dyn ServerHost, player: u128) {
    let dropped = state(|st| {
        st.worn.remove(&player);
        st.open.remove(&player);
        st.dropped.remove(&player)
    });
    if !dropped {
        return;
    }
    if let (Some(player), Some(keys)) = (host.player(player), KEYS.get())
        && !set_roll(host, player, Some(&ItemStack::of(keys.roll)))
    {
        eprintln!("trenchline: a dead player's gear came back with them");
    }
}

pub fn logged_out(player: u128) {
    state(|st| {
        st.worn.remove(&player);
        st.open.remove(&player);
    });
}

pub fn stop() {
    state(|st| *st = State::default());
}

pub fn register(r: &mut dyn Registrar) {
    let ours = |path: &str| format!("{ID}:{path}");
    let roll = r.item_key(&ours("gear_roll"));
    let backpack = r.item_key(&ours("backpack"));
    let empty = r.item_key(&ours("empty_canteen"));
    let whistle = r.item_key(&ours("officers_whistle"));
    let fits: [(_, Vec<_>); 8] = FITS.map(|(kind, ids)| {
        let items = ids.iter().map(|id| (r.item_key(&ours(id)), *id));
        (kind, items.collect())
    });
    let medals = &fits[5].1;
    for (medal, _) in medals {
        r.item_part(*medal, Medal);
    }
    let _ = KEYS.set(Keys {
        roll,
        fits: fits.into(),
        canteen: r.item_key(&ours("canteen")),
        slow_falling: r.effect_key("minecraft:slow_falling"),
        speed: r.effect_key("minecraft:speed"),
        water: r.fluid_key("minecraft:water"),
    });
    for (id, pack) in [("gear_roll", false), ("backpack", true)] {
        r.item_capability_before_game(&ITEM_ITEMS, &ours(id), move |_, place| {
            let place = place.clone();
            Some(Box::new(Inside { place, pack }))
        });
    }
    r.place_provider(ROLL_PLACE, Arc::new(Place { pack: false }));
    r.place_provider(PACK_PLACE, Arc::new(Place { pack: true }));
    r.item_part(backpack, Backpack);
    r.item_part(whistle, Whistle);
    r.item_part(empty, EmptyCanteen);
    r.menu_part(GEAR_MENU, GearMenu);
    r.menu_part(PACK_MENU, PackMenu);
    let pictures = SLOTS.iter().enumerate();
    let extras = pictures.fold(ScreenExtras::new(), |e, (slot, kind)| {
        e.slot_icon(slot, format!("{ID}:gear/{kind}"))
    });
    r.menu_screen_extras(GEAR_MENU, extras);
}
