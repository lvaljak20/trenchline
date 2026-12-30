//! Who would die lies wounded instead, while a friend is near enough to help. Morphine or a medkit
//! gets them up again. Alone, death is as it always was.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard};

use mod_api::{
    Hand, Holder, HostSide, InteractionResult, ItemPart, LivingDeathEvent, LivingRef, PlayerRef,
    Registrar, ServerHost, SoundSource, Text, UseItemEvent,
};

use crate::engine::ballistics;
use crate::{ID, client, config, hospital, kit, server};

const SECONDS: i64 = 30;
/// Enough that the shot that felled them is not followed by the next one's end.
const HEALTH: f32 = 8.0;
const SAVED: f32 = 10.0;
/// A friend farther away than this cannot help.
const HELP: f64 = 64.0;
/// What nobody can be saved from.
const FINAL: [&str; 3] = [
    "minecraft:out_of_world",
    "minecraft:generic_kill",
    "minecraft:outside_border",
];
/// What gets the wounded up, and whether only a medic knows how.
const HEALS: [(&str, bool); 3] = [("morphine", false), ("medkit", false), ("bandage", true)];

#[derive(Clone, Copy)]
struct Down {
    ticks: i64,
    at: [f64; 3],
}

static STATE: LazyLock<Mutex<HashMap<u128, Down>>> = LazyLock::new(Mutex::default);

/// Who wants to help whom, with what is in which hand. Done in the next tick, because the others
/// cannot be changed during a player's own turn.
type Ask = (u128, u128, Hand);
static ASKS: Mutex<Vec<Ask>> = Mutex::new(Vec::new());

fn asks() -> MutexGuard<'static, Vec<Ask>> {
    ASKS.lock().unwrap_or_else(|e| e.into_inner())
}

fn state() -> MutexGuard<'static, HashMap<u128, Down>> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn is(player: u128) -> bool {
    state().contains_key(&player)
}

fn message(key: &str, with: Vec<Text>) -> Text {
    Text::translate(format!("message.{ID}.{key}"), with)
}

/// A player is about to die. Whether they fall wounded instead.
pub fn falls(host: &mut dyn ServerHost, event: &LivingDeathEvent<'_>) -> bool {
    if event.kind != "minecraft:player" || !config::wounded_can_be_saved() {
        return false;
    }
    let all = host.players().server_players();
    let Some(player) = all.iter().find(|p| p.entity().id() == event.entity) else {
        return false;
    };
    let id = player.uuid();
    // A second time it is the end.
    if state().remove(&id).is_some() || FINAL.contains(&event.source.damage_type) {
        return false;
    }
    if all.len() < 2 || !LivingRef::new(player.entity()).set_health(host, HEALTH) {
        return false;
    }
    let ticks = SECONDS * 20;
    let at = player.entity().position(host).unwrap_or_default();
    state().insert(id, Down { ticks, at });
    true
}

fn far(host: &dyn ServerHost, a: PlayerRef, b: PlayerRef) -> Option<f64> {
    if a.level(host)? != b.level(host)? {
        return None;
    }
    let (p, q) = (a.entity().position(host)?, b.entity().position(host)?);
    Some((0..3).map(|i| (p[i] - q[i]).powi(2)).sum::<f64>().sqrt())
}

pub fn tick(host: &mut dyn ServerHost) {
    if state().is_empty() {
        return;
    }
    let all = host.players().server_players();
    let who = |id: u128| all.iter().copied().find(|p| p.uuid() == id);
    let wanted = std::mem::take(&mut *asks());
    for (from, to, hand) in wanted {
        if let (Some(giver), Some(friend)) = (who(from), who(to)) {
            helped(host, giver, friend, hand);
        }
    }
    let down: Vec<(u128, Down)> = state().iter().map(|(k, v)| (*k, *v)).collect();
    for (id, Down { ticks: left, at }) in down {
        let Some(&player) = all.iter().find(|p| p.uuid() == id) else {
            // Leaving saves nobody: the time goes on when they are back.
            continue;
        };
        let helpers: Vec<(PlayerRef, f64)> = all
            .iter()
            .filter(|p| p.uuid() != id && !is(p.uuid()) && p.is_spectator(host) != Some(true))
            .filter(|p| {
                LivingRef::new(p.entity())
                    .health(host)
                    .is_some_and(|h| h > 0.0)
            })
            .filter_map(|p| Some((*p, far(host, player, *p)?)))
            .filter(|(_, d)| *d <= HELP)
            .collect();
        if left <= 0 || helpers.is_empty() {
            state().remove(&id);
            server::lie(host, player, false);
            let me = player.entity();
            me.set_damage_cooldown_time(host, 0);
            me.hurt(host, "minecraft:generic_kill", 1000.0, None, None);
            continue;
        }
        let at = player.entity().position(host).unwrap_or(at);
        // Nobody gets well lying there.
        let living = LivingRef::new(player.entity());
        if living.health(host).is_some_and(|h| h > HEALTH) {
            living.set_health(host, HEALTH);
        }
        if hospital::carried(id) {
            // On a stretcher the time stands still.
            state().insert(id, Down { ticks: left, at });
            continue;
        }
        state().insert(
            id,
            Down {
                ticks: left - 1,
                at,
            },
        );
        if left % 10 == 0 {
            server::lie(host, player, true);
        }
        if left % 20 == 0 {
            let time = Text::literal((left / 20).to_string());
            let _ = player.action_bar(host, message("you_are_down", vec![time.clone()]));
            let name = Text::literal(player.name(host).unwrap_or_default());
            for (friend, d) in helpers {
                let with = vec![name.clone(), Text::literal(format!("{d:.0}")), time.clone()];
                let _ = friend.action_bar(host, message("friend_is_down", with));
            }
        }
    }
}

struct Healing {
    /// Only one with a Medic's Bag can save someone with it.
    medic: bool,
}

#[mod_api::horizon_part]
impl ItemPart for Healing {
    /// Before a wounded friend it is for them, and else for oneself.
    // The game does not tell mods when one player clicks another, so this looks who is in front.
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let host = match host {
            HostSide::Server(host) => host,
            HostSide::Client(host) => {
                let me = Holder::Player(host.local_player()?.uuid());
                let knows = !self.medic || kit::worn(host, me).iter().any(|w| w == hospital::BAG);
                let helps = knows && client::prone::before_wounded(host);
                return helps.then_some(InteractionResult::Success);
            }
        };
        let (from, giver) = (event.player, host.player(event.player)?);
        if self.medic && !kit::wears(from, hospital::BAG) {
            return None;
        }
        let eye = giver.entity().eye_position(host)?;
        let [yaw, pitch] = giver.entity().rotation(host)?.map(f64::from);
        let look = ballistics::look(yaw, pitch);
        let found = {
            let st = state();
            let mut others = st.iter().filter(|(id, _)| **id != from);
            let near = others.find(|(_, d)| ballistics::points_at(eye, look, d.at, true));
            near.map(|(id, _)| *id)
        };
        asks().push((from, found?, event.hand));
        Some(InteractionResult::Success)
    }
}

pub fn register(r: &mut dyn Registrar) {
    for (id, medic) in HEALS {
        let key = r.item_key(&format!("{ID}:{id}"));
        r.item_part(key, Healing { medic });
    }
}

fn helped(host: &mut dyn ServerHost, giver: PlayerRef, friend: PlayerRef, hand: Hand) {
    let me = LivingRef::new(giver.entity());
    let Some(held) = me.hand_item(host, hand) else {
        return;
    };
    if is(giver.uuid()) || !save(host, giver, friend, kit::wears(giver.uuid(), hospital::BAG)) {
        return;
    }
    if giver.is_creative(host) != Some(true) {
        let _ = me.set_hand_item(host, hand, held.shrink(1));
    }
}

/// Gets someone wounded up again. False when they were not.
pub fn save(host: &mut dyn ServerHost, giver: PlayerRef, friend: PlayerRef, whole: bool) -> bool {
    if state().remove(&friend.uuid()).is_none() {
        return false;
    }
    server::lie(host, friend, false);
    let living = LivingRef::new(friend.entity());
    let all = living.max_health(host).unwrap_or(SAVED);
    living.set_health(host, if whole { all } else { SAVED });
    let names = [giver, friend].map(|p| Text::literal(p.name(host).unwrap_or_default()));
    let [by, whom] = names;
    let _ = friend.action_bar(host, message("you_are_saved", vec![by]));
    let _ = giver.action_bar(host, message("you_saved", vec![whom]));
    if let (Some(level), Some(at)) = (friend.level(host), friend.entity().position(host)) {
        let sound = "minecraft:item.bottle.fill";
        level.play_sound(host, sound, at, SoundSource::Players, 1.0, 1.2);
    }
    true
}

pub fn stop() {
    state().clear();
    asks().clear();
}
