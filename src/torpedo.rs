//! The Bangalore torpedo: pipes full of explosive that are pushed one after another through the
//! wire, and then blow a lane into it.

use std::sync::OnceLock;

use mod_api::{
    BlockKey, BlockUpdateFlags, Host, HostBlockStates, HostSide, InteractionResult, ItemKey,
    ItemPart, LevelRef, LivingRef, PlayerRef, Registrar, ServerHost, SoundSource, Text, UseOnEvent,
};

use crate::ID;
use crate::engine::crater::Cell;
use crate::engine::sapper::facing;

pub const TORPEDO: &str = "bangalore_torpedo";
/// The most pipes in one torpedo.
const LONGEST: usize = 8;
/// The wires it is pushed through, by the name of the state that remembers them.
const WIRES: [(&str, &str); 3] = [
    ("barbed", "barbed_wire"),
    ("concertina", "concertina_wire"),
    ("low", "low_wire"),
];

struct Keys {
    block: BlockKey,
    item: ItemKey,
    /// In the order of `WIRES`.
    wires: [BlockKey; 3],
}

static KEYS: OnceLock<Keys> = OnceLock::new();

pub fn is(item: ItemKey) -> bool {
    KEYS.get().is_some_and(|k| k.item == item)
}

fn name(to: [i32; 2]) -> &'static str {
    match to {
        [1, _] => "east",
        [-1, _] => "west",
        [_, 1] => "south",
        _ => "north",
    }
}

fn way(name: &str) -> [i32; 2] {
    match name {
        "east" => [1, 0],
        "west" => [-1, 0],
        "south" => [0, 1],
        _ => [0, -1],
    }
}

fn next(at: Cell, to: [i32; 2]) -> [Cell; 3] {
    [0, 1, -1].map(|up| [at[0] + to[0], at[1] + up, at[2] + to[1]])
}

/// Where a pipe points, if one lies there.
fn points(host: &dyn Host, level: LevelRef, at: Cell) -> Option<[i32; 2]> {
    let keys = KEYS.get()?;
    if level.block(host, at) != Some(keys.block) {
        return None;
    }
    Some(way(&level.block_property(host, at, "facing")?))
}

/// The pipe after this one, or before it when `to` is turned round.
fn joined(host: &dyn Host, level: LevelRef, at: Cell, to: [i32; 2], ahead: i32) -> Option<Cell> {
    let step = to.map(|v| v * ahead);
    let all = next(at, step);
    all.into_iter()
        .find(|c| points(host, level, *c) == Some(to))
}

struct Plan {
    cell: Cell,
    to: [i32; 2],
    /// The pipe that it is screwed to.
    behind: Option<Cell>,
}

fn wire(host: &dyn Host, level: LevelRef, at: Cell) -> Option<&'static str> {
    let block = level.block(host, at)?;
    let n = KEYS.get()?.wires.iter().position(|w| *w == block)?;
    Some(WIRES[n].0)
}

/// Where the next pipe goes. An error is the message that says why there is none.
fn plan(
    host: &dyn Host,
    player: PlayerRef,
    (at, face): (Cell, [i32; 3]),
) -> Result<Plan, &'static str> {
    const NOWHERE: &str = "torpedo_blocked";
    let level = player.level(host).ok_or(NOWHERE)?;
    let [yaw, _] = player.entity().rotation(host).ok_or(NOWHERE)?;
    let open = |c: Cell| {
        let now = level.block_state(host, c);
        now.is_some_and(|s| host.block_states().replaceable(s) == Some(true))
            || wire(host, level, c).is_some()
    };
    let looks = facing(f64::from(yaw));
    let mut first = None;
    let on = if points(host, level, at).is_some() {
        Some(at)
    } else {
        let beside: Cell = std::array::from_fn(|i| at[i] + face[i]);
        let cell = if open(at) { at } else { beside };
        first = Some(cell);
        joined(host, level, cell, looks, -1)
    };
    let Some(on) = on else {
        let cell = first.filter(|c| open(*c)).ok_or(NOWHERE)?;
        return Ok(Plan {
            cell,
            to: looks,
            behind: None,
        });
    };
    let to = points(host, level, on).ok_or(NOWHERE)?;
    let (mut end, mut long) = (on, 1);
    while let Some(c) = joined(host, level, end, to, 1).filter(|_| long < LONGEST) {
        (end, long) = (c, long + 1);
    }
    let mut start = on;
    while let Some(c) = joined(host, level, start, to, -1).filter(|_| long < LONGEST) {
        (start, long) = (c, long + 1);
    }
    if long >= LONGEST {
        return Err("torpedo_long");
    }
    let stands = |c: &Cell| open(*c) && !open([c[0], c[1] - 1, c[2]]);
    let cell = next(end, to).into_iter().find(stands).ok_or(NOWHERE)?;
    Ok(Plan {
        cell,
        to,
        behind: Some(end),
    })
}

/// The place that is shown before a pipe is laid.
pub fn shown(host: &dyn Host, player: PlayerRef, aimed: (Cell, [i32; 3])) -> Option<Vec<Cell>> {
    plan(host, player, aimed).ok().map(|p| vec![p.cell])
}

fn set(host: &mut dyn ServerHost, level: LevelRef, at: Cell, state: &str) -> bool {
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    let state = host.block_state_id(state);
    state.is_some_and(|s| level.set_block(host, at, s, flags) == Ok(true))
}

fn lay(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: Cell,
    to: [i32; 2],
    part: &str,
    wire: &str,
) -> bool {
    let facing = name(to);
    let state = format!("{ID}:{TORPEDO}[facing={facing},part={part},wire={wire}]");
    set(host, level, at, &state)
}

/// A pipe that lies there gets a nose, or loses it to the one that is pushed out before it.
fn change(host: &mut dyn ServerHost, level: LevelRef, at: Cell, part: &str) {
    if let Some(to) = points(host, level, at) {
        let wire = level.block_property(host, at, "wire").unwrap_or_default();
        lay(host, level, at, to, part, &wire);
    }
}

/// The pipes that one which goes off takes with it.
pub fn joins(host: &dyn Host, level: LevelRef, at: Cell) -> Vec<Cell> {
    let Some(to) = points(host, level, at) else {
        return Vec::new();
    };
    let both = [1, -1].map(|ahead| joined(host, level, at, to, ahead));
    both.into_iter().flatten().collect()
}

/// What comes back when a pipe is taken out of the wire. Read it before the pipe is gone.
pub struct Left {
    wire: Option<&'static str>,
    behind: Option<Cell>,
}

pub fn leaves(host: &dyn Host, level: LevelRef, at: Cell) -> Option<Left> {
    let to = points(host, level, at)?;
    let was = level.block_property(host, at, "wire")?;
    let wire = WIRES.iter().find(|(n, _)| *n == &*was).map(|(_, id)| *id);
    let last = joined(host, level, at, to, 1).is_none();
    let behind = joined(host, level, at, to, -1).filter(|_| last);
    Some(Left { wire, behind })
}

pub fn left(host: &mut dyn ServerHost, level: LevelRef, at: Cell, left: &Left) {
    if let Some(id) = left.wire {
        set(host, level, at, &format!("{ID}:{id}"));
    }
    if let Some(behind) = left.behind {
        change(host, level, behind, "nose");
    }
}

struct Pipe;

#[mod_api::horizon_part]
impl ItemPart for Pipe {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        let player = host.player(event.player)?;
        let level = player.level(host)?;
        if player.may_build(host) == Some(false) {
            return Some(InteractionResult::Fail);
        }
        let plan = match plan(host, player, (event.pos, event.face)) {
            Ok(plan) => plan,
            Err(key) => {
                let line = Text::translate(format!("message.{ID}.{key}"), Vec::new());
                let _ = player.action_bar(host, line);
                return Some(InteractionResult::Fail);
            }
        };
        let through = wire(host, level, plan.cell);
        if !lay(
            host,
            level,
            plan.cell,
            plan.to,
            "nose",
            through.unwrap_or("none"),
        ) {
            return Some(InteractionResult::Fail);
        }
        if let Some(behind) = plan.behind {
            change(host, level, behind, "pipe");
        }
        if player.is_creative(host) != Some(true) {
            let left = event.stack.clone().shrink(1);
            let _ = LivingRef::new(player.entity()).set_hand_item(host, event.hand, left);
        }
        let at = plan.cell.map(|v| f64::from(v) + 0.5);
        let sounds = [
            ("minecraft:block.copper.place", 0.7),
            ("minecraft:block.chain.step", 0.8),
        ];
        for (name, pitch) in &sounds[..1 + usize::from(through.is_some())] {
            level.play_sound(host, name, at, SoundSource::Blocks, 0.6, *pitch);
        }
        Some(InteractionResult::Success)
    }
}

pub fn register(r: &mut dyn Registrar) {
    let ours = |id: &str| format!("{ID}:{id}");
    let keys = Keys {
        block: r.block_key(&ours(TORPEDO)),
        item: r.item_key(&ours(TORPEDO)),
        wires: WIRES.map(|(_, id)| r.block_key(&ours(id))),
    };
    r.item_part(keys.item, Pipe);
    let _ = KEYS.set(keys);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pipe_points_the_way_it_is_named() {
        for to in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
            assert_eq!(way(name(to)), to);
        }
    }
}
