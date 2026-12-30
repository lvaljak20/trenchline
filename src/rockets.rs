//! What launchers fire: rockets that fly their own way, and a stream of flame.

use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};

use mod_api::item::item_stack::ItemStack;
use mod_api::{
    ClipBlock, ClipFluid, EntityRef, Host, LevelRef, LivingRef, ParticleKey, ParticleOptions,
    PlayerRef, Registrar, ServerHost,
};

use crate::engine::armour;
use crate::engine::ballistics::{self, V3};
use crate::engine::flame as stream;
use crate::engine::rocket;
use crate::engine::spec::{GunSpec, Rocket};
use crate::net::{self, Jet};
use crate::vehicles::{self, Blow};
use crate::{artillery, fire, items, thrown};

/// What a flamethrower needs on the back.
pub const TANK: &str = "fuel_tank";
/// No more than this many fly at once.
const MOST: usize = 64;
/// How far behind a launcher its blast burns, how much, and how wide that is.
const BEHIND: f64 = 4.0;
const SCORCH: f64 = 5.0;
/// The ticks that the blast behind a launcher sets someone alight for.
const BURNS: i32 = 100;
/// The part of the bursts that leave burning fuel where the stream ends, and how many of them drop
/// some on the way there.
const LANDS: f64 = 0.75;
const DRIPS: f64 = 0.3;
/// How far off a stream of fire is seen.
const SEEN: f64 = 128.0;

struct Flying {
    entity: Option<EntityRef>,
    level: LevelRef,
    rocket: Rocket,
    /// The steel that its charge goes through.
    pierce: f64,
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
    soot: ParticleKey,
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
        soot: r.particle_key("minecraft:large_smoke"),
    });
}

/// The smoke of burning fuel.
pub fn soot() -> Option<ParticleKey> {
    KEYS.get().map(|k| k.soot)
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
    (rocket, launcher): (&Rocket, &str),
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
        pierce: armour::charge(launcher),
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

/// One burst of a flamethrower: fuel that flies in a bow, burns whom it meets and goes on burning
/// where it lands.
pub fn flame(
    host: &mut dyn ServerHost,
    level: LevelRef,
    player: PlayerRef,
    spec: &GunSpec,
    eye: V3,
    dir: V3,
) {
    let mut far = spec.range;
    let mut end = None;
    let mut met: Vec<EntityRef> = vec![player.entity()];
    met.extend(player.entity().vehicle(host));
    let ours = met.clone();
    for [a, b] in stream::pieces(spec.range) {
        let (from, to) = (stream::at(eye, dir, a), stream::at(eye, dir, b));
        let mut hit = wall(host, level, from, to);
        let hull = vehicles::met(host, level, from, hit.unwrap_or(to), &ours);
        if let Some(hull) = hull {
            hit = Some(hull.at);
            let blow = Blow {
                kind: vehicles::FIRE,
                harm: ballistics::damage(spec, thrown::apart(hull.at, eye), false),
                pierce: 0.0,
                by: player.uuid(),
            };
            vehicles::hit(host, level, &hull, dir, blow);
        }
        let to = hit.unwrap_or(to);
        let wide = stream::wide(b);
        let near = level.ray_trace_entities(host, from, to, wide, Some(player.entity()));
        for hit in near.unwrap_or_default() {
            if met.contains(&hit.entity) || !lives(host, hit.entity) {
                continue;
            }
            met.push(hit.entity);
            let amount = ballistics::damage(spec, thrown::apart(hit.location, eye), false);
            fire::scorch(host, hit.entity, amount, player.uuid());
        }
        if let Some(at) = hit {
            far = a + thrown::apart(from, at);
            end = Some(at);
            break;
        }
    }
    let by = player.uuid();
    if let Some(at) = end {
        if thrown::random() < LANDS {
            // It splashes about where it lands.
            let mut near = ballistics::along(at, dir, -0.4);
            let stray = stream::wide(far) * 1.6;
            for i in [0, 2] {
                near[i] += (thrown::random() * 2.0 - 1.0) * stray;
            }
            near[1] += thrown::random() * stray;
            fire::splash(level, settled(host, level, near), by);
        }
        fire::splash(level, ballistics::along(at, dir, -0.3), by);
    }
    if end.is_none() || thrown::random() < DRIPS {
        let least = if end.is_none() { 0.8 } else { 0.35 };
        let part = least + (1.0 - least) * thrown::random();
        let from = stream::at(eye, dir, far * part);
        let down = settled(host, level, from);
        if from[1] - down[1] < 9.0 {
            fire::splash(level, down, by);
        }
    }
    show(host, level, eye, dir, far);
}

/// Where what is let go here comes to lie.
fn settled(host: &dyn Host, level: LevelRef, at: V3) -> V3 {
    let below = [at[0], at[1] - 10.0, at[2]];
    wall(host, level, at, below).map_or(below, |v| [v[0], v[1] + 0.1, v[2]])
}

/// Everyone near by sees the stream. Their own games draw it (`client::flame`).
fn show(host: &mut dyn ServerHost, level: LevelRef, eye: V3, dir: V3, far: f64) {
    let Some(ch) = net::channels() else { return };
    // From the end of the wand, which is held low and to the right, to where the fuel lands.
    let mut from = ballistics::along(eye, dir, 1.3);
    from[0] -= dir[2] * 0.25;
    from[1] -= 0.25;
    from[2] += dir[0] * 0.25;
    let to = stream::at(eye, dir, far);
    let sunk = to[1] - (eye[1] + dir[1] * far);
    let flat: V3 = std::array::from_fn(|i| to[i] - from[i] - if i == 1 { sunk } else { 0.0 });
    let long = flat.iter().map(|v| v * v).sum::<f64>().sqrt().max(0.05);
    let jet = Jet {
        x: from[0] as f32,
        y: from[1] as f32,
        z: from[2] as f32,
        dx: (flat[0] / long) as f32,
        dy: (flat[1] / long) as f32,
        dz: (flat[2] / long) as f32,
        far: long as f32,
    };
    for other in level.online_players(host).unwrap_or_default() {
        let here = other.entity().position(host);
        if here.is_some_and(|p| thrown::apart(p, eye) <= SEEN) {
            let _ = ch.jet.send(host, other, &jet);
        }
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
        let mut end = wall(host, f.level, f.at, to);
        let gunner = host.player(f.gunner).map(|p| p.entity());
        let spare = gunner.filter(|_| now - f.born < 5);
        let ours: Vec<EntityRef> = spare.into_iter().collect();
        let hull = vehicles::met(host, f.level, f.at, end.unwrap_or(to), &ours);
        end = hull.map(|h| h.at).or(end);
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
            if let Some(met) = hull.filter(|_| body.is_none()) {
                let blow = Blow {
                    kind: vehicles::SHELL,
                    harm: damage,
                    pierce: f.pierce,
                    by: f.gunner,
                };
                vehicles::hit(host, f.level, &met, f.motion, blow);
            }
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
