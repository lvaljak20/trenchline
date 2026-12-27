//! The server's side. It holds the truth: whether a gun can fire, where the bullet goes, what it
//! does, and how rounds move from the inventory into the gun.

use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};

use mod_api::item::item_stack::ItemStack;
use mod_api::{
    ClipBlock, ClipFluid, EntityRef, Hand, LevelRef, LivingRef, ParticleKey, ParticleOptions,
    PlayerRef, Registrar, ServerHost, SoundSource,
};

use crate::engine::action::{Hands, Phase, Shot, Step};
use crate::engine::ballistics::{self, Rng, Stance, V3};
use crate::engine::spec::GunSpec;
use crate::items::{self, Gun};
use crate::net::{self, Hit, Reload, ReloadPhase, Shoot};
use crate::{kit, pigeon, traps};

const DAMAGE_TYPE: &str = "trenchline:bullet";
/// A sound's volume over 1 is how many times 16 blocks it carries.
const SHOT_VOLUME: f32 = 6.0;
const QUIET_VOLUME: f32 = 0.8;
const HANDLING_VOLUME: f32 = 0.7;
/// How far a bayonet reaches from the eye, in blocks, and what a charge adds.
const STAB_REACH: f64 = 4.0;
const CHARGE: f64 = 1.5;
/// Blocks added around a target, as vanilla's projectiles have, to forgive a grazing miss.
const MARGIN: f64 = 0.1;
/// The level is searched in pieces this long, so a shot over unloaded land still hits what is near.
const PIECE: f64 = 32.0;

struct State {
    now: i64,
    players: HashMap<u128, Hands>,
    /// The bolt heard by others, some ticks after the shot.
    later: Vec<(i64, u128, String)>,
    /// Whose gun was empty when the last reload began.
    dry: HashSet<u128>,
    rng: Rng,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(|| {
    Mutex::new(State {
        now: 0,
        players: HashMap::new(),
        later: Vec::new(),
        dry: HashSet::new(),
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

struct Held {
    slot: u32,
    stack: ItemStack,
    gun: &'static Gun,
    /// The gun with what is fitted to it.
    spec: GunSpec,
}

/// The gun in the player's main hand. None for the dead and for spectators.
fn held(host: &dyn ServerHost, player: PlayerRef) -> Option<Held> {
    let living = LivingRef::new(player.entity());
    if player.is_spectator(host) == Some(true) || living.health(host)? <= 0.0 {
        return None;
    }
    let slot = player.selected_slot(host)?;
    let stack = living.hand_item(host, Hand::Main)?;
    let (gun, mut spec) = items::fitted(&stack)?;
    kit::handled(player.uuid(), &mut spec);
    Some(Held {
        slot: slot as u32,
        stack,
        gun,
        spec,
    })
}

/// Runs `act` on the player's hands, told first what the player holds.
fn with_hands<T>(
    player: PlayerRef,
    gun: Option<(u32, &GunSpec)>,
    act: impl FnOnce(&mut Hands, &mut Rng, i64) -> T,
) -> T {
    let mut st = state();
    let st = &mut *st;
    let hands = st.players.entry(player.uuid()).or_default();
    hands.hold(gun, st.now);
    act(hands, &mut st.rng, st.now)
}

pub fn draw(host: &mut dyn ServerHost, player: PlayerRef, slot: u8) {
    if let Some(h) = held(host, player)
        && h.slot == u32::from(slot)
    {
        with_hands(player, Some((h.slot, &h.spec)), |_, _, _| ());
    }
}

pub fn shoot(host: &mut dyn ServerHost, player: PlayerRef, shot: &Shoot) {
    if !shot.yaw.is_finite() || !(-90.0..=90.0).contains(&shot.pitch) {
        return;
    }
    let Some(Held {
        slot,
        mut stack,
        gun,
        spec,
    }) = held(host, player)
    else {
        return;
    };
    if slot != u32::from(shot.slot) {
        return;
    }
    let spec = &spec;
    let rounds = items::rounds(&stack, spec);
    let degrees = ballistics::spread(&spec.spread, stance(host, player.entity(), shot.aiming));
    let (yaw, pitch) = (f64::from(shot.yaw), f64::from(shot.pitch));
    let dirs = with_hands(player, Some((slot, spec)), |hands, rng, now| {
        let fired = hands.shoot(spec, rounds, now) == Shot::Fired;
        let pellets = if fired { spec.pellets } else { 0 };
        (0..pellets)
            .map(|_| ballistics::scatter(yaw, pitch, degrees, rng.unit(), rng.unit()))
            .collect::<Vec<_>>()
    });
    let Some(&first) = dirs.first() else { return };
    items::set_rounds(&mut stack, rounds - 1);
    if !put(host, player, slot, Some(stack)) {
        return;
    }

    let entity = player.entity();
    let (Some(level), Some(eye)) = (player.level(host), entity.eye_position(host)) else {
        return;
    };
    // The shooter has heard it already.
    let (sound, volume) = if spec.quiet {
        (event(gun, "fire_quiet"), QUIET_VOLUME)
    } else {
        (event(gun, "fire"), SHOT_VOLUME)
    };
    level.play_sound_except(
        host,
        &sound,
        eye,
        SoundSource::Players,
        volume,
        1.0,
        Some(player),
    );
    if rounds == 1 && spec.pings {
        play_near(host, player, &event(gun, "last"), Some(player));
    }
    if (rounds > 1 || spec.holds_open) && spec.action.by_hand() {
        let mut st = state();
        let at = st.now + spec.bolt_ticks / 4;
        st.later.push((at, player.uuid(), event(gun, "bolt")));
    }
    if let Some(p) = PARTICLES.get() {
        let smoke = ParticleOptions::simple(p.smoke);
        let mut muzzle = ballistics::along(eye, first, 1.6);
        muzzle[1] -= 0.12;
        level.send_particles(host, &smoke, None, muzzle, [0.02; 3], 0.01, 4);
    }
    // All of a shot's pellets that meet one body hurt it once, together.
    let mut hurt: Vec<(EntityRef, f64, bool)> = Vec::new();
    let chips = if dirs.len() > 1 { 3 } else { 10 };
    let mut ends = Vec::new();
    for dir in dirs {
        let end = trace(host, level, player, eye, dir, spec.range);
        ends.push(match &end {
            End::Body { at, .. } | End::Block { at, .. } => *at,
            End::Air => ballistics::along(eye, dir, spec.range),
        });
        match end {
            End::Body { target, at, head } => {
                let amount = ballistics::damage(spec, distance(eye, at), head);
                match hurt.iter_mut().find(|(e, ..)| *e == target) {
                    Some((_, sum, any_head)) => {
                        *sum += amount;
                        *any_head |= head;
                    }
                    None => hurt.push((target, amount, head)),
                }
            }
            End::Block { at, block } => {
                let force = ballistics::damage(spec, distance(eye, at), false);
                crate::base::shot(host, player, block, at, eye, force);
                let state = level.block_state(host, block);
                if let (Some(p), Some(state)) = (PARTICLES.get(), state) {
                    let dust = ParticleOptions::simple(p.block);
                    level.send_particles(host, &dust, Some(state), at, [0.05; 3], 0.1, chips);
                }
            }
            End::Air => {}
        }
    }
    for end in ends {
        pigeon::shot(host, level, eye, end);
        traps::shot(host, level, end, player.uuid());
    }
    for (target, amount, head) in hurt {
        wound(host, player, target, DAMAGE_TYPE, amount, head);
    }
}

pub fn wound(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    target: EntityRef,
    kind: &str,
    amount: f64,
    head: bool,
) {
    let by = Some(player.entity());
    // Without this, a target hurt by anything in the last half second takes less.
    target.set_damage_cooldown_time(host, 0);
    if target.hurt(host, kind, amount as f32, by, by) != Some(true) {
        return;
    }
    let kill = LivingRef::new(target).health(host).is_none_or(|h| h <= 0.0);
    if let Some(ch) = net::channels() {
        let _ = ch.hit.send(host, player, &Hit { head, kill });
    }
}

/// A thrust with the bayonet at what the player looks at.
pub fn stab(host: &mut dyn ServerHost, player: PlayerRef, slot: u8) {
    let Some(h) = held(host, player) else { return };
    if h.slot != u32::from(slot) || h.spec.stab <= 0.0 {
        return;
    }
    if !with_hands(player, Some((h.slot, &h.spec)), |hands, _, now| {
        hands.stab(now)
    }) {
        return;
    }
    let entity = player.entity();
    let (Some(level), Some(eye), Some([yaw, pitch])) = (
        player.level(host),
        entity.eye_position(host),
        entity.rotation(host),
    ) else {
        return;
    };
    play_near(
        host,
        player,
        "minecraft:entity.player.attack.strong",
        Some(player),
    );
    let dir = ballistics::scatter(f64::from(yaw), f64::from(pitch), 0.0, 0.0, 0.0);
    if let End::Body { target, .. } = trace(host, level, player, eye, dir, STAB_REACH) {
        let charge = entity.is_sprinting(host) == Some(true);
        let amount = h.spec.stab * if charge { CHARGE } else { 1.0 };
        wound(
            host,
            player,
            target,
            "minecraft:player_attack",
            amount,
            false,
        );
    }
}

fn stance(host: &dyn ServerHost, e: EntityRef, aiming: bool) -> Stance {
    let v = e.velocity(host).unwrap_or_default();
    Stance {
        aiming: aiming && e.is_sprinting(host) != Some(true) && !crate::thrown::blinded(host, e),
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
    let Some(Held {
        slot,
        stack,
        gun,
        spec,
    }) = held(host, player)
    else {
        return;
    };
    if slot != u32::from(ask.slot) {
        return;
    }
    let rounds = items::rounds(&stack, &spec);
    let available = if ask.start {
        ammo(host, player, gun)
    } else {
        0
    };
    let step = with_hands(player, Some((slot, &spec)), |hands, _, now| {
        if ask.start {
            hands.start_reload(&spec, rounds, available, now)
        } else {
            hands.stop_reload(&spec, now)
        }
    });
    if let Some(step) = step {
        if ask.start && rounds == 0 {
            state().dry.insert(player.uuid());
        } else if ask.start {
            state().dry.remove(&player.uuid());
        }
        tell(host, player, gun, &spec, step);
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

pub fn put(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    slot: u32,
    stack: Option<ItemStack>,
) -> bool {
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
    let Some(Held {
        slot,
        mut stack,
        gun,
        spec,
    }) = held(host, player)
    else {
        with_hands(player, None, |_, _, _| ());
        return done(host, player);
    };
    let rounds = items::rounds(&stack, &spec);
    let available = ammo(host, player, gun);
    let (steps, dropped) = with_hands(player, Some((slot, &spec)), |hands, _, now| {
        // Another gun was taken in hand since the last tick.
        let dropped = !hands.reloading();
        (hands.tick(&spec, rounds, available, now), dropped)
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
        tell(host, player, gun, &spec, step);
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
fn tell(host: &mut dyn ServerHost, player: PlayerRef, gun: &Gun, spec: &GunSpec, step: Step) {
    let (phase, count, ticks, sound) = match step {
        Step::Loaded(_) => return,
        Step::Finished => return done(host, player),
        Step::Began(Phase::Open, t) => (net::PHASE_OPEN, 0, t, "bolt_open"),
        Step::Began(Phase::Load(n), t) if spec.reload.at_once(n) => (net::PHASE_LOAD, n, t, "clip"),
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
    let dry = state().dry.contains(&player.uuid());
    let still = match phase {
        net::PHASE_OPEN => !spec.opens(dry),
        net::PHASE_CLOSE => !spec.closes(dry),
        _ => false,
    };
    if !still {
        play_near(host, player, &event(gun, sound), None);
    }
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
    format!("{}:gun.{}.{name}", crate::ID, gun.base.id)
}

pub fn logged_out(player: u128) {
    let mut st = state();
    st.players.remove(&player);
    st.dry.remove(&player);
}

#[cfg(test)]
mod tests {
    use crate::weapons::GUNS;

    /// A sound the game does not know plays nothing and says nothing.
    #[test]
    fn every_gun_has_its_sounds() {
        let sounds = include_str!("../assets/trenchline/sounds.json");
        for gun in GUNS {
            for name in [
                "fire",
                "fire_quiet",
                "bolt",
                "bolt_open",
                "bolt_close",
                "clip",
                "round",
            ] {
                let event = format!("\"gun.{}.{name}\"", gun.id);
                assert!(sounds.contains(&event), "{event} is not in sounds.json");
            }
        }
        for gun in GUNS.iter().filter(|g| g.pings) {
            assert!(sounds.contains(&format!("\"gun.{}.last\"", gun.id)));
        }
        assert!(sounds.contains("\"gun.dry_fire\""));
    }
}
