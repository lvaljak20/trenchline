//! Vehicles of other mods, such as Motorworks: Trenchline's weapons and mines ask them, through
//! `link`, whether they are hit, and tell them what hit them. Without such a mod nothing is looked for.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};

use mod_api::{
    ClipBlock, ClipFluid, EntityRef, EntityTypeKey, LevelRef, ParticleKey, ParticleOptions,
    Registrar, ServerHost,
};

use crate::engine::ballistics::{self, V3};
use crate::link::{self, REACH, VEHICLE};
use crate::{artillery, server, thrown};

pub use crate::link::{BLOW, BULLET, FIRE, SHELL};

/// The mod that has them, and how it calls one that stands. One that is driven is its driver.
const MOD: &str = "motorworks";
const STANDS: &str = "motorworks:car";
/// Ticks for which the list of those that stand is good.
const KEEPS: i64 = 5;
/// Burning fuel this near to the middle of one is under it or beside it.
const BURNS: f64 = 2.2;

/// Where a vehicle was met.
#[derive(Clone, Copy)]
pub struct Met {
    pub who: EntityRef,
    pub at: V3,
    /// Blocks from where the look began.
    pub far: f64,
}

/// What hits a vehicle.
#[derive(Clone, Copy)]
pub struct Blow {
    pub kind: u8,
    pub harm: f64,
    pub pierce: f64,
    /// Who did it, or 0.
    pub by: u128,
}

#[derive(Default)]
struct State {
    now: i64,
    /// Those that stand, by their level, and when they were counted.
    stands: Vec<(LevelRef, i64, Vec<EntityRef>)>,
    /// The kinds of things met so far, and whether they are vehicles.
    kinds: HashMap<EntityTypeKey, bool>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);
static THERE: OnceLock<bool> = OnceLock::new();
static SPARK: OnceLock<ParticleKey> = OnceLock::new();

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Whether there can be vehicles at all.
pub fn there() -> bool {
    THERE.get().copied().unwrap_or(false)
}

/// Those that stand in this level.
fn stand(host: &mut dyn ServerHost, level: LevelRef) -> Vec<EntityRef> {
    {
        let st = state();
        let known = st.stands.iter().find(|(l, ..)| *l == level);
        if let Some((_, at, all)) = known
            && st.now - at < KEEPS
        {
            return all.clone();
        }
    }
    let mut kinds = state().kinds.clone();
    let mut all = level.all_entities(host).unwrap_or_default();
    // The game does not start for a mod that asks for a kind by a name that nothing has. So it is
    // the other way round: each kind is asked for its name, once.
    all.retain(|e| {
        let Some(kind) = e.kind(host) else {
            return false;
        };
        let named = || kind.id(host) == STANDS;
        *kinds.entry(kind).or_insert_with(named)
    });
    let mut st = state();
    st.kinds = kinds;
    let now = st.now;
    st.stands.retain(|(l, ..)| *l != level);
    st.stands.push((level, now, all.clone()));
    all
}

/// What may be a vehicle and is so near to a way that it could be met there.
fn near(host: &mut dyn ServerHost, level: LevelRef, from: V3, to: V3, wide: f64) -> Vec<EntityRef> {
    if !there() {
        return Vec::new();
    }
    let mut all = stand(host, level);
    let players = level.online_players(host).unwrap_or_default();
    all.extend(players.iter().map(|p| p.entity()));
    let far = thrown::apart(from, to);
    let dir: V3 = std::array::from_fn(|i| (to[i] - from[i]) / far.max(1e-9));
    all.retain(|e| {
        e.position(host)
            .is_some_and(|p| ballistics::passes(from, dir, far, p) <= REACH + wide)
    });
    all
}

/// The first vehicle on the way from one place to another, but none of `not`.
pub fn met(
    host: &mut dyn ServerHost,
    level: LevelRef,
    from: V3,
    to: V3,
    not: &[EntityRef],
) -> Option<Met> {
    let mut first: Option<Met> = None;
    for who in near(host, level, from, to, 0.0) {
        if not.contains(&who) {
            continue;
        }
        let Some(met) = meets(host, who, from, to) else {
            continue;
        };
        if first.is_none_or(|f| met.far < f.far) {
            first = Some(met);
        }
    }
    first
}

fn meets(host: &mut dyn ServerHost, who: EntityRef, from: V3, to: V3) -> Option<Met> {
    let vehicle = who.capability(host, &VEHICLE, ())?;
    let part = vehicle.meets(host, from, to)?.clamp(0.0, 1.0);
    let at = std::array::from_fn(|i| from[i] + (to[i] - from[i]) * part);
    let far = thrown::apart(from, at);
    Some(Met { who, at, far })
}

/// Tells a vehicle that it was hit where it was met. What came of it, for `answer`.
pub fn strike(host: &mut dyn ServerHost, met: &Met, way: V3, blow: Blow) -> u8 {
    let Some(vehicle) = met.who.capability(host, &VEHICLE, ()) else {
        return link::NOTHING;
    };
    vehicle.struck(
        host,
        met.at,
        way,
        blow.kind,
        blow.harm,
        blow.pierce,
        blow.by,
    )
}

/// The one who hit it sees that it was hurt, and everyone hears when the armour held.
pub fn answer(host: &mut dyn ServerHost, level: LevelRef, at: V3, what: u8, by: u128) {
    match what {
        link::BOUNCED => {
            let ping = "minecraft:block.anvil.land";
            artillery::sound(host, level, ping, at, 0.35, 1.9);
            if let Some(key) = SPARK.get() {
                let spark = ParticleOptions::simple(*key);
                level.send_particles(host, &spark, None, at, [0.05; 3], 0.25, 8);
            }
        }
        link::HURT | link::WRECKED => {
            let thud = "minecraft:entity.zombie.attack_iron_door";
            artillery::sound(host, level, thud, at, 0.4, 1.6);
            if let Some(player) = host.player(by) {
                server::mark(host, player, false, what == link::WRECKED);
            }
        }
        _ => {}
    }
}

/// `strike` and `answer`.
pub fn hit(host: &mut dyn ServerHost, level: LevelRef, met: &Met, way: V3, blow: Blow) {
    let what = strike(host, met, way, blow);
    answer(host, level, met.at, what, blow.by);
}

/// About the middle of one.
fn middle(host: &dyn ServerHost, who: EntityRef) -> Option<V3> {
    let [x, y, z] = who.position(host)?;
    Some([x, y + 0.8, z])
}

/// Everything that sprays from one place, such as splinters. `amount` is what one at a place gets.
pub fn spray(
    host: &mut dyn ServerHost,
    level: LevelRef,
    from: V3,
    reach: f64,
    blow: Blow,
    amount: impl Fn(V3) -> f64,
) {
    for who in near(host, level, from, from, reach) {
        let Some(to) = middle(host, who) else {
            continue;
        };
        let harm = amount(to);
        let Some(met) = meets(host, who, from, to).filter(|_| harm >= 0.5) else {
            continue;
        };
        let clip = level.clip(host, from, met.at, ClipBlock::Collider, ClipFluid::None);
        if clip.is_some_and(|c| c.miss) {
            let way = std::array::from_fn(|i| to[i] - from[i]);
            hit(host, level, &met, way, Blow { harm, ..blow });
        }
    }
}

/// The vehicles that a blast reaches, and how much of each is open to it. To be asked while the walls
/// still stand.
pub fn reached(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: V3,
    radius: f64,
) -> Vec<(EntityRef, f64)> {
    let mut all = Vec::new();
    for who in near(host, level, at, at, radius) {
        if who.capability(host, &VEHICLE, ()).is_none() {
            continue;
        }
        let Some([x, y, z]) = who.position(host) else {
            continue;
        };
        let open = [0.3, 1.0, 1.8].into_iter().filter(|up| {
            let to = [x, y + up, z];
            let clip = level.clip(host, at, to, ClipBlock::Collider, ClipFluid::None);
            clip.is_some_and(|c| c.miss)
        });
        let open = open.count() as f64 / 3.0;
        if open > 0.0 {
            all.push((who, open));
        }
    }
    all
}

pub fn blast(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: V3,
    [harm, radius]: [f64; 2],
    all: Vec<(EntityRef, f64)>,
    by: u128,
) {
    for (who, open) in all {
        let Some(vehicle) = who.capability(host, &VEHICLE, ()) else {
            continue;
        };
        let what = vehicle.blast(host, at, harm * open, radius, by);
        answer(host, level, at, what, by);
    }
}

/// Vehicles that stand or drive in burning fuel, once for each part of the ground that burns.
pub fn burn(host: &mut dyn ServerHost, level: LevelRef, lit: &[([i32; 3], u128)]) {
    let Some((first, _)) = lit.first() else {
        return;
    };
    // All these cells are within one part, 8 blocks wide.
    let from = first.map(f64::from);
    for who in near(host, level, from, from, 14.0) {
        let Some(to) = middle(host, who) else {
            continue;
        };
        let cells = lit.iter().map(|(c, by)| {
            let at = [0.5, 0.2, 0.5];
            let at: V3 = std::array::from_fn(|i| f64::from(c[i]) + at[i]);
            (at, thrown::apart(at, to), *by)
        });
        let nearest = cells.min_by(|a, b| a.1.total_cmp(&b.1));
        let Some((from, _, by)) = nearest.filter(|(_, far, _)| *far <= BURNS) else {
            continue;
        };
        if let Some(met) = meets(host, who, from, to) {
            let blow = Blow {
                kind: FIRE,
                harm: 2.0,
                pierce: 0.0,
                by,
            };
            let way = std::array::from_fn(|i| to[i] - from[i]);
            hit(host, level, &met, way, blow);
        }
    }
}

/// What it weighs in tonnes, or 0 for what is no vehicle.
pub fn weight(host: &mut dyn ServerHost, who: EntityRef) -> f64 {
    if !there() {
        return 0.0;
    }
    let vehicle = who.capability(host, &VEHICLE, ());
    vehicle.map_or(0.0, |v| v.weight(host))
}

/// Once a tick, before all that fires.
pub fn tick(host: &mut dyn ServerHost) {
    THERE.get_or_init(|| host.mods().get(MOD).is_some());
    state().now += 1;
}

pub fn stop() {
    state().stands.clear();
}

pub fn register(r: &mut dyn Registrar) {
    let _ = SPARK.set(r.particle_key("minecraft:electric_spark"));
}
