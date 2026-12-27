//! Guns that stand on the ground, on the server: who is at them, where they point, what is in them
//! and where their shells land.
//!
//! A piece is a block. Its aim, its shell and its last shot are kept in its block entity, which the
//! game saves and sends to everyone near.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};

use mod_api::item::item_stack::ItemStack;
use mod_api::{
    BlockEntityPart, BlockEntityRenderBoundingBoxEvent, BlockEntitySubmitEvent,
    BlockEntityUpdateTagEvent, BlockEntityViewDistanceEvent, BlockKey, BlockPart,
    ChunkRequestTicket, ClientHost, ClipBlock, ClipFluid, Compound, EntityRef, Host,
    InteractionResult, LevelRandomHost, LevelRef, LivingRef, ParticleKey, ParticleOptions,
    PlayerRef, PreRemoveSideEffectsEvent, Registrar, ServerHost, SetPlacedByEvent, SoundSource,
    Tag, Text, TicketController, UseItemOnEvent, UseWithoutItemEvent,
};

use crate::engine::artillery::{self as rules, Class, Load, Piece, Shell};
use crate::engine::ballistics::{self, V3};
use crate::net::{self, Crew, Lay, WorkGun};
use crate::pieces::{PIECES, SHELLS};
use crate::server::put;
use crate::{ID, client, items, mounted, spotting, thrown};

/// How far from its middle a gunner can stand, in blocks.
const REACH: f64 = 4.0;
/// Shells slower than this are seen as things; the others only leave a trail.
const SEEN: f64 = 3.6;
/// Ticks in which the shell does not touch the gunner.
const CLEAR: i64 = 6;
/// How far a gunner sees what they aim at, in blocks, and the longest single look.
const SIGHT: f64 = 400.0;
const PIECE: f64 = 32.0;
/// The most chunks that wait for one shell, and the ticks it waits for them.
const MOST_HELD: usize = 40;
const WAITS: i64 = 100;
/// The gun is laid no farther off than this, in blocks.
const FARTHEST: i32 = 1000;
/// Ticks between two looks at how high the ground is where a gun is laid.
const SURVEY: i64 = 20;
/// The most shells in the air.
const MOST: usize = 64;

/// What a piece's block entity holds.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Saved {
    /// Where the barrel points: yaw and degrees above level.
    pub aim: [f64; 2],
    /// The shell in it, by its item's path. Empty for none.
    pub shell: String,
    /// The game time from which it can fire, and that of its last shot.
    pub ready: i64,
    pub fired: i64,
    /// What it was laid on by its coordinates. It follows the gunner's eyes otherwise.
    pub laid: Option<V3>,
    /// It throws its shells high, where it can also throw them flat.
    pub steep: bool,
    /// The rounds left in a belt, and how hot the gun was at its last shot, or too hot.
    pub rounds: u32,
    pub heat: f64,
    pub hot: bool,
}

impl Saved {
    pub fn read(c: &Compound) -> Self {
        let float = |key: &str| match c.get(&key.into()) {
            // The game keeps a float as its bits.
            Some(Tag::Float(bits)) => f32::from_bits(*bits),
            _ => 0.0,
        };
        let finite = |key: &str| Some(f64::from(float(key))).filter(|v| v.is_finite());
        let float = |key: &str| finite(key).unwrap_or(0.0);
        let long = |key: &str| match c.get(&key.into()) {
            Some(Tag::Long(v)) => *v,
            _ => 0,
        };
        let shell = match c.get(&"shell".into()) {
            Some(Tag::String(s)) => s.to_string_lossy().to_string(),
            _ => String::new(),
        };
        let double = |key: &str| match c.get(&key.into()) {
            Some(Tag::Double(bits)) => Some(f64::from_bits(*bits)).filter(|v| v.is_finite()),
            _ => None,
        };
        let on = |key: &str| matches!(c.get(&key.into()), Some(Tag::Byte(1)));
        let laid = || Some([double("laid_x")?, double("laid_y")?, double("laid_z")?]);
        Self {
            aim: [float("yaw"), float("up")],
            laid: laid().filter(|_| on("laid")),
            steep: on("steep"),
            rounds: match c.get(&"rounds".into()) {
                Some(Tag::Int(n)) => u32::try_from(*n).unwrap_or(0),
                _ => 0,
            },
            heat: float("heat").clamp(0.0, 1.0),
            hot: on("hot"),
            shell,
            ready: long("ready"),
            fired: long("fired"),
        }
    }

    fn write(&self) -> Compound {
        let [x, y, z] = self.laid.unwrap_or_default();
        let double = |v: f64| Tag::Double(v.to_bits());
        Compound::from([
            ("laid".into(), Tag::Byte(self.laid.is_some().into())),
            ("laid_x".into(), double(x)),
            ("laid_y".into(), double(y)),
            ("laid_z".into(), double(z)),
            ("steep".into(), Tag::Byte(self.steep.into())),
            ("rounds".into(), Tag::Int(self.rounds as i32)),
            ("heat".into(), Tag::Float((self.heat as f32).to_bits())),
            ("hot".into(), Tag::Byte(self.hot.into())),
            ("yaw".into(), Tag::Float((self.aim[0] as f32).to_bits())),
            ("up".into(), Tag::Float((self.aim[1] as f32).to_bits())),
            ("shell".into(), Tag::String(self.shell.as_str().into())),
            ("ready".into(), Tag::Long(self.ready)),
            ("fired".into(), Tag::Long(self.fired)),
        ])
    }

    pub fn load(&self) -> Option<&'static Shell> {
        SHELLS.iter().find(|s| s.id == self.shell)
    }
}

struct Gunner {
    level: LevelRef,
    pos: [i32; 3],
    /// What the gun was laid on moves: what it is, where it was last, and how it moves in a tick.
    follows: Option<(EntityRef, V3, V3)>,
    /// The land where the gun is laid is loaded, to see how high it is.
    survey: Option<ChunkRequestTicket>,
    /// The trigger is held.
    trigger: bool,
}

struct Flying {
    level: LevelRef,
    shell: &'static Shell,
    gunner: u128,
    at: V3,
    motion: V3,
    born: i64,
    /// What is seen of it, when it is slow enough.
    entity: Option<EntityRef>,
    whistled: bool,
    /// The land on its way that was not loaded, and the ticks it waited for it.
    held: Vec<ChunkRequestTicket>,
    waited: i64,
}

#[derive(Default)]
struct State {
    now: i64,
    gunners: HashMap<u128, Gunner>,
    flying: Vec<Flying>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

struct Keys {
    /// In the orders of `PIECES` and `SHELLS`.
    pieces: Vec<BlockKey>,
    shells: Vec<mod_api::ItemKey>,
    flame: ParticleKey,
    puff: ParticleKey,
    smoke: ParticleKey,
    burst: ParticleKey,
    land: TicketController,
}

static KEYS: OnceLock<Keys> = OnceLock::new();

pub fn is_piece(block: BlockKey) -> bool {
    KEYS.get().is_some_and(|k| k.pieces.contains(&block))
}

pub fn shell_of(stack: &ItemStack) -> Option<&'static Shell> {
    let item = stack.item();
    let n = KEYS.get()?.shells.iter().position(|i| *i == item)?;
    SHELLS.get(n)
}

/// The piece that stands there, and what it holds.
pub fn standing(
    host: &dyn Host,
    level: LevelRef,
    pos: [i32; 3],
) -> Option<(&'static Piece, Saved)> {
    let block = level.block(host, pos)?;
    let n = KEYS.get()?.pieces.iter().position(|b| *b == block)?;
    let data = host.block_entity(level, pos)?.data(host)?;
    Some((PIECES.get(n)?, Saved::read(&data)))
}

pub fn save(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], saved: &Saved) -> bool {
    let Some(entity) = host.block_entity(level, pos) else {
        return false;
    };
    match entity.merge_data(host, saved.write()) {
        Ok(_) => true,
        Err(e) => {
            eprintln!("trenchline: a gun could not be changed: {e:?}");
            false
        }
    }
}

pub fn message(key: &str, with: Vec<Text>) -> Text {
    Text::translate(format!("message.{ID}.{key}"), with)
}

fn class_name(class: Class) -> Text {
    Text::translate(format!("class.{ID}.{}", class.name()), Vec::new())
}

fn middle(pos: [i32; 3]) -> V3 {
    pos.map(|v| f64::from(v) + 0.5)
}

pub fn pivot(pos: [i32; 3], piece: &Piece) -> V3 {
    let [x, _, z] = middle(pos);
    [x, f64::from(pos[1]) + piece.height, z]
}

pub fn sound(
    host: &mut dyn ServerHost,
    level: LevelRef,
    name: &str,
    at: V3,
    volume: f32,
    pitch: f32,
) {
    level.play_sound(host, name, at, SoundSource::Players, volume, pitch);
}

pub fn smoke(host: &mut dyn ServerHost, level: LevelRef, at: V3, much: i32) {
    if let Some(k) = KEYS.get() {
        let kind = if much > 1 { k.puff } else { k.smoke };
        mounted::puff(host, level, kind, at, much);
    }
}

// ---------------------------------------------------------------- the block

struct Gun(&'static Piece);

#[mod_api::horizon_part]
impl BlockPart for Gun {
    /// It points where the one who placed it looks.
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let look = event.placer.and_then(|p| p.rotation(host));
        let yaw = look.map_or(0.0, |[yaw, _]| f64::from(yaw));
        let saved = Saved {
            aim: [rules::wrap(yaw), self.0.low.max(0.0)],
            ..Default::default()
        };
        save(host, event.level, event.pos, &saved);
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let stack = click.stack?;
        let shell = shell_of(stack).filter(|_| self.0.rapid.is_none())?;
        let player = host.player(click.player)?;
        let level = player.level(host)?;
        if !insert(host, player, level, click.pos, shell) {
            return Some(InteractionResult::Fail);
        }
        if player.is_creative(host) != Some(true) {
            let living = LivingRef::new(player.entity());
            let _ = living.set_hand_item(host, click.hand, stack.clone().shrink(1));
        }
        Some(InteractionResult::Success)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        man(host, player, event.click.pos);
        Some(InteractionResult::Success)
    }
}

/// What the game asks of a block entity by its type. It asks the rest by its block, of `Gun`: a hook
/// in the wrong one of the two is never called.
struct Holds;

#[mod_api::horizon_part]
impl BlockPart for Holds {}

#[mod_api::horizon_part]
impl BlockEntityPart for Holds {
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        Some(event.entity.nbt.clone())
    }

    /// The shell in it is not lost with it.
    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        let saved = Saved::read(&event.entity.nbt);
        if saved.rounds > 0 {
            event.drops.extend(mounted::left(&saved));
            return;
        }
        let n = SHELLS.iter().position(|s| s.id == saved.shell);
        if let Some(item) = n.and_then(|n| KEYS.get()?.shells.get(n)) {
            event.drops.push(ItemStack::of(*item));
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Gun {
    fn block_entity_submit(&self, _: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let saved = Saved::read(&event.entity.nbt);
        client::guns::draw(event.draw, self.0, event.pos, &saved);
    }

    fn block_entity_render_bounding_box(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityRenderBoundingBoxEvent<'_>,
    ) {
        *event.bounds = [-3.5, -1.5, -3.5, 4.5, 4.5, 4.5];
    }

    fn block_entity_view_distance(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityViewDistanceEvent<'_>,
    ) {
        event.distance = event.distance.max(160.0);
    }
}

// ---------------------------------------------------------------- the gunner

fn tell(host: &mut dyn ServerHost, player: PlayerRef, line: Text) {
    let _ = player.action_bar(host, line);
}

fn send(host: &mut dyn ServerHost, player: PlayerRef, on: bool, pos: [i32; 3]) {
    if let Some(ch) = net::channels() {
        let _ = ch.crew.send(host, player, &Crew { on, at: pos.into() });
    }
}

/// The player takes hold of the gun, if nobody else has it.
fn man(host: &mut dyn ServerHost, player: PlayerRef, pos: [i32; 3]) {
    let Some(level) = player.level(host) else {
        return;
    };
    if player.is_spectator(host) == Some(true) || standing(host, level, pos).is_none() {
        return;
    }
    let taken = {
        let mut st = state();
        let mut others = st.gunners.iter().filter(|(id, _)| **id != player.uuid());
        let taken = others.any(|(_, g)| g.pos == pos && g.level == level);
        if !taken {
            let gunner = Gunner {
                level,
                pos,
                follows: None,
                survey: None,
                trigger: false,
            };
            st.gunners.insert(player.uuid(), gunner);
        }
        taken
    };
    if taken {
        return tell(host, player, message("gun_taken", Vec::new()));
    }
    send(host, player, true, pos);
}

/// Where the gun is that a player has hold of.
pub fn manned(player: PlayerRef) -> Option<(LevelRef, [i32; 3])> {
    let st = state();
    st.gunners.get(&player.uuid()).map(|g| (g.level, g.pos))
}

/// Whether the player can still work the gun there.
fn stays(host: &dyn ServerHost, player: PlayerRef, level: LevelRef, pos: [i32; 3]) -> bool {
    let entity = player.entity();
    let alive = LivingRef::new(entity).health(host).is_some_and(|h| h > 0.0);
    let near = entity.position(host).is_some_and(|at| {
        let m = middle(pos);
        (0..3).map(|i| (at[i] - m[i]).powi(2)).sum::<f64>() <= REACH * REACH
    });
    alive
        && near
        && player.level(host) == Some(level)
        && player.is_spectator(host) != Some(true)
        && entity.is_shift_key_down(host) != Some(true)
}

/// What one sees from `eye` in this direction, past the block at `but`: a point on the ground.
pub fn looked_at(
    host: &dyn Host,
    level: LevelRef,
    eye: V3,
    dir: V3,
    but: Option<[i32; 3]>,
) -> Option<V3> {
    let mut done = 0.0;
    while done < SIGHT {
        let from = ballistics::along(eye, dir, done);
        let to = ballistics::along(eye, dir, (done + PIECE).min(SIGHT));
        let clip = level.clip(host, from, to, ClipBlock::Collider, ClipFluid::None)?;
        if clip.miss {
            done += PIECE;
        } else if Some(clip.block) == but {
            let far = (0..3).map(|i| (clip.location[i] - eye[i]).powi(2));
            done = far.sum::<f64>().sqrt() + 1.0;
        } else {
            return Some(clip.location);
        }
    }
    None
}

/// Where a gun is to point to hit what is there, and whether it can.
pub fn aim_at(piece: &Piece, from: V3, to: V3, steep: bool) -> Option<([f64; 2], rules::Reach)> {
    let [yaw, far] = rules::bearing(from, to);
    // Right over the gun there is no way to point.
    if far < 1.5 {
        return None;
    }
    let lay = rules::lay(piece, far, to[1] - from[1]);
    let up = if steep {
        lay.ups.last()
    } else {
        lay.ups.first()
    };
    Some(([yaw, *up?], lay.reach))
}

/// How high the ground is there. None while the land is not loaded.
fn ground(host: &dyn ServerHost, level: LevelRef, x: f64, z: f64, near: f64) -> Option<f64> {
    let open = level.can_see_sky(host, [x as i32, near as i32 + 2, z as i32]);
    let top = if open == Some(false) && near < 128.0 && nether(host, level) {
        near + 8.0
    } else {
        319.0
    };
    let (from, to) = ([x, top, z], [x, -64.0, z]);
    let clip = level.clip(host, from, to, ClipBlock::Collider, ClipFluid::Any)?;
    (!clip.miss).then_some(clip.location[1])
}

/// Whether there is a roof over the whole land.
fn nether(host: &dyn ServerHost, level: LevelRef) -> bool {
    level.dimension().id(host).as_deref() == Some("minecraft:the_nether")
}

fn chunk_of(x: f64, z: f64) -> [i32; 2] {
    [x, z].map(|v| (v.floor() as i32).div_euclid(16))
}

/// Has the land at a place loaded, if it is not.
fn ask_land(host: &mut dyn ServerHost, level: LevelRef, at: V3) -> Option<ChunkRequestTicket> {
    let near = [at[0].floor() as i32, 64, at[2].floor() as i32];
    if level.is_loaded(host, near) {
        return None;
    }
    let land = KEYS.get()?.land;
    level.request_chunk(host, chunk_of(at[0], at[2]), land, true)
}

/// The gunner lays the gun on a place, on what the radar sees, or on nothing.
pub fn lay(host: &mut dyn ServerHost, player: PlayerRef, m: &Lay) {
    let Some((level, pos)) = manned(player).filter(|(l, p)| stays(host, player, *l, *p)) else {
        return;
    };
    let Some((piece, mut saved)) = standing(host, level, pos) else {
        return;
    };
    let from = pivot(pos, piece);
    let target = (m.who >= 0)
        .then(|| host.entity(m.who as u32))
        .flatten()
        .filter(|e| spotting::seen(host, level, from, *e));
    let at = target.and_then(|e| e.position(host));
    let far = (m.x - pos[0]).abs().max((m.z - pos[2]).abs());
    if at.is_none() && far > FARTHEST {
        return;
    }
    let mut survey = None;
    let at = at.unwrap_or_else(|| {
        let (x, z) = (f64::from(m.x) + 0.5, f64::from(m.z) + 0.5);
        survey = ask_land(host, level, [x, 0.0, z]);
        let y = ground(host, level, x, z, from[1]);
        [x, y.unwrap_or(f64::from(pos[1])), z]
    });
    let old = {
        let mut st = state();
        let Some(g) = st.gunners.get_mut(&player.uuid()) else {
            return;
        };
        g.follows = target.map(|e| (e, at, [0.0; 3]));
        std::mem::replace(&mut g.survey, survey)
    };
    if let Some(old) = old {
        old.release(host);
    }
    saved.laid = Some(at);
    save(host, level, pos, &saved);
}

/// The gun follows its gunner's eyes again.
fn unlay(host: &mut dyn ServerHost, player: u128, level: LevelRef, pos: [i32; 3]) {
    let old = {
        let mut st = state();
        let gunner = st.gunners.get_mut(&player);
        gunner.and_then(|g| {
            g.follows = None;
            g.survey.take()
        })
    };
    if let Some(old) = old {
        old.release(host);
    }
    if let Some((_, mut saved)) = standing(host, level, pos).filter(|(_, s)| s.laid.is_some()) {
        saved.laid = None;
        save(host, level, pos, &saved);
    }
}

fn let_go(host: &mut dyn ServerHost, id: u128, level: LevelRef, pos: [i32; 3]) {
    unlay(host, id, level, pos);
    state().gunners.remove(&id);
}

/// Where a gun must be laid now to hit what it was laid on, which may move.
fn laid_on(
    host: &mut dyn ServerHost,
    id: u128,
    level: LevelRef,
    piece: &Piece,
    from: V3,
    laid: V3,
    now: i64,
) -> V3 {
    let follows = state().gunners.get(&id).and_then(|g| g.follows);
    let Some((entity, last, moves)) = follows else {
        if now % SURVEY == 0
            && let Some(y) = ground(host, level, laid[0], laid[2], from[1])
        {
            return [laid[0], y, laid[2]];
        }
        return laid;
    };
    let lost = now % SURVEY == 0 && !spotting::seen(host, level, from, entity);
    let at = entity.position(host).filter(|_| !lost);
    let mut st = state();
    let Some(gunner) = st.gunners.get_mut(&id) else {
        return laid;
    };
    // Out of the radar's sight it stays on the last place.
    let Some(at) = at else {
        gunner.follows = None;
        return laid;
    };
    // Steps are not even: their mean says better where it goes.
    let moves: V3 = std::array::from_fn(|i| moves[i] * 0.85 + (at[i] - last[i]) * 0.15);
    gunner.follows = Some((entity, at, moves));
    let [_, far] = rules::bearing(from, at);
    let up = aim_at(piece, from, at, false).map_or(0.0, |([_, up], _)| up);
    let ticks = far / (piece.speed * up.to_radians().cos()).max(0.1);
    [at[0] + moves[0] * ticks, at[1], at[2] + moves[2] * ticks]
}

fn tick_gunners(host: &mut dyn ServerHost, now: i64) {
    let all: Vec<_> = {
        let st = state();
        let all = st.gunners.iter();
        all.map(|(id, g)| (*id, g.level, g.pos)).collect()
    };
    for (id, level, pos) in all {
        let Some(player) = host.player(id) else {
            let_go(host, id, level, pos);
            continue;
        };
        let gun = standing(host, level, pos).filter(|_| stays(host, player, level, pos));
        let Some((piece, mut saved)) = gun else {
            let_go(host, id, level, pos);
            send(host, player, false, pos);
            continue;
        };
        let e = player.entity();
        let (Some([yaw, pitch]), Some(eye)) = (e.rotation(host), e.eye_position(host)) else {
            continue;
        };
        let from = pivot(pos, piece);
        let old = saved.clone();
        let look = [f64::from(yaw), -f64::from(pitch)];
        if let Some(rapid) = &piece.rapid {
            let wanted = mounted::aim(host, level, player, pos, piece, rapid, look);
            saved.aim = rules::follow(piece, saved.aim, wanted);
            let trigger = state().gunners.get(&id).is_some_and(|g| g.trigger);
            if trigger {
                mounted::shoot(host, level, player, pos, piece, &mut saved);
            }
            if saved != old {
                save(host, level, pos, &saved);
            }
            continue;
        }
        let target = match saved.laid {
            Some(at) => {
                let at = laid_on(host, id, level, piece, from, at, now);
                saved.laid = Some(at);
                Some(at)
            }
            None => looked_at(host, level, eye, rules::way(look), Some(pos)),
        };
        let wanted = target.and_then(|to| aim_at(piece, from, to, saved.steep));
        let aim = rules::follow(piece, saved.aim, wanted.map_or(look, |(aim, _)| aim));
        if (0..2).any(|i| rules::wrap(aim[i] - saved.aim[i]).abs() > 0.01) {
            saved.aim = aim;
        }
        if saved != old {
            save(host, level, pos, &saved);
        }
    }
}

/// Whether someone else is at the gun, so that the player loads for them.
fn helped(player: PlayerRef, level: LevelRef, pos: [i32; 3]) -> bool {
    let st = state();
    let mut others = st.gunners.iter().filter(|(id, _)| **id != player.uuid());
    others.any(|(_, g)| g.pos == pos && g.level == level)
}

/// Puts a shell in. Says why when it does not go in.
fn insert(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    level: LevelRef,
    pos: [i32; 3],
    shell: &'static Shell,
) -> bool {
    let Some((piece, mut saved)) = standing(host, level, pos) else {
        return false;
    };
    if shell.class != piece.class || piece.rapid.is_some() {
        let line = message("gun_wrong", vec![class_name(piece.class)]);
        tell(host, player, line);
        return false;
    }
    if saved.load().is_some() {
        tell(host, player, message("gun_full", Vec::new()));
        return false;
    }
    let helped = helped(player, level, pos);
    let now = level.game_time(host).unwrap_or(0);
    saved.shell = shell.id.to_owned();
    saved.ready = now + rules::reload(piece, helped);
    if !save(host, level, pos, &saved) {
        return false;
    }
    let load = format!("{ID}:artillery.load");
    sound(host, level, &load, middle(pos), 1.0, 1.0);
    true
}

/// What the gunner does with the gun.
pub fn work(host: &mut dyn ServerHost, player: PlayerRef, m: &WorkGun) {
    let Some((level, pos)) = manned(player).filter(|(l, p)| stays(host, player, *l, *p)) else {
        return;
    };
    let rapid = standing(host, level, pos).filter(|(p, _)| p.rapid.is_some());
    if let Some((_, saved)) = rapid {
        let hold = m.what == net::GUN_HOLD;
        if let Some(g) = state().gunners.get_mut(&player.uuid()) {
            g.trigger = hold || g.trigger && m.what == net::GUN_LOAD;
        }
        // To fire an empty gun is to load it.
        if m.what == net::GUN_LOAD || hold && saved.rounds == 0 {
            let helped = helped(player, level, pos);
            mounted::load(host, player, level, pos, m.kind, helped);
        }
        return;
    }
    match m.what {
        net::GUN_FIRE => fire(host, player, level, pos, m.kind),
        net::GUN_LOAD => load(host, player, level, pos, m.kind),
        net::GUN_ARC => {
            if let Some((_, mut saved)) = standing(host, level, pos) {
                saved.steep = !saved.steep;
                save(host, level, pos, &saved);
            }
        }
        net::GUN_BY_EYE => unlay(host, player.uuid(), level, pos),
        _ => {}
    }
}

/// The gunner loads a shell carried: one of this kind first, by its place in `SHELLS`.
fn load(host: &mut dyn ServerHost, player: PlayerRef, level: LevelRef, pos: [i32; 3], kind: u8) {
    let Some((piece, _)) = standing(host, level, pos) else {
        return;
    };
    let wanted = SHELLS.get(usize::from(kind));
    let wanted = wanted.filter(|s| s.class == piece.class);
    // In creative the shells do not run out.
    if player.is_creative(host) == Some(true) {
        let first = SHELLS.iter().find(|s| s.class == piece.class);
        if let Some(shell) = wanted.or(first) {
            insert(host, player, level, pos, shell);
        }
        return;
    }
    let mut slots = player.inventory_slots(host).unwrap_or_default();
    slots.sort_by_key(|(_, s)| shell_of(s).map(|s| s.id) != wanted.map(|s| s.id));
    let found = slots
        .into_iter()
        .find_map(|(slot, s)| Some((slot, shell_of(&s).filter(|x| x.class == piece.class)?, s)));
    let Some((slot, shell, stack)) = found else {
        let line = message("gun_none", vec![class_name(piece.class)]);
        return tell(host, player, line);
    };
    if insert(host, player, level, pos, shell) {
        put(host, player, slot, stack.shrink(1));
    }
}

// ---------------------------------------------------------------- the shot

fn fire(host: &mut dyn ServerHost, player: PlayerRef, level: LevelRef, pos: [i32; 3], kind: u8) {
    let Some((piece, mut saved)) = standing(host, level, pos) else {
        return;
    };
    let from = pivot(pos, piece);
    let now = level.game_time(host).unwrap_or(0);
    // To fire an empty gun is to load it.
    if saved.load().is_none() {
        return load(host, player, level, pos, kind);
    }
    let ready = now >= saved.ready && state().flying.len() < MOST;
    let Some(shell) = saved.load().filter(|_| ready) else {
        return sound(host, level, &format!("{ID}:gun.dry_fire"), from, 0.8, 0.7);
    };
    saved.shell.clear();
    saved.fired = now;
    if !save(host, level, pos, &saved) {
        return;
    }
    let dir = rules::way(saved.aim);
    let muzzle = ballistics::along(from, dir, piece.muzzle);
    blaze(host, level, piece, muzzle, dir);

    let born = state().now;
    let mut flying = Flying {
        level,
        shell,
        gunner: player.uuid(),
        at: muzzle,
        motion: dir.map(|v| v * piece.speed),
        born,
        entity: None,
        whistled: false,
        held: Vec::new(),
        waited: 0,
    };
    // A wall right before the gun, nearer than the muzzle. The gun's own block is not in the way.
    let clear = ballistics::along(from, dir, piece.muzzle.min(1.0));
    let clip = level.clip(host, clear, muzzle, ClipBlock::Collider, ClipFluid::None);
    if let Some(hit) = clip.filter(|c| !c.miss) {
        return burst(host, &flying, hit.location, dir);
    }
    if piece.speed <= SEEN {
        let stack = items::path(shell.id).map(ItemStack::of);
        flying.entity = stack.and_then(|s| thrown::launch(host, level, &s, muzzle, flying.motion));
    }
    flying.held = path_land(host, level, muzzle, flying.motion);
    state().flying.push(flying);
}

/// Has the land on a shell's way loaded, as far as it is not.
fn path_land(
    host: &mut dyn ServerHost,
    level: LevelRef,
    from: V3,
    motion: V3,
) -> Vec<ChunkRequestTicket> {
    let way = rules::fly(from, motion, from[1] - 40.0, |_, _| None);
    let mut seen = Vec::new();
    let mut held = Vec::new();
    for at in way.points {
        let chunk = chunk_of(at[0], at[2]);
        if !seen.contains(&chunk) && held.len() < MOST_HELD {
            seen.push(chunk);
            held.extend(ask_land(host, level, at));
        }
    }
    held
}

/// A shell is no more.
fn gone(host: &mut dyn ServerHost, f: &Flying) {
    if let Some(e) = f.entity {
        e.discard(host);
    }
    for land in &f.held {
        land.release(host);
    }
}

/// Fire, smoke and thunder.
fn blaze(host: &mut dyn ServerHost, level: LevelRef, piece: &Piece, muzzle: V3, dir: V3) {
    let (much, volume) = match piece.class {
        Class::Small => (1, 7.0),
        Class::Field => (3, 10.0),
        Class::Mortar => (2, 6.0),
        Class::Heavy => (7, 16.0),
        Class::Belt | Class::Flak => (1, 6.0),
    };
    let name = format!("{ID}:artillery.fire_{}", piece.class.name());
    sound(host, level, &name, muzzle, volume, 1.0);
    let Some(k) = KEYS.get() else { return };
    let wide = 0.08 + 0.05 * f64::from(much);
    for i in 0..4 {
        let at = ballistics::along(muzzle, dir, 0.35 * f64::from(i));
        let flame = ParticleOptions::simple(k.flame);
        level.send_particles(host, &flame, None, at, [wide; 3], 0.04, 3 * much);
        let puff = ParticleOptions::simple(k.puff);
        level.send_particles(host, &puff, None, at, [wide * 2.0; 3], 0.02, 2 * much);
    }
    if piece.class != Class::Small {
        let burst = ParticleOptions::simple(k.burst);
        level.send_particles(host, &burst, None, muzzle, [wide; 3], 0.0, 1);
    }
}

fn tick_shells(host: &mut dyn ServerHost, now: i64) {
    let flying = std::mem::take(&mut state().flying);
    let mut still = Vec::new();
    for mut f in flying {
        let to: V3 = std::array::from_fn(|i| f.at[i] + f.motion[i]);
        let block = to.map(|v| v.floor() as i32);
        if now - f.born > rules::LOST + f.waited || to[1] < -80.0 {
            gone(host, &f);
            continue;
        }
        // Over the sky's end there is no land to be loaded.
        let high = block[1].clamp(-64, 319);
        if !f.level.is_loaded(host, [block[0], high, block[2]]) {
            if !f.held.is_empty() && f.waited < WAITS && block[1] < 320 {
                f.waited += 1;
            } else {
                f.at = to;
                f.motion = rules::fall(f.motion);
            }
            still.push(f);
            continue;
        }
        let clip = |from: V3, to: V3| {
            let c = f
                .level
                .clip(host, from, to, ClipBlock::Collider, ClipFluid::None);
            c.filter(|c| !c.miss).map(|c| c.location)
        };
        let mut end = clip(f.at, to);
        let gunner = host.player(f.gunner).map(|p| p.entity());
        let spare = gunner.filter(|_| now - f.born < CLEAR);
        let near = f
            .level
            .ray_trace_entities(host, f.at, end.unwrap_or(to), 0.3, spare);
        let body = near.unwrap_or_default().into_iter().find(|h| {
            Some(h.entity) != f.entity && LivingRef::new(h.entity).health(host).is_some()
        });
        if body.is_some() {
            end = body.map(|h| h.location);
        }
        let speed = f.motion.iter().map(|v| v * v).sum::<f64>().sqrt();
        let dir = f.motion.map(|v| v / speed.max(1e-9));
        // Shrapnel's fuse is cut to burst above what it was fired at.
        if let (None, Load::Shrapnel { .. }) = (end, f.shell.load)
            && now - f.born > 3
        {
            let ahead = ballistics::along(f.at, dir, speed + rules::BURSTS_BEFORE);
            if let Some(ground) = clip(f.at, ahead) {
                let far = (0..3).map(|i| (ground[i] - f.at[i]).powi(2)).sum::<f64>();
                let before = (far.sqrt() - rules::BURSTS_BEFORE).max(0.0);
                end = Some(ballistics::along(f.at, dir, before));
            }
        }
        if let Some(at) = end {
            // A little back, or it would burst inside what it hit.
            burst(host, &f, ballistics::along(at, dir, -0.3), dir);
            gone(host, &f);
            continue;
        }
        if let Some(k) = KEYS.get() {
            let smoke = ParticleOptions::simple(k.smoke);
            for part in [0.25, 0.75] {
                let at = ballistics::along(f.at, dir, speed * part);
                f.level
                    .send_particles(host, &smoke, None, at, [0.02; 3], 0.0, 1);
            }
        }
        f.at = to;
        f.motion = rules::fall(f.motion);
        if let Some(e) = f.entity {
            e.set_velocity(host, f.motion);
        }
        if !f.whistled && f.motion[1] < -0.6 {
            f.whistled = true;
            let whistle = "minecraft:entity.firework_rocket.launch";
            sound(host, f.level, whistle, f.at, 4.0, 0.5);
        }
        still.push(f);
    }
    state().flying.append(&mut still);
}

/// A shell from guns that are far away comes down out of the sky.
pub fn rain(
    host: &mut dyn ServerHost,
    level: LevelRef,
    shell: &str,
    from: V3,
    speed: f64,
    gunner: u128,
) {
    let Some(shell) = SHELLS.iter().find(|s| s.id == shell) else {
        return;
    };
    let whistle = "minecraft:entity.firework_rocket.launch";
    sound(host, level, whistle, from, 6.0, 0.5);
    let mut st = state();
    let born = st.now;
    st.flying.push(Flying {
        level,
        shell,
        gunner,
        at: from,
        motion: [0.0, -speed, 0.0],
        born,
        entity: None,
        whistled: true,
        held: Vec::new(),
        waited: 0,
    });
}

fn burst(host: &mut dyn ServerHost, f: &Flying, at: V3, dir: V3) {
    match f.shell.load {
        Load::Blast { damage, radius } => {
            thrown::blast(host, f.level, at, damage, radius, f.gunner);
        }
        Load::Cloud(kind) => thrown::let_out(host, f.level, kind, at, f.gunner),
        Load::Shrapnel { damage, reach } => {
            sound(
                host,
                f.level,
                "minecraft:entity.generic.explode",
                at,
                5.0,
                1.5,
            );
            if let Some(k) = KEYS.get() {
                let puff = ParticleOptions::simple(k.puff);
                f.level
                    .send_particles(host, &puff, None, at, [0.4; 3], 0.02, 10);
                let boom = ParticleOptions::simple(k.burst);
                f.level
                    .send_particles(host, &boom, None, at, [0.1; 3], 0.0, 1);
            }
            let (low, high) = (at.map(|v| v - reach), at.map(|v| v + reach));
            let near = f.level.entities_in(host, low, high);
            for entity in near.unwrap_or_default() {
                let alive = LivingRef::new(entity).health(host).is_some_and(|h| h > 0.0);
                let Some(eye) = entity.eye_position(host).filter(|_| alive) else {
                    continue;
                };
                let amount = rules::shrapnel(damage, reach, at, dir, eye);
                let open = f
                    .level
                    .clip(host, at, eye, ClipBlock::Collider, ClipFluid::None);
                if amount >= 0.5 && open.is_some_and(|c| c.miss) {
                    thrown::harm(host, entity, thrown::BLAST_DAMAGE, amount, f.gunner);
                }
            }
        }
    }
}

/// The shells in the air there: where they are and how they move.
pub fn in_the_air(level: LevelRef) -> Vec<(V3, V3)> {
    let st = state();
    let there = st.flying.iter().filter(|f| f.level == level);
    there.map(|f| (f.at, f.motion)).collect()
}

/// Once a tick.
pub fn tick(host: &mut dyn ServerHost) {
    let now = {
        let mut st = state();
        st.now += 1;
        st.now
    };
    tick_gunners(host, now);
    tick_shells(host, now);
}

pub fn stop() {
    let mut st = state();
    st.gunners.clear();
    st.flying.clear();
}

pub fn register(r: &mut dyn Registrar) {
    let ids: Vec<&str> = PIECES.iter().map(|p| p.id).collect();
    let kind = r.block_entity_type("artillery").blocks(&ids).build();
    if let Err(e) = r.block_entity_part(&kind, Holds) {
        eprintln!("trenchline: guns on the ground will not work: {e:?}");
    }
    let mut pieces = Vec::new();
    for piece in PIECES {
        let block = r.block_key(&format!("{ID}:{}", piece.id));
        r.block_part(block, Gun(piece));
        r.block_entity_part_on_block(block, Gun(piece));
        pieces.push(block);
    }
    let shells = SHELLS.iter().map(|s| r.item_key(&format!("{ID}:{}", s.id)));
    let shells = shells.collect();
    let _ = KEYS.set(Keys {
        pieces,
        shells,
        flame: r.particle_key("minecraft:flame"),
        puff: r.particle_key("minecraft:campfire_cosy_smoke"),
        smoke: r.particle_key("minecraft:smoke"),
        burst: r.particle_key("minecraft:explosion"),
        land: r.register_ticket_controller("shells", false),
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The game's code for each hook says whether it asks by type or by block. A hook in the wrong
    /// part would never be called, and nothing would say so.
    #[test]
    fn each_hook_is_in_the_part_that_is_asked() {
        let code = include_str!("artillery.rs");
        let part = |name: &str| {
            let from = code
                .find(&format!("BlockEntityPart for {name} {{"))
                .unwrap();
            let end = code[from..].find("\n}\n").unwrap();
            &code[from..from + end]
        };
        for hook in ["block_entity_update_tag", "pre_remove_side_effects"] {
            assert!(part("Holds").contains(hook) && !part("Gun").contains(hook));
        }
        for hook in ["submit", "render_bounding_box", "view_distance"] {
            let hook = format!("block_entity_{hook}");
            assert!(part("Gun").contains(&hook) && !part("Holds").contains(&hook));
        }
    }

    #[test]
    fn a_gun_is_saved_and_read_back() {
        let saved = Saved {
            aim: [-90.5, 12.25],
            shell: "field_shell_he".into(),
            ready: 1 << 40,
            fired: 77,
            laid: Some([-300.5, 71.25, 1200.0]),
            steep: true,
            rounds: 120,
            heat: 0.5,
            hot: true,
        };
        assert_eq!(Saved::read(&saved.write()), saved);
        assert!(saved.load().is_some());
        // A block that was never aimed is empty and level.
        assert_eq!(Saved::read(&Compound::default()), Saved::default());
        assert!(Saved::default().load().is_none());
    }

    #[test]
    fn a_gun_laid_on_a_place_points_at_it() {
        for piece in PIECES {
            let from = [10.5, 70.0, -4.5];
            let ([yaw, up], _) = aim_at(piece, from, [10.5, 70.0, 95.5], false).unwrap();
            assert!(yaw.abs() < 1e-6 && (piece.low..=piece.high).contains(&up));
            assert!(aim_at(piece, from, [10.5, 10.0, -4.5], false).is_none());
        }
    }

    #[test]
    fn a_broken_number_does_not_reach_the_aim() {
        let bad = Compound::from([("yaw".into(), Tag::Float(f32::NAN.to_bits()))]);
        assert_eq!(Saved::read(&bad).aim, [0.0; 2]);
    }
}
