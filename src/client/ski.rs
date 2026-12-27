//! Skis. The player's own client moves the player, as it does when walking; the rules are in
//! `engine::ski`.

use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};

use mod_api::{
    BlockKey, ClientHost, EquipmentSlot, Hand, ItemKey, LivingRef, PlayerRef, Registrar,
};

use crate::ID;
use crate::engine::ski::{self, Run, Way};

/// What skis glide on.
const SNOW: [&str; 7] = [
    "minecraft:snow",
    "minecraft:snow_block",
    "minecraft:powder_snow",
    "minecraft:ice",
    "minecraft:packed_ice",
    "minecraft:blue_ice",
    "minecraft:frosted_ice",
];
/// The skis are pressed down this much each tick, so that the game still sees them on the ground.
const PRESS: f64 = -0.05;

struct Keys {
    skis: ItemKey,
    pole: ItemKey,
    snow: [BlockKey; 7],
}

static KEYS: OnceLock<Keys> = OnceLock::new();

#[derive(Default)]
struct State {
    speed: Way,
    /// The height the skis last stood at.
    stood: Option<f64>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn register(r: &mut dyn Registrar) {
    let _ = KEYS.set(Keys {
        skis: r.item_key(&format!("{ID}:skis")),
        pole: r.item_key(&format!("{ID}:ski_pole")),
        snow: SNOW.map(|id| r.block_key(id)),
    });
}

/// Before the player's own tick.
pub fn tick(host: &mut dyn ClientHost, player: PlayerRef) {
    if host.local_player() != Some(player) {
        return;
    }
    let Some((run, at)) = run(host, player) else {
        *state() = State::default();
        return;
    };
    let speed = {
        let mut st = state();
        let mut run = run;
        if let Some(height) = run.climbed {
            run.climbed = Some(height - st.stood.unwrap_or(height));
            st.stood = Some(at);
        }
        st.speed = ski::glide(st.speed, &run);
        st.speed
    };
    if speed == [0.0; 2] {
        return;
    }
    let press = if run.climbed.is_some() { PRESS } else { 0.0 };
    match host.move_local_player_by([speed[0], press, speed[1]]) {
        Ok(Some(made)) => {
            // Against a wall the speed that was lost is lost for good.
            let mut st = state();
            for (v, made) in st.speed.iter_mut().zip([made[0], made[2]]) {
                if made.abs() < v.abs() * 0.5 {
                    *v = made;
                }
            }
        }
        _ => *state() = State::default(),
    }
}

/// What the skier does, with the height of the feet for `climbed` when they are on the ground. None
/// for someone who is not on skis.
fn run(host: &dyn ClientHost, player: PlayerRef) -> Option<(Run, f64)> {
    let keys = KEYS.get()?;
    let entity = player.entity();
    let living = LivingRef::new(entity);
    if living.equipment(host, EquipmentSlot::Feet)?.item() != keys.skis {
        return None;
    }
    let flying = player.abilities(host).is_some_and(|a| a.flying);
    let carried = entity.is_passenger(host) == Some(true);
    if flying || carried || entity.is_in_water(host) == Some(true) {
        return None;
    }
    let at = entity.position(host)?;
    let [yaw, _] = entity.rotation(host)?;
    let (sin, cos) = f64::from(yaw).to_radians().sin_cos();
    let ground = entity.on_ground(host) == Some(true);
    let level = player.level(host)?;
    // A thin layer of snow is at the feet, a block of it below them.
    let snow = [0.1, -0.2].iter().any(|down| {
        let pos = [at[0], at[1] + down, at[2]].map(|v| v.floor() as i32);
        level
            .block(host, pos)
            .is_some_and(|b| keys.snow.contains(&b))
    });
    let down = |key: &str| matches!(host.mapping(key), Ok(Some(m)) if m.down);
    let pole = [Hand::Main, Hand::Off].into_iter().any(|h| {
        living
            .hand_item(host, h)
            .is_some_and(|s| s.item() == keys.pole)
    });
    let run = Run {
        look: [-sin, cos],
        push: down("key.forward"),
        brake: down("key.sneak") || down("key.back"),
        pole,
        snow,
        climbed: ground.then_some(at[1]),
    };
    Some((run, at[1]))
}
