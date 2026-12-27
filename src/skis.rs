//! Skis: a thing that stands on the ground. Used, they go under the player's feet; when the player
//! gets off they stand there again. The entity on the ground is what is clicked; the game draws no
//! entity of a mod's own, so an item display in the same place shows them.
//!
//! The gliding is the client's (`client::ski`), as walking is.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock};

use mod_api::item::item_stack::ItemStack;
use mod_api::{
    AttachmentCodec, AttachmentError, AttachmentStore, AttachmentType, AttributeModifier,
    AttributeOperation, Compound, EntityRef, EntitySpawn, EntityTypeKey, GeneralEntityCategory,
    GeneralSavePolicy, Holder, Host, HostSide, Identifier, InteractionResult, ItemKey, ItemPart,
    LevelRef, LivingRef, ModifierLifetime, ParticleKey, ParticleOptions, PlayerRef, Registrar,
    ServerHost, SoundSource, SpawnBody, Tag, UseOnEvent,
};

use crate::ID;

/// The entity's id, and the item's.
pub const SKIS: &str = "trenchline:skis";
/// Wide enough to point at easily.
const SIZE: [f64; 2] = [1.1, 0.3];
/// Ticks between two looks for skis that lost the ground under them, how far from a player they
/// are looked for, and how far they fall in that time.
const SETTLE: u64 = 10;
const NEAR: f64 = 40.0;
const FALL: f64 = 6.0;
/// Marks the displays that show skis, and how near they are to the skis they show.
const SHOWS: &str = "trenchline.skis";
const TOGETHER: f64 = 0.4;
/// What skis do for who is on them: they take a whole block of snow, and land softly.
const HELP: [(&str, f64); 2] = [
    ("minecraft:step_height", 0.5),
    ("minecraft:safe_fall_distance", 5.0),
];
/// Snow flies from skis faster than this, in blocks a tick.
const SPRAY: f64 = 0.3;
/// More than this in a tick is a teleport.
const LEAP: f64 = 4.0;

struct Keys {
    item: ItemKey,
    entity: EntityTypeKey,
    display: EntityTypeKey,
    snow: ParticleKey,
}

static KEYS: OnceLock<Keys> = OnceLock::new();

/// On a player who is on skis. Saved with the player, and known to every client.
static ON: AttachmentType<bool> = AttachmentType {
    namespace: ID,
    name: "on_skis",
    default: || false,
    codec: Some(AttachmentCodec { encode, decode }),
    copy_on_death: false,
    sync: true,
};

fn encode(on: &bool) -> Result<Compound, AttachmentError> {
    let mut out = Compound::default();
    out.insert("on".into(), Tag::Byte(i8::from(*on)));
    Ok(out)
}

fn decode(data: &Compound) -> Result<bool, AttachmentError> {
    match data.get(&"on".into()) {
        Some(Tag::Byte(v)) => Ok(*v != 0),
        _ => Err(AttachmentError::Decode),
    }
}

/// Where each skier was a tick ago.
static WAS: Mutex<Option<HashMap<u128, [f64; 3]>>> = Mutex::new(None);

static NOW: AtomicU64 = AtomicU64::new(0);

/// Never held while the game is called, as the game may call the mod back.
fn was() -> MutexGuard<'static, Option<HashMap<u128, [f64; 3]>>> {
    WAS.lock().unwrap_or_else(|e| e.into_inner())
}

/// Whether this one is on skis, on either side.
pub fn on<S: AttachmentStore + ?Sized>(store: &mut S, who: Holder) -> bool {
    matches!(ON.get_existing(store, who), Ok(Some(true)))
}

struct Item;

#[mod_api::horizon_part]
impl ItemPart for Item {
    /// Skis are put down on top of a block, pointed the way the player looks.
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        if event.hit.face != [0, 1, 0] {
            return None;
        }
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        let player = host.player(event.player)?;
        if player.may_build(host) == Some(false) {
            return Some(InteractionResult::Fail);
        }
        let level = player.level(host)?;
        let [yaw, _] = player.entity().rotation(host)?;
        if !stand(host, level, event.hit.point, yaw) {
            return Some(InteractionResult::Fail);
        }
        if player.is_creative(host) != Some(true) {
            let left = event.stack.clone().shrink(1);
            let _ = LivingRef::new(player.entity()).set_hand_item(host, event.hand, left);
        }
        let sound = "minecraft:block.snow.place";
        level.play_sound(host, sound, event.hit.point, SoundSource::Players, 1.0, 0.9);
        Some(InteractionResult::Success)
    }
}

fn stand(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3], yaw: f32) -> bool {
    let mut spawn = EntitySpawn::new(SpawnBody::General);
    spawn.rotation = Some([yaw, 0.0]);
    let stands = level.spawn_entity(host, SKIS, at, &spawn).is_some();
    if stands {
        show(host, level, at, yaw);
    }
    stands
}

/// Shows the pair that a player carries upright, laid down with its tips the way of `yaw`.
fn show(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3], yaw: f32) {
    let floats = |v: &[f32]| Tag::List(v.iter().map(|v| Tag::Float(v.to_bits())).collect());
    let mut item = Compound::default();
    item.insert("id".into(), Tag::String(SKIS.into()));
    item.insert("count".into(), Tag::Int(1));
    // A quarter turn onto the back, after the half turn that the game gives every shown item.
    let turn = std::f32::consts::FRAC_1_SQRT_2;
    let mut laid = Compound::default();
    laid.insert("left_rotation".into(), floats(&[0.0, turn, turn, 0.0]));
    laid.insert("right_rotation".into(), floats(&[0.0, 0.0, 0.0, 1.0]));
    laid.insert("translation".into(), floats(&[0.0, 0.025, 0.0]));
    laid.insert("scale".into(), floats(&[1.0; 3]));
    let mut data = Compound::default();
    data.insert("item".into(), Tag::Compound(item));
    data.insert("item_display".into(), Tag::String("none".into()));
    data.insert("transformation".into(), Tag::Compound(laid));
    data.insert("Rotation".into(), floats(&[yaw, 0.0]));
    data.insert("Tags".into(), Tag::List(vec![Tag::String(SHOWS.into())]));
    let dimension = level.dimension_id();
    if host
        .summon(dimension, "minecraft:item_display", at, data)
        .is_none()
    {
        eprintln!("trenchline: skis at {at:?} are not seen");
    }
}

/// Takes skis off the ground, with what shows them. False when someone else was faster.
fn clear(host: &mut dyn ServerHost, level: LevelRef, skis: EntityRef, at: [f64; 3]) -> bool {
    if !skis.discard(host) {
        return false;
    }
    for shown in near(host, level, at, TOGETHER).1 {
        shown.discard(host);
    }
    true
}

/// The skis around a place, and the displays that show some.
fn near(
    host: &dyn Host,
    level: LevelRef,
    at: [f64; 3],
    far: f64,
) -> (Vec<EntityRef>, Vec<EntityRef>) {
    let Some(keys) = KEYS.get() else {
        return Default::default();
    };
    let all = level.entities_in(host, at.map(|v| v - far), at.map(|v| v + far));
    let (mut skis, mut shown) = (Vec::new(), Vec::new());
    for e in all.unwrap_or_default() {
        let kind = e.kind(host);
        if kind == Some(keys.entity) {
            skis.push(e);
        } else if kind == Some(keys.display)
            && e.tags(host).is_some_and(|t| t.iter().any(|t| t == SHOWS))
        {
            shown.push(e);
        }
    }
    (skis, shown)
}

/// Skis were used: the player gets on, or sneaking takes them along.
pub fn used(host: &mut dyn ServerHost, player: PlayerRef, skis: EntityRef) {
    let me = Holder::Player(player.uuid());
    if player.entity().is_shift_key_down(host) == Some(true) {
        take(host, player, skis);
        return;
    }
    let rides = player.entity().is_passenger(host) == Some(true);
    if on(host, me) || rides {
        return;
    }
    let (Some(level), Some(at)) = (player.level(host), skis.position(host)) else {
        return;
    };
    // First gone, so that no two players get on the same skis.
    if !clear(host, level, skis, at) {
        return;
    }
    if let Err(e) = ON.set(host, me, true) {
        eprintln!("trenchline: could not get on skis: {e:?}");
        level_drop(host, level, at);
        return;
    }
    let _ = player.entity().teleport_to(host, at, None);
    let sound = "minecraft:item.armor.equip_leather";
    level.play_sound(host, sound, at, SoundSource::Players, 1.0, 0.9);
}

/// Skis were hit: they come off the ground as an item.
pub fn hit(host: &mut dyn ServerHost, player: PlayerRef, skis: EntityRef) {
    let (Some(level), Some(at)) = (player.level(host), skis.position(host)) else {
        return;
    };
    if player.may_build(host) == Some(false) || !clear(host, level, skis, at) {
        return;
    }
    if player.is_creative(host) != Some(true) {
        level_drop(host, level, at);
    }
    let sound = "minecraft:block.wood.break";
    level.play_sound(host, sound, at, SoundSource::Players, 0.8, 1.3);
}

fn take(host: &mut dyn ServerHost, player: PlayerRef, skis: EntityRef) {
    let (Some(keys), Some(level), Some(at)) = (KEYS.get(), player.level(host), skis.position(host))
    else {
        return;
    };
    if player.may_build(host) != Some(false) && clear(host, level, skis, at) {
        let _ = player.give_stack(host, ItemStack::of(keys.item));
    }
}

fn level_drop(host: &mut dyn ServerHost, level: LevelRef, [x, y, z]: [f64; 3]) {
    if let Some(keys) = KEYS.get() {
        let _ = level.spawn_item(host, x, y + 0.2, z, ItemStack::of(keys.item), 10);
    }
}

/// The skis stand where the player is, and the player beside nothing: on foot again.
fn get_off(host: &mut dyn ServerHost, player: PlayerRef) {
    let me = Holder::Player(player.uuid());
    if ON.remove(host, me).is_err() {
        return;
    }
    help(host, player, false);
    let (Some(level), Some(at)) = (player.level(host), player.entity().position(host)) else {
        return;
    };
    let yaw = player.entity().rotation(host).map_or(0.0, |[yaw, _]| yaw);
    if !stand(host, level, at, yaw) {
        level_drop(host, level, at);
    }
    let sound = "minecraft:item.armor.unequip_wolf";
    level.play_sound(host, sound, at, SoundSource::Players, 1.0, 0.9);
}

fn help(host: &mut dyn ServerHost, player: PlayerRef, give: bool) {
    let living = LivingRef::new(player.entity());
    let Ok(id) = Identifier::parse(&format!("{ID}:on_skis")) else {
        return;
    };
    for (attribute, amount) in HELP {
        if give {
            let help = AttributeModifier::new(id.clone(), amount, AttributeOperation::AddValue);
            living.replace_attribute_modifier(host, attribute, help, ModifierLifetime::Transient);
        } else {
            living.remove_attribute_modifier(host, attribute, &id);
        }
    }
}

pub fn tick(host: &mut dyn ServerHost) {
    let now = NOW.fetch_add(1, Ordering::Relaxed);
    for player in host.players().server_players() {
        if on(host, Holder::Player(player.uuid())) {
            tick_skier(host, player, now);
        } else if let Some(all) = was().as_mut() {
            all.remove(&player.uuid());
        }
        if now.is_multiple_of(SETTLE) {
            settle(host, player);
        }
    }
}

fn tick_skier(host: &mut dyn ServerHost, player: PlayerRef, now: u64) {
    let body = player.entity();
    let Some(at) = body.position(host) else {
        return;
    };
    let before = was().get_or_insert_default().insert(player.uuid(), at);
    let done = body.is_shift_key_down(host) == Some(true)
        || body.is_passenger(host) == Some(true)
        || body.is_in_water(host) == Some(true)
        || player.is_spectator(host) == Some(true)
        || LivingRef::new(body).alive(host) == Some(false);
    if done {
        was().get_or_insert_default().remove(&player.uuid());
        get_off(host, player);
        return;
    }
    // Not saved with the player, so given again after each loading.
    if before.is_none() {
        help(host, player, true);
    }
    let (Some(before), Some(level), Some(keys)) = (before, player.level(host), KEYS.get()) else {
        return;
    };
    let speed = (at[0] - before[0]).hypot(at[2] - before[2]);
    if !(SPRAY..LEAP).contains(&speed) || body.on_ground(host) != Some(true) {
        return;
    }
    let snow = ParticleOptions::simple(keys.snow);
    let low = [at[0], at[1] + 0.1, at[2]];
    let count = if speed > 2.0 * SPRAY { 4 } else { 2 };
    level.send_particles(host, &snow, None, low, [0.25, 0.05, 0.25], 0.03, count);
    if now.is_multiple_of(6) {
        let (loud, pitch) = ((0.25 + speed * 0.4) as f32, (0.6 + speed * 0.5) as f32);
        let sound = "minecraft:block.snow.step";
        level.play_sound(host, sound, at, SoundSource::Players, loud, pitch);
    }
}

/// Skis with nothing under them come down. Those on the ground do not move by this. What shows them
/// goes along, and is made or taken away where the one is without the other.
fn settle(host: &mut dyn ServerHost, player: PlayerRef) {
    let (Some(level), Some(at)) = (player.level(host), player.entity().position(host)) else {
        return;
    };
    let (skis, mut shown) = near(host, level, at, NEAR);
    for e in skis {
        let Some(from) = e.position(host) else {
            continue;
        };
        e.move_self(host, [0.0, -FALL, 0.0]);
        let to = e.position(host).unwrap_or(from);
        let its = shown.iter().position(|d| {
            d.position(host)
                .is_some_and(|p| (0..3).all(|i| (p[i] - from[i]).abs() < TOGETHER))
        });
        if let Some(i) = its {
            let its = shown.swap_remove(i);
            if to != from {
                its.teleport_to(host, to, None);
            }
        } else if !beyond(from, at) {
            let yaw = e.rotation(host).map_or(0.0, |[yaw, _]| yaw);
            show(host, level, to, yaw);
        }
    }
    for lost in shown {
        if lost.position(host).is_some_and(|p| !beyond(p, at)) {
            lost.discard(host);
        }
    }
}

/// So near the edge of what is looked at that the other half may lie past it.
fn beyond(p: [f64; 3], at: [f64; 3]) -> bool {
    (0..3).any(|i| (p[i] - at[i]).abs() > NEAR - 2.0 * TOGETHER - SIZE[0])
}

pub fn logged_out(player: u128) {
    if let Some(all) = was().as_mut() {
        all.remove(&player);
    }
}

pub fn stop() {
    *was() = None;
}

pub fn register(r: &mut dyn Registrar) {
    let made = r
        .declare_general_entity(
            "skis",
            GeneralEntityCategory::Misc,
            SIZE[0],
            SIZE[1],
            GeneralSavePolicy::Save,
            true,
            8,
            2,
            1,
            &[],
        )
        .and_then(|()| r.set_general_entity_pickable("skis", true));
    if let Err(e) = made {
        eprintln!("trenchline: no skis: {e:?}");
    }
    let item = r.item_key(SKIS);
    r.item_part(item, Item);
    let _ = KEYS.set(Keys {
        item,
        entity: r.entity_type_key(SKIS),
        display: r.entity_type_key("minecraft:item_display"),
        snow: r.particle_key("minecraft:snowflake"),
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn being_on_skis_is_saved_and_read_back() {
        for on in [true, false] {
            assert_eq!(decode(&encode(&on).unwrap()).unwrap(), on);
        }
        assert!(decode(&Compound::default()).is_err());
    }

    /// They are placed on the ground, not worn.
    #[test]
    fn skis_are_no_clothes() {
        let item = include_str!("../data/trenchline/horizon/item/skis.json");
        assert!(!item.contains("equippable"));
    }
}
