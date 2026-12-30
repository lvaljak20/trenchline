//! Opens doors for one whose hands are busy: with a gun in hand the use button aims it.

use std::sync::{Mutex, MutexGuard, OnceLock};

use mod_api::item::item_stack::ItemStack;
use mod_api::{
    BlockFace, BlockKey, Direction, Hand, ItemKey, LivingRef, PlayerRef, Registrar, ServerHost,
};

/// As far as a hand reaches in survival.
const REACH: f64 = 4.5;
/// What it opens, and what opens iron doors. Chests and stations have the usual button.
const OPENS: [&str; 5] = [
    "minecraft:doors",
    "minecraft:trapdoors",
    "minecraft:fence_gates",
    "minecraft:buttons",
    "#lever",
];

static STICK: OnceLock<(ItemKey, BlockKey)> = OnceLock::new();
/// Who pressed the key. Done in the next tick.
static ASKS: Mutex<Vec<u128>> = Mutex::new(Vec::new());

fn asks() -> MutexGuard<'static, Vec<u128>> {
    ASKS.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn asked(player: PlayerRef) {
    let mut all = asks();
    if !all.contains(&player.uuid()) {
        all.push(player.uuid());
    }
}

fn open(host: &mut dyn ServerHost, id: u128) -> Option<()> {
    let player = host.player(id)?;
    let me = player.entity();
    if player.is_spectator(host) == Some(true)
        || crate::downed::is(id)
        || LivingRef::new(me).alive(host) == Some(false)
    {
        return None;
    }
    let level = player.level(host)?;
    let hit = me.pick(host, REACH).filter(|hit| !hit.miss)?;
    let block = level.block(host, hit.block)?;
    let (stick, lever) = *STICK.get()?;
    let opens = |tag: &str| match tag {
        "#lever" => block == lever,
        tag => host.block_in_tag(block, tag) == Some(true),
    };
    if !OPENS.iter().any(|tag| opens(tag)) || player.may_interact(host, hit.block) != Some(true) {
        return None;
    }
    // The game's own click, so that both halves, the sound and iron doors are as always.
    let face = match hit.face {
        BlockFace::Down => Direction::Down,
        BlockFace::North => Direction::North,
        BlockFace::South => Direction::South,
        BlockFace::West => Direction::West,
        BlockFace::East => Direction::East,
        _ => Direction::Up,
    };
    let used = level.use_item_on_block(host, hit.block, ItemStack::of(stick), face);
    if let Err(e) = used {
        eprintln!("trenchline: a door stays as it is: {e:?}");
        return None;
    }
    LivingRef::new(me).swing(host, Hand::Off, true);
    Some(())
}

/// Once a tick.
pub fn tick(host: &mut dyn ServerHost) {
    let all = std::mem::take(&mut *asks());
    for id in all {
        open(host, id);
    }
}

pub fn stop() {
    asks().clear();
}

pub fn register(r: &mut dyn Registrar) {
    let _ = STICK.set((
        r.item_key("minecraft:stick"),
        r.block_key("minecraft:lever"),
    ));
}
