//! The Trench Stove. The game cooks only on its own campfires, so what lies on a stove cooks here:
//! up to four things at once, by the campfire's recipes.
//!
//! The raw food is the item that its picture shows, so it is never lost: a picture that nobody
//! cooks any more, as after a restart, drops it.

use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};

use mod_api::item::item_stack::ItemStack;
use mod_api::{
    BlockKey, BlockPart, Compound, EntityRef, Hand, Host, Identifier, InteractionResult, LevelRef,
    LivingRef, ParticleKey, ParticleOptions, RecipeInput, Registrar, ServerHost, SoundSource, Tag,
    UseItemOnEvent,
};

use crate::{ID, thrown};

type Pos = [i32; 3];

const TAG: &str = "trenchline_cooks";
const PLACES: usize = 4;
/// Ticks between two looks for pictures that nobody cooks, and how far around players.
const LOOK: i64 = 200;
const AROUND: f64 = 32.0;
/// How high the grill is, and how far from its middle the food lies.
const GRILL: f64 = 7.4 / 16.0;
const ASIDE: f64 = 0.16;
const SIZE: f32 = 0.36;

struct Keys {
    stove: BlockKey,
    smoke: ParticleKey,
}

static KEYS: OnceLock<Keys> = OnceLock::new();

struct Cook {
    level: LevelRef,
    pos: Pos,
    place: usize,
    shown: EntityRef,
    raw: ItemStack,
    done: ItemStack,
    left: u32,
}

struct Ask {
    who: u128,
    hand: Hand,
    pos: Pos,
}

#[derive(Default)]
struct State {
    now: i64,
    asks: Vec<Ask>,
    cooks: Vec<Cook>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// What becomes of it over a fire, and in how many ticks.
fn cooked(host: &dyn Host, level: LevelRef, raw: &ItemStack) -> Option<(ItemStack, u32)> {
    let kind = Identifier::parse("minecraft:campfire_cooking").ok()?;
    let mut one = raw.clone();
    one.set_count(1).ok()?;
    let found = level.recipe_for(host, &kind, &RecipeInput::Single(one));
    found.ok()?.map(|m| (m.output, m.processing_time.max(1)))
}

struct Stove;

#[mod_api::horizon_part]
impl BlockPart for Stove {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        cooked(host, level, event.click.stack?)?;
        state().asks.push(Ask {
            who: event.click.player,
            hand: event.click.hand,
            pos: event.click.pos,
        });
        Some(InteractionResult::Success)
    }
}

fn lies_at(pos: Pos, place: usize) -> [f64; 3] {
    let side = |far: bool| if far { ASIDE } else { -ASIDE };
    [
        f64::from(pos[0]) + 0.5 + side(place % 2 == 1),
        f64::from(pos[1]) + GRILL,
        f64::from(pos[2]) + 0.5 + side(place > 1),
    ]
}

fn show(
    host: &mut dyn ServerHost,
    level: LevelRef,
    raw: &ItemStack,
    at: [f64; 3],
) -> Option<EntityRef> {
    let floats = |all: &[f32]| Tag::List(all.iter().map(|v| Tag::Float(v.to_bits())).collect());
    let text = |s: &str| Tag::String(s.into());
    let half = std::f32::consts::FRAC_1_SQRT_2;
    let turn = thrown::random() as f32 * 3.0;
    let flat = Compound::from([
        ("translation".into(), floats(&[0.0; 3])),
        (
            "left_rotation".into(),
            floats(&[0.0, turn.sin(), 0.0, turn.cos()]),
        ),
        ("scale".into(), floats(&[SIZE; 3])),
        ("right_rotation".into(), floats(&[half, 0.0, 0.0, half])),
    ]);
    let data = Compound::from([
        ("item".into(), Tag::Compound(raw.to_nbt(host)?)),
        ("item_display".into(), text("fixed")),
        ("transformation".into(), Tag::Compound(flat)),
        ("Tags".into(), Tag::List([text(TAG)].into_iter().collect())),
    ]);
    let id = host.summon(level.dimension_id(), "minecraft:item_display", at, data)?;
    host.entity(id)
}

fn put_on(host: &mut dyn ServerHost, ask: &Ask) -> Option<()> {
    let player = host.player(ask.who)?;
    let level = player.level(host)?;
    let lit = level.block_property(host, ask.pos, "lit");
    if level.block(host, ask.pos) != Some(KEYS.get()?.stove) || lit.as_deref() != Some("true") {
        return None;
    }
    let me = LivingRef::new(player.entity());
    let held = me.hand_item(host, ask.hand)?;
    let (done, left) = cooked(host, level, &held)?;
    let place = {
        let st = state();
        let taken = |i: &usize| {
            let mut all = st.cooks.iter();
            all.any(|c| c.level == level && c.pos == ask.pos && c.place == *i)
        };
        (0..PLACES).find(|i| !taken(i))?
    };
    let mut raw = held.clone();
    raw.set_count(1).ok()?;
    let at = lies_at(ask.pos, place);
    let shown = show(host, level, &raw, at)?;
    if player.is_creative(host) != Some(true) {
        let _ = me.set_hand_item(host, ask.hand, held.shrink(1));
    }
    let sound = "minecraft:block.campfire.crackle";
    level.play_sound(host, sound, at, SoundSource::Blocks, 1.0, 1.2);
    state().cooks.push(Cook {
        level,
        pos: ask.pos,
        place,
        shown,
        raw,
        done,
        left,
    });
    Some(())
}

fn drop_it(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3], stack: ItemStack) {
    if let Err(e) = level.spawn_item(host, at[0], at[1] + 0.2, at[2], stack, 10) {
        eprintln!("trenchline: food could not be dropped: {e:?}");
    }
}

/// Goes on cooking. False when it is done or lost.
fn cook(host: &mut dyn ServerHost, c: &mut Cook, now: i64) -> bool {
    let Some(keys) = KEYS.get() else { return false };
    // Nobody is near, so it waits.
    let Some(block) = c.level.block(host, c.pos) else {
        return true;
    };
    // The picture went with its chunk. The look for lost ones finds it.
    if c.shown.position(host).is_none() {
        return false;
    }
    let at = lies_at(c.pos, c.place);
    if block != keys.stove {
        c.shown.discard(host);
        drop_it(host, c.level, at, c.raw.clone());
        return false;
    }
    if c.level.block_property(host, c.pos, "lit").as_deref() != Some("true") {
        return true;
    }
    c.left -= 1;
    if (now + c.place as i64 * 7) % 24 == 0 {
        let smoke = ParticleOptions::simple(keys.smoke);
        c.level
            .send_particles(host, &smoke, None, at, [0.04, 0.05, 0.04], 0.005, 2);
    }
    if (now + c.place as i64 * 20) % 80 == 0 {
        let sound = "minecraft:block.campfire.crackle";
        c.level
            .play_sound(host, sound, at, SoundSource::Blocks, 0.7, 1.1);
    }
    if c.left > 0 {
        return true;
    }
    c.shown.discard(host);
    drop_it(host, c.level, at, c.done.clone());
    false
}

/// Food that nobody cooks any more falls off.
fn find_lost(host: &mut dyn ServerHost) {
    let ours: Vec<EntityRef> = state().cooks.iter().map(|c| c.shown).collect();
    for player in host.players().server_players() {
        let (Some(level), Some(at)) = (player.level(host), player.entity().position(host)) else {
            continue;
        };
        let near = level.entities_in(host, at.map(|v| v - AROUND), at.map(|v| v + AROUND));
        for e in near.unwrap_or_default() {
            let tagged = e.tags(host).is_some_and(|t| t.iter().any(|t| t == TAG));
            if !tagged || ours.contains(&e) {
                continue;
            }
            let raw = match e.nbt(host).and_then(|n| n.get(&"item".into()).cloned()) {
                Some(Tag::Compound(item)) => ItemStack::from_saved_nbt(host, &item),
                _ => None,
            };
            if let (Some(raw), Some(at)) = (raw, e.position(host)) {
                drop_it(host, level, at, raw);
            }
            e.discard(host);
        }
    }
}

/// Once a tick.
pub fn tick(host: &mut dyn ServerHost) {
    let (now, asks, cooks) = {
        let mut st = state();
        st.now += 1;
        let asks = std::mem::take(&mut st.asks);
        (st.now, asks, std::mem::take(&mut st.cooks))
    };
    for mut c in cooks {
        if cook(host, &mut c, now) {
            state().cooks.push(c);
        }
    }
    for ask in &asks {
        put_on(host, ask);
    }
    if now % LOOK == 60 {
        find_lost(host);
    }
}

pub fn stop() {
    *state() = State::default();
}

pub fn register(r: &mut dyn Registrar) {
    let keys = Keys {
        stove: r.block_key(&format!("{ID}:trench_stove")),
        smoke: r.particle_key("minecraft:smoke"),
    };
    r.block_part(keys.stove, Stove);
    let _ = KEYS.set(keys);
}
