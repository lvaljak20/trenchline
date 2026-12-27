//! The mod's items in the game: which gun a stack is, the rounds and attachments kept in it, and
//! what the Weapon Station makes of what.

use std::sync::OnceLock;

use mod_api::item::item_stack::{Component, ItemStack};
use mod_api::{BlockKey, Compound, ItemKey, Registrar, Tag};

use crate::attachments::ATTACHMENTS;
use crate::engine::craft::Recipe;
use crate::engine::fit::{self, Attachment, Slot};
use crate::engine::spec::GunSpec;
use crate::recipes::RECIPES;
use crate::weapons::GUNS;

pub struct Gun {
    /// The gun with nothing on it. `fitted` gives what a stack's gun really does.
    pub base: &'static GunSpec,
    pub item: ItemKey,
    pub ammo: ItemKey,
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

pub struct Catalog {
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
        ammo: r.item_key(&ours(base.ammo)),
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
    let _ = CATALOG.set(Catalog {
        guns,
        parts,
        makings,
        station: r.block_key(&ours("weapon_station")),
        bench: r.block_key(&ours("attachment_bench")),
    });
}

pub fn gun(stack: &ItemStack) -> Option<&'static Gun> {
    let item = stack.item();
    catalog()?.guns.iter().find(|g| g.item == item)
}

pub fn part(stack: &ItemStack) -> Option<&'static Part> {
    let item = stack.item();
    catalog()?.parts.iter().find(|p| p.item == item)
}

/// The gun a stack is, with what is fitted to it.
pub fn fitted(stack: &ItemStack) -> Option<(&'static Gun, GunSpec)> {
    let gun = gun(stack)?;
    Some((gun, fit::fitted(gun.base, attachments(stack))))
}

const ROUNDS: &str = "trenchline_rounds";
const PARTS: &str = "trenchline_attachments";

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

/// The rounds in the gun. A new gun is empty.
pub fn rounds(stack: &ItemStack, spec: &GunSpec) -> u32 {
    let data = stack.get(&CustomData);
    let rounds = match data.as_ref().and_then(|c| c.get(&ROUNDS.into())) {
        Some(Tag::Int(n)) => u32::try_from(*n).unwrap_or(0),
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
struct ModelData;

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
    model.insert("strings".into(), Tag::List(names.to_vec().into()));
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
