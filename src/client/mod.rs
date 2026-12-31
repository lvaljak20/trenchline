//! The client's side: the trigger, aiming, recoil and what is on the screen. It shows a shot at once
//! and asks the server for it; the rounds in the item, which the server writes, are the truth.

pub mod base;
pub mod bench;
pub mod blast;
pub mod body;
pub mod flags;
pub mod flame;
pub mod glow;
pub mod grapple;
pub mod guns;
pub mod hand;
pub mod hud;
pub mod keep;
pub mod kit;
pub mod launch;
pub mod manual;
pub mod mounted;
pub mod night;
pub mod plot;
pub mod powder;
pub mod prone;
pub mod radio;
pub mod rain;
pub mod repair;
pub mod sapper;
pub mod shots;
pub mod ski;
pub mod strikes;
pub mod tailor;
pub mod throw;
pub mod worn;

use std::sync::{LazyLock, Mutex, MutexGuard};

use mod_api::item::item_stack::ItemStack;
use mod_api::{
    CameraPoseEvent, CameraType, ClientHost, ClipBlock, ClipFluid, Hand, KeyRegistration,
    LivingRef, PlayerRef, Registrar, SoundPlay, Text,
};

use crate::engine::action::STAB_TICKS;
use crate::engine::anim::{self, Doing, Sway};
use crate::engine::ballistics::{self, Rng, Stance, spread, steady};
use crate::engine::fit::Attachment;
use crate::engine::heat::Heat;
use crate::engine::litter::{self, Flying, Litter};
use crate::engine::load::Load;
use crate::engine::recoil::{Recoil, ease};
use crate::engine::spec::{Fires, GunSpec, Overlay, Rocket};
use crate::engine::thrown::Effect;
use crate::items::{self, Gun};
use crate::net::{self, Door, Draw, Fire, Hit, Lever, Reload, ReloadPhase, Shoot, Stab, Swap};
use crate::rockets::TANK;
use crate::server::BATTERY;
use crate::server::event;

const TICK: f64 = 0.05;
/// A trigger pulled this long before the gun is ready still fires it.
const EAGER: f64 = 0.15;
/// The item's rounds are trusted again this long after a shot.
const RESYNC: f64 = 0.6;
/// In a tooltip line: the text brings its own colour.
const OWN_COLOUR: u32 = u32::MAX;
const RELOAD_KEY: &str = "reload";
const STAB_KEY: &str = "stab";
const LOB_KEY: &str = "lob";
const LOAD_KEY: &str = "load";
const LOOK_KEY: &str = "look";
const LEVER_KEY: &str = "select";
const DOOR_KEY: &str = "door";
/// Seconds in which a look at the gun is broken off.
const LOOK_ENDS: f64 = 0.18;
/// From here on, a scope's picture takes the place of the gun.
const IN_SCOPE: f64 = 0.85;

struct Held {
    slot: usize,
    gun: &'static Gun,
    /// What is fitted to it, and the gun with that.
    parts: Vec<&'static Attachment>,
    spec: GunSpec,
    drawn_at: f64,
    ready_at: f64,
    last_shot: f64,
    last_stab: f64,
    /// Whether the bolt is worked after the last shot, and how many of its sounds have played.
    bolt_sounds: u8,
    rounds: u32,
}

impl Held {
    /// Taken in hand at the first time, ready at the second.
    fn drawn(
        slot: usize,
        (gun, spec): (&'static Gun, GunSpec),
        parts: Vec<&'static Attachment>,
        rounds: u32,
        [drawn_at, ready_at]: [f64; 2],
    ) -> Self {
        Self {
            slot,
            gun,
            parts,
            spec,
            drawn_at,
            ready_at,
            last_shot: f64::NEG_INFINITY,
            last_stab: f64::NEG_INFINITY,
            bolt_sounds: 2,
            rounds,
        }
    }
}

struct Phase {
    /// Of the pistol in the other hand.
    off: bool,
    phase: u8,
    count: u8,
    began: f64,
    lasts: f64,
}

struct State {
    /// Seconds of play: it stops while the game is paused, as the server does.
    now: f64,
    clock: u64,
    ticks: u32,
    held: Option<Held>,
    /// The pistol in the other hand, and whether it is its turn.
    off: Option<Held>,
    turn_off: bool,
    phase: Option<Phase>,
    pulled: Option<f64>,
    /// The trigger is still held from a pull, for a gun that keeps firing.
    holding: bool,
    want_aim: bool,
    aim: f64,
    sprinting: bool,
    sprint: f64,
    heat: Heat,
    /// When the gun was last looked over, and how much of that is seen.
    looked: f64,
    looks: f64,
    /// When its lever was last turned.
    turned: f64,
    /// What the stance leaves of the kick.
    steady: f64,
    /// Low and still, as a bipod wants it, and how far its legs are down.
    low: bool,
    stands: f64,
    /// Degrees a shot can stray, gliding to what it is now.
    strays: f64,
    recoil: Recoil,
    /// Rounds carried; none in creative, where they do not run out.
    reserve: Option<u32>,
    left_handed: bool,
    /// Whether the gun was empty when the reload began.
    dry: bool,
    litter: Vec<Litter>,
    hit: Option<(f64, Hit)>,
    hit_sound: bool,
    rng: Rng,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(|| {
    Mutex::new(State {
        now: 0.0,
        clock: 0,
        ticks: 0,
        held: None,
        off: None,
        turn_off: false,
        phase: None,
        pulled: None,
        holding: false,
        want_aim: false,
        aim: 0.0,
        sprinting: false,
        sprint: 0.0,
        heat: Heat::default(),
        looked: f64::NEG_INFINITY,
        looks: 0.0,
        turned: f64::NEG_INFINITY,
        steady: 1.0,
        low: false,
        stands: 0.0,
        strays: 0.0,
        recoil: Recoil::default(),
        reserve: Some(0),
        left_handed: false,
        dry: false,
        litter: Vec::new(),
        hit: None,
        hit_sound: false,
        rng: Rng::new(0x303),
    })
});

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn register(r: &mut dyn Registrar) {
    ski::register(r);
    kit::register(r);
    r.register_key_mapping(
        KeyRegistration::new(RELOAD_KEY, "key.keyboard.r").label("key.trenchline.reload"),
    );
    r.register_key_mapping(
        KeyRegistration::new(STAB_KEY, "key.keyboard.v").label("key.trenchline.stab"),
    );
    r.register_key_mapping(
        KeyRegistration::new(LOB_KEY, "key.keyboard.g").label("key.trenchline.lob"),
    );
    r.register_key_mapping(
        KeyRegistration::new(LOAD_KEY, "key.keyboard.n").label("key.trenchline.load"),
    );
    r.register_key_mapping(
        KeyRegistration::new(LOOK_KEY, "key.keyboard.i").label("key.trenchline.look"),
    );
    r.register_key_mapping(
        KeyRegistration::new(LEVER_KEY, "key.keyboard.x").label("key.trenchline.select"),
    );
    r.register_key_mapping(
        KeyRegistration::new(DOOR_KEY, "key.keyboard.left.alt").label("key.trenchline.door"),
    );
    prone::register(r);
    guns::register(r);
}

/// Whether what the player points at is used even with a gun in hand.
pub fn points_at_use(host: &dyn ClientHost) -> bool {
    bench::pointed_at(host) || ski::pointed_at(host)
}

/// The rocket that is about to be fired over the sights.
pub fn rocket_aimed() -> Option<Rocket> {
    let st = state();
    let h = st.held.as_ref().filter(|h| h.rounds > 0)?;
    match h.spec.fires {
        Fires::Rocket(r) if st.aim > 0.6 && st.phase.is_none() => Some(r),
        _ => None,
    }
}

pub fn holds_gun() -> bool {
    state().held.is_some()
}

pub fn pull_trigger() {
    let mut st = state();
    st.pulled = Some(st.now);
    st.holding = true;
}

/// Whether the player looks over the sights.
pub fn aims() -> bool {
    let st = state();
    st.held.is_some() && st.aim > 0.5
}

pub fn raise_sights() {
    state().want_aim = true;
}

struct InHand {
    player: PlayerRef,
    slot: usize,
    rounds: u32,
    gun: &'static Gun,
    parts: Vec<&'static Attachment>,
    spec: GunSpec,
}

fn gun_in_hand(host: &dyn ClientHost) -> Option<InHand> {
    if prone::wounded() {
        return None;
    }
    let player = host.local_player()?;
    in_hand(host, player, Hand::Main)
}

/// The pistol in the other hand, if there is one in each.
fn pistol_beside(host: &dyn ClientHost, main: &InHand) -> Option<InHand> {
    let off = main
        .spec
        .pairs()
        .then(|| in_hand(host, main.player, Hand::Off));
    off.flatten().filter(|h| h.spec.pairs())
}

fn in_hand(host: &dyn ClientHost, player: PlayerRef, hand: Hand) -> Option<InHand> {
    let stack = LivingRef::new(player.entity()).hand_item(host, hand)?;
    let (gun, mut spec) = items::fitted(&stack)?;
    if kit::has_pouch() {
        crate::kit::quicker(&mut spec);
    }
    Some(InHand {
        player,
        slot: player.selected_slot(host)?,
        // Without the tank there is nothing in it.
        rounds: if spec.fires == Fires::Flame && !kit::wears(TANK) {
            0
        } else {
            items::rounds(&stack, &spec)
        },
        gun,
        parts: items::attachments(&stack),
        spec,
    })
}

fn clicked(host: &mut dyn ClientHost, key: &str) -> bool {
    let mut any = false;
    while host.consume_click(crate::ID, key) {
        any = true;
    }
    any
}

/// Once a tick: what is in hand, the keys held and the rounds carried.
pub fn tick(host: &mut dyn ClientHost) {
    hand::keep_arms(host);
    keep::tick(host);
    bench::tick(host);
    radio::tick(host);
    manual::tick(host);
    // Whatever is in hand, and without letting go of the sights.
    if clicked(host, DOOR_KEY)
        && let Some(ch) = net::channels()
    {
        let _ = ch.door.send(host, &Door {});
    }
    throw::tick(host);
    kit::tick(host);
    worn::tick(host);
    base::tick(host);
    body::tick(host);
    guns::tick(host);
    plot::tick(host);
    flags::tick(host);
    shots::tick(host);
    blast::tick(host);
    flame::tick(host);
    prone::tick(host);
    grapple::look(host);
    let main = gun_in_hand(host);
    let beside = main.as_ref().and_then(|m| pistol_beside(host, m));
    let Some(InHand {
        player,
        slot,
        rounds,
        gun,
        parts,
        spec,
    }) = main
    else {
        {
            let mut st = state();
            st.held = None;
            st.off = None;
            st.phase = None;
            st.pulled = None;
            st.holding = false;
            st.want_aim = false;
        }
        // Forget the keys, so they do nothing to the next gun taken in hand.
        for key in [RELOAD_KEY, STAB_KEY, LOB_KEY, LOAD_KEY, LOOK_KEY, LEVER_KEY] {
            while host.consume_click(crate::ID, key) {}
        }
        return;
    };
    let aim = matches!(host.mapping("key.use"), Ok(Some(m)) if m.down);
    let aim = aim && beside.is_none() && !crate::thrown::blinded(host, player.entity());
    let trigger = matches!(host.mapping("key.attack"), Ok(Some(m)) if m.down);
    let sprinting = player.entity().is_sprinting(host) == Some(true);
    let moves = player.entity().velocity(host).unwrap_or_default();
    let stance = Stance {
        aiming: false,
        moving: moves[0] * moves[0] + moves[2] * moves[2] > 0.0025,
        airborne: !host.local_is_on_ground(),
        crouching: player.entity().is_crouching(host) == Some(true),
        lying: prone::lies(),
    };
    let reload = clicked(host, RELOAD_KEY);
    let thrust = clicked(host, STAB_KEY);
    let mut lob = clicked(host, LOB_KEY);
    let mut swap = clicked(host, LOAD_KEY);
    let look = clicked(host, LOOK_KEY);
    let lever = clicked(host, LEVER_KEY) && spec.selects;
    // The server says what is missing.
    let bare = spec.fires == Fires::Flame && !kit::wears(TANK);
    let reload = reload || bare && trigger && state().ticks % 20 == 0;
    let count = {
        let st = state();
        let changed = |h: &Held| h.spec.load != spec.load;
        st.held.as_ref().is_none_or(changed) || st.ticks % 10 == 0
    };
    let rounds_item = gun.rounds_of(spec.load);
    // The whole inventory crosses to the mod, so it is not read every tick.
    let carried = count.then(|| {
        let left = host.gui_options().main_hand_left;
        if player.is_creative(host) == Some(true) {
            return (None, left);
        }
        let stacks = player.inventory(host).unwrap_or_default();
        let ours = stacks.iter().filter(|s| Some(s.item()) == rounds_item);
        (Some(ours.map(|s| s.count()).sum()), left)
    });

    let mut draw = false;
    let mut start = false;
    let mut stab = false;
    {
        let mut st = state();
        let st = &mut *st;
        st.ticks = st.ticks.wrapping_add(1);
        st.want_aim = aim;
        st.holding &= trigger;
        st.sprinting = sprinting;
        st.low = (stance.lying || stance.crouching) && !stance.moving && !stance.airborne;
        st.steady = steady(spec.spread.rest, stance);
        st.strays += (spread(&spec.spread, stance) - st.strays) * 0.45;
        if let Some((reserve, left)) = carried {
            st.reserve = reserve;
            st.left_handed = left;
        }
        let same = st
            .held
            .as_ref()
            .is_some_and(|h| h.slot == slot && h.gun.item == gun.item);
        if !same {
            draw = true;
            swap = false;
            st.turned = f64::NEG_INFINITY;
            st.looks = 0.0;
            st.looked = f64::NEG_INFINITY;
            st.phase = None;
            st.litter.clear();
            st.pulled = None;
            st.holding = false;
            let bolt = st.held.as_ref().map_or(0.0, |h| h.ready_at);
            let ready = bolt.max(st.now + spec.draw_ticks as f64 * TICK);
            st.held = Some(Held::drawn(
                slot,
                (gun, spec),
                parts,
                rounds,
                [st.now, ready],
            ));
        } else if let Some(h) = st.held.as_mut() {
            if st.now - h.last_shot > RESYNC {
                h.rounds = rounds;
            }
            if h.spec.automatic != spec.automatic {
                st.turned = st.now;
            }
            // Something was fitted or taken off at the bench.
            h.parts = parts;
            h.spec = spec;
            let free = st.phase.is_none() && st.now >= h.ready_at;
            start = reload && free;
            swap &= free && !start;
            lob &= free && !start && h.spec.lobs;
            if look && free && !start {
                st.looked = st.now;
            }
            if thrust && free && !start && h.spec.fires != Fires::Flame {
                stab = true;
                h.last_stab = st.now;
                h.ready_at = st.now + STAB_TICKS as f64 * TICK;
            }
        }
        let now = st.now;
        match (st.off.as_mut(), beside) {
            (Some(h), Some(b)) if h.gun.item == b.gun.item => {
                if now - h.last_shot > RESYNC {
                    h.rounds = b.rounds;
                }
                (h.parts, h.spec) = (b.parts, b.spec);
            }
            (_, Some(b)) => {
                draw = true;
                let ready = now + b.spec.draw_ticks as f64 * TICK;
                let gun = (b.gun, b.spec);
                st.off = Some(Held::drawn(b.slot, gun, b.parts, b.rounds, [now, ready]));
            }
            (_, None) => st.off = None,
        }
    }
    let Some(ch) = net::channels() else { return };
    let slot = slot as u8;
    if draw {
        let _ = ch.draw.send(host, &Draw { slot });
    }
    if start {
        let _ = ch.reload.send(host, &Reload { slot, start: true });
    }
    if lob && let Some([yaw, pitch]) = player.entity().rotation(host) {
        let _ = ch.lob.send(host, &Fire { slot, yaw, pitch });
    }
    if lever && !draw {
        let _ = ch.lever.send(host, &Lever { slot });
        let click = SoundPlay::ui("minecraft:block.lever.click").with_volume(0.5);
        host.play_local_sound(&click.with_pitch(1.7), 0);
    }
    if swap {
        let _ = ch.swap.send(host, &Swap { slot });
    }
    if stab {
        let _ = ch.stab.send(host, &Stab { slot });
        let swing = "minecraft:entity.player.attack.strong";
        host.play_local_sound(&SoundPlay::ui(swing).with_volume(0.8), 0);
    }
}

/// Every frame: time, the trigger and the recoil.
pub fn frame(host: &mut dyn ClientHost) {
    let clock = host.millis();
    ski::steer(host, clock);
    flags::frame(host);
    kit::frame(clock);
    shots::frame(clock);
    blast::frame(clock);
    night::frame(clock);
    let paused = host.is_paused();
    let mut sounds: Vec<(String, f32)> = Vec::new();
    let mut shoot = None;
    let mut stop = None;
    let turn;
    {
        let mut st = state();
        let st = &mut *st;
        let dt = clock.saturating_sub(st.clock) as f64 / 1000.0;
        st.clock = clock;
        if paused {
            return;
        }
        let dt = dt.min(0.25);
        st.now += dt;
        let now = st.now;
        if st
            .phase
            .as_ref()
            .is_some_and(|p| now > p.began + p.lasts + 0.5)
        {
            st.phase = None; // the server's last word was lost
        }
        if std::mem::take(&mut st.hit_sound) {
            let kill = st.hit.as_ref().is_some_and(|(_, h)| h.kill);
            let sound = "minecraft:entity.arrow.hit_player".to_owned();
            sounds.push((sound, if kill { 0.5 } else { 1.3 }));
        }
        if let Some((slot, name)) = fire_other(st, now) {
            sounds.push((name, 0.97 + 0.06 * st.rng.unit() as f32));
            shoot = Some((slot, false, true));
        }
        let paired = st.off.as_ref().is_some_and(|o| o.rounds > 0);
        let mut aiming = false;
        if let Some(h) = st.held.as_mut() {
            let spec = &h.spec;
            aiming = st.want_aim && !st.sprinting && st.phase.is_none();
            let bolt = spec.bolt_ticks as f64 * TICK;
            for (n, at, name) in [
                (0, anim::BOLT_OPENS, "bolt_open"),
                (1, anim::BOLT_CLOSES, "bolt_close"),
            ] {
                if h.bolt_sounds == n && now >= h.last_shot + at * bolt {
                    h.bolt_sounds += 1;
                    // After the last round it stays open.
                    if n == 0 || h.rounds > 0 {
                        sounds.push((event(h.gun, name), 1.0));
                    }
                }
            }
            if st.pulled.is_some_and(|at| now - at > EAGER) {
                st.pulled = None;
            }
            let wanted = st.pulled.is_some() || (spec.automatic && st.holding);
            if st.pulled.is_some() && st.phase.is_some() {
                // Stop loading and fire with what is in.
                st.pulled = None;
                if h.rounds > 0 {
                    stop = Some(h.slot as u8);
                }
            } else if wanted && st.phase.is_none() && now >= h.ready_at && (h.rounds > 0 || !paired)
            {
                st.pulled = None;
                if h.rounds == 0 || st.heat.stopped(spec.id, now) {
                    h.ready_at = now + 0.3;
                    st.holding = false;
                    sounds.push((format!("{}:gun.dry_fire", crate::ID), 1.0));
                } else {
                    h.rounds -= 1;
                    h.last_shot = now;
                    st.turn_off = true;
                    if st.heat.shot(spec.id, spec.heat, now) {
                        st.holding = false;
                    }
                    // Counted from when it was due, or a gun that keeps firing would lose a part of
                    // a frame with each shot.
                    let late = now - h.ready_at;
                    h.ready_at = now + bolt - if late < TICK { late } else { 0.0 };
                    // The last case stays in most guns until the reload opens them.
                    let worked = (h.rounds > 0 || spec.holds_open) && spec.action.by_hand();
                    st.litter
                        .extend(litter::after_shot(spec, h.rounds, now, &mut st.rng));
                    h.bolt_sounds = if worked { 0 } else { 2 };
                    let side = st.rng.unit() * 2.0 - 1.0;
                    let mut kick = spec.recoil.clone();
                    kick.pitch *= st.steady;
                    kick.yaw *= st.steady;
                    st.recoil.shoot(&kick, aiming, side);
                    let sound = if spec.quiet { "fire_quiet" } else { "fire" };
                    sounds.push((event(h.gun, sound), 0.97 + 0.06 * st.rng.unit() as f32));
                    if h.rounds == 0 && spec.pings {
                        sounds.push((event(h.gun, "last"), 1.0));
                    }
                    shoot = Some((h.slot as u8, st.aim > 0.8, false));
                }
            }
        }
        let seconds = st.held.as_ref().map_or(0.2, |h| h.spec.aim_seconds);
        toward(&mut st.aim, aiming, dt / seconds);
        toward(&mut st.sprint, st.sprinting && st.phase.is_none(), dt / 0.2);
        toward(&mut st.stands, st.low, dt / 0.25);
        let busy = |h: &Held| h.last_shot.max(h.last_stab).max(h.drawn_at) > st.looked;
        let looking = now - st.looked < anim::LOOK
            && st.phase.is_none()
            && !aiming
            && !st.sprinting
            && !st.held.as_ref().is_none_or(busy);
        if looking {
            st.looks = 1.0;
        } else {
            toward(&mut st.looks, false, dt / LOOK_ENDS);
            if st.looks == 0.0 {
                st.looked = f64::NEG_INFINITY;
            }
        }
        turn = st.recoil.step(dt);
        st.litter.retain(|l| !l.over(now));
    }
    for (sound, pitch) in &sounds {
        host.play_local_sound(&SoundPlay::ui(sound).with_volume(0.8).with_pitch(*pitch), 0);
    }
    if let Some(slot) = stop
        && let Some(ch) = net::channels()
    {
        let _ = ch.reload.send(host, &Reload { slot, start: false });
    }
    if shoot.is_none() && turn.is_none() {
        return;
    }
    let Some([yaw, pitch]) = host.local_player().and_then(|p| p.entity().rotation(host)) else {
        return;
    };
    if let Some((slot, aiming, off)) = shoot
        && let Some(ch) = net::channels()
    {
        let shot = Shoot {
            slot,
            yaw,
            pitch,
            aiming,
            off,
        };
        let _ = ch.shoot.send(host, &shot);
    }
    if let Some([by_yaw, by_pitch]) = turn {
        let pitch = (pitch + by_pitch as f32).clamp(-90.0, 90.0);
        let _ = host.set_local_rotation(yaw + by_yaw as f32, pitch);
    }
}

/// Fires the pistol in the other hand, if the trigger is pulled and it is its turn or the first one
/// cannot. The slot of the first and the sound of the shot.
fn fire_other(st: &mut State, now: f64) -> Option<(u8, String)> {
    let main = st.held.as_ref()?;
    let turn = st.turn_off || main.rounds == 0 || now < main.ready_at;
    let slot = main.slot as u8;
    let h = st.off.as_mut()?;
    let wanted = st.pulled.is_some_and(|at| now - at <= EAGER);
    let wanted = wanted || (h.spec.automatic && st.holding);
    let stopped = st.heat.stopped(h.spec.id, now);
    if !turn || !wanted || st.phase.is_some() || h.rounds == 0 || now < h.ready_at || stopped {
        return None;
    }
    st.pulled = None;
    st.turn_off = false;
    h.rounds -= 1;
    h.last_shot = now;
    h.ready_at = now + h.spec.bolt_ticks as f64 * TICK;
    st.heat.shot(h.spec.id, h.spec.heat, now);
    let side = st.rng.unit() * 2.0 - 1.0;
    let mut kick = h.spec.recoil.clone();
    kick.pitch *= st.steady;
    kick.yaw *= -st.steady;
    st.recoil.shoot(&kick, false, side);
    let sound = if h.spec.quiet { "fire_quiet" } else { "fire" };
    Some((slot, event(h.gun, sound)))
}

fn toward(value: &mut f64, on: bool, step: f64) {
    *value = if on {
        (*value + step).min(1.0)
    } else {
        (*value - step).max(0.0)
    };
}

pub fn on_hit(hit: &Hit) {
    let mut st = state();
    st.hit = Some((st.now, hit.clone()));
    st.hit_sound = true;
}

pub fn on_reload_phase(m: &ReloadPhase) {
    let mut st = state();
    let st = &mut *st;
    if m.phase == net::PHASE_DONE {
        if st.phase.as_ref().is_some_and(|p| p.off == m.off) {
            st.phase = None;
            // The other gun comes up again.
            let other = if m.off { &mut st.held } else { &mut st.off };
            if let Some(h) = other {
                h.drawn_at = st.now;
            }
        }
        return;
    }
    let lasts = f64::from(m.ticks) * TICK;
    if let Some(h) = st.held.as_ref().filter(|_| !m.off) {
        let (spec, now, rng) = (&h.spec, st.now, &mut st.rng);
        let fallen = match m.phase {
            net::PHASE_OPEN => {
                st.dry = h.rounds == 0;
                litter::on_open(spec, h.rounds, now, lasts, rng)
            }
            net::PHASE_LOAD => {
                let clip = spec.reload.at_once(m.count.into());
                litter::on_load(spec, clip, now, lasts, rng)
            }
            _ => Vec::new(),
        };
        st.litter.extend(fallen);
    }
    st.phase = Some(Phase {
        off: m.off,
        phase: m.phase,
        count: m.count,
        began: st.now,
        lasts,
    });
}

/// How much closer things look: 1 at the hip.
fn zoom(st: &State) -> f64 {
    let full = st.held.as_ref().map_or(1.0, |h| h.spec.aim_zoom);
    1.0 + (full - 1.0) * ease(st.aim)
}

/// Divides the field of view and the mouse's speed.
pub fn current_zoom() -> f64 {
    let st = state();
    let gun = if st.aim == 0.0 { 1.0 } else { zoom(&st) };
    drop(st);
    gun * kit::zoom() * mounted::zoom()
}

pub fn hides_crosshair() -> bool {
    let st = state();
    // It has its own (`hud`).
    st.held.is_some() || kit::looks()
}

/// The name of the gun in hand, or of the special rounds in it.
fn held_words(host: &dyn ClientHost) -> Option<String> {
    let (id, load) = {
        let st = state();
        let spec = &st.held.as_ref()?.spec;
        (spec.id, spec.load)
    };
    if load != Load::Ball {
        return host.translate(&format!(
            "hud.{}{}",
            crate::ID,
            load.suffix().replace('_', ".")
        ));
    }
    host.translate(&format!("item.{}.{id}", crate::ID))
}

fn through_scope(st: &State) -> bool {
    let scope = |h: &Held| h.spec.overlay == Overlay::Scope;
    st.aim > IN_SCOPE && st.held.as_ref().is_some_and(scope)
}

/// An infrared scope in hand with its battery on the back: how much of the dark it lifts.
pub fn night() -> Option<f32> {
    let powered = kit::wears(BATTERY);
    let st = state();
    let night = powered && st.held.as_ref().is_some_and(|h| h.spec.night);
    night.then(|| if through_scope(&st) { 1.0 } else { 0.0 })
}

/// Aimed round a corner or over a wall, the eye goes with the barrel.
pub fn peek(host: &dyn ClientHost, event: &mut CameraPoseEvent<'_>) {
    let (peek, bend, on) = {
        let st = state();
        let Some(h) = st.held.as_ref() else { return };
        (h.spec.peek, h.spec.bend, ease(st.aim))
    };
    if on == 0.0 || (peek == [0.0; 2] && bend == 0.0) {
        return;
    }
    if host.camera_type() != CameraType::FirstPerson {
        return;
    }
    let from = *event.position;
    let to = |k: f64| ballistics::aside(from, f64::from(event.yaw), peek.map(|v| v * k));
    let Some(level) = host.local_player().and_then(|p| p.level(host)) else {
        return;
    };
    let clip = level.clip(host, from, to(1.2), ClipBlock::Collider, ClipFluid::None);
    if clip.is_none_or(|c| c.miss) {
        *event.position = to(on);
    }
    event.yaw += (bend * on) as f32;
}

struct View {
    sway: Sway,
    doing: Doing,
    spec: GunSpec,
    parts: Vec<&'static Attachment>,
    through_scope: bool,
    /// How far a bipod's legs are down.
    stands: f64,
    left_handed: bool,
    /// There is a gun in the other hand too, so that does not hold this one.
    alone: bool,
    /// Seconds since the last shot.
    since_shot: f64,
    rounds: u32,
    /// Empty, or it was when the reload began.
    dry: bool,
    litter: Vec<Flying>,
}

/// What is seen of the gun, or of the pistol in the other hand.
fn view(off: bool) -> Option<View> {
    let st = state();
    let h = if off { &st.off } else { &st.held }.as_ref()?;
    let paired = st.off.is_some();
    let mine = st.phase.as_ref().filter(|p| p.off == off);
    // While the other one is loaded, that takes both hands.
    let away = match &st.phase {
        Some(p) if p.off != off && paired => ((st.now - p.began) / 0.2).min(1.0),
        _ => 0.0,
    };
    let away = if away > 0.0
        && st
            .phase
            .as_ref()
            .is_some_and(|p| p.phase != net::PHASE_OPEN)
    {
        1.0
    } else {
        away
    };
    let since = st.now - h.last_shot;
    let doing = match mine {
        Some(p) => {
            let t = ((st.now - p.began) / p.lasts.max(TICK)).clamp(0.0, 1.0);
            match p.phase {
                net::PHASE_OPEN => Doing::Opening(t),
                net::PHASE_LOAD => Doing::Loading {
                    clip: h.spec.reload.at_once(p.count.into()),
                    t,
                },
                _ => Doing::Closing(t),
            }
        }
        None => {
            let t = since / (h.spec.bolt_ticks as f64 * TICK);
            if t < 1.0 {
                Doing::Bolting(t)
            } else {
                Doing::Nothing
            }
        }
    };
    let draw = h.spec.draw_ticks as f64 * TICK;
    let thrust = anim::thrust((st.now - h.last_stab) / (STAB_TICKS as f64 * TICK));
    let butt = h.spec.stab <= 0.0;
    let sway = Sway {
        aim: st.aim,
        kick: (-since / 0.07).exp(),
        sprint: st.sprint,
        work: 0.0,
        lowered: (1.0 - ((st.now - h.drawn_at) / draw).clamp(0.0, 1.0)).max(away),
        look: ((st.now - st.looked) / anim::LOOK).clamp(0.0, 1.0),
        looks: st.looks,
        stab: if butt { 0.0 } else { thrust },
        butt: if butt { thrust } else { 0.0 },
    };
    Some(View {
        sway,
        doing,
        spec: h.spec.clone(),
        parts: h.parts.clone(),
        through_scope: through_scope(&st),
        stands: ease(st.stands),
        left_handed: st.left_handed != off,
        alone: paired && mine.is_none(),
        since_shot: since,
        rounds: h.rounds,
        dry: if st.phase.is_some() {
            st.dry
        } else {
            h.rounds == 0
        },
        litter: if off {
            Vec::new()
        } else {
            st.litter.iter().filter_map(|l| l.at(st.now)).collect()
        },
    })
}

/// The lines under a gun's name when it is pointed at: its category, its numbers and what is on it.
/// An attachment says what it does.
pub fn tooltip(stack: &ItemStack, lines: &mut Vec<(Text, u32)>) {
    let line = |key: &str, colour: &str, values: &[f64]| {
        let round = |v: &f64| (v * 10.0).round() / 10.0;
        let values = values.iter().map(|v| Text::literal(round(v).to_string()));
        let key = format!("tooltip.{}.{key}", crate::ID);
        let mut text = Text::translate(key, values.collect());
        text.style.color = Some(colour.to_owned());
        (text, OWN_COLOUR)
    };
    let mut ours = Vec::new();
    if let Some((_, gun)) = items::fitted(stack) {
        ours.push(line(gun.category, "gold", &[]));
        // Where it comes from
        ours.push(line(gun.id, "dark_aqua", &[]));
        ours.push(match (gun.fires, gun.pellets) {
            (Fires::Rocket(r), _) => line("blast", "gray", &[r.damage, r.radius]),
            (_, 1) => line("damage", "gray", &[gun.damage]),
            (_, n) => line("pellets", "gray", &[gun.damage, n.into()]),
        });
        ours.push(line("range", "gray", &[gun.falloff_start, gun.range]));
        ours.push(if gun.once() {
            line("once", "gray", &[])
        } else {
            line("magazine", "gray", &[gun.magazine.into()])
        });
        if gun.fires == Fires::Flame {
            ours.push(line("needs_tank", "yellow", &[]));
        }
        if gun.automatic {
            ours.push(line("rate", "gray", &[1200.0 / gun.bolt_ticks as f64]));
        }
        if gun.selects {
            ours.push(line("selects", "gray", &[]));
        }
        if gun.stab > 0.0 {
            ours.push(line("stab", "gray", &[gun.stab]));
        }
        if gun.quiet {
            ours.push(line("quiet", "gray", &[]));
        }
        if gun.heavy {
            ours.push(line("heavy", "yellow", &[]));
        }
        if gun.load != Load::Ball {
            ours.push(line(&format!("load{}", gun.load.suffix()), "yellow", &[]));
        }
        for part in items::attachments(stack) {
            let mut text = Text::translate(format!("item.{}.{}", crate::ID, part.id), Vec::new());
            text.style.color = Some("blue".to_owned());
            ours.push((text, OWN_COLOUR));
        }
    } else if let Some(part) = items::part(stack) {
        ours.push(line(part.spec.id, "gray", &[]));
    } else if let Some(id) = items::noted(stack) {
        ours.push(line(id, "gray", &[]));
        if let Some(Effect::Blast { damage, radius }) = items::grenade(stack).map(|g| g.effect) {
            ours.push(line("blast", "gray", &[damage, radius]));
        }
    }
    let after_name = lines.len().min(1);
    lines.splice(after_name..after_name, ours);
}

#[cfg(test)]
mod tests {
    use crate::attachments::ATTACHMENTS;
    use crate::weapons::GUNS;

    /// The game shows a key it has no words for as it is.
    #[test]
    fn every_tooltip_line_has_words() {
        let lang = include_str!("../../assets/trenchline/lang/en_us.json");
        let keys = GUNS.iter().map(|g| g.category);
        let keys = keys.chain(GUNS.iter().map(|g| g.id));
        let keys = keys.chain(ATTACHMENTS.iter().map(|a| a.id));
        let keys = keys.chain(crate::grenades::NOTED.iter().copied());
        for key in keys.chain([
            "blast",
            "damage",
            "pellets",
            "range",
            "magazine",
            "rate",
            "stab",
            "quiet",
            "heavy",
            "load_tracer",
            "load_piercing",
            "load_incendiary",
        ]) {
            let key = format!("\"tooltip.trenchline.{key}\"");
            assert!(lang.contains(&key), "{key}");
        }
    }
}
