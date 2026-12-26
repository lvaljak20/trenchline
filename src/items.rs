//! The mod's items in the game: which gun a stack is, and the rounds kept in it.

use std::sync::OnceLock;

use mod_api::item::item_stack::{Component, ItemStack};
use mod_api::{Compound, ItemKey, Registrar, Tag};

use crate::engine::spec::GunSpec;
use crate::weapons::GUNS;

pub struct Gun {
    pub spec: &'static GunSpec,
    pub item: ItemKey,
    pub ammo: ItemKey,
}

static CATALOG: OnceLock<Vec<Gun>> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let mut key = |path: &str| r.item_key(&format!("{}:{path}", crate::ID));
    let guns = GUNS
        .iter()
        .map(|spec| Gun {
            spec,
            item: key(spec.id),
            ammo: key(spec.ammo),
        })
        .collect();
    let _ = CATALOG.set(guns);
}

pub fn gun(stack: &ItemStack) -> Option<&'static Gun> {
    let item = stack.item();
    CATALOG.get()?.iter().find(|g| g.item == item)
}

const ROUNDS: &str = "trenchline_rounds";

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
