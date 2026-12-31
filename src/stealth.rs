//! Going unseen and unheard: face paint in the dark, and cloth over the boots.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard};

use mod_api::{EntityRef, Host, LevelRef, LightLayer, LivingVisibilityEvent, ServerHost};

use crate::engine::ballistics::V3;
use crate::{kit, night};

pub const PAINT: &str = "face_paint";
pub const CLOTHS: &str = "cloth_boots";
/// What is left of how far one is seen, painted and in the dark, or on quiet feet.
const DARK: f64 = 0.45;
const QUIET: f64 = 0.8;
/// Light from which on a painted face is seen as any other.
const LIGHT: i32 = 7;
/// How near a step must be to a quiet player to be theirs, in blocks.
const OWN: f64 = 1.6;

#[derive(Clone, Copy)]
struct Hidden {
    level: LevelRef,
    at: V3,
    paint: bool,
    /// Their steps make no sound. Running is heard whatever is on the boots.
    quiet: bool,
}

/// By the game's number for the entity: a hook is not told whose player it is.
static STATE: LazyLock<Mutex<HashMap<u32, Hidden>>> = LazyLock::new(Mutex::default);

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, HashMap<u32, Hidden>> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Once a tick.
pub fn tick(host: &mut dyn ServerHost) {
    let mut now = HashMap::new();
    for player in host.players().server_players() {
        let id = player.uuid();
        let (paint, cloths) = (kit::wears(id, PAINT), kit::wears(id, CLOTHS));
        if !paint && !cloths {
            continue;
        }
        let e = player.entity();
        if let (Some(level), Some(at)) = (player.level(host), e.position(host)) {
            let quiet = cloths && e.is_sprinting(host) != Some(true);
            let hidden = Hidden {
                level,
                at,
                paint,
                quiet,
            };
            now.insert(e.id(), hidden);
        }
    }
    *state() = now;
}

/// Whether the steps of this one are not heard.
pub fn is_quiet(entity: u32) -> bool {
    state().get(&entity).is_some_and(|h| h.quiet)
}

pub fn is_quiet_entity(entity: EntityRef) -> bool {
    is_quiet(entity.id())
}

/// Whether a sound at this place is the step of someone with cloth on their boots.
pub fn swallows(level: LevelRef, at: V3, sound: &str) -> bool {
    if !is_step(sound) {
        return false;
    }
    let near = |h: &Hidden| {
        let far: f64 = (0..3).map(|i| (h.at[i] - at[i]).powi(2)).sum();
        h.quiet && h.level == level && far <= OWN * OWN
    };
    state().values().any(near)
}

/// A block's step, not a mob's.
pub fn is_step(sound: &str) -> bool {
    let path = sound.split_once(':').map_or(sound, |(_, p)| p);
    path.starts_with("block.") && path.ends_with(".step")
}

/// Monsters see those less far who took care of it.
pub fn hide(host: &dyn Host, event: &mut LivingVisibilityEvent) {
    let entity = event.entity.entity();
    let Some(h) = state().get(&entity.id()).copied() else {
        return;
    };
    if h.quiet {
        event.visibility *= QUIET;
    }
    let cell = [h.at[0], h.at[1] + 1.5, h.at[2]].map(|v| v.floor() as i32);
    let light = |layer| h.level.brightness(host, layer, cell).unwrap_or(15);
    let lit = light(LightLayer::Block) >= LIGHT
        || !night::dark(host, h.level) && light(LightLayer::Sky) >= LIGHT;
    if h.paint && !lit {
        event.visibility *= DARK;
    }
}

pub fn stop() {
    state().clear();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_steps_on_blocks_are_swallowed() {
        assert!(is_step("minecraft:block.grass.step") && is_step("block.stone.step"));
        assert!(!is_step("minecraft:block.grass.break"));
        assert!(!is_step("minecraft:entity.zombie.step"));
    }
}
