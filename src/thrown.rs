//! Grenades, clouds and flares on the server.
//!
//! What flies is an item entity nobody can pick up: the game moves it, shows it to everyone and
//! draws it with the item's own model. This file bounces it and decides when it goes off.

use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};

use mod_api::item::item_stack::ItemStack;
use mod_api::{
    ActiveEffect, BlockState, ClipBlock, ClipFluid, EffectKey, EntityRef, EquipmentSlot, Hand,
    LevelRef, LivingRef, LivingVisibilityEvent, ParticleKey, ParticleOptions, PlayerRef, Registrar,
    ServerHost, SoundSource,
};

use crate::engine::ballistics::{self, Rng, V3};
use crate::engine::cloud::{self, Cell, Kind};
use crate::engine::thrown::{self as rules, Effect, Grenade};
use crate::items::{self, Flare};
use crate::net::{Fire, GlowAt, Prime, Throw};
use crate::server::{put, wound};
use crate::{ID, craters, fire, night, powder, traps, vehicles};

pub const BLAST_DAMAGE: &str = "trenchline:grenade";
const GAS_DAMAGE: &str = "trenchline:gas";
/// The game never lets an item with this delay be picked up or joined to another.
const NEVER: u32 = 32767;
/// Ticks between two flares from one pistol.
const FLARE_RELOAD: i64 = 40;
/// Ticks between two rifle grenades.
const LOB_RELOAD: i64 = 60;
const FLARE_SPEED: f64 = 1.9;
const FLARE_LASTS: i64 = 600;
/// Blocks a burning flare sinks in a tick.
const FLARE_SINKS: f64 = 0.05;
/// How far from a flare players are shown its light, in blocks.
const LIGHT_SEEN: f64 = 128.0;
/// Ticks between two looks at the wind.
const BLOWS: i64 = 10;
/// The most clouds at once. The oldest goes when there are more.
const MOST_CLOUDS: usize = 24;
/// Ticks until phosgene is felt.
const PHOSGENE_WAITS: i64 = 100;

struct Primed {
    slot: u32,
    grenade: &'static Grenade,
    /// When it goes off, in the hand or out of it.
    due: i64,
}

struct Flying {
    entity: EntityRef,
    /// What it sticks to: a wall, or someone and where on them.
    stuck: Option<Option<(EntityRef, V3)>>,
    grenade: &'static Grenade,
    thrower: u128,
    due: i64,
    at: V3,
    motion: V3,
}

struct Cloud {
    level: LevelRef,
    kind: Kind,
    cells: Vec<Cell>,
    born: i64,
    thrower: u128,
    /// How far the wind has taken it, short of a whole block.
    carried: [f64; 2],
}

struct Dose {
    entity: EntityRef,
    due: i64,
    thrower: u128,
}

struct Burning {
    id: u16,
    entity: EntityRef,
    level: LevelRef,
    flare: &'static Flare,
    born: i64,
    /// Whether it has reached the top of its flight.
    lit: bool,
    /// The blocks players are shown as lights.
    lights: Vec<Cell>,
}

#[derive(Default)]
struct State {
    now: i64,
    primed: HashMap<u128, Primed>,
    flying: Vec<Flying>,
    clouds: Vec<Cloud>,
    doses: Vec<Dose>,
    flares: Vec<Burning>,
    /// How many flares there were.
    count: u16,
    reloading: HashMap<u128, i64>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);
static RNG: LazyLock<Mutex<Rng>> = LazyLock::new(|| Mutex::new(Rng::new(0x1915)));

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn random() -> f64 {
    RNG.lock().unwrap_or_else(|e| e.into_inner()).unit()
}

struct Keys {
    dust: ParticleKey,
    puff: ParticleKey,
    flame: ParticleKey,
    lava: ParticleKey,
    soot: ParticleKey,
    smoke: ParticleKey,
    nausea: EffectKey,
    slowness: EffectKey,
}

static KEYS: OnceLock<Keys> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let _ = KEYS.set(Keys {
        dust: r.particle_key("minecraft:dust"),
        puff: r.particle_key("minecraft:campfire_cosy_smoke"),
        flame: r.particle_key("minecraft:flame"),
        lava: r.particle_key("minecraft:lava"),
        soot: r.particle_key("minecraft:large_smoke"),
        smoke: r.particle_key("minecraft:smoke"),
        nausea: r.effect_key("minecraft:nausea"),
        slowness: r.effect_key("minecraft:slowness"),
    });
}

/// Whether tear gas keeps this one from aiming.
pub fn blinded(host: &dyn mod_api::Host, entity: EntityRef) -> bool {
    let Some(keys) = KEYS.get() else { return false };
    let effects = LivingRef::new(entity).effects(host).unwrap_or_default();
    effects.iter().any(|e| e.id == keys.nausea)
}

/// The slot and stack in the main hand of a player who can act.
fn in_hand(host: &dyn ServerHost, player: PlayerRef) -> Option<(u32, ItemStack)> {
    let living = LivingRef::new(player.entity());
    if player.is_spectator(host) == Some(true) || living.health(host)? <= 0.0 {
        return None;
    }
    let slot = player.selected_slot(host)?;
    Some((slot as u32, living.hand_item(host, Hand::Main)?))
}

/// Takes one from a slot; in creative there is always another. False if it could not.
fn use_one(host: &mut dyn ServerHost, player: PlayerRef, slot: u32, stack: &ItemStack) -> bool {
    player.is_creative(host) == Some(true) || put(host, player, slot, stack.clone().shrink(1))
}

fn sound(host: &mut dyn ServerHost, level: LevelRef, name: &str, at: V3, volume: f32, pitch: f32) {
    level.play_sound(host, name, at, SoundSource::Players, volume, pitch);
}

// ---------------------------------------------------------------- grenades

/// The pin is out.
pub fn prime(host: &mut dyn ServerHost, player: PlayerRef, ask: &Prime) {
    let Some((slot, stack)) = in_hand(host, player) else {
        return;
    };
    let Some(grenade) = items::grenade(&stack) else {
        return;
    };
    if slot != u32::from(ask.slot) || grenade.rifle {
        return;
    }
    {
        let mut st = state();
        if st.primed.contains_key(&player.uuid()) {
            return;
        }
        let due = st.now + grenade.fuse;
        st.primed
            .insert(player.uuid(), Primed { slot, grenade, due });
    }
    if let (Some(level), Some(at)) = (player.level(host), player.entity().eye_position(host)) {
        sound(host, level, &format!("{ID}:gun.dry_fire"), at, 0.7, 1.4);
    }
}

pub fn throw(host: &mut dyn ServerHost, player: PlayerRef, ask: &Throw) {
    if !ask.yaw.is_finite() || !(-90.0..=90.0).contains(&ask.pitch) {
        return;
    }
    let Some(primed) = state().primed.remove(&player.uuid()) else {
        return;
    };
    let dir = ballistics::look(ask.yaw.into(), ask.pitch.into());
    let own = player.entity().velocity(host).unwrap_or_default();
    let motion = rules::throw(primed.grenade.speed, ask.soft, dir, own);
    release(host, player, &primed, motion);
}

/// The primed grenade leaves the hand, if the player still has it.
fn release(host: &mut dyn ServerHost, player: PlayerRef, primed: &Primed, motion: V3) {
    let slots = player.inventory_slots(host).unwrap_or_default();
    let Some((slot, stack)) = slots.into_iter().find(|(s, _)| *s == primed.slot) else {
        return;
    };
    if !items::grenade(&stack).is_some_and(|g| g.id == primed.grenade.id) {
        return;
    }
    let (Some(level), Some(eye)) = (player.level(host), player.entity().eye_position(host)) else {
        return;
    };
    if !use_one(host, player, slot, &stack) {
        return;
    }
    let at = [eye[0], eye[1] - 0.2, eye[2]];
    if state().now >= primed.due {
        return go_off(host, level, primed.grenade, at, player.uuid());
    }
    let Some(entity) = launch(host, level, &stack, at, motion) else {
        return;
    };
    let _ = LivingRef::new(player.entity()).swing(host, Hand::Main, true);
    sound(host, level, "minecraft:entity.snowball.throw", at, 0.6, 0.7);
    fly(
        entity,
        primed.grenade,
        player.uuid(),
        primed.due,
        at,
        motion,
    );
}

fn fly(entity: EntityRef, grenade: &'static Grenade, thrower: u128, due: i64, at: V3, motion: V3) {
    state().flying.push(Flying {
        entity,
        stuck: None,
        grenade,
        thrower,
        due,
        at,
        motion,
    });
}

/// A grenade falls with its pin already out, and goes off soon.
pub fn drop_live(
    host: &mut dyn ServerHost,
    level: LevelRef,
    grenade: &'static Grenade,
    stack: &ItemStack,
    at: V3,
    thrower: u128,
) {
    const SOON: i64 = 14;
    let motion = [0.0, 0.1, 0.0];
    let due = state().now + SOON;
    if let Some(entity) = launch(host, level, stack, at, motion) {
        fly(entity, grenade, thrower, due, at, motion);
    }
}

/// Fires a rifle grenade from the cup on the rifle in hand.
pub fn lob(host: &mut dyn ServerHost, player: PlayerRef, ask: &Fire) {
    if !ask.yaw.is_finite() || !(-90.0..=90.0).contains(&ask.pitch) {
        return;
    }
    let Some((slot, gun)) = in_hand(host, player) else {
        return;
    };
    let cup = items::fitted(&gun).is_some_and(|(_, spec)| spec.lobs);
    if !cup || slot != u32::from(ask.slot) || blinded(host, player.entity()) {
        return;
    }
    let (Some(level), Some(eye)) = (player.level(host), player.entity().eye_position(host)) else {
        return;
    };
    let now = {
        let mut st = state();
        let now = st.now;
        let ready = st.reloading.entry(player.uuid()).or_default();
        if now < *ready {
            return;
        }
        *ready = now + LOB_RELOAD;
        now
    };
    let slots = player.inventory_slots(host).unwrap_or_default();
    let found = slots
        .into_iter()
        .find_map(|(slot, s)| items::grenade(&s).filter(|g| g.rifle).map(|g| (slot, s, g)));
    let Some((slot, stack, grenade)) = found else {
        state().reloading.remove(&player.uuid());
        let line = mod_api::Text::translate(format!("message.{ID}.no_rifle_grenade"), Vec::new());
        let _ = player.action_bar(host, line);
        return sound(host, level, &format!("{ID}:gun.dry_fire"), eye, 0.7, 1.0);
    };
    if !use_one(host, player, slot, &stack) {
        return;
    }
    let dir = ballistics::look(ask.yaw.into(), ask.pitch.into());
    let at = ballistics::along(eye, dir, 1.0);
    let motion = dir.map(|v| v * grenade.speed);
    let Some(entity) = launch(host, level, &stack, at, motion) else {
        return;
    };
    let name = format!("{ID}:artillery.fire_mortar");
    sound(host, level, &name, at, 2.0, 1.5);
    if let Some(k) = KEYS.get() {
        let smoke = ParticleOptions::simple(k.smoke);
        level.send_particles(host, &smoke, None, at, [0.05; 3], 0.02, 8);
    }
    fly(
        entity,
        grenade,
        player.uuid(),
        now + grenade.fuse,
        at,
        motion,
    );
}

/// One of `stack` as a thing in the world that nobody can pick up.
pub fn launch(
    host: &mut dyn ServerHost,
    level: LevelRef,
    stack: &ItemStack,
    at: V3,
    motion: V3,
) -> Option<EntityRef> {
    let one = ItemStack::of(stack.item());
    let [x, y, z] = at;
    let made = level.spawn_item_with_motion(host, x, y, z, one, motion, NEVER);
    let entity = match made {
        Ok(entity) => entity?,
        Err(e) => {
            eprintln!("trenchline: could not throw an item: {e:?}");
            return None;
        }
    };
    // Saved with the world, it would lie there for ever and never go off.
    entity.set_saved(host, false);
    entity.set_invulnerable(host, true);
    Some(entity)
}

fn tick_primed(host: &mut dyn ServerHost) {
    let (now, primed): (i64, Vec<(u128, u32, i64)>) = {
        let st = state();
        let all = st.primed.iter().map(|(id, p)| (*id, p.slot, p.due));
        (st.now, all.collect())
    };
    for (id, slot, due) in primed {
        let player = host.player(id);
        let holding = player.is_some_and(|p| {
            in_hand(host, p).is_some_and(|(s, stack)| s == slot && items::grenade(&stack).is_some())
        });
        if holding && now < due {
            continue;
        }
        let Some(primed) = state().primed.remove(&id) else {
            continue;
        };
        // Held too long it goes off in the hand; put away, it falls at the feet.
        if let Some(player) = player {
            release(host, player, &primed, [0.0, 0.05, 0.0]);
        }
    }
}

fn tick_flying(host: &mut dyn ServerHost) {
    let (now, flying) = {
        let mut st = state();
        (st.now, std::mem::take(&mut st.flying))
    };
    let mut still = Vec::new();
    for mut f in flying {
        let level = f.entity.level(host);
        let here = f.entity.position(host);
        let (Some(level), Some(at)) = (level, here) else {
            continue; // its land was unloaded, or it is gone
        };
        let motion = f.entity.velocity(host).unwrap_or_default();
        let bounced = rules::bounce(f.motion, motion);
        let rests = f.entity.on_ground(host) == Some(true);
        if let Some(to) = f.stuck
            && now < f.due
        {
            // On someone it goes where they go.
            if let Some((who, off)) = to {
                match who.position(host) {
                    Some(p) => {
                        let at = std::array::from_fn(|i| p[i] + off[i]);
                        let _ = f.entity.teleport_to(host, at, None);
                    }
                    None => {
                        f.entity.set_no_gravity(host, false);
                        f.stuck = None;
                    }
                }
            } else {
                f.entity.set_velocity(host, [0.0; 3]);
            }
            f.at = at;
            still.push(f);
            continue;
        }
        if f.grenade.sticky && f.stuck.is_none() {
            let thrower = host.player(f.thrower).map(|p| p.entity());
            let near = level.ray_trace_entities(host, f.at, at, 0.25, thrower);
            let who = near
                .unwrap_or_default()
                .into_iter()
                .find(|h| h.entity != f.entity && LivingRef::new(h.entity).health(host).is_some());
            let ours: Vec<EntityRef> = thrower.into_iter().collect();
            let who = match who {
                Some(h) => Some((h.entity, h.location)),
                None => vehicles::met(host, level, f.at, at, &ours).map(|m| (m.who, m.at)),
            };
            let on = who.and_then(|(who, place)| {
                let p = who.position(host)?;
                Some((who, std::array::from_fn(|i| place[i] - p[i])))
            });
            if on.is_some() || bounced.is_some() || rests {
                f.stuck = Some(on);
                f.entity.set_no_gravity(host, true);
                f.entity.set_velocity(host, [0.0; 3]);
                sound(
                    host,
                    level,
                    "minecraft:block.slime_block.place",
                    at,
                    1.0,
                    0.8,
                );
                f.at = at;
                still.push(f);
                continue;
            }
        }
        let mut hit = f.grenade.impact && (bounced.is_some() || rests);
        if f.grenade.impact && !hit {
            let thrower = host.player(f.thrower).map(|p| p.entity());
            let near = level.ray_trace_entities(host, f.at, at, 0.2, thrower);
            hit = near
                .unwrap_or_default()
                .iter()
                .any(|h| h.entity != f.entity && LivingRef::new(h.entity).health(host).is_some());
            let ours: Vec<EntityRef> = thrower.into_iter().collect();
            hit = hit || vehicles::met(host, level, f.at, at, &ours).is_some();
        }
        if hit || now >= f.due {
            f.entity.discard(host);
            go_off(host, level, f.grenade, at, f.thrower);
            continue;
        }
        if let Some(motion) = bounced {
            f.entity.set_velocity(host, motion);
            sound(host, level, "minecraft:block.chain.place", at, 0.5, 1.5);
        }
        if let (Some(k), 0) = (KEYS.get(), now % 2) {
            let smoke = ParticleOptions::simple(k.smoke);
            let above = [at[0], at[1] + 0.3, at[2]];
            level.send_particles(host, &smoke, None, above, [0.0; 3], 0.0, 1);
        }
        f.motion = bounced.unwrap_or(motion);
        f.at = at;
        still.push(f);
    }
    // Something may have been thrown meanwhile.
    state().flying.append(&mut still);
}

fn go_off(host: &mut dyn ServerHost, level: LevelRef, grenade: &Grenade, at: V3, thrower: u128) {
    let at = [at[0], at[1] + 0.25, at[2]];
    match grenade.effect {
        Effect::Blast { damage, radius } => blast(host, level, at, damage, radius, thrower),
        Effect::Cloud(kind) => let_out(host, level, kind, at, thrower),
    }
}

pub fn blast(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: V3,
    damage: f64,
    radius: f64,
    thrower: u128,
) {
    shatter(host, level, at, [damage, radius, damage], thrower);
}

pub fn apart(a: V3, b: V3) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt()
}

/// A blast that breaks blocks as one with the damage `digs` would.
pub fn shatter(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: V3,
    [damage, radius, digs]: [f64; 3],
    thrower: u128,
) {
    // Who is hurt is found first, while the walls still stand.
    let low = at.map(|v| v - radius);
    let high = at.map(|v| v + radius);
    let mut hurt = Vec::new();
    for entity in level.entities_in(host, low, high).unwrap_or_default() {
        if LivingRef::new(entity).health(host).is_none_or(|h| h <= 0.0) {
            continue;
        }
        let (Some([lo, hi]), Some(eye)) = (entity.bounding_box(host), entity.eye_position(host))
        else {
            continue;
        };
        let near: V3 = std::array::from_fn(|i| at[i].clamp(lo[i], hi[i]));
        let middle: V3 = std::array::from_fn(|i| (lo[i] + hi[i]) / 2.0);
        let feet = [middle[0], lo[1] + 0.1, middle[2]];
        let open = [eye, middle, feet].into_iter().filter(|to| {
            let clip = level.clip(host, at, *to, ClipBlock::Collider, ClipFluid::None);
            clip.is_some_and(|c| c.miss)
        });
        let seen = open.count() as f64 / 3.0;
        let far = (0..3)
            .map(|i| (at[i] - near[i]).powi(2))
            .sum::<f64>()
            .sqrt();
        let amount = rules::blast(damage, radius, far, seen);
        if amount >= 0.5 {
            hurt.push((entity, amount));
        }
    }
    let steel = vehicles::reached(host, level, at, radius);
    craters::blast(host, level, at, digs);
    for (entity, amount) in hurt {
        harm(host, entity, BLAST_DAMAGE, amount, thrower);
    }
    vehicles::blast(host, level, at, [damage, radius], steel, thrower);
    traps::shaken(host, level, at, radius, thrower);
    crate::balloon::burst(host, level, at, radius);
    powder::reached(level, at, radius);
}

/// Hurts someone in the thrower's name, if the thrower is still here.
pub fn harm(host: &mut dyn ServerHost, entity: EntityRef, kind: &str, amount: f64, thrower: u128) {
    match host.player(thrower) {
        Some(p) if p.entity() != entity => wound(host, p, entity, kind, amount, false),
        by => {
            let by = by.map(|p| p.entity());
            entity.hurt(host, kind, amount as f32, None, by);
        }
    }
}

// ---------------------------------------------------------------- clouds

fn cell(at: V3) -> Cell {
    at.map(|v| v.floor() as i32)
}

fn middle(c: Cell) -> V3 {
    c.map(|v| f64::from(v) + 0.5)
}

pub fn let_out(host: &mut dyn ServerHost, level: LevelRef, kind: Kind, at: V3, thrower: u128) {
    let open = |a: Cell, b: Cell| {
        let clip = level.clip(
            host,
            middle(a),
            middle(b),
            ClipBlock::Collider,
            ClipFluid::Any,
        );
        clip.is_some_and(|c| c.miss)
    };
    let cells = cloud::spread(kind, cell(at), open);
    let name = match kind {
        Kind::Fire => "minecraft:item.firecharge.use",
        _ => "minecraft:block.fire.extinguish",
    };
    sound(host, level, name, at, 1.5, 0.7);
    if kind == Kind::Fire {
        powder::reached(level, at, 3.0);
        sound(host, level, "minecraft:block.glass.break", at, 1.5, 0.8);
        burst(host, level, at);
        night::light_up(host, level, at, 8);
        return fire::pool(level, &cells, kind.lasts(), thrower);
    }
    settle(level, kind, cells, thrower);
}

fn settle(level: LevelRef, kind: Kind, cells: Vec<Cell>, thrower: u128) {
    let mut st = state();
    let born = st.now;
    if st.clouds.len() >= MOST_CLOUDS {
        st.clouds.remove(0);
    }
    st.clouds.push(Cloud {
        level,
        kind,
        cells,
        born,
        thrower,
        carried: [0.0; 2],
    });
}

/// A bottle of fuel bursts: fire flies up and out.
fn burst(host: &mut dyn ServerHost, level: LevelRef, at: V3) {
    let Some(k) = KEYS.get() else { return };
    let up = [at[0], at[1] + 0.5, at[2]];
    for (key, spread, speed, count) in [
        (k.flame, [0.7, 0.4, 0.7], 0.12, 70),
        (k.lava, [0.3, 0.2, 0.3], 0.0, 14),
        (k.soot, [0.8, 0.5, 0.8], 0.03, 16),
    ] {
        let options = ParticleOptions::simple(key);
        level.send_particles(host, &options, None, up, spread, speed, count);
    }
}

fn tick_clouds(host: &mut dyn ServerHost) {
    let (now, mut clouds) = {
        let mut st = state();
        (st.now, std::mem::take(&mut st.clouds))
    };
    if now % BLOWS == 0 {
        for c in &mut clouds {
            blow(host, c);
        }
    }
    clouds.retain(|c| now - c.born < c.kind.lasts());
    // Each mask's filter wears once a second, however many clouds there are.
    let mut worn = HashSet::new();
    for c in &clouds {
        let age = now - c.born;
        let filled = &c.cells[..c.kind.filled(c.cells.len(), age)];
        if filled.is_empty() {
            continue;
        }
        if now % 2 == 0 {
            show_cloud(host, c, filled);
        }
        if now % 20 == 10 {
            touch(host, c, filled, now, &mut worn);
        }
    }
    let mut st = state();
    clouds.append(&mut st.clouds);
    st.clouds = clouds;
}

/// The wind carries a cloud on, and rain washes gas out of the air twice as fast.
fn blow(host: &mut dyn ServerHost, c: &mut Cloud) {
    if c.kind.is_gas() && crate::weather::wet(host, c.level) > 0 {
        c.born -= BLOWS;
    }
    let wind = crate::weather::wind(host, c.level);
    let step: [i32; 2] = std::array::from_fn(|i| {
        c.carried[i] += wind[i] * BLOWS as f64 / 20.0;
        let whole = c.carried[i].trunc();
        c.carried[i] -= whole;
        whole as i32
    });
    if step == [0, 0] {
        return;
    }
    let level = c.level;
    let open = |a: Cell, b: Cell| {
        let (a, b) = (middle(a), middle(b));
        let clip = level.clip(host, a, b, ClipBlock::Collider, ClipFluid::Any);
        clip.is_some_and(|c| c.miss)
    };
    c.cells = crate::engine::wind::pushed(&c.cells, step, open);
}

fn show_cloud(host: &mut dyn ServerHost, c: &Cloud, filled: &[Cell]) {
    let Some(k) = KEYS.get() else { return };
    let dust = |r: f32, g: f32, b: f32| {
        let mut o = ParticleOptions::simple(k.dust);
        o.color = [r, g, b, 1.0];
        o.scale = 4.0;
        o
    };
    // The blocks for one puff every other tick.
    let (options, each) = match c.kind {
        Kind::Smoke => (ParticleOptions::simple(k.puff), 9),
        // Real fire: `fire`.
        Kind::Fire => return,
        Kind::Tear => (dust(0.92, 0.93, 0.95), 14),
        Kind::Chlorine => (dust(0.72, 0.80, 0.22), 12),
        Kind::Phosgene => (dust(0.80, 0.84, 0.80), 90),
        Kind::Mustard => (dust(0.66, 0.50, 0.18), 16),
    };
    let count = (filled.len() / each).max(1);
    let at: Vec<V3> = (0..count)
        .map(|_| middle(filled[(random() * filled.len() as f64) as usize % filled.len()]))
        .collect();
    let spread = [0.3; 3];
    c.level
        .send_particles_at(host, &options, None, &at, spread, 0.005, 1);
}

/// What a cloud does, once a second, to those in it.
fn touch(
    host: &mut dyn ServerHost,
    c: &Cloud,
    filled: &[Cell],
    now: i64,
    worn: &mut HashSet<EntityRef>,
) {
    if matches!(c.kind, Kind::Smoke | Kind::Fire) {
        return;
    }
    let inside: HashSet<Cell> = filled.iter().copied().collect();
    let edge = |pick: fn(i32, i32) -> i32| -> V3 {
        let start = filled[0];
        let all = filled
            .iter()
            .fold(start, |a, b| std::array::from_fn(|i| pick(a[i], b[i])));
        all.map(f64::from)
    };
    let (low, high) = (edge(i32::min), edge(i32::max).map(|v| v + 1.0));
    for entity in c.level.entities_in(host, low, high).unwrap_or_default() {
        let living = LivingRef::new(entity);
        if living.health(host).is_none_or(|h| h <= 0.0) {
            continue;
        }
        // Gas is breathed.
        let point = entity.eye_position(host);
        if !point.is_some_and(|p| inside.contains(&cell(p))) {
            continue;
        }
        if c.kind.is_gas() && masked(host, living, worn) {
            continue;
        }
        let Some(k) = KEYS.get() else { return };
        let mut give = |effect: EffectKey, ticks: i32, level: i32| {
            living.add_effect(
                host,
                &ActiveEffect::new(effect, ticks, level, false, false, true),
            );
        };
        match c.kind {
            Kind::Smoke | Kind::Fire => {}
            Kind::Tear => give(k.nausea, 120, 0),
            Kind::Chlorine => harm(host, entity, GAS_DAMAGE, 3.0, c.thrower),
            Kind::Phosgene => state().doses.push(Dose {
                entity,
                due: now + PHOSGENE_WAITS,
                thrower: c.thrower,
            }),
            Kind::Mustard => {
                give(k.slowness, 100, 1);
                harm(host, entity, GAS_DAMAGE, 2.0, c.thrower);
            }
        }
    }
}

/// Whether a gas mask keeps the gas out. It wears its filter.
fn masked(host: &mut dyn ServerHost, living: LivingRef, worn: &mut HashSet<EntityRef>) -> bool {
    let horse = living.equipment(host, EquipmentSlot::Body);
    if horse.is_some_and(|s| items::catalog().is_some_and(|c| s.item() == c.gear.horse_mask)) {
        return true;
    }
    let Some(mut mask) = living.equipment(host, EquipmentSlot::Head) else {
        return false;
    };
    let Some(gear) = items::catalog().map(|c| &c.gear) else {
        return false;
    };
    if mask.item() != gear.mask {
        return false;
    }
    let entity = living.entity();
    let creative = living
        .player(host)
        .is_some_and(|p| p.is_creative(host) == Some(true));
    if creative || !worn.insert(entity) {
        return true;
    }
    let damage = mask.damage() + 1;
    let spent = damage >= items::MASK_SECONDS;
    mask.set_damage(damage);
    let left = (!spent).then_some(mask);
    if let Err(e) = living.set_equipment(host, EquipmentSlot::Head, left) {
        eprintln!("trenchline: could not wear a gas mask: {e:?}");
    }
    if spent {
        entity.play_sound(host, "minecraft:entity.item.break", 0.8, 1.0);
    }
    true
}

fn tick_doses(host: &mut dyn ServerHost) {
    let due: Vec<Dose> = {
        let mut st = state();
        let now = st.now;
        st.doses.extract_if(.., |d| d.due <= now).collect()
    };
    for d in due {
        if LivingRef::new(d.entity)
            .health(host)
            .is_some_and(|h| h > 0.0)
        {
            harm(host, d.entity, GAS_DAMAGE, 5.0, d.thrower);
        }
    }
}

// ---------------------------------------------------------------- flares

pub fn fire_flare(host: &mut dyn ServerHost, player: PlayerRef, ask: &Fire) {
    if !ask.yaw.is_finite() || !(-90.0..=90.0).contains(&ask.pitch) {
        return;
    }
    let Some((slot, stack)) = in_hand(host, player) else {
        return;
    };
    let ours = items::catalog().is_some_and(|c| c.gear.flare_pistol == stack.item());
    if !ours || slot != u32::from(ask.slot) {
        return;
    }
    let (Some(level), Some(eye)) = (player.level(host), player.entity().eye_position(host)) else {
        return;
    };
    {
        let mut st = state();
        let now = st.now;
        let ready = st.reloading.entry(player.uuid()).or_default();
        if now < *ready {
            return;
        }
        *ready = now + FLARE_RELOAD;
    }
    // The other hand first, to choose the colour.
    const OTHER_HAND: u32 = 40;
    let mut slots = player.inventory_slots(host).unwrap_or_default();
    slots.sort_by_key(|(slot, _)| (*slot != OTHER_HAND, *slot));
    let found = slots
        .into_iter()
        .find_map(|(slot, s)| items::flare(&s).map(|f| (slot, s, f)));
    let Some((slot, stack, flare)) = found else {
        state().reloading.remove(&player.uuid());
        return sound(host, level, &format!("{ID}:gun.dry_fire"), eye, 0.7, 1.0);
    };
    if !use_one(host, player, slot, &stack) {
        return;
    }
    let dir = ballistics::look(ask.yaw.into(), ask.pitch.into());
    let at = ballistics::along(eye, dir, 0.6);
    let motion = dir.map(|v| v * FLARE_SPEED);
    send_up(host, level, &stack, flare, at, motion);
}

/// A burning flare leaves a pistol or a trip wire.
pub fn send_up(
    host: &mut dyn ServerHost,
    level: LevelRef,
    stack: &ItemStack,
    flare: &'static Flare,
    at: V3,
    motion: V3,
) {
    let Some(entity) = launch(host, level, stack, at, motion) else {
        return;
    };
    let name = "minecraft:entity.firework_rocket.launch";
    sound(host, level, name, at, 3.0, 0.8);
    let mut st = state();
    let born = st.now;
    st.count = st.count.wrapping_add(1);
    let id = st.count;
    st.flares.push(Burning {
        id,
        entity,
        level,
        flare,
        born,
        lit: false,
        lights: Vec::new(),
    });
}

fn tick_flares(host: &mut dyn ServerHost) {
    let (now, flares) = {
        let mut st = state();
        (st.now, std::mem::take(&mut st.flares))
    };
    let mut still = Vec::new();
    let mut glows = Vec::new();
    for mut f in flares {
        let age = now - f.born;
        let at = f.entity.position(host).filter(|_| age < FLARE_LASTS);
        let Some(at) = at else {
            f.entity.discard(host);
            show_lights(host, &mut f, Vec::new());
            continue;
        };
        let motion = f.entity.velocity(host).unwrap_or_default();
        let rests = f.entity.on_ground(host) == Some(true);
        if !f.lit && (motion[1] <= 0.0 || rests) {
            f.lit = true;
            f.entity.set_no_gravity(host, true);
            let name = "minecraft:entity.firework_rocket.blast_far";
            sound(host, f.level, name, at, 6.0, 0.9);
        }
        if f.lit && !rests {
            // It hangs under its parachute.
            let drift = [motion[0] * 0.9, -FLARE_SINKS, motion[2] * 0.9];
            f.entity.set_velocity(host, drift);
        }
        let above = [at[0], at[1] + 0.3, at[2]];
        // Its light is drawn by each player's own game (`client::night`).
        let [r, g, b] = f.flare.colour.map(|v| (v * 255.0) as u8);
        glows.push((
            f.level,
            GlowAt {
                id: f.id,
                x: above[0] as f32,
                y: above[1] as f32,
                z: above[2] as f32,
                r,
                g,
                b,
                lit: f.lit,
            },
        ));
        if let (Some(k), 0) = (KEYS.get(), now % 2) {
            let smoke = ParticleOptions::simple(k.smoke);
            // Forced: seen from as far as particles are ever sent.
            f.level
                .send_particles_forced(host, &smoke, None, above, [0.05; 3], 0.01, 1);
        }
        if f.lit && age % 20 == 0 {
            let lights = places_for_light(host, &f, at);
            show_lights(host, &mut f, lights);
        }
        still.push(f);
    }
    state().flares.append(&mut still);
    if now % 2 == 0 {
        night::glows(host, &glows);
    }
}

/// Where a flare's light goes: beside it, and for one that lights the ground, close above that.
fn places_for_light(host: &dyn ServerHost, f: &Burning, at: V3) -> Vec<Cell> {
    let mut out = vec![cell([at[0], at[1] + 0.5, at[2]])];
    if f.flare.lights_ground {
        // On a grid, so that they stay where they are while the flare drifts.
        let grid = |v: f64| (v / 6.0).round() * 6.0 + 0.5;
        for (x, z) in [
            (0.0, 0.0),
            (12.0, 0.0),
            (-12.0, 0.0),
            (0.0, 12.0),
            (0.0, -12.0),
            (18.0, 18.0),
            (-18.0, 18.0),
            (18.0, -18.0),
            (-18.0, -18.0),
            (24.0, 0.0),
            (-24.0, 0.0),
            (0.0, 24.0),
            (0.0, -24.0),
        ] {
            let from = [grid(at[0]) + x, at[1], grid(at[2]) + z];
            let to = [from[0], from[1] - 80.0, from[2]];
            let clip = f
                .level
                .clip(host, from, to, ClipBlock::Collider, ClipFluid::Any);
            if let Some(c) = clip.filter(|c| !c.miss && !c.inside) {
                out.push(cell([from[0], (c.location[1] + 4.0).min(from[1]), from[2]]));
            }
        }
    }
    let air = host.block_state_id("minecraft:air");
    out.retain(|p| air.is_some() && f.level.block_state(host, *p) == air);
    out.dedup();
    out
}

fn show_lights(host: &mut dyn ServerHost, f: &mut Burning, lights: Vec<Cell>) {
    let old = std::mem::replace(&mut f.lights, lights);
    shine(host, f.level, old, &f.lights);
}

/// Shows the players near by lights in these places, and the real blocks where lights were.
///
/// Only their screens change. The world never holds these lights, so none can be left behind in it.
pub fn shine(host: &mut dyn ServerHost, level: LevelRef, old: Vec<Cell>, lights: &[Cell]) {
    let Some(light) = host.block_state_id("minecraft:light[level=15]") else {
        return;
    };
    let gone: Vec<(Cell, BlockState)> = old
        .into_iter()
        .filter(|p| !lights.contains(p))
        .filter_map(|p| Some((p, level.block_state(host, p)?)))
        .collect();
    for player in level.online_players(host).unwrap_or_default() {
        for (pos, real) in &gone {
            let _ = player.show_block(host, *pos, *real);
        }
        for pos in lights {
            let far = player
                .entity()
                .distance_to_sqr(host, pos.map(|v| f64::from(v) + 0.5));
            if far.is_some_and(|d| d < LIGHT_SEEN * LIGHT_SEEN) {
                let _ = player.show_block(host, *pos, light);
            }
        }
    }
}

// ---------------------------------------------------------------- ghillie suits

/// A ghillie suit lets mobs see its wearer only from near by.
pub fn hide(host: &dyn mod_api::Host, event: &mut LivingVisibilityEvent) {
    let Some(gear) = items::catalog().map(|c| &c.gear) else {
        return;
    };
    let slots = [
        EquipmentSlot::Head,
        EquipmentSlot::Chest,
        EquipmentSlot::Legs,
    ];
    // Pieces for different terrains may be mixed.
    let wears = |(slot, items): &(EquipmentSlot, &Vec<_>)| {
        let on = event.entity.equipment(host, *slot);
        on.is_some_and(|s| items.contains(&s.item()))
    };
    let pieces = slots.into_iter().zip(&gear.ghillie).filter(wears).count();
    if pieces == 0 {
        return;
    }
    let entity = event.entity.entity();
    let v = entity.velocity(host).unwrap_or_default();
    let still = v[0] * v[0] + v[2] * v[2] < 0.0025;
    let hidden = still || entity.is_crouching(host) == Some(true);
    event.visibility *= rules::seen_from(pieces as u32, hidden);
}

// ----------------------------------------------------------------

/// Once a tick.
pub fn tick(host: &mut dyn ServerHost) {
    state().now += 1;
    tick_primed(host);
    tick_flying(host);
    tick_clouds(host);
    tick_doses(host);
    tick_flares(host);
}

pub fn logged_out(player: u128) {
    let mut st = state();
    st.primed.remove(&player);
    st.reloading.remove(&player);
}

/// The world closes. The next one must not get this one's grenades.
pub fn stop() {
    *state() = State::default();
}
