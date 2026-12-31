//! What is known of the enemy: what a radar sees, and the targets that players mark for their guns.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};

use mod_api::{
    BlockEntityPart, BlockEntityRenderBoundingBoxEvent, BlockEntitySubmitEvent,
    BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent, BlockKey, BlockPart,
    ClientHost, ClipBlock, ClipFluid, EntityRef, Host, InteractionResult, LevelRef, LivingRef,
    MobCategory, PlayerRef, Registrar, ServerHost, UseWithoutItemEvent,
};

use crate::engine::ballistics::{self, V3};
use crate::net::{self, Blip, Known, Lay, Mark, MarkIt, WorkGun};
use crate::{ID, artillery, client, kit};

type Pos = [i32; 3];

pub const RADAR: &str = "radar";
/// How far a radar sees, in blocks, and how near to it a gun must stand to be told.
pub const SEES: f64 = 160.0;
const TELLS: f64 = 64.0;
/// What is this far over the ground flies.
const FLIES: f64 = 6.0;
/// Ticks between two looks of a radar, and between two looks at which radars there are.
const SWEEP: i64 = 10;
const LOOK: i64 = 20;
/// The most things that are told of.
const MOST: usize = 64;
/// Ticks that a mark is kept, and how many of one player.
const KEPT: i64 = 20 * 180;
const EACH: usize = 5;
/// Who marked what microphones found.
const BY_SOUND: &str = "Microphones";
/// How far a player may be from the radar they look at.
const AT_HAND: f64 = 6.0;

/// What a mark says of its target.
pub const MARKS: [&str; 3] = ["mark_enemy", "mark_attack", "mark_defend"];
/// A little beside a body through the glass still means that body, in blocks.
const BESIDE: f64 = 0.35;

pub const MOB: u8 = 0;
pub const PLAYER: u8 = 1;
pub const FRIEND: u8 = 2;
pub const FLYER: u8 = 3;
pub const SHELL: u8 = 4;

/// What a player's client asked. Messages come outside of the game's tick.
pub enum Ask {
    Work(WorkGun),
    Lay(Lay),
    Mark(MarkIt),
}

struct Marked {
    id: i32,
    kind: u8,
    /// The name of what is marked. None for a place.
    what: Option<String>,
    level: LevelRef,
    at: V3,
    who: Option<EntityRef>,
    by: u128,
    name: String,
    until: i64,
}

#[derive(Default)]
struct State {
    now: i64,
    /// The number of the last mark.
    last: i32,
    asks: Vec<(u128, Ask)>,
    /// Radars that the game ticks, since the last look. It does not say in which level.
    ticked: Vec<Pos>,
    radars: Vec<(LevelRef, Pos)>,
    /// What each radar saw last.
    seen: HashMap<(LevelRef, Pos), Vec<(EntityRef, V3)>>,
    blips: HashMap<(LevelRef, Pos), Vec<Blip>>,
    marks: Vec<Marked>,
    /// Who looks at the screen of which radar.
    watch: HashMap<u128, (LevelRef, Pos)>,
    /// What each player was told last.
    told: HashMap<u128, Known>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);
static BLOCK: OnceLock<BlockKey> = OnceLock::new();

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn asked(player: PlayerRef, ask: Ask) {
    let mut st = state();
    if st.asks.len() < 256 {
        st.asks.push((player.uuid(), ask));
    }
}

pub fn is_radar(block: BlockKey) -> bool {
    BLOCK.get() == Some(&block)
}

pub fn middle(pos: Pos) -> V3 {
    pos.map(|v| f64::from(v) + 0.5)
}

/// Who or what one looks at from `eye`: something alive that nothing hides, and the place.
pub fn looked_at(
    host: &dyn Host,
    level: LevelRef,
    me: EntityRef,
    eye: V3,
    look: V3,
) -> Option<(Option<EntityRef>, V3)> {
    let ground = artillery::looked_at(host, level, eye, look, None);
    let end = ground.unwrap_or_else(|| ballistics::along(eye, look, artillery::SIGHT));
    let alive = crossed(host, level, [eye, end], BESIDE, me).next();
    match alive {
        Some((_, e)) => Some((Some(e), e.position(host)?)),
        None => Some((None, ground?)),
    }
}

/// The living whose bodies lie on this line, the nearest first, and how far along it, 0 to 1. The
/// game's own ray is only for servers.
pub fn crossed(
    host: &dyn Host,
    level: LevelRef,
    [a, b]: [V3; 2],
    beside: f64,
    me: EntityRef,
) -> impl Iterator<Item = (f64, EntityRef)> {
    let low = std::array::from_fn(|i| a[i].min(b[i]) - beside);
    let high = std::array::from_fn(|i| a[i].max(b[i]) + beside);
    let near = level.entities_in(host, low, high).unwrap_or_default();
    let hit = |e: EntityRef| {
        if e == me || !lives(host, e) || e.is_invisible(host) == Some(true) {
            return None;
        }
        let [low, high] = e.bounding_box(host)?;
        let on = enters(a, b, low.map(|v| v - beside), high.map(|v| v + beside))?;
        Some((on, e))
    };
    let mut all: Vec<_> = near.into_iter().filter_map(hit).collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    all.into_iter()
}

/// Whether this is alive, and not an arrow or a boat. A player's own game is not told the health of
/// others, so that is no way to know.
fn lives(host: &dyn Host, e: EntityRef) -> bool {
    /// The game counts these among things.
    const TOO: [&str; 5] = [
        "player",
        "villager",
        "iron_golem",
        "snow_golem",
        "copper_golem",
    ];
    let Some(kind) = e.kind(host) else {
        return false;
    };
    let id = kind.id(host);
    let is = id
        .strip_prefix("minecraft:")
        .is_some_and(|id| TOO.contains(&id))
        || !matches!(kind.category(host), None | Some(MobCategory::Misc));
    is && e.is_alive(host) == Some(true)
}

/// How far along the line from `a` to `b`, 0 to 1, it enters this box.
fn enters(a: V3, b: V3, low: V3, high: V3) -> Option<f64> {
    let (mut from, mut to) = (0.0_f64, 1.0_f64);
    for i in 0..3 {
        let long = b[i] - a[i];
        if long.abs() < 1e-9 {
            if a[i] < low[i] || a[i] > high[i] {
                return None;
            }
            continue;
        }
        let (one, two) = ((low[i] - a[i]) / long, (high[i] - a[i]) / long);
        from = from.max(one.min(two));
        to = to.min(one.max(two));
    }
    (from <= to).then_some(from)
}

/// Where this mark is, and on whom, if the player's side has it.
pub fn marked(
    host: &dyn ServerHost,
    player: PlayerRef,
    id: i32,
) -> Option<(Option<EntityRef>, V3)> {
    let level = player.level(host)?;
    let (who, at, by) = {
        let st = state();
        let m = st.marks.iter().find(|m| m.id == id && m.level == level)?;
        (m.who, m.at, m.by)
    };
    let ours = by == player.uuid() || host.player(by).is_some_and(|o| same_side(host, player, o));
    let now = who.and_then(|e| e.position(host)).unwrap_or(at);
    ours.then_some((who, now))
}

fn apart(a: V3, b: V3) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt()
}

// ---------------------------------------------------------------- the block

struct Radar;

#[mod_api::horizon_part]
impl BlockPart for Radar {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        let mut st = state();
        st.watch.insert(player.uuid(), (level, event.click.pos));
        // Told at once, whatever was told before.
        st.told.remove(&player.uuid());
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Radar {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_submit(&self, _: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        client::guns::draw_radar(event.draw);
    }

    fn block_entity_render_bounding_box(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityRenderBoundingBoxEvent<'_>,
    ) {
        *event.bounds = [-1.5, 0.0, -1.5, 2.5, 4.0, 2.5];
    }
}

/// What the game asks of a block entity by its type.
struct Ticks;

#[mod_api::horizon_part]
impl BlockPart for Ticks {}

#[mod_api::horizon_part]
impl BlockEntityPart for Ticks {
    fn block_entity_tick(&self, _: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let mut st = state();
        if st.now % LOOK == LOOK - 1 {
            st.ticked.push(event.pos);
        }
    }
}

// ---------------------------------------------------------------- the radar

/// The radar that tells of what is around this place.
fn radar_near(level: LevelRef, at: V3) -> Option<Pos> {
    let st = state();
    let there = st.radars.iter().filter(|(l, _)| *l == level);
    let far = |p: &Pos| apart(middle(*p), at);
    there
        .map(|(_, p)| *p)
        .filter(|p| far(p) <= TELLS)
        .min_by(|a, b| far(a).total_cmp(&far(b)))
}

/// Whether a radar that tells the gun at `gun` sees this.
pub fn seen(host: &dyn ServerHost, level: LevelRef, gun: V3, who: EntityRef) -> bool {
    let radar = radar_near(level, gun).map(|r| (level, r));
    let by_radar = {
        let st = state();
        let seen = radar.and_then(|r| st.seen.get(&r));
        seen.is_some_and(|all| all.iter().any(|(e, _)| *e == who))
            || st.marks.iter().any(|m| m.who == Some(who))
    };
    by_radar && LivingRef::new(who).health(host).is_some_and(|h| h > 0.0)
}

fn player_of(host: &dyn ServerHost, level: LevelRef, e: EntityRef) -> Option<PlayerRef> {
    let all = level.online_players(host)?;
    all.into_iter().find(|p| p.entity() == e)
}

/// What kind of thing this is to a radar. None for what it does not show.
fn kind(host: &dyn ServerHost, level: LevelRef, e: EntityRef, at: V3) -> Option<u8> {
    LivingRef::new(e).health(host).filter(|h| *h > 0.0)?;
    let player = player_of(host, level, e);
    let block = at.map(|v| v.floor() as i32);
    // A roof hides from it.
    if level.can_see_sky(host, [block[0], block[1] + 1, block[2]]) != Some(true) {
        return None;
    }
    if let Some(player) = player {
        let hides = player.is_spectator(host) == Some(true) || e.is_invisible(host) == Some(true);
        return (!hides).then_some(PLAYER);
    }
    let category = e.kind(host).and_then(|k| k.category(host));
    if category != Some(MobCategory::Monster) {
        return None;
    }
    let below = [at[0], at[1] - FLIES, at[2]];
    let ground = level.clip(host, at, below, ClipBlock::Collider, ClipFluid::Any);
    let flies = ground.is_some_and(|c| c.miss);
    Some(if flies { FLYER } else { MOB })
}

fn sweep(host: &mut dyn ServerHost) {
    let radars = state().radars.clone();
    for radar in radars {
        let (level, pos) = radar;
        let from = middle(pos);
        let (low, high) = (
            [from[0] - SEES, -64.0, from[2] - SEES],
            [from[0] + SEES, 400.0, from[2] + SEES],
        );
        let before = state().seen.get(&radar).cloned().unwrap_or_default();
        let (mut seen, mut blips) = (Vec::new(), Vec::new());
        for e in level.entities_in(host, low, high).unwrap_or_default() {
            let Some(at) = e.position(host).filter(|p| apart(*p, from) <= SEES) else {
                continue;
            };
            let Some(kind) = kind(host, level, e, at) else {
                continue;
            };
            let was = before.iter().find(|(b, _)| *b == e).map_or(at, |b| b.1);
            let moved = |i: usize| ((at[i] - was[i]) / SWEEP as f64) as f32;
            blips.push(Blip {
                kind,
                who: e.id() as i32,
                x: at[0] as f32,
                y: at[1] as f32,
                z: at[2] as f32,
                vx: moved(0),
                vz: moved(2),
            });
            seen.push((e, at));
            if blips.len() >= MOST {
                break;
            }
        }
        for (at, motion) in artillery::in_the_air(level) {
            if apart(at, from) <= SEES && blips.len() < MOST * 2 {
                blips.push(Blip {
                    kind: SHELL,
                    who: -1,
                    x: at[0] as f32,
                    y: at[1] as f32,
                    z: at[2] as f32,
                    vx: motion[0] as f32,
                    vz: motion[2] as f32,
                });
            }
        }
        let mut st = state();
        st.seen.insert(radar, seen);
        st.blips.insert(radar, blips);
    }
}

/// Finds in which level each radar is that was ticked.
fn find_radars(host: &dyn ServerHost) {
    let ticked = std::mem::take(&mut state().ticked);
    let mut levels: Vec<LevelRef> = Vec::new();
    for player in host.players().server_players() {
        if let Some(level) = player.level(host).filter(|l| !levels.contains(l)) {
            levels.push(level);
        }
    }
    let mut radars = Vec::new();
    for pos in ticked {
        for level in &levels {
            let there = level.block(host, pos).is_some_and(is_radar);
            if there && !radars.contains(&(*level, pos)) {
                radars.push((*level, pos));
            }
        }
    }
    let mut st = state();
    st.seen.retain(|r, _| radars.contains(r));
    st.blips.retain(|r, _| radars.contains(r));
    st.radars = radars;
}

// ---------------------------------------------------------------- marks

/// Whether two are on the same side, as the radio has it.
pub fn same_side(host: &dyn ServerHost, a: PlayerRef, b: PlayerRef) -> bool {
    host.entity_team(a.entity()) == host.entity_team(b.entity())
}

/// Marks a target for everyone on the player's side.
fn mark(host: &mut dyn ServerHost, player: PlayerRef, m: &MarkIt) {
    let e = player.entity();
    if m.who == net::NO_MARKS {
        return state().marks.retain(|x| x.by != player.uuid());
    }
    let (Some(level), Some(eye)) = (player.level(host), e.eye_position(host)) else {
        return;
    };
    let (at, who) = if m.who >= 0 {
        let Some((there, radar)) = state().watch.get(&player.uuid()).copied() else {
            return;
        };
        let target = host.entity(m.who as u32);
        let target = target.filter(|t| there == level && seen(host, level, middle(radar), *t));
        let Some((t, at)) = target.and_then(|t| Some((t, t.position(host)?))) else {
            return;
        };
        (at, Some(t))
    } else {
        let looks = kit::holds(host, player, "binoculars");
        let Some([yaw, pitch]) = e.rotation(host).filter(|_| looks) else {
            return;
        };
        let look = ballistics::look(f64::from(yaw), f64::from(pitch));
        let Some((who, at)) = looked_at(host, level, e, eye, look) else {
            return;
        };
        (at, who)
    };
    let what = who.and_then(|e| e.name(host));
    let kind = m.kind.min(MARKS.len() as u8 - 1);
    let name = player.name(host).unwrap_or_default();
    let by = player.uuid();
    let mut st = state();
    let st = &mut *st;
    // The same thing again takes the mark off it.
    let same = |x: &Marked| x.who == who && x.by == by && x.kind == kind;
    let had = who.is_some() && st.marks.iter().any(same);
    if who.is_some() {
        st.marks.retain(|x| x.who != who);
    }
    if had {
        return;
    }
    while st.marks.iter().filter(|x| x.by == by).count() >= EACH {
        let oldest = st.marks.iter().position(|x| x.by == by);
        st.marks.remove(oldest.unwrap_or(0));
    }
    st.last += 1;
    st.marks.push(Marked {
        id: st.last,
        kind,
        what,
        level,
        at,
        who,
        by,
        name,
        until: st.now + KEPT,
    });
}

/// A gun that was found by its sound: a mark for everyone on this player's side. One near by is
/// only moved.
pub fn heard(by: u128, level: LevelRef, at: V3) {
    const NEAR: f64 = 16.0;
    let mut st = state();
    let until = st.now + KEPT;
    let same = |m: &&mut Marked| m.name == BY_SOUND && m.level == level && apart(m.at, at) < NEAR;
    if let Some(m) = st.marks.iter_mut().find(same) {
        (m.at, m.until, m.by) = (at, until, by);
        return;
    }
    st.last += 1;
    let id = st.last;
    st.marks.push(Marked {
        id,
        kind: 0,
        what: Some("Gun".into()),
        level,
        at,
        who: None,
        by,
        name: BY_SOUND.into(),
        until,
    });
}

/// Marks go with what they are on, for as long as it lives.
fn tick_marks(host: &dyn ServerHost, now: i64) {
    let all: Vec<_> = state().marks.iter().map(|m| (m.by, m.who, m.at)).collect();
    let moved: Vec<Option<V3>> = all
        .iter()
        .map(|(_, who, at)| match who {
            None => Some(*at),
            Some(e) => {
                let alive = LivingRef::new(*e).health(host).is_some_and(|h| h > 0.0);
                e.position(host).filter(|_| alive)
            }
        })
        .collect();
    let mut st = state();
    let mut moved = moved.into_iter();
    st.marks.retain_mut(|m| {
        let at = moved.next().flatten();
        m.at = at.unwrap_or(m.at);
        at.is_some() && m.until > now
    });
}

// ---------------------------------------------------------------- telling

/// The player looks at a radar's screen no longer.
pub fn watch(_: &mut dyn ServerHost, player: PlayerRef, on: bool) {
    if !on {
        state().watch.remove(&player.uuid());
    }
}

struct Told {
    by: u128,
    mark: Mark,
}

fn known(host: &dyn ServerHost, player: PlayerRef, level: LevelRef) -> Known {
    let watched = state().watch.get(&player.uuid()).copied();
    let at = player.entity().position(host).unwrap_or_default();
    let near = watched.filter(|(l, p)| *l == level && apart(middle(*p), at) <= AT_HAND);
    if watched.is_some() && near.is_none() {
        state().watch.remove(&player.uuid());
    }
    let gun = artillery::manned(player).map(|(_, pos)| middle(pos));
    let radar = near.map(|(_, p)| p);
    let radar = radar.or_else(|| radar_near(level, gun?));
    let (mut blips, marks) = {
        let st = state();
        let blips = radar.and_then(|r| st.blips.get(&(level, r)).cloned());
        let marks: Vec<_> = st
            .marks
            .iter()
            .filter(|m| m.level == level)
            .map(|m| Told {
                by: m.by,
                mark: Mark {
                    id: m.id,
                    kind: m.kind,
                    mine: m.by == player.uuid(),
                    name: m.what.clone().unwrap_or_default(),
                    who: m.who.map_or(-1, |e| e.id() as i32),
                    x: m.at[0] as f32,
                    y: m.at[1] as f32,
                    z: m.at[2] as f32,
                    by: m.name.clone(),
                },
            })
            .collect();
        (blips.unwrap_or_default(), marks)
    };
    for b in blips.iter_mut().filter(|b| b.kind == PLAYER) {
        let other = host.entity(b.who as u32);
        let other = other.and_then(|e| player_of(host, level, e));
        if other.is_some_and(|o| same_side(host, player, o)) {
            b.kind = FRIEND;
        }
    }
    let ours = marks.into_iter().filter(|m| {
        m.mark.mine
            || host
                .player(m.by)
                .is_some_and(|o| same_side(host, player, o))
    });
    Known {
        radar: radar.map(Into::into),
        marks: ours.map(|m| m.mark).collect(),
        blips,
    }
}

fn tell(host: &mut dyn ServerHost) {
    let Some(ch) = net::channels() else { return };
    for player in host.players().server_players() {
        let Some(level) = player.level(host) else {
            continue;
        };
        let known = known(host, player, level);
        let id = player.uuid();
        let old = state().told.get(&id).cloned();
        if old.clone().unwrap_or_default() == known && (old.is_some() || known.radar.is_none()) {
            continue;
        }
        let _ = ch.known.send(host, player, &known);
        state().told.insert(id, known);
    }
}

/// Once a tick.
pub fn tick(host: &mut dyn ServerHost) {
    let (now, asks) = {
        let mut st = state();
        st.now += 1;
        (st.now, std::mem::take(&mut st.asks))
    };
    for (id, ask) in asks {
        let Some(player) = host.player(id) else {
            continue;
        };
        match ask {
            Ask::Work(m) => artillery::work(host, player, &m),
            Ask::Lay(m) => artillery::lay(host, player, &m),
            Ask::Mark(m) => mark(host, player, &m),
        }
    }
    if now % LOOK == 0 {
        find_radars(host);
    }
    if now % SWEEP == 0 {
        sweep(host);
        tick_marks(host, now);
    }
    if now % SWEEP == 0 || now % SWEEP == SWEEP / 2 {
        tell(host);
    }
}

pub fn logged_out(player: u128) {
    let mut st = state();
    st.watch.remove(&player);
    st.told.remove(&player);
}

pub fn stop() {
    *state() = State::default();
}

pub fn register(r: &mut dyn Registrar) {
    let kind = r.block_entity_type(RADAR).blocks(&[RADAR]).build();
    if let Err(e) = r.block_entity_part(&kind, Ticks) {
        eprintln!("trenchline: radars will not work: {e:?}");
    }
    let block = r.block_key(&format!("{ID}:{RADAR}"));
    r.block_part(block, Radar);
    r.block_entity_part_on_block(block, Radar);
    let _ = BLOCK.set(block);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_meets_only_what_lies_on_it() {
        let (a, b) = ([0.0, 1.0, 0.0], [10.0, 1.0, 0.0]);
        let on = enters(a, b, [5.0, 0.0, -0.5], [6.0, 2.0, 0.5]);
        assert_eq!(on, Some(0.5));
        assert_eq!(enters(a, b, [5.0, 1.5, -0.5], [6.0, 2.0, 0.5]), None);
        assert_eq!(enters(a, b, [11.0, 0.0, -0.5], [12.0, 2.0, 0.5]), None);
        assert_eq!(enters(a, b, [-3.0, 0.0, -0.5], [-2.0, 2.0, 0.5]), None);
    }
}
