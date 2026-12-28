//! Flags that players paint themselves. A flag's picture goes with it wherever it goes: with the
//! item, and with the block that it is placed as. What it looks like is `engine::design`'s; the
//! editor and the cloth are `client::flags`'s.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

use mod_api::item::item_stack::ItemStack;
use mod_api::{
    BlockDropsEvent, BlockEntityPart, BlockEntityRenderBoundingBoxEvent, BlockEntitySubmitEvent,
    BlockEntityUpdateTagEvent, BlockHit, BlockKey, BlockPart, BlockUpdateFlags, ClientHost,
    Compound, Hand, ItemKey, LevelHost, LevelRef, LivingRef, PlayerRef, Registrar, ServerHost,
    SetPlacedByEvent, SoundSource, Tag, Text,
};

use crate::engine::design::{Design, colour};
use crate::net::Paint;
use crate::{ID, client, field, items};

type Pos = [i32; 3];

/// Of an item and of a block entity alike: what is painted on it.
const DESIGN: &str = "design";
const UPRIGHT: &str = "upright";
const BIG: &str = "big";
const POINTS: &str = "points";
/// Blocks from the eye to a flag that one paints, a little past a player's reach.
const REACH: f64 = 8.0;
const TOLD: f64 = 64.0;

struct Keys {
    item: ItemKey,
    /// On a pole.
    flag: BlockKey,
    /// Flat against a wall.
    wall: BlockKey,
}

static KEYS: OnceLock<Keys> = OnceLock::new();

#[derive(Default)]
struct State {
    /// What players painted, for the next tick: a message sees no inventory.
    asked: Vec<(u128, Paint)>,
    /// The side of a block that each player clicked last. A placed block is not told.
    clicked: Option<HashMap<u128, BlockHit>>,
}

static STATE: Mutex<State> = Mutex::new(State {
    asked: Vec::new(),
    clicked: None,
});

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn is_flag(stack: &ItemStack) -> bool {
    KEYS.get().is_some_and(|k| k.item == stack.item())
}

pub fn is_placed(block: BlockKey) -> bool {
    KEYS.get()
        .is_some_and(|k| [k.flag, k.wall].contains(&block))
}

/// A design as an item or a block has it, not yet looked into.
#[derive(Clone, Debug, PartialEq)]
pub struct Saved {
    pub upright: bool,
    pub big: bool,
    pub packed: Vec<u8>,
}

impl Saved {
    pub fn of(design: &Design) -> Self {
        Self {
            upright: design.upright,
            big: design.big,
            packed: design.packed(),
        }
    }

    pub fn read(&self) -> Option<Design> {
        Design::unpacked(self.upright, self.big, &self.packed)
    }
}

/// The design in an item's or a block's data.
pub fn saved(data: &Compound) -> Option<Saved> {
    let Some(Tag::Compound(d)) = data.get(&DESIGN.into()) else {
        return None;
    };
    let is = |key: &str| matches!(d.get(&key.into()), Some(Tag::Byte(1)));
    match d.get(&POINTS.into()) {
        Some(Tag::ByteArray(packed)) => Some(Saved {
            upright: is(UPRIGHT),
            big: is(BIG),
            packed: packed.clone(),
        }),
        _ => None,
    }
}

/// The design of a flag in hand. A new one is white.
pub fn on_item(stack: &ItemStack) -> Saved {
    saved(&items::data(stack)).unwrap_or_else(|| Saved::of(&Design::default()))
}

pub fn data(saved: &Saved) -> Compound {
    let bit = |on: bool| Tag::Byte(i8::from(on));
    let design = Compound::from([
        (UPRIGHT.into(), bit(saved.upright)),
        (BIG.into(), bit(saved.big)),
        (POINTS.into(), Tag::ByteArray(saved.packed.clone())),
    ]);
    Compound::from([(DESIGN.into(), Tag::Compound(design))])
}

pub fn clicked(player: u128, hit: &BlockHit) {
    let mut st = state();
    st.clicked.get_or_insert_default().insert(player, *hit);
}

pub fn asked(player: PlayerRef, paint: Paint) {
    let mut st = state();
    // More in one tick than a hand can do is not from our editor.
    if st.asked.len() < 64 {
        st.asked.push((player.uuid(), paint));
    }
}

/// Once a tick: what was painted.
pub fn tick(host: &mut dyn ServerHost) {
    for (who, paint) in std::mem::take(&mut state().asked) {
        if let Some(player) = host.player(who) {
            apply(host, player, paint);
        }
    }
    show_held(host);
}

pub fn logged_out(player: u128) {
    let mut st = state();
    st.clicked.get_or_insert_default().remove(&player);
}

pub fn stop() {
    *state() = State::default();
}

fn apply(host: &mut dyn ServerHost, player: PlayerRef, paint: Paint) -> Option<()> {
    // Whoever sent it, only a whole picture is kept.
    let design = Design::unpacked(paint.upright, paint.big, &paint.packed)?;
    let saved = Saved::of(&design);
    if player.is_spectator(host) == Some(true) {
        return None;
    }
    let level = player.level(host)?;
    let at = player.entity().position(host)?;
    let Some(pos) = paint.at else {
        let living = LivingRef::new(player.entity());
        let mut stack = living.hand_item(host, Hand::Main).filter(is_flag)?;
        if player.selected_slot(host) != Some(paint.slot.into()) {
            return None;
        }
        paint_on(&mut stack, &design);
        living.set_hand_item(host, Hand::Main, Some(stack)).ok()?;
        brush(host, level, at.map(|v| v.floor() as i32));
        return Some(());
    };
    let pos: Pos = pos.into();
    let eye = player.entity().eye_position(host)?;
    let far: f64 = (0..3)
        .map(|i| (f64::from(pos[i]) + 0.5 - eye[i]).powi(2))
        .sum();
    let near = far <= REACH * REACH && level.block(host, pos).is_some_and(is_placed);
    if !near || player.may_build(host) == Some(false) {
        return None;
    }
    let entity = host.block_entity(level, pos)?;
    let _ = entity.merge_data(host, data(&saved));
    brush(host, level, pos);
    Some(())
}

/// How it looks in a hand: the item's model has a square for each of these colours.
fn show(stack: &mut ItemStack, design: &Design) {
    let rgb = |c: u8| {
        let [r, g, b] = colour(c).map(i32::from);
        Tag::Int(r << 16 | g << 8 | b)
    };
    let kind = if design.upright { "tall" } else { "wide" };
    let look = Compound::from([
        ("strings".into(), Tag::List(vec![Tag::String(kind.into())])),
        (
            "colors".into(),
            Tag::List(design.cells().into_iter().map(rgb).collect()),
        ),
    ]);
    if let Err(e) = stack.set(&items::ModelData, look) {
        eprintln!("trenchline: could not show a flag's picture: {e:?}");
    }
}

/// A flag that is taken down keeps its picture.
pub fn drops(level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) {
    if !event.drops.iter().any(|d| is_flag(&d.stack)) {
        return;
    }
    let data_of = event.block_entity.and_then(|e| level.block_entity_data(e));
    let Some(design) = data_of.and_then(|d| saved(&d)).and_then(|s| s.read()) else {
        return;
    };
    for drop in event.drops.iter_mut().filter(|d| is_flag(&d.stack)) {
        paint_on(&mut drop.stack, &design);
    }
}

fn paint_on(stack: &mut ItemStack, design: &Design) {
    let mut all = items::data(stack);
    all.extend(data(&Saved::of(design)));
    items::set_data(stack, all);
    show(stack, design);
}

/// One given by a command has a picture, but not yet what the hand shows of it.
fn show_held(host: &mut dyn ServerHost) {
    for player in host.players().server_players() {
        let living = LivingRef::new(player.entity());
        let Some(mut stack) = living.hand_item(host, Hand::Main).filter(is_flag) else {
            continue;
        };
        if stack.get(&items::ModelData).is_some() {
            continue;
        }
        if let Some(design) = saved(&items::data(&stack)).and_then(|s| s.read()) {
            show(&mut stack, &design);
            let _ = living.set_hand_item(host, Hand::Main, Some(stack));
        }
    }
}

fn brush(host: &mut dyn ServerHost, level: LevelRef, pos: Pos) {
    let at = pos.map(|v| f64::from(v) + 0.5);
    let sound = "minecraft:item.dye.use";
    level.play_sound(host, sound, at, SoundSource::Blocks, 0.8, 1.0);
}

struct Flag {
    wall: bool,
}

#[mod_api::horizon_part]
impl BlockPart for Flag {
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let (level, pos) = (event.level, event.pos);
        let design = event.stack.map(on_item);
        let players = level.online_players(host).unwrap_or_default();
        let by = players
            .into_iter()
            .find(|p| Some(p.entity()) == event.placer);
        if let Some(by) = by
            && !self.wall
        {
            let hit = state().clicked.get_or_insert_default().remove(&by.uuid());
            // Put against the side of a block, it hangs there without a pole.
            if let Some(face) = hit.and_then(|h| sideways(h.face)) {
                let state = host.block_state_id(&format!("{ID}:wall_flag[facing={face}]"));
                let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
                if let Some(state) = state {
                    let _ = level.set_block(host, pos, state, flags);
                }
            }
            let name = by.name(host).unwrap_or_default();
            let line = Text::translate(
                format!("message.{ID}.flag_flies"),
                vec![Text::literal(name)],
            );
            let at = pos.map(|v| f64::from(v) + 0.5);
            field::tell_near(host, level, at, TOLD, &line);
            let sound = "minecraft:item.armor.equip_leather";
            level.play_sound(host, sound, at, SoundSource::Blocks, 1.0, 0.7);
        }
        if let (Some(design), Some(entity)) = (design, host.block_entity(level, pos)) {
            let _ = entity.merge_data(host, data(&design));
        }
    }
}

/// The side of a block that looks to a side.
fn sideways(face: [i32; 3]) -> Option<&'static str> {
    match face {
        [0, 0, -1] => Some("north"),
        [1, 0, 0] => Some("east"),
        [0, 0, 1] => Some("south"),
        [-1, 0, 0] => Some("west"),
        _ => None,
    }
}

struct Cloth;

#[mod_api::horizon_part]
impl mod_api::ItemPart for Cloth {
    fn item_decorations(&self, _: &dyn ClientHost, event: &mut mod_api::ItemDecorationsEvent<'_>) {
        client::flags::icon(event);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Flag {
    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        client::flags::placed(host, event, self.wall);
    }

    /// A big one reaches far out of its block.
    fn block_entity_render_bounding_box(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityRenderBoundingBoxEvent<'_>,
    ) {
        *event.bounds = [-4.0, -4.0, -4.0, 5.0, 5.0, 5.0];
    }
}

/// What the game asks of a flag by the type of its block entity.
struct Tells;

#[mod_api::horizon_part]
impl BlockPart for Tells {}

#[mod_api::horizon_part]
impl BlockEntityPart for Tells {
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        Some(event.entity.nbt.clone())
    }
}

pub fn register(r: &mut dyn Registrar) {
    let kind = r
        .block_entity_type("flag")
        .blocks(&["flag", "wall_flag"])
        .build();
    if let Err(e) = r.block_entity_part(&kind, Tells) {
        eprintln!("trenchline: flags will not keep what is painted on them: {e:?}");
    }
    let [flag, wall] = ["flag", "wall_flag"].map(|id| r.block_key(&format!("{ID}:{id}")));
    for (block, wall) in [(flag, false), (wall, true)] {
        r.block_part(block, Flag { wall });
        r.block_entity_part_on_block(block, Flag { wall });
    }
    let item = r.item_key(&format!("{ID}:flag"));
    r.item_part(item, Cloth);
    let _ = KEYS.set(Keys { item, flag, wall });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_design_is_the_same_after_it_was_saved() {
        let mut design = Design::default().turned();
        design.big = true;
        design.slab([3, 3], [20, 60], 17);
        let saved_as = data(&Saved::of(&design));
        let again = saved(&saved_as).unwrap();
        assert_eq!(again.read().unwrap(), design);
        assert_eq!(saved(&Compound::new()), None);
    }

    /// Its picture is put on what the loot table gives.
    #[test]
    fn both_kinds_of_placed_flag_give_the_flag_back() {
        for loot in [
            include_str!("../data/trenchline/loot_table/blocks/flag.json"),
            include_str!("../data/trenchline/loot_table/blocks/wall_flag.json"),
        ] {
            assert!(loot.contains("\"trenchline:flag\""));
        }
    }
}
