//! The paradummy: a sack in the shape of a soldier. It comes down on a parachute and makes the
//! noise of a fight, and monsters go to see who it is.

use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};

use mod_api::{
    ClipBlock, ClipFluid, EntityRef, HostSide, InteractionResult, ItemPart, LevelRef, LivingRef,
    ParticleKey, ParticleOptions, PlayerRef, Registrar, ServerHost, SoundSource, UseItemEvent,
};

use crate::engine::ballistics::{self, V3};
use crate::{ID, balloon, night, spies, thrown, weather};

const DUMMY: &str = "paradummy";
/// Blocks a tick as it leaves the hand, and as it sinks.
const SPEED: f64 = 1.5;
const SINKS: f64 = 0.16;
const FALLS: f64 = 0.06;
/// Ticks that its crackers last, and ticks until it is given up if it never lands.
const CRACKLES: i64 = 300;
const LOST: i64 = 2400;
const MOST: usize = 32;

struct Keys {
    flame: ParticleKey,
    smoke: ParticleKey,
}

static KEYS: OnceLock<Keys> = OnceLock::new();

struct Dummy {
    entity: EntityRef,
    level: LevelRef,
    at: V3,
    motion: V3,
    open: bool,
    age: i64,
    landed: Option<i64>,
}

static ALL: LazyLock<Mutex<Vec<Dummy>>> = LazyLock::new(Mutex::default);

/// Never held while the game is called, as the game may call the mod back.
fn all() -> MutexGuard<'static, Vec<Dummy>> {
    ALL.lock().unwrap_or_else(|e| e.into_inner())
}

fn picture(host: &mut dyn ServerHost, level: LevelRef, model: &str, at: V3) -> Option<EntityRef> {
    let shape = balloon::shape(0.5, [1.0; 3]);
    balloon::picture(host, level, (model, 3), at, shape)
}

struct Thrown;

#[mod_api::horizon_part]
impl ItemPart for Thrown {
    fn use_item(
        &self,
        host: HostSide<'_>,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if let HostSide::Server(host) = host {
            let player = host.player(event.player)?;
            throw(host, player)?;
            if player.is_creative(host) != Some(true) {
                let left = event.stack.clone().shrink(1);
                let _ = LivingRef::new(player.entity()).set_hand_item(host, event.hand, left);
            }
        }
        Some(InteractionResult::Success)
    }
}

fn throw(host: &mut dyn ServerHost, player: PlayerRef) -> Option<()> {
    if all().len() >= MOST {
        return None;
    }
    let me = player.entity();
    let (level, eye) = (player.level(host)?, me.eye_position(host)?);
    let [yaw, pitch] = me.rotation(host)?;
    let look = ballistics::look(f64::from(yaw), f64::from(pitch));
    let at = [eye[0], eye[1] - 0.6, eye[2]];
    let entity = picture(host, level, "paradummy_down", at)?;
    let whoosh = "minecraft:entity.snowball.throw";
    level.play_sound(host, whoosh, at, SoundSource::Players, 0.8, 0.5);
    all().push(Dummy {
        entity,
        level,
        at,
        motion: look.map(|v| v * SPEED),
        open: false,
        age: 0,
        landed: None,
    });
    Some(())
}

/// Shows it with or without its parachute.
fn change(host: &mut dyn ServerHost, d: &mut Dummy, model: &str) {
    if let Some(new) = picture(host, d.level, model, d.at) {
        d.entity.discard(host);
        d.entity = new;
    }
}

fn crackle(host: &mut dyn ServerHost, d: &Dummy, since: i64) {
    let Some(keys) = KEYS.get() else { return };
    let at = [d.at[0], d.at[1] + 0.6, d.at[2]];
    if since % 5 == 0 && thrown::random().abs() < 0.6 {
        let shots = [
            "minecraft:entity.firework_rocket.blast",
            "minecraft:entity.firework_rocket.large_blast",
        ];
        let shot = shots[(since / 5 % 2) as usize];
        let pitch = 0.8 + 0.3 * thrown::random() as f32;
        d.level
            .play_sound(host, shot, at, SoundSource::Blocks, 3.0, pitch);
        for (what, count) in [(keys.flame, 5), (keys.smoke, 2)] {
            let what = ParticleOptions::simple(what);
            d.level
                .send_particles(host, &what, None, at, [0.3; 3], 0.06, count);
        }
        night::flash(host, d.level, at, 0.6, None);
    }
    if since % 20 == 0 {
        spies::lure(host, d.level, at);
    }
}

/// Moves one on. False when it is done.
fn step(host: &mut dyn ServerHost, d: &mut Dummy) -> bool {
    d.age += 1;
    if let Some(since) = d.landed {
        crackle(host, d, d.age - since);
        if d.age - since < CRACKLES {
            return true;
        }
        if let Some(keys) = KEYS.get() {
            let smoke = ParticleOptions::simple(keys.smoke);
            d.level
                .send_particles(host, &smoke, None, d.at, [0.4; 3], 0.02, 14);
        }
        d.entity.discard(host);
        return false;
    }
    if d.open {
        let wind = weather::wind(host, d.level);
        d.motion = [
            d.motion[0] * 0.94 + wind[0] * 0.02,
            -SINKS,
            d.motion[2] * 0.94 + wind[1] * 0.02,
        ];
    } else {
        d.motion[1] -= FALLS;
        if d.motion[1] < -0.1 {
            d.open = true;
            change(host, d, "paradummy_drop");
            let opens = format!("{ID}:kit.canopy");
            d.level
                .play_sound(host, &opens, d.at, SoundSource::Blocks, 1.5, 1.2);
        }
    }
    let to: V3 = std::array::from_fn(|i| d.at[i] + d.motion[i]);
    let met = d
        .level
        .clip(host, d.at, to, ClipBlock::Collider, ClipFluid::Any)
        .filter(|c| !c.miss);
    match met {
        // A wall only stops it.
        Some(hit) if hit.location[1] > to[1] + 1e-6 && d.motion[1] < 0.0 => {
            let below = [d.at[0], to[1] - 0.05, d.at[2]];
            let ground = d
                .level
                .clip(host, d.at, below, ClipBlock::Collider, ClipFluid::Any);
            match ground.filter(|c| !c.miss) {
                Some(ground) => {
                    d.at = ground.location;
                    d.landed = Some(d.age);
                    change(host, d, "paradummy_down");
                    return true;
                }
                None => {
                    d.motion = [0.0, d.motion[1], 0.0];
                    d.at[1] = to[1];
                }
            }
        }
        Some(_) => d.motion = [0.0, d.motion[1].min(0.0), 0.0],
        None => d.at = to,
    }
    d.entity.teleport_to(host, d.at, None);
    if d.age > LOST {
        d.entity.discard(host);
        return false;
    }
    true
}

/// Once a tick.
pub fn tick(host: &mut dyn ServerHost) {
    let mut flying = std::mem::take(&mut *all());
    flying.retain_mut(|d| step(host, d));
    all().append(&mut flying);
}

pub fn stop() {
    all().clear();
}

pub fn register(r: &mut dyn Registrar) {
    let item = r.item_key(&format!("{ID}:{DUMMY}"));
    r.item_part(item, Thrown);
    let _ = KEYS.set(Keys {
        flame: r.particle_key("minecraft:flame"),
        smoke: r.particle_key("minecraft:large_smoke"),
    });
}
