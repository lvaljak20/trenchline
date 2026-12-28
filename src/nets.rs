//! Camouflage nets: they lie on what they are put on, hang down the side of a block or a post, or
//! hang under a ceiling. A net used on a net goes on with it, the way one looks.

use std::sync::OnceLock;

use mod_api::{
    BlockKey, BlockPart, BlockState, BlockUpdateFlags, InteractionResult, ItemKey, LevelHost,
    LivingRef, Registrar, ServerHost, SoundSource, StateForPlacementEvent, UseItemOnEvent,
};

use crate::ID;

const NETS: [&str; 3] = ["camo_net", "camo_net_desert", "camo_net_snow"];
/// The furthest that a net goes on from the one that was clicked.
const REACH: i32 = 24;
/// Looking up more than this, in degrees, a hanging net goes on upward.
const UP: f32 = -25.0;

struct Keys {
    blocks: Vec<BlockKey>,
    items: Vec<ItemKey>,
}

static KEYS: OnceLock<Keys> = OnceLock::new();

/// The side of the compass that a face looks to.
fn side(face: [i32; 3]) -> Option<&'static str> {
    match face {
        [0, 0, -1] => Some("north"),
        [0, 0, 1] => Some("south"),
        [-1, 0, 0] => Some("west"),
        [1, 0, 0] => Some("east"),
        _ => None,
    }
}

/// How a net hangs that is put against `face`, and where it faces. `deep`: how far inside its
/// block the clicked face is, as a post's is.
fn hung(face: [i32; 3], deep: f64) -> (&'static str, Option<&'static str>) {
    match (side(face), face[1]) {
        (Some(side), _) if deep > 0.31 => ("post", Some(side)),
        (Some(side), _) if deep > 0.15 => ("pillar", Some(side)),
        (Some(side), _) => ("wall", Some(side)),
        (None, 1) => ("low", None),
        (None, _) => ("high", None),
    }
}

/// How far inside its block a point on its face is.
fn depth(face: [i32; 3], block: [i32; 3], point: [f64; 3]) -> f64 {
    let along = |i: usize| match face[i] {
        1 => f64::from(block[i]) + 1.0 - point[i],
        -1 => point[i] - f64::from(block[i]),
        _ => 0.0,
    };
    (0..3).map(along).sum()
}

/// The way that a net goes on for one who looks that way.
fn onward(hangs: &str, yaw: f32, pitch: f32) -> [i32; 3] {
    match hangs {
        "low" | "high" => match (yaw / 90.0).round().rem_euclid(4.0) as i32 {
            0 => [0, 0, 1],
            1 => [-1, 0, 0],
            2 => [0, 0, -1],
            _ => [1, 0, 0],
        },
        _ if pitch < UP => [0, 1, 0],
        _ => [0, -1, 0],
    }
}

struct Net;

#[mod_api::horizon_part]
impl BlockPart for Net {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let at = event.context;
        let face = at.face.normal();
        let deep = depth(face, [at.hit_pos.x, at.hit_pos.y, at.hit_pos.z], at.hit);
        // In the place of grass or snow it lies on the ground.
        let (hangs, facing) = if at.replace_clicked {
            ("low", None)
        } else {
            hung(face, deep)
        };
        let states = level.block_states();
        let mut state = event.state.with(&states, "hangs", hangs).ok()?;
        if let Some(facing) = facing {
            state = state.with(&states, "facing", facing).ok()?;
        }
        Some(Some(state))
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let (held, keys) = (click.stack?, KEYS.get()?);
        let new = keys.items.iter().position(|i| *i == held.item())?;
        let player = host.player(click.player)?;
        if player.may_build(host) == Some(false) {
            return None;
        }
        let level = player.level(host)?;
        let hangs = level.block_property(host, click.pos, "hangs")?;
        let facing = level.block_property(host, click.pos, "facing")?;
        let [yaw, pitch] = player.entity().rotation(host)?;
        let step = onward(&hangs, yaw, pitch);
        let state = host.block_state_id(&format!(
            "{ID}:{}[facing={facing},hangs={hangs}]",
            NETS[new]
        ))?;
        let air = host.block_state_id("minecraft:air")?.block();
        let mut pos = click.pos;
        for _ in 0..REACH {
            pos = std::array::from_fn(|i| pos[i] + step[i]);
            let there = level.block(host, pos)?;
            if keys.blocks.contains(&there) {
                continue;
            }
            if there != air {
                break;
            }
            let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
            if level.set_block(host, pos, state, flags) != Ok(true) {
                break;
            }
            if player.is_creative(host) != Some(true) {
                let living = LivingRef::new(player.entity());
                let _ = living.set_hand_item(host, click.hand, held.clone().shrink(1));
            }
            let at = pos.map(|v| f64::from(v) + 0.5);
            let sound = "minecraft:block.wool.place";
            level.play_sound(host, sound, at, SoundSource::Blocks, 1.0, 0.8);
            return Some(InteractionResult::Success);
        }
        // Something is in the way. The click ends here, or the game would put it beside.
        Some(InteractionResult::Consume)
    }
}

pub fn register(r: &mut dyn Registrar) {
    let ids = NETS.map(|n| format!("{ID}:{n}"));
    let blocks: Vec<BlockKey> = ids.iter().map(|id| r.block_key(id)).collect();
    let items = ids.iter().map(|id| r.item_key(id)).collect();
    for block in &blocks {
        r.block_part(*block, Net);
    }
    let _ = KEYS.set(Keys { blocks, items });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_net_hangs_by_what_was_clicked() {
        assert_eq!(hung([0, 1, 0], 0.0), ("low", None));
        assert_eq!(hung([0, -1, 0], 0.0), ("high", None));
        assert_eq!(hung([1, 0, 0], 0.0), ("wall", Some("east")));
        // The side of a fence post is six pixels inside its block, a wall's is four.
        assert_eq!(hung([0, 0, -1], 0.375), ("post", Some("north")));
        assert_eq!(hung([0, 0, -1], 0.25), ("pillar", Some("north")));
    }

    #[test]
    fn a_post_is_told_from_a_wall() {
        assert!((depth([1, 0, 0], [4, 0, 0], [4.625, 0.3, 0.5]) - 0.375).abs() < 1e-9);
        assert!((depth([0, 0, -1], [0, 0, -3], [0.2, 0.3, -2.625]) - 0.375).abs() < 1e-9);
        assert_eq!(depth([0, 0, 1], [0, 0, -3], [0.2, 0.3, -2.0]), 0.0);
    }

    #[test]
    fn a_net_goes_on_the_way_one_looks() {
        assert_eq!(onward("low", 0.0, 40.0), [0, 0, 1]);
        assert_eq!(onward("high", 91.0, 0.0), [-1, 0, 0]);
        assert_eq!(onward("low", 181.0, 0.0), [0, 0, -1]);
        assert_eq!(onward("low", -88.0, 0.0), [1, 0, 0]);
        assert_eq!(onward("wall", 0.0, 10.0), [0, -1, 0]);
        assert_eq!(onward("post", 0.0, -40.0), [0, 1, 0]);
    }
}
