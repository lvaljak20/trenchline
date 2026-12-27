//! Skis. The player's own client moves the player, as it does when walking; the rules are in
//! `engine::ski`.

use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};

use mod_api::{
    BlockEntityDrawContext, BlockKey, ClientHost, CrosshairTarget, EntityTypeKey, Hand, Holder,
    HumanoidPart, ItemKey, LivingRef, MovementInputEvent, PartOverride, PartPose, PlayerRef,
    Registrar, SetPlayerPoseEvent,
};

use super::worn;
use crate::ID;
use crate::engine::ski::{self, Run, Way};
use crate::skis::{self, SKIS};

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
/// More than this in a tick is a teleport, in blocks.
const LEAP: f64 = 4.0;

/// How fast the side keys turn the skier, in degrees a second.
const STEER: f64 = 110.0;
/// How far the tips may point away from where the skier looks, in degrees.
const ASIDE: f32 = 40.0;
/// Height of the eyes over the skis, in blocks.
const EYES: f32 = 1.62;
/// Texels from the middle to each foot.
const FOOT: f32 = 1.9;

struct Keys {
    skis: EntityTypeKey,
    figure: EntityTypeKey,
    pole: ItemKey,
    snow: [BlockKey; 7],
}

static KEYS: OnceLock<Keys> = OnceLock::new();

#[derive(Default)]
struct State {
    /// The player of this client is on skis.
    on: bool,
    /// Its keys go to the skis, not to its feet.
    gliding: bool,
    /// The game's clock at the last frame.
    clock: u64,
    speed: Way,
    /// Where the skis were a tick ago.
    was: Option<[f64; 3]>,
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
        skis: r.entity_type_key(SKIS),
        figure: r.entity_type_key("minecraft:mannequin"),
        pole: r.item_key(&format!("{ID}:ski_pole")),
        snow: SNOW.map(|id| r.block_key(id)),
    });
}

/// Before the player's own tick.
pub fn tick(host: &mut dyn ClientHost, player: PlayerRef) {
    if host.local_player() != Some(player) {
        return;
    }
    let on = skis::on(host, Holder::Player(player.uuid()));
    let Some((run, at)) = on.then(|| run(host, player)).flatten() else {
        let mut st = state();
        *st = State {
            on,
            clock: st.clock,
            ..State::default()
        };
        return;
    };
    let speed = {
        let mut st = state();
        let mut run = run;
        st.on = true;
        st.gliding = true;
        // Whoever was teleported stands still.
        let far = |was: [f64; 3]| (at[0] - was[0]).hypot(at[2] - was[2]) > LEAP;
        if st.was.replace(at).is_some_and(far) {
            st.speed = [0.0; 2];
            st.stood = None;
        }
        if let Some(height) = run.climbed {
            run.climbed = Some(height - st.stood.unwrap_or(height));
            st.stood = Some(at[1]);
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
        _ => state().speed = [0.0; 2],
    }
}

/// What the skier does, and where. `climbed` is the height of the feet when they are on the ground. None
/// for one who flies, rides or swims.
fn run(host: &dyn ClientHost, player: PlayerRef) -> Option<(Run, [f64; 3])> {
    let keys = KEYS.get()?;
    let entity = player.entity();
    let living = LivingRef::new(entity);
    let flying = player.abilities(host).is_some_and(|a| a.flying);
    let carried = entity.is_passenger(host) == Some(true);
    if flying || carried || entity.is_in_water(host) == Some(true) {
        return None;
    }
    let at = entity.position(host)?;
    let [yaw, _] = entity.rotation(host)?;
    let (sin, cos) = f64::from(yaw).to_radians().sin_cos();
    let ground = host.local_is_on_ground();
    let level = player.level(host)?;
    // A thin layer of snow is at the feet, a block of it below them.
    let snow = [0.1, -0.2].iter().any(|down| {
        let pos = [at[0], at[1] + down, at[2]].map(|v| v.floor() as i32);
        level
            .block(host, pos)
            .is_some_and(|b| keys.snow.contains(&b))
    });
    let down = |key: &str| matches!(host.mapping(key), Ok(Some(m)) if m.down);
    let has_pole = |h: &Hand| {
        living
            .hand_item(host, *h)
            .is_some_and(|s| s.item() == keys.pole)
    };
    let poles = [Hand::Main, Hand::Off].iter().filter(|h| has_pole(h));
    let run = Run {
        look: [-sin, cos],
        push: down("key.forward"),
        brake: down("key.back"),
        poles: poles.count(),
        snow,
        climbed: ground.then_some(at[1]),
    };
    Some((run, at))
}

/// The keys that walk are the skis' while the player is on them. Sneaking still gets off.
pub fn walk(event: &mut MovementInputEvent) {
    if state().gliding {
        event.forward = 0.0;
        event.strafe = 0.0;
        event.sprint = false;
    }
}

/// Every frame: the side keys turn the skier.
pub fn steer(host: &mut dyn ClientHost, clock: u64) {
    let dt = {
        let mut st = state();
        let dt = clock.saturating_sub(st.clock).min(100) as f64 / 1000.0;
        st.clock = clock;
        if !st.gliding {
            return;
        }
        dt
    };
    let down = |key: &str| matches!(host.mapping(key), Ok(Some(m)) if m.down);
    let way = f64::from(u8::from(down("key.right"))) - f64::from(u8::from(down("key.left")));
    if way == 0.0 {
        return;
    }
    if let Some([yaw, pitch]) = host.local_player().and_then(|p| p.entity().rotation(host)) {
        let _ = host.set_local_rotation(yaw + (way * STEER * dt) as f32, pitch);
    }
}

/// Whether the player points at skis or a uniform stand. A gun must not keep them from using it.
pub fn pointed_at(host: &dyn ClientHost) -> bool {
    let Some(CrosshairTarget::Entity { entity, .. }) = host.crosshair_target() else {
        return false;
    };
    KEYS.get()
        .is_some_and(|k| [k.skis, k.figure].map(Some).contains(&entity.kind(host)))
}

/// Draws both skis, in the frame of a model that stands: +y down, the front to -z, and the origin
/// 24 texels above the ground.
fn draw_pair(draw: &mut dyn BlockEntityDrawContext) {
    let Some(shape) = worn::KEPT.get("skis") else {
        return;
    };
    let posed: Vec<_> = shape
        .parts
        .iter()
        .map(|(index, part)| {
            let side = if *part == HumanoidPart::RightLeg {
                -FOOT
            } else {
                FOOT
            };
            PartOverride::new(*index, PartPose::ZERO.translated(side, 12.0, 0.0), true)
        })
        .collect();
    draw.scale([-1.0, -1.0, 1.0]);
    draw.translate([0.0, -1.5, 0.0]);
    draw.kept_model(shape.model, &posed, shape.sprite, 0xFF_FFFF);
}

/// The player's own skis, seen when looking down.
pub fn draw_own(host: &dyn ClientHost, draw: &mut dyn BlockEntityDrawContext) {
    let (on, speed) = {
        let st = state();
        (st.on, st.speed)
    };
    let rotation = host.local_player().and_then(|p| p.entity().rotation(host));
    let (true, Some([yaw, pitch])) = (on, rotation) else {
        return;
    };
    draw.push();
    draw.rotate_about([1.0, 0.0, 0.0], pitch, [0.0; 3]);
    draw.translate([0.0, -EYES, 0.0]);
    draw.rotate_about([0.0, 1.0, 0.0], aside(speed, yaw), [0.0; 3]);
    draw_pair(draw);
    draw.pop();
}

/// How far to the left of the look the skis go, in degrees.
fn aside(speed: Way, yaw: f32) -> f32 {
    if speed == [0.0; 2] {
        return 0.0;
    }
    let way = (-speed[0]).atan2(speed[1]).to_degrees() as f32;
    let off = (yaw - way + 180.0).rem_euclid(360.0) - 180.0;
    off.clamp(-ASIDE, ASIDE)
}

/// A skier stands still on both legs, and swings the arms only to push.
pub fn pose(event: &mut SetPlayerPoseEvent<'_>) {
    if !worn::on_skis(event.player.id, event.player_ref.uuid()) {
        return;
    }
    for part in [HumanoidPart::RightLeg, HumanoidPart::LeftLeg] {
        if let Some(rest) = event.pose.at_rest(part) {
            let _ = event.pose.set(part, rest);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tips_point_where_the_skis_go() {
        // Yaw 0 looks to +z and 90 to -x.
        assert_eq!(aside([0.0; 2], 50.0), 0.0);
        assert!(aside([0.0, 0.5], 0.0).abs() < 1e-3);
        // Looking to the right of the way, the tips are to the left.
        assert!((aside([0.0, 0.5], 20.0) - 20.0).abs() < 1e-3);
        assert!((aside([-0.5, 0.0], 80.0) + 10.0).abs() < 1e-3);
        assert_eq!(aside([0.0, 0.5], 180.0).abs(), ASIDE);
    }
}
