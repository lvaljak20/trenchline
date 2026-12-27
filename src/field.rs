//! What the trench's blocks do besides standing there: wire that cuts, and flags that are raised.

use mod_api::{
    BlockPart, BlockUpdateFlags, EntityInsideEvent, EntityWrite, Hand, InsideEffect,
    InteractionResult, ItemKey, LevelRandomHost, LevelRef, LivingRef, PlayerRef, Registrar,
    ServerHost, SetPlacedByEvent, SoundSource, Text, UseItemOnEvent,
};

use crate::ID;

/// The countries with a flag: the first war's, as weapons/uniforms.json names them, then the second's.
pub const LANDS: [&str; 11] = [
    "britain",
    "france",
    "russia",
    "united_states",
    "italy",
    "germany",
    "austria_hungary",
    "soviet_union",
    "japan",
    "free_france",
    "german_reich",
];
/// How far away players are told of a flag, in blocks.
const TOLD: f64 = 64.0;
/// Wire hurts what moves in it at least this fast, in blocks a tick.
const TORN: f64 = 0.003;

/// Wire holds whatever walks into it, and cuts what struggles. The game itself lets one hurt pass
/// in half a second, so this need not count.
struct Wire {
    hold: [f64; 3],
    damage: f32,
}

#[mod_api::horizon_part]
impl BlockPart for Wire {
    fn entity_inside(&self, host: &mut dyn LevelRandomHost, event: &mut EntityInsideEvent<'_>) {
        let Some(who) = host.swept_entity() else {
            return;
        };
        if !who.living {
            return;
        }
        let write = |event: &mut EntityInsideEvent<'_>, w| {
            event.effects.run_before(InsideEffect::Freeze, w);
        };
        write(event, EntityWrite::StuckIn(self.hold));
        let moved = [0, 2].map(|i| (who.position[i] - who.previous_position[i]).abs());
        if moved.iter().any(|m| *m >= TORN) {
            let amount = self.damage;
            write(
                event,
                EntityWrite::Hurt {
                    source: None,
                    amount,
                },
            );
        }
    }
}

struct Flag {
    land: &'static str,
    /// Every country's flag, in the order of `LANDS`.
    items: Vec<ItemKey>,
}

#[mod_api::horizon_part]
impl BlockPart for Flag {
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let players = event.level.online_players(host).unwrap_or_default();
        let by = players
            .into_iter()
            .find(|p| Some(p.entity()) == event.placer);
        if let Some(by) = by {
            tell_raised(host, event.level, event.pos, by, self.land);
        }
    }

    /// Another country's flag takes this one's place, and the old one goes to whoever changed it.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let held = click.stack?;
        let new = self.items.iter().position(|i| *i == held.item())?;
        let old = LANDS.iter().position(|l| *l == self.land)?;
        let player = host.player(click.player)?;
        if new == old || click.hand != Hand::Main || player.may_build(host) == Some(false) {
            return None;
        }
        let level = player.level(host)?;
        let pos = click.pos;
        let facing = level.block_property(host, pos, "facing")?;
        let state = host.block_state_id(&format!("{ID}:{}_flag[facing={facing}]", LANDS[new]))?;
        let living = LivingRef::new(player.entity());
        let creative = player.is_creative(host) == Some(true);
        if level.set_block(
            host,
            pos,
            state,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        ) != Ok(true)
        {
            return Some(InteractionResult::Fail);
        }
        if !creative {
            let _ = living.set_hand_item(host, Hand::Main, held.clone().shrink(1));
            let back = mod_api::item::item_stack::ItemStack::of(self.items[old]);
            let _ = player.give_stack(host, back);
        }
        tell_raised(host, level, pos, player, LANDS[new]);
        Some(InteractionResult::Success)
    }
}

fn tell_raised(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    by: PlayerRef,
    land: &str,
) {
    let at = pos.map(|v| f64::from(v) + 0.5);
    level.play_sound(
        host,
        "minecraft:item.armor.equip_leather",
        at,
        SoundSource::Blocks,
        1.0,
        0.7,
    );
    let name = by.name(host).unwrap_or_default();
    let flag = Text::translate(format!("block.{ID}.{land}_flag"), Vec::new());
    let line = Text::translate(
        format!("message.{ID}.flag_raised"),
        vec![Text::literal(name), flag],
    );
    tell_near(host, level, at, TOLD, &line);
}

/// Shows a line above the hotbar of everyone near.
pub fn tell_near(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3], far: f64, line: &Text) {
    for player in level.online_players(host).unwrap_or_default() {
        let Some(p) = player.entity().position(host) else {
            continue;
        };
        if (0..3).map(|i| (p[i] - at[i]).powi(2)).sum::<f64>() <= far * far {
            let _ = player.action_bar(host, line.clone());
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    let ours = |path: &str| format!("{ID}:{path}");
    let wire = r.block_key(&ours("barbed_wire"));
    r.block_part(
        wire,
        Wire {
            hold: [0.2, 0.3, 0.2],
            damage: 1.5,
        },
    );
    for (id, hold, damage) in [("concertina_wire", 0.15, 2.0), ("low_wire", 0.35, 1.0)] {
        let block = r.block_key(&ours(id));
        let hold = [hold, 0.5, hold];
        r.block_part(block, Wire { hold, damage });
    }
    let rest = r.block_key(&ours("knife_rest"));
    r.block_part(
        rest,
        Wire {
            hold: [0.5, 0.8, 0.5],
            damage: 2.0,
        },
    );
    let spikes = r.block_key(&ours("spikes"));
    r.block_part(
        spikes,
        Wire {
            hold: [0.5, 0.9, 0.5],
            damage: 3.0,
        },
    );
    let items = LANDS.map(|land| r.item_key(&ours(&format!("{land}_flag"))));
    for land in LANDS {
        let block = r.block_key(&ours(&format!("{land}_flag")));
        let items = items.to_vec();
        r.block_part(block, Flag { land, items });
    }
}

#[cfg(test)]
mod tests {
    use super::LANDS;

    #[test]
    fn every_country_has_a_flag_a_horse_armor_and_words_for_them() {
        let lang = include_str!("../assets/trenchline/lang/en_us.json");
        let countries = include_str!("../weapons/uniforms.json");
        for (n, land) in LANDS.into_iter().enumerate() {
            let first = countries.contains(&format!("\"{land}\": {{"));
            assert_eq!(first, n < 7, "{land}");
            let keys = ["block.trenchline.{}_flag", "item.trenchline.{}_horse_armor"];
            for key in &keys[..if first { 2 } else { 1 }] {
                let key = key.replace("{}", land);
                assert!(lang.contains(&format!("\"{key}\"")), "{key}");
            }
        }
    }

    /// Things can only be cut by wire they can get into.
    #[test]
    fn a_knife_rest_can_be_walked_into() {
        let block = include_str!("../data/trenchline/horizon/block/knife_rest.json");
        assert!(
            block
                .replace([' ', '\n'], "")
                .contains("\"collision_shapes\":{\"default\":[]}")
        );
    }
}
