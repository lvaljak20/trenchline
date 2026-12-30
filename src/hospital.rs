//! The field hospital: a stretcher that carries the wounded off, the Operating Table that makes them
//! whole, and the Medicine Cabinet that looks after everyone near it.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};

use mod_api::{
    AttributeModifier, AttributeOperation, BlockKey, BlockPart, Compound, EffectKey, EntityRef,
    EntityTypeKey, Host, HostSide, HostTransaction, Identifier, InteractionResult, ItemKey,
    ItemPart, ItemPlace, ItemResource, LevelRef, LivingRef, MobRef, ModifierLifetime, ParticleKey,
    ParticleOptions, PlayerRef, Registrar, ServerHost, SoundSource, Tag, Text, UseItemEvent,
    UseItemOnEvent, UseWithoutItemEvent,
};

use crate::engine::ballistics::{self, V3};
use crate::{ID, client, downed, kit, net, server};

type Pos = [i32; 3];

/// Who may lie on a stretcher besides players. Nobody asks them.
pub const PATIENTS: [&str; 8] = [
    "minecraft:villager",
    "minecraft:wandering_trader",
    "minecraft:wolf",
    "minecraft:cat",
    "minecraft:pig",
    "minecraft:sheep",
    "minecraft:goat",
    "minecraft:fox",
];
pub const BAG: &str = "medics_bag";
const STRETCHER: &str = "stretcher";
const TAG: &str = "trenchline_stretcher";
/// How far behind the carrier the stretcher's middle is, and how high over their feet.
const BEHIND: f64 = 1.75;
const HIGH: f64 = 0.72;
/// A player rides this much higher than the picture is, to look out over the canvas.
pub const RAISED: f64 = 0.55;
/// Ticks between two messages of how it is turned.
pub const SAYS: i64 = 2;
/// Degrees a tick that it swings round after one who turned.
const SWINGS: f64 = 9.0;
/// The carrier's hands are full.
const SLOWER: f64 = -0.25;
/// How near one must be to lift someone.
const REACH: f64 = 4.0;
/// An operation's length in ticks, and how near its table everyone must stay.
const OPERATES: i32 = 80;
const TABLE_NEAR: f64 = 4.0;
const TABLE_HIGH: f64 = 1.0;
/// How far a cabinet reaches, in blocks, how often it heals half a heart and how much a bandage does.
const CARES: i32 = 5;
const CARE: i64 = 40;
const PER_BANDAGE: i32 = 8;
const CABINET_SLOTS: usize = 27;

struct Keys {
    stretcher: ItemKey,
    table: BlockKey,
    cabinet: BlockKey,
    /// What an operation uses up: the first of these that is there.
    supplies: [ItemKey; 3],
    harm: Vec<EffectKey>,
    heart: ParticleKey,
    people: [EntityTypeKey; 2],
}

static KEYS: OnceLock<Keys> = OnceLock::new();

struct Load {
    carrier: u128,
    patient: EntityRef,
    /// When the patient is a player.
    player: Option<u128>,
    litter: EntityRef,
    level: LevelRef,
    at: V3,
    /// The table it lies on, while the patient is operated on.
    table: Option<Pos>,
}

struct Operation {
    patient: EntityRef,
    surgeon: u128,
    level: LevelRef,
    pos: Pos,
    left: i32,
}

enum Ask {
    /// The stretcher was used, on this one or on whom the player looks at.
    Lift(u128, Option<EntityRef>),
    Operate(u128, Pos),
}

#[derive(Default)]
struct State {
    now: i64,
    asks: Vec<Ask>,
    loads: Vec<Load>,
    operations: Vec<Operation>,
    /// How much healing each cabinet's last bandage still has in it.
    open: HashMap<(LevelRef, Pos), i32>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

fn message(key: &str) -> Text {
    Text::translate(format!("message.{ID}.{key}"), Vec::new())
}

fn tell(host: &mut dyn ServerHost, player: PlayerRef, key: &str) {
    let _ = player.action_bar(host, message(key));
}

fn far(a: V3, b: V3) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt()
}

fn player_of(host: &dyn ServerHost, entity: EntityRef) -> Option<PlayerRef> {
    let all = host.players().server_players();
    all.into_iter().find(|p| p.entity() == entity)
}

fn middle(pos: Pos) -> V3 {
    pos.map(|v| f64::from(v) + 0.5)
}

/// Whether a click on this block works it. A gun must not aim then.
pub fn is_used(block: BlockKey) -> bool {
    KEYS.get().is_some_and(|k| k.table == block)
}

/// Whether this player lies on a stretcher. Their time does not run out there.
pub fn carried(player: u128) -> bool {
    state().loads.iter().any(|l| l.player == Some(player))
}

pub fn holds_stretcher(host: &dyn Host, player: PlayerRef) -> bool {
    let living = LivingRef::new(player.entity());
    let held = living.hand_item(host, mod_api::Hand::Main);
    held.is_some_and(|s| KEYS.get().is_some_and(|k| s.item() == k.stretcher))
}

// ---------------------------------------------------------------- the stretcher

/// Someone who can lie on a stretcher was clicked with one in the hand.
pub fn clicked(player: PlayerRef, patient: EntityRef) {
    state().asks.push(Ask::Lift(player.uuid(), Some(patient)));
}

struct Stretcher;

#[mod_api::horizon_part]
impl ItemPart for Stretcher {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        if event.hand != mod_api::Hand::Main {
            return None;
        }
        match host {
            HostSide::Client(host) => {
                let before = client::prone::before_wounded(host);
                Some(match before {
                    true => InteractionResult::Success,
                    false => InteractionResult::Consume,
                })
            }
            HostSide::Server(_) => {
                state().asks.push(Ask::Lift(event.player, None));
                Some(InteractionResult::Success)
            }
        }
    }
}

fn lift(host: &mut dyn ServerHost, id: u128, patient: Option<EntityRef>) -> Option<()> {
    let player = host.player(id)?;
    let held = {
        let mut st = state();
        let at = st.loads.iter().position(|l| l.carrier == id);
        at.map(|i| st.loads.swap_remove(i))
    };
    if let Some(load) = held {
        if load.table.is_some() {
            // The surgeon is not done.
            state().loads.push(load);
            return None;
        }
        put_down(host, load);
        return Some(());
    }
    if downed::is(id) || player.is_spectator(host) == Some(true) {
        return None;
    }
    let level = player.level(host)?;
    let me = player.entity();
    let (eye, [yaw, pitch]) = (me.eye_position(host)?, me.rotation(host)?.map(f64::from));
    let look = ballistics::look(yaw, pitch);
    let wounded = || {
        let all = level.online_players(host).unwrap_or_default();
        all.into_iter().find(|p| {
            let at = p.entity().position(host);
            p.uuid() != id
                && downed::is(p.uuid())
                && at.is_some_and(|at| ballistics::points_at(eye, look, at, true))
        })
    };
    let friend = match patient {
        Some(_) => None,
        None => wounded(),
    };
    let Some(patient) = patient.or(friend.map(|f| f.entity())) else {
        tell(host, player, "stretcher_empty");
        return None;
    };
    if patient.is_passenger(host) != Some(false)
        || patient.is_vehicle(host) == Some(true)
        || far(patient.position(host)?, me.position(host)?) > REACH
    {
        return None;
    }
    let at = trails(me.position(host)?, None, yaw);
    let person = friend.is_none() && is_person(host, patient);
    let raised = if friend.is_some() { RAISED } else { 0.0 };
    let litter = show(host, level, at, yaw as f32, person, raised)?;
    if friend.is_none() {
        let _ = MobRef::new(patient).set_ai_paused(host, true);
        patient.set_rotation(host, yaw as f32, 0.0);
    }
    if !patient.start_riding(host, litter, true) {
        litter.discard(host);
        wake(host, patient, friend.is_some());
        return None;
    }
    if friend.is_none() {
        rest(host, patient, true);
    }
    if !kit::wears(id, BAG) {
        slow(host, player, true);
    }
    state().loads.push(Load {
        carrier: id,
        patient,
        player: friend.map(|f| f.uuid()),
        litter,
        level,
        at,
        table: None,
    });
    if let Some(friend) = friend {
        // They lie on their back now, and do not crawl.
        server::lie(host, friend, false);
    }
    let sound = "minecraft:item.armor.equip_leather";
    level.play_sound(host, sound, at, SoundSource::Players, 1.0, 0.8);
    tell(host, player, "stretcher_lifted");
    Some(())
}

/// Where the stretcher is that someone pulls: as far behind as its poles are long, where it was.
fn trails(carrier: V3, was: Option<V3>, yaw: f64) -> V3 {
    let (sin, cos) = yaw.to_radians().sin_cos();
    let mut way = [sin, -cos];
    if let Some(was) = was {
        let d = [was[0] - carrier[0], was[2] - carrier[2]];
        let long = d[0].hypot(d[1]);
        if long > 0.05 {
            way = d.map(|v| v / long);
            // One who turns round pulls it round too, rather than pushing it ahead.
            if way[0] * sin - way[1] * cos < 0.5 {
                let left = way[0] * -cos - way[1] * sin < 0.0;
                let (s, c) = if left { -SWINGS } else { SWINGS }.to_radians().sin_cos();
                way = [way[0] * c - way[1] * s, way[0] * s + way[1] * c];
            }
        }
    }
    // It comes up a step softly.
    let to = carrier[1] + HIGH;
    let high = was.map_or(to, |w| w[1] + (to - w[1]).clamp(-0.35, 0.35));
    let high = if (high - to).abs() > 2.0 { to } else { high };
    [
        carrier[0] + way[0] * BEHIND,
        high,
        carrier[2] + way[1] * BEHIND,
    ]
}

fn show(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: V3,
    yaw: f32,
    person: bool,
    raised: f64,
) -> Option<EntityRef> {
    let looks = match person {
        true => "trenchline:stretcher_patient",
        false => "trenchline:stretcher_open",
    };
    let text = |s: &str| Tag::String(s.into());
    let floats = |all: &[f32]| Tag::List(all.iter().map(|v| Tag::Float(v.to_bits())).collect());
    let looks = Compound::from([("minecraft:item_model".into(), text(looks))]);
    let shown = Compound::from([
        ("id".into(), text("minecraft:stick")),
        ("count".into(), Tag::Int(1)),
        ("components".into(), Tag::Compound(looks)),
    ]);
    let lower = Compound::from([
        ("translation".into(), floats(&[0.0, -raised as f32, 0.0])),
        ("left_rotation".into(), floats(&[0.0, 0.0, 0.0, 1.0])),
        ("scale".into(), floats(&[1.0; 3])),
        ("right_rotation".into(), floats(&[0.0, 0.0, 0.0, 1.0])),
    ]);
    let data = Compound::from([
        ("item".into(), Tag::Compound(shown)),
        ("item_display".into(), text("none")),
        ("transformation".into(), Tag::Compound(lower)),
        ("teleport_duration".into(), Tag::Int(2)),
        ("Rotation".into(), floats(&[yaw, 0.0])),
        ("Tags".into(), Tag::List([text(TAG)].into_iter().collect())),
    ]);
    let id = host.summon(level.dimension_id(), "minecraft:item_display", at, data)?;
    host.entity(id)
}

fn slow(host: &mut dyn ServerHost, player: PlayerRef, on: bool) {
    const SPEED: &str = "minecraft:movement_speed";
    let Ok(id) = Identifier::parse(&format!("{ID}:carries")) else {
        return;
    };
    let living = LivingRef::new(player.entity());
    if on {
        let by = AttributeModifier::new(id, SLOWER, AttributeOperation::AddMultipliedTotal);
        living.replace_attribute_modifier(host, SPEED, by, ModifierLifetime::Transient);
    } else {
        living.remove_attribute_modifier(host, SPEED, &id);
    }
}

/// Whether it is one of those who lie under a blanket.
fn is_person(host: &dyn Host, patient: EntityRef) -> bool {
    let keys = KEYS.get();
    let kind = patient.kind(host);
    keys.zip(kind)
        .is_some_and(|(k, kind)| k.people.contains(&kind))
}

/// The game draws a beast or villager lying only in a bed. So the stretcher's picture shows
/// a villager under a blanket and the real one is not seen, and a dog or cat sits.
fn rest(host: &mut dyn ServerHost, patient: EntityRef, on: bool) {
    if is_person(host, patient) {
        patient.set_invisible(host, on);
    } else {
        LivingRef::new(patient).set_in_sitting_pose(host, on);
    }
}

fn wake(host: &mut dyn ServerHost, patient: EntityRef, player: bool) {
    if !player {
        rest(host, patient, false);
        let _ = MobRef::new(patient).set_ai_paused(host, false);
    }
}

/// The patient is on the ground again: where the stretcher was, or at the carrier's feet where
/// there is no room.
fn put_down(host: &mut dyn ServerHost, load: Load) {
    let carrier = host.player(load.carrier);
    if let Some(player) = carrier {
        slow(host, player, false);
    }
    load.patient.stop_riding(host);
    load.litter.discard(host);
    wake(host, load.patient, load.player.is_some());
    let mut at = load.at;
    at[1] -= HIGH;
    let feet = carrier
        .filter(|p| p.level(host) == Some(load.level))
        .and_then(|p| p.entity().position(host));
    let room = |[x, y, z]: V3| {
        let room = [x - 0.3, y + 0.05, z - 0.3, x + 0.3, y + 1.7, z + 0.3];
        load.level.has_collisions(host, room) == Some(false)
    };
    if let Some(pos) = load.table {
        // Beside the table, and not where the surgeon stands.
        let [x, y, z] = middle(pos);
        let beside = [[1.1, 0.0], [-1.1, 0.0], [0.0, 1.1], [0.0, -1.1]];
        let mut beside = beside.map(|[dx, dz]| [x + dx, y - 0.5, z + dz]).into_iter();
        let free = beside.find(|at| room(*at) && feet.is_none_or(|f| far(f, *at) > 0.9));
        at = free.or(feet).unwrap_or(at);
    } else if !room(at) {
        at = feet.unwrap_or(at);
    }
    let _ = load.patient.teleport_to(host, at, None);
    let sound = "minecraft:block.wool.place";
    load.level
        .play_sound(host, sound, at, SoundSource::Players, 1.0, 0.8);
}

/// Puts the stretcher where it is now, and tells the others how one lies on it.
fn place(host: &mut dyn ServerHost, load: &Load, yaw: f32) {
    let up = if load.player.is_some() { RAISED } else { 0.0 };
    let [x, y, z] = load.at;
    let _ = load
        .litter
        .teleport_to(host, [x, y + up, z], Some([yaw, 0.0]));
    if load.player.is_none() || state().now % SAYS != 0 {
        return;
    }
    let Some(ch) = net::channels() else { return };
    let who = load.patient.id() as i32;
    for other in load.level.online_players(host).unwrap_or_default() {
        let _ = ch.borne.send(host, other, &net::Borne { who, yaw });
    }
}

/// Moves a stretcher after its carrier. False when nobody carries it any more.
fn carry(host: &mut dyn ServerHost, load: &mut Load) -> bool {
    if load.patient.vehicle(host) != Some(load.litter) {
        return false;
    }
    if let Some(pos) = load.table {
        let [x, y, z] = pos.map(f64::from);
        load.at = [x + 0.5, y + TABLE_HIGH, z + 0.5];
        let turn = crate::base::turned(host, load.level, pos);
        place(host, load, turn + 90.0);
        return load.level.block(host, pos).is_some_and(is_used);
    }
    let Some(player) = host.player(load.carrier) else {
        return false;
    };
    let me = player.entity();
    let (Some(at), Some([yaw, _])) = (me.position(host), me.rotation(host)) else {
        return false;
    };
    let goes_on = player.level(host) == Some(load.level)
        && holds_stretcher(host, player)
        && !downed::is(load.carrier)
        && LivingRef::new(me).alive(host) != Some(false)
        && far(at, load.at) < 12.0;
    if !goes_on {
        return false;
    }
    load.at = trails(at, Some(load.at), f64::from(yaw));
    let way = [at[0] - load.at[0], at[2] - load.at[2]];
    let yaw = (-way[0]).atan2(way[1]).to_degrees() as f32;
    place(host, load, yaw);
    if load.player.is_none() {
        load.patient.set_rotation(host, yaw, 0.0);
    }
    true
}

/// Stretchers that a stopped server left in the world.
fn clear_lost(host: &mut dyn ServerHost) {
    let ours: Vec<EntityRef> = state().loads.iter().map(|l| l.litter).collect();
    for player in host.players().server_players() {
        let (Some(level), Some(at)) = (player.level(host), player.entity().position(host)) else {
            continue;
        };
        let near = level.entities_in(host, at.map(|v| v - 32.0), at.map(|v| v + 32.0));
        for e in near.unwrap_or_default() {
            let tagged = e.tags(host).is_some_and(|t| t.iter().any(|t| t == TAG));
            if tagged && !ours.contains(&e) {
                for rider in e.passengers(host).unwrap_or_default() {
                    rider.stop_riding(host);
                    let kind = player_of(host, rider).is_some();
                    wake(host, rider, kind);
                }
                e.discard(host);
            }
        }
    }
}

// ---------------------------------------------------------------- the operating table

struct Table;

#[mod_api::horizon_part]
impl BlockPart for Table {
    fn use_item_on(
        &self,
        _: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let ask = Ask::Operate(event.click.player, event.click.pos);
        state().asks.push(ask);
        Some(InteractionResult::Success)
    }

    fn use_without_item(
        &self,
        _: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let ask = Ask::Operate(event.click.player, event.click.pos);
        state().asks.push(ask);
        Some(InteractionResult::Success)
    }
}

fn cells(at: V3, wide: i32) -> impl Iterator<Item = Pos> {
    let [x, y, z] = at.map(|v| v.floor() as i32);
    (-2..=2).flat_map(move |dy| {
        (-wide..=wide).flat_map(move |dx| (-wide..=wide).map(move |dz| [x + dx, y + dy, z + dz]))
    })
}

fn cabinets(host: &dyn ServerHost, level: LevelRef, at: V3, wide: i32) -> Vec<Pos> {
    let Some(keys) = KEYS.get() else {
        return Vec::new();
    };
    cells(at, wide)
        .filter(|p| level.block(host, *p) == Some(keys.cabinet))
        .collect()
}

/// Takes one of this item out of a cabinet.
fn take_out(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, item: ItemKey) -> bool {
    for slot in 0..CABINET_SLOTS {
        let place = ItemPlace::BlockEntity {
            level,
            pos,
            side: None,
            slot,
        };
        let Some(stack) = place.stack(host).filter(|s| s.item() == item) else {
            continue;
        };
        let kind = ItemResource::of(&stack);
        let taken = host.transaction(|host, tx| match place.extract(host, tx, &kind, 1) {
            1 => Ok(()),
            _ => Err(()),
        });
        if taken.is_ok() {
            return true;
        }
    }
    false
}

/// Uses up what an operation needs, from the surgeon's pack or a cabinet near the table.
fn supplies(host: &mut dyn ServerHost, player: PlayerRef, level: LevelRef, pos: Pos) -> bool {
    let Some(keys) = KEYS.get() else {
        return false;
    };
    if player.is_creative(host) == Some(true) {
        return true;
    }
    let near = cabinets(host, level, middle(pos), CARES);
    for item in keys.supplies {
        if server::ammo(host, player, item) > 0 {
            server::take_ammo(host, player, item, 1);
            return true;
        }
        for cabinet in &near {
            if take_out(host, level, *cabinet, item) {
                return true;
            }
        }
    }
    false
}

/// Whom an operation is for: who lies on the stretcher, else a wounded friend near the table, else
/// oneself.
fn operate(host: &mut dyn ServerHost, id: u128, pos: Pos) -> Option<()> {
    let player = host.player(id)?;
    let level = player.level(host)?;
    let busy = {
        let st = state();
        let mut all = st.operations.iter();
        all.any(|o| o.level == level && o.pos == pos || o.surgeon == id)
    };
    if busy || downed::is(id) || player.is_spectator(host) == Some(true) {
        return None;
    }
    let carried = {
        let st = state();
        st.loads.iter().find(|l| l.carrier == id).map(|l| l.patient)
    };
    let wounded = || {
        let all = level.online_players(host).unwrap_or_default();
        let mut hurt = all.into_iter().filter(|p| downed::is(p.uuid()));
        hurt.find(|p| {
            let at = p.entity().position(host);
            at.is_some_and(|at| far(at, middle(pos)) <= TABLE_NEAR)
        })
    };
    let patient = carried.or_else(|| wounded().map(|p| p.entity()));
    let patient = patient.unwrap_or(player.entity());
    let living = LivingRef::new(patient);
    let well = living.health(host)? >= living.max_health(host)? - 0.01;
    let ill = || {
        let harm = &KEYS.get()?.harm;
        let has = harm.iter().any(|e| living.effect(host, *e).is_some());
        has.then_some(())
    };
    let down = player_of(host, patient).is_some_and(|p| downed::is(p.uuid()));
    if well && ill().is_none() && !down {
        tell(host, player, "table_well");
        return None;
    }
    if !supplies(host, player, level, pos) {
        tell(host, player, "table_needs");
        return None;
    }
    let mut st = state();
    if let Some(load) = st.loads.iter_mut().find(|l| l.carrier == id) {
        load.table = Some(pos);
    }
    st.operations.push(Operation {
        patient,
        surgeon: id,
        level,
        pos,
        left: OPERATES,
    });
    Some(())
}

/// Goes on with an operation. False when it is over, one way or the other.
fn cut(host: &mut dyn ServerHost, o: &mut Operation) -> bool {
    let near = |e: EntityRef| {
        let at = e.position(host);
        e.level(host) == Some(o.level) && at.is_some_and(|at| far(at, middle(o.pos)) <= TABLE_NEAR)
    };
    let surgeon = host.player(o.surgeon);
    let stays = surgeon.is_some_and(|s| near(s.entity()) && !downed::is(o.surgeon))
        // One on a stretcher was behind the surgeon until now.
        && (near(o.patient) || o.left > OPERATES - 10)
        && LivingRef::new(o.patient).alive(host) != Some(false)
        && o.level.block(host, o.pos).is_some_and(is_used);
    if !stays {
        if let Some(surgeon) = surgeon {
            tell(host, surgeon, "table_left");
        }
        return false;
    }
    o.left -= 1;
    let at = middle(o.pos);
    if o.left % 16 == 0 && o.left > 0 {
        let sounds = [
            "minecraft:item.armor.equip_leather",
            "minecraft:entity.sheep.shear",
            "minecraft:item.bottle.fill",
        ];
        let sound = sounds[(o.left / 16) as usize % sounds.len()];
        o.level
            .play_sound(host, sound, at, SoundSource::Players, 0.7, 1.2);
        if let Some(surgeon) = surgeon {
            let done = 5 - (o.left / 16).min(5);
            let bar = "■".repeat(done as usize) + &"□".repeat(5 - done as usize);
            let line = Text::translate(
                format!("message.{ID}.table_works"),
                vec![Text::literal(bar)],
            );
            let _ = surgeon.action_bar(host, line);
        }
    }
    if o.left > 0 {
        return true;
    }
    if let Some(surgeon) = surgeon {
        cure(host, o.patient, surgeon);
    }
    false
}

/// Full health, and nothing bad left in the blood.
fn cure(host: &mut dyn ServerHost, patient: EntityRef, surgeon: PlayerRef) {
    let Some(keys) = KEYS.get() else { return };
    let saved = player_of(host, patient);
    if let Some(friend) = saved.filter(|p| p.uuid() != surgeon.uuid()) {
        downed::save(host, surgeon, friend, true);
    }
    let living = LivingRef::new(patient);
    if let Some(all) = living.max_health(host) {
        living.set_health(host, all);
    }
    for effect in &keys.harm {
        living.remove_effect(host, *effect);
    }
    if saved.is_some_and(|p| p.uuid() == surgeon.uuid()) {
        tell(host, surgeon, "table_done");
    }
    if let (Some(level), Some([x, y, z])) = (patient.level(host), patient.position(host)) {
        let hearts = ParticleOptions::simple(keys.heart);
        let at = [x, y + 1.2, z];
        level.send_particles(host, &hearts, None, at, [0.35, 0.3, 0.35], 0.0, 6);
        let sound = "minecraft:block.brewing_stand.brew";
        level.play_sound(host, sound, at, SoundSource::Players, 0.8, 1.3);
    }
}

// ---------------------------------------------------------------- the medicine cabinet

/// Half a heart for one who is hurt near a cabinet with bandages in it.
fn care(host: &mut dyn ServerHost, player: PlayerRef) -> Option<()> {
    let keys = KEYS.get()?;
    let living = LivingRef::new(player.entity());
    let (has, all) = (living.health(host)?, living.max_health(host)?);
    if has <= 0.0
        || has >= all
        || downed::is(player.uuid())
        || player.is_creative(host) == Some(true)
        || player.is_spectator(host) == Some(true)
    {
        return None;
    }
    let (level, at) = (player.level(host)?, player.entity().position(host)?);
    for pos in cabinets(host, level, at, CARES) {
        let key = (level, pos);
        let left = state().open.get(&key).copied().unwrap_or(0);
        let left = match left {
            0 if take_out(host, level, pos, keys.supplies[0]) => PER_BANDAGE,
            left => left,
        };
        if left == 0 {
            continue;
        }
        state().open.insert(key, left - 1);
        living.heal(host, 1.0);
        let hearts = ParticleOptions::simple(keys.heart);
        let at = [at[0], at[1] + 2.0, at[2]];
        level.send_particles(host, &hearts, None, at, [0.2, 0.1, 0.2], 0.0, 1);
        return Some(());
    }
    None
}

// ----------------------------------------------------------------

/// Once a tick.
pub fn tick(host: &mut dyn ServerHost) {
    let (now, asks) = {
        let mut st = state();
        st.now += 1;
        (st.now, std::mem::take(&mut st.asks))
    };
    for ask in asks {
        match ask {
            Ask::Lift(who, patient) => _ = lift(host, who, patient),
            Ask::Operate(who, pos) => _ = operate(host, who, pos),
        }
    }
    let operations = std::mem::take(&mut state().operations);
    for mut o in operations {
        if cut(host, &mut o) {
            state().operations.push(o);
            continue;
        }
        // Who lay on the table gets off it.
        let load = {
            let mut st = state();
            let at = st.loads.iter().position(|l| l.patient == o.patient);
            at.map(|i| st.loads.swap_remove(i))
        };
        if let Some(mut load) = load {
            load.at = middle([o.pos[0], o.pos[1] + 2, o.pos[2]]);
            // There is no room to stand on the table.
            if let Some(at) = host
                .player(o.surgeon)
                .and_then(|p| p.entity().position(host))
            {
                load.at = [at[0], at[1] + HIGH, at[2]];
            }
            put_down(host, load);
        }
    }
    let loads = std::mem::take(&mut state().loads);
    for mut load in loads {
        if carry(host, &mut load) {
            state().loads.push(load);
        } else {
            put_down(host, load);
        }
    }
    if now % CARE == 0 {
        for player in host.players().server_players() {
            care(host, player);
        }
    }
    if now % 200 == 0 {
        clear_lost(host);
    }
}

/// Nobody is left lying in a world that closes.
pub fn stop(host: &mut dyn ServerHost) {
    let loads = std::mem::take(&mut state().loads);
    for load in loads {
        put_down(host, load);
    }
    *state() = State::default();
}

pub fn register(r: &mut dyn Registrar) {
    let ours = |path: &str| format!("{ID}:{path}");
    let harm = [
        "poison",
        "wither",
        "blindness",
        "nausea",
        "weakness",
        "slowness",
        "hunger",
        "mining_fatigue",
        "darkness",
    ];
    let keys = Keys {
        stretcher: r.item_key(&ours(STRETCHER)),
        table: r.block_key(&ours("operating_table")),
        cabinet: r.block_key(&ours("medicine_cabinet")),
        supplies: ["bandage", "medkit", "morphine"].map(|id| r.item_key(&ours(id))),
        harm: harm
            .iter()
            .map(|id| r.effect_key(&format!("minecraft:{id}")))
            .collect(),
        heart: r.particle_key("minecraft:heart"),
        people: ["minecraft:villager", "minecraft:wandering_trader"]
            .map(|id| r.entity_type_key(id)),
    };
    r.item_part(keys.stretcher, Stretcher);
    r.block_part(keys.table, Table);
    let _ = KEYS.set(keys);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stretcher_trails_behind_who_carries_it() {
        // Facing south, behind is north.
        let at = trails([0.0, 64.0, 0.0], None, 0.0);
        assert!(at[0].abs() < 1e-9 && (at[2] + BEHIND).abs() < 1e-9);
        // It stays where it is when the carrier only looks aside, and comes round after a turn.
        let on = trails([0.0, 64.0, 0.0], Some(at), 40.0);
        assert!((on[2] + BEHIND).abs() < 1e-9);
        for yaw in [90.0, 180.0, 270.0_f64] {
            let mut on = at;
            for _ in 0..20 {
                on = trails([0.0, 64.0, 0.0], Some(on), yaw);
            }
            let (sin, cos) = yaw.to_radians().sin_cos();
            assert!((on[0] * sin - on[2] * cos) / BEHIND > 0.49, "{yaw}");
        }
        let on = trails([5.0, 65.0, 0.0], Some(at), 90.0);
        assert!((on[0] - 5.0).hypot(on[2]) - BEHIND < 1e-9);
        assert!(on[1] < 65.0 + HIGH && on[1] > 64.0 + HIGH);
    }
}
