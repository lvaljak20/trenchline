//! What the weather does: rain turns bare earth to mud, washes gas out of the air and drives the
//! wind (`engine::wind`).

use std::sync::OnceLock;

use mod_api::{
    AttributeModifier, AttributeOperation, BlockKey, BlockPart, BlockSpeedFactorEvent, Host,
    Identifier, LevelRef, LivingRef, LoopContext, ModifierLifetime, Registrar, ServerHost,
};

use crate::ID;
use crate::engine::wind;
use crate::roofs;

/// Earth without grass, which rain softens.
const BARE: [&str; 6] = [
    "dirt",
    "coarse_dirt",
    "rooted_dirt",
    "dirt_path",
    "farmland",
    "clay",
];
const SPEED: &str = "minecraft:movement_speed";
/// What wet earth takes of one's speed.
const HEAVY: f64 = -0.22;
/// How fast one goes on real mud.
const MUD: f32 = 0.62;
const EVERY: i64 = 10;

static SOFT: OnceLock<Vec<BlockKey>> = OnceLock::new();

struct Mud;

#[mod_api::horizon_part]
impl BlockPart for Mud {
    fn block_speed_factor(&self, _: &dyn LoopContext, event: &mut BlockSpeedFactorEvent) {
        event.factor = event.factor.min(MUD);
    }
}

pub fn register(r: &mut dyn Registrar) {
    for id in ["mud", "muddy_mangrove_roots"] {
        let block = r.block_key(&format!("minecraft:{id}"));
        r.block_part(block, Mud);
    }
    let soft = BARE.map(|id| r.block_key(&format!("minecraft:{id}")));
    let _ = SOFT.set(soft.to_vec());
}

/// 0 when dry, 1 in rain, 2 in a thunderstorm.
pub fn wet(host: &dyn Host, level: LevelRef) -> u8 {
    match level.is_raining(host) {
        Some(true) => 1 + u8::from(level.is_thundering(host) == Some(true)),
        _ => 0,
    }
}

pub fn wind(host: &dyn Host, level: LevelRef) -> [f64; 2] {
    let time = level.game_time(host).unwrap_or(0);
    wind::wind(time, wet(host, level))
}

pub fn tick(host: &mut dyn ServerHost) {
    let Ok(id) = Identifier::parse(&format!("{ID}:wet_earth")) else {
        return;
    };
    for player in host.players().server_players() {
        let me = player.entity();
        let (Some(level), Some([x, y, z])) = (player.level(host), me.position(host)) else {
            continue;
        };
        if level.game_time(host).unwrap_or(0) % EVERY != 0 {
            continue;
        }
        let feet = [x, y + 0.2, z].map(|v| v.floor() as i32);
        // Farmland and paths are a little lower than a block.
        let ground = [x, y - 0.2, z].map(|v| v.floor() as i32);
        let sinks = level.is_raining_at(host, [feet[0], feet[1] + 1, feet[2]]) == Some(true)
            && !roofs::over(feet, |at| level.block(host, at))
            && me.on_ground(host) == Some(true)
            && level
                .block(host, ground)
                .is_some_and(|b| SOFT.get().is_some_and(|s| s.contains(&b)));
        let living = LivingRef::new(me);
        if sinks {
            let by =
                AttributeModifier::new(id.clone(), HEAVY, AttributeOperation::AddMultipliedTotal);
            living.replace_attribute_modifier(host, SPEED, by, ModifierLifetime::Transient);
        } else {
            living.remove_attribute_modifier(host, SPEED, &id);
        }
    }
}
