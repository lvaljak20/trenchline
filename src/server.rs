//! The server's side. It holds the truth: whether a gun can fire, where the bullet goes, what it
//! does, and how rounds move from the inventory into the gun.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};

use mod_api::item::item_stack::ItemStack;
use mod_api::{
    ClipBlock, ClipFluid, EntityRef, Hand, LevelRef, LivingRef, ParticleKey, ParticleOptions,
    PlayerRef, Registrar, ServerHost, SoundSource,
};

use crate::engine::action::{Hands, Phase, Shot, Step};
use crate::engine::ballistics::{self, Rng, Stance, V3};
use crate::items::{self, Gun};
use crate::net::{self, Hit, Reload, ReloadPhase, Shoot};

const DAMAGE_TYPE: &str = "trenchline:bullet";
/// A sound's volume over 1 is how many times 16 blocks it carries.
const SHOT_VOLUME: f32 = 6.0;
const HANDLING_VOLUME: f32 = 0.7;
/// Blocks added around a target, as vanilla's projectiles have, to forgive a grazing miss.
const MARGIN: f64 = 0.1;
/// The level is searched in pieces this long, so a shot over unloaded land still hits what is near.
const PIECE: f64 = 32.0;

struct State {
    now: i64,
    players: HashMap<u128, Hands>,
    /// The bolt heard by others, some ticks after the shot.
    later: Vec<(i64, u128, String)>,
    rng: Rng,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(|| {
    Mutex::new(State {
        now: 0,
        players: HashMap::new(),
        later: Vec::new(),
        rng: Rng::new(0x1907),
    })
});

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

struct Particles {
    smoke: ParticleKey,
    block: ParticleKey,
}

static PARTICLES: OnceLock<Particles> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let _ = PARTICLES.set(Particles {
        smoke: r.particle_key("minecraft:smoke"),
        block: r.particle_key("minecraft:block"),
    });
}

/// The gun in the player's main hand and its slot. None for the dead and for spectators.
fn held(host: &dyn ServerHost, player: PlayerRef) -> Option<(u32, ItemStack, &'static Gun)> {
    let living = LivingRef::new(player.entity());
    if player.is_spectator(host) == Some(true) || living.health(host)? <= 0.0 {
        return None;
    }
    let slot = player.selected_slot(host)?;
    let stack = living.hand_item(host, Hand::Main)?;
    let gun = items::gun(&stack)?;
    Some((slot as u32, stack, gun))
}

/// Runs `act` on the player's hands, told first what the player holds.
fn with_hands<T>(
    player: PlayerRef,
    gun: Option<(u32, &'static Gun)>,
    act: impl FnOnce(&mut Hands, &mut Rng, i64) -> T,
) -> T {
    let mut st = state();
    let st = &mut *st;
    let hands = st.players.entry(player.uuid()).or_default();
    hands.hold(gun.map(|(slot, g)| (slot, g.spec)), st.now);
    act(hands, &mut st.rng, st.now)
}

pub fn draw(host: &mut dyn ServerHost, player: PlayerRef, slot: u8) {
    if let Some((held_slot, _, gun)) = held(host, player)
        && held_slot == u32::from(slot)
    {
        with_hands(player, Some((held_slot, gun)), |_, _, _| ());
    }
}

pub fn shoot(host: &mut dyn ServerHost, player: PlayerRef, shot: &Shoot) {
    if !shot.yaw.is_finite() || !(-90.0..=90.0).contains(&shot.pitch) {
        return;
    }
    let Some((slot, mut stack, gun)) = held(host, player) else {
        return;
    };
    if slot != u32::from(shot.slot) {
        return;
    }
    let spec = gun.spec;
    let rounds = items::rounds(&stack, spec);
    let degrees = ballistics::spread(&spec.spread, stance(host, player.entity(), shot.aiming));
    let (yaw, pitch) = (f64::from(shot.yaw), f64::from(shot.pitch));
    let dir = with_hands(player, Some((slot, gun)), |hands, rng, now| {
        (hands.shoot(spec, rounds, now) == Shot::Fired)
            .then(|| ballistics::scatter(yaw, pitch, degrees, rng.unit(), rng.unit()))
    });
    let Some(dir) = dir else { return };
    items::set_rounds(&mut stack, rounds - 1);
    if !put(host, player, slot, Some(stack)) {
        return;
    }

    let entity = player.entity();
    let (Some(level), Some(eye)) = (player.level(host), entity.eye_position(host)) else {
        return;
    };
    // The shooter has heard it already.
    let sound = event(gun, "fire");
    level.play_sound_except(
        host,
        &sound,
        eye,
        SoundSource::Players,
        SHOT_VOLUME,
        1.0,
        Some(player),
    );
    if rounds > 1 {
        let mut st = state();
        let at = st.now + spec.bolt_ticks / 4;
        st.later.push((at, player.uuid(), event(gun, "bolt")));
    }
    if let Some(p) = PARTICLES.get() {
        let smoke = ParticleOptions::simple(p.smoke);
        let mut muzzle = ballistics::along(eye, dir, 1.6);
        muzzle[1] -= 0.12;
        level.send_particles(host, &smoke, None, muzzle, [0.02; 3], 0.01, 4);
    }
    match trace(host, level, player, eye, dir, spec.range) {
        End::Body { target, at, head } => {
            let distance = distance(eye, at);
            let amount = ballistics::damage(spec, distance, head) as f32;
            // Without this, a target hurt by anything in the last half second takes less.
            target.set_invulnerable_time(host, 0);
            if target.hurt(host, DAMAGE_TYPE, amount, Some(entity), Some(entity)) != Some(true) {
                return;
            }
            let kill = LivingRef::new(target).health(host).is_none_or(|h| h <= 0.0);
            if let Some(ch) = net::channels() {
                let _ = ch.hit.send(host, player, &Hit { head, kill });
            }
        }
        End::Block { at, block } => {
            let state = level.block_state(host, block);
            if let (Some(p), Some(state)) = (PARTICLES.get(), state) {
                let chips = ParticleOptions::simple(p.block);
                level.send_particles(host, &chips, Some(state), at, [0.05; 3], 0.1, 10);
            }
        }
        End::Air => {}
    }
}

fn stance(host: &dyn ServerHost, e: EntityRef, aiming: bool) -> Stance {
    let v = e.velocity(host).unwrap_or_default();
    Stance {
        aiming: aiming && e.is_sprinting(host) != Some(true),
        moving: v[0] * v[0] + v[2] * v[2] > 0.0025,
        airborne: e.on_ground(host) == Some(false) && e.vehicle(host).is_none(),
        crouching: e.is_crouching(host) == Some(true),
    }
}

enum End {
    Air,
    Block {
        at: V3,
        block: [i32; 3],
    },
    Body {
        target: EntityRef,
        at: V3,
        head: bool,
    },
}

/// Follows the bullet to the first block or living thing.
fn trace(
    host: &dyn ServerHost,
    level: LevelRef,
    shooter: PlayerRef,
    eye: V3,
    dir: V3,
    range: f64,
) -> End {
    let mount = shooter.entity().vehicle(host);
    let mut done = 0.0;
    while done < range {
        let from = ballistics::along(eye, dir, done);
        done = (done + PIECE).min(range);
        let to = ballistics::along(eye, dir, done);
        let Some(clip) = level.clip(host, from, to, ClipBlock::Collider, ClipFluid::None) else {
            return End::Air; // unloaded land
        };
        let end = if clip.miss { to } else { clip.location };
        let hits = level
            .ray_trace_entities(host, from, end, MARGIN, Some(shooter.entity()))
            .unwrap_or_default();
        for hit in hits {
            let e = hit.entity;
            let alive = LivingRef::new(e).health(host).is_some_and(|h| h > 0.0);
            if !alive || Some(e) == mount {
                continue;
            }
            let head = match (e.bounding_box(host), e.eye_position(host)) {
                (Some([lo, hi]), Some(eyes)) => {
                    ballistics::is_head(hit.location[1], lo[1], eyes[1], hi[1])
                }
                _ => false,
            };
            return End::Body {
                target: e,
                at: hit.location,
                head,
            };
        }
        if !clip.miss {
            return End::Block {
                at: clip.location,
                block: clip.block,
            };
        }
    }
    End::Air
}

fn distance(a: V3, b: V3) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt()
}

pub fn reload(host: &mut dyn ServerHost, player: PlayerRef, ask: &Reload) {
    let Some((slot, stack, gun)) = held(host, player) else {
        return;
    };
    if slot != u32::from(ask.slot) {
        return;
    }
    let rounds = items::rounds(&stack, gun.spec);
    let available = if ask.start {
        ammo(host, player, gun)
    } else {
        0
    };
    let step = with_hands(player, Some((slot, gun)), |hands, _, now| {
        if ask.start {
            hands.start_reload(gun.spec, rounds, available, now)
        } else {
            hands.stop_reload(gun.spec, now)
        }
    });
    if let Some(step) = step {
        tell(host, player, gun, step);
    }
}

/// The rounds the player carries for the gun. In creative they never run out.
fn ammo(host: &dyn ServerHost, player: PlayerRef, gun: &Gun) -> u32 {
    if player.is_creative(host) == Some(true) {
        return u32::MAX;
    }
    let slots = player.inventory_slots(host).unwrap_or_default();
    let ours = slots.iter().filter(|(_, s)| s.item() == gun.ammo);
    ours.map(|(_, s)| s.count()).sum()
}

fn take_ammo(host: &mut dyn ServerHost, player: PlayerRef, gun: &Gun, mut count: u32) {
    if player.is_creative(host) == Some(true) {
        return;
    }
    for (slot, stack) in player.inventory_slots(host).unwrap_or_default() {
        if count == 0 {
            return;
        }
        if stack.item() == gun.ammo {
            let n = stack.count().min(count);
            if put(host, player, slot, stack.shrink(n)) {
                count -= n;
            }
        }
    }
}

fn put(host: &mut dyn ServerHost, player: PlayerRef, slot: u32, stack: Option<ItemStack>) -> bool {
    match player.set_inventory_slot(host, slot, stack) {
        Ok(()) => true,
        Err(e) => {
            eprintln!("trenchline: could not change slot {slot}: {e:?}");
            false
        }
    }
}

/// Once a tick: moves reloads on and plays the sounds that are due.
pub fn tick(host: &mut dyn ServerHost) {
    let (reloading, due) = {
        let mut st = state();
        st.now += 1;
        let now = st.now;
        let reloading: Vec<u128> = st
            .players
            .iter()
            .filter(|(_, h)| h.reloading())
            .map(|(id, _)| *id)
            .collect();
        let due: Vec<_> = st.later.extract_if(.., |(at, ..)| *at <= now).collect();
        (reloading, due)
    };
    for (_, id, sound) in due {
        if let Some(player) = host.player(id) {
            play_near(host, player, &sound, Some(player));
        }
    }
    for id in reloading {
        match host.player(id) {
            Some(player) => tick_reload(host, player),
            None => logged_out(id),
        }
    }
}

fn tick_reload(host: &mut dyn ServerHost, player: PlayerRef) {
    let Some((slot, mut stack, gun)) = held(host, player) else {
        with_hands(player, None, |_, _, _| ());
        return done(host, player);
    };
    let rounds = items::rounds(&stack, gun.spec);
    let available = ammo(host, player, gun);
    let (steps, dropped) = with_hands(player, Some((slot, gun)), |hands, _, now| {
        // Another gun was taken in hand since the last tick.
        let dropped = !hands.reloading();
        (hands.tick(gun.spec, rounds, available, now), dropped)
    });
    if dropped {
        return done(host, player);
    }
    for step in steps {
        if let Step::Loaded(n) = step {
            items::set_rounds(&mut stack, rounds + n);
            if put(host, player, slot, Some(stack.clone())) {
                take_ammo(host, player, gun, n);
            }
        }
        tell(host, player, gun, step);
    }
}

fn done(host: &mut dyn ServerHost, player: PlayerRef) {
    let end = ReloadPhase {
        phase: net::PHASE_DONE,
        count: 0,
        ticks: 0,
    };
    if let Some(ch) = net::channels() {
        let _ = ch.reload_phase.send(host, player, &end);
    }
}

/// Shows a step of the reload to the player and lets everyone near hear it.
fn tell(host: &mut dyn ServerHost, player: PlayerRef, gun: &Gun, step: Step) {
    let (phase, count, ticks, sound) = match step {
        Step::Loaded(_) => return,
        Step::Finished => return done(host, player),
        Step::Began(Phase::Open, t) => (net::PHASE_OPEN, 0, t, "bolt_open"),
        Step::Began(Phase::Load(n), t) if n == gun.spec.reload.clip_rounds => {
            (net::PHASE_LOAD, n, t, "clip")
        }
        Step::Began(Phase::Load(n), t) => (net::PHASE_LOAD, n, t, "round"),
        Step::Began(Phase::Close, t) => (net::PHASE_CLOSE, 0, t, "bolt_close"),
    };
    let message = ReloadPhase {
        phase,
        count: count as u8,
        ticks: ticks as u16,
    };
    if let Some(ch) = net::channels() {
        let _ = ch.reload_phase.send(host, player, &message);
    }
    play_near(host, player, &event(gun, sound), None);
}

fn play_near(host: &mut dyn ServerHost, player: PlayerRef, sound: &str, except: Option<PlayerRef>) {
    if let (Some(level), Some(at)) = (player.level(host), player.entity().eye_position(host)) {
        level.play_sound_except(
            host,
            sound,
            at,
            SoundSource::Players,
            HANDLING_VOLUME,
            1.0,
            except,
        );
    }
}

/// The id of one of the gun's sounds.
pub fn event(gun: &Gun, name: &str) -> String {
    format!("{}:gun.{}.{name}", crate::ID, gun.spec.id)
}

pub fn logged_out(player: u128) {
    state().players.remove(&player);
}

#[cfg(test)]
mod tests {
    use crate::weapons::GUNS;

    /// A sound the game does not know plays nothing and says nothing.
    #[test]
    fn every_gun_has_its_sounds() {
        let sounds = include_str!("../assets/trenchline/sounds.json");
        for gun in GUNS {
            for name in ["fire", "bolt", "bolt_open", "bolt_close", "clip", "round"] {
                let event = format!("\"gun.{}.{name}\"", gun.id);
                assert!(sounds.contains(&event), "{event} is not in sounds.json");
            }
        }
        assert!(sounds.contains("\"gun.dry_fire\""));
    }
}
