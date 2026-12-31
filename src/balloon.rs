//! The barrage balloon: a winch lets it up on a steel cable, and whoever flies into that falls.
//! Bullets and flak set it alight.
//!
//! The balloon in the air is only a picture, made anew when its winch is loaded.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};

use mod_api::{
    BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent, BlockKey,
    BlockPart, BlockUpdateFlags, Compound, DisplayRef, EntityRef, Holder, Host, InteractionResult,
    LevelRef, LivingRef, ParticleKey, ParticleOptions, PlayerRef, Registrar, ServerHost,
    SoundSource, Tag, Text, Transformation, UseItemOnEvent, UseWithoutItemEvent,
};

use crate::engine::ballistics::V3;
use crate::engine::balloon::{self as rules, HIGH, HOLES};
use crate::{ID, fire, kit, thrown, weather};

type Pos = [i32; 3];

const BALLOON: &str = "barrage_balloon";
/// Ticks between two moves of a balloon, and blocks of each on the way up, down, and in flames.
const LOOK: i64 = 10;
const RISES: f64 = 1.6;
const SINKS: f64 = 2.0;
const FALLS: f64 = 4.0;
/// The balloon's picture is drawn this many times as large as its model (tools/raid.py).
const SIZE: f32 = 4.0;
/// How long its picture takes to its next place: a little more than a look.
const GLIDES: i32 = LOOK as i32 + 1;
const THICK: f32 = 2.4;
/// What the wreck of who flew into it feels.
const CRASH: f64 = 9.0;
const MENDS: u32 = 8;

struct Keys {
    winch: BlockKey,
    flame: ParticleKey,
    smoke: ParticleKey,
}

static KEYS: OnceLock<Keys> = OnceLock::new();

#[derive(Clone, Copy, PartialEq)]
enum Goes {
    Up,
    Down,
    Burning,
}

struct Balloon {
    goes: Goes,
    high: f64,
    holes: f64,
    body: EntityRef,
    cable: EntityRef,
}

#[derive(Default)]
struct State {
    now: i64,
    /// Winches that the game ticks, since the last look. It does not say in which level.
    ticked: Vec<Pos>,
    up: HashMap<(LevelRef, Pos), Balloon>,
    /// Where each who flies was in the last tick.
    flew: HashMap<u128, V3>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn is_winch(block: BlockKey) -> bool {
    KEYS.get().is_some_and(|k| k.winch == block)
}

/// Where the cable leaves the winch.
fn top(pos: Pos) -> V3 {
    [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]) + 0.6,
        f64::from(pos[2]) + 0.5,
    ]
}

fn tell(host: &mut dyn ServerHost, player: PlayerRef, key: &str) {
    let line = Text::translate(format!("message.{ID}.{key}"), Vec::new());
    let _ = player.action_bar(host, line);
}

fn sound(host: &mut dyn ServerHost, level: LevelRef, name: &str, at: V3, volume: f32, pitch: f32) {
    level.play_sound(host, name, at, SoundSource::Blocks, volume, pitch);
}

/// Changes what the winch shows: "none", "down" or "up".
fn set(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, balloon: &str) -> bool {
    let Some(facing) = level.block_property(host, pos, "facing") else {
        return false;
    };
    let name = format!("{ID}:{BALLOON}[facing={facing},balloon={balloon}]");
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    let state = host.block_state_id(&name);
    state.is_some_and(|s| level.set_block(host, pos, s, flags) == Ok(true))
}

// ---------------------------------------------------------------- its picture

fn floats(v: &[f32]) -> Tag {
    Tag::List(v.iter().map(|v| Tag::Float(v.to_bits())).collect())
}

pub fn shape(up: f32, scale: [f32; 3]) -> Tag {
    let still = [0.0, 0.0, 0.0, 1.0];
    let all = [
        ("left_rotation", floats(&still)),
        ("right_rotation", floats(&still)),
        ("translation", floats(&[0.0, up, 0.0])),
        ("scale", floats(&scale)),
    ];
    Tag::Compound(all.into_iter().map(|(k, v)| (k.into(), v)).collect())
}

/// The cable from its lower end.
fn rope(high: f64) -> Tag {
    shape(high as f32 / 2.0, [THICK, high as f32, THICK])
}

/// Shows a model in the air, that takes `glide` ticks from one place to the next. It is not saved
/// with the world, where it would hang for ever.
pub fn picture(
    host: &mut dyn ServerHost,
    level: LevelRef,
    (model, glide): (&str, i32),
    at: V3,
    shape: Tag,
) -> Option<EntityRef> {
    let looks = format!("{ID}:{model}");
    let looks = Compound::from([(
        "minecraft:item_model".into(),
        Tag::String(looks.as_str().into()),
    )]);
    let item = Compound::from([
        ("id".into(), Tag::String("minecraft:stick".into())),
        ("count".into(), Tag::Int(1)),
        ("components".into(), Tag::Compound(looks)),
    ]);
    let data = Compound::from([
        ("item".into(), Tag::Compound(item)),
        ("item_display".into(), Tag::String("none".into())),
        ("view_range".into(), Tag::Float(6.0f32.to_bits())),
        ("teleport_duration".into(), Tag::Int(glide)),
        ("interpolation_duration".into(), Tag::Int(glide)),
        ("transformation".into(), shape),
    ]);
    let made = host.summon(level.dimension_id(), "minecraft:item_display", at, data);
    let made = made.and_then(|id| host.entity(id))?;
    made.set_saved(host, false);
    Some(made)
}

fn launch(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    high: f64,
    goes: Goes,
) -> Option<Balloon> {
    let from = top(pos);
    let at = [from[0], from[1] + high, from[2]];
    // The cable ends at the bridle under the balloon.
    let body = picture(
        host,
        level,
        ("balloon_body", GLIDES),
        at,
        shape(3.25, [SIZE; 3]),
    )?;
    let Some(cable) = picture(
        host,
        level,
        ("balloon_cable", GLIDES),
        from,
        rope(high.max(0.1)),
    ) else {
        body.discard(host);
        return None;
    };
    Some(Balloon {
        goes,
        high,
        holes: 0.0,
        body,
        cable,
    })
}

fn gone(host: &mut dyn ServerHost, b: &Balloon) {
    b.body.discard(host);
    b.cable.discard(host);
}

// ---------------------------------------------------------------- the winch

struct Winch;

#[mod_api::horizon_part]
impl BlockPart for Winch {
    /// Wool mends a balloon that was shot down.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held = event.click.stack?;
        let wool = host.block_state_id(&held.item().id(host)).is_some()
            && held.item().id(host).ends_with("_wool");
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        let pos = event.click.pos;
        if !wool || level.block_property(host, pos, "balloon").as_deref() != Some("none") {
            return None;
        }
        let free = player.is_creative(host) == Some(true);
        if !free && held.count() < MENDS {
            tell(host, player, "balloon_burnt");
            return Some(InteractionResult::Fail);
        }
        if !set(host, level, pos, "down") {
            return None;
        }
        if !free {
            let left = held.clone().shrink(MENDS);
            let _ = LivingRef::new(player.entity()).set_hand_item(host, event.click.hand, left);
        }
        sound(
            host,
            level,
            "minecraft:block.wool.place",
            top(pos),
            1.0,
            0.8,
        );
        Some(InteractionResult::Success)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        let pos = event.click.pos;
        let now = level.block_property(host, pos, "balloon")?;
        let key = (level, pos);
        match &*now {
            "none" => {
                tell(host, player, "balloon_burnt");
                return Some(InteractionResult::Fail);
            }
            "down" => {
                let over = [pos[0], pos[1] + 1, pos[2]];
                if level.can_see_sky(host, over) != Some(true) {
                    tell(host, player, "balloon_sky");
                    return Some(InteractionResult::Fail);
                }
                let made = launch(host, level, pos, 0.5, Goes::Up)?;
                set(host, level, pos, "up");
                state().up.insert(key, made);
                tell(host, player, "balloon_up");
            }
            _ => {
                let turned = {
                    let mut st = state();
                    st.up.get_mut(&key).map(|b| {
                        b.goes = match b.goes {
                            Goes::Up => Goes::Down,
                            Goes::Down => Goes::Up,
                            Goes::Burning => Goes::Burning,
                        };
                        b.goes
                    })
                };
                match turned? {
                    Goes::Up => tell(host, player, "balloon_up"),
                    Goes::Down => tell(host, player, "balloon_down"),
                    Goes::Burning => {}
                }
            }
        }
        let crank = "minecraft:block.grindstone.use";
        sound(host, level, crank, top(pos), 0.8, 0.6);
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Winch {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }
}

/// What the game asks of a block entity by its type.
struct Ticks;

#[mod_api::horizon_part]
impl BlockPart for Ticks {}

#[mod_api::horizon_part]
impl BlockEntityPart for Ticks {
    fn block_entity_tick(&self, _: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let mut st = state();
        if st.now % LOOK == LOOK - 1 {
            st.ticked.push(event.pos);
        }
    }
}

// ---------------------------------------------------------------- what brings it down

fn alight(host: &mut dyn ServerHost, key: (LevelRef, Pos), high: f64) {
    let at = top(key.1);
    let at = [at[0], at[1] + high + rules::MIDDLE, at[2]];
    for (name, pitch) in [
        ("minecraft:item.firecharge.use", 0.5),
        ("minecraft:entity.generic.explode", 0.7),
    ] {
        sound(host, key.0, name, at, 6.0, pitch);
    }
}

/// Sets those alight for which `hit` says so, or makes holes in them.
fn strike(host: &mut dyn ServerHost, level: LevelRef, holes: f64, hit: impl Fn(V3, f64) -> bool) {
    let mut lit = Vec::new();
    {
        let mut st = state();
        for (key, b) in st.up.iter_mut().filter(|((l, _), _)| *l == level) {
            if b.goes != Goes::Burning && hit(top(key.1), b.high) {
                b.holes += holes;
                if b.holes >= HOLES {
                    b.goes = Goes::Burning;
                    lit.push((*key, b.high));
                }
            }
        }
    }
    for (key, high) in lit {
        alight(host, key, high);
    }
}

/// A bullet flew from `from` to `to`. `hot`: it burns.
pub fn shot(host: &mut dyn ServerHost, level: LevelRef, from: V3, to: V3, hot: bool) {
    let holes = if hot { HOLES / 2.0 } else { 1.0 };
    strike(host, level, holes, |winch, high| {
        rules::hit(from, to, winch, high)
    });
}

/// Something burst in the air.
pub fn burst(host: &mut dyn ServerHost, level: LevelRef, at: V3, radius: f64) {
    strike(host, level, HOLES, |winch, high| {
        rules::reached(at, radius, winch, high)
    });
}

/// Who glides or hangs from a parachute falls when they meet a cable.
fn catch(host: &mut dyn ServerHost) {
    let up: Vec<(LevelRef, V3, f64)> = {
        let mut st = state();
        if st.up.is_empty() {
            st.flew.clear();
            return;
        }
        let all = st.up.iter().filter(|(_, b)| b.goes != Goes::Burning);
        all.map(|((l, p), b)| (*l, top(*p), b.high)).collect()
    };
    for player in host.players().server_players() {
        let e = player.entity();
        let living = LivingRef::new(e);
        let glides = living.is_gliding(host) == Some(true);
        let floats = !glides && kit::floats(host, Holder::Player(player.uuid()));
        let at = e.position(host).filter(|_| glides || floats);
        let (Some(at), Some(level)) = (at, player.level(host)) else {
            state().flew.remove(&player.uuid());
            continue;
        };
        let was = state().flew.insert(player.uuid(), at).unwrap_or(at);
        // Who was put somewhere else did not fly there.
        let was = if thrown::apart(was, at) > 12.0 {
            at
        } else {
            was
        };
        let met = |(l, winch, high): &&(LevelRef, V3, f64)| {
            *l == level && rules::caught(was, at, *winch, *high)
        };
        if up.iter().find(met).is_none() {
            continue;
        }
        if glides {
            living.stop_gliding(host);
        } else {
            kit::pulled(player, false);
        }
        sound(host, level, "minecraft:block.chain.break", at, 2.0, 0.6);
        tell(host, player, "balloon_caught");
        thrown::harm(host, e, "minecraft:fly_into_wall", CRASH, 0);
    }
}

/// Phantoms are no wiser.
fn catch_phantoms(host: &mut dyn ServerHost) {
    let all: Vec<(LevelRef, V3, f64)> = {
        let st = state();
        let all = st.up.iter().filter(|(_, b)| b.goes != Goes::Burning);
        all.map(|((l, p), b)| (*l, top(*p), b.high)).collect()
    };
    for (level, winch, high) in all {
        let low = [winch[0] - 6.0, winch[1], winch[2] - 6.0];
        let up = [winch[0] + 6.0, winch[1] + high + 8.0, winch[2] + 6.0];
        for e in level.entities_in(host, low, up).unwrap_or_default() {
            let phantom = e
                .kind(host)
                .is_some_and(|k| k.id(host) == "minecraft:phantom");
            let Some(at) = e.position(host).filter(|_| phantom) else {
                continue;
            };
            if rules::caught(at, at, winch, high) {
                sound(host, level, "minecraft:block.chain.hit", at, 1.5, 0.6);
                thrown::harm(host, e, "minecraft:fly_into_wall", CRASH, 0);
            }
        }
    }
}

// ---------------------------------------------------------------- each tick

/// Moves one balloon on. False when it is down.
fn step(host: &mut dyn ServerHost, (level, pos): (LevelRef, Pos), b: &mut Balloon) -> bool {
    let was = b.high;
    b.high = match b.goes {
        Goes::Up => (b.high + RISES).min(HIGH),
        Goes::Down => b.high - SINKS,
        Goes::Burning => b.high - FALLS,
    };
    let from = top(pos);
    if b.high <= 0.0 {
        gone(host, b);
        let burnt = b.goes == Goes::Burning;
        set(host, level, pos, if burnt { "none" } else { "down" });
        if burnt {
            for [x, z] in [[2, 1], [-1, 2], [-2, -1], [1, -2]] {
                fire::spark(host, level, [pos[0] + x, pos[1], pos[2] + z]);
            }
        }
        return false;
    }
    // Its nose points into the wind.
    let [x, z] = weather::wind(host, level);
    let yaw = x.atan2(-z).to_degrees() as f32;
    let at = [from[0], from[1] + b.high, from[2]];
    let _ = b.body.teleport_to(host, at, Some([yaw, 0.0]));
    if (b.high - was).abs() > 0.01 {
        let cable = DisplayRef::new(b.cable);
        let still = [0.0, 0.0, 0.0, 1.0];
        let long = Transformation {
            translation: [0.0, b.high as f32 / 2.0, 0.0],
            left_rotation: still,
            scale: [THICK, b.high as f32, THICK],
            right_rotation: still,
        };
        cable.set_transformation(host, long);
        cable.set_start_interpolation(host, 0);
        if b.goes != Goes::Burning {
            sound(host, level, "minecraft:block.chain.step", from, 0.7, 0.6);
        }
    }
    true
}

fn flames(host: &mut dyn ServerHost) {
    let Some(keys) = KEYS.get() else { return };
    let lit: Vec<(LevelRef, V3)> = {
        let st = state();
        let all = st.up.iter().filter(|(_, b)| b.goes == Goes::Burning);
        all.map(|((l, p), b)| (*l, [top(*p)[0], top(*p)[1] + b.high, top(*p)[2]]))
            .collect()
    };
    for (level, at) in lit {
        let at = [at[0], at[1] + rules::MIDDLE - 1.0, at[2]];
        for (what, count) in [(keys.flame, 40), (keys.smoke, 24)] {
            let what = ParticleOptions::simple(what);
            level.send_particles(host, &what, None, at, [2.4, 1.2, 2.4], 0.04, count);
        }
    }
}

/// Which winches there are, and which of them have a balloon in the air.
fn look(host: &mut dyn ServerHost) {
    let ticked = std::mem::take(&mut state().ticked);
    let mut levels: Vec<LevelRef> = Vec::new();
    for player in host.players().server_players() {
        levels.extend(player.level(host).filter(|l| !levels.contains(l)));
    }
    let mut there = Vec::new();
    for pos in ticked {
        for level in &levels {
            if level.block(host, pos).is_some_and(is_winch) && !there.contains(&(*level, pos)) {
                there.push((*level, pos));
            }
        }
    }
    let lost: Vec<Balloon> = {
        let mut st = state();
        let lost: Vec<_> = st
            .up
            .keys()
            .filter(|k| !there.contains(k))
            .copied()
            .collect();
        lost.iter().filter_map(|k| st.up.remove(k)).collect()
    };
    for b in &lost {
        gone(host, b);
    }
    for key in there {
        let up = key.0.block_property(host, key.1, "balloon").as_deref() == Some("up");
        if up
            && !state().up.contains_key(&key)
            && let Some(b) = launch(host, key.0, key.1, HIGH, Goes::Up)
        {
            state().up.insert(key, b);
        }
    }
    let all: Vec<_> = state().up.drain().collect();
    for (key, mut b) in all {
        if step(host, key, &mut b) {
            state().up.insert(key, b);
        }
    }
}

/// Once a tick.
pub fn tick(host: &mut dyn ServerHost) {
    let now = {
        let mut st = state();
        st.now += 1;
        st.now
    };
    if now % LOOK == 0 {
        look(host);
        catch_phantoms(host);
    }
    if now % 2 == 0 {
        flames(host);
    }
    catch(host);
}

pub fn stop() {
    *state() = State::default();
}

pub fn register(r: &mut dyn Registrar) {
    let kind = r.block_entity_type(BALLOON).blocks(&[BALLOON]).build();
    if let Err(e) = r.block_entity_part(&kind, Ticks) {
        eprintln!("trenchline: barrage balloons will not rise: {e:?}");
    }
    let winch = r.block_key(&format!("{ID}:{BALLOON}"));
    r.block_part(winch, Winch);
    r.block_entity_part_on_block(winch, Winch);
    let _ = KEYS.set(Keys {
        winch,
        flame: r.particle_key("minecraft:flame"),
        smoke: r.particle_key("minecraft:large_smoke"),
    });
}
