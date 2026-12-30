//! Real fire: burning fuel from flamethrowers, Molotovs and incendiary shells lights the game's own
//! fire where it lies. Fuel burns on anything for a while. What can burn goes on burning after it.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};

use mod_api::{
    BlockKey, BlockState, BlockUpdateFlags, Direction, HostBlockStates, LevelRef, LivingRef,
    Registrar, ServerHost,
};

use crate::engine::ballistics::V3;
use crate::engine::cloud::Cell;
use crate::{config, powder, thrown, vehicles};

/// The most blocks that fuel burns on at once.
const MOST: usize = 600;
/// Ticks between two looks at each of them.
const EVERY: i64 = 10;
/// Ticks that it burns after a splash from a flamethrower.
const SPLASH: i64 = 160;
/// The part of a block's own odds to burn away that it has at each look, while fuel burns at it.
const EATS: f64 = 0.0018;
/// Ticks that someone burns who stood in it.
const BURNS: i32 = 140;
const AROUND: [(Direction, Cell, &str); 5] = [
    (Direction::North, [0, 0, -1], "north"),
    (Direction::South, [0, 0, 1], "south"),
    (Direction::West, [-1, 0, 0], "west"),
    (Direction::East, [1, 0, 0], "east"),
    (Direction::Up, [0, 1, 0], "up"),
];

struct Fuel {
    from: i64,
    until: i64,
    thrower: u128,
    /// Whether it has set its block alight.
    lit: bool,
}

#[derive(Default)]
struct State {
    now: i64,
    fuel: HashMap<(LevelRef, Cell), Fuel>,
}

struct Keys {
    wet: Vec<BlockKey>,
    snow: BlockKey,
    ice: Vec<BlockKey>,
    snow_block: BlockKey,
    turf: Vec<BlockKey>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);
static KEYS: OnceLock<Keys> = OnceLock::new();

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn register(r: &mut dyn Registrar) {
    let mut all = |ids: &[&str]| -> Vec<BlockKey> {
        ids.iter()
            .map(|id| r.block_key(&format!("minecraft:{id}")))
            .collect()
    };
    let _ = KEYS.set(Keys {
        wet: all(&[
            "water",
            "lava",
            "bubble_column",
            "seagrass",
            "tall_seagrass",
        ]),
        snow: all(&["snow"])[0],
        ice: all(&["ice", "frosted_ice"]),
        snow_block: all(&["snow_block"])[0],
        turf: all(&["grass_block", "podzol", "mycelium", "dirt_path"]),
    });
}

fn beside(c: Cell, by: Cell) -> Cell {
    std::array::from_fn(|i| c[i] + by[i])
}

/// How readily a block burns away, or 0 if it does not burn.
fn burns(host: &dyn ServerHost, level: LevelRef, at: Cell, face: Direction) -> i32 {
    let Some(state) = level.block_state(host, at) else {
        return 0;
    };
    let odds = level.fire_odds(host, at, state, face).unwrap_or((0, 0));
    if odds.0 > 0 { odds.1.max(1) } else { 0 }
}

/// The fire that would burn here: on the ground, or up the sides of what burns.
fn flames(host: &dyn ServerHost, level: LevelRef, at: Cell) -> Option<BlockState> {
    let under = beside(at, [0, -1, 0]);
    let ground = level.block_state(host, under)?;
    let block = level.block(host, under)?;
    if host.block_in_tag(block, "minecraft:soul_fire_base_blocks") == Some(true) {
        return host.block_state_id("minecraft:soul_fire");
    }
    let plain = host.block_state_id("minecraft:fire")?;
    let stands = host.block_states().is_solid_render(ground) == Some(true)
        || burns(host, level, under, Direction::Up) > 0;
    let fire = if stands {
        plain
    } else {
        let sides: Vec<String> = AROUND
            .iter()
            .filter(|(face, by, _)| burns(host, level, beside(at, *by), face.opposite()) > 0)
            .map(|(.., name)| format!("{name}=true"))
            .collect();
        if sides.is_empty() {
            plain
        } else {
            host.block_state_id(&format!("minecraft:fire[{}]", sides.join(",")))?
        }
    };
    let holds = level.can_survive(host, at, fire).unwrap_or(false);
    holds.then_some(fire)
}

fn is_fire(host: &dyn ServerHost, level: LevelRef, at: Cell) -> bool {
    let state = level.block_state(host, at);
    state.is_some_and(|s| host.block_states().is_fire(s) == Some(true))
}

/// Whether fire can take the place of what is here: nothing, grass, flowers, snow.
fn gives_way(host: &dyn ServerHost, level: LevelRef, at: Cell) -> bool {
    let (Some(state), Some(block), Some(keys)) = (
        level.block_state(host, at),
        level.block(host, at),
        KEYS.get(),
    ) else {
        return false;
    };
    let states = host.block_states();
    let plant = || {
        ["flowers", "crops", "saplings"]
            .iter()
            .any(|t| host.block_in_tag(block, &format!("minecraft:{t}")) == Some(true))
    };
    !keys.wet.contains(&block)
        && (states.is_air(state) == Some(true)
            || states.replaceable(state) == Some(true)
            || block == keys.snow
            || plant())
}

fn set(host: &mut dyn ServerHost, level: LevelRef, at: Cell, to: BlockState) -> bool {
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    level.set_block(host, at, to, flags).unwrap_or(false)
}

/// Sets this block alight, if fire can burn here.
fn light(host: &mut dyn ServerHost, level: LevelRef, at: Cell) -> bool {
    if is_fire(host, level, at) {
        return true;
    }
    if !gives_way(host, level, at) {
        return false;
    }
    match flames(host, level, at) {
        Some(fire) => set(host, level, at, fire),
        None => false,
    }
}

/// A spark that only catches where something burns: an incendiary bullet.
pub fn spark(host: &mut dyn ServerHost, level: LevelRef, at: Cell) {
    if config::fire_spreads() && feeds(host, level, at) {
        light(host, level, at);
    }
}

/// Whether something here goes on burning without fuel.
fn feeds(host: &dyn ServerHost, level: LevelRef, at: Cell) -> bool {
    burns(host, level, beside(at, [0, -1, 0]), Direction::Up) > 0
        || AROUND
            .iter()
            .any(|(face, by, _)| burns(host, level, beside(at, *by), face.opposite()) > 0)
}

fn pour(level: LevelRef, cell: Cell, wait: i64, lasts: i64, thrower: u128) {
    let mut st = state();
    let from = st.now + 1 + wait;
    let until = from + lasts;
    let full = st.fuel.len() >= MOST;
    match st.fuel.get_mut(&(level, cell)) {
        Some(f) => f.until = f.until.max(until),
        None if full => {}
        None => {
            let fuel = Fuel {
                from,
                until,
                thrower,
                lit: false,
            };
            st.fuel.insert((level, cell), fuel);
        }
    }
}

/// A pool of burning fuel, which runs outwards over these blocks.
pub fn pool(level: LevelRef, cells: &[Cell], lasts: i64, thrower: u128) {
    for (n, cell) in cells.iter().enumerate() {
        // The edge burns out first.
        let less = n as i64 * lasts / (3 * cells.len() as i64);
        pour(level, *cell, n as i64 / 4, lasts - less, thrower);
    }
}

/// Burning fuel that lands on one spot.
pub fn splash(level: LevelRef, at: V3, thrower: u128) {
    powder::reached(level, at, 1.8);
    pour(
        level,
        at.map(|v| v.floor() as i32),
        0,
        SPLASH + (thrown::random() * 60.0) as i64,
        thrower,
    );
}

/// What burns beside fuel burns away faster than in the game's own fires.
fn eat(host: &mut dyn ServerHost, level: LevelRef, at: Cell) {
    let below = (Direction::Down, [0, -1, 0], "");
    for (face, by, _) in AROUND.iter().chain([&below]) {
        let there = beside(at, *by);
        let odds = burns(host, level, there, face.opposite());
        if odds == 0 || thrown::random() >= f64::from(odds) * EATS {
            continue;
        }
        let Some(air) = host.block_state_id("minecraft:air") else {
            return;
        };
        let holds = level
            .block_state(host, there)
            .is_none_or(|s| host.block_states().has_block_entity(s) != Some(false));
        if holds || is_fire(host, level, there) {
            continue;
        }
        if set(host, level, there, air) {
            light(host, level, there);
        }
    }
}

/// The fuel is gone. What it leaves: bare earth, melted snow, and fire only where something burns.
fn burn_out(host: &mut dyn ServerHost, level: LevelRef, at: Cell) {
    let spreads = config::fire_spreads() && feeds(host, level, at);
    if !spreads
        && is_fire(host, level, at)
        && let Some(air) = host.block_state_id("minecraft:air")
    {
        set(host, level, at, air);
    }
    let under = beside(at, [0, -1, 0]);
    let (Some(block), Some(keys)) = (level.block(host, under), KEYS.get()) else {
        return;
    };
    let to = if keys.ice.contains(&block) {
        "water"
    } else if block == keys.snow_block {
        "air"
    } else if keys.turf.contains(&block) && thrown::random() < 0.6 {
        "dirt"
    } else {
        return;
    };
    if let Some(to) = host.block_state_id(&format!("minecraft:{to}")) {
        set(host, level, under, to);
    }
}

/// Whoever stands in it is hurt in the thrower's name.
fn hurt(host: &mut dyn ServerHost, lit: &[(LevelRef, Cell, u128)]) {
    let mut parts: HashMap<(LevelRef, Cell), Vec<(Cell, u128)>> = HashMap::new();
    for (level, cell, by) in lit {
        let part = cell.map(|v| v.div_euclid(8));
        parts.entry((*level, part)).or_default().push((*cell, *by));
    }
    for ((level, part), cells) in parts {
        let low = part.map(|v| f64::from(v * 8));
        let high = low.map(|v| v + 8.0);
        for entity in level.entities_in(host, low, high).unwrap_or_default() {
            let Some([x, y, z]) = entity.position(host) else {
                continue;
            };
            let feet = [x, y + 0.1, z].map(|v| v.floor() as i32);
            let by = cells.iter().find(|(c, _)| *c == feet).map(|(_, by)| *by);
            let alive = LivingRef::new(entity).health(host).is_some_and(|h| h > 0.0);
            if let Some(by) = by.filter(|_| alive) {
                scorch(host, entity, 2.0, by);
            }
        }
        vehicles::burn(host, level, &cells);
    }
}

/// Burning fuel is on someone.
pub fn scorch(host: &mut dyn ServerHost, entity: mod_api::EntityRef, amount: f64, by: u128) {
    thrown::harm(host, entity, "minecraft:in_fire", amount, by);
    let wet = entity.is_in_water(host) == Some(true);
    if entity.fire_immune(host) != Some(true) && !wet {
        entity.set_remaining_fire_ticks(host, BURNS);
    }
}

/// Once a tick.
pub fn tick(host: &mut dyn ServerHost) {
    let (now, due) = {
        let mut st = state();
        st.now += 1;
        let now = st.now;
        let due = |f: &Fuel| now >= f.from && (now - f.from) % EVERY == 0;
        let due: Vec<_> = { st.fuel.iter() }
            .filter(|(_, f)| due(f))
            .map(|(k, f)| (*k, f.until, f.lit))
            .collect();
        (now, due)
    };
    for ((level, at), until, lit) in due {
        if !level.is_loaded(host, at) {
            state().fuel.remove(&(level, at));
            continue;
        }
        if now >= until {
            state().fuel.remove(&(level, at));
            if lit {
                burn_out(host, level, at);
            }
            continue;
        }
        let burning = light(host, level, at);
        if burning && config::fire_spreads() {
            eat(host, level, at);
        }
        let rained = level.is_raining_at(host, at) == Some(true);
        let mut st = state();
        if !burning && !lit {
            st.fuel.remove(&(level, at));
        } else if let Some(f) = st.fuel.get_mut(&(level, at)) {
            f.lit = true;
            if rained {
                f.until -= EVERY;
            }
        }
    }
    if now % 20 == 0 {
        let lit: Vec<_> = {
            let st = state();
            let lit = st.fuel.iter().filter(|(_, f)| f.lit);
            lit.map(|((level, at), f)| (*level, *at, f.thrower))
                .collect()
        };
        hurt(host, &lit);
    }
}

/// The world closes. Fire that only fuel feeds must not stay in it.
pub fn stop(host: &mut dyn ServerHost) {
    let fuel = std::mem::take(&mut state().fuel);
    for ((level, at), f) in fuel {
        if f.lit {
            burn_out(host, level, at);
        }
    }
}
