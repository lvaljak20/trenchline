//! Messenger pigeons. As the real ones did, they only fly home: a pigeon is given a loft, carried
//! off, and let go with a letter, which it takes to that loft.
//!
//! A letter on its way is saved with the world, so neither it nor the pigeon is lost if the game
//! closes. The bird one sees leaving is an item entity nobody can pick up, as a grenade is.

use std::sync::{Mutex, MutexGuard, OnceLock};

use mod_api::item::item_stack::ItemStack;
use mod_api::{
    AttachmentCodec, AttachmentError, AttachmentType, BlockKey, BlockPart, Compound, EntityRef,
    Hand, Holder, HostSide, HostTransaction, ITEMS, InteractionResult, ItemKey, ItemPart,
    ItemResource, LevelRef, LivingRef, PlayerRef, Registrar, ServerHost, SoundSource, Tag, Text,
    UseItemEvent, UseItemOnEvent,
};

use crate::engine::ballistics::V3;
use crate::field::tell_near;
use crate::{ID, items, thrown};

/// Blocks a pigeon flies in a tick: some 60 km an hour.
const SPEED: f64 = 0.85;
/// Ticks one sees it fly away, and in which it can be shot down.
const SEEN: i64 = 80;
/// Its climb and its speed over the ground while it is seen, in blocks a tick.
const CLIMB: f64 = 0.22;
const AWAY: f64 = 0.38;
/// How near a bullet must pass, in blocks.
const HIT: f64 = 0.6;
/// Ticks between two looks at the letters on their way.
const LOOK: i64 = 20;
/// The most letters on their way in one dimension.
const MOST: usize = 256;
/// What a pigeon can carry.
const LETTERS: [&str; 6] = [
    "minecraft:paper",
    "minecraft:writable_book",
    "minecraft:written_book",
    "minecraft:book",
    "minecraft:map",
    "minecraft:filled_map",
];
const HOME: &str = "trenchline_home";
const DIMENSION: &str = "trenchline_home_dimension";

/// One pigeon on its way home.
#[derive(Debug, Clone, PartialEq)]
struct Flight {
    id: i64,
    to: [i32; 3],
    due: i64,
    /// The pigeon and what it carries, as the game saves items.
    items: Vec<Compound>,
}

#[allow(clippy::ptr_arg)] // The codec hands over exactly what is kept.
fn encode(flights: &Vec<Flight>) -> Result<Compound, AttachmentError> {
    let one = |f: &Flight| {
        let mut c = Compound::default();
        c.insert("id".into(), Tag::Long(f.id));
        c.insert("due".into(), Tag::Long(f.due));
        for (key, v) in ["x", "y", "z"].into_iter().zip(f.to) {
            c.insert(key.into(), Tag::Int(v));
        }
        let items: Vec<Tag> = f.items.iter().cloned().map(Tag::Compound).collect();
        c.insert("items".into(), Tag::List(items));
        Tag::Compound(c)
    };
    let mut out = Compound::default();
    let all: Vec<Tag> = flights.iter().map(one).collect();
    out.insert("flights".into(), Tag::List(all));
    Ok(out)
}

fn decode(data: &Compound) -> Result<Vec<Flight>, AttachmentError> {
    let one = |tag: &Tag| {
        let Tag::Compound(c) = tag else { return None };
        let long = |key: &str| match c.get(&key.into()) {
            Some(Tag::Long(v)) => Some(*v),
            _ => None,
        };
        let Some(Tag::List(items)) = c.get(&"items".into()) else {
            return None;
        };
        let items = items.iter().filter_map(|t| match t {
            Tag::Compound(c) => Some(c.clone()),
            _ => None,
        });
        Some(Flight {
            id: long("id")?,
            to: place(c)?,
            due: long("due")?,
            items: items.collect(),
        })
    };
    match data.get(&"flights".into()) {
        Some(Tag::List(all)) => Ok(all.iter().filter_map(one).collect()),
        _ => Err(AttachmentError::Decode),
    }
}

fn place(c: &Compound) -> Option<[i32; 3]> {
    let int = |key: &str| match c.get(&key.into()) {
        Some(Tag::Int(v)) => Some(*v),
        _ => None,
    };
    Some([int("x")?, int("y")?, int("z")?])
}

/// The flights home to lofts of a dimension, saved with it.
static FLIGHTS: AttachmentType<Vec<Flight>> = AttachmentType {
    namespace: ID,
    name: "pigeons",
    default: Vec::new,
    codec: Some(AttachmentCodec { encode, decode }),
    copy_on_death: false,
    sync: false,
};

struct Keys {
    pigeon: ItemKey,
    feather: ItemKey,
    loft: BlockKey,
    letters: [ItemKey; 6],
}

static KEYS: OnceLock<Keys> = OnceLock::new();

/// A pigeon that is still seen.
struct Leaving {
    flight: i64,
    entity: EntityRef,
    level: LevelRef,
    motion: V3,
    until: i64,
}

static LEAVING: Mutex<Vec<Leaving>> = Mutex::new(Vec::new());

/// Never held while the game is called, as the game may call the mod back.
fn leaving() -> MutexGuard<'static, Vec<Leaving>> {
    LEAVING.lock().unwrap_or_else(|e| e.into_inner())
}

fn message(key: &str) -> Text {
    Text::translate(format!("message.{ID}.{key}"), Vec::new())
}

struct Loft;

#[mod_api::horizon_part]
impl BlockPart for Loft {
    /// A pigeon shown to a loft lives there from now on.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let keys = KEYS.get()?;
        let stack = event.click.stack?;
        if stack.item() != keys.pigeon {
            return None;
        }
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        let pos = event.click.pos;
        let mut home = Compound::default();
        for (key, v) in ["x", "y", "z"].into_iter().zip(pos) {
            home.insert(key.into(), Tag::Int(v));
        }
        let mut pigeon = stack.clone();
        let mut data = items::data(&pigeon);
        data.insert(HOME.into(), Tag::Compound(home));
        let dimension = level.dimension_id();
        data.insert(DIMENSION.into(), Tag::String(dimension.into()));
        items::set_data(&mut pigeon, data);
        let living = LivingRef::new(player.entity());
        let _ = living.set_hand_item(host, event.click.hand, Some(pigeon));
        let _ = player.action_bar(host, message("pigeon_home"));
        coo(host, level, pos.map(|v| f64::from(v) + 0.5));
        Some(InteractionResult::Success)
    }
}

struct Pigeon;

#[mod_api::horizon_part]
impl ItemPart for Pigeon {
    fn use_item(
        &self,
        host: HostSide<'_>,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.hand != Hand::Main {
            return None;
        }
        if let HostSide::Server(host) = host {
            let player = host.player(event.player)?;
            let said = match let_go(host, player, event.stack) {
                Ok(true) => "pigeon_sent",
                Ok(false) => "pigeon_empty",
                Err(why) => why,
            };
            let _ = player.action_bar(host, message(said));
        }
        Some(InteractionResult::Success)
    }
}

fn coo(host: &mut dyn ServerHost, level: LevelRef, at: V3) {
    let flap = "minecraft:entity.parrot.fly";
    level.play_sound(host, flap, at, SoundSource::Neutral, 1.0, 0.8);
    let call = "minecraft:entity.parrot.ambient";
    level.play_sound(host, call, at, SoundSource::Neutral, 0.7, 0.6);
}

/// Sends the pigeon in the main hand home with the letter in the other. Whether it had a letter, or
/// the message that says why it stays.
fn let_go(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    pigeon: &ItemStack,
) -> Result<bool, &'static str> {
    const LOST: &str = "pigeon_lost";
    let keys = KEYS.get().ok_or(LOST)?;
    let data = items::data(pigeon);
    let Some(Tag::Compound(home)) = data.get(&HOME.into()) else {
        return Err(LOST);
    };
    let to = place(home).ok_or(LOST)?;
    let level = player.level(host).ok_or(LOST)?;
    let same = matches!(data.get(&DIMENSION.into()), Some(Tag::String(d)) if *d.to_string_lossy() == *level.dimension_id());
    if !same {
        return Err("pigeon_far");
    }
    let living = LivingRef::new(player.entity());
    let eye = player.entity().eye_position(host).ok_or(LOST)?;
    let now = level.game_time(host).ok_or(LOST)?;
    let off = living.hand_item(host, Hand::Off);
    let letter = off.as_ref().filter(|s| keys.letters.contains(&s.item()));

    let mut one = pigeon.clone();
    let _ = one.set_count(1);
    let mut items: Vec<Compound> = one.to_nbt(host).into_iter().collect();
    if items.is_empty() {
        return Err(LOST);
    }
    if let Some(letter) = letter {
        let mut one = letter.clone();
        let _ = one.set_count(1);
        items.push(one.to_nbt(host).ok_or(LOST)?);
    }
    let way: V3 = std::array::from_fn(|i| f64::from(to[i]) + 0.5 - eye[i]);
    let far = way.iter().map(|v| v * v).sum::<f64>().sqrt();
    let mut flights = FLIGHTS.get(host, Holder::Level).map_err(|_| LOST)?;
    if flights.len() >= MOST {
        return Err(LOST);
    }
    let id = flights
        .iter()
        .map(|f| f.id)
        .max()
        .unwrap_or(0)
        .max(now * 1000)
        + 1;
    flights.push(Flight {
        id,
        to,
        due: now + SEEN + (far / SPEED) as i64,
        items,
    });
    // The letter is safe with the world before it leaves the hands.
    FLIGHTS.set(host, Holder::Level, flights).map_err(|e| {
        eprintln!("trenchline: a pigeon could not leave: {e:?}");
        LOST
    })?;
    if player.is_creative(host) != Some(true) {
        let _ = living.set_hand_item(host, Hand::Main, pigeon.clone().shrink(1));
    }
    let carries = letter.is_some();
    if let Some(letter) = off.filter(|_| carries) {
        let _ = living.set_hand_item(host, Hand::Off, letter.shrink(1));
    }

    let flat = way[0].hypot(way[2]).max(1e-6);
    let motion = [way[0] / flat * AWAY, CLIMB, way[2] / flat * AWAY];
    if let Some(entity) = thrown::launch(host, level, pigeon, eye, motion) {
        leaving().push(Leaving {
            flight: id,
            entity,
            level,
            motion,
            until: now + SEEN,
        });
    }
    coo(host, level, eye);
    Ok(carries)
}

/// Once a tick: keeps the pigeons one sees in the air.
pub fn tick(host: &mut dyn ServerHost) {
    let all = std::mem::take(&mut *leaving());
    let mut still = Vec::new();
    for l in all {
        let now = l.level.game_time(host).unwrap_or(i64::MAX);
        if now >= l.until || l.entity.position(host).is_none() {
            l.entity.discard(host);
            continue;
        }
        l.entity.set_velocity(host, l.motion);
        still.push(l);
    }
    leaving().append(&mut still);
}

/// After a dimension's tick: pigeons that have come home go into their lofts.
pub fn arrive(host: &mut dyn ServerHost, level: LevelRef) {
    let Some(now) = level.game_time(host).filter(|t| t % LOOK == 0) else {
        return;
    };
    let Ok(Some(flights)) = FLIGHTS.get_existing(host, Holder::Level) else {
        return;
    };
    let (home, away): (Vec<_>, Vec<_>) = flights.into_iter().partition(|f| f.due <= now);
    if home.is_empty() {
        return;
    }
    // Written first: a letter must not arrive twice.
    if let Err(e) = FLIGHTS.set(host, Holder::Level, away) {
        eprintln!("trenchline: the pigeons could not land: {e:?}");
        return;
    }
    for f in home {
        land(host, level, &f);
    }
}

fn land(host: &mut dyn ServerHost, level: LevelRef, flight: &Flight) {
    let pos = flight.to;
    if !level.is_loaded(host, pos) {
        level.load_chunk(host, [pos[0] >> 4, pos[2] >> 4]);
    }
    let above = [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]) + 1.1,
        f64::from(pos[2]) + 0.5,
    ];
    let loft = KEYS
        .get()
        .is_some_and(|k| level.block(host, pos) == Some(k.loft));
    for item in &flight.items {
        let Some(stack) = ItemStack::from_nbt(host, item) else {
            eprintln!("trenchline: a pigeon's load could not be read");
            continue;
        };
        // With no loft, or no room in it, it waits on top.
        if !(loft && put_in(host, level, pos, &stack)) {
            drop_at(host, level, above, stack);
        }
    }
    coo(host, level, above);
    let numbers = pos.map(|v| Text::literal(v.to_string())).to_vec();
    let line = Text::translate(format!("message.{ID}.pigeon_landed"), numbers);
    tell_near(host, level, above, 48.0, &line);
}

fn put_in(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], stack: &ItemStack) -> bool {
    let Some(slots) = level.capability(host, &ITEMS, pos, None) else {
        return false;
    };
    let resource = ItemResource::of(stack);
    let count = stack.count();
    let done: Result<(), ()> = host.transaction(|host, tx| {
        if slots.insert_any(host, tx, &resource, count) == count {
            Ok(())
        } else {
            Err(())
        }
    });
    done.is_ok()
}

fn drop_at(host: &mut dyn ServerHost, level: LevelRef, at: V3, stack: ItemStack) {
    if let Err(e) = level.spawn_item(host, at[0], at[1], at[2], stack, 10) {
        eprintln!("trenchline: a pigeon's load was lost: {e:?}");
    }
}

/// A bullet flew from `from` to `to`: a pigeon in its way falls, and its letter with it.
pub fn shot(host: &mut dyn ServerHost, level: LevelRef, from: V3, to: V3) {
    let seen: Vec<_> = leaving()
        .iter()
        .filter(|l| l.level == level)
        .map(|l| (l.flight, l.entity))
        .collect();
    for (id, entity) in seen {
        let Some(at) = entity.position(host) else {
            continue;
        };
        if off_line(from, to, at) > HIT {
            continue;
        }
        leaving().retain(|l| l.flight != id);
        entity.discard(host);
        let Ok(mut flights) = FLIGHTS.get(host, Holder::Level) else {
            continue;
        };
        let Some(n) = flights.iter().position(|f| f.id == id) else {
            continue;
        };
        let flight = flights.remove(n);
        if FLIGHTS.set(host, Holder::Level, flights).is_err() {
            continue;
        }
        // The first is the pigeon itself.
        for item in flight.items.iter().skip(1) {
            if let Some(stack) = ItemStack::from_nbt(host, item) {
                drop_at(host, level, at, stack);
            }
        }
        if let Some(k) = KEYS.get() {
            drop_at(host, level, at, ItemStack::of(k.feather));
        }
        let hurt = "minecraft:entity.parrot.hurt";
        level.play_sound(host, hurt, at, SoundSource::Neutral, 1.5, 0.8);
        tell_near(host, level, at, 48.0, &message("pigeon_shot"));
    }
}

/// How far a point is from the line between two others.
fn off_line(from: V3, to: V3, at: V3) -> f64 {
    let along: V3 = std::array::from_fn(|i| to[i] - from[i]);
    let there: V3 = std::array::from_fn(|i| at[i] - from[i]);
    let dot = |a: V3, b: V3| (0..3).map(|i| a[i] * b[i]).sum::<f64>();
    let t = (dot(along, there) / dot(along, along).max(1e-9)).clamp(0.0, 1.0);
    let off: V3 = std::array::from_fn(|i| there[i] - along[i] * t);
    dot(off, off).sqrt()
}

/// The world closes; what was in the air is saved with it.
pub fn stop() {
    leaving().clear();
}

pub fn register(r: &mut dyn Registrar) {
    let keys = Keys {
        pigeon: r.item_key(&format!("{ID}:messenger_pigeon")),
        feather: r.item_key("minecraft:feather"),
        loft: r.block_key(&format!("{ID}:pigeon_loft")),
        letters: LETTERS.map(|id| r.item_key(id)),
    };
    r.block_part(keys.loft, Loft);
    r.item_part(keys.pigeon, Pigeon);
    let _ = KEYS.set(keys);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flight_is_saved_and_read_back_whole() {
        let mut paper = Compound::default();
        paper.insert("id".into(), Tag::String("minecraft:paper".into()));
        let flights = vec![
            Flight {
                id: 7,
                to: [-120, 64, 3000],
                due: 123_456_789_012,
                items: vec![paper.clone(), paper],
            },
            Flight {
                id: 8,
                to: [0, -60, 0],
                due: 1,
                items: Vec::new(),
            },
        ];
        assert_eq!(decode(&encode(&flights).unwrap()).unwrap(), flights);
        assert_eq!(decode(&encode(&Vec::new()).unwrap()).unwrap(), []);
        assert!(decode(&Compound::default()).is_err());
    }

    #[test]
    fn a_bullet_hits_only_a_pigeon_it_passes() {
        let (from, to) = ([0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
        assert!(off_line(from, to, [50.0, 0.5, 0.0]) < HIT);
        assert!(off_line(from, to, [50.0, 2.0, 0.0]) > HIT);
        assert!(off_line(from, to, [-5.0, 0.0, 0.0]) > HIT);
        assert!(off_line(from, to, [105.0, 0.0, 0.0]) > HIT);
    }
}
