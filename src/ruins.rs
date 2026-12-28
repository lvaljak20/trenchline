//! What blasts leave of walls and trees. Walls fall to rubble, trees come down away from the blast,
//! and what was built is remembered, so that a Pioneer Hammer can put it back (`repair`).

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, OnceLock};

use mod_api::{
    AttachmentCodec, AttachmentError, AttachmentType, BlockKey, BlockPart, BlockState,
    BlockUpdateFlags, Compound, EntityRef, Holder, HostBlockStates, InteractionResult, ItemKey,
    LevelRef, LivingRef, Registrar, ServerHost, SoundSource, Tag, Transformation, UseItemOnEvent,
};

use crate::engine::ballistics::{Rng, V3};
use crate::engine::crater::Cell;
use crate::engine::ruin::{self, FALLS, FULL, KINDS, Kind};
use crate::{ID, craters};

/// The most broken blocks that a dimension remembers. The oldest are forgotten first.
const REMEMBERED: usize = 6000;
/// Ticks between two savings of what was broken.
const SAVES: i64 = 40;
/// How far rubble falls.
const DROPS: i32 = 24;
/// The most rubble of one blast.
const HEAPED: usize = 180;
/// The most parts of falling trees that are shown at once. More trees just lie there.
const SHOWN: usize = 320;
const SHOWN_LOGS: usize = 60;
const SHOWN_LEAVES: usize = 50;
/// The most leaves that come down with a tree.
const LEAVES: usize = 400;
/// How many leaves away from its trunk they still go with it.
const HANGS: usize = 5;
const SIDES: [Cell; 6] = [
    [1, 0, 0],
    [-1, 0, 0],
    [0, 1, 0],
    [0, -1, 0],
    [0, 0, 1],
    [0, 0, -1],
];
/// How far a stump settles into a crater.
const SETTLES: i32 = 4;
/// What a tree does to those it falls on.
const CRUSHES: f32 = 9.0;

/// Everyone sees the change, and its neighbours hear of it.
fn told() -> BlockUpdateFlags {
    BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS
}

/// Leaves go without a word to their neighbours, or each would look for its trunk.
fn quiet() -> BlockUpdateFlags {
    BlockUpdateFlags::CLIENTS | BlockUpdateFlags::KNOWN_SHAPE
}

/// What the mod needs to know of a block's state.
pub struct Info {
    /// Its id without the game's or the mod's name before it.
    pub id: String,
    /// All of it, with its properties.
    pub text: String,
    /// Something else can be put in its place.
    pub open: bool,
    /// Whether it can be put back alone, without a second half or what it holds.
    whole: bool,
    leaves: bool,
}

#[derive(Default)]
struct Gaps {
    cells: HashMap<Cell, BlockState>,
    order: VecDeque<Cell>,
    dirty: bool,
}

impl Gaps {
    fn add(&mut self, cell: Cell, was: BlockState) {
        // What stood there first is what is put back.
        if self.cells.contains_key(&cell) {
            return;
        }
        self.cells.insert(cell, was);
        self.order.push_back(cell);
        while self.cells.len() > REMEMBERED {
            let Some(old) = self.order.pop_front() else {
                break;
            };
            self.cells.remove(&old);
        }
        self.dirty = true;
    }

    fn remove(&mut self, cell: Cell) {
        if self.cells.remove(&cell).is_some() {
            self.order.retain(|c| *c != cell);
            self.dirty = true;
        }
    }
}

/// A tree on its way down.
struct Fall {
    level: LevelRef,
    foot: Cell,
    to: [i32; 2],
    logs: Vec<(Cell, BlockState)>,
    leaves: Vec<(Cell, BlockState)>,
    shown: Vec<(EntityRef, V3)>,
    /// How far it sinks on its way.
    down: i32,
    tick: u32,
}

struct State {
    info: HashMap<BlockState, Arc<Info>>,
    gaps: HashMap<String, Gaps>,
    falls: Vec<Fall>,
    rng: Rng,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(|| {
    Mutex::new(State {
        info: HashMap::new(),
        gaps: HashMap::new(),
        falls: Vec::new(),
        rng: Rng::new(0x7EE5),
    })
});

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

fn chance() -> f64 {
    state().rng.unit()
}

/// What was broken, as it is saved with a dimension: the states once, then x, y, z and which.
type Saved = Vec<(Cell, String)>;

static BROKEN: AttachmentType<Saved> = AttachmentType {
    namespace: ID,
    name: "broken",
    default: Vec::new,
    codec: Some(AttachmentCodec { encode, decode }),
    copy_on_death: false,
    sync: false,
};

#[allow(clippy::ptr_arg, clippy::unnecessary_wraps)]
fn encode(all: &Saved) -> Result<Compound, AttachmentError> {
    let mut kinds: Vec<&str> = Vec::new();
    let mut known: HashMap<&str, i32> = HashMap::new();
    let mut flat = Vec::with_capacity(all.len() * 4);
    for (cell, text) in all {
        let n = *known.entry(text).or_insert_with(|| {
            kinds.push(text);
            kinds.len() as i32 - 1
        });
        flat.extend([cell[0], cell[1], cell[2], n]);
    }
    let mut out = Compound::default();
    let kinds: Vec<Tag> = kinds.into_iter().map(|k| Tag::String(k.into())).collect();
    out.insert("states".into(), Tag::List(kinds));
    out.insert("cells".into(), Tag::IntArray(flat));
    Ok(out)
}

#[allow(clippy::unnecessary_wraps)]
fn decode(data: &Compound) -> Result<Saved, AttachmentError> {
    let (Some(Tag::List(kinds)), Some(Tag::IntArray(flat))) =
        (data.get(&"states".into()), data.get(&"cells".into()))
    else {
        return Ok(Vec::new());
    };
    let kinds: Vec<Option<String>> = kinds
        .iter()
        .map(|t| match t {
            Tag::String(s) => Some(s.to_string_lossy().to_string()),
            _ => None,
        })
        .collect();
    let one = |[x, y, z, n]: &[i32; 4]| {
        let text = kinds.get(usize::try_from(*n).ok()?)?.clone()?;
        Some(([*x, *y, *z], text))
    };
    Ok(flat.as_chunks().0.iter().filter_map(one).collect())
}

struct Keys {
    rubble: [BlockKey; 3],
    items: [ItemKey; 3],
}

static KEYS: OnceLock<Keys> = OnceLock::new();

pub fn rubble_item(kind: Kind) -> Option<ItemKey> {
    let n = KINDS.iter().position(|k| *k == kind)?;
    Some(KEYS.get()?.items[n])
}

pub fn info(host: &dyn ServerHost, of: BlockState) -> Option<Arc<Info>> {
    if let Some(known) = state().info.get(&of) {
        return Some(known.clone());
    }
    let text = host.block_state_string(of)?;
    let bare = text.split('[').next().unwrap_or(&text);
    let id = bare.split_once(':').map_or(bare, |(_, id)| id).to_owned();
    let has = |all: &[&str]| all.iter().any(|p| text.contains(p));
    let whole = !has(&["half=upper", "half=lower", "part=head", "part=foot"])
        && host.block_states().has_block_entity(of) != Some(true);
    let made = Arc::new(Info {
        open: host.block_states().is_air(of) == Some(true)
            || host.block_states().replaceable(of) == Some(true),
        leaves: id.ends_with("_leaves") && !text.contains("persistent=true"),
        whole,
        id,
        text,
    });
    state().info.insert(of, made.clone());
    Some(made)
}

pub fn at(host: &dyn ServerHost, level: LevelRef, cell: Cell) -> Option<(BlockState, Arc<Info>)> {
    let now = level.block_state(host, cell)?;
    Some((now, info(host, now)?))
}

fn is_log(host: &dyn ServerHost, level: LevelRef, cell: Cell) -> bool {
    at(host, level, cell).is_some_and(|(_, i)| ruin::wood(&i.id).is_some())
}

fn around(cell: Cell, far: i32) -> impl Iterator<Item = Cell> {
    let all = -far..=far;
    let more = all.clone();
    all.flat_map(move |x| {
        let deep = more.clone();
        more.clone()
            .flat_map(move |y| deep.clone().map(move |z| [x, y, z]))
    })
    .map(move |d| std::array::from_fn(|i| cell[i] + d[i]))
}

/// Whether these logs grew: a house of logs has no leaves of its own.
fn grew(host: &dyn ServerHost, level: LevelRef, logs: &[Cell]) -> bool {
    let mut leaves = HashSet::new();
    for cell in logs {
        for c in around(*cell, 1) {
            if at(host, level, c).is_some_and(|(_, i)| i.leaves) {
                leaves.insert(c);
                if leaves.len() >= 4 {
                    return true;
                }
            }
        }
    }
    false
}

/// What a blast is about to break.
#[derive(Default)]
pub struct Ruin {
    made: Vec<(Cell, Kind)>,
    /// The trees it hit, whole.
    trees: Vec<Vec<Cell>>,
}

/// Before a blast breaks these blocks: remembers what was built, and sees which trees it hits.
pub fn before(host: &dyn ServerHost, level: LevelRef, cells: &[Cell]) -> Ruin {
    let mut out = Ruin::default();
    let (mut built, mut logs) = (Vec::new(), Vec::new());
    for cell in cells {
        let Some((was, info)) = at(host, level, *cell) else {
            continue;
        };
        if ruin::wood(&info.id).is_some() {
            logs.push((*cell, was));
        } else if info.whole && !info.open && !ruin::natural(&info.id) {
            built.push((*cell, was));
            out.made.extend(ruin::rubble(&info.id).map(|k| (*cell, k)));
        }
    }
    let groups = ruin::trunks(
        logs.iter().map(|(c, _)| *c),
        |c| is_log(host, level, c),
        |_| false,
    );
    out.trees = groups
        .into_iter()
        .map(|(group, _)| group)
        .filter(|g| grew(host, level, g))
        .collect();
    let growing: HashSet<Cell> = out.trees.iter().flatten().copied().collect();
    for (cell, was) in logs {
        if !growing.contains(&cell) {
            built.push((cell, was));
            out.made.push((cell, Kind::Wood));
        }
    }
    let mut st = state();
    let gaps = st.gaps.entry(level.dimension_id().to_owned()).or_default();
    for (cell, was) in built {
        gaps.add(cell, was);
    }
    out
}

/// A wall that still stands was changed by a blast, as by cracks.
fn marred(level: LevelRef, cell: Cell, was: BlockState) {
    let mut st = state();
    let gaps = st.gaps.entry(level.dimension_id().to_owned()).or_default();
    gaps.add(cell, was);
}

/// When all that a blast breaks is gone.
pub fn after(host: &mut dyn ServerHost, level: LevelRef, from: V3, power: f64, ruin: &Ruin) {
    crumble(host, level, &ruin.made);
    for tree in &ruin.trees {
        break_tree(host, level, from, tree);
    }
    singe(host, level, from, power);
}

fn rubble_state(host: &dyn ServerHost, kind: Kind, layers: u8) -> Option<BlockState> {
    host.block_state_id(&format!("{ID}:{}[layers={layers}]", kind.block()))
}

/// The kind and height of the rubble at a place.
pub fn heap(host: &dyn ServerHost, level: LevelRef, cell: Cell) -> Option<(Kind, u8)> {
    let block = level.block(host, cell)?;
    let n = KEYS.get()?.rubble.iter().position(|b| *b == block)?;
    let layers = level.block_property(host, cell, "layers")?.parse().ok()?;
    Some((KINDS[n], layers))
}

/// Part of what broke falls down and piles up.
fn crumble(host: &mut dyn ServerHost, level: LevelRef, made: &[(Cell, Kind)]) {
    let mut left = HEAPED;
    for ([x, y, z], kind) in made {
        if left == 0 {
            break;
        }
        if chance() > ruin::LEFT {
            continue;
        }
        // Most of it comes straight down, so that it piles up.
        let aside = || match chance() {
            c if c < 0.2 => -1,
            c if c > 0.8 => 1,
            _ => 0,
        };
        let mut cell = [x + aside(), *y, z + aside()];
        // It must be able to come from where the wall was.
        if !at(host, level, cell).is_some_and(|(_, i)| i.open) {
            cell = [*x, *y, *z];
        }
        for _ in 0..DROPS {
            let below = [cell[0], cell[1] - 1, cell[2]];
            let falls = match heap(host, level, below) {
                Some((k, n)) => k == *kind && n < FULL,
                None => at(host, level, below).is_some_and(|(_, i)| i.open),
            };
            if !falls {
                break;
            }
            cell = below;
        }
        let layers = match heap(host, level, cell) {
            Some((k, n)) if k == *kind && n < FULL => n + 1,
            Some(_) => continue,
            None if at(host, level, cell).is_some_and(|(_, i)| i.open) => 1,
            None => continue,
        };
        if let Some(to) = rubble_state(host, *kind, layers) {
            let _ = level.set_block(host, cell, to, told());
            left -= 1;
        }
    }
}

/// What the blast left of a tree: what has lost its foot comes down, and the stump splinters.
fn break_tree(host: &mut dyn ServerHost, level: LevelRef, from: V3, tree: &[Cell]) {
    let stood: HashSet<Cell> = tree.iter().copied().collect();
    let still: HashSet<Cell> = tree
        .iter()
        .copied()
        .filter(|c| is_log(host, level, *c))
        .collect();
    let parts = {
        let host = &*host;
        ruin::trunks(
            still.iter().copied(),
            |c| still.contains(&c),
            |c| {
                !stood.contains(&c)
                    && at(host, level, c)
                        .is_some_and(|(_, i)| !i.open && !i.id.ends_with("_leaves"))
            },
        )
    };
    // Asked before it falls, as nothing of it is there afterwards.
    let wood = still.iter().next().and_then(|c| at(host, level, *c));
    let wood = wood.and_then(|(_, i)| ruin::wood(&i.id));
    let mut fell_any = false;
    for (logs, stands) in parts {
        if !stands {
            fell(host, level, from, &logs);
            fell_any = true;
        }
    }
    // The stump, where nothing of the trunk is left above.
    let mut stumps: HashMap<[i32; 2], i32> = HashMap::new();
    for [x, y, z] in stood.difference(&still) {
        let low = stumps.entry([*x, *z]).or_insert(*y);
        *low = (*low).min(*y);
    }
    let Some(wood) = wood.filter(|_| fell_any) else {
        return;
    };
    let Some(to) = host.block_state_id(&format!("{ID}:splintered_trunk[wood={wood}]")) else {
        return;
    };
    for ([x, z], mut y) in stumps {
        let open = |y: i32| at(host, level, [x, y, z]).is_some_and(|(_, i)| i.open);
        // It settles where the blast dug the earth away under it.
        let ground = y - SETTLES;
        while y > ground && open(y) && open(y - 1) {
            y -= 1;
        }
        if open(y) && !open(y - 1) {
            let _ = level.set_block(host, [x, y, z], to, told());
        }
    }
}

/// Takes a tree out of the world and lets it fall.
fn fell(host: &mut dyn ServerHost, level: LevelRef, from: V3, logs: &[Cell]) {
    let Some(foot) = logs.iter().min_by_key(|c| (c[1], c[0], c[2])).copied() else {
        return;
    };
    let to = ruin::away(from, foot);
    let of: HashSet<Cell> = logs.iter().copied().collect();
    let mut leaves: HashMap<Cell, BlockState> = HashMap::new();
    // All that hang on the trunk, so none stays behind in the air.
    let mut edge: Vec<Cell> = logs.to_vec();
    for _ in 0..HANGS {
        let mut next = Vec::new();
        for [x, y, z] in edge {
            for [dx, dy, dz] in SIDES {
                let c = [x + dx, y + dy, z + dz];
                if leaves.len() >= LEAVES || of.contains(&c) || leaves.contains_key(&c) {
                    continue;
                }
                if let Some((was, i)) = at(host, level, c)
                    && i.leaves
                {
                    leaves.insert(c, was);
                    next.push(c);
                }
            }
        }
        edge = next;
    }
    let logs: Vec<(Cell, BlockState)> = logs
        .iter()
        .filter_map(|c| Some((*c, level.block_state(host, *c)?)))
        .collect();
    let leaves: Vec<(Cell, BlockState)> = leaves.into_iter().collect();
    let Some(air) = host.block_state_id("minecraft:air") else {
        return;
    };
    for (cell, _) in &leaves {
        let _ = level.set_block(host, *cell, air, quiet());
    }
    for (cell, _) in &logs {
        let _ = level.set_block(host, *cell, air, told());
    }
    let hinge = ruin::hinge(foot, to);
    let shown: usize = state().falls.iter().map(|f| f.shown.len()).sum();
    let mut parts = Vec::new();
    if shown < SHOWN {
        // The outer leaves are the ones that are seen.
        let mut some: Vec<_> = leaves.clone();
        some.sort_by_key(|(c, _)| {
            let far: i32 = (0..3).map(|i| (c[i] - foot[i]).pow(2)).sum();
            (std::cmp::Reverse(far), *c)
        });
        let all = logs.iter().take(SHOWN_LOGS);
        for (cell, what) in all.chain(some.iter().take(SHOWN_LEAVES)) {
            let corner: V3 = std::array::from_fn(|i| f64::from(cell[i]) - hinge[i]);
            if let Some(part) = show(host, level, hinge, corner, *what) {
                parts.push((part, corner));
            }
        }
    }
    let crack = "minecraft:entity.zombie.break_wooden_door";
    level.play_sound(host, crack, hinge, SoundSource::Blocks, 2.0, 0.6);
    let lain: Vec<(Cell, BlockState)> = logs
        .iter()
        .map(|(c, was)| (ruin::lies(foot, to, *c), *was))
        .collect();
    let down = sinks(host, level, &lain);
    state().falls.push(Fall {
        down,
        level,
        foot,
        to,
        logs,
        leaves,
        tick: if parts.is_empty() { FALLS } else { 0 },
        shown: parts,
    });
}

fn floats(all: &[f32]) -> Tag {
    Tag::List(all.iter().map(|v| Tag::Float(v.to_bits())).collect())
}

fn show(
    host: &mut dyn ServerHost,
    level: LevelRef,
    hinge: V3,
    corner: V3,
    what: BlockState,
) -> Option<EntityRef> {
    let mut stands = Compound::default();
    stands.insert("left_rotation".into(), floats(&[0.0, 0.0, 0.0, 1.0]));
    stands.insert("right_rotation".into(), floats(&[0.0, 0.0, 0.0, 1.0]));
    stands.insert("translation".into(), floats(&corner.map(|v| v as f32)));
    stands.insert("scale".into(), floats(&[1.0; 3]));
    let mut data = Compound::default();
    let block = host.block_state_nbt(what)?;
    data.insert("block_state".into(), Tag::Compound(block));
    data.insert("transformation".into(), Tag::Compound(stands));
    data.insert("interpolation_duration".into(), Tag::Int(2));
    data.insert("view_range".into(), Tag::Float(3.0f32.to_bits()));
    let kind = "minecraft:block_display";
    let id = host.summon(level.dimension_id(), kind, hinge, data)?;
    host.entity(id)
}

/// Once a tick: trees come down.
pub fn tick(host: &mut dyn ServerHost) {
    let falls = std::mem::take(&mut state().falls);
    let mut still = Vec::new();
    for mut f in falls {
        f.tick += 1;
        if f.tick > FALLS {
            land(host, &f);
            continue;
        }
        if f.tick % 2 == 0 {
            let q = ruin::turn(f.to, ruin::leans(f.tick));
            let gone = f64::from(f.down) * (f64::from(f.tick) / f64::from(FALLS)).powi(2);
            for (part, corner) in &f.shown {
                let Some(d) = host.display(*part) else {
                    continue;
                };
                let mut spot = ruin::turned(q, *corner);
                spot[1] -= gone;
                let at = Transformation {
                    translation: spot.map(|v| v as f32),
                    left_rotation: q.map(|v| v as f32),
                    ..Transformation::IDENTITY
                };
                d.set_transformation(host, at);
                d.set_start_interpolation(host, 0);
            }
        }
        still.push(f);
    }
    let mut st = state();
    still.append(&mut st.falls);
    st.falls = still;
}

/// Whether a falling trunk passes through there.
fn gives_way(host: &dyn ServerHost, level: LevelRef, cell: Cell) -> bool {
    at(host, level, cell).is_some_and(|(_, i)| i.open || i.id.ends_with("_leaves"))
}

/// How far a lying trunk sinks until something carries it.
fn sinks(host: &dyn ServerHost, level: LevelRef, trunk: &[(Cell, BlockState)]) -> i32 {
    let open = |[x, y, z]: Cell, down: i32| gives_way(host, level, [x, y - down, z]);
    let mut down = 0;
    while down < DROPS
        && trunk
            .iter()
            .all(|(c, _)| !open(*c, down) || open(*c, down + 1))
        && trunk.iter().any(|(c, _)| open(*c, down))
    {
        down += 1;
    }
    down
}

/// A tree has come down: it lies on the ground, and on whoever stood there.
fn land(host: &mut dyn ServerHost, f: &Fall) {
    for (part, _) in &f.shown {
        part.discard(host);
    }
    let level = f.level;
    let lies = |c: Cell| ruin::lies(f.foot, f.to, c);
    let trunk: Vec<(Cell, BlockState)> = f.logs.iter().map(|(c, s)| (lies(*c), *s)).collect();
    let down = sinks(host, level, &trunk);
    let mut lain = Vec::new();
    for ([x, y, z], was) in trunk {
        let cell = [x, y - down, z];
        let Some(i) = info(host, was) else { continue };
        let axis = ["x", "y", "z"]
            .into_iter()
            .find(|a| i.text.contains(&format!("axis={a}")));
        let to = axis.and_then(|a| {
            let now = format!("axis={}", ruin::grain(a, f.to));
            host.block_state_id(&i.text.replace(&format!("axis={a}"), &now))
        });
        let to = to.unwrap_or(was);
        if gives_way(host, level, cell) && level.set_block(host, cell, to, told()) == Ok(true) {
            lain.push(cell);
        } else if let Some(item) = host.block_item(was.block()) {
            // No room for it there.
            let at = [
                f64::from(cell[0]) + 0.5,
                f64::from(cell[1]) + 1.0,
                f64::from(cell[2]) + 0.5,
            ];
            for stack in crate::items::stacks(item, 1, 64) {
                let _ = level.spawn_item(host, at[0], at[1], at[2], stack, 10);
            }
        }
    }
    // Some leaves stay on it, and wither as those of a felled tree do.
    for (cell, was) in &f.leaves {
        let [x, y, z] = lies(*cell);
        let cell = [x, y - down, z];
        if chance() < 0.4 && at(host, level, cell).is_some_and(|(_, i)| i.open) {
            let _ = level.set_block(host, cell, *was, told());
        }
    }
    let Some(first) = lain.first().copied() else {
        return;
    };
    let (mut lo, mut hi) = (first, first);
    for c in &lain {
        lo = std::array::from_fn(|i| lo[i].min(c[i]));
        hi = std::array::from_fn(|i| hi[i].max(c[i]));
    }
    let (min, max) = (
        lo.map(|v| f64::from(v) - 0.5),
        hi.map(|v| f64::from(v) + 1.5),
    );
    for entity in level.entities_in(host, min, max).unwrap_or_default() {
        let Some([a, b]) = entity.bounding_box(host) else {
            continue;
        };
        let hit =
            |c: &Cell| (0..3).all(|i| b[i] > f64::from(c[i]) - 0.2 && a[i] < f64::from(c[i]) + 1.2);
        if lain.iter().any(hit) {
            entity.hurt(host, "minecraft:falling_block", CRUSHES, None, None);
        }
    }
    let middle: V3 = std::array::from_fn(|i| (min[i] + max[i]) / 2.0);
    for (sound, loud, pitch) in [
        ("minecraft:entity.generic.big_fall", 2.0, 0.6),
        ("minecraft:block.azalea_leaves.break", 2.0, 0.7),
    ] {
        level.play_sound(host, sound, middle, SoundSource::Blocks, loud, pitch);
    }
}

/// Near a blast, walls that still stand crack, and trees lose leaves and bark.
fn singe(host: &mut dyn ServerHost, level: LevelRef, from: V3, power: f64) {
    let far = (power * 1.2).min(8.0);
    if far < 3.0 {
        return;
    }
    let middle: Cell = from.map(|v| v.floor() as i32);
    let (mut logs, mut leaves) = (Vec::new(), Vec::new());
    for c in around(middle, far as i32) {
        let away2: f64 = (0..3)
            .map(|i| (f64::from(c[i]) + 0.5 - from[i]).powi(2))
            .sum();
        let near = 1.0 - away2.sqrt() / far;
        if near <= 0.0 {
            continue;
        }
        let Some((was, i)) = at(host, level, c) else {
            continue;
        };
        if let Some(to) = ruin::cracked(&i.id) {
            if chance() < near * 1.4
                && let Some(to) = host.block_state_id(&format!("minecraft:{to}"))
                && level.set_block(host, c, to, told()) == Ok(true)
            {
                marred(level, c, was);
            }
        } else if i.leaves {
            leaves.push((c, near));
        } else if ruin::wood(&i.id).is_some() && !i.id.starts_with("stripped_") {
            logs.push((c, was, i));
        }
    }
    let Some(air) = host.block_state_id("minecraft:air") else {
        return;
    };
    let trees: HashSet<Cell> = {
        let host = &*host;
        let from = logs.iter().map(|(c, _, _)| *c);
        ruin::trunks(from, |c| is_log(host, level, c), |_| false)
            .into_iter()
            .map(|(group, _)| group)
            .filter(|g| grew(host, level, g))
            .flatten()
            .collect()
    };
    for (cell, near) in leaves {
        if chance() < near * 1.6 {
            let _ = level.set_block(host, cell, air, quiet());
        }
    }
    for (cell, _, i) in logs {
        if trees.contains(&cell) && chance() < 0.55 {
            let bare = i.text.replacen(':', ":stripped_", 1);
            if let Some(to) = host.block_state_id(&bare) {
                let _ = level.set_block(host, cell, to, told());
            }
        }
    }
}

/// After a dimension's tick: what was broken is read from it once, and saved now and then.
pub fn keep(host: &mut dyn ServerHost, level: LevelRef) {
    let dimension = level.dimension_id().to_owned();
    let known = state().gaps.contains_key(&dimension);
    if !known {
        let saved = BROKEN.get_existing(host, Holder::Level);
        let mut gaps = Gaps::default();
        for (cell, text) in saved.ok().flatten().unwrap_or_default() {
            if let Some(was) = host.block_state_id(&text) {
                gaps.add(cell, was);
            }
        }
        gaps.dirty = false;
        state().gaps.insert(dimension, gaps);
        return;
    }
    if level.game_time(host).unwrap_or(0) % SAVES != 0 {
        return;
    }
    let all: Vec<(Cell, BlockState)> = {
        let mut st = state();
        let Some(gaps) = st.gaps.get_mut(&dimension).filter(|g| g.dirty) else {
            return;
        };
        gaps.dirty = false;
        let one = |c: &Cell| Some((*c, *gaps.cells.get(c)?));
        gaps.order.iter().filter_map(one).collect()
    };
    let all: Saved = all
        .into_iter()
        .filter_map(|(c, s)| Some((c, info(host, s)?.text.clone())))
        .collect();
    if let Err(e) = BROKEN.set(host, Holder::Level, all) {
        eprintln!("trenchline: what was broken is not saved: {e:?}");
    }
}

/// What is broken within `far` of a place, the nearest first, with what stood there.
pub fn broken(
    host: &dyn ServerHost,
    level: LevelRef,
    from: V3,
    far: f64,
) -> Vec<(Cell, BlockState)> {
    let dimension = level.dimension_id();
    let mut near: Vec<(f64, Cell, BlockState)> = {
        let st = state();
        let Some(gaps) = st.gaps.get(dimension) else {
            return Vec::new();
        };
        let away = |c: &Cell| {
            (0..3)
                .map(|i| (f64::from(c[i]) + 0.5 - from[i]).powi(2))
                .sum::<f64>()
        };
        let all = gaps.cells.iter().map(|(c, s)| (away(c), *c, *s));
        all.filter(|(d, _, _)| *d <= far * far).collect()
    };
    near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut out = Vec::new();
    let mut whole = Vec::new();
    for (_, cell, was) in near {
        let (Some((_, now)), Some(then)) = (at(host, level, cell), info(host, was)) else {
            continue;
        };
        if now.open
            || now.id.ends_with("_rubble")
            || ruin::cracked(&then.id) == Some(now.id.as_str())
        {
            out.push((cell, was));
        } else {
            whole.push(cell);
        }
    }
    // Somebody built there. While a blast still digs, what it breaks may yet stand.
    if !whole.is_empty() && !craters::busy() {
        let mut st = state();
        if let Some(gaps) = st.gaps.get_mut(dimension) {
            whole.into_iter().for_each(|c| gaps.remove(c));
        }
    }
    out
}

/// It stands again.
pub fn mended(level: LevelRef, cell: Cell) {
    if let Some(gaps) = state().gaps.get_mut(level.dimension_id()) {
        gaps.remove(cell);
    }
}

/// The world closes: what is in the air comes down at once.
pub fn stop(host: &mut dyn ServerHost) {
    let falls = std::mem::take(&mut state().falls);
    for f in falls {
        land(host, &f);
    }
    let mut st = state();
    st.gaps.clear();
    st.info.clear();
}

struct Heap(usize);

#[mod_api::horizon_part]
impl BlockPart for Heap {
    /// Rubble used on rubble of its kind makes the heap higher.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let held = click.stack?;
        if held.item() != KEYS.get()?.items[self.0] {
            return None;
        }
        let player = host.player(click.player)?;
        let level = player.level(host)?;
        let (kind, layers) = heap(host, level, click.pos)?;
        if layers >= FULL || player.may_build(host) == Some(false) {
            return None;
        }
        let to = rubble_state(host, kind, layers + 1)?;
        if level.set_block(host, click.pos, to, told()) != Ok(true) {
            return None;
        }
        if player.is_creative(host) != Some(true) {
            let living = LivingRef::new(player.entity());
            let _ = living.set_hand_item(host, click.hand, held.clone().shrink(1));
        }
        let at = click.pos.map(|v| f64::from(v) + 0.5);
        let sound = "minecraft:block.gravel.place";
        level.play_sound(host, sound, at, SoundSource::Blocks, 1.0, 0.8);
        Some(InteractionResult::Success)
    }
}

pub fn register(r: &mut dyn Registrar) {
    let ids = KINDS.map(|k| format!("{ID}:{}", k.block()));
    let rubble = std::array::from_fn(|i| r.block_key(&ids[i]));
    let items = std::array::from_fn(|i| r.item_key(&ids[i]));
    for (n, block) in rubble.iter().enumerate() {
        r.block_part(*block, Heap(n));
    }
    let _ = KEYS.set(Keys { rubble, items });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_broken_is_saved_and_read_back() {
        let all: Saved = vec![
            ([1, 70, -4], "minecraft:bricks".into()),
            ([1, 71, -4], "minecraft:oak_stairs[facing=east]".into()),
            ([2, 70, -4], "minecraft:bricks".into()),
        ];
        let data = encode(&all).unwrap();
        assert!(matches!(data.get(&"states".into()), Some(Tag::List(l)) if l.len() == 2));
        assert_eq!(decode(&data).unwrap(), all);
    }

    #[test]
    fn a_place_is_looked_at_from_all_sides() {
        let all: HashSet<Cell> = around([5, 5, 5], 1).collect();
        assert_eq!(all.len(), 27);
        assert!(all.contains(&[4, 6, 5]));
    }
}
