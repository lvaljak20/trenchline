//! The server's side. It holds the truth: whether a gun can fire, where the bullet goes, what it
//! does, and how rounds move from the inventory into the gun.

use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};

use mod_api::item::item_stack::ItemStack;
use mod_api::{
    ActiveEffect, AttributeModifier, AttributeOperation, BlockKey, ClipBlock, ClipFluid, EffectKey,
    EntityRef, Hand, Identifier, ItemKey, LevelRef, LivingRef, ModifierLifetime, ParticleKey,
    ParticleOptions, PlayerRef, Pose, Registrar, ServerHost, SoundSource,
};

use crate::engine::action::{Hands, Phase, Shot, Step};
use crate::engine::armour;
use crate::engine::ballistics::{self, Rng, Stance, V3};
use crate::engine::load::{Load, THROUGH, trace_of};
use crate::engine::spec::{Fires, GunSpec};
use crate::items::{self, Gun};
use crate::net::{self, Hit, Reload, ReloadPhase, Shoot, Streak};
use crate::vehicles::{self, Blow, Met};
use crate::{
    balloon, base, bench, downed, fire, kit, melee, night, pigeon, rockets, thrown, traps,
};

const DAMAGE_TYPE: &str = "trenchline:bullet";
const PIERCING_TYPE: &str = "trenchline:piercing_bullet";
/// Ticks that an incendiary round burns whom it hits.
const BURNS: i32 = 90;
/// The part of incendiary rounds that set alight what they hit, if it burns.
const CATCHES: f64 = 0.4;
/// How near a bullet must pass to be told of, and how far off a trace is seen.
const HEARD: f64 = 6.0;
const TRACE_SEEN: f64 = 160.0;
/// How far a lamp under the barrel shines, and the ticks between two looks at the lamps.
const LAMP_SHINES: f64 = 26.0;
const LAMP_LOOK: i64 = 2;
const SCALE: &str = "minecraft:scale";
/// What armour-piercing rounds go through, one block of it.
const WOODS: [&str; 9] = [
    "oak", "spruce", "birch", "jungle", "acacia", "dark_oak", "mangrove", "cherry", "pale_oak",
];
const THIN: [&str; 6] = ["planks", "leaves", "door", "trapdoor", "slab", "fence"];
/// A sound's volume over 1 is how many times 16 blocks it carries.
const SHOT_VOLUME: f32 = 6.0;
const QUIET_VOLUME: f32 = 0.8;
const HANDLING_VOLUME: f32 = 0.7;
/// How far a bayonet reaches from the eye, in blocks, and what a charge adds.
const STAB_REACH: f64 = 4.0;
const CHARGE: f64 = 1.5;
/// What a blow with the butt does with a pistol, a rifle and a heavy gun, how far it reaches, and
/// the ticks for which it stuns.
const BUTT: [f64; 3] = [3.0, 4.5, 6.0];
const BUTT_REACH: f64 = 3.2;
const BUTT_STUNS: i32 = 24;
/// The game's number for the slot of the other hand.
const OFF_SLOT: u32 = 40;
/// Blocks added around a target, as vanilla's projectiles have, to forgive a grazing miss.
const MARGIN: f64 = 0.1;
/// The level is searched in pieces this long, so a shot over unloaded land still hits what is near.
const PIECE: f64 = 32.0;

struct State {
    now: i64,
    players: HashMap<u128, Hands>,
    /// The other hands of those with a pistol in each.
    offs: HashMap<u128, Hands>,
    /// The bolt heard by others, some ticks after the shot.
    later: Vec<(i64, u128, String)>,
    /// Whose gun was empty when the last reload began.
    dry: HashSet<u128>,
    rng: Rng,
    /// Who lies on the ground.
    lying: HashSet<u128>,
    /// The light each lamp under a barrel shows.
    lamps: HashMap<u128, (LevelRef, Vec<[i32; 3]>)>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(|| {
    Mutex::new(State {
        now: 0,
        players: HashMap::new(),
        offs: HashMap::new(),
        later: Vec::new(),
        dry: HashSet::new(),
        rng: Rng::new(0x1907),
        lying: HashSet::new(),
        lamps: HashMap::new(),
    })
});

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

struct Particles {
    smoke: ParticleKey,
    block: ParticleKey,
    flame: ParticleKey,
    hot: ParticleKey,
    thin: Vec<BlockKey>,
}

static PARTICLES: OnceLock<Particles> = OnceLock::new();
/// What a wire cutter cuts.
static WIRES: OnceLock<Vec<BlockKey>> = OnceLock::new();
static NIGHT_VISION: OnceLock<EffectKey> = OnceLock::new();

/// The infrared scope's battery, worn on the back.
pub const BATTERY: &str = "night_battery";
const NIGHT_EVERY: u32 = 10;

/// Who holds an infrared scope and wears its battery can see in the dark. The client shows it only
/// through the scope (`client::night`).
pub fn light_night(host: &mut dyn ServerHost) {
    let now = state().now;
    let Some(&key) = NIGHT_VISION
        .get()
        .filter(|_| now % i64::from(NIGHT_EVERY) == 0)
    else {
        return;
    };
    for player in host.players().server_players() {
        if kit::wears(player.uuid(), BATTERY) && held(host, player).is_some_and(|h| h.spec.night) {
            let lit = ActiveEffect::new(key, NIGHT_EVERY as i32 * 2, 0, true, false, false);
            LivingRef::new(player.entity()).add_effect(host, &lit);
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    let wood = WOODS.iter().flat_map(|w| THIN.map(|t| format!("{w}_{t}")));
    let thin = wood.chain(["glass", "glass_pane", "hay_block"].map(str::to_owned));
    let thin = thin
        .map(|id| r.block_key(&format!("minecraft:{id}")))
        .collect();
    let wires =
        ["barbed_wire", "concertina_wire", "low_wire"].map(|w| format!("{}:{w}", crate::ID));
    let wires = wires.into_iter().chain(["minecraft:cobweb".to_owned()]);
    let _ = WIRES.set(wires.map(|id| r.block_key(&id)).collect());
    let _ = NIGHT_VISION.set(r.effect_key("minecraft:night_vision"));
    let _ = PARTICLES.set(Particles {
        thin,
        flame: r.particle_key("minecraft:flame"),
        hot: r.particle_key("minecraft:large_smoke"),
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
    let out = player.is_spectator(host) == Some(true) || downed::is(player.uuid());
    if out || living.health(host)? <= 0.0 {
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

/// The pistol in the player's other hand, if there is one in each.
fn paired(host: &dyn ServerHost, player: PlayerRef) -> Option<Held> {
    let main = held(host, player)?;
    let stack = LivingRef::new(player.entity()).hand_item(host, Hand::Off)?;
    let (gun, mut spec) = items::fitted(&stack)?;
    if !main.spec.pairs() || !spec.pairs() {
        return None;
    }
    kit::handled(player.uuid(), &mut spec);
    Some(Held {
        slot: OFF_SLOT,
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
    let off = gun.is_some_and(|(slot, _)| slot == OFF_SLOT);
    let of = if off { &mut st.offs } else { &mut st.players };
    let hands = of.entry(player.uuid()).or_default();
    hands.hold(gun, st.now);
    act(hands, &mut st.rng, st.now)
}

pub fn draw(host: &mut dyn ServerHost, player: PlayerRef, slot: u8) {
    if let Some(h) = held(host, player)
        && h.slot == u32::from(slot)
    {
        with_hands(player, Some((h.slot, &h.spec)), |_, _, _| ());
        if let Some(off) = paired(host, player) {
            with_hands(player, Some((off.slot, &off.spec)), |_, _, _| ());
        }
    }
}

pub fn shoot(host: &mut dyn ServerHost, player: PlayerRef, shot: &Shoot) {
    if !shot.yaw.is_finite() || !(-90.0..=90.0).contains(&shot.pitch) {
        return;
    }
    let other = paired(host, player);
    // With both hands full nobody looks over the sights.
    let aiming = shot.aiming && other.is_none();
    let with = if shot.off { other } else { held(host, player) };
    let Some(Held {
        slot,
        mut stack,
        gun,
        spec,
    }) = with
    else {
        return;
    };
    if !shot.off && slot != u32::from(shot.slot) {
        return;
    }
    let spec = &spec;
    if spec.fires == Fires::Flame && !kit::wears(player.uuid(), rockets::TANK) {
        return;
    }
    let rounds = items::rounds(&stack, spec);
    let degrees = ballistics::spread(&spec.spread, stance(host, player.entity(), aiming));
    let (yaw, pitch) = (f64::from(shot.yaw) + spec.bend, f64::from(shot.pitch));
    let (dirs, heat) = with_hands(player, Some((slot, spec)), |hands, rng, now| {
        let fired = hands.shoot(spec, rounds, now) == Shot::Fired;
        let pellets = if fired { spec.pellets } else { 0 };
        let dirs = (0..pellets)
            .map(|_| ballistics::scatter(yaw, pitch, degrees, rng.unit(), rng.unit()))
            .collect::<Vec<_>>();
        (dirs, hands.heat(spec, now))
    });
    let Some(&first) = dirs.first() else { return };
    items::set_rounds(&mut stack, rounds - 1);
    // In creative it is there again.
    let creative = player.is_creative(host) == Some(true);
    if spec.once() && creative {
        items::set_rounds(&mut stack, 1);
    }
    let left = (!spec.once() || creative).then_some(stack);
    if !put(host, player, slot, left) {
        return;
    }

    let entity = player.entity();
    let (Some(level), Some(eye)) = (player.level(host), entity.eye_position(host)) else {
        return;
    };
    let eye = if aiming && spec.peek != [0.0; 2] {
        // What stands in the way keeps the barrel back.
        let to = |k: f64| ballistics::aside(eye, f64::from(shot.yaw), spec.peek.map(|v| v * k));
        match level.clip(host, eye, to(1.2), ClipBlock::Collider, ClipFluid::None) {
            Some(hit) if !hit.miss => eye,
            _ => to(1.0),
        }
    } else {
        eye
    };
    // The shooter has heard it already.
    let (sound, volume) = if spec.quiet {
        (event(gun, "fire_quiet"), QUIET_VOLUME)
    } else {
        let flame = spec.fires == Fires::Flame;
        (event(gun, "fire"), if flame { 1.5 } else { SHOT_VOLUME })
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
        // Fast fire must not hide its own target.
        let puffs = match spec.fires {
            Fires::Flame => 0,
            _ if spec.action.by_hand() => 3,
            _ => i32::from(thrown::random() < 0.4),
        };
        if puffs > 0 {
            level.send_particles(host, &smoke, None, muzzle, [0.02; 3], 0.01, puffs);
        }
        if heat >= 1.0 {
            let hot = ParticleOptions::simple(p.hot);
            level.send_particles(host, &hot, None, muzzle, [0.05; 3], 0.02, 14);
            play_near(host, player, "minecraft:block.fire.extinguish", None);
        }
    }
    if !spec.quiet && !spec.hides_flash && spec.fires != Fires::Flame {
        let power = match spec.category {
            "pistol" => 0.6,
            _ if spec.heavy || spec.pellets > 1 => 1.5,
            _ => 1.0,
        };
        night::flash(host, level, night::muzzle(eye, first), power, Some(player));
    }
    match &spec.fires {
        Fires::Bullets => bullets(host, level, player, spec, eye, dirs, true),
        Fires::Rocket(r) => rockets::launch(host, level, player, (r, spec.id), eye, first),
        Fires::Flame => rockets::flame(host, level, player, spec, eye, first),
    }
}

/// Bullets fly from here and hurt what they meet. `held`: from the gun in the player's hands.
pub fn bullets(
    host: &mut dyn ServerHost,
    level: LevelRef,
    player: PlayerRef,
    spec: &GunSpec,
    eye: V3,
    dirs: Vec<V3>,
    held: bool,
) {
    // All of a shot's pellets that meet one body hurt it once, together.
    let mut hurt: Vec<(EntityRef, f64, bool)> = Vec::new();
    let chips = if dirs.len() > 1 { 3 } else { 10 };
    let mut ends = Vec::new();
    // What came of those that met a vehicle: the worst of it, and where.
    let mut steel: Option<(V3, u8)> = None;
    for dir in dirs {
        let passed = match spec.load {
            _ if spec.heavy => 4,
            Load::Piercing => 2,
            _ => 1,
        };
        let (mut from, mut left, mut force) = (eye, spec.range, 1.0);
        let mut body = None;
        let mut last = ballistics::along(eye, dir, spec.range);
        for _ in 0..passed {
            let end = trace(host, level, player, from, dir, left, body);
            match end {
                End::Body { target, at, head } => {
                    last = at;
                    let amount = force * ballistics::damage(spec, distance(eye, at), head);
                    match hurt.iter_mut().find(|(e, ..)| *e == target) {
                        Some((_, sum, any_head)) => {
                            *sum += amount;
                            *any_head |= head;
                        }
                        None => hurt.push((target, amount, head)),
                    }
                    body = Some(target);
                    from = at;
                }
                End::Block { at, block } => {
                    last = at;
                    let power = force * ballistics::damage(spec, distance(eye, at), false);
                    base::shot(host, player, block, at, eye, power);
                    let state = level.block_state(host, block);
                    if let (Some(p), Some(state)) = (PARTICLES.get(), state) {
                        let dust = ParticleOptions::simple(p.block);
                        level.send_particles(host, &dust, Some(state), at, [0.05; 3], 0.1, chips);
                        if spec.load == Load::Incendiary {
                            let flame = ParticleOptions::simple(p.flame);
                            level.send_particles(host, &flame, None, at, [0.08; 3], 0.03, 8);
                            if thrown::random() < CATCHES {
                                let before = ballistics::along(at, dir, -0.2);
                                fire::spark(host, level, before.map(|v| v.floor() as i32));
                            }
                        }
                    }
                    let kind = level.block(host, block);
                    let thin = kind.zip(PARTICLES.get());
                    if !thin.is_some_and(|(b, p)| p.thin.contains(&b)) {
                        break;
                    }
                    // On from the block's far side.
                    from = ballistics::along(at, dir, ballistics::leaves(at, dir, block));
                }
                End::Hull(met) => {
                    last = met.at;
                    let far = distance(eye, met.at);
                    let blow = Blow {
                        kind: vehicles::BULLET,
                        harm: force * ballistics::damage(spec, far, false),
                        pierce: force * armour::bullet(spec, far),
                        by: player.uuid(),
                    };
                    let what = vehicles::strike(host, &met, dir, blow);
                    if steel.is_none_or(|(_, worst)| what > worst) {
                        steel = Some((met.at, what));
                    }
                    break;
                }
                End::Air => {
                    last = ballistics::along(from, dir, left);
                    break;
                }
            }
            left = spec.range - distance(eye, from);
            force *= THROUGH;
        }
        ends.push(last);
    }
    streaks(host, level, player, spec, eye, &ends, held);
    if let Some((at, what)) = steel {
        vehicles::answer(host, level, at, what, player.uuid());
    }
    for end in ends {
        pigeon::shot(host, level, eye, end);
        balloon::shot(host, level, eye, end, spec.load == Load::Incendiary);
        traps::shot(host, level, end, player.uuid());
    }
    let kind = match spec.load {
        _ if spec.heavy => PIERCING_TYPE,
        Load::Piercing => PIERCING_TYPE,
        _ => DAMAGE_TYPE,
    };
    for (target, amount, head) in hurt {
        wound(host, player, target, kind, amount, head);
        if spec.load == Load::Incendiary && target.fire_immune(host) == Some(false) {
            target.set_remaining_fire_ticks(host, BURNS);
        }
    }
}

/// Tells those a bullet passes of it, and those who can see its trace.
pub fn streaks(
    host: &mut dyn ServerHost,
    level: LevelRef,
    shooter: PlayerRef,
    spec: &GunSpec,
    eye: V3,
    ends: &[V3],
    held: bool,
) {
    // A shotgun's pellets fly together.
    let (Some(end), Some(ch)) = (ends.first(), net::channels()) else {
        return;
    };
    let far = distance(eye, *end);
    if far < 1.0 {
        return;
    }
    let dir: V3 = std::array::from_fn(|i| (end[i] - eye[i]) / far);
    let glows = spec.load == Load::Tracer;
    for other in level.online_players(host).unwrap_or_default() {
        let mine = other == shooter;
        let Some(at) = other.entity().eye_position(host) else {
            continue;
        };
        let near = ballistics::passes(eye, dir, far, at);
        if near > if glows { TRACE_SEEN } else { HEARD } || (mine && !glows) {
            continue;
        }
        let streak = Streak {
            x: eye[0],
            y: eye[1],
            z: eye[2],
            dx: dir[0] as f32,
            dy: dir[1] as f32,
            dz: dir[2] as f32,
            far: far as f32,
            glows,
            tint: trace_of(spec.country),
            mine: mine && held,
        };
        let _ = ch.streak.send(host, other, &streak);
    }
}

/// Turns the lever of the gun in hand: single shots or automatic.
pub fn lever(host: &mut dyn ServerHost, player: PlayerRef, slot: u8) {
    let Some(Held {
        slot: at,
        mut stack,
        spec,
        ..
    }) = held(host, player)
    else {
        return;
    };
    if at == u32::from(slot) && spec.selects {
        items::turn_lever(&mut stack);
        put(host, player, at, Some(stack));
    }
}

/// Unloads the gun and begins to load the next kind of round that the player has.
pub fn swap(host: &mut dyn ServerHost, player: PlayerRef, slot: u8) {
    let Some(Held {
        slot: at,
        mut stack,
        gun,
        spec,
    }) = held(host, player)
    else {
        return;
    };
    let free = with_hands(player, Some((at, &spec)), |hands, _, now| hands.free(now));
    if at != u32::from(slot) || !free {
        return;
    }
    let carries = |l: Load| {
        gun.rounds_of(l)
            .is_some_and(|item| ammo(host, player, item) > 0)
    };
    let Some(next) = spec.load.next(carries) else {
        return;
    };
    let rounds = items::rounds(&stack, &spec);
    items::set_load(&mut stack, next);
    if !put(host, player, at, Some(stack)) {
        return;
    }
    if player.is_creative(host) != Some(true)
        && let Some(item) = gun.rounds_of(spec.load)
    {
        bench::give(host, player, item, rounds, 64);
    }
    reload(host, player, &Reload { slot, start: true });
}

// ---------------------------------------------------------------- lying down

/// Whether they lie on the ground, or crawl.
pub fn lies(host: &dyn mod_api::Host, e: EntityRef) -> bool {
    e.pose(host) == Some("swimming") && e.is_in_water(host) == Some(false)
}

fn can_lie(host: &dyn ServerHost, player: PlayerRef) -> bool {
    let e = player.entity();
    let alive = LivingRef::new(e).health(host).is_some_and(|h| h > 0.0);
    alive
        && player.is_spectator(host) == Some(false)
        && e.is_in_water(host) == Some(false)
        && e.vehicle(host).is_none()
        && !matches!(e.pose(host), Some("sleeping" | "fall_flying"))
}

/// Whether one who lies can stand up here.
fn has_room(host: &dyn ServerHost, player: PlayerRef) -> bool {
    let (Some(level), Some([x, y, z])) = (player.level(host), player.entity().position(host))
    else {
        return true;
    };
    // As when crouching: the game lets one stoop where standing does not fit.
    let room = [x - 0.29, y + 0.1, z - 0.29, x + 0.29, y + 1.5, z + 0.29];
    level.has_collisions(host, room) != Some(true)
}

pub fn lie(host: &mut dyn ServerHost, player: PlayerRef, down: bool) {
    let id = player.uuid();
    if !down && downed::is(id) && can_lie(host, player) {
        return;
    }
    if down && can_lie(host, player) {
        if player.entity().set_pose(host, Pose::Swimming, true) {
            state().lying.insert(id);
            say_lies(host, player, true);
            smaller(host, player, true);
        }
    } else if (!can_lie(host, player) || has_room(host, player)) && state().lying.remove(&id) {
        player.entity().set_pose(host, Pose::Standing, false);
        say_lies(host, player, false);
        smaller(host, player, false);
    }
}

/// A client asks for its player's size again only when their scale changes. This is too little to be
/// seen.
fn smaller(host: &mut dyn ServerHost, player: PlayerRef, on: bool) {
    let Ok(id) = Identifier::parse(&format!("{}:lies", crate::ID)) else {
        return;
    };
    let living = LivingRef::new(player.entity());
    if on {
        let by = AttributeModifier::new(id, -0.001, AttributeOperation::AddValue);
        living.replace_attribute_modifier(host, SCALE, by, ModifierLifetime::Transient);
    } else {
        living.remove_attribute_modifier(host, SCALE, &id);
    }
}

fn say_lies(host: &mut dyn ServerHost, player: PlayerRef, down: bool) {
    let (Some(ch), Some(level)) = (net::channels(), player.level(host)) else {
        return;
    };
    let who = player.entity().id();
    for other in level.online_players(host).unwrap_or_default() {
        let _ = ch.lies.send(
            host,
            other,
            &net::Lies {
                who: who as i32,
                down,
                hurt: down && downed::is(player.uuid()),
            },
        );
    }
}

/// Tells the others in the world how the player holds a pistol, for how the arms are drawn.
pub fn aims(host: &mut dyn ServerHost, player: PlayerRef, hold: u8) {
    let (Some(ch), Some(level)) = (net::channels(), player.level(host)) else {
        return;
    };
    let who = player.entity().id() as i32;
    for other in level.online_players(host).unwrap_or_default() {
        if other.uuid() != player.uuid() {
            let _ = ch.aims.send(host, other, &net::Aims { who, hold });
        }
    }
}

fn tick_lying(host: &mut dyn ServerHost) {
    let all: Vec<u128> = state().lying.iter().copied().collect();
    for id in all {
        match host.player(id) {
            Some(player) if can_lie(host, player) => {
                // For those who came near since.
                if state().now % 40 == 0 {
                    say_lies(host, player, true);
                }
            }
            Some(player) => lie(host, player, false),
            None => {
                state().lying.remove(&id);
            }
        }
    }
}

// ---------------------------------------------------------------- lamps

/// Lights what the lamps under the barrels point at. A lamp is dark while its owner sneaks.
fn tick_lamps(host: &mut dyn ServerHost) {
    let mut lit = HashMap::new();
    for player in host.players().server_players() {
        let on = held(host, player).is_some_and(|h| h.spec.lamp);
        let e = player.entity();
        if !on || e.is_crouching(host) == Some(true) {
            continue;
        }
        if let (Some(level), Some(eye), Some([yaw, pitch])) =
            (player.level(host), e.eye_position(host), e.rotation(host))
        {
            let look = ballistics::look(f64::from(yaw), f64::from(pitch));
            let cells = base::beam(host, level, eye, look, LAMP_SHINES);
            lit.insert(player.uuid(), (level, cells));
        }
    }
    let old = std::mem::replace(&mut state().lamps, lit.clone());
    for (id, (level, cells)) in &old {
        if lit.get(id).is_none_or(|(l, _)| l != level) {
            thrown::shine(host, *level, cells.clone(), &[]);
        }
    }
    for (id, (level, cells)) in lit {
        let before = old.get(&id).filter(|(l, _)| *l == level);
        let before = before.map_or(Vec::new(), |(_, c)| c.clone());
        if before != cells {
            thrown::shine(host, level, before, &cells);
        }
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
    mark(host, player, head, kill);
}

/// The mark at the crosshair of one who hit something.
pub fn mark(host: &mut dyn ServerHost, player: PlayerRef, head: bool, kill: bool) {
    if let Some(ch) = net::channels() {
        let _ = ch.hit.send(host, player, &Hit { head, kill });
    }
}

/// A thrust with the bayonet at what the player looks at, or a blow with the butt without one.
pub fn stab(host: &mut dyn ServerHost, player: PlayerRef, slot: u8) {
    let Some(h) = held(host, player) else { return };
    if h.slot != u32::from(slot) || h.spec.fires == Fires::Flame {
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
    if h.spec.cuts {
        let to = ballistics::along(eye, dir, STAB_REACH);
        let hit = level.clip(host, eye, to, ClipBlock::Outline, ClipFluid::None);
        if let Some(hit) = hit.filter(|h| !h.miss)
            && let Some(wires) = WIRES.get()
            && level
                .block(host, hit.block)
                .is_some_and(|b| wires.contains(&b))
        {
            let _ = level.destroy_block(host, hit.block, true, None, false);
            play_near(host, player, "minecraft:item.shears.snip", None);
            return;
        }
    }
    let charge = entity.is_sprinting(host) == Some(true);
    let butt = h.spec.stab <= 0.0;
    let (harm, reach) = match h.spec.category {
        _ if !butt => (h.spec.stab, STAB_REACH),
        "pistol" => (BUTT[0], BUTT_REACH),
        _ if h.spec.heavy => (BUTT[2], BUTT_REACH),
        _ => (BUTT[1], BUTT_REACH),
    };
    let amount = harm * if charge { CHARGE } else { 1.0 };
    let end = trace(host, level, player, eye, dir, reach, None);
    if let End::Hull(met) = end {
        let blow = Blow {
            kind: vehicles::BLOW,
            harm: amount,
            pierce: 0.0,
            by: player.uuid(),
        };
        vehicles::hit(host, level, &met, dir, blow);
    } else if let End::Body { target, .. } = end {
        wound(
            host,
            player,
            target,
            "minecraft:player_attack",
            amount,
            false,
        );
        if butt {
            melee::stun(host, target, BUTT_STUNS);
        }
    }
}

fn stance(host: &dyn ServerHost, e: EntityRef, aiming: bool) -> Stance {
    let v = e.velocity(host).unwrap_or_default();
    Stance {
        aiming: aiming && e.is_sprinting(host) != Some(true) && !crate::thrown::blinded(host, e),
        moving: v[0] * v[0] + v[2] * v[2] > 0.0025,
        airborne: e.on_ground(host) == Some(false) && e.vehicle(host).is_none(),
        crouching: e.is_crouching(host) == Some(true),
        lying: lies(host, e),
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
    /// A vehicle of another mod.
    Hull(Met),
}

/// Follows the bullet to the first block or living thing.
fn trace(
    host: &mut dyn ServerHost,
    level: LevelRef,
    shooter: PlayerRef,
    eye: V3,
    dir: V3,
    range: f64,
    through: Option<EntityRef>,
) -> End {
    let mount = shooter.entity().vehicle(host);
    let ours: Vec<EntityRef> = [Some(shooter.entity()), mount]
        .into_iter()
        .flatten()
        .collect();
    let mut done = 0.0;
    while done < range {
        let from = ballistics::along(eye, dir, done);
        done = (done + PIECE).min(range);
        let to = ballistics::along(eye, dir, done);
        let Some(clip) = level.clip(host, from, to, ClipBlock::Collider, ClipFluid::None) else {
            return End::Air; // unloaded land
        };
        let end = if clip.miss { to } else { clip.location };
        let hull = vehicles::met(host, level, from, end, &ours);
        let end = hull.map_or(end, |h| h.at);
        let hits = level
            .ray_trace_entities(host, from, end, MARGIN, Some(shooter.entity()))
            .unwrap_or_default();
        for hit in hits {
            let e = hit.entity;
            let alive = LivingRef::new(e).health(host).is_some_and(|h| h > 0.0);
            if !alive || Some(e) == mount || Some(e) == through {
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
        if let Some(met) = hull {
            return End::Hull(met);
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
    let Some(main) = held(host, player).filter(|h| h.slot == u32::from(ask.slot)) else {
        return;
    };
    let busy = with_hands(player, Some((main.slot, &main.spec)), |h, _, _| {
        h.reloading()
    });
    let began = load(host, player, main, ask.start);
    // One after the other.
    if (!began && !busy || !ask.start)
        && let Some(off) = paired(host, player)
    {
        load(host, player, off, ask.start);
    }
}

/// Begins or ends the reload of the gun in one hand. Whether it did.
fn load(host: &mut dyn ServerHost, player: PlayerRef, held: Held, start: bool) -> bool {
    let Held {
        slot,
        stack,
        gun,
        spec,
    } = held;
    if start && spec.fires == Fires::Flame && !kit::wears(player.uuid(), rockets::TANK) {
        let line = mod_api::Text::translate(format!("message.{}.no_tank", crate::ID), Vec::new());
        let _ = player.action_bar(host, line);
        return false;
    }
    let rounds = items::rounds(&stack, &spec);
    let available = if start {
        carried(host, player, gun, &spec)
    } else {
        0
    };
    let step = with_hands(player, Some((slot, &spec)), |hands, _, now| {
        if start {
            hands.start_reload(&spec, rounds, available, now)
        } else {
            hands.stop_reload(&spec, now)
        }
    });
    let Some(step) = step else { return false };
    if start && rounds == 0 {
        state().dry.insert(player.uuid());
    } else if start {
        state().dry.remove(&player.uuid());
    }
    tell(host, player, gun, &spec, (step, slot == OFF_SLOT));
    true
}

/// The rounds of the kind the gun is loaded with.
fn carried(host: &dyn ServerHost, player: PlayerRef, gun: &Gun, spec: &GunSpec) -> u32 {
    gun.rounds_of(spec.load)
        .map_or(0, |item| ammo(host, player, item))
}

/// How many of these the player carries. In creative they never run out.
pub fn ammo(host: &dyn ServerHost, player: PlayerRef, item: ItemKey) -> u32 {
    if player.is_creative(host) == Some(true) {
        return u32::MAX;
    }
    let slots = player.inventory_slots(host).unwrap_or_default();
    let ours = slots.iter().filter(|(_, s)| s.item() == item);
    ours.map(|(_, s)| s.count()).sum()
}

pub fn take_ammo(host: &mut dyn ServerHost, player: PlayerRef, item: ItemKey, mut count: u32) {
    if player.is_creative(host) == Some(true) {
        return;
    }
    for (slot, stack) in player.inventory_slots(host).unwrap_or_default() {
        if count == 0 {
            return;
        }
        if stack.item() == item {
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
        let main = st.players.iter().map(|(id, h)| (*id, h, false));
        let offs = st.offs.iter().map(|(id, h)| (*id, h, true));
        let reloading: Vec<(u128, bool)> = main
            .chain(offs)
            .filter(|(_, h, _)| h.reloading())
            .map(|(id, _, off)| (id, off))
            .collect();
        let due: Vec<_> = st.later.extract_if(.., |(at, ..)| *at <= now).collect();
        (reloading, due)
    };
    tick_lying(host);
    if state().now % LAMP_LOOK == 0 {
        tick_lamps(host);
    }
    for (_, id, sound) in due {
        if let Some(player) = host.player(id) {
            play_near(host, player, &sound, Some(player));
        }
    }
    for (id, off) in reloading {
        match host.player(id) {
            Some(player) => tick_reload(host, player, off),
            None => logged_out(id),
        }
    }
}

fn tick_reload(host: &mut dyn ServerHost, player: PlayerRef, off: bool) {
    let with = if off {
        paired(host, player)
    } else {
        held(host, player)
    };
    let Some(Held {
        slot,
        mut stack,
        gun,
        spec,
    }) = with
    else {
        if off {
            state().offs.remove(&player.uuid());
        } else {
            with_hands(player, None, |_, _, _| ());
        }
        return done(host, player, off);
    };
    let rounds = items::rounds(&stack, &spec);
    let available = carried(host, player, gun, &spec);
    let (steps, dropped) = with_hands(player, Some((slot, &spec)), |hands, _, now| {
        // Another gun was taken in hand since the last tick.
        let dropped = !hands.reloading();
        (hands.tick(&spec, rounds, available, now), dropped)
    });
    if dropped {
        return done(host, player, off);
    }
    let over = steps.contains(&Step::Finished);
    for step in steps {
        if let Step::Loaded(n) = step {
            items::set_rounds(&mut stack, rounds + n);
            let item = gun.rounds_of(spec.load);
            if put(host, player, slot, Some(stack.clone()))
                && let Some(item) = item
            {
                take_ammo(host, player, item, n);
            }
        }
        tell(host, player, gun, &spec, (step, off));
    }
    if over
        && !off
        && let Some(other) = paired(host, player)
    {
        load(host, player, other, true);
    }
}

fn done(host: &mut dyn ServerHost, player: PlayerRef, off: bool) {
    let end = ReloadPhase {
        phase: net::PHASE_DONE,
        count: 0,
        ticks: 0,
        off,
    };
    if let Some(ch) = net::channels() {
        let _ = ch.reload_phase.send(host, player, &end);
    }
}

/// Shows a step of the reload to the player and lets everyone near hear it.
fn tell(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    gun: &Gun,
    spec: &GunSpec,
    (step, off): (Step, bool),
) {
    let (phase, count, ticks, sound) = match step {
        Step::Loaded(_) => return,
        Step::Finished => return done(host, player, off),
        Step::Began(Phase::Open, t) => (net::PHASE_OPEN, 0, t, "bolt_open"),
        Step::Began(Phase::Load(n), t) if spec.reload.at_once(n) => (net::PHASE_LOAD, n, t, "clip"),
        Step::Began(Phase::Load(n), t) => (net::PHASE_LOAD, n, t, "round"),
        Step::Began(Phase::Close, t) => (net::PHASE_CLOSE, 0, t, "bolt_close"),
    };
    let message = ReloadPhase {
        phase,
        count: count as u8,
        ticks: ticks as u16,
        off,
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
    st.offs.remove(&player);
    st.dry.remove(&player);
    st.lying.remove(&player);
}

pub fn stop() {
    let mut st = state();
    st.lamps.clear();
    st.lying.clear();
}

/// The other player this one points at from near. Not for use during a player's own turn, when the
/// others cannot be read.
pub fn pointed_at(host: &dyn ServerHost, player: PlayerRef) -> Option<PlayerRef> {
    let (level, me) = (player.level(host)?, player.entity());
    let eye = me.eye_position(host)?;
    let [yaw, pitch] = me.rotation(host)?.map(f64::from);
    let look = ballistics::look(yaw, pitch);
    let mut all = host.players().server_players().into_iter();
    all.find(|p| {
        let e = p.entity();
        p.uuid() != player.uuid()
            && p.level(host) == Some(level)
            && e.position(host).is_some_and(|at| {
                ballistics::points_at(eye, look, at, e.pose(host) == Some("swimming"))
            })
    })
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
