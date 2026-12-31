//! What belongs in a base: racks and stands that show what is put on them, the uniform's stand,
//! the ammunition crate, the searchlight, the siren, the gas bell and the shooting target.
//!
//! What a rack holds is kept in its block entity, which the game saves and sends to everyone near.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};

use mod_api::item::item_stack::ItemStack;
use mod_api::{BlockEntityOnLoadEvent, Flow, HostSide, ItemKey, RightClickBlockEvent, TriState};
use mod_api::{
    BlockEntityPart, BlockEntityRenderBoundingBoxEvent, BlockEntitySubmitEvent,
    BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent, BlockEntityUpdateTagEvent,
    BlockKey, BlockPart, BlockUpdateFlags, ClientHost, ClipBlock, ClipFluid, ComponentId, Compound,
    EntityRef, EquipmentSlot, Hand, Host, HostTransaction, InteractionResult, ItemPlace,
    ItemResource, LevelRandomHost, LevelRef, LivingRef, PlayerRef, PreRemoveSideEffectsEvent,
    Registrar, ServerHost, SetPlacedByEvent, SoundSource, Tag, Text, UseItemOnEvent,
    UseWithoutItemEvent,
};

use crate::engine::ballistics::V3;
use crate::engine::wind;
use crate::tunes::TUNES;
use crate::{ID, balloon, client, flags, hospital, items, life, powder, spies, spotting, thrown};

type Pos = [i32; 3];

/// What may be put on a rack.
#[derive(Clone, Copy, PartialEq)]
pub enum Takes {
    Guns,
    Pistols,
    Hats,
    Anything,
}

/// How a thing lies on its rack, seen from the front.
#[derive(Clone, Copy, PartialEq)]
pub enum Lies {
    /// Along the wall, its muzzle to the left.
    Along,
    /// On its butt.
    Upright,
    /// As on a head.
    Worn,
    /// As in a frame.
    Shown,
}

pub struct Rack {
    pub id: &'static str,
    takes: Takes,
    pub lies: Lies,
    /// Where each thing is, in sixteenths of a block, on a rack that looks north.
    pub spots: &'static [[f32; 3]],
}

pub static RACKS: [Rack; 5] = [
    Rack {
        id: "gun_rack",
        takes: Takes::Guns,
        lies: Lies::Along,
        spots: &[[8.0, 11.6, 12.0], [8.0, 6.1, 12.0]],
    },
    Rack {
        id: "rifle_rack",
        takes: Takes::Guns,
        lies: Lies::Upright,
        spots: &[[3.1, 9.0, 8.0], [8.0, 9.0, 8.0], [12.9, 9.0, 8.0]],
    },
    Rack {
        id: "pistol_stand",
        takes: Takes::Pistols,
        lies: Lies::Along,
        spots: &[[8.0, 7.2, 8.0]],
    },
    Rack {
        id: "helmet_stand",
        takes: Takes::Hats,
        lies: Lies::Worn,
        spots: &[[8.0, 7.6, 8.0]],
    },
    Rack {
        id: "ammo_shelf",
        takes: Takes::Anything,
        lies: Lies::Shown,
        spots: &[
            [3.6, 11.4, 11.0],
            [8.0, 11.4, 11.0],
            [12.4, 11.4, 11.0],
            [3.6, 3.9, 11.0],
            [8.0, 3.9, 11.0],
            [12.4, 3.9, 11.0],
        ],
    },
];

/// Of a radio set: which of `TUNES` it plays, from 1.
const TUNE: &str = "tune";
const TUNE_VOLUME: f32 = 2.5;

/// Of the block entities: what a rack holds, and a lamp's or a siren's state.
const HELD: &str = "held";
const ON: &str = "on";
const AIM: &str = "aim";

/// The searchlight's lamp turns about this point, in blocks from the block's corner.
pub const LAMP: V3 = [0.5, 0.59, 0.5];
/// How far it shines, in blocks.
const SHINES: f64 = 96.0;
/// Ticks between two looks at the lamps and sirens.
const LOOK: i64 = 10;
/// How far from it one can turn a lamp.
const HOLDS_NEAR: f64 = 3.5;
/// The siren's sound is this long. It carries 16 blocks for each 1 of volume.
const HOWL: i64 = 160;
const SIREN_VOLUME: f32 = 8.0;
const BELL_VOLUME: f32 = 5.0;
/// Ticks between two gifts of a crate, and how near one must stand.
const GIVES: i64 = 30;
const GIVES_NEAR: i32 = 3;
const CRATE_SLOTS: usize = 27;
/// A crate leaves alone who carries this many magazines.
const PLENTY: u32 = 4;

const MANNEQUIN: &str = "minecraft:mannequin";
const STAND: &str = "trenchline_stand";
const SLOTS: [(EquipmentSlot, &str); 4] = [
    (EquipmentSlot::Head, "head"),
    (EquipmentSlot::Chest, "chest"),
    (EquipmentSlot::Legs, "legs"),
    (EquipmentSlot::Feet, "feet"),
];

struct Keys {
    /// What a hand works, whatever is in it.
    used: Vec<BlockKey>,
    /// In the order of `RACKS`.
    racks: Vec<BlockKey>,
    lamp: BlockKey,
    siren: BlockKey,
    bell: BlockKey,
    phone: BlockKey,
    set: BlockKey,
    crate_block: BlockKey,
    target: BlockKey,
    decoy: BlockKey,
    stand: ItemKey,
}

/// How near a helmet on a stick one sees who shot at it.
const DECOY_NEAR: f64 = 12.0;

static KEYS: OnceLock<Keys> = OnceLock::new();

#[derive(Default)]
struct State {
    now: i64,
    /// Lamps and sirens that the game ticks, since the last look. It does not say in which level.
    ticked: Vec<Pos>,
    /// The lights that each lamp shows the players.
    lights: HashMap<(LevelRef, Pos), Vec<Pos>>,
    /// When each siren that is on began its last howl.
    howls: HashMap<(LevelRef, Pos), i64>,
    /// The tune that each radio set plays, and since when.
    plays: HashMap<(LevelRef, Pos), (usize, i64)>,
    /// The lamp that each player turns.
    turning: HashMap<u128, (LevelRef, Pos)>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

fn message(key: &str, with: Vec<Text>) -> Text {
    Text::translate(format!("message.{ID}.{key}"), with)
}

fn tell(host: &mut dyn ServerHost, player: PlayerRef, line: Text) {
    let _ = player.action_bar(host, line);
}

fn sound(host: &mut dyn ServerHost, level: LevelRef, name: &str, pos: Pos, volume: f32) {
    let at = pos.map(|v| f64::from(v) + 0.5);
    level.play_sound(host, name, at, SoundSource::Blocks, volume, 1.0);
}

/// Whether a click on this block works it. A gun must not aim then.
pub fn is_used(block: BlockKey) -> bool {
    KEYS.get().is_some_and(|k| k.used.contains(&block))
        || spotting::is_radar(block)
        || powder::is_works(block)
        || flags::is_placed(block)
        || balloon::is_winch(block)
        || spies::is_used(block)
        || hospital::is_used(block)
        || life::is_used(block)
}

/// A click on what a hand works. The player's own game would first use the item instead: it would
/// put a helmet on, or draw a grenade's pin.
pub fn clicked(host: HostSide, event: &mut RightClickBlockEvent<'_>) -> Flow {
    let click = event.click;
    let host = match host {
        HostSide::Server(host) => {
            flags::clicked(click.player, &click.hit);
            let block = host.player(click.player).and_then(|p| p.level(host));
            if block
                .and_then(|l| l.block(host, click.pos))
                .is_some_and(|b| always(b, click.stack))
            {
                // Sneaking puts a lamp out, whatever is in the hand.
                *event.use_block = TriState::True;
            }
            return Flow::Continue;
        }
        HostSide::Client(host) => host,
    };
    let Some(player) = host.local_player() else {
        return Flow::Continue;
    };
    let block = player.level(host).and_then(|l| l.block(host, click.pos));
    let sneaks = player.entity().is_shift_key_down(host) == Some(true);
    if block.is_some_and(|b| is_used(b) && (!sneaks || always(b, click.stack))) {
        if KEYS.get().map(|k| k.phone) == block {
            client::radio::ask_open(true);
        }
        if block.is_some_and(flags::is_placed) {
            client::flags::ask_placed(click.pos);
        }
        if block.is_some_and(spotting::is_radar) {
            client::plot::ask_open(true);
        }
        *event.cancellation_result = InteractionResult::Success;
        event.cancelled = true;
        return Flow::Cancel;
    }
    Flow::Continue
}

/// Whether a click works this block even for one who sneaks. With a gun in hand one often crouches,
/// and has no other use for the click.
fn always(block: BlockKey, stack: Option<&ItemStack>) -> bool {
    is_switch(block)
        || powder::chooses(block, stack)
        || is_used(block) && stack.is_some_and(|s| items::gun(s).is_some())
}

fn is_switch(block: BlockKey) -> bool {
    KEYS.get()
        .is_some_and(|k| [k.lamp, k.siren, k.bell, k.phone, k.set].contains(&block))
}

/// Degrees clockwise from north of a block's front.
pub fn turned(host: &dyn Host, level: LevelRef, pos: Pos) -> f32 {
    match level.block_property(host, pos, "facing").as_deref() {
        Some("east") => 90.0,
        Some("south") => 180.0,
        Some("west") => 270.0,
        _ => 0.0,
    }
}

// ---------------------------------------------------------------- racks

/// What lies on a rack, by spot.
pub fn held(host: &dyn Host, data: &Compound, spots: usize) -> Vec<Option<ItemStack>> {
    let all = read(data, spots, |item| ItemStack::from_saved_nbt(host, item));
    for item in all.iter().flatten().map(ItemStack::item) {
        if !known().values().any(|i| *i == item) {
            let id = item.id(host).to_string();
            known().insert(id, item);
        }
    }
    all
}

/// The items that lie on racks, by id. When a rack goes, the game lends no way to look them up.
fn known() -> MutexGuard<'static, HashMap<String, ItemKey>> {
    static KNOWN: LazyLock<Mutex<HashMap<String, ItemKey>>> = LazyLock::new(Mutex::default);
    KNOWN.lock().unwrap_or_else(|e| e.into_inner())
}

/// As the game reads an item, but of `known` items only.
fn known_item(item: &Compound) -> Option<ItemStack> {
    let Tag::String(id) = item.get(&"id".into())? else {
        return None;
    };
    let count = match item.get(&"count".into()) {
        Some(Tag::Int(n)) => u32::try_from(*n).ok()?,
        _ => 1,
    };
    let id = id.to_string_lossy().to_string();
    let key = known().get(&id).copied()?;
    let mut stack = ItemStack::new(key, count)?;
    if let Some(Tag::Compound(parts)) = item.get(&"components".into()) {
        stack.set_components(parts.clone()).ok()?;
    }
    Some(stack)
}

fn read(
    data: &Compound,
    spots: usize,
    stack: impl Fn(&Compound) -> Option<ItemStack>,
) -> Vec<Option<ItemStack>> {
    let mut out = vec![None; spots];
    let Some(Tag::List(all)) = data.get(&HELD.into()) else {
        return out;
    };
    for one in all.iter() {
        let Tag::Compound(one) = one else { continue };
        if let (Some(Tag::Int(spot)), Some(Tag::Compound(item))) =
            (one.get(&"spot".into()), one.get(&"item".into()))
            && let Some(place) = out.get_mut(*spot as usize)
        {
            *place = stack(item);
        }
    }
    out
}

pub fn holding(host: &dyn Host, all: &[Option<ItemStack>]) -> Compound {
    let one = |(spot, stack): (usize, &Option<ItemStack>)| {
        let item = stack.as_ref()?.to_saved_nbt(host)?;
        Some(Tag::Compound(Compound::from([
            ("spot".into(), Tag::Int(spot as i32)),
            ("item".into(), Tag::Compound(item)),
        ])))
    };
    let all: Vec<Tag> = all.iter().enumerate().filter_map(one).collect();
    Compound::from([(HELD.into(), Tag::List(all.into_iter().collect()))])
}

/// The slot in which something is worn, by the game's name for it.
fn worn_in(host: &dyn Host, stack: &ItemStack) -> Option<String> {
    let id = ComponentId::new("minecraft:equippable")?;
    match ItemResource::of(stack).value(host, &id)? {
        Tag::Compound(c) => match c.get(&"slot".into())? {
            Tag::String(s) => Some(s.to_string_lossy().to_string()),
            _ => None,
        },
        _ => None,
    }
}

impl Takes {
    fn takes(self, host: &dyn Host, stack: &ItemStack) -> bool {
        let gun = items::gun(stack).map(|g| g.base.category == "pistol");
        match self {
            Self::Guns => gun.is_some(),
            Self::Pistols => gun == Some(true),
            Self::Hats => worn_in(host, stack).as_deref() == Some("head"),
            Self::Anything => true,
        }
    }

    fn refuses(self) -> &'static str {
        match self {
            Self::Guns => "rack_guns",
            Self::Pistols => "rack_pistols",
            Self::Hats => "rack_hats",
            Self::Anything => "rack_full",
        }
    }
}

/// The spots of a rack from the nearest to where it was clicked. `at` is from the block's corner.
fn nearest(rack: &Rack, turned: f32, at: V3) -> Vec<usize> {
    let (sin, cos) = f64::from(turned).to_radians().sin_cos();
    let (x, z) = (at[0] - 0.5, at[2] - 0.5);
    let own = [x * cos + z * sin + 0.5, at[1], z * cos - x * sin + 0.5];
    let far = |i: &usize| -> f64 {
        let spot = rack.spots[*i];
        // One looks at a rack from its front: how deep a thing lies does not matter.
        (0..2)
            .map(|k| (f64::from(spot[k]) / 16.0 - own[k]).powi(2))
            .sum()
    };
    let mut all: Vec<usize> = (0..rack.spots.len()).collect();
    all.sort_by(|a, b| far(a).total_cmp(&far(b)));
    all
}

/// What a click on a rack does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Deed {
    Take(usize),
    Swap(usize),
    Put(usize),
}

/// What a click does, by the spots from the nearest: `full` says which hold something, and `fits`
/// whether what is in the hand may lie there. Without that, one can only take something.
fn deed(near: &[usize], full: &[bool], fits: bool) -> Option<Deed> {
    if fits {
        let spot = *near.first()?;
        return Some(if full[spot] {
            Deed::Swap(spot)
        } else {
            Deed::Put(spot)
        });
    }
    near.iter().copied().find(|i| full[*i]).map(Deed::Take)
}

/// A rack that is looked at: what a click there would do, and what lies there.
pub struct Looked {
    pub pos: Pos,
    pub deed: Deed,
    pub stack: Option<ItemStack>,
}

/// What a click on the rack at `pos` would do, with this in the hand.
pub fn looked(
    host: &dyn Host,
    level: LevelRef,
    pos: Pos,
    point: V3,
    hand: Option<&ItemStack>,
) -> Option<Looked> {
    let block = level.block(host, pos)?;
    let n = KEYS.get()?.racks.iter().position(|b| *b == block)?;
    let rack = &RACKS[n];
    let all = held(
        host,
        &host.block_entity(level, pos)?.data(host)?,
        rack.spots.len(),
    );
    let at = std::array::from_fn(|i| point[i] - f64::from(pos[i]));
    let near = nearest(rack, turned(host, level, pos), at);
    let full: Vec<bool> = all.iter().map(Option::is_some).collect();
    let fits = hand.is_some_and(|s| rack.takes.takes(host, s));
    let deed = deed(&near, &full, fits)?;
    let (Deed::Take(spot) | Deed::Swap(spot) | Deed::Put(spot)) = deed;
    let stack = all.into_iter().nth(spot).flatten();
    Some(Looked { pos, deed, stack })
}

struct Stands(&'static Rack);

impl Stands {
    /// Puts the hand's stack on the rack, takes off what was clicked, or changes one for the other.
    fn click(
        &self,
        host: &mut dyn ServerHost,
        player: PlayerRef,
        pos: Pos,
        point: V3,
        hand: Hand,
    ) -> Option<InteractionResult> {
        let level = player.level(host)?;
        let entity = host.block_entity(level, pos)?;
        let mut all = held(host, &entity.data(host)?, self.0.spots.len());
        let at = std::array::from_fn(|i| point[i] - f64::from(pos[i]));
        let order = nearest(self.0, turned(host, level, pos), at);
        let living = LivingRef::new(player.entity());
        let stack = living.hand_item(host, hand);
        if player.may_build(host) == Some(false) {
            return Some(InteractionResult::Fail);
        }
        let takes = self.0.takes;
        let fits = stack.as_ref().is_some_and(|s| takes.takes(host, s));
        let full: Vec<bool> = all.iter().map(Option::is_some).collect();
        let Some(deed) = deed(&order, &full, fits) else {
            if stack.is_some() {
                tell(host, player, message(takes.refuses(), Vec::new()));
            }
            return Some(InteractionResult::Fail);
        };
        let (Deed::Take(spot) | Deed::Swap(spot) | Deed::Put(spot)) = deed;
        let taken = all[spot].take();
        let keeps = player.is_creative(host) == Some(true);
        // What the hand holds afterwards, and what goes in the pack.
        let (after, pack) = match (deed, stack) {
            (Deed::Take(_), None) => (taken, None),
            (Deed::Take(_), Some(stack)) => (Some(stack), taken),
            (_, Some(stack)) => {
                // A shelf takes the whole stack, the others one.
                let mut put = stack.clone();
                let left = if takes == Takes::Anything {
                    None
                } else {
                    put.set_count(1).ok()?;
                    stack.clone().shrink(1)
                };
                all[spot] = Some(put);
                match (taken, left) {
                    (None, _) if keeps => (Some(stack), None),
                    (None, left) => (left, None),
                    (taken, None) => (taken, None),
                    (taken, left) => (left, taken),
                }
            }
            (_, None) => return None,
        };
        let data = holding(host, &all);
        let done = host.transaction(|host, _| {
            let lies = entity.merge_data(host, data).is_ok();
            let given = lies && living.set_hand_item(host, hand, after).is_ok();
            given.then_some(()).ok_or(())
        });
        if done.is_err() {
            return Some(InteractionResult::Fail);
        }
        if let Some(pack) = pack {
            // What does not fit in the pack falls at the player's feet.
            let _ = player.give_stack(host, pack);
        }
        let name = if matches!(deed, Deed::Take(_)) {
            "minecraft:item.armor.equip_leather"
        } else {
            "minecraft:item.armor.equip_generic"
        };
        sound(host, level, name, pos, 0.8);
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockPart for Stands {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        click.stack?;
        let player = host.player(click.player)?;
        self.click(host, player, click.pos, click.hit.point, click.hand)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let player = host.player(click.player)?;
        if LivingRef::new(player.entity())
            .hand_item(host, Hand::Main)
            .is_some()
        {
            return None;
        }
        self.click(host, player, click.pos, click.hit.point, Hand::Main)
    }
}

/// What the game asks of a block entity by its type. It asks the rest by its block.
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

    fn block_entity_on_load(&self, host: HostSide, event: &mut BlockEntityOnLoadEvent) {
        if let HostSide::Server(host) = host
            && let Some(data) = event.entity.data(host)
        {
            held(host, &data, 16);
        }
    }

    /// What it shows is not lost with it.
    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        let all = read(&event.entity.nbt, 16, known_item);
        event.drops.extend(all.into_iter().flatten());
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Stands {
    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        client::base::rack(host, event, self.0);
    }

    fn block_entity_render_bounding_box(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityRenderBoundingBoxEvent<'_>,
    ) {
        *event.bounds = [-1.0, 0.0, -1.0, 2.0, 2.0, 2.0];
    }
}

// ---------------------------------------------------------------- lamp, siren, bell

/// Whether a lamp or a siren is on, and where a lamp points: yaw and degrees above level.
pub fn shining(data: &Compound) -> (bool, [f32; 2]) {
    let on = matches!(data.get(&ON.into()), Some(Tag::Byte(1)));
    let mut aim = [0.0; 2];
    if let Some(Tag::List(all)) = data.get(&AIM.into()) {
        for (to, from) in aim.iter_mut().zip(all.iter()) {
            if let Tag::Float(bits) = from {
                *to = Some(f32::from_bits(*bits))
                    .filter(|v| v.is_finite())
                    .unwrap_or(0.0);
            }
        }
    }
    (on, aim)
}

/// The way an aim points.
pub fn way(aim: [f32; 2]) -> V3 {
    let [yaw, up] = aim.map(|v| f64::from(v).to_radians());
    [-yaw.sin() * up.cos(), up.sin(), yaw.cos() * up.cos()]
}

struct Ticks;

#[mod_api::horizon_part]
impl BlockPart for Ticks {}

#[mod_api::horizon_part]
impl BlockEntityPart for Ticks {
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        Some(event.entity.nbt.clone())
    }

    fn block_entity_tick(&self, _: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let mut st = state();
        if st.now % LOOK == LOOK - 1 {
            st.ticked.push(event.pos);
        }
    }
}

struct Lamp;

/// The aim of a lamp here at what the player looks at, or far along the look.
fn aim_at_sight(host: &dyn ServerHost, player: PlayerRef, pos: Pos) -> Option<[f32; 2]> {
    let level = player.level(host)?;
    let eye = player.entity().eye_position(host)?;
    let [yaw, pitch] = player.entity().rotation(host)?;
    let look = way([yaw, -pitch]);
    // Beyond the lamp itself, which stands right before the player.
    let from: V3 = std::array::from_fn(|i| eye[i] + look[i] * 3.0);
    let to: V3 = std::array::from_fn(|i| eye[i] + look[i] * SHINES);
    let clip = level.clip(host, from, to, ClipBlock::Collider, ClipFluid::None);
    let end = clip.filter(|c| !c.miss).map_or(to, |c| c.location);
    let d: V3 = std::array::from_fn(|i| end[i] - f64::from(pos[i]) - LAMP[i]);
    let up = d[1].atan2(d[0].hypot(d[2])).to_degrees();
    Some([(-d[0]).atan2(d[2]).to_degrees() as f32, up as f32])
}

/// The lamps that players hold turn with their eyes, until they sneak or walk away.
fn turn_lamps(host: &mut dyn ServerHost) {
    let held: Vec<_> = state().turning.iter().map(|(p, at)| (*p, *at)).collect();
    for (id, (level, pos)) in held {
        let turned = (|| {
            let player = host.player(id)?;
            let me = player.entity();
            let at = me.position(host)?;
            let far = (0..3)
                .map(|i| (at[i] - f64::from(pos[i]) - 0.5).powi(2))
                .sum::<f64>();
            if player.level(host) != Some(level)
                || me.is_shift_key_down(host) == Some(true)
                || far > HOLDS_NEAR * HOLDS_NEAR
                || level.block(host, pos) != KEYS.get().map(|k| k.lamp)
            {
                return None;
            }
            let aim = aim_at_sight(host, player, pos)?;
            let entity = host.block_entity(level, pos)?;
            let (on, was) = shining(&entity.data(host)?);
            if !on {
                return None;
            }
            if (0..2).any(|i| (aim[i] - was[i]).abs() > 0.4) {
                let aim = aim.map(|v| Tag::Float(v.to_bits())).into_iter().collect();
                let _ = entity.merge_data(host, Compound::from([(AIM.into(), Tag::List(aim))]));
            }
            Some(())
        })();
        if turned.is_none() {
            state().turning.remove(&id);
            if let Some(player) = host.player(id) {
                tell(host, player, message("light_left", Vec::new()));
            }
        }
    }
}

impl Lamp {
    fn point(host: &mut dyn ServerHost, player: PlayerRef, id: u128, pos: Pos) -> Option<()> {
        let level = player.level(host)?;
        let entity = host.block_entity(level, pos)?;
        let off = player.entity().is_shift_key_down(host) == Some(true);
        let on = Tag::Byte(i8::from(!off));
        let _ = entity.merge_data(host, Compound::from([(ON.into(), on)]));
        if off {
            state().turning.remove(&id);
            tell(host, player, message("light_off", Vec::new()));
        } else {
            state().turning.insert(id, (level, pos));
            tell(host, player, message("light_held", Vec::new()));
        }
        sound(host, level, "minecraft:block.lever.click", pos, 0.6);
        Some(())
    }
}

#[mod_api::horizon_part]
impl BlockPart for Lamp {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        Self::point(host, player, event.click.player, event.click.pos)?;
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Lamp {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        client::base::lamp(host, event);
    }

    fn block_entity_render_bounding_box(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityRenderBoundingBoxEvent<'_>,
    ) {
        let far = client::base::BEAM + 1.0;
        *event.bounds = [-far, -far, -far, far, far, far];
    }
}

struct Siren;

#[mod_api::horizon_part]
impl BlockPart for Siren {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        let entity = host.block_entity(level, event.click.pos)?;
        let (on, _) = shining(&entity.data(host)?);
        let _ = entity.merge_data(
            host,
            Compound::from([(ON.into(), Tag::Byte(i8::from(!on)))]),
        );
        sound(
            host,
            level,
            "minecraft:block.lever.click",
            event.click.pos,
            0.6,
        );
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Siren {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }
}

struct RadioSet;

/// The tune a radio set is tuned to, from 0. None when it is off.
fn tuned(data: &Compound) -> Option<usize> {
    match data.get(&TUNE.into()) {
        Some(Tag::Int(n)) => usize::try_from(*n).ok()?.checked_sub(1),
        _ => None,
    }
    .filter(|n| *n < TUNES.len())
}

#[mod_api::horizon_part]
impl BlockPart for RadioSet {
    /// Each use turns it on to the next tune, and after the last one off.
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        let entity = host.block_entity(level, event.click.pos)?;
        let off = player.entity().is_shift_key_down(host) == Some(true);
        let next = tuned(&entity.data(host)?).map_or(0, |n| n + 1);
        let next = Some(next).filter(|n| *n < TUNES.len() && !off);
        let tune = Tag::Int(next.map_or(0, |n| n as i32 + 1));
        let _ = entity.merge_data(host, Compound::from([(TUNE.into(), tune)]));
        let line = match next {
            Some(n) => {
                let name = Text::translate(format!("tune.{ID}.{}", TUNES[n].0), Vec::new());
                message("tuned", vec![name])
            }
            None => message("radio_off", Vec::new()),
        };
        tell(host, player, line);
        sound(
            host,
            level,
            "minecraft:block.lever.click",
            event.click.pos,
            0.5,
        );
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for RadioSet {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }
}

fn hush(host: &mut dyn ServerHost, level: LevelRef, tune: usize) {
    let name = format!("{ID}:radio.{}", TUNES[tune].0);
    for player in level.online_players(host).unwrap_or_default() {
        player.stop_sound(host, Some(&name), Some(SoundSource::Records));
    }
}

/// Starts, changes, repeats and ends the music.
fn play(host: &mut dyn ServerHost, sets: &[((LevelRef, Pos), usize)], now: i64) {
    let plays: Vec<_> = state().plays.iter().map(|(k, v)| (*k, *v)).collect();
    for (key, (tune, _)) in plays {
        if !sets.contains(&(key, tune)) {
            state().plays.remove(&key);
            hush(host, key.0, tune);
        }
    }
    for (key, tune) in sets {
        let since = state().plays.get(key).map(|(_, since)| *since);
        if since.is_none_or(|at| now - at > TUNES[*tune].1 + 40) {
            state().plays.insert(*key, (*tune, now));
            let at = key.1.map(|v| f64::from(v) + 0.5);
            let name = format!("{ID}:radio.{}", TUNES[*tune].0);
            key.0
                .play_sound(host, &name, at, SoundSource::Records, TUNE_VOLUME, 1.0);
        }
    }
}

struct Bell;

#[mod_api::horizon_part]
impl BlockPart for Bell {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let level = host.player(event.click.player)?.level(host)?;
        let ring = format!("{ID}:base.bell");
        sound(host, level, &ring, event.click.pos, BELL_VOLUME);
        Some(InteractionResult::Success)
    }
}

/// The cells a lamp in the hand lights: at what it shines on, and halfway there when that is far.
pub fn beam(host: &dyn ServerHost, level: LevelRef, from: V3, look: V3, far: f64) -> Vec<Pos> {
    let along = |by: f64| -> V3 { std::array::from_fn(|i| from[i] + look[i] * by) };
    let end = level.clip(host, from, along(far), ClipBlock::Collider, ClipFluid::Any);
    let far = end.filter(|c| !c.miss).map_or(far, |c| {
        let by = (0..3).map(|i| (c.location[i] - from[i]).powi(2));
        by.sum::<f64>().sqrt()
    });
    let ways = [Some(far - 0.7), (far > 9.0).then_some(far * 0.5)];
    let cells = ways.into_iter().flatten().filter(|d| *d > 0.0);
    let mut out: Vec<Pos> = cells.map(|d| along(d).map(|v| v.floor() as i32)).collect();
    let air = host.block_state_id("minecraft:air");
    out.retain(|p| air.is_some() && level.block_state(host, *p) == air);
    out
}

/// Where a lamp's light is seen: at what it shines on, and on the way there.
fn lit(host: &dyn ServerHost, level: LevelRef, pos: Pos, aim: [f32; 2]) -> Vec<Pos> {
    let look = way(aim);
    let along = |from: V3, far: f64| -> V3 { std::array::from_fn(|i| from[i] + look[i] * far) };
    let lamp: V3 = std::array::from_fn(|i| f64::from(pos[i]) + LAMP[i]);
    let from = along(lamp, 1.2);
    let end = level.clip(
        host,
        from,
        along(from, SHINES),
        ClipBlock::Collider,
        ClipFluid::Any,
    );
    let far = end.filter(|c| !c.miss).map_or(SHINES, |c| {
        (0..3)
            .map(|i| (c.location[i] - from[i]).powi(2))
            .sum::<f64>()
            .sqrt()
    });
    let mut out: Vec<Pos> = [far - 0.7, far - 6.0, far * 0.5]
        .into_iter()
        .filter(|d| *d > 0.0)
        .map(|d| along(from, d).map(|v| v.floor() as i32))
        .collect();
    let air = host.block_state_id("minecraft:air");
    out.retain(|p| air.is_some() && level.block_state(host, *p) == air);
    out.dedup();
    out
}

fn tick_lights(host: &mut dyn ServerHost, now: i64) {
    let ticked = std::mem::take(&mut state().ticked);
    let mut levels = Vec::new();
    for player in host.players().server_players() {
        levels.extend(player.level(host).filter(|l| !levels.contains(l)));
    }
    let Some(keys) = KEYS.get() else { return };
    let (mut lamps, mut howling, mut sets) = (Vec::new(), Vec::new(), Vec::new());
    for pos in ticked {
        for level in &levels {
            let Some(block) = level.block(host, pos) else {
                continue;
            };
            if ![keys.lamp, keys.siren, keys.set].contains(&block) {
                continue;
            }
            let data = host.block_entity(*level, pos).and_then(|e| e.data(host));
            if block == keys.set {
                sets.extend(data.and_then(|d| Some(((*level, pos), tuned(&d)?))));
                continue;
            }
            let Some((on, aim)) = data.map(|d| shining(&d)) else {
                continue;
            };
            if block == keys.lamp && on {
                lamps.push(((*level, pos), aim));
            } else if block == keys.siren && (on || level.has_neighbor_signal(host, pos)) {
                howling.push((*level, pos));
            }
        }
    }
    play(host, &sets, now);
    let dark: Vec<_> = {
        let mut st = state();
        st.howls.retain(|k, _| howling.contains(k));
        let out: Vec<_> = st.lights.keys().copied().collect();
        out.into_iter()
            .filter(|k| !lamps.iter().any(|(l, _)| l == k))
            .collect()
    };
    for key in dark {
        let old = state().lights.remove(&key).unwrap_or_default();
        thrown::shine(host, key.0, old, &[]);
    }
    for (key, aim) in lamps {
        let new = lit(host, key.0, key.1, aim);
        let old = state().lights.insert(key, new.clone()).unwrap_or_default();
        thrown::shine(host, key.0, old, &new);
    }
    for key in howling {
        let due = state().howls.get(&key).is_none_or(|at| now - at >= HOWL);
        if due {
            state().howls.insert(key, now);
            sound(
                host,
                key.0,
                &format!("{ID}:base.siren"),
                key.1,
                SIREN_VOLUME,
            );
        }
    }
}

// ---------------------------------------------------------------- the ammunition crate

/// Gives a player rounds for the gun in hand from a crate near by.
fn supply(host: &mut dyn ServerHost, player: PlayerRef) -> Option<()> {
    let keys = KEYS.get()?;
    let me = player.entity();
    let (gun, spec) = items::fitted(&LivingRef::new(me).hand_item(host, Hand::Main)?)?;
    let ammo = gun.rounds_of(spec.load);
    if player.is_creative(host) == Some(true) || player.is_spectator(host) == Some(true) {
        return None;
    }
    let has: u32 = player
        .inventory_slots(host)?
        .iter()
        .filter(|(_, s)| Some(s.item()) == ammo)
        .map(|(_, s)| s.count())
        .sum();
    let enough = (gun.base.magazine * PLENTY).clamp(20, 128);
    if has >= enough {
        return None;
    }
    let (level, at) = (player.level(host)?, me.position(host)?);
    let [x, y, z] = at.map(|v| v.floor() as i32);
    let near = -GIVES_NEAR..=GIVES_NEAR;
    let all = near
        .clone()
        .flat_map(|dx| near.clone().map(move |dz| (dx, dz)));
    let all = all.flat_map(|(dx, dz)| (-1..=2).map(move |dy| [x + dx, y + dy, z + dz]));
    let crates: Vec<Pos> = all
        .filter(|p| level.block(host, *p) == Some(keys.crate_block))
        .collect();
    for pos in crates {
        for slot in 0..CRATE_SLOTS {
            let place = ItemPlace::BlockEntity {
                level,
                pos,
                side: None,
                slot,
            };
            let Some(stack) = place.stack(host).filter(|s| Some(s.item()) == ammo) else {
                continue;
            };
            let kind = ItemResource::of(&stack);
            let ask = gun.base.magazine.max(5).min(enough - has);
            let given = host.transaction(|host, tx| {
                let n = place.extract(host, tx, &kind, ask);
                let rounds = kind.to_stack(n).ok_or(())?;
                player.give_stack(host, rounds).map_err(|_| ())?;
                Ok::<u32, ()>(n)
            });
            let Ok(n) = given else { continue };
            let name = Text::translate(
                format!("item.{ID}.{}{}", gun.base.ammo, spec.load.suffix()),
                Vec::new(),
            );
            let line = message("crate_gave", vec![Text::literal(n.to_string()), name]);
            tell(host, player, line);
            sound(host, level, "minecraft:entity.item.pickup", pos, 0.5);
            return Some(());
        }
    }
    None
}

// ---------------------------------------------------------------- the target

/// The ring that was hit, from its middle in blocks. The picture is in tools/base.py.
fn ring(far: f64) -> &'static str {
    let rings = [
        (2.6, "gold"),
        (5.6, "red"),
        (8.8, "blue"),
        (12.2, "black"),
        (15.2, "white"),
    ];
    let at = far * 32.0 / 0.875;
    let hit = rings.into_iter().find(|(r, _)| at <= *r);
    hit.map_or("none", |(_, name)| name)
}

/// Someone shot at a helmet on a stick. Those beside it learn from where.
fn fooled(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, eye: V3) {
    let at = pos.map(|v| f64::from(v) + 0.5);
    let [x, z] = [eye[0] - at[0], eye[2] - at[2]];
    let way = Text::translate(format!("hud.{ID}.to_{}", wind::point([x, z])), Vec::new());
    let line = vec![way, Text::literal(format!("{:.0}", x.hypot(z)))];
    let line = message("fooled", line);
    for player in level.online_players(host).unwrap_or_default() {
        let near = player.entity().position(host).is_some_and(|p| {
            let far = (0..3).map(|i| (p[i] - at[i]).powi(2)).sum::<f64>();
            far <= DECOY_NEAR * DECOY_NEAR
        });
        if near {
            tell(host, player, line.clone());
        }
    }
    sound(host, level, "minecraft:block.anvil.land", pos, 0.6);
    // Every third shot knocks it down.
    if level.game_time(host).unwrap_or(0) % 3 == 0 {
        let _ = level.destroy_block(host, pos, true, None, false);
    }
}

/// A bullet met a block. A target says how good the shot was.
pub fn shot(host: &mut dyn ServerHost, player: PlayerRef, pos: Pos, at: V3, eye: V3, damage: f64) {
    let Some(level) = player.level(host) else {
        return;
    };
    let Some(keys) = KEYS.get() else { return };
    let met = level.block(host, pos);
    if met == Some(keys.decoy) {
        return fooled(host, level, pos, eye);
    }
    if met != Some(keys.target) {
        return powder::shot(level, pos);
    }
    let from: V3 = std::array::from_fn(|i| at[i] - f64::from(pos[i]));
    // From its left or right, whichever way it stands: the face is as wide either way.
    let side = match turned(host, level, pos) as i32 {
        90 | 270 => from[2],
        _ => from[0],
    };
    let far = (side - 0.5).hypot(from[1] - 0.5625);
    let name = ring(far);
    let metres = (0..3).map(|i| (at[i] - eye[i]).powi(2)).sum::<f64>().sqrt();
    let line = vec![
        message(&format!("ring_{name}"), Vec::new()),
        Text::literal(format!("{metres:.1}")),
        Text::literal(format!("{damage:.1}")),
    ];
    tell(host, player, message("target_hit", line));
    let ding = if name == "gold" {
        "minecraft:block.bell.use"
    } else {
        "minecraft:block.target.hit"
    };
    sound(host, level, ding, pos, 1.0);
}

// ---------------------------------------------------------------- the uniform's stand

struct Figure;

#[mod_api::horizon_part]
impl BlockPart for Figure {
    /// The block becomes a figure that can wear clothes.
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let yaw = event
            .placer
            .and_then(|p| p.rotation(host))
            .map_or(0.0, |r| r[0]);
        // It looks at who puts it there, to an eighth of a turn.
        let yaw = ((yaw + 180.0) / 45.0).round() * 45.0;
        let Some(air) = host.block_state_id("minecraft:air") else {
            return;
        };
        let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
        if event.level.set_block(host, event.pos, air, flags) != Ok(true) {
            return;
        }
        let float = |v: f32| Tag::Float(v.to_bits());
        let skin = Tag::String(format!("{ID}:entity/uniform_stand").as_str().into());
        let data = Compound::from([
            ("immovable".into(), Tag::Byte(1)),
            ("hide_description".into(), Tag::Byte(1)),
            ("Silent".into(), Tag::Byte(1)),
            ("PersistenceRequired".into(), Tag::Byte(1)),
            (
                "Tags".into(),
                Tag::List([Tag::String(STAND.into())].into_iter().collect()),
            ),
            (
                "Rotation".into(),
                Tag::List([float(yaw), float(0.0)].into_iter().collect()),
            ),
            (
                "profile".into(),
                Tag::Compound(Compound::from([("texture".into(), skin)])),
            ),
        ]);
        let [x, y, z] = event.pos.map(f64::from);
        let at = [x + 0.5, y, z + 0.5];
        if host
            .summon(event.level.dimension_id(), MANNEQUIN, at, data)
            .is_none()
        {
            eprintln!("trenchline: no uniform stand at {at:?}");
        }
    }
}

pub fn is_stand(host: &dyn Host, entity: EntityRef) -> bool {
    entity
        .tags(host)
        .is_some_and(|t| t.iter().any(|t| t == STAND))
}

/// Dresses the stand, or takes off it what was clicked; sneaking changes all clothes with it.
pub fn dress(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    stand: EntityRef,
) -> Option<InteractionResult> {
    if player.is_spectator(host) == Some(true) || player.may_build(host) == Some(false) {
        return Some(InteractionResult::Fail);
    }
    let (me, it) = (LivingRef::new(player.entity()), LivingRef::new(stand));
    let hand = me.hand_item(host, Hand::Main);
    let level = player.level(host)?;
    let pos = stand.position(host)?.map(|v| v.floor() as i32);
    let done = if player.entity().is_shift_key_down(host) == Some(true) {
        host.transaction(|host, _| {
            for (slot, _) in SLOTS {
                let (mine, its) = (me.equipment(host, slot), it.equipment(host, slot));
                me.set_equipment(host, slot, its).map_err(|_| ())?;
                it.set_equipment(host, slot, mine).map_err(|_| ())?;
            }
            Ok::<(), ()>(())
        })
    } else if let Some(stack) = hand {
        let name = worn_in(host, &stack)?;
        let (slot, _) = SLOTS.into_iter().find(|(_, n)| *n == name)?;
        let old = it.equipment(host, slot);
        let mut one = stack.clone();
        one.set_count(1).ok()?;
        host.transaction(|host, _| {
            it.set_equipment(host, slot, Some(one)).map_err(|_| ())?;
            me.set_hand_item(host, Hand::Main, stack.shrink(1))
                .map_err(|_| ())?;
            match old {
                Some(old) => player.give_stack(host, old).map_err(|_| ()),
                None => Ok(()),
            }
        })
    } else {
        // What the player looks at, by its height.
        let (eye, [_, pitch]) = (
            player.entity().eye_position(host)?,
            player.entity().rotation(host)?,
        );
        let at = stand.position(host)?;
        let far = (at[0] - eye[0]).hypot(at[2] - eye[2]);
        let high = eye[1] - far * f64::from(pitch).to_radians().tan() - at[1];
        let looked = match high {
            h if h > 1.45 => 0,
            h if h > 0.8 => 1,
            h if h > 0.35 => 2,
            _ => 3,
        };
        let worn = |i: &usize| it.equipment(host, SLOTS[*i].0).is_some();
        let slot = [looked, 0, 1, 2, 3].into_iter().find(worn)?;
        let slot = SLOTS[slot].0;
        let taken = it.equipment(host, slot)?;
        host.transaction(|host, _| {
            it.set_equipment(host, slot, None).map_err(|_| ())?;
            player.give_stack(host, taken).map_err(|_| ())
        })
    };
    sound(host, level, "minecraft:item.armor.equip_leather", pos, 0.9);
    let done = done.is_ok();
    Some(if done {
        InteractionResult::Success
    } else {
        InteractionResult::Fail
    })
}

/// A blow takes the stand up, with what it wears.
pub fn knock(host: &mut dyn ServerHost, player: PlayerRef, stand: EntityRef) {
    if player.may_build(host) == Some(false) {
        return;
    }
    let (Some(level), Some([x, y, z])) = (stand.level(host), stand.position(host)) else {
        return;
    };
    let it = LivingRef::new(stand);
    let mut drops: Vec<ItemStack> = SLOTS
        .iter()
        .filter_map(|(slot, _)| it.equipment(host, *slot))
        .collect();
    if player.is_creative(host) != Some(true) {
        drops.extend(KEYS.get().map(|k| ItemStack::of(k.stand)));
    }
    if !stand.discard(host) {
        return;
    }
    for stack in drops {
        let _ = level.spawn_item(host, x, y + 0.5, z, stack, 10);
    }
    let pos = [x, y, z].map(|v| v.floor() as i32);
    sound(host, level, "minecraft:entity.armor_stand.break", pos, 1.0);
}

// ----------------------------------------------------------------

/// Once a tick.
pub fn tick(host: &mut dyn ServerHost) {
    let now = {
        let mut st = state();
        st.now += 1;
        st.now
    };
    if now % 2 == 0 {
        turn_lamps(host);
    }
    if now % LOOK == 0 {
        tick_lights(host, now);
    }
    if now % GIVES == 0 {
        for player in host.players().server_players() {
            supply(host, player);
        }
    }
}

pub fn stop() {
    *state() = State::default();
}

pub fn register(r: &mut dyn Registrar) {
    let ours = |path: &str| format!("{ID}:{path}");
    let ids = RACKS.each_ref().map(|rack| rack.id);
    let kind = r.block_entity_type("rack").blocks(&ids).build();
    if let Err(e) = r.block_entity_part(&kind, Holds) {
        eprintln!("trenchline: racks will not hold anything: {e:?}");
    }
    let kind = r
        .block_entity_type("switched")
        .blocks(&["searchlight", "siren", "radio_set"])
        .build();
    if let Err(e) = r.block_entity_part(&kind, Ticks) {
        eprintln!("trenchline: searchlights and sirens will not work: {e:?}");
    }
    let mut used = Vec::new();
    for rack in &RACKS {
        let block = r.block_key(&ours(rack.id));
        used.push(block);
        r.block_part(block, Stands(rack));
        r.block_entity_part_on_block(block, Stands(rack));
    }
    let (lamp, siren) = (
        r.block_key(&ours("searchlight")),
        r.block_key(&ours("siren")),
    );
    r.block_part(lamp, Lamp);
    r.block_entity_part_on_block(lamp, Lamp);
    r.block_part(siren, Siren);
    r.block_entity_part_on_block(siren, Siren);
    let (bell, figure) = (
        r.block_key(&ours("gas_bell")),
        r.block_key(&ours("uniform_stand")),
    );
    r.block_part(bell, Bell);
    r.block_part(figure, Figure);
    let (phone, set) = (
        r.block_key(&ours("field_telephone")),
        r.block_key(&ours("radio_set")),
    );
    r.block_part(set, RadioSet);
    r.block_entity_part_on_block(set, RadioSet);
    used.extend([lamp, siren, bell, phone, set]);
    let racks = ids.map(|id| r.block_key(&ours(id))).to_vec();
    let _ = KEYS.set(Keys {
        used,
        racks,
        lamp,
        siren,
        bell,
        phone,
        set,
        crate_block: r.block_key(&ours("ammo_crate")),
        target: r.block_key(&ours("shooting_target")),
        decoy: r.block_key(&ours("helmet_on_a_stick")),
        stand: r.item_key(&ours("uniform_stand")),
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_click_takes_puts_or_swaps_what_it_points_at() {
        let near = [1, 0, 2];
        let some = [true, false, true];
        // Aimed at an empty place: a gun goes there, but anything else takes the nearest gun.
        assert_eq!(deed(&near, &some, true), Some(Deed::Put(1)));
        assert_eq!(deed(&near, &some, false), Some(Deed::Take(0)));
        assert_eq!(deed(&near, &[true; 3], true), Some(Deed::Swap(1)));
        assert_eq!(deed(&near, &[false; 3], false), None);
    }

    #[test]
    fn a_click_finds_the_spot_whichever_way_the_rack_looks() {
        let shelf = &RACKS[4];
        // Its first spot is at the upper west when it looks north.
        assert_eq!(nearest(shelf, 0.0, [0.2, 0.7, 0.5])[0], 0);
        // East of north: what was west is north.
        assert_eq!(nearest(shelf, 90.0, [0.5, 0.7, 0.2])[0], 0);
        assert_eq!(nearest(shelf, 180.0, [0.8, 0.7, 0.5])[0], 0);
        assert_eq!(nearest(shelf, 270.0, [0.5, 0.2, 0.8])[0], 3);
    }

    #[test]
    fn the_middle_is_gold_and_the_edge_is_not() {
        assert_eq!(ring(0.0), "gold");
        assert_eq!(ring(0.2), "blue");
        assert_eq!(ring(0.6), "none");
    }

    #[test]
    fn an_aim_points_as_a_player_looks() {
        let [x, y, z] = way([90.0, 0.0]);
        assert!(x < -0.99 && y.abs() < 1e-6 && z.abs() < 1e-6);
        assert!(way([0.0, 90.0])[1] > 0.99);
    }
}
