//! The field radio, the telephone and the radio set: words to one's own side, with their Morse;
//! guns, smoke and supplies that are called in from afar; and music.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};

use mod_api::item::item_stack::ItemStack;
use mod_api::{
    BlockKey, BlockPart, BlockUpdateFlags, ClipBlock, ClipFluid, Compound, EntityRef, Holder,
    HostBlockStates, HostSide, HostTransaction, InteractionResult, ItemKey, ItemPart, ItemPlace,
    ItemResource, LevelRef, LivingRef, PlayerRef, Registrar, ServerHost, SoundSource, Tag, Text,
    UseItemEvent, UseWithoutItemEvent,
};

use crate::engine::ballistics::{Rng, V3};
use crate::engine::cloud::Kind;
use crate::engine::load::Load;

use crate::net::{self, Call, Strike, Strikes};
use crate::{ID, artillery, base, battery, bench, client, items, kit, spies, spotting, thrown};

type Pos = [i32; 3];

/// What can be said, by the names of the lines in tools/generate.py. The first ones say where.
pub const WORDS: [&str; 8] = [
    "enemy",
    "help",
    "medic",
    "ammo",
    "attack",
    "hold",
    "fall_back",
    "clear",
];
const WITH_PLACE: usize = 4;

/// What can be called in, and what the caller gives for it.
pub struct Mission {
    pub id: &'static str,
    pub cost: (&'static str, u32),
    /// How far around its target it is felt, in blocks, and whether it hurts.
    pub wide: f64,
    pub hurts: bool,
}

/// Whoever is this much further off is still warned.
pub const WARNS: f64 = 7.0;

pub const MISSIONS: [Mission; 6] = [
    Mission {
        id: "barrage",
        cost: ("trenchline:field_shell_he", 4),
        wide: 13.0,
        hurts: true,
    },
    Mission {
        id: "smoke",
        cost: ("trenchline:field_shell_smoke", 2),
        wide: 9.0,
        hurts: false,
    },
    Mission {
        id: "supplies",
        cost: ("minecraft:emerald", 6),
        wide: 2.0,
        hurts: false,
    },
    Mission {
        id: "star",
        cost: ("trenchline:field_shell_star", 1),
        wide: 4.0,
        hurts: false,
    },
    Mission {
        id: "gas",
        cost: ("trenchline:field_shell_gas", 3),
        wide: 10.0,
        hurts: true,
    },
    // One shell, right on the target: the only one that gets through a bunker.
    Mission {
        id: "heavy",
        cost: ("trenchline:heavy_shell_he", 1),
        wide: 14.0,
        hurts: true,
    },
];

/// Ticks between two words to the players on what comes.
const TELLS: i64 = 10;
/// Ticks until it comes, until its whistle, and before the same can be called again.
const COMES: i64 = 120;
const WHISTLES: i64 = 70;
pub const WAITS: i64 = 1200;
const SHELLS: i64 = 8;
const SHELL_EVERY: i64 = 13;
/// How far from the target shells and smoke may come down.
const STRAYS: f64 = 7.0;
/// How high above it they come from.
const FROM: f64 = 60.0;
const SHELL_SPEED: f64 = 2.4;
/// A supply crate starts this high, and sinks this many blocks a tick.
const DROPS_FROM: f64 = 40.0;
const SINKS: f64 = 0.2;
const DROP: &str = "trenchline_drop";
/// From the crate's floor to the middle of the picture (tools/base.py), in blocks.
const HANGS: f32 = 2.25;
/// Everyone this near a telephone hears it.
const HEARS: i32 = 8;
const HEARS_UP: i32 = 3;

struct Keys {
    radio: ItemKey,
    phone: BlockKey,
    /// In the order of `MISSIONS`.
    costs: Vec<ItemKey>,
    /// What a supply crate holds besides rounds.
    goods: Vec<(ItemKey, u32)>,
    round: ItemKey,
}

static KEYS: OnceLock<Keys> = OnceLock::new();

struct Coming {
    /// Whom it was called on. It goes with them until it is on its way down.
    on: Option<EntityRef>,
    level: LevelRef,
    at: V3,
    mission: usize,
    caller: u128,
    began: i64,
    goods: Vec<ItemStack>,
}

struct Drop {
    entity: EntityRef,
    level: LevelRef,
    at: V3,
    ground: f64,
    goods: Vec<ItemStack>,
}

struct State {
    now: i64,
    asks: Vec<(PlayerRef, Call)>,
    coming: Vec<Coming>,
    drops: Vec<Drop>,
    /// When each player last called each mission in.
    called: HashMap<(u128, usize), i64>,
    /// Who was told last that something comes.
    told: HashMap<u128, Strikes>,
    rng: Rng,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(|| {
    Mutex::new(State {
        now: 0,
        asks: Vec::new(),
        coming: Vec::new(),
        drops: Vec::new(),
        called: HashMap::new(),
        told: HashMap::new(),
        rng: Rng::new(0x5051),
    })
});

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// From -1 to 1.
fn random() -> f64 {
    state().rng.unit() * 2.0 - 1.0
}

fn message(key: &str, with: Vec<Text>) -> Text {
    Text::translate(format!("message.{ID}.{key}"), with)
}

fn refuse(host: &mut dyn ServerHost, player: PlayerRef, key: &str, with: Vec<Text>) {
    let _ = player.action_bar(host, message(key, with));
}

/// The nearest telephone whose bell a player hears.
fn phone_near(host: &dyn ServerHost, player: PlayerRef) -> Option<Pos> {
    let phone = KEYS.get()?.phone;
    let level = player.level(host)?;
    let [x, y, z] = player.entity().position(host)?.map(|v| v.floor() as i32);
    let mut found: Option<(i32, Pos)> = None;
    for dy in -HEARS_UP..=HEARS_UP {
        for dx in -HEARS..=HEARS {
            for dz in -HEARS..=HEARS {
                let far = dx * dx + dy * dy + dz * dz;
                let pos = [x + dx, y + dy, z + dz];
                if found.is_none_or(|(f, _)| far < f) && level.block(host, pos) == Some(phone) {
                    found = Some((far, pos));
                }
            }
        }
    }
    found.map(|(_, pos)| pos)
}

pub fn has_radio(host: &mut dyn ServerHost, player: PlayerRef) -> bool {
    let radio = KEYS.get().map(|k| k.radio);
    let carried = player.inventory_slots(host).unwrap_or_default();
    carried.iter().any(|(_, s)| Some(s.item()) == radio)
        || kit::worn(host, Holder::Player(player.uuid()))
            .iter()
            .any(|id| id == "field_radio")
}

/// Whether words over the radio reach this player.
pub fn reached(host: &mut dyn ServerHost, player: PlayerRef) -> bool {
    has_radio(host, player) || phone_near(host, player).is_some()
}

pub fn compass(d: [f64; 2]) -> &'static str {
    const WAYS: [&str; 8] = [
        "south",
        "southwest",
        "west",
        "northwest",
        "north",
        "northeast",
        "east",
        "southeast",
    ];
    let turn = (-d[0]).atan2(d[1]).to_degrees().rem_euclid(360.0);
    WAYS[(turn / 45.0).round() as usize % 8]
}

/// Tells the caller's side, wherever a radio or a telephone is. `at` adds how far that is.
fn send(host: &mut dyn ServerHost, from: PlayerRef, line: &Text, at: Option<V3>) {
    let (Some(level), side) = (from.level(host), host.entity_team(from.entity())) else {
        return;
    };
    let name = Text::literal(from.name(host).unwrap_or_default());
    let mut rung = Vec::new();
    for player in host.players().server_players() {
        if player.level(host) != Some(level) || host.entity_team(player.entity()) != side {
            continue;
        }
        let Some(here) = player.entity().position(host) else {
            continue;
        };
        let radio = player == from || has_radio(host, player);
        let phone = if radio {
            None
        } else {
            phone_near(host, player)
        };
        if !radio && phone.is_none() {
            continue;
        }
        let said = match at.filter(|_| player != from) {
            Some(at) => {
                let d = [at[0] - here[0], at[2] - here[2]];
                let far = Text::literal(format!("{:.0}", d[0].hypot(d[1])));
                let way = Text::translate(format!("compass.{ID}.{}", compass(d)), Vec::new());
                message("radio_where", vec![name.clone(), line.clone(), far, way])
            }
            None => message("radio", vec![name.clone(), line.clone()]),
        };
        let _ = player.tell(host, said);
        let morse = format!("{ID}:radio.morse");
        match phone {
            Some(pos) if !rung.contains(&pos) => {
                rung.push(pos);
                let at = pos.map(|v| f64::from(v) + 0.5);
                let ring = format!("{ID}:radio.ring");
                level.play_sound(host, &ring, at, SoundSource::Blocks, 1.0, 1.0);
            }
            Some(_) => {}
            None => {
                level.play_sound(host, &morse, here, SoundSource::Players, 0.5, 1.0);
            }
        }
    }
    let mut spoken: Vec<V3> = rung.into_iter().map(spotting::middle).collect();
    spoken.extend(from.entity().position(host));
    spies::overheard(host, level, from, line, at, &spoken);
}

pub fn asked(player: PlayerRef, call: Call) {
    state().asks.push((player, call));
}

fn call(host: &mut dyn ServerHost, player: PlayerRef, call: &Call) -> Option<()> {
    let me = player.entity();
    let alive = LivingRef::new(me).health(host).is_some_and(|h| h > 0.0);
    if !alive || player.is_spectator(host) == Some(true) {
        return None;
    }
    let radio = has_radio(host, player);
    let what = usize::from(call.what);
    if !radio && phone_near(host, player).is_none() {
        refuse(host, player, "radio_needed", Vec::new());
        return None;
    }
    if let Some(words) = WORDS.get(what) {
        let at = me.position(host).filter(|_| what < WITH_PLACE);
        let line = Text::translate(format!("radio.{ID}.{words}"), Vec::new());
        send(host, player, &line, at);
        return Some(());
    }
    let n = what - WORDS.len();
    let keys = KEYS.get()?;
    // A telephone's wire does not reach the guns.
    if !radio {
        refuse(host, player, "radio_needed", Vec::new());
        return None;
    }
    let Some(mission) = MISSIONS.get(n) else {
        let target = target(host, player, call.mark).map(|(_, at)| at);
        battery::order(host, player, n - MISSIONS.len(), target);
        return Some(());
    };
    let id = player.uuid();
    let creative = player.is_creative(host) == Some(true);
    let left = {
        let st = state();
        st.called.get(&(id, n)).map_or(0, |at| at + WAITS - st.now)
    };
    if left > 0 && !creative {
        let left = Text::literal((left / 20 + 1).to_string());
        refuse(host, player, "radio_waits", vec![left]);
        return None;
    }
    let level = player.level(host)?;
    let Some((on, at)) = target(host, player, call.mark) else {
        refuse(host, player, "radio_no_target", Vec::new());
        return None;
    };
    let at = match mission.id {
        "heavy" if on.is_none() => behind_wall(host, level, me.position(host)?, at),
        _ => at,
    };
    let (item, count) = (keys.costs[n], mission.cost.1);
    if !creative {
        if bench::carried(host, player, &[item]) < count {
            let name = host.hover_name_text(&ItemStack::of(item));
            let what = name.unwrap_or_else(|_| Text::literal(String::new()));
            let with = vec![Text::literal(count.to_string()), what];
            refuse(host, player, "radio_costs", with);
            return None;
        }
        if !bench::take(host, player, &[item], count) {
            return None;
        }
    }
    let goods = if mission.id == "supplies" {
        goods(host, player)
    } else {
        Vec::new()
    };
    {
        let mut st = state();
        let began = st.now;
        st.called.insert((id, n), began);
        st.coming.push(Coming {
            on,
            level,
            at,
            mission: n,
            caller: id,
            began,
            goods,
        });
    }
    let line = Text::translate(format!("radio.{ID}.{}", mission.id), Vec::new());
    send(host, player, &line, Some(at));
    if mission.hurts {
        warn_near(host, player, level, at, mission.wide);
    }
    Some(())
}

/// The mark that something is called on, or what the player looks at.
fn target(host: &dyn ServerHost, player: PlayerRef, mark: i32) -> Option<(Option<EntityRef>, V3)> {
    if mark >= 0 {
        return spotting::marked(host, player, mark);
    }
    let me = player.entity();
    let (eye, [yaw, pitch]) = (me.eye_position(host)?, me.rotation(host)?);
    spotting::looked_at(host, player.level(host)?, me, eye, base::way([yaw, -pitch]))
}

/// The heavy shell comes down on the roof, not at the foot of the wall that was marked.
fn behind_wall(host: &dyn ServerHost, level: LevelRef, from: V3, at: V3) -> V3 {
    let (x, z) = (at[0] - from[0], at[2] - from[2]);
    let far = x.hypot(z).max(1e-6);
    let on = |by: f64| [at[0] + x / far * by, at[1] + 0.3, at[2] + z / far * by];
    let solid = |p: V3| {
        let state = level.block_state(host, p.map(|v| v.floor() as i32));
        state.is_some_and(|s| host.block_states().is_air(s) == Some(false))
    };
    if [0.3, 0.7, 1.1].iter().any(|by| solid(on(*by))) {
        on(2.6)
    } else {
        at
    }
}

/// Tells the caller who of their own side is too near.
pub fn warn_near(host: &mut dyn ServerHost, from: PlayerRef, level: LevelRef, at: V3, wide: f64) {
    let near = |p: &PlayerRef| -> Option<(f64, PlayerRef)> {
        let ours = p.level(host) == Some(level) && spotting::same_side(host, from, *p);
        let here = p.entity().position(host).filter(|_| ours)?;
        let far = (here[0] - at[0]).hypot(here[2] - at[2]);
        (far <= wide + WARNS).then_some((far, *p))
    };
    let all = host.players().server_players();
    let nearest = all
        .iter()
        .filter_map(near)
        .min_by(|a, b| a.0.total_cmp(&b.0));
    if let Some((far, who)) = nearest {
        let far = Text::literal(format!("{far:.0}"));
        if who == from {
            refuse(host, from, "danger_you", vec![far]);
        } else {
            let name = Text::literal(who.name(host).unwrap_or_default());
            refuse(host, from, "danger_close", vec![name, far]);
        }
    }
}

/// Each player hears of what comes for their side.
fn tell(host: &mut dyn ServerHost, now: i64) {
    let Some(ch) = net::channels() else { return };
    let coming: Vec<_> = {
        let st = state();
        let all = st
            .coming
            .iter()
            .map(|c| (c.level, c.caller, strike(c, now)));
        all.collect()
    };
    if coming.is_empty() && state().told.is_empty() {
        return;
    }
    for player in host.players().server_players() {
        let level = player.level(host);
        let ours = coming.iter().filter(|(l, by, _)| {
            let same = |o: PlayerRef| spotting::same_side(host, player, o);
            level == Some(*l) && (*by == player.uuid() || host.player(*by).is_some_and(same))
        });
        let strikes = Strikes {
            all: ours.map(|(_, _, s)| s.clone()).collect(),
        };
        let id = player.uuid();
        let told = state().told.contains_key(&id);
        if strikes.all.is_empty() && !told {
            continue;
        }
        let _ = ch.strikes.send(host, player, &strikes);
        let mut st = state();
        if strikes.all.is_empty() {
            st.told.remove(&id);
        } else {
            st.told.insert(id, strikes);
        }
    }
}

fn strike(c: &Coming, now: i64) -> Strike {
    Strike {
        what: c.mission as u8,
        x: c.at[0] as f32,
        y: c.at[1] as f32,
        z: c.at[2] as f32,
        wide: MISSIONS[c.mission].wide as f32,
        left: (COMES - (now - c.began)) as i32,
    }
}

/// Rounds for the guns that the caller carries, and what every soldier needs.
fn goods(host: &dyn ServerHost, player: PlayerRef) -> Vec<ItemStack> {
    let Some(keys) = KEYS.get() else {
        return Vec::new();
    };
    let slots = player.inventory_slots(host).unwrap_or_default();
    let mut rounds: Vec<ItemKey> = Vec::new();
    for gun in slots.iter().filter_map(|(_, s)| items::gun(s)) {
        if let Some(plain) = gun.rounds_of(Load::Ball)
            && !rounds.contains(&plain)
        {
            rounds.push(plain);
        }
    }
    rounds.truncate(2);
    if rounds.is_empty() {
        rounds.push(keys.round);
    }
    let rounds = rounds.into_iter().flat_map(|r| [(r, 64), (r, 64)]);
    let all = rounds.chain(keys.goods.iter().copied());
    all.filter_map(|(item, n)| ItemStack::new(item, n))
        .collect()
}

/// The first solid thing under the sky at this place.
fn ground(host: &dyn ServerHost, level: LevelRef, at: V3) -> V3 {
    let top = [at[0], at[1] + 30.0, at[2]];
    let low = [at[0], at[1] - 20.0, at[2]];
    let hit = level.clip(host, top, low, ClipBlock::Collider, ClipFluid::Any);
    hit.filter(|c| !c.miss).map_or(at, |c| c.location)
}

/// What has been called in does its work. False when it is done.
fn come(host: &mut dyn ServerHost, c: &Coming, now: i64) -> bool {
    let age = now - c.began;
    let mission = MISSIONS[c.mission].id;
    if age == WHISTLES && mission != "supplies" {
        let whistle = format!("{ID}:radio.incoming");
        c.level
            .play_sound(host, &whistle, c.at, SoundSource::Blocks, 5.0, 1.0);
    }
    if age < COMES {
        return true;
    }
    let near = |c: &Coming| -> V3 {
        [
            c.at[0] + random() * STRAYS,
            c.at[1],
            c.at[2] + random() * STRAYS,
        ]
    };
    match mission {
        "barrage" => {
            let n = age - COMES;
            if n % SHELL_EVERY == 0 {
                let [x, y, z] = near(c);
                let from = [x, y + FROM, z];
                artillery::rain(host, c.level, "field_shell_he", from, SHELL_SPEED, c.caller);
            }
            n < SHELL_EVERY * (SHELLS - 1)
        }
        "star" | "heavy" => {
            let (shell, up) = match mission {
                "star" => ("field_shell_star", FROM),
                _ => ("heavy_shell_he", FROM * 1.5),
            };
            let from = [c.at[0], c.at[1] + up, c.at[2]];
            artillery::rain(host, c.level, shell, from, SHELL_SPEED * 1.4, c.caller);
            false
        }
        "gas" => {
            let n = age - COMES;
            if n % SHELL_EVERY == 0 {
                let [x, y, z] = near(c);
                let from = [x, y + FROM, z];
                artillery::rain(
                    host,
                    c.level,
                    "field_shell_gas",
                    from,
                    SHELL_SPEED,
                    c.caller,
                );
            }
            n < SHELL_EVERY * 2
        }
        "smoke" => {
            for _ in 0..4 {
                let at = ground(host, c.level, near(c));
                let at = [at[0], at[1] + 0.6, at[2]];
                thrown::let_out(host, c.level, Kind::Smoke, at, c.caller);
            }
            false
        }
        _ => {
            drop_crate(host, c);
            false
        }
    }
}

/// A crate under a parachute: only a picture, until it is down and becomes a real one.
fn drop_crate(host: &mut dyn ServerHost, c: &Coming) {
    let text = |s: &str| Tag::String(s.into());
    let map = |all: Vec<(&str, Tag)>| -> Tag {
        let all = all.into_iter().map(|(k, v)| (k.into(), v));
        Tag::Compound(all.collect::<Compound>())
    };
    let floats = |all: &[f32]| Tag::List(all.iter().map(|v| Tag::Float(v.to_bits())).collect());
    let looks = map(vec![(
        "minecraft:item_model",
        text("trenchline:supply_drop"),
    )]);
    let shown = map(vec![
        ("id", text("minecraft:stick")),
        ("count", Tag::Int(1)),
        ("components", looks),
    ]);
    let twice = map(vec![
        ("left_rotation", floats(&[0.0, 0.0, 0.0, 1.0])),
        ("right_rotation", floats(&[0.0, 0.0, 0.0, 1.0])),
        ("translation", floats(&[0.0, HANGS, 0.0])),
        ("scale", floats(&[2.0; 3])),
    ]);
    let data = [
        ("item", shown),
        ("item_display", text("none")),
        ("view_range", Tag::Float(4.0f32.to_bits())),
        ("teleport_duration", Tag::Int(3)),
        ("Tags", Tag::List([text(DROP)].into_iter().collect())),
        ("transformation", twice),
    ];
    let data: Compound = data.into_iter().map(|(k, v)| (k.into(), v)).collect();
    let on = ground(host, c.level, c.at);
    let to = [on[0].floor() + 0.5, on[1], on[2].floor() + 0.5];
    let at = [to[0], to[1] + DROPS_FROM, to[2]];
    let kind = "minecraft:item_display";
    let entity = host.summon(c.level.dimension_id(), kind, at, data);
    let Some(entity) = entity.and_then(|id| host.entity(id)) else {
        eprintln!("trenchline: no supply crate at {at:?}");
        return;
    };
    let opens = format!("{ID}:kit.canopy");
    c.level
        .play_sound(host, &opens, at, SoundSource::Blocks, 4.0, 0.7);
    state().drops.push(Drop {
        entity,
        level: c.level,
        at,
        ground: to[1],
        goods: c.goods.clone(),
    });
}

/// Sinks a little further. False when it is down.
fn sink(host: &mut dyn ServerHost, d: &mut Drop) -> bool {
    d.at[1] -= SINKS;
    if d.at[1] > d.ground {
        d.entity.teleport_to(host, d.at, None);
        return true;
    }
    d.entity.discard(host);
    let [x, y, z] = [d.at[0], d.ground + 0.01, d.at[2]].map(|v| v.floor() as i32);
    let states = ["minecraft:air", "trenchline:ammo_crate"].map(|id| host.block_state_id(id));
    let [Some(air), Some(crate_state)] = states else {
        return false;
    };
    let mut free = (0..4).map(|up| [x, y + up, z]);
    let pos = free.find(|p| d.level.block_state(host, *p) == Some(air));
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    let placed = pos.filter(|p| d.level.set_block(host, *p, crate_state, flags) == Ok(true));
    let mut goods = std::mem::take(&mut d.goods);
    if let Some(pos) = placed {
        let level = d.level;
        for (slot, stack) in goods.iter().enumerate() {
            let place = ItemPlace::BlockEntity {
                level,
                pos,
                side: None,
                slot,
            };
            let (kind, n) = (ItemResource::of(stack), stack.count());
            let _ = host.transaction(|host, tx| match place.insert(host, tx, &kind, n) {
                put if put == n => Ok(()),
                _ => Err(()),
            });
        }
        goods.clear();
        let lands = "minecraft:block.wood.place";
        let at = pos.map(|v| f64::from(v) + 0.5);
        level.play_sound(host, lands, at, SoundSource::Blocks, 2.0, 0.6);
    }
    // No room for a crate: what was in it lies there.
    for stack in goods {
        let [x, y, z] = d.at;
        let _ = d.level.spawn_item(host, x, y + 1.0, z, stack, 10);
    }
    false
}

/// Pictures of crates that a stopped server left in the air.
fn clear_lost(host: &mut dyn ServerHost) {
    let ours: Vec<EntityRef> = state().drops.iter().map(|d| d.entity).collect();
    for player in host.players().server_players() {
        let (Some(level), Some(at)) = (player.level(host), player.entity().position(host)) else {
            continue;
        };
        let near = level.entities_in(host, at.map(|v| v - 64.0), at.map(|v| v + 64.0));
        for e in near.unwrap_or_default() {
            let lost =
                !ours.contains(&e) && e.tags(host).is_some_and(|t| t.iter().any(|t| t == DROP));
            if lost {
                e.discard(host);
            }
        }
    }
}

pub fn tick(host: &mut dyn ServerHost) {
    let (now, asks, coming, drops) = {
        let mut st = state();
        st.now += 1;
        let st = &mut *st;
        (
            st.now,
            std::mem::take(&mut st.asks),
            std::mem::take(&mut st.coming),
            std::mem::take(&mut st.drops),
        )
    };
    let mut still = Vec::new();
    for mut c in coming {
        // Until it is on its way down, it goes with whom it was called on.
        if now - c.began < WHISTLES {
            c.at = c.on.and_then(|e| e.position(host)).unwrap_or(c.at);
        }
        if come(host, &c, now) {
            still.push(c);
        }
    }
    state().coming.append(&mut still);
    let mut falling: Vec<Drop> = Vec::new();
    for mut d in drops {
        if sink(host, &mut d) {
            falling.push(d);
        }
    }
    state().drops.append(&mut falling);
    if now % 200 == 0 {
        clear_lost(host);
    }
    for (player, ask) in asks {
        call(host, player, &ask);
    }
    if now % TELLS == 0 {
        tell(host, now);
    }
}

pub fn stop() {
    let mut st = state();
    st.asks.clear();
    st.coming.clear();
    st.drops.clear();
    st.called.clear();
    st.told.clear();
}

struct Radio;

#[mod_api::horizon_part]
impl ItemPart for Radio {
    fn use_item(&self, host: HostSide, _: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        if let HostSide::Client(_) = host {
            client::radio::ask_open(false);
        }
        Some(InteractionResult::Success)
    }
}

/// The player's own game opens the page: see `base::clicked`.
struct Phone;

#[mod_api::horizon_part]
impl BlockPart for Phone {
    fn use_without_item(
        &self,
        _: &mut dyn ServerHost,
        _: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        Some(InteractionResult::Success)
    }
}

pub fn register(r: &mut dyn Registrar) {
    let ours = |path: &str| format!("{ID}:{path}");
    let (radio, phone) = (
        r.item_key(&ours("field_radio")),
        r.block_key(&ours("field_telephone")),
    );
    let costs = MISSIONS.iter().map(|m| r.item_key(m.cost.0)).collect();
    let goods = [
        ("bandage", 8),
        ("field_rations", 8),
        ("mills_bomb", 4),
        ("medkit", 1),
    ];
    let goods = goods.map(|(id, n)| (r.item_key(&ours(id)), n));
    let _ = KEYS.set(Keys {
        radio,
        phone,
        costs,
        goods: goods.into(),
        round: r.item_key(&ours("rifle_round")),
    });
    r.item_part(radio, Radio);
    r.block_part(phone, Phone);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_compass_points_as_the_world_does() {
        assert_eq!(compass([0.0, -9.0]), "north");
        assert_eq!(compass([9.0, 0.0]), "east");
        assert_eq!(compass([0.0, 9.0]), "south");
        assert_eq!(compass([-9.0, -9.0]), "northwest");
    }
}
