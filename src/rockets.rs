//! What launchers fire: rockets that fly their own way, and a stream of flame.

use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};

use mod_api::item::item_stack::ItemStack;
use mod_api::{
    ClipBlock, ClipFluid, EntityRef, Host, LevelRef, LivingRef, ParticleKey, ParticleOptions,
    PlayerRef, Registrar, ServerHost,
};

use crate::engine::ballistics::{self, V3};
use crate::engine::rocket;
use crate::engine::spec::{GunSpec, Rocket};
use crate::{artillery, items, thrown};

/// What a flamethrower needs on the back.
pub const TANK: &str = "fuel_tank";
/// No more than this many fly at once.
const MOST: usize = 64;
/// How far behind a launcher its blast burns, how much, and how wide that is.
const BEHIND: f64 = 4.0;
const SCORCH: f64 = 5.0;
/// How wide the flame is, and the ticks that it sets someone alight for.
const FLAME_WIDE: f64 = 0.7;
const BURNS: i32 = 100;
/// The part of the shots after which the ground goes on burning where the flame meets it.
const LINGERS: f64 = 0.2;

struct Flying {
    entity: Option<EntityRef>,
    level: LevelRef,
    rocket: Rocket,
    gunner: u128,
    born: i64,
    at: V3,
    motion: V3,
}

#[derive(Default)]
struct State {
    now: i64,
    flying: Vec<Flying>,
}

struct Keys {
    flame: ParticleKey,
    smoke: ParticleKey,
    cloud: ParticleKey,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);
static KEYS: OnceLock<Keys> = OnceLock::new();

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn register(r: &mut dyn Registrar) {
    let _ = KEYS.set(Keys {
        flame: r.particle_key("minecraft:flame"),
        smoke: r.particle_key("minecraft:smoke"),
        cloud: r.particle_key("minecraft:cloud"),
    });
}

/// Where a wall is between two places.
pub fn wall(host: &dyn Host, level: LevelRef, from: V3, to: V3) -> Option<V3> {
    let clip = level.clip(host, from, to, ClipBlock::Collider, ClipFluid::None)?;
    (!clip.miss).then_some(clip.location)
}

fn lives(host: &dyn Host, entity: EntityRef) -> bool {
    LivingRef::new(entity).health(host).is_some_and(|h| h > 0.0)
}

pub fn launch(
    host: &mut dyn ServerHost,
    level: LevelRef,
    player: PlayerRef,
    rocket: &Rocket,
    eye: V3,
    dir: V3,
) {
    if state().flying.len() >= MOST {
        return;
    }
    let gunner = player.uuid();
    let start = ballistics::along(eye, dir, rocket::STARTS);
    if rocket.behind {
        scorch(host, level, player, eye, dir);
    }
    if let Some(at) = wall(host, level, eye, start) {
        let at = ballistics::along(at, dir, -0.3);
        return thrown::blast(host, level, at, rocket.damage, rocket.radius, gunner);
    }
    let motion = rocket::raised(rocket, dir).map(|v| v * rocket.speed);
    let stack = items::path(rocket.shown).map(ItemStack::of);
    let entity = stack.and_then(|s| thrown::launch(host, level, &s, start, motion));
    if let Some(e) = entity {
        e.set_no_gravity(host, true);
    }
    let mut st = state();
    let born = st.now;
    st.flying.push(Flying {
        entity,
        level,
        rocket: *rocket,
        gunner,
        born,
        at: start,
        motion,
    });
}

/// The blast out of the back of the tube.
fn scorch(host: &mut dyn ServerHost, level: LevelRef, player: PlayerRef, eye: V3, dir: V3) {
    let back = dir.map(|v| -v);
    let from = ballistics::along(eye, back, 0.8);
    let to = ballistics::along(eye, back, BEHIND);
    let to = wall(host, level, eye, to).unwrap_or(to);
    let near = level.ray_trace_entities(host, eye, to, 0.5, Some(player.entity()));
    for hit in near.unwrap_or_default() {
        if lives(host, hit.entity) {
            thrown::harm(
                host,
                hit.entity,
                thrown::BLAST_DAMAGE,
                SCORCH,
                player.uuid(),
            );
            hit.entity.set_remaining_fire_ticks(host, BURNS / 2);
        }
    }
    let Some(k) = KEYS.get() else { return };
    jet(host, level, k.cloud, from, to, 0.35);
    jet(host, level, k.flame, from, to, 0.2);
}

/// Fire or smoke all along a way, wider the farther it is from where it began.
fn jet(host: &mut dyn ServerHost, level: LevelRef, kind: ParticleKey, from: V3, to: V3, wide: f64) {
    let far = (0..3)
        .map(|i| (to[i] - from[i]).powi(2))
        .sum::<f64>()
        .sqrt();
    let bit = ParticleOptions::simple(kind);
    let steps = (far * 1.5).ceil().max(1.0);
    for n in 0..steps as u32 {
        let part = (f64::from(n) + thrown::random()) / steps;
        let at = std::array::from_fn(|i| from[i] + (to[i] - from[i]) * part);
        level.send_particles(host, &bit, None, at, [0.03 + wide * part; 3], 0.015, 3);
    }
}

/// One burst of a flamethrower.
pub fn flame(
    host: &mut dyn ServerHost,
    level: LevelRef,
    player: PlayerRef,
    spec: &GunSpec,
    eye: V3,
    dir: V3,
) {
    let far = ballistics::along(eye, dir, spec.range);
    let end = wall(host, level, eye, far);
    let to = end.unwrap_or(far);
    let near = level.ray_trace_entities(host, eye, to, FLAME_WIDE, Some(player.entity()));
    for hit in near.unwrap_or_default() {
        if !lives(host, hit.entity) || Some(hit.entity) == player.entity().vehicle(host) {
            continue;
        }
        let far = (0..3).map(|i| (hit.location[i] - eye[i]).powi(2));
        let amount = ballistics::damage(spec, far.sum::<f64>().sqrt(), false);
        thrown::harm(host, hit.entity, "minecraft:in_fire", amount, player.uuid());
        hit.entity.set_remaining_fire_ticks(host, BURNS);
    }
    if let Some(at) = end
        && thrown::random() < LINGERS
    {
        let at = ballistics::along(at, dir, -0.4);
        thrown::burn(level, at, player.uuid());
    }
    let Some(k) = KEYS.get() else { return };
    // From the end of the wand, which is held low and to the right.
    let mut from = ballistics::along(eye, dir, 1.3);
    from[0] -= dir[2] * 0.25;
    from[1] -= 0.25;
    from[2] += dir[0] * 0.25;
    jet(host, level, k.flame, from, to, 0.45);
    if thrown::random() < 0.5 {
        jet(host, level, k.smoke, from, to, 0.5);
    }
}

pub fn tick(host: &mut dyn ServerHost) {
    let (now, flying) = {
        let mut st = state();
        st.now += 1;
        (st.now, std::mem::take(&mut st.flying))
    };
    let mut still = Vec::new();
    for mut f in flying {
        let to: V3 = std::array::from_fn(|i| f.at[i] + f.motion[i]);
        let gone = now - f.born > rocket::LASTS;
        if gone || !f.level.is_loaded(host, to.map(|v| v.floor() as i32)) {
            if let Some(e) = f.entity {
                e.discard(host);
            }
            continue;
        }
        let end = wall(host, f.level, f.at, to);
        let gunner = host.player(f.gunner).map(|p| p.entity());
        let spare = gunner.filter(|_| now - f.born < 5);
        let near = f
            .level
            .ray_trace_entities(host, f.at, end.unwrap_or(to), 0.25, spare);
        let hits = near.unwrap_or_default();
        let body = hits
            .iter()
            .find(|h| Some(h.entity) != f.entity && lives(host, h.entity));
        if let Some(at) = body.map(|h| h.location).or(end) {
            if let Some(e) = f.entity {
                e.discard(host);
            }
            // A little back, or it would burst inside what it hit.
            let long = f.motion.iter().map(|v| v * v).sum::<f64>().sqrt();
            let at = std::array::from_fn(|i| at[i] - f.motion[i] / long.max(1e-9) * 0.3);
            let Rocket { damage, radius, .. } = f.rocket;
            thrown::blast(host, f.level, at, damage, radius, f.gunner);
            continue;
        }
        if let Some(k) = KEYS.get() {
            let smoke = ParticleOptions::simple(if f.rocket.behind { k.flame } else { k.smoke });
            for part in [0.0, 0.33, 0.66] {
                let at = std::array::from_fn(|i| f.at[i] + f.motion[i] * part);
                f.level
                    .send_particles(host, &smoke, None, at, [0.03; 3], 0.01, 1);
            }
            artillery::smoke(host, f.level, f.at, 1);
        }
        f.at = to;
        f.motion = rocket::fall(&f.rocket, f.motion);
        if let Some(e) = f.entity {
            e.set_velocity(host, f.motion);
        }
        still.push(f);
    }
    // Something may have been fired meanwhile.
    state().flying.append(&mut still);
}

pub fn stop() {
    state().flying.clear();
}
