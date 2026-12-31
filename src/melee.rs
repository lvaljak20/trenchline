//! Close combat: clubs that stun, knives that kill from behind, and the butt of a gun.

use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};

use mod_api::{
    ActiveEffect, EffectKey, EntityRef, ItemKey, LivingIncomingDamageEvent, LivingRef, Registrar,
    ServerHost, SoundSource,
};

use crate::ID;
use crate::engine::ballistics::V3;

/// Clubs, and the ticks for which one who is hit well can hardly move.
const CLUBS: [(&str, i32); 2] = [("trench_club", 30), ("trench_mace", 45)];
/// Knives, and how much more a stab in the back does.
const KNIVES: [(&str, f32); 2] = [("trench_knife", 2.5), ("commando_dagger", 4.0)];
/// A blow this hard stuns: one that was not swung in haste.
const WELL: f32 = 6.0;
/// Whom a knife comes from behind to: the way to it and the way they look part by this much.
const BEHIND: f64 = -0.35;

struct Keys {
    clubs: Vec<(ItemKey, i32)>,
    knives: Vec<(ItemKey, f32)>,
    slow: EffectKey,
    weak: EffectKey,
}

static KEYS: OnceLock<Keys> = OnceLock::new();

/// What a hit did besides its harm. The game does not take that while it works out the hit.
enum Blow {
    Stun(i32),
    Back,
}

static BLOWS: LazyLock<Mutex<Vec<(u32, Blow)>>> = LazyLock::new(Mutex::default);

fn blows() -> MutexGuard<'static, Vec<(u32, Blow)>> {
    BLOWS.lock().unwrap_or_else(|e| e.into_inner())
}

/// Whether a blow from `from` falls on the back of one at `at` who looks along `view`.
fn behind(from: V3, at: V3, view: V3) -> bool {
    let to = [from[0] - at[0], from[2] - at[2]];
    let long = to[0].hypot(to[1]) * view[0].hypot(view[2]);
    long > 1e-6 && (to[0] * view[0] + to[1] * view[2]) / long < BEHIND
}

/// Someone is about to be hurt.
pub fn hurt(event: &mut LivingIncomingDamageEvent<'_>) {
    let (Some(keys), Some(weapon)) = (KEYS.get(), event.weapon) else {
        return;
    };
    if !event.source.damage_type.ends_with("player_attack") {
        return;
    }
    let (item, who) = (weapon.item(), event.entity as u32);
    let harm = event.container.new_damage();
    if let Some((_, much)) = keys.knives.iter().find(|(k, _)| *k == item)
        && let Some(from) = event.source.position
        && behind(from, event.victim.position, event.victim.view)
    {
        event.container.set_new_damage(harm * much);
        blows().push((who, Blow::Back));
    }
    if let Some((_, ticks)) = keys.clubs.iter().find(|(k, _)| *k == item)
        && harm >= WELL
    {
        blows().push((who, Blow::Stun(*ticks)));
    }
}

/// They reel for so many ticks: slow, and with no strength in the arms.
pub fn stun(host: &mut dyn ServerHost, who: EntityRef, ticks: i32) {
    let Some(keys) = KEYS.get() else { return };
    let living = LivingRef::new(who);
    if living.health(host).is_none_or(|h| h <= 0.0) {
        return;
    }
    for (effect, much) in [(keys.slow, 3), (keys.weak, 1)] {
        let effect = ActiveEffect::new(effect, ticks, much, false, false, true);
        living.add_effect(host, &effect);
    }
    sound(host, who, "minecraft:entity.player.attack.knockback", 0.7);
}

fn sound(host: &mut dyn ServerHost, who: EntityRef, name: &str, pitch: f32) {
    if let (Some(level), Some(at)) = (who.level(host), who.position(host)) {
        level.play_sound(host, name, at, SoundSource::Players, 1.0, pitch);
    }
}

/// Once a tick.
pub fn tick(host: &mut dyn ServerHost) {
    let all = std::mem::take(&mut *blows());
    for (id, blow) in all {
        let Some(who) = host.entity(id) else { continue };
        match blow {
            Blow::Stun(ticks) => stun(host, who, ticks),
            Blow::Back => sound(host, who, "minecraft:entity.player.attack.crit", 0.6),
        }
    }
}

pub fn stop() {
    blows().clear();
}

pub fn register(r: &mut dyn Registrar) {
    let clubs = CLUBS.map(|(id, n)| (r.item_key(&format!("{ID}:{id}")), n));
    let knives = KNIVES.map(|(id, n)| (r.item_key(&format!("{ID}:{id}")), n));
    let _ = KEYS.set(Keys {
        clubs: clubs.into(),
        knives: knives.into(),
        slow: r.effect_key("minecraft:slowness"),
        weak: r.effect_key("minecraft:weakness"),
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_knife_must_come_from_behind() {
        let (at, south) = ([0.0, 64.0, 0.0], [0.0, 0.0, 1.0]);
        assert!(behind([0.0, 64.0, -2.0], at, south));
        assert!(behind([1.0, 66.0, -1.5], at, south));
        assert!(!behind([2.0, 64.0, 0.0], at, south));
        assert!(!behind([0.0, 64.0, 2.0], at, south));
        // One who looks straight down has no back.
        assert!(!behind([0.0, 64.0, 2.0], at, [0.0, -1.0, 0.0]));
    }
}
