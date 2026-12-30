//! Guns that stand on the ground, on the client: their models, and the keys of who is at one.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard};

use mod_api::{
    BlockEntityDrawContext, ClientHost, DrawContext, Identifier, KeptModel, KeyRegistration,
    LevelRef, PartOverride, PartPose, Registrar, RenderLevelStageEvent, WorldDepth, WorldLine,
};

use super::hand::bake;
use super::keep::placed;
use crate::ID;
use crate::artillery::{self, Saved};
use crate::engine::artillery::{self as rules, Class, Flight, Load, Piece, Reach};
use crate::engine::ballistics::V3;
use crate::models::Model;
use crate::net::{self, Crew, WorkGun};
use crate::pieces::SHELLS;

const SPRITE: &str = "trenchline:entity/placed_materials";
/// The models' unit is a tenth of a block, and the game takes sixteenths.
const SCALE: f32 = 1.6;
const UNITS: f64 = 10.0;
/// Blocks the barrel goes back, for each block of its length.
const RECOIL: f64 = 0.28;
const MOST_RECOIL: f64 = 0.9;
/// The parts of a rocket launcher that are its rockets begin with this, and then have a number.
const ROCKET: &str = "load_";
/// Where the Stokes mortar's bipod holds the barrel and how long it is, as in
/// tools/models/artillery.py, in blocks.
const COLLAR: f64 = 0.86;
const LEG: f64 = 0.96;
/// Ticks in which a barrel gets two thirds of the way to where the server says it points.
const EASE: f64 = 1.2;

/// A gun's model, and the names and places of its parts.
pub struct Parts {
    model: KeptModel,
    parts: Vec<(&'static str, u32)>,
}

impl Parts {
    /// Draws it, each part as `pose` says. None hides it.
    fn draw(&self, draw: &mut dyn BlockEntityDrawContext, pose: impl Fn(&str) -> Option<PartPose>) {
        let moved = self.parts.iter().map(|(name, place)| {
            let pose = pose(name);
            PartOverride::new(*place, pose.unwrap_or(PartPose::ZERO), pose.is_some())
        });
        let moved: Vec<PartOverride> = moved.collect();
        draw.kept_model(self.model, &moved, SPRITE, 0xFFFFFF);
    }
}

/// A part turned up by so many degrees about its origin, then moved, in blocks.
fn tilted(up: f64, [x, y, z]: [f64; 3]) -> PartPose {
    let [x, y, z] = [x, y, z].map(|v| (v * UNITS) as f32);
    let mut pose = PartPose::ZERO.translated(x, y, z);
    pose.x_rot = up.to_radians() as f32;
    pose
}

struct Shown {
    aim: [f64; 2],
    at: f64,
    /// The last shot that is known, and when word of it came.
    fired: i64,
    heard: f64,
}

/// The gun that the player has hold of, as it was at the last tick.
#[derive(Clone)]
pub struct Manned {
    pub pos: [i32; 3],
    pub piece: &'static Piece,
    pub saved: Saved,
    pub level: LevelRef,
    /// Ticks until it can fire, and how many there were at first.
    wait: i64,
    whole: i64,
}

/// All that a shell's way depends on besides the land: the gun, where it points, what it is laid on
/// and, by eye, the gunner's eye and look.
#[derive(Clone, PartialEq)]
struct Laid {
    pos: [i32; 3],
    aim: [f64; 2],
    on: Option<V3>,
    steep: bool,
    eye: Option<(V3, [f32; 2])>,
}

/// Milliseconds after which the way is worked out again even so: the land may have changed.
const STALE: u64 = 250;

/// Where a shell fired now would come down, and where the gun is to point.
#[derive(Clone, Default)]
pub struct Path {
    pub flight: Flight,
    /// What the gunner wants to hit, and whether the gun can.
    pub wanted: Option<(V3, Reach)>,
}

impl Path {
    pub fn lands(&self) -> Option<V3> {
        self.flight.points.last().copied()
    }

    /// Whether the shell comes down where it is wanted.
    pub fn is_on(&self, wide: f64) -> bool {
        let near = |a: V3, b: V3| (a[0] - b[0]).hypot(a[2] - b[2]) < wide;
        let wanted = self.wanted.filter(|(_, reach)| *reach == Reach::Good);
        self.flight.ends
            && wanted
                .zip(self.lands())
                .is_some_and(|((w, _), l)| near(w, l))
    }
}

#[derive(Default)]
struct State {
    /// Where the gun is that the player has hold of.
    on: Option<[i32; 3]>,
    /// The player only loads it.
    loads: bool,
    /// What was asked since the last tick.
    acts: Vec<u8>,
    turns: i32,
    /// The shell to load, by its place in `SHELLS`, and how many of each are carried. None in
    /// creative.
    kind: usize,
    carried: Vec<Option<u32>>,
    ticks: u32,
    gun: Option<Manned>,
    path: Path,
    /// What that way was worked out from, and when.
    laid_from: Option<(Laid, u64)>,
    /// When the last shell comes down, by the game's clock in milliseconds.
    splash: Option<u64>,
    fired: i64,
    shown: HashMap<[i32; 3], Shown>,
}

const MAP_KEY: &str = "map";
const ARC_KEY: &str = "arc";
const EYE_KEY: &str = "by_eye";

/// The glow of the shell's way: when the gun can fire, when not, on its target and out of reach.
const READY: u32 = 0xFF_B347;
const COLD: u32 = 0xD8_D0C0;
const ON: u32 = 0x8C_E86A;
const OUT: u32 = 0xFF_5A4A;
/// The glow begins so far from the muzzle, in blocks.
const BEGINS: f64 = 0.6;

pub fn register(r: &mut dyn Registrar) {
    for (key, usual) in [(MAP_KEY, "m"), (ARC_KEY, "b"), (EYE_KEY, "j")] {
        let usual = format!("key.keyboard.{usual}");
        let label = format!("key.{ID}.{key}");
        r.register_key_mapping(KeyRegistration::new(key, &usual).label(&label));
    }
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn keep(host: &mut dyn ClientHost, m: &'static Model) -> Option<Parts> {
    let key = format!("{}:{}", crate::ID, m.name);
    let tree = bake(&m.parts);
    let places = m.parts.iter().map(|p| p.name.as_str());
    let parts = places.filter_map(|name| Some((name, tree.part_index(name)?)));
    let parts = parts.collect();
    let model = host
        .keep_model(&Identifier::parse(&key).ok()?, &tree)
        .ok()?;
    Some(Parts { model, parts })
}

pub fn on_crew(m: &Crew) {
    let mut st = state();
    st.on = m.on.then(|| m.at.into());
    st.loads = m.loads;
    st.gun = None;
    st.acts.clear();
    st.splash = None;
    drop(st);
    super::mounted::begin();
}

pub fn manned() -> bool {
    state().on.is_some()
}

/// The gun at hand, and where it would hit.
pub fn at_hand() -> Option<(Manned, Path)> {
    let st = state();
    Some((st.gun.clone()?, st.path.clone()))
}

pub fn press(fire: bool) {
    ask(if fire { net::GUN_FIRE } else { net::GUN_LOAD });
}

pub fn ask(act: u8) {
    let mut st = state();
    if st.acts.len() < 8 {
        st.acts.push(act);
    }
}

/// The wheel takes the next kind of shell.
pub fn turn(by: i32) {
    state().turns += by;
}

/// The gun at hand, if it is one that fires as long as the trigger is held.
pub fn rapid() -> Option<Manned> {
    state().gun.clone().filter(|g| g.piece.rapid.is_some())
}

/// The kinds of shell for this gun, by their places in `SHELLS`.
fn kinds(class: Class) -> impl Iterator<Item = usize> {
    (0..SHELLS.len()).filter(move |n| SHELLS[*n].class == class)
}

/// The next kind that is carried, `by` steps on.
fn next_kind(class: Class, now: usize, carried: &[Option<u32>], by: i32) -> usize {
    let has = |n: &usize| carried.get(*n).is_none_or(|c| *c != Some(0));
    let mut all: Vec<usize> = kinds(class).filter(has).collect();
    if all.is_empty() {
        all = kinds(class).collect();
    }
    let at = all.iter().position(|n| *n == now);
    let step = at.map_or(0, |i| (i as i32 + by).rem_euclid(all.len() as i32) as usize);
    all.get(step).copied().unwrap_or(now)
}

/// Once a tick.
pub fn tick(host: &mut dyn ClientHost) {
    let Some(player) = host.local_player() else {
        *state() = State::default(); // the world was left
        return;
    };
    let mut pressed = [MAP_KEY, ARC_KEY, EYE_KEY].map(|key| super::clicked(host, key));
    let Some(pos) = state().on else {
        return;
    };
    let level = player.level(host);
    let gun = level.and_then(|l| Some((l, artillery::standing(host, l, pos)?)));
    let Some((level, (piece, saved))) = gun else {
        state().gun = None;
        return;
    };
    let loads = state().loads;
    if loads && piece.rapid.is_some() {
        // The gunner chooses the rounds.
        let acts = {
            let mut st = state();
            st.gun = None;
            st.turns = 0;
            std::mem::take(&mut st.acts)
        };
        if let Some(ch) = net::channels().filter(|_| !acts.is_empty()) {
            let what = net::GUN_LOAD;
            let _ = ch.work_gun.send(host, &WorkGun { what, kind: 0 });
        }
        return;
    }
    if loads {
        pressed = [false; 3];
    }
    if piece.rapid.is_some() {
        let (by, acts) = {
            let mut st = state();
            st.gun = Some(Manned {
                pos,
                piece,
                saved,
                level,
                wait: 0,
                whole: 0,
            });
            let acts = std::mem::take(&mut st.acts);
            (std::mem::take(&mut st.turns), acts)
        };
        return super::mounted::tick(host, by, &acts);
    }
    if std::mem::take(&mut pressed[0]) {
        super::plot::ask_open(false);
    }
    let count = state().ticks % 8 == 0;
    let carried = count.then(|| {
        if player.is_creative(host) == Some(true) {
            return vec![None; SHELLS.len()];
        }
        let mut all = vec![Some(0); SHELLS.len()];
        for stack in player.inventory(host).unwrap_or_default() {
            let shell = artillery::shell_of(&stack);
            if let Some(n) = shell.and_then(|s| SHELLS.iter().position(|x| x.id == s.id)) {
                all[n] = all[n].map(|c| c + stack.count());
            }
        }
        // What lies in the crates beside the gun counts too.
        for (all, near) in all.iter_mut().zip(&saved.stock) {
            *all = all.map(|c| c + near);
        }
        all
    });
    let time = level.game_time(host).unwrap_or(0);
    let clock = host.millis();
    let (acts, kind) = {
        let mut st = state();
        let st = &mut *st;
        st.ticks = st.ticks.wrapping_add(1);
        if let Some(carried) = carried {
            st.carried = carried;
        }
        let by = std::mem::take(&mut st.turns);
        st.kind = next_kind(piece.class, st.kind, &st.carried, by);
        let wait = (saved.ready - time).max(0);
        let whole = st.gun.as_ref().map_or(0, |g| g.whole);
        let whole = if wait == 0 { 0 } else { whole.max(wait) };
        // It fired since the last tick.
        if st.gun.is_some() && saved.fired != st.fired && st.path.flight.ends {
            let ticks = st.path.flight.points.len() as u64;
            st.splash = Some(clock + ticks * 50);
        }
        st.fired = saved.fired;
        st.splash = st.splash.filter(|at| *at > clock);
        st.gun = Some(Manned {
            pos,
            piece,
            saved,
            level,
            wait,
            whole,
        });
        for (on, act) in [(pressed[1], net::GUN_ARC), (pressed[2], net::GUN_BY_EYE)] {
            if on {
                st.acts.push(act);
            }
        }
        (std::mem::take(&mut st.acts), st.kind as u8)
    };
    let Some(ch) = net::channels() else { return };
    for what in acts {
        let _ = ch.work_gun.send(host, &WorkGun { what, kind });
    }
}

// ---------------------------------------------------------------- the shell's way

/// Where the barrel is seen to point, or where it does while nobody looks at it: it is not drawn
/// then.
fn seen_aim(gun: &Manned) -> [f64; 2] {
    let st = state();
    let seen = st.shown.get(&gun.pos).map_or(gun.saved.aim, |s| s.aim);
    let off = rules::wrap(seen[0] - gun.saved.aim[0]).abs() + (seen[1] - gun.saved.aim[1]).abs();
    // The last hundredth of a degree is not worth waiting for.
    if (0.01..12.0).contains(&off) {
        seen
    } else {
        gun.saved.aim
    }
}

/// The way of a shell fired now, and what the gunner wants to hit. It takes a look at the land for
/// each tick of the flight, so it is kept for as long as nothing moves.
fn path(host: &dyn ClientHost, gun: &Manned) -> Option<Path> {
    let me = host.local_player()?.entity();
    let aim = seen_aim(gun);
    let eye = match gun.saved.laid {
        Some(_) => None,
        None => Some((me.eye_position(host)?, me.rotation(host)?)),
    };
    let from = Laid {
        pos: gun.pos,
        aim,
        on: gun.saved.laid,
        steep: gun.saved.steep,
        eye,
    };
    let now = host.millis();
    {
        let st = state();
        let kept = st.laid_from.as_ref();
        if kept.is_some_and(|(was, at)| *was == from && now.saturating_sub(*at) < STALE) {
            return Some(st.path.clone());
        }
    }
    let path = look_along(host, gun, aim, eye)?;
    let mut st = state();
    st.laid_from = Some((from, now));
    st.path = path.clone();
    Some(path)
}

fn look_along(
    host: &dyn ClientHost,
    gun: &Manned,
    aim: [f64; 2],
    eye: Option<(V3, [f32; 2])>,
) -> Option<Path> {
    let from = artillery::pivot(gun.pos, gun.piece);
    let wanted = match gun.saved.laid {
        Some(at) => Some(at),
        None => {
            let (eye, [yaw, pitch]) = eye?;
            let look = rules::way([f64::from(yaw), -f64::from(pitch)]);
            artillery::looked_at(host, gun.level, eye, look, Some(gun.pos))
        }
    };
    let steep = gun.saved.steep;
    let wanted = wanted.and_then(|to| Some((to, artillery::aim_at(gun.piece, from, to, steep)?.1)));
    let dir = rules::way(aim);
    let muzzle = crate::engine::ballistics::along(from, dir, gun.piece.muzzle);
    let floor = wanted.map_or(from[1], |(to, _)| to[1].min(from[1])) - 24.0;
    let flight = rules::fly(muzzle, dir.map(|v| v * gun.piece.speed), floor, |a, b| {
        let clip = gun.level.clip(
            host,
            a,
            b,
            mod_api::ClipBlock::Collider,
            mod_api::ClipFluid::None,
        )?;
        (!clip.miss).then_some(clip.location)
    });
    Some(Path { flight, wanted })
}

/// What the shell in the gun, or the one that comes next, does where it lands: how wide that is.
fn reach_of(saved: &Saved, kind: usize) -> f64 {
    let shell = saved.load().or(SHELLS.get(kind));
    match shell.map(|s| s.load) {
        Some(Load::Blast { radius, .. }) => radius,
        Some(Load::Shrapnel { reach, .. }) => reach * 0.55,
        Some(Load::Pierce { .. }) => 1.5,
        Some(Load::Star) => 16.0,
        _ => 5.0,
    }
}

/// A ring on the ground.
pub fn ring(lines: &mut Vec<WorldLine>, at: V3, wide: f64, colour: u32, width: f32) {
    const PARTS: u32 = 40;
    let point = |n: u32| {
        let a = f64::from(n) / f64::from(PARTS) * std::f64::consts::TAU;
        [at[0] + a.cos() * wide, at[1] + 0.12, at[2] + a.sin() * wide]
    };
    for n in 0..PARTS {
        lines.push(WorldLine::new(
            point(n),
            point(n + 1),
            colour,
            width,
            WorldDepth::Tested,
        ));
        let faint = colour & 0xFF_FFFF | ((colour >> 24) / 3) << 24;
        lines.push(WorldLine::new(
            point(n),
            point(n + 1),
            faint,
            width,
            WorldDepth::ThroughWalls,
        ));
    }
}

/// A glowing way through these points, seen from so far along it on.
pub fn trail(lines: &mut Vec<WorldLine>, points: &[V3], colour: u32, clock: f64, begins: f64) {
    let mut gone: f64 = 0.0;
    for pair in points.windows(2) {
        let long = (0..3)
            .map(|i| (pair[1][i] - pair[0][i]).powi(2))
            .sum::<f64>()
            .sqrt();
        // Light runs along it to where the shell goes.
        let steps = (long / (gone / 80.0).clamp(1.5, 4.5)).ceil().max(1.0) as u32;
        for n in 0..steps {
            let (a, b) = (
                f64::from(n) / f64::from(steps),
                f64::from(n + 1) / f64::from(steps),
            );
            let at = |t: f64| -> V3 {
                std::array::from_fn(|i| pair[0][i] + (pair[1][i] - pair[0][i]) * t)
            };
            let far = gone + long * (a + b) / 2.0;
            if far < begins {
                continue;
            }
            let wave = ((far / 14.0 - clock * 1.6) * std::f64::consts::TAU).cos() * 0.5 + 0.5;
            let light = 0.35 + 0.65 * wave.powi(3);
            let shade = |much: f64| ((much * light) as u32).min(255) << 24;
            let (from, to) = (at(a), at(b));
            lines.push(WorldLine::new(
                from,
                to,
                shade(90.0) | colour,
                6.0,
                WorldDepth::Tested,
            ));
            lines.push(WorldLine::new(
                from,
                to,
                shade(255.0) | colour,
                2.0,
                WorldDepth::Tested,
            ));
            lines.push(WorldLine::new(
                from,
                to,
                shade(50.0) | colour,
                2.0,
                WorldDepth::ThroughWalls,
            ));
        }
        gone += long;
    }
}

/// The glowing way of the shell, the ring where it comes down and what the gunner aims at.
pub fn draw_path(host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    let Some((gun, kind)) = ({
        let st = state();
        let gun = st.gun.clone().filter(|_| !st.loads);
        let gun = gun.filter(|g| g.piece.rapid.is_none());
        gun.map(|g| (g, st.kind))
    }) else {
        return;
    };
    let Some(path) = path(host, &gun) else { return };
    let wide = reach_of(&gun.saved, kind);
    let ready = gun.saved.load().is_some() && gun.wait == 0;
    let out = path.wanted.is_some_and(|(_, reach)| reach != Reach::Good);
    let colour = match () {
        () if out => OUT,
        () if path.is_on(1.6) => ON,
        () if ready => READY,
        () => COLD,
    };
    let mut lines = Vec::new();
    let clock = host.millis() as f64 / 1000.0;
    trail(&mut lines, &path.flight.points, colour, clock, BEGINS);
    if let Some(at) = path.lands().filter(|_| path.flight.ends) {
        let beat = 0.92 + 0.08 * (clock * 5.0).sin();
        ring(&mut lines, at, wide, 0xF0 << 24 | colour, 3.0);
        ring(&mut lines, at, 0.6 * beat, 0xF0 << 24 | colour, 3.0);
        // It is found from far away by the light over it.
        let top = [at[0], at[1] + 7.0, at[2]];
        for (width, light) in [(6.0, 0x40), (2.0, 0xC0)] {
            lines.push(WorldLine::new(
                at,
                top,
                light << 24 | colour,
                width,
                WorldDepth::ThroughWalls,
            ));
        }
    }
    // A cross on what is aimed at, as long as the barrel is on its way there.
    if let Some((at, _)) = path.wanted.filter(|_| !path.is_on(1.6)) {
        for [x, z] in [[0.7, 0.7], [0.7, -0.7]] {
            let y = at[1] + 0.12;
            let (a, b) = ([at[0] - x, y, at[2] - z], [at[0] + x, y, at[2] + z]);
            lines.push(WorldLine::new(
                a,
                b,
                0xE0FF_FFFF,
                2.5,
                WorldDepth::ThroughWalls,
            ));
        }
    }
    let _ = event.draw.lines(&lines);
}

// ---------------------------------------------------------------- the display

const WHITE: u32 = 0xFFFF_FFFF;
const NAME: u32 = 0xFFE8_DCC0;
const FAINT: u32 = 0xFFA8_A090;
const BRASS: u32 = 0xFFB8_9450;
const WIDE: f32 = 118.0;

/// A line of text that ends here. Returns how wide it is.
fn to_left(draw: &mut dyn DrawContext, text: &str, at: [f32; 2], colour: u32, scale: f32) -> f32 {
    let wide = draw.text_width(text) * scale;
    draw.text_scaled(text, [at[0] - wide, at[1]], colour, true, scale);
    wide
}

/// The keys that work a gun, in the corner over what is at `y`: each with a word's key.
pub fn hints(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    [right, mut y]: [f32; 2],
    all: Vec<(String, &str)>,
) {
    let small = super::hud::crisp(host, 0.5).max(0.5);
    for (key, what) in all.into_iter().rev() {
        y -= 12.0 * small + 1.0;
        let what = format!("hud.{ID}.{what}");
        let what = host.translate(&what).unwrap_or(what);
        let wide = to_left(draw, &what, [right, y], FAINT, small);
        to_left(draw, &key, [right - wide - 4.0, y], NAME, small);
    }
}

/// The gun at hand: what is in it, where it hits, and the keys that work it.
pub fn hud(host: &dyn ClientHost, draw: &mut dyn DrawContext) {
    if let Some(gun) = rapid() {
        return super::mounted::hud(host, draw, &gun);
    }
    let loads = state().loads;
    let (gun, path, kind, count, splash) = {
        let st = state();
        let Some(gun) = st.gun.clone() else { return };
        let count = st.carried.get(st.kind).copied().flatten();
        (gun, st.path.clone(), st.kind, count, st.splash)
    };
    let words = |key: &str| {
        let key = format!("hud.{ID}.{key}");
        host.translate(&key).unwrap_or(key)
    };
    let item = |id: &str| {
        host.translate(&format!("item.{ID}.{id}"))
            .unwrap_or_default()
    };
    let small = super::hud::crisp(host, 0.5).max(0.5);
    let [w, h] = draw.size();
    let (cx, cy) = ((w / 2.0).floor(), (h / 2.0).floor());

    // Under the crosshair: how far, and what is wrong.
    let from = artillery::pivot(gun.pos, gun.piece);
    let mut under = |line: &str, y: f32, colour: u32, scale: f32| {
        let wide = draw.text_width(line) * scale;
        draw.text_scaled(line, [cx - wide / 2.0, y], colour, true, scale);
    };
    if let Some((to, reach)) = path.wanted.filter(|_| !loads) {
        let [_, far] = rules::bearing(from, to);
        let colour = if path.is_on(1.6) {
            0xFF00_0000 | ON
        } else {
            WHITE
        };
        under(&format!("{far:.0} m"), cy + 12.0, colour, 1.0);
        let wrong = match reach {
            Reach::TooFar => Some("too_far"),
            Reach::TooNear => Some("too_near"),
            Reach::Good => None,
        };
        if let Some(key) = wrong {
            under(&words(key), cy + 23.0, 0xFF00_0000 | OUT, 1.0);
        }
    }
    if let Some(at) = splash {
        let left = at.saturating_sub(host.millis()) as f64 / 1000.0;
        under(
            &format!("{} {left:.1}", words("splash")),
            cy + 34.0,
            BRASS,
            1.0,
        );
    }

    // In the corner: the gun, its shell and the line that fills while it is loaded.
    let right = w - 7.0;
    let mut y = h - 7.0;
    let mut line = |text: &str, y: f32, colour: u32, scale: f32| {
        to_left(draw, text, [right, y], colour, scale)
    };
    let loaded = gun.saved.load();
    let (state_line, colour) = match loaded {
        Some(_) if gun.wait > 0 => (words("reloading"), BRASS),
        Some(_) => (words("gun_ready"), 0xFF00_0000 | ON),
        None if count == Some(0) => (words("no_shells"), 0xFF00_0000 | OUT),
        None => (words("gun_empty"), 0xFFFF_C24A),
    };
    let carried = count.map_or("∞".to_owned(), |n| n.to_string());
    let shell = SHELLS.get(kind).map(|s| item(s.id)).unwrap_or_default();
    // Which gun it is for is known here.
    let shell = shell.rsplit(": ").next().unwrap_or_default().to_owned();
    y -= 1.0;
    let bar = y;
    y -= 11.0;
    line(&format!("{shell}  ×{carried}"), y, NAME, 1.0);
    y -= 11.0;
    let state_line = if gun.piece.salvo > 1 {
        format!("{state_line}  {}/{}", gun.saved.rounds, gun.piece.salvo)
    } else {
        state_line
    };
    line(&state_line, y, colour, 1.0);
    y -= 7.0;
    let block = host.translate(&format!("block.{ID}.{}", gun.piece.id));
    let mut block = block.unwrap_or_default().to_uppercase();
    if loads {
        block = format!("{}  {block}", words("gun_loader").to_uppercase());
    }
    line(&block, y, FAINT, small);
    if let Some(at) = gun.saved.laid {
        y -= 11.0;
        let place = format!(
            "{} {:.0} {:.0}",
            words("laid"),
            at[0].floor(),
            at[2].floor()
        );
        line(&place, y, BRASS, 1.0);
    }
    // The keys, always in sight and out of the way.
    let key = |name: &str, usual: &str| super::hud::key_label(host, name, usual);
    let ours = |name: &str, usual: &str| super::hud::own_key(host, name, usual);
    let mut hints = vec![
        (key("key.attack", "LMB"), "gun_fire"),
        (key("key.use", "RMB"), "gun_load"),
        (words("wheel"), "gun_shell"),
        (ours(MAP_KEY, "M"), "gun_map"),
        (key("key.sneak", "Shift"), "gun_leave"),
    ];
    if gun.saved.laid.is_some() {
        hints.insert(4, (ours(EYE_KEY, "J"), "gun_by_eye"));
    }
    // A mortar only shoots high.
    if gun.piece.low < 40.0 && !loads {
        let to = if gun.saved.steep {
            "gun_flat"
        } else {
            "gun_high"
        };
        hints.insert(4, (ours(ARC_KEY, "B"), to));
    }
    if loads {
        hints.retain(|(_, what)| ["gun_load", "gun_shell", "gun_leave"].contains(what));
    }
    self::hints(host, draw, [right, y - 8.0], hints);
    let full = if gun.whole > 0 {
        1.0 - gun.wait as f32 / gun.whole as f32
    } else if loaded.is_some() {
        1.0
    } else {
        0.0
    };
    draw.fill([right - WIDE + 0.5, bar + 0.5, WIDE, 1.0], 0x5000_0000);
    draw.fill([right - WIDE, bar, WIDE, 1.0], 0x48FF_FFFF);
    let shade = if gun.wait > 0 {
        BRASS
    } else {
        0xFF00_0000 | ON
    };
    draw.fill([right - WIDE, bar, WIDE * full, 1.0], shade);
}

/// A radar's cabin, and its dish that turns.
pub fn draw_radar(draw: &mut dyn BlockEntityDrawContext) {
    let Some(parts) = placed(crate::spotting::RADAR) else {
        return;
    };
    let turn = (draw.animation_time() * super::plot::TURNS_A_TICK) as f32;
    draw.set_shade(false);
    draw.push();
    draw.translate([0.5, RADAR_HIGH, 0.5]);
    draw.scale([SCALE; 3]);
    parts.draw(draw, |name| {
        let mut pose = PartPose::ZERO;
        if name == "barrel" {
            pose.y_rot = -turn.to_radians();
        }
        Some(pose)
    });
    draw.pop();
    draw.set_shade(true);
}

/// How many ticks the fire at a muzzle is seen.
const FLASH: f64 = 1.0;

/// How high the radar's dish turns, as in tools/models/artillery.py, in blocks.
const RADAR_HIGH: f32 = 1.7;

/// Where the barrel of a gun in view is seen to point, and what gun it is.
pub fn seen(host: &dyn ClientHost, pos: [i32; 3]) -> Option<(&'static Piece, [f64; 2])> {
    let level = host.local_player()?.level(host)?;
    let (piece, saved) = artillery::standing(host, level, pos)?;
    let aim = state().shown.get(&pos).map(|s| s.aim);
    Some((piece, aim.unwrap_or(saved.aim)))
}

/// Where the barrel is seen to point: it glides to where the server last said.
/// Also how long ago, in ticks, word came of its last shot.
fn glide(pos: [i32; 3], saved: &Saved, now: f64) -> ([f64; 2], f64) {
    let aim = saved.aim;
    let mut st = state();
    if st.shown.len() > 256 {
        st.shown.retain(|_, s| (now - s.at).abs() < 200.0);
    }
    let s = st.shown.entry(pos).or_insert(Shown {
        aim,
        at: now,
        fired: saved.fired,
        heard: f64::NEG_INFINITY,
    });
    if s.fired != saved.fired {
        s.fired = saved.fired;
        s.heard = now;
    }
    let dt = now - s.at;
    // Not seen for a while, or the clock began anew
    if !(0.0..40.0).contains(&dt) {
        s.aim = aim;
    } else {
        let part = 1.0 - (-dt / EASE).exp();
        s.aim[0] = rules::wrap(s.aim[0] + rules::wrap(aim[0] - s.aim[0]) * part);
        s.aim[1] += (aim[1] - s.aim[1]) * part;
    }
    s.at = now;
    (s.aim, now - s.heard)
}

pub fn draw(draw: &mut dyn BlockEntityDrawContext, piece: &Piece, pos: [i32; 3], saved: &Saved) {
    let Some(parts) = placed(piece.id) else {
        return;
    };
    let ([yaw, up], heard) = glide(pos, saved, draw.animation_time());
    let age = (draw.game_time() - saved.fired) as f64 + f64::from(draw.partial());
    let back = if saved.fired == 0 {
        0.0
    } else {
        rules::recoil(age) * (RECOIL * piece.muzzle).min(MOST_RECOIL)
    };
    // A mortar without a cradle stands on its plate, which does not give.
    let back = if parts.parts.iter().any(|(n, _)| *n == "cradle") {
        back
    } else {
        back * 0.15
    };
    // A quick gun only shakes, and its fire is seen for a moment after each shot.
    let flashes = piece.rapid.is_some() && (0.0..FLASH).contains(&heard);
    let back = if piece.rapid.is_some() {
        if flashes {
            0.05 * (1.0 - heard / FLASH)
        } else {
            0.0
        }
    } else {
        back
    };
    draw.set_shade(false); // the light is in the texture
    draw.push();
    draw.translate([0.5, piece.height as f32, 0.5]);
    // The models point north, which is a yaw of 180.
    draw.rotate_about([0.0, 1.0, 0.0], (180.0 - yaw) as f32, [0.0; 3]);
    draw.scale([SCALE; 3]);
    let (sin, cos) = up.to_radians().sin_cos();
    parts.draw(draw, |name| match name {
        "flash" if !flashes => None,
        // Back is along the barrel.
        "barrel" | "flash" => Some(tilted(up, [0.0, -sin * back, cos * back])),
        "cradle" => Some(tilted(up, [0.0; 3])),
        // A rocket is on its rail until it is fired.
        name if name.starts_with(ROCKET) => {
            let n: Option<u32> = name[ROCKET.len()..].parse().ok();
            let left = n.is_some_and(|n| n < saved.rounds);
            left.then(|| tilted(up, [0.0; 3]))
        }
        "bipod" => {
            let (at, lean) = bipod(piece, up);
            Some(tilted(lean, at))
        }
        _ => Some(PartPose::ZERO),
    });
    draw.pop();
    draw.set_shade(true);
}

/// Where a mortar's bipod hangs from the barrel, and the degrees it leans forward to stand on the
/// ground.
fn bipod(piece: &Piece, up: f64) -> ([f64; 3], f64) {
    let (sin, cos) = up.to_radians().sin_cos();
    let high = COLLAR * sin + piece.height;
    let lean = (high / LEG).clamp(-1.0, 1.0).acos().to_degrees();
    ([0.0, COLLAR * sin, -COLLAR * cos], lean)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{self, PLACED};
    use crate::pieces::PIECES;

    #[test]
    fn every_piece_has_its_model() {
        for p in PIECES {
            let model = models::ALL
                .iter()
                .find(|m| m.name.strip_prefix(PLACED) == Some(p.id))
                .unwrap_or_else(|| panic!("{}", p.id));
            let part = |name: &str| model.parts.iter().find(|x| x.name == name);
            assert!(part("carriage").is_some() && part("barrel").is_some());
            let far = |k: usize, name: &str| {
                let faces = part(name).unwrap().faces.iter();
                let all = faces.flat_map(|f| f.corners).map(|c| f64::from(c[k]));
                all.fold(f64::INFINITY, f64::min) / 10.0
            };
            // The muzzle is where the shell comes out, and nothing is far below the ground.
            assert!((far(2, "barrel") + p.muzzle).abs() < 0.01, "{}", p.id);
            assert!(far(1, "carriage") > -p.height - 0.2, "{}", p.id);
        }
    }

    #[test]
    fn a_bipod_stands_on_the_ground_at_every_angle() {
        let p = PIECES.iter().find(|p| p.id == "stokes_mortar").unwrap();
        for up in [p.low, 60.0, p.high] {
            let (at, lean) = bipod(p, up);
            let foot = at[1] - LEG * lean.to_radians().cos();
            assert!((foot + p.height).abs() < 0.02, "{up} {foot}");
        }
    }

    #[test]
    fn the_wheel_goes_through_what_is_carried() {
        let all: Vec<usize> = kinds(Class::Field).collect();
        assert!(all.len() > 2);
        let mut carried = vec![Some(0); SHELLS.len()];
        carried[all[0]] = Some(3);
        carried[all[2]] = Some(1);
        assert_eq!(next_kind(Class::Field, all[0], &carried, 1), all[2]);
        assert_eq!(next_kind(Class::Field, all[2], &carried, 1), all[0]);
        assert_eq!(next_kind(Class::Field, all[0], &carried, -1), all[2]);
        // The last of a kind is gone, or it was another gun's.
        assert_eq!(next_kind(Class::Field, all[1], &carried, 0), all[0]);
        // Nothing is carried: any kind can be named.
        let none = vec![Some(0); SHELLS.len()];
        assert_eq!(next_kind(Class::Field, all[1], &none, 0), all[1]);
        let creative = vec![None; SHELLS.len()];
        assert_eq!(next_kind(Class::Field, all[0], &creative, 1), all[1]);
    }

    #[test]
    fn a_barrel_glides_the_short_way_round() {
        let pos = [1, 2, 3];
        let gun = |aim, fired| Saved {
            aim,
            fired,
            ..Default::default()
        };
        let (aim, heard) = glide(pos, &gun([179.0, 0.0], 5), 10.0);
        assert!(aim == [179.0, 0.0] && heard > 1e9);
        let ([yaw, up], heard) = glide(pos, &gun([-179.0, 10.0], 9), 11.0);
        assert_eq!(heard, 0.0);
        assert!(yaw > 179.0 || yaw < -179.0);
        assert!(up > 3.0 && up < 10.0);
    }
}
