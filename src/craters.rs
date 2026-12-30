//! Blasts in the world: what they break, the churned earth they leave, and what is seen of them.
//! How they are heard and felt is up to each player's own game (`client::blast`).

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};

use mod_api::{
    BlockKey, BlockState, BlockUpdateFlags, ExplosionInteraction, ExplosionResistance,
    HostBlockStates, LevelRef, ParticleKey, ParticleOptions, Registrar, ResistanceCells,
    ServerHost,
};

use crate::engine::ballistics::{Rng, V3};
use crate::engine::crater::{self, Cell};
use crate::net::{self, Boom};
use crate::ruins::{self, Ruin};
use crate::sapper;
use crate::{config, night, thrown};

/// The most blocks that break in a tick. The rest go in the next ones.
const EACH: usize = 220;
/// The most blasts that still dig.
const MOST: usize = 64;
/// How far blasts are heard, in blocks.
const HEARD: f64 = 360.0;
/// A smaller one leaves the ground around it as it is.
const CHURNS: f64 = 2.0;
/// The most blocks that one blast churns up.
const CHURNED: usize = 700;

struct Digging {
    level: LevelRef,
    at: V3,
    power: f64,
    cells: Vec<Cell>,
    /// How many of them are gone.
    done: usize,
    ruin: Ruin,
}

struct State {
    /// Blasts whose craters are not worked out yet: that takes a while, and many go off at once.
    waits: VecDeque<(LevelRef, V3, f64)>,
    digs: Vec<Digging>,
    rng: Rng,
    /// Whether a block is one that never breaks, for this text of the setting.
    spared: HashMap<BlockKey, bool>,
    list: Vec<String>,
}

struct Keys {
    stone: BlockKey,
    deep: BlockKey,
    boom: ParticleKey,
    burst: ParticleKey,
    flash: ParticleKey,
    bits: ParticleKey,
    pillar: ParticleKey,
    smoke: ParticleKey,
}

static KEYS: OnceLock<Keys> = OnceLock::new();
static STATE: LazyLock<Mutex<State>> = LazyLock::new(|| {
    Mutex::new(State {
        waits: VecDeque::new(),
        digs: Vec::new(),
        rng: Rng::new(0xC4A7),
        spared: HashMap::new(),
        list: Vec::new(),
    })
});

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

fn chance() -> f64 {
    state().rng.unit()
}

/// Everything a blast does to the world. Who is hurt is up to the caller.
pub fn blast(host: &mut dyn ServerHost, level: LevelRef, at: V3, damage: f64) {
    show(host, level, at, damage);
    night::light_up(host, level, at, 5);
    if config::explosions_break_blocks() {
        let mut st = state();
        if st.waits.len() < MOST {
            st.waits.push_back((level, at, damage));
        }
    }
}

fn dig(host: &mut dyn ServerHost, level: LevelRef, at: V3, damage: f64) {
    let dig = crater::dig(damage);
    let far = crater::reach(dig);
    let middle: Cell = at.map(|v| v.floor() as i32);
    let min = middle.map(|v| v - far);
    let max = middle.map(|v| v + far);
    let cells = ResistanceCells::Box { min, max };
    let (radius, how) = (dig.power as f32, ExplosionInteraction::Block);
    let known = match level.explosion_resistances(host, &cells, None, at, radius, false, how) {
        Ok(known) => known,
        Err(e) => return eprintln!("trenchline: a blast broke nothing: {e:?}"),
    };
    let side = 2 * far + 1;
    let resists = |cell: Cell| {
        let [x, y, z]: Cell = std::array::from_fn(|i| cell[i] - min[i]);
        let inside = [x, y, z].iter().all(|v| (0..side).contains(v));
        let n = ((y * side + z) * side + x) as usize;
        match known.get(n).filter(|_| inside) {
            Some(ExplosionResistance::NoResistance) => None,
            Some(ExplosionResistance::Resists(r)) => Some(f64::from(*r)),
            _ => Some(f64::INFINITY),
        }
    };
    let mut rng = Rng::new((chance() * 1e15) as u64);
    let mut cells = crater::crater(&mut rng, at, dig, resists);
    cells.retain(|c| !level.block(host, *c).is_some_and(|b| spared(host, b)));
    if cells.is_empty() || state().digs.len() >= MOST {
        return;
    }
    let ruin = ruins::before(host, level, &cells);
    state().digs.push(Digging {
        level,
        at,
        power: dig.power,
        cells,
        done: 0,
        ruin,
    });
}

/// Whether the server's settings say that this never breaks.
fn spared(host: &dyn ServerHost, block: BlockKey) -> bool {
    let list = config::never_break();
    {
        let mut st = state();
        if st.list != list {
            st.list.clone_from(&list);
            st.spared.clear();
        }
        if let Some(known) = st.spared.get(&block) {
            return *known;
        }
    }
    let is = list.iter().any(|name| match name.strip_prefix('#') {
        Some(tag) => host.block_in_tag(block, tag) == Some(true),
        None => host.block_key(name) == Some(block),
    });
    state().spared.insert(block, is);
    is
}

/// Whether something is still being broken.
pub fn busy() -> bool {
    let st = state();
    !st.digs.is_empty() || !st.waits.is_empty()
}

/// Once a tick: what blasts broke goes, the nearest first.
pub fn tick(host: &mut dyn ServerHost) {
    let next = state().waits.pop_front();
    // To work out a crater, and what is done when it is dug, take the longest. A tick does only one
    // of them, and only for one crater.
    let mut ended = next.is_some();
    if let Some((level, at, damage)) = next {
        dig(host, level, at, damage);
    }
    let digs = std::mem::take(&mut state().digs);
    let mut left = EACH;
    let mut still = Vec::new();
    for mut d in digs {
        let n = left.min(d.cells.len() - d.done);
        if n > 0 {
            let now = &d.cells[d.done..d.done + n];
            let (radius, how) = (d.power.max(3.0) as f32, ExplosionInteraction::Block);
            let level = d.level;
            let _ = level.explosion_destroy_blocks(host, now, None, d.at, radius, false, how);
            d.done += n;
            left -= n;
        }
        if d.done < d.cells.len() || ended {
            still.push(d);
        } else {
            ended = true;
            if d.power >= CHURNS {
                churn(host, &d);
            }
            ruins::after(host, d.level, d.at, d.power, &d.ruin);
            sapper::shake(host, d.level, d.at, d.power);
        }
    }
    let mut st = state();
    still.append(&mut st.digs);
    st.digs = still;
}

/// The earth around a crater is bare and torn, and the stone is broken.
fn churn(host: &mut dyn ServerHost, d: &Digging) {
    let Some(keys) = KEYS.get() else { return };
    let gone: HashSet<Cell> = d.cells.iter().copied().collect();
    let mut around: HashMap<Cell, f64> = HashMap::new();
    for [x, y, z] in &d.cells {
        for (dx, dy, dz, sure) in [
            (0, -1, 0, 0.9),
            (1, 0, 0, 0.8),
            (-1, 0, 0, 0.8),
            (0, 0, 1, 0.8),
            (0, 0, -1, 0.8),
            (2, 0, 0, 0.35),
            (-2, 0, 0, 0.35),
            (0, 0, 2, 0.35),
            (0, 0, -2, 0.35),
            (1, -1, 1, 0.4),
            (-1, -1, -1, 0.4),
            (1, 0, -1, 0.5),
            (-1, 0, 1, 0.5),
        ] {
            let cell = [x + dx, y + dy, z + dz];
            if !gone.contains(&cell) {
                let known = around.entry(cell).or_insert(0.0);
                *known = known.max(sure);
            }
        }
    }
    let earth: Vec<BlockState> = ["coarse_dirt", "dirt", "rooted_dirt", "gravel"]
        .iter()
        .filter_map(|b| host.block_state_id(&format!("minecraft:{b}")))
        .collect();
    let rubble = [keys.stone, keys.deep];
    let broken: Vec<_> = ["minecraft:cobblestone", "minecraft:cobbled_deepslate"]
        .iter()
        .map(|id| host.block_state_id(id))
        .collect();
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    for (cell, sure) in around.into_iter().take(CHURNED) {
        if chance() > sure {
            continue;
        }
        let Some(block) = d.level.block(host, cell) else {
            continue;
        };
        let to = if let Some(n) = rubble.iter().position(|b| *b == block) {
            broken[n]
        } else if host.block_in_tag(block, "minecraft:dirt") == Some(true)
            || host.block_in_tag(block, "minecraft:grass_blocks") == Some(true)
        {
            // Mostly the first of them.
            let n = (chance().powi(2) * earth.len() as f64) as usize;
            earth.get(n).copied()
        } else {
            None
        };
        if let Some(to) = to {
            let _ = d.level.set_block(host, cell, to, flags);
        }
    }
}

/// The flash, the earth that it throws up, and the smoke. The rest each player's game does.
fn show(host: &mut dyn ServerHost, level: LevelRef, at: V3, damage: f64) {
    let Some(keys) = KEYS.get() else { return };
    let power = crater::dig(damage).power * if damage < 12.0 { 0.5 } else { 1.0 };
    let mut send = |options: &ParticleOptions, state, at: V3, spread: V3, speed, count| {
        let _ = level.send_particles_forced(host, options, state, at, spread, speed, count);
    };
    let flash = ParticleOptions::colored(keys.flash, [1.0, 0.93, 0.75, 1.0]);
    send(&flash, None, at, [0.0; 3], 0.0, 1);
    let ball = if power >= CHURNS {
        keys.burst
    } else {
        keys.boom
    };
    send(&ParticleOptions::simple(ball), None, at, [0.0; 3], 0.0, 1);
    let wide = power * 0.35;
    let smoke = ParticleOptions::simple(keys.smoke);
    let above = [at[0], at[1] + wide, at[2]];
    send(&smoke, None, above, [wide; 3], 0.02, (power * 3.0) as i32);
    // Bits of what it hit.
    let mut below: Vec<Cell> = (0..3)
        .map(|d| [at[0], at[1] - f64::from(d), at[2]].map(|v| v.floor() as i32))
        .collect();
    below.dedup();
    let hit = below
        .into_iter()
        .filter_map(|c| level.block_state(host, c))
        .find(|s| host.block_states().is_air(*s) == Some(false));
    if let Some(hit) = hit {
        let mut send = |key, spread: V3, speed, count| {
            let options = ParticleOptions::simple(key);
            let up = [at[0], at[1] + 0.4, at[2]];
            let _ =
                level.send_particles_forced(host, &options, Some(hit), up, spread, speed, count);
        };
        let n = power * power;
        send(
            keys.bits,
            [wide, wide * 0.6, wide],
            0.4,
            (n * 9.0).min(260.0) as i32,
        );
        send(
            keys.pillar,
            [wide, 0.2, wide],
            0.25 + power * 0.06,
            (n * 6.0).min(200.0) as i32,
        );
    }
    let Some(ch) = net::channels() else { return };
    let boom = Boom {
        x: at[0] as f32,
        y: at[1] as f32,
        z: at[2] as f32,
        power: power as f32,
    };
    for player in host.players().server_players() {
        let here = player.entity().position(host);
        let near = here.is_some_and(|p| thrown::apart(p, at) <= HEARD);
        if near && player.level(host) == Some(level) {
            let _ = ch.boom.send(host, player, &boom);
        }
    }
}

pub fn stop() {
    let mut st = state();
    st.digs.clear();
    st.waits.clear();
}

pub fn register(r: &mut dyn Registrar) {
    let _ = KEYS.set(Keys {
        stone: r.block_key("minecraft:stone"),
        deep: r.block_key("minecraft:deepslate"),
        boom: r.particle_key("minecraft:explosion"),
        burst: r.particle_key("minecraft:explosion_emitter"),
        flash: r.particle_key("minecraft:flash"),
        bits: r.particle_key("minecraft:block"),
        pillar: r.particle_key("minecraft:dust_pillar"),
        smoke: r.particle_key("minecraft:campfire_cosy_smoke"),
    });
}
