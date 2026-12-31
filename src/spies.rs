//! Listening to the enemy and fooling them: a set that overhears radios and telephones, a machine
//! for codes, microphones that find guns by their sound, and a gun of wood.
//!
//! Each of these blocks belongs to the side of whoever placed it.

use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};

use mod_api::{
    BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent, BlockKey,
    BlockPart, Compound, Host, InteractionResult, LevelRef, LivingRef, MobCategory, ParticleKey,
    ParticleOptions, PlayerRef, Registrar, ScoreHolder, ServerHost, SetPlacedByEvent, SoundSource,
    Tag, TeamRef, Text, UseWithoutItemEvent,
};

use crate::engine::ballistics::V3;
use crate::engine::spies::{self as rules, BROKEN, CODES, Fix};
use crate::{ID, night, radio, spotting, thrown};

type Pos = [i32; 3];

/// Ticks between two looks at which of these blocks there are.
const LOOK: i64 = 20;
/// How far a listening set and a microphone hear, in blocks.
const OVERHEARS: f64 = 48.0;
const HEARS_GUNS: f64 = 256.0;
/// Who is this near to a listening set needs no radio to be told.
const AT_HAND: f64 = 8.0;
/// Ticks between two codes of one machine, and between two shots of a wooden gun.
const CODE_WAITS: i64 = 600;
const DUMMY_WAITS: i64 = 80;
/// Ticks in which one gun is told of only once.
const SAME_GUN: i64 = 200;
/// How far off monsters come to see what the noise is.
const LURES: f64 = 48.0;
const OWNER: &str = "owner";
const CODE: &str = "code";

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Microphone,
    Machine,
    Listening,
    Dummy,
}

const BLOCKS: [(&str, Kind); 4] = [
    ("microphone", Kind::Microphone),
    ("code_machine", Kind::Machine),
    ("listening_set", Kind::Listening),
    ("dummy_gun", Kind::Dummy),
];

struct Keys {
    /// In the order of `BLOCKS`.
    blocks: [BlockKey; 4],
    flame: ParticleKey,
    puff: ParticleKey,
}

static KEYS: OnceLock<Keys> = OnceLock::new();

#[derive(Clone)]
struct Post {
    kind: Kind,
    level: LevelRef,
    pos: Pos,
    /// The name of who placed it, whose team it follows.
    owner: String,
    code: i32,
}

#[derive(Default)]
struct State {
    now: i64,
    /// Those that the game ticks, since the last look. It does not say in which level.
    ticked: Vec<Pos>,
    posts: Vec<Post>,
    /// How many letters of a code each side knows.
    known: HashMap<(Option<TeamRef>, i32), u8>,
    /// When each machine got its code, and each wooden gun fired.
    used: HashMap<(LevelRef, Pos), i64>,
    /// Guns that were told of, and when.
    guns: Vec<(Option<TeamRef>, V3, i64)>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

fn kind(block: BlockKey) -> Option<Kind> {
    let n = KEYS.get()?.blocks.iter().position(|b| *b == block)?;
    Some(BLOCKS[n].1)
}

/// Whether the block does something when it is used.
pub fn is_used(block: BlockKey) -> bool {
    matches!(kind(block), Some(Kind::Machine | Kind::Dummy))
}

fn message(key: &str, with: Vec<Text>) -> Text {
    Text::translate(format!("message.{ID}.{key}"), with)
}

fn words(of: String) -> Text {
    Text::literal(of)
}

fn tell(host: &mut dyn ServerHost, player: PlayerRef, key: &str, with: Vec<Text>) {
    let _ = player.action_bar(host, message(key, with));
}

fn compass(d: [f64; 2]) -> Text {
    let way = format!("compass.{ID}.{}", radio::compass(d));
    Text::translate(way, Vec::new())
}

/// The side of whoever has this name, also when they are not here.
fn side(host: &dyn ServerHost, name: &str) -> Option<TeamRef> {
    host.team_of(&ScoreHolder::Name(name.into()))
}

fn owned(data: &Compound) -> (String, i32) {
    let owner = match data.get(&OWNER.into()) {
        Some(Tag::String(s)) => s.to_string().unwrap_or_default(),
        _ => String::new(),
    };
    match data.get(&CODE.into()) {
        Some(Tag::Int(code)) => (owner, *code),
        _ => (owner, 0),
    }
}

fn new_code() -> i32 {
    (thrown::random().abs().fract() * f64::from(CODES)) as i32
}

// ---------------------------------------------------------------- the blocks

struct Placed(Kind);

#[mod_api::horizon_part]
impl BlockPart for Placed {
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let players = event.level.online_players(host).unwrap_or_default();
        let by = players
            .into_iter()
            .find(|p| Some(p.entity()) == event.placer);
        let Some(name) = by.and_then(|p| p.name(host)) else {
            return;
        };
        let data = Compound::from([
            (OWNER.into(), Tag::String(name.as_str().into())),
            (CODE.into(), Tag::Int(new_code())),
        ]);
        if let Some(entity) = host.block_entity(event.level, event.pos) {
            let _ = entity.merge_data(host, data);
        }
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        let pos = event.click.pos;
        let (owner, code) = owned(&host.block_entity(level, pos)?.data(host)?);
        match self.0 {
            Kind::Machine => work(host, player, (level, pos), &owner, code),
            Kind::Dummy => {
                shoot(host, level, pos, &owner);
            }
            Kind::Microphone | Kind::Listening => return None,
        }
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Placed {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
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

/// Its own side sets a new code. Anyone else reads the one that is set.
fn work(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    key: (LevelRef, Pos),
    owner: &str,
    code: i32,
) {
    let mine = host.entity_team(player.entity());
    let at = spotting::middle(key.1);
    let click = "minecraft:block.dispenser.fail";
    key.0
        .play_sound(host, click, at, SoundSource::Blocks, 0.6, 1.6);
    if side(host, owner) != mine {
        let code_shown = words(rules::shown(code, BROKEN));
        state().known.insert((mine, code), BROKEN);
        return tell(host, player, "code_copied", vec![code_shown]);
    }
    let waits = {
        let st = state();
        st.used.get(&key).map_or(0, |at| at + CODE_WAITS - st.now)
    };
    if waits > 0 && player.is_creative(host) != Some(true) {
        let with = vec![
            words(rules::shown(code, BROKEN)),
            words((waits / 20 + 1).to_string()),
        ];
        return tell(host, player, "code_waits", with);
    }
    let code = new_code();
    if let Some(entity) = host.block_entity(key.0, key.1) {
        let _ = entity.merge_data(host, Compound::from([(CODE.into(), Tag::Int(code))]));
    }
    {
        let mut st = state();
        let now = st.now;
        st.used.insert(key, now);
        for post in &mut st.posts {
            if (post.level, post.pos) == key {
                post.code = code;
            }
        }
        // Nobody knows it yet.
        st.known.retain(|(_, c), _| *c != code);
    }
    tell(
        host,
        player,
        "code_new",
        vec![words(rules::shown(code, BROKEN))],
    );
}

// ---------------------------------------------------------------- the wooden gun

fn shoot(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, owner: &str) {
    {
        let mut st = state();
        let now = st.now;
        let last = st.used.entry((level, pos)).or_insert(-DUMMY_WAITS);
        if now - *last < DUMMY_WAITS {
            return;
        }
        *last = now;
    }
    let (Some(keys), Some(facing)) = (KEYS.get(), level.block_property(host, pos, "facing")) else {
        return;
    };
    let way = match &*facing {
        "north" => [0.0, -1.0],
        "south" => [0.0, 1.0],
        "west" => [-1.0, 0.0],
        _ => [1.0, 0.0],
    };
    let [x, y, z] = spotting::middle(pos);
    let muzzle = [x + way[0] * 1.6, y + 0.45, z + way[1] * 1.6];
    let bang = format!("{ID}:artillery.fire_field");
    level.play_sound(host, &bang, muzzle, SoundSource::Blocks, 10.0, 1.05);
    night::light_up(host, level, muzzle, 3);
    night::flash(host, level, muzzle, 5.0, None);
    for (what, wide, count) in [(keys.flame, 0.15, 12), (keys.puff, 0.35, 16)] {
        let what = ParticleOptions::simple(what);
        level.send_particles(host, &what, None, muzzle, [wide; 3], 0.04, count);
    }
    lure(host, level, muzzle);
    fired(host, level, muzzle, owner);
}

/// Monsters that are after nobody come to see what the noise is.
pub fn lure(host: &mut dyn ServerHost, level: LevelRef, at: V3) {
    let (low, high) = (at.map(|v| v - LURES), at.map(|v| v + LURES));
    for e in level.entities_in(host, low, high).unwrap_or_default() {
        let monster = e
            .kind(host)
            .is_some_and(|k| k.category(host) == Some(MobCategory::Monster));
        if monster
            && LivingRef::new(e).health(host).is_some_and(|h| h > 0.0)
            && let Some(mob) = host.mob(e)
            && mob.target(host).is_none()
        {
            mob.move_to(host, at, 1.1);
        }
    }
}

// ---------------------------------------------------------------- hearing

/// The posts of a kind in this level, each with its side.
fn posts(host: &dyn ServerHost, level: LevelRef, kind: Kind) -> Vec<(Post, Option<TeamRef>)> {
    let all: Vec<Post> = {
        let st = state();
        let of = st
            .posts
            .iter()
            .filter(|p| p.kind == kind && p.level == level);
        of.cloned().collect()
    };
    let with = |p: Post| {
        let side = side(host, &p.owner);
        (p, side)
    };
    all.into_iter().map(with).collect()
}

/// Who of a side hears what their posts tell: those with a radio, by a telephone, or at the post.
fn listeners(
    host: &mut dyn ServerHost,
    level: LevelRef,
    side: Option<&TeamRef>,
    posts: &[V3],
) -> Vec<(PlayerRef, V3)> {
    let mut out = Vec::new();
    for player in level.online_players(host).unwrap_or_default() {
        let Some(at) = player.entity().position(host) else {
            continue;
        };
        if host.entity_team(player.entity()).as_ref() != side {
            continue;
        }
        let near = posts.iter().any(|p| thrown::apart(*p, at) <= AT_HAND);
        if near || radio::reached(host, player) {
            out.push((player, at));
        }
    }
    out
}

/// Groups posts by their side, without those of `not`.
fn sides(
    posts: Vec<(Post, Option<TeamRef>)>,
    not: Option<&TeamRef>,
) -> Vec<(Option<TeamRef>, Vec<V3>)> {
    let mut out: Vec<(Option<TeamRef>, Vec<V3>)> = Vec::new();
    for (post, side) in posts {
        if side.as_ref() == not {
            continue;
        }
        let at = spotting::middle(post.pos);
        match out.iter_mut().find(|(s, _)| *s == side) {
            Some((_, all)) => all.push(at),
            None => out.push((side, vec![at])),
        }
    }
    out
}

/// Something was said over the radio. `spoken`: where the one who said it is, and the telephones
/// that rang. Listening sets of the other sides near any of these overhear it.
pub fn overheard(
    host: &mut dyn ServerHost,
    level: LevelRef,
    from: PlayerRef,
    line: &Text,
    at: Option<V3>,
    spoken: &[V3],
) {
    let theirs = host.entity_team(from.entity());
    let sets = posts(host, level, Kind::Listening);
    let mut sets = sides(sets, theirs.as_ref());
    for (_, all) in &mut sets {
        all.retain(|p| spoken.iter().any(|s| thrown::apart(*p, *s) <= OVERHEARS));
    }
    sets.retain(|(_, all)| !all.is_empty());
    if sets.is_empty() {
        return;
    }
    let machines = posts(host, level, Kind::Machine);
    let code = machines
        .into_iter()
        .find(|(_, s)| *s == theirs)
        .map(|(p, _)| p.code);
    let name = words(from.name(host).unwrap_or_default());
    for (side, all) in sets {
        let known = code.map_or(BROKEN, |code| {
            let mut st = state();
            let known = st.known.entry((side.clone(), code)).or_insert(0);
            *known = (*known + 1).min(BROKEN);
            *known
        });
        let seed = level.game_time(host).unwrap_or(0);
        for (player, here) in listeners(host, level, side.as_ref(), &all) {
            let said = match (code, at) {
                (Some(code), _) if known < BROKEN => {
                    let with = vec![
                        words(rules::scrambled(seed)),
                        words(rules::shown(code, known)),
                    ];
                    message("overheard_code", with)
                }
                (_, Some(at)) => {
                    let d = [at[0] - here[0], at[2] - here[2]];
                    let far = words(format!("{:.0}", d[0].hypot(d[1])));
                    message(
                        "overheard_where",
                        vec![name.clone(), line.clone(), far, compass(d)],
                    )
                }
                _ => message("overheard", vec![name.clone(), line.clone()]),
            };
            let _ = player.tell(host, said);
            let morse = format!("{ID}:radio.morse");
            level.play_sound(host, &morse, here, SoundSource::Players, 0.4, 1.3);
        }
    }
}

/// A big gun of whoever has this name fired there. Microphones of the other sides hear it.
pub fn fired(host: &mut dyn ServerHost, level: LevelRef, at: V3, gunner: &str) {
    let theirs = side(host, gunner);
    let mut all = posts(host, level, Kind::Microphone);
    all.retain(|(p, _)| thrown::apart(spotting::middle(p.pos), at) <= HEARS_GUNS);
    for (side, ears) in sides(all, theirs.as_ref()) {
        {
            let mut st = state();
            let now = st.now;
            st.guns.retain(|(_, _, when)| now - when < SAME_GUN);
            let told = |g: &(Option<TeamRef>, V3, i64)| g.0 == side && thrown::apart(g.1, at) < 6.0;
            if st.guns.iter().any(told) {
                continue;
            }
            st.guns.push((side.clone(), at, now));
        }
        let hear = listeners(host, level, side.as_ref(), &ears);
        let Some((first, _)) = hear.first().copied() else {
            continue;
        };
        match rules::fix(&ears) {
            None => {}
            Some(Fix::Way) => {
                for (player, _) in hear {
                    let d = [at[0] - ears[0][0], at[2] - ears[0][2]];
                    let _ = player.tell(host, message("gun_way", vec![compass(d)]));
                }
            }
            Some(Fix::Place(off)) => {
                let turn = thrown::random() * std::f64::consts::TAU;
                let off = off * (0.5 + 0.5 * thrown::random().abs());
                let place = [at[0] + off * turn.cos(), at[1], at[2] + off * turn.sin()];
                spotting::heard(first.uuid(), level, place);
                let key = if off > 0.0 { "gun_rough" } else { "gun_found" };
                for (player, here) in hear {
                    let d = [place[0] - here[0], place[2] - here[2]];
                    let far = words(format!("{:.0}", d[0].hypot(d[1])));
                    let _ = player.tell(host, message(key, vec![far, compass(d)]));
                }
            }
        }
    }
}

// ---------------------------------------------------------------- each tick

fn look(host: &mut dyn ServerHost) {
    let ticked = std::mem::take(&mut state().ticked);
    let mut levels: Vec<LevelRef> = Vec::new();
    for player in host.players().server_players() {
        levels.extend(player.level(host).filter(|l| !levels.contains(l)));
    }
    let mut all: Vec<Post> = Vec::new();
    let mut seen = HashSet::new();
    for pos in ticked {
        for level in &levels {
            let Some(kind) = level.block(host, pos).and_then(kind) else {
                continue;
            };
            let data = host.block_entity(*level, pos).and_then(|e| e.data(host));
            let Some((owner, code)) = data.map(|d| owned(&d)) else {
                continue;
            };
            if seen.insert((*level, pos)) {
                all.push(Post {
                    kind,
                    level: *level,
                    pos,
                    owner,
                    code,
                });
            }
        }
    }
    let mut pulled = Vec::new();
    for p in all.iter().filter(|p| p.kind == Kind::Dummy) {
        if p.level.has_neighbor_signal(host, p.pos) {
            pulled.push(p.clone());
        }
    }
    state().posts = all;
    for p in pulled {
        shoot(host, p.level, p.pos, &p.owner);
    }
}

/// Once a tick.
pub fn tick(host: &mut dyn ServerHost) {
    let now = {
        let mut st = state();
        st.now += 1;
        st.now
    };
    if now % LOOK == 0 {
        look(host);
    }
}

pub fn stop() {
    *state() = State::default();
}

pub fn register(r: &mut dyn Registrar) {
    let ids = BLOCKS.map(|(id, _)| id);
    let kind = r.block_entity_type("spy_post").blocks(&ids).build();
    if let Err(e) = r.block_entity_part(&kind, Ticks) {
        eprintln!("trenchline: nobody will overhear anything: {e:?}");
    }
    let blocks = BLOCKS.map(|(id, kind)| {
        let block = r.block_key(&format!("{ID}:{id}"));
        r.block_part(block, Placed(kind));
        r.block_entity_part_on_block(block, Placed(kind));
        block
    });
    let _ = KEYS.set(Keys {
        blocks,
        flame: r.particle_key("minecraft:flame"),
        puff: r.particle_key("minecraft:campfire_cosy_smoke"),
    });
}
