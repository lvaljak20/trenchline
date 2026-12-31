//! What is seen in the dark and in mist: the flash of a shot, which gives the shooter away, light
//! that a blast throws on the land, burning flares, and how thick the mist is.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard};

use mod_api::{
    BiomePrecipitation, EntityRef, Host, LevelRef, LivingRef, LivingVisibilityEvent, MobCategory,
    PlayerRef, ServerHost,
};

use crate::engine::ballistics::{self, V3};
use crate::engine::cloud::Cell;
use crate::engine::mist;
use crate::net::{self, Air, Flash, GlowAt, Glows};
use crate::{config, thrown, weather};

/// How far a flash is seen, and a flare.
const SEEN: f64 = 260.0;
/// How near a flash in the dark draws monsters.
const DRAWS: f64 = 44.0;
/// Ticks between two looks at who saw a shooter's flash.
const LOOKS: i64 = 20;
/// The most lights from blasts at once.
const MOST: usize = 6;

struct Lit {
    level: LevelRef,
    cells: Vec<Cell>,
    until: i64,
}

#[derive(Default)]
struct State {
    now: i64,
    lit: Vec<Lit>,
    /// When each shooter's flash was last looked for.
    looked: HashMap<u128, i64>,
    /// How thick the mist is that each player was told of.
    told: HashMap<u128, u8>,
    /// Who was told of flares.
    glows: Vec<u128>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Whether it is night out here.
pub fn dark(host: &dyn Host, level: LevelRef) -> bool {
    let time = level.day_time(host).unwrap_or(0).rem_euclid(24_000);
    (13_000..23_000).contains(&time)
}

/// The fire of a shot at the muzzle. `power`: 1 for a rifle. The shooter's own screen shows it
/// already; a gun that stands on the ground has none.
pub fn flash(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: V3,
    power: f64,
    shooter: Option<PlayerRef>,
) {
    if let Some(ch) = net::channels() {
        let flash = Flash {
            x: at[0] as f32,
            y: at[1] as f32,
            z: at[2] as f32,
            power: power as f32,
        };
        for other in level.online_players(host).unwrap_or_default() {
            let far = other.entity().position(host).map(|p| thrown::apart(p, at));
            if Some(other) != shooter && far.is_some_and(|f| f <= SEEN) {
                let _ = ch.flash.send(host, other, &flash);
            }
        }
    }
    let Some(shooter) = shooter else { return };
    let creative = shooter.is_creative(host) != Some(false);
    if creative || !dark(host, level) {
        return;
    }
    {
        let mut st = state();
        let now = st.now;
        let last = st.looked.entry(shooter.uuid()).or_insert(-LOOKS);
        if now - *last < LOOKS {
            return;
        }
        *last = now;
    }
    draw_near(host, level, at, shooter.entity());
}

/// Monsters that see the flash go for whoever made it, if they are after nobody yet.
fn draw_near(host: &mut dyn ServerHost, level: LevelRef, at: V3, shooter: EntityRef) {
    let (low, high) = (at.map(|v| v - DRAWS), at.map(|v| v + DRAWS));
    for entity in level.entities_in(host, low, high).unwrap_or_default() {
        let monster = entity
            .kind(host)
            .is_some_and(|k| k.category(host) == Some(MobCategory::Monster));
        let living = LivingRef::new(entity);
        if monster
            && living.health(host).is_some_and(|h| h > 0.0)
            && living.has_line_of_sight(host, shooter) == Some(true)
            && let Some(mob) = host.mob(entity)
            && mob.target(host).is_none()
        {
            mob.set_target(host, Some(LivingRef::new(shooter)));
        }
    }
}

/// Lights the land for a moment, as a blast or a big gun does.
pub fn light_up(host: &mut dyn ServerHost, level: LevelRef, at: V3, ticks: i64) {
    if !dark(host, level) || state().lit.len() >= MOST {
        return;
    }
    let air = host.block_state_id("minecraft:air");
    let cells: Vec<Cell> = [1.5, 5.0]
        .iter()
        .map(|up| [at[0], at[1] + up, at[2]].map(|v| v.floor() as i32))
        .filter(|c| air.is_some() && level.block_state(host, *c) == air)
        .collect();
    if cells.is_empty() {
        return;
    }
    thrown::shine(host, level, Vec::new(), &cells);
    let mut st = state();
    let until = st.now + ticks;
    st.lit.push(Lit {
        level,
        cells,
        until,
    });
}

/// Tells everyone near by where flares burn.
pub fn glows(host: &mut dyn ServerHost, all: &[(LevelRef, GlowAt)]) {
    let Some(ch) = net::channels() else { return };
    let had = std::mem::take(&mut state().glows);
    let mut now = Vec::new();
    for player in host.players().server_players() {
        let (level, at) = (player.level(host), player.entity().position(host));
        let Some(at) = at else { continue };
        let near = |(l, g): &&(LevelRef, GlowAt)| {
            let there = [g.x, g.y, g.z].map(f64::from);
            Some(*l) == level && thrown::apart(there, at) <= SEEN
        };
        let all: Vec<GlowAt> = all.iter().filter(near).map(|(_, g)| g.clone()).collect();
        if all.is_empty() && !had.contains(&player.uuid()) {
            continue;
        }
        if !all.is_empty() {
            now.push(player.uuid());
        }
        let _ = ch.glows.send(host, player, &Glows { all });
    }
    state().glows = now;
}

/// How thick the mist is here, 0 to 1. Dry land has none.
pub fn mist(host: &dyn Host, level: LevelRef, at: V3) -> f64 {
    if !config::mist() || level.fixed_time(host).is_some() {
        return 0.0;
    }
    let cell = at.map(|v| v.floor() as i32);
    let dry = matches!(
        level.precipitation_at(host, cell),
        None | Some(BiomePrecipitation::None)
    );
    if dry {
        return 0.0;
    }
    let time = level.day_time(host).unwrap_or(6_000);
    mist::thick(time, weather::wet(host, level))
}

/// Monsters see less far in mist, too.
pub fn hide(host: &dyn Host, event: &mut LivingVisibilityEvent) {
    let entity = event.entity.entity();
    if let (Some(level), Some(at)) = (entity.level(host), entity.position(host)) {
        event.visibility *= 1.0 - 0.55 * mist(host, level, at);
    }
}

/// Once a tick.
pub fn tick(host: &mut dyn ServerHost) {
    let (now, out) = {
        let mut st = state();
        st.now += 1;
        let now = st.now;
        let out: Vec<Lit> = st.lit.extract_if(.., |l| l.until <= now).collect();
        (now, out)
    };
    for l in out {
        thrown::shine(host, l.level, l.cells, &[]);
    }
    if now % 20 != 0 {
        return;
    }
    let Some(ch) = net::channels() else { return };
    for player in host.players().server_players() {
        let (Some(level), Some(at)) = (player.level(host), player.entity().position(host)) else {
            continue;
        };
        let thick = (mist(host, level, at) * 255.0).round() as u8;
        let told = state().told.get(&player.uuid()).copied();
        // Now and then again: a client that changed worlds has forgotten.
        if told != Some(thick) || now % 200 == 0 {
            state().told.insert(player.uuid(), thick);
            let _ = ch.air.send(host, player, &Air { mist: thick });
        }
    }
}

pub fn logged_out(player: u128) {
    let mut st = state();
    st.looked.remove(&player);
    st.told.remove(&player);
}

pub fn stop() {
    *state() = State::default();
}

/// Where the fire of a gun in the hands is.
pub fn muzzle(eye: V3, dir: V3) -> V3 {
    let mut at = ballistics::along(eye, dir, 1.4);
    at[1] -= 0.14;
    at
}
