//! Rats. They come where people live in the dark, steal the food that lies about, and run from
//! whoever comes near. Cats and traps keep them down.
//!
//! The game draws no beast of a mod's own, so a rat is one of the game's rabbits that nobody sees,
//! with a picture that runs where it runs.

use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};

use mod_api::{
    BlockKey, BlockPart, BlockUpdateFlags, ComponentId, Compound, EntityRef, EntityTypeKey, Host,
    InteractionResult, ItemEntityRef, ItemResource, LevelRef, LightLayer, LivingRef, MobRef,
    Registrar, ServerHost, SoundSource, Tag, UseWithoutItemEvent,
};

use crate::engine::ballistics::V3;
use crate::{ID, config, thrown};

type Pos = [i32; 3];

const RAT: &str = "trenchline_rat";
const SHOWS: &str = "trenchline_rat_shown";
/// Ticks between two looks for a place where a rat comes out, and the odds that one does.
const COMES: i64 = 100;
const ODDS: f64 = 0.35;
/// The most rats around a player, and in the world.
const NEAR: usize = 4;
const MOST: usize = 24;
const AROUND: f64 = 24.0;
/// It is gone when nobody is this near, or after a while.
const GONE: f64 = 44.0;
const LIVES: i64 = 20 * 60 * 5;
/// How far it smells food, and how fast it runs there.
const SMELLS: f64 = 10.0;
const RUNS: f64 = 1.1;
/// It is dark enough for them at this light or less.
const DARK: i32 = 7;
/// How far a cat keeps rats away, and how near it catches one.
const CATS: f64 = 12.0;
const CATCHES: f64 = 2.4;
const TRAP_REACH: f64 = 0.8;
/// Where people live: rats come out near these.
const HOMES: [&str; 12] = [
    "duckboards",
    "sandbags",
    "sandbag_wall",
    "trench_boards",
    "field_bed",
    "trench_stove",
    "wattle_fence",
    "tunnel_prop",
    "ammo_crate",
    "map_table",
    "bunker_concrete",
    "field_post",
];

struct Keys {
    homes: Vec<BlockKey>,
    trap: BlockKey,
    shut: BlockKey,
    rabbit: EntityTypeKey,
    display: EntityTypeKey,
    item: EntityTypeKey,
    cats: [EntityTypeKey; 2],
}

static KEYS: OnceLock<Keys> = OnceLock::new();

struct Rat {
    beast: EntityRef,
    shown: EntityRef,
    level: LevelRef,
    at: V3,
    yaw: f32,
    until: i64,
}

#[derive(Default)]
struct State {
    now: i64,
    rats: Vec<Rat>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

fn far(a: V3, b: V3) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt()
}

fn cell(at: V3) -> Pos {
    at.map(|v| v.floor() as i32)
}

fn around(host: &dyn Host, level: LevelRef, at: V3, wide: f64) -> Vec<EntityRef> {
    let all = level.entities_in(host, at.map(|v| v - wide), at.map(|v| v + wide));
    all.unwrap_or_default()
}

fn tagged(host: &dyn Host, e: EntityRef, tag: &str) -> bool {
    e.tags(host).is_some_and(|t| t.iter().any(|t| t == tag))
}

fn squeak(host: &mut dyn ServerHost, level: LevelRef, at: V3, loud: f32) {
    let pitch = 1.5 + thrown::random() as f32 * 0.4;
    let sound = "minecraft:entity.bat.ambient";
    level.play_sound(host, sound, at, SoundSource::Neutral, loud, pitch);
}

fn text(s: &str) -> Tag {
    Tag::String(s.into())
}

fn map<const N: usize>(all: [(&str, Tag); N]) -> Tag {
    let all = all.into_iter().map(|(k, v)| (k.into(), v));
    Tag::Compound(all.collect::<Compound>())
}

fn list(all: Vec<Tag>) -> Tag {
    Tag::List(all.into_iter().collect())
}

/// The picture of a rat.
fn show(host: &mut dyn ServerHost, level: LevelRef, at: V3) -> Option<EntityRef> {
    let looks = map([("minecraft:item_model", text("trenchline:rat"))]);
    let shown = map([
        ("id", text("minecraft:stick")),
        ("count", Tag::Int(1)),
        ("components", looks),
    ]);
    let data = map([
        ("item", shown),
        ("item_display", text("none")),
        ("teleport_duration", Tag::Int(2)),
        ("shadow_radius", Tag::Float(0.2f32.to_bits())),
        ("Tags", list(vec![text(SHOWS)])),
    ]);
    let Tag::Compound(data) = data else {
        return None;
    };
    let id = host.summon(level.dimension_id(), "minecraft:item_display", at, data)?;
    host.entity(id)
}

fn beast(host: &mut dyn ServerHost, level: LevelRef, at: V3) -> Option<EntityRef> {
    let unseen = map([
        ("id", text("minecraft:invisibility")),
        ("duration", Tag::Int(-1)),
        ("show_particles", Tag::Byte(0)),
    ]);
    let small = map([
        ("id", text("minecraft:scale")),
        ("base", Tag::Double(0.75f64.to_bits())),
    ]);
    let data = map([
        ("Silent", Tag::Byte(1)),
        ("DeathLootTable", text("minecraft:empty")),
        ("active_effects", list(vec![unseen])),
        ("attributes", list(vec![small])),
        ("Tags", list(vec![text(RAT)])),
    ]);
    let Tag::Compound(data) = data else {
        return None;
    };
    let id = host.summon(level.dimension_id(), "minecraft:rabbit", at, data)?;
    host.entity(id)
}

/// Whether a cell is dark and people live around it.
fn lair(host: &dyn ServerHost, level: LevelRef, pos: Pos) -> bool {
    let Some(keys) = KEYS.get() else { return false };
    let [x, y, z] = pos;
    let light = level.brightness(host, LightLayer::Block, pos).unwrap_or(15);
    let sky = level.brightness(host, LightLayer::Sky, pos).unwrap_or(15);
    let night = level
        .day_time(host)
        .is_some_and(|t| (13000..23000).contains(&t.rem_euclid(24000)));
    if light > DARK || sky > DARK && !night {
        return false;
    }
    let near = (-4..=4).flat_map(|dx| (-4..=4).map(move |dz| (dx, dz)));
    let mut cells = near.flat_map(|(dx, dz)| (-1..=1).map(move |dy| [x + dx, y + dy, z + dz]));
    cells.any(|p| {
        let block = level.block(host, p);
        block.is_some_and(|b| keys.homes.contains(&b))
    })
}

/// A free cell with a floor, some way from here.
fn hole(host: &dyn ServerHost, level: LevelRef, at: V3) -> Option<Pos> {
    let turn = thrown::random() * std::f64::consts::TAU;
    let way = 5.0 + thrown::random() * 9.0;
    let [x, y, z] = cell([
        at[0] + turn.cos() * way,
        at[1] + 0.2,
        at[2] + turn.sin() * way,
    ]);
    let free = |p: Pos| {
        let [x, y, z] = p.map(f64::from);
        let room = [x + 0.2, y + 0.2, z + 0.2, x + 0.8, y + 0.7, z + 0.8];
        level.has_collisions(host, room) == Some(false)
    };
    let mut ups = [0, -1, 1, -2, 2, -3, 3].into_iter();
    let up = ups.find(|up| free([x, y + up, z]) && !free([x, y + up - 1, z]))?;
    Some([x, y + up, z])
}

/// Now and then a rat comes out near a player.
fn come(host: &mut dyn ServerHost, now: i64) {
    for player in host.players().server_players() {
        let (Some(level), Some(at)) = (player.level(host), player.entity().position(host)) else {
            continue;
        };
        let count = {
            let st = state();
            let near = |r: &&Rat| r.level == level && far(r.at, at) < AROUND;
            (st.rats.len(), st.rats.iter().filter(near).count())
        };
        if count.0 >= MOST
            || count.1 >= NEAR
            || player.is_spectator(host) == Some(true)
            || thrown::random() > ODDS
        {
            continue;
        }
        let Some(pos) = hole(host, level, at) else {
            continue;
        };
        if !lair(host, level, pos) || has_cat(host, level, pos.map(f64::from)) {
            continue;
        }
        let [x, y, z] = pos.map(f64::from);
        born(host, level, [x + 0.5, y + 0.01, z + 0.5], now);
    }
}

pub fn born(host: &mut dyn ServerHost, level: LevelRef, at: V3, now: i64) -> Option<()> {
    let beast = beast(host, level, at)?;
    adopt(host, level, beast, at, now)
}

fn adopt(
    host: &mut dyn ServerHost,
    level: LevelRef,
    beast: EntityRef,
    at: V3,
    now: i64,
) -> Option<()> {
    let Some(shown) = show(host, level, at) else {
        beast.discard(host);
        return None;
    };
    state().rats.push(Rat {
        beast,
        shown,
        level,
        at,
        yaw: 0.0,
        until: now + LIVES,
    });
    Some(())
}

fn has_cat(host: &dyn ServerHost, level: LevelRef, at: V3) -> bool {
    let Some(keys) = KEYS.get() else { return false };
    let all = around(host, level, at, CATS);
    all.into_iter()
        .any(|e| e.kind(host).is_some_and(|k| keys.cats.contains(&k)))
}

/// The ground below a hop, or as far as it fell.
fn floor(host: &dyn ServerHost, level: LevelRef, [x, y, z]: V3) -> f64 {
    let free = |down: f64| {
        let room = [x - 0.1, y - down, z - 0.1, x + 0.1, y - down + 0.1, z + 0.1];
        level.has_collisions(host, room) == Some(false)
    };
    let steps = (1..=20).map(|i| f64::from(i) / 16.0);
    let down = steps.take_while(|down| free(*down)).last().unwrap_or(0.0);
    if down >= 1.25 { y } else { y - down }
}

/// Moves the picture along. False when the rat is gone.
fn run(host: &mut dyn ServerHost, r: &mut Rat, now: i64) -> bool {
    let alive = LivingRef::new(r.beast).alive(host) == Some(true);
    let Some(at) = r.beast.position(host).filter(|_| alive) else {
        r.shown.discard(host);
        squeak(host, r.level, r.at, 0.6);
        return false;
    };
    let way = [at[0] - r.at[0], at[2] - r.at[2]];
    if way[0].hypot(way[1]) > 0.02 {
        r.yaw = (-way[0]).atan2(way[1]).to_degrees() as f32;
    }
    if far(at, r.at) > 1e-3 {
        // A rabbit hops. A rat keeps to the ground.
        r.at = [at[0], floor(host, r.level, at), at[2]];
        let _ = r.shown.teleport_to(host, r.at, Some([r.yaw, 0.0]));
    }
    if (now + i64::from(r.beast.id() % 20)) % 20 != 0 {
        return true;
    }
    think(host, r, now)
}

/// Once a second: whether it stays, and where it goes.
fn think(host: &mut dyn ServerHost, r: &Rat, now: i64) -> bool {
    let players = r.level.online_players(host).unwrap_or_default();
    let near = players
        .iter()
        .filter_map(|p| p.entity().position(host))
        .map(|p| far(p, r.at))
        .fold(f64::MAX, f64::min);
    if near > GONE || now > r.until && near > 10.0 || !config::rats() {
        r.beast.discard(host);
        r.shown.discard(host);
        return false;
    }
    if thrown::random() < 0.12 {
        squeak(host, r.level, r.at, 0.25);
    }
    let Some(keys) = KEYS.get() else { return true };
    if trapped(host, r) {
        return true;
    }
    let mut food: Option<(EntityRef, V3)> = None;
    for e in around(host, r.level, r.at, SMELLS) {
        let (Some(kind), Some(at)) = (e.kind(host), e.position(host)) else {
            continue;
        };
        if keys.cats.contains(&kind) {
            if far(at, r.at) <= CATCHES {
                let sound = "minecraft:entity.cat.hiss";
                r.level
                    .play_sound(host, sound, at, SoundSource::Neutral, 0.8, 1.1);
                r.beast
                    .hurt(host, "minecraft:mob_attack", 20.0, Some(e), Some(e));
                return true;
            }
            // The cat goes after it.
            MobRef::new(e).move_to(host, r.at, 1.3);
        } else if kind == keys.item && is_food(host, e) {
            let nearer = food.is_none_or(|(_, was)| far(at, r.at) < far(was, r.at));
            food = if nearer { Some((e, at)) } else { food };
        }
    }
    let bait = food.or_else(|| Some((r.beast, bait(host, r)?)));
    let Some((what, at)) = bait else { return true };
    if what != r.beast && far(at, r.at) < 1.3 {
        eat(host, r, what);
    } else if near > 3.5 {
        MobRef::new(r.beast).move_to(host, at, RUNS);
    }
    true
}

fn is_food(host: &dyn ServerHost, e: EntityRef) -> bool {
    let stack = ItemEntityRef::new(e).stack(host);
    let food = ComponentId::new("minecraft:food");
    matches!((stack, food), (Some(s), Some(id)) if ItemResource::of(&s).value(host, &id).is_some())
}

fn eat(host: &mut dyn ServerHost, r: &Rat, what: EntityRef) {
    let item = ItemEntityRef::new(what);
    match item.stack(host).and_then(|s| s.shrink(1)) {
        Some(left) => _ = item.set_stack(host, left),
        None => _ = what.discard(host),
    }
    let sound = "minecraft:entity.generic.eat";
    r.level
        .play_sound(host, sound, r.at, SoundSource::Neutral, 0.4, 1.7);
}

/// The nearest open trap it smells.
fn bait(host: &dyn ServerHost, r: &Rat) -> Option<V3> {
    let keys = KEYS.get()?;
    let [x, y, z] = cell(r.at);
    let near = (-5..=5).flat_map(|dx| (-5..=5).map(move |dz| (dx, dz)));
    let cells = near.flat_map(|(dx, dz)| (-1..=1).map(move |dy| [x + dx, y + dy, z + dz]));
    let traps = cells.filter(|p| r.level.block(host, *p) == Some(keys.trap));
    let middle = |[x, y, z]: Pos| [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5];
    traps
        .map(middle)
        .min_by(|a, b| far(*a, r.at).total_cmp(&far(*b, r.at)))
}

fn trapped(host: &mut dyn ServerHost, r: &Rat) -> bool {
    let Some(at) = bait(host, r).filter(|at| far(*at, r.at) <= TRAP_REACH) else {
        return false;
    };
    snap(host, r.level, cell(at), "rat_trap_shut");
    r.beast.hurt(host, "minecraft:generic", 100.0, None, None);
    let sound = "minecraft:block.iron_trapdoor.close";
    r.level
        .play_sound(host, sound, at, SoundSource::Blocks, 0.7, 1.8);
    true
}

fn snap(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, id: &str) -> bool {
    let turned = level.block_property(host, pos, "facing");
    let turned = turned.map_or(String::new(), |f| format!("[facing={f}]"));
    let Some(to) = host.block_state_id(&format!("{ID}:{id}{turned}")) else {
        return false;
    };
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    level.set_block(host, pos, to, flags) == Ok(true)
}

struct Shut;

#[mod_api::horizon_part]
impl BlockPart for Shut {
    /// Empties the trap and sets it again.
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let level = host.player(event.click.player)?.level(host)?;
        let pos = event.click.pos;
        if snap(host, level, pos, "rat_trap") {
            let at = pos.map(|v| f64::from(v) + 0.5);
            let sound = "minecraft:block.iron_trapdoor.open";
            level.play_sound(host, sound, at, SoundSource::Blocks, 0.6, 1.8);
        }
        Some(InteractionResult::Success)
    }
}

/// Rats of a server that was stopped get their picture back, and pictures without a rat go.
fn find_lost(host: &mut dyn ServerHost, now: i64) {
    let Some(keys) = KEYS.get() else { return };
    let (beasts, shown): (Vec<EntityRef>, Vec<EntityRef>) = {
        let st = state();
        st.rats.iter().map(|r| (r.beast, r.shown)).unzip()
    };
    for player in host.players().server_players() {
        let (Some(level), Some(at)) = (player.level(host), player.entity().position(host)) else {
            continue;
        };
        for e in around(host, level, at, GONE) {
            let kind = e.kind(host);
            if kind == Some(keys.display) && !shown.contains(&e) && tagged(host, e, SHOWS) {
                e.discard(host);
            } else if kind == Some(keys.rabbit) && !beasts.contains(&e) && tagged(host, e, RAT) {
                // They are only here while someone is, so there is no use in keeping it.
                e.discard(host);
            }
        }
    }
    state().now = now;
}

/// Once a tick.
pub fn tick(host: &mut dyn ServerHost) {
    let now = {
        let mut st = state();
        st.now += 1;
        st.now
    };
    let rats = std::mem::take(&mut state().rats);
    for mut r in rats {
        if run(host, &mut r, now) {
            state().rats.push(r);
        }
    }
    if now % COMES == 0 && config::rats() {
        come(host, now);
    }
    if now % 200 == 50 {
        find_lost(host, now);
    }
}

pub fn stop(host: &mut dyn ServerHost) {
    for r in std::mem::take(&mut state().rats) {
        r.beast.discard(host);
        r.shown.discard(host);
    }
    *state() = State::default();
}

pub fn register(r: &mut dyn Registrar) {
    let ours = |path: &str| format!("{ID}:{path}");
    let keys = Keys {
        homes: HOMES.iter().map(|id| r.block_key(&ours(id))).collect(),
        trap: r.block_key(&ours("rat_trap")),
        shut: r.block_key(&ours("rat_trap_shut")),
        rabbit: r.entity_type_key("minecraft:rabbit"),
        display: r.entity_type_key("minecraft:item_display"),
        item: r.entity_type_key("minecraft:item"),
        cats: ["minecraft:cat", "minecraft:ocelot"].map(|id| r.entity_type_key(id)),
    };
    r.block_part(keys.shut, Shut);
    let _ = KEYS.set(keys);
}
