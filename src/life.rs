//! What makes a trench a place to live in: the Field Post with letters from home and from friends,
//! and the harmonica.

use std::sync::{Mutex, MutexGuard, OnceLock};

use mod_api::item::item_stack::ItemStack;
use mod_api::{
    ActiveEffect, AttachmentCodec, AttachmentError, AttachmentType, BlockKey, BlockPart,
    ComponentId, Compound, EffectKey, EntityRef, Hand, Holder, Host, HostSide, InteractionResult,
    ItemKey, ItemPart, ItemResource, LevelRef, LivingRef, ParticleKey, ParticleOptions, PlayerRef,
    Registrar, ServerHost, SoundSource, Tag, Text, UseItemEvent, UseItemOnEvent,
    UseWithoutItemEvent,
};

use crate::ID;
use crate::tunes::{HARMONICA, LETTERS};

/// Ticks in a Minecraft day.
const DAY: i64 = 24000;
/// The most letters that wait in one dimension.
const MOST: usize = 512;
/// How far a harmonica cheers people up, and how often.
const CHEERS: f64 = 12.0;
const CHEER: i64 = 100;
const LOUD: f32 = 1.4;

/// What waits for someone at the Field Post.
#[derive(Debug, Clone, PartialEq)]
struct Post {
    /// The name, in small letters.
    to: String,
    items: Vec<Compound>,
}

#[allow(clippy::ptr_arg)] // The codec hands over exactly what is kept.
fn encode(all: &Vec<Post>) -> Result<Compound, AttachmentError> {
    let one = |p: &Post| {
        let items: Vec<Tag> = p.items.iter().cloned().map(Tag::Compound).collect();
        Tag::Compound(Compound::from([
            ("to".into(), Tag::String(p.to.as_str().into())),
            ("items".into(), Tag::List(items)),
        ]))
    };
    let all: Vec<Tag> = all.iter().map(one).collect();
    Ok(Compound::from([("post".into(), Tag::List(all))]))
}

fn decode(data: &Compound) -> Result<Vec<Post>, AttachmentError> {
    let one = |tag: &Tag| {
        let Tag::Compound(c) = tag else { return None };
        let (Some(Tag::String(to)), Some(Tag::List(items))) =
            (c.get(&"to".into()), c.get(&"items".into()))
        else {
            return None;
        };
        let items = items.iter().filter_map(|t| match t {
            Tag::Compound(c) => Some(c.clone()),
            _ => None,
        });
        Some(Post {
            to: to.to_string_lossy().to_string(),
            items: items.collect(),
        })
    };
    match data.get(&"post".into()) {
        Some(Tag::List(all)) => Ok(all.iter().filter_map(one).collect()),
        _ => Err(AttachmentError::Decode),
    }
}

static POST: AttachmentType<Vec<Post>> = AttachmentType {
    namespace: ID,
    name: "field_post",
    default: Vec::new,
    codec: Some(AttachmentCodec { encode, decode }),
    copy_on_death: false,
    sync: false,
};

fn encode_day(day: &i64) -> Result<Compound, AttachmentError> {
    Ok(Compound::from([("day".into(), Tag::Long(*day))]))
}

fn decode_day(data: &Compound) -> Result<i64, AttachmentError> {
    match data.get(&"day".into()) {
        Some(Tag::Long(day)) => Ok(*day),
        _ => Err(AttachmentError::Decode),
    }
}

/// The day of the last letter from home, from 1.
static HEARD: AttachmentType<i64> = AttachmentType {
    namespace: ID,
    name: "letter_day",
    default: || 0,
    codec: Some(AttachmentCodec {
        encode: encode_day,
        decode: decode_day,
    }),
    copy_on_death: true,
    sync: false,
};

struct Keys {
    post: BlockKey,
    letter: ItemKey,
    harmonica: ItemKey,
    cheer: EffectKey,
    note: ParticleKey,
}

static KEYS: OnceLock<Keys> = OnceLock::new();

/// Someone who plays: what, and since when.
struct Player {
    who: u128,
    entity: EntityRef,
    level: LevelRef,
    tune: usize,
    since: i64,
}

#[derive(Default)]
struct State {
    now: i64,
    /// Who used a harmonica, and whether they sneaked.
    asks: Vec<(u128, bool)>,
    playing: Vec<Player>,
    /// The next tune, for everyone alike.
    next: usize,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

/// Never held while the game is called, as the game may call the mod back.
fn state<T>(act: impl FnOnce(&mut State) -> T) -> T {
    let mut st: MutexGuard<'_, Option<State>> = STATE.lock().unwrap_or_else(|e| e.into_inner());
    act(st.get_or_insert_default())
}

fn message(key: &str, with: Vec<Text>) -> Text {
    Text::translate(format!("message.{ID}.{key}"), with)
}

fn tell(host: &mut dyn ServerHost, player: PlayerRef, key: &str, with: Vec<Text>) {
    let _ = player.action_bar(host, message(key, with));
}

/// Whether a click on this block works it. A gun must not aim then.
pub fn is_used(block: BlockKey) -> bool {
    KEYS.get().is_some_and(|k| k.post == block)
}

// ---------------------------------------------------------------- the field post

struct FieldPost;

/// A signed book's title: whom the letter is for.
fn title(host: &dyn Host, letter: &ItemStack) -> Option<String> {
    let id = ComponentId::new("minecraft:written_book_content")?;
    let Tag::Compound(book) = ItemResource::of(letter).value(host, &id)? else {
        return None;
    };
    let text = match book.get(&"title".into())? {
        Tag::Compound(c) => c.get(&"raw".into())?.clone(),
        other => other.clone(),
    };
    match text {
        Tag::String(s) => Some(s.to_string_lossy().trim().to_owned()).filter(|s| !s.is_empty()),
        _ => None,
    }
}

/// Posts the letter in the hand. What the other hand holds goes with it.
fn send(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    letter: &ItemStack,
    hand: Hand,
) -> Option<()> {
    let to = title(host, letter)?;
    let me = LivingRef::new(player.entity());
    let other = match hand {
        Hand::Main => Hand::Off,
        Hand::Off => Hand::Main,
    };
    let parcel = me.hand_item(host, other);
    let mut one = letter.clone();
    one.set_count(1).ok()?;
    let mut items = vec![one.to_nbt(host)?];
    if let Some(parcel) = &parcel {
        items.push(parcel.to_nbt(host)?);
    }
    let mut all = POST.get(host, Holder::Level).ok()?;
    if all.len() >= MOST {
        tell(host, player, "post_full", Vec::new());
        return None;
    }
    all.push(Post {
        to: to.to_lowercase(),
        items,
    });
    // The letter is safe with the world before it leaves the hands.
    if let Err(e) = POST.set(host, Holder::Level, all) {
        eprintln!("trenchline: a letter could not be posted: {e:?}");
        return None;
    }
    let _ = me.set_hand_item(host, hand, letter.clone().shrink(1));
    if parcel.is_some() {
        let _ = me.set_hand_item(host, other, None);
    }
    let said = if parcel.is_some() {
        "post_sent_parcel"
    } else {
        "post_sent"
    };
    tell(host, player, said, vec![Text::literal(to.clone())]);
    let level = player.level(host);
    for friend in level?.online_players(host).unwrap_or_default() {
        let name = friend.name(host).unwrap_or_default();
        if friend.uuid() != player.uuid() && name.to_lowercase() == to.to_lowercase() {
            tell(host, friend, "post_waits", Vec::new());
        }
    }
    Some(())
}

/// Hands over what friends sent. None when there is nothing.
fn collect(host: &mut dyn ServerHost, player: PlayerRef) -> Option<usize> {
    let name = player.name(host)?.to_lowercase();
    let all = POST.get_existing(host, Holder::Level).ok()??;
    let (mine, others): (Vec<_>, Vec<_>) = all.into_iter().partition(|p| p.to == name);
    if mine.is_empty() {
        return None;
    }
    // Written first: a letter must not come twice.
    POST.set(host, Holder::Level, others).ok()?;
    let n = mine.len();
    for item in mine.into_iter().flat_map(|p| p.items) {
        if let Some(stack) = ItemStack::from_saved_nbt(host, &item) {
            let _ = player.give_stack(host, stack);
        }
    }
    Some(n)
}

/// A letter as the game's own signed book, in the reader's language.
fn from_home(host: &dyn Host, n: usize) -> Option<ItemStack> {
    let text = |s: String| Tag::String(s.as_str().into());
    let (by, _, _) = LETTERS[n];
    let page = Compound::from([(
        "raw".into(),
        Tag::Compound(Compound::from([(
            "translate".into(),
            text(format!("letter.{ID}.{n}")),
        )])),
    )]);
    let title = Compound::from([("raw".into(), text("A Letter from Home".into()))]);
    let book = Compound::from([
        ("title".into(), Tag::Compound(title)),
        ("author".into(), text(by.into())),
        (
            "pages".into(),
            Tag::List([Tag::Compound(page)].into_iter().collect()),
        ),
    ]);
    let parts = Compound::from([("minecraft:written_book_content".into(), Tag::Compound(book))]);
    let item = Compound::from([
        ("id".into(), text("minecraft:written_book".into())),
        ("count".into(), Tag::Int(1)),
        ("components".into(), Tag::Compound(parts)),
    ]);
    ItemStack::from_saved_nbt(host, &item)
}

/// The day's letter from home, with what came in its parcel.
fn hear(host: &mut dyn ServerHost, player: PlayerRef, level: LevelRef) -> Option<()> {
    let day = level.game_time(host)? / DAY + 1;
    let me = Holder::Player(player.uuid());
    if HEARD.get(host, me).ok()? >= day {
        return None;
    }
    // Everyone gets another one, and no one the same twice in a row.
    let n = (day as u128 + player.uuid() % LETTERS.len() as u128) as usize % LETTERS.len();
    let letter = from_home(host, n)?;
    HEARD.set(host, me, day).ok()?;
    let _ = player.give_stack(host, letter);
    let (_, parcel, count) = LETTERS[n];
    let item = Compound::from([
        ("id".into(), Tag::String(parcel.into())),
        ("count".into(), Tag::Int(count)),
    ]);
    if let Some(parcel) = ItemStack::from_saved_nbt(host, &item) {
        let _ = player.give_stack(host, parcel);
    }
    Some(())
}

fn ask(host: &mut dyn ServerHost, player: PlayerRef, pos: [i32; 3]) -> Option<()> {
    let level = player.level(host)?;
    let friends = collect(host, player);
    let home = hear(host, player, level);
    match (friends, home) {
        (Some(n), _) => tell(
            host,
            player,
            "post_friends",
            vec![Text::literal(n.to_string())],
        ),
        (None, Some(())) => tell(host, player, "post_home", Vec::new()),
        (None, None) => tell(host, player, "post_none", Vec::new()),
    }
    let sound = match friends.is_some() || home.is_some() {
        true => "minecraft:item.book.page_turn",
        false => "minecraft:block.barrel.close",
    };
    let at = pos.map(|v| f64::from(v) + 0.5);
    level.play_sound(host, sound, at, SoundSource::Blocks, 1.0, 1.0);
    Some(())
}

#[mod_api::horizon_part]
impl BlockPart for FieldPost {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let stack = event.click.stack?.clone();
        if stack.item() == KEYS.get()?.letter {
            if send(host, player, &stack, event.click.hand).is_some() {
                let at = event.click.pos.map(|v| f64::from(v) + 0.5);
                let sound = "minecraft:block.barrel.open";
                let level = player.level(host)?;
                level.play_sound(host, sound, at, SoundSource::Blocks, 0.7, 1.4);
            }
            return Some(InteractionResult::Success);
        }
        ask(host, player, event.click.pos);
        Some(InteractionResult::Success)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        ask(host, player, event.click.pos);
        Some(InteractionResult::Success)
    }
}

// ---------------------------------------------------------------- the harmonica

struct Harmonica;

#[mod_api::horizon_part]
impl ItemPart for Harmonica {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        if let HostSide::Server(host) = host {
            let player = host.player(event.player)?;
            let sneaks = player.entity().is_shift_key_down(host) == Some(true);
            state(|st| st.asks.push((event.player, sneaks)));
        }
        Some(InteractionResult::Success)
    }
}

fn hush(host: &mut dyn ServerHost, p: &Player) {
    let name = format!("{ID}:harmonica.{}", HARMONICA[p.tune].0);
    for other in p.level.online_players(host).unwrap_or_default() {
        other.stop_sound(host, Some(&name), Some(SoundSource::Players));
    }
}

/// Plays the next tune, or stops for one who sneaks.
fn strike_up(host: &mut dyn ServerHost, who: u128, stops: bool, now: i64) -> Option<()> {
    let player = host.player(who)?;
    let was = state(|st| {
        let at = st.playing.iter().position(|p| p.who == who);
        at.map(|i| st.playing.swap_remove(i))
    });
    if let Some(was) = &was {
        hush(host, was);
    }
    if stops {
        return None;
    }
    let tune = state(|st| {
        st.next = (st.next + 1) % HARMONICA.len();
        st.next
    });
    let (entity, level) = (player.entity(), player.level(host)?);
    let name = format!("{ID}:harmonica.{}", HARMONICA[tune].0);
    let at = entity.eye_position(host)?;
    level.play_sound(host, &name, at, SoundSource::Players, LOUD, 1.0);
    let title = Text::translate(format!("tune.{ID}.{}", HARMONICA[tune].0), Vec::new());
    tell(host, player, "tuned", vec![title]);
    state(|st| {
        st.playing.push(Player {
            who,
            entity,
            level,
            tune,
            since: now,
        })
    });
    Some(())
}

/// Goes on with a tune. False when it is over or the harmonica is put away.
fn goes_on(host: &mut dyn ServerHost, p: &Player, now: i64) -> bool {
    let Some(keys) = KEYS.get() else { return false };
    let age = now - p.since;
    if age >= HARMONICA[p.tune].1 {
        return false;
    }
    let living = LivingRef::new(p.entity);
    let holds = [Hand::Main, Hand::Off].into_iter().any(|h| {
        let held = living.hand_item(host, h);
        held.is_some_and(|s| s.item() == keys.harmonica)
    });
    if !holds || p.entity.level(host) != Some(p.level) || host.player(p.who).is_none() {
        hush(host, p);
        return false;
    }
    let Some(at) = p.entity.eye_position(host) else {
        return false;
    };
    if age % 12 == 0 {
        let note = ParticleOptions::simple(keys.note);
        let up = [at[0], at[1] + 0.6, at[2]];
        p.level
            .send_particles(host, &note, None, up, [0.3, 0.15, 0.3], 1.0, 1);
    }
    if age % CHEER == CHEER / 2 {
        for other in p.level.online_players(host).unwrap_or_default() {
            let near = other.entity().position(host).is_some_and(|o| {
                let far = (0..3).map(|i| (o[i] - at[i]).powi(2)).sum::<f64>();
                far <= CHEERS * CHEERS
            });
            if near {
                // Half a heart every five seconds, for as long as it plays.
                let cheer = ActiveEffect::new(keys.cheer, 60, 0, true, false, true);
                LivingRef::new(other.entity()).add_effect(host, &cheer);
            }
        }
    }
    true
}

// ----------------------------------------------------------------

/// Once a tick.
pub fn tick(host: &mut dyn ServerHost) {
    let (now, asks) = state(|st| {
        st.now += 1;
        (st.now, std::mem::take(&mut st.asks))
    });
    for (who, stops) in asks {
        strike_up(host, who, stops, now);
    }
    for p in state(|st| std::mem::take(&mut st.playing)) {
        if goes_on(host, &p, now) {
            state(|st| st.playing.push(p));
        }
    }
}

pub fn stop() {
    state(|st| *st = State::default());
}

pub fn register(r: &mut dyn Registrar) {
    let ours = |path: &str| format!("{ID}:{path}");
    let keys = Keys {
        post: r.block_key(&ours("field_post")),
        letter: r.item_key("minecraft:written_book"),
        harmonica: r.item_key(&ours("harmonica")),
        cheer: r.effect_key("minecraft:regeneration"),
        note: r.particle_key("minecraft:note"),
    };
    r.block_part(keys.post, FieldPost);
    r.item_part(keys.harmonica, Harmonica);
    let _ = KEYS.set(keys);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn post_is_kept_with_the_world() {
        let all = vec![Post {
            to: "tommy".into(),
            items: vec![Compound::from([("id".into(), Tag::Int(1))])],
        }];
        assert_eq!(decode(&encode(&all).unwrap()).unwrap(), all);
        assert!(decode(&Compound::default()).is_err());
        assert_eq!(decode_day(&encode_day(&7).unwrap()).unwrap(), 7);
    }

    #[test]
    fn every_letter_brings_something() {
        assert!(LETTERS.len() > 7);
        for (by, item, n) in LETTERS {
            assert!(!by.is_empty() && item.contains(':') && (1..=16).contains(&n));
        }
    }
}
