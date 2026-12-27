//! The Weapon Station and the Attachment Bench on the server: who may use one, and what it does.

use mod_api::{
    BlockPart, InteractionResult, ItemKey, LivingRef, PlayerRef, Registrar, ServerHost,
    SoundSource, UseWithoutItemEvent,
};

use crate::engine::craft;
use crate::engine::fit::fitted;
use crate::items::{self, Catalog};
use crate::net::{self, Craft, Fit, Open};
use crate::server::put;

/// Blocks from the eye to the middle of the bench, a little past a player's reach.
const REACH: f64 = 8.0;
/// The most one press of the button makes.
pub const MOST: u32 = 8;

struct Bench {
    attachments: bool,
}

#[mod_api::horizon_part]
impl BlockPart for Bench {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let open = Open {
            at: event.click.pos.into(),
            bench: self.attachments,
        };
        let _ = net::channels()?.open.send(host, player, &open);
        Some(InteractionResult::Success)
    }
}

pub fn register(r: &mut dyn Registrar) {
    if let Some(c) = items::catalog() {
        r.block_part(c.station, Bench { attachments: false });
        r.block_part(c.bench, Bench { attachments: true });
    }
}

/// Whether the player stands at such a bench and may use it.
fn at_bench(host: &dyn ServerHost, player: PlayerRef, pos: [i32; 3], bench: bool) -> bool {
    let entity = player.entity();
    let alive = LivingRef::new(entity).health(host).is_some_and(|h| h > 0.0);
    if !alive || player.is_spectator(host) == Some(true) {
        return false;
    }
    let (Some(eye), Some(level)) = (entity.eye_position(host), player.level(host)) else {
        return false;
    };
    let far: f64 = (0..3)
        .map(|i| (eye[i] - f64::from(pos[i]) - 0.5).powi(2))
        .sum();
    // Far away is asked first: it also keeps a client from reading blocks it cannot see.
    far <= REACH * REACH
        && items::catalog().is_some_and(|c| {
            level.block(host, pos) == Some(if bench { c.bench } else { c.station })
        })
}

pub fn carried(host: &dyn ServerHost, player: PlayerRef, items: &[ItemKey]) -> u32 {
    let slots = player.inventory_slots(host).unwrap_or_default();
    let ours = slots.iter().filter(|(_, s)| items.contains(&s.item()));
    ours.map(|(_, s)| s.count()).sum()
}

/// Takes `count` of `items` from the player. False, with some perhaps taken, if a slot refuses.
pub fn take(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    items: &[ItemKey],
    mut count: u32,
) -> bool {
    for (slot, stack) in player.inventory_slots(host).unwrap_or_default() {
        if count == 0 {
            break;
        }
        if items.contains(&stack.item()) {
            let n = stack.count().min(count);
            if !put(host, player, slot, stack.shrink(n)) {
                return false;
            }
            count -= n;
        }
    }
    count == 0
}

pub fn give(host: &mut dyn ServerHost, player: PlayerRef, item: ItemKey, count: u32, most: u32) {
    for stack in items::stacks(item, count, most) {
        if let Err(e) = player.give_stack(host, stack) {
            eprintln!("trenchline: could not give an item: {e:?}");
        }
    }
}

fn sound(host: &mut dyn ServerHost, player: PlayerRef, name: &str) {
    if let (Some(level), Some(at)) = (player.level(host), player.entity().eye_position(host)) {
        level.play_sound_except(host, name, at, SoundSource::Blocks, 0.7, 1.0, None);
    }
}

pub fn craft(host: &mut dyn ServerHost, player: PlayerRef, ask: &Craft) {
    let Some(making) = items::catalog().and_then(|c| c.makings.get(usize::from(ask.recipe))) else {
        return;
    };
    if !at_bench(host, player, ask.at.into(), false) {
        return;
    }
    let recipe = making.recipe;
    let mut times = u32::from(ask.times).min(MOST);
    if player.is_creative(host) != Some(true) {
        let have: Vec<u32> = making
            .cost
            .iter()
            .map(|items| carried(host, player, items))
            .collect();
        times = craft::times(recipe.cost, &have, times);
        for (items, cost) in making.cost.iter().zip(recipe.cost) {
            if times > 0 && !take(host, player, items, cost.count * times) {
                return;
            }
        }
    }
    if times == 0 {
        return;
    }
    let gun = items::catalog().is_some_and(|c| c.guns.iter().any(|g| g.item == making.result));
    let most = if gun { 1 } else { 16 };
    give(host, player, making.result, recipe.count * times, most);
    sound(host, player, "minecraft:block.smithing_table.use");
}

pub fn fit(host: &mut dyn ServerHost, player: PlayerRef, ask: &Fit) {
    let Some(Catalog { guns, parts, .. }) = items::catalog() else {
        return;
    };
    let Some(part) = parts.get(usize::from(ask.part)) else {
        return;
    };
    if !at_bench(host, player, ask.at.into(), true)
        || player.selected_slot(host) != Some(ask.slot.into())
    {
        return;
    }
    let Some(mut stack) = LivingRef::new(player.entity()).hand_item(host, mod_api::Hand::Main)
    else {
        return;
    };
    let Some(gun) = guns.iter().find(|g| g.item == stack.item()) else {
        return;
    };
    let stack_was = stack.clone();
    let mut on = items::attachments(&stack);
    let fitted_now = on.iter().any(|a| a.id == part.spec.id);
    if fitted_now == ask.on || !part.spec.goes_on(gun.base) {
        return;
    }
    let creative = player.is_creative(host) == Some(true);
    if ask.on && !creative && !take(host, player, &[part.item], 1) {
        return;
    }
    // What was in the slot comes off, and rounds that no longer fit come out.
    let off: Vec<_> = on.extract_if(.., |a| a.slot == part.spec.slot).collect();
    let before = items::rounds(&stack, &fitted(gun.base, off.iter().chain(&on).copied()));
    if ask.on {
        on.push(part.spec);
    }
    let after = before.min(fitted(gun.base, on.iter().copied()).magazine);
    items::set_attachments(&mut stack, &on);
    items::set_rounds(&mut stack, after);
    if !put(host, player, ask.slot.into(), Some(stack)) {
        if ask.on && !creative {
            give(host, player, part.item, 1, 1);
        }
        return;
    }
    if !creative {
        for old in off {
            if let Some(p) = parts.iter().find(|p| p.spec.id == old.id) {
                give(host, player, p.item, 1, 1);
            }
        }
        let load = items::fitted(&stack_was).map_or(Default::default(), |(_, s)| s.load);
        if let Some(rounds) = gun.rounds_of(load) {
            give(host, player, rounds, before - after, 64);
        }
    }
    sound(host, player, "minecraft:item.armor.equip_iron");
}
