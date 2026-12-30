//! The mod's items in the game: which gun a stack is, the rounds and attachments kept in it, and
//! what the Weapon Station makes of what.

use std::sync::OnceLock;

use mod_api::item::item_stack::{Component, ItemStack};
use mod_api::{BlockKey, Compound, ItemKey, Registrar, Tag};

use crate::attachments::ATTACHMENTS;
use crate::engine::craft::Recipe;
use crate::engine::fit::{self, Attachment, Slot};
use crate::engine::load::Load;
use crate::engine::spec::GunSpec;
use crate::engine::thrown::Grenade;
use crate::grenades::{CLOTHES, GRENADES, NOTED};
use crate::recipes::RECIPES;
use crate::weapons::GUNS;

pub struct Gun {
    /// The gun with nothing on it. `fitted` gives what a stack's gun really does.
    pub base: &'static GunSpec,
    pub item: ItemKey,
    /// The items of the rounds it takes, in the order of `Load::ALL`.
    loads: [Option<ItemKey>; 4],
}

impl Gun {
    /// The item of these rounds, if they are made for this gun.
    pub fn rounds_of(&self, load: Load) -> Option<ItemKey> {
        self.loads[load as usize]
    }
}

pub struct Part {
    pub spec: &'static Attachment,
    pub item: ItemKey,
}

pub struct Making {
    pub recipe: &'static Recipe,
    pub result: ItemKey,
    /// For each cost, the items that will do.
    pub cost: Vec<Vec<ItemKey>>,
}

pub struct Flare {
    pub item: ItemKey,
    pub colour: [f32; 3],
    /// Whether it lights the ground below, and is no mere signal.
    pub lights_ground: bool,
}

pub struct Gear {
    pub flare_pistol: ItemKey,
    pub flares: [Flare; 3],
    pub mask: ItemKey,
    pub horse_mask: ItemKey,
    /// The hoods, the smocks and the trousers, for every terrain.
    pub ghillie: [Vec<ItemKey>; 3],
}

/// The seconds in gas that a mask's filter lasts: its durability in weapons/gear.json.
pub const MASK_SECONDS: u32 = 300;

pub struct Catalog {
    pub grenades: Vec<(ItemKey, &'static Grenade)>,
    pub gear: Gear,
    /// In the order of `CLOTHES`.
    pub clothes: Vec<ItemKey>,
    /// The items that a line under their name explains.
    pub noted: Vec<(ItemKey, &'static str)>,
    pub guns: Vec<Gun>,
    pub parts: Vec<Part>,
    pub makings: Vec<Making>,
    pub station: BlockKey,
    pub bench: BlockKey,
}

static CATALOG: OnceLock<Catalog> = OnceLock::new();

pub fn catalog() -> Option<&'static Catalog> {
    CATALOG.get()
}

pub fn register(r: &mut dyn Registrar) {
    let ours = |path: &str| format!("{}:{path}", crate::ID);
    let guns = GUNS.iter().map(|base| Gun {
        base,
        item: r.item_key(&ours(base.id)),
        loads: Load::ALL.map(|l| {
            let id = format!("{}{}", base.ammo, l.suffix());
            let made = RECIPES.iter().any(|r| r.result == id);
            made.then(|| r.item_key(&ours(&id)))
        }),
    });
    let guns = guns.collect();
    let parts = ATTACHMENTS.iter().map(|spec| Part {
        spec,
        item: r.item_key(&ours(spec.id)),
    });
    let parts = parts.collect();
    let makings = RECIPES.iter().map(|recipe| Making {
        recipe,
        result: r.item_key(&ours(recipe.result)),
        cost: recipe
            .cost
            .iter()
            .map(|c| c.items.iter().map(|i| r.item_key(i)).collect())
            .collect(),
    });
    let makings = makings.collect();
    let grenades = GRENADES.iter().map(|g| (r.item_key(&ours(g.id)), g));
    let grenades = grenades.collect();
    let mut flare = |id: &str, colour, lights_ground| Flare {
        item: r.item_key(&ours(id)),
        colour,
        lights_ground,
    };
    let flares = [
        flare("white_flare", [1.0, 0.97, 0.85], true),
        flare("red_flare", [1.0, 0.12, 0.08], false),
        flare("green_flare", [0.15, 1.0, 0.25], false),
    ];
    let gear = Gear {
        flare_pistol: r.item_key(&ours("flare_pistol")),
        flares,
        mask: r.item_key(&ours("gas_mask")),
        horse_mask: r.item_key(&ours("horse_gas_mask")),
        ghillie: ["_hood", "_smock", "_trousers"].map(|piece| {
            let suits = NOTED.iter().filter(|id| id.starts_with("ghillie_"));
            let ours = suits.filter(|id| id.ends_with(piece));
            ours.map(|id| r.item_key(&format!("{}:{id}", crate::ID)))
                .collect()
        }),
    };
    let _ = CATALOG.set(Catalog {
        grenades,
        gear,
        clothes: CLOTHES.iter().map(|id| r.item_key(&ours(id))).collect(),
        noted: NOTED
            .iter()
            .map(|id| (r.item_key(&ours(id)), *id))
            .collect(),
        guns,
        parts,
        makings,
        station: r.block_key(&ours("weapon_station")),
        bench: r.block_key(&ours("attachment_bench")),
    });
}

/// The item of ours with this path, if a line under its name explains it.
pub fn path(id: &str) -> Option<ItemKey> {
    let noted = &catalog()?.noted;
    let noted = noted.iter().find(|(_, i)| *i == id).map(|(item, _)| *item);
    noted.or_else(|| rounds_called(id))
}

/// The item of these rounds: `rifle_round_tracer`.
fn rounds_called(id: &str) -> Option<ItemKey> {
    let guns = catalog()?.guns.iter();
    let mut loads = guns.flat_map(|g| Load::ALL.map(|l| (g.base.ammo, l, g.rounds_of(l))));
    let called = |ammo: &str, l: Load| id.strip_prefix(ammo) == Some(l.suffix());
    loads.find_map(|(ammo, l, item)| item.filter(|_| called(ammo, l)))
}

pub fn gun(stack: &ItemStack) -> Option<&'static Gun> {
    let item = stack.item();
    catalog()?.guns.iter().find(|g| g.item == item)
}

pub fn part(stack: &ItemStack) -> Option<&'static Part> {
    let item = stack.item();
    catalog()?.parts.iter().find(|p| p.item == item)
}

pub fn grenade(stack: &ItemStack) -> Option<&'static Grenade> {
    let item = stack.item();
    let found = catalog()?.grenades.iter().find(|(i, _)| *i == item)?;
    Some(found.1)
}

pub fn flare(stack: &ItemStack) -> Option<&'static Flare> {
    let item = stack.item();
    catalog()?.gear.flares.iter().find(|f| f.item == item)
}

/// The gun a stack is, with what is fitted to it.
pub fn fitted(stack: &ItemStack) -> Option<(&'static Gun, GunSpec)> {
    let gun = gun(stack)?;
    let mut spec = fit::fitted(gun.base, attachments(stack));
    let load = load(stack);
    if gun.rounds_of(load).is_some() {
        load.change(&mut spec);
    }
    if spec.selects && is_single(stack) {
        spec.single();
    }
    Some((gun, spec))
}

const ROUNDS: &str = "trenchline_rounds";
const LOAD: &str = "trenchline_load";
const PARTS: &str = "trenchline_attachments";
const SINGLE: &str = "trenchline_single";

/// `minecraft:custom_data`. The game keeps and syncs it with the item, wherever the item goes.
struct CustomData;

impl Component for CustomData {
    type Value = Compound;

    fn id(&self) -> &str {
        "minecraft:custom_data"
    }

    fn decode(&self, value: &Tag) -> Option<Compound> {
        match value {
            Tag::Compound(c) => Some(c.clone()),
            _ => None,
        }
    }

    fn encode(&self, value: Compound) -> Tag {
        Tag::Compound(value)
    }
}

/// What mods keep in an item.
pub fn data(stack: &ItemStack) -> Compound {
    stack.get(&CustomData).unwrap_or_default()
}

pub fn set_data(stack: &mut ItemStack, data: Compound) {
    if let Err(e) = stack.set(&CustomData, data) {
        eprintln!("trenchline: could not write an item's data: {e:?}");
    }
}

/// The kind of round the gun is loaded with, or was last.
fn load(stack: &ItemStack) -> Load {
    match data(stack).get(&LOAD.into()) {
        Some(Tag::Int(n)) => Load::from_number(*n),
        _ => Load::Ball,
    }
}

/// Whether the gun's lever stands at single shots.
fn is_single(stack: &ItemStack) -> bool {
    matches!(data(stack).get(&SINGLE.into()), Some(Tag::Byte(1)))
}

/// Turns the gun's lever.
pub fn turn_lever(stack: &mut ItemStack) {
    let single = !is_single(stack);
    let mut data = data(stack);
    data.insert(SINGLE.into(), Tag::Byte(i8::from(single)));
    set_data(stack, data);
}

/// Empties the gun, to load it with these.
pub fn set_load(stack: &mut ItemStack, load: Load) {
    let mut data = data(stack);
    data.insert(LOAD.into(), Tag::Int(load.number()));
    data.insert(ROUNDS.into(), Tag::Int(0));
    set_data(stack, data);
}

/// The rounds in the gun. A new gun is empty.
pub fn rounds(stack: &ItemStack, spec: &GunSpec) -> u32 {
    let data = stack.get(&CustomData);
    let rounds = match data.as_ref().and_then(|c| c.get(&ROUNDS.into())) {
        Some(Tag::Int(n)) => u32::try_from(*n).unwrap_or(0),
        _ if spec.once() => 1,
        _ => 0,
    };
    rounds.min(spec.magazine)
}

/// Sets the rounds and keeps whatever else is in the item's data.
pub fn set_rounds(stack: &mut ItemStack, rounds: u32) {
    let mut data = stack.get(&CustomData).unwrap_or_default();
    data.insert(ROUNDS.into(), Tag::Int(rounds as i32));
    if let Err(e) = stack.set(&CustomData, data) {
        eprintln!("trenchline: could not write a gun's rounds: {e:?}");
    }
}

/// What is fitted to the gun. A part that no longer fits it is left out.
pub fn attachments(stack: &ItemStack) -> Vec<&'static Attachment> {
    let (Some(gun), Some(data)) = (gun(stack), stack.get(&CustomData)) else {
        return Vec::new();
    };
    let Some(Tag::Compound(parts)) = data.get(&PARTS.into()) else {
        return Vec::new();
    };
    let named = Slot::ALL
        .iter()
        .filter_map(|slot| match parts.get(&slot.name().into()) {
            Some(Tag::String(id)) => {
                let id = id.to_string_lossy();
                ATTACHMENTS.iter().find(|a| a.slot == *slot && *a.id == *id)
            }
            _ => None,
        });
    named.filter(|a| a.goes_on(gun.base)).collect()
}

/// `minecraft:custom_model_data`: one string a slot, which the item's model picks its parts by.
pub struct ModelData;

impl Component for ModelData {
    type Value = Compound;

    fn id(&self) -> &str {
        "minecraft:custom_model_data"
    }

    fn decode(&self, value: &Tag) -> Option<Compound> {
        CustomData.decode(value)
    }

    fn encode(&self, value: Compound) -> Tag {
        Tag::Compound(value)
    }
}

/// Fits exactly these parts.
pub fn set_attachments(stack: &mut ItemStack, parts: &[&Attachment]) {
    let on = |slot: Slot| parts.iter().find(|a| a.slot == slot).map(|a| a.id);
    let mut named = Compound::default();
    for slot in Slot::ALL {
        if let Some(id) = on(slot) {
            named.insert(slot.name().into(), Tag::String(id.into()));
        }
    }
    let names = Slot::ALL.map(|slot| Tag::String(on(slot).unwrap_or("").into()));
    let mut data = stack.get(&CustomData).unwrap_or_default();
    data.insert(PARTS.into(), Tag::Compound(named));
    let mut model = Compound::default();
    model.insert("strings".into(), Tag::List(names.to_vec()));
    let written = stack
        .set(&CustomData, data)
        .and_then(|()| stack.set(&ModelData, model));
    if let Err(e) = written {
        eprintln!("trenchline: could not write a gun's attachments: {e:?}");
    }
}

/// `count` of `item`, in as many stacks as `most` to a stack needs.
pub fn stacks(item: ItemKey, mut count: u32, most: u32) -> Vec<ItemStack> {
    let mut out = Vec::new();
    while count > 0 {
        let n = count.min(most.max(1));
        let mut stack = ItemStack::of(item);
        if n > 1 && stack.grow(n - 1).is_err() {
            return out;
        }
        out.push(stack);
        count -= n;
    }
    out
}

/// The place in `CLOTHES` of what is worn on the body or legs.
pub fn clothes(stack: &ItemStack) -> Option<usize> {
    let item = stack.item();
    catalog()?.clothes.iter().position(|i| *i == item)
}

/// The item's path, when a line under its name says what it is for.
pub fn noted(stack: &ItemStack) -> Option<&'static str> {
    let item = stack.item();
    let noted = &catalog()?.noted;
    noted.iter().find(|(i, _)| *i == item).map(|(_, id)| *id)
}

#[cfg(test)]
mod tests {
    use super::MASK_SECONDS;
    use crate::grenades::NOTED;

    /// The bar on the mask must be empty when its filter is.
    #[test]
    fn a_mask_lasts_as_long_as_its_item_says() {
        let item = include_str!("../data/trenchline/horizon/item/gas_mask.json");
        assert!(item.contains(&format!("\"minecraft:max_damage\": {MASK_SECONDS},")));
    }
    #[test]
    fn every_ghillie_suit_is_whole() {
        let pieces = |end: &str| {
            let suits = NOTED.iter().filter(|id| id.starts_with("ghillie_"));
            suits.filter(|id| id.ends_with(end)).count()
        };
        assert!(pieces("_hood") >= 5);
        assert_eq!(pieces("_hood"), pieces("_smock"));
        assert_eq!(pieces("_hood"), pieces("_trousers"));
    }
}
