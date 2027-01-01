//! Guns on the ground that fire for as long as the trigger is held: belts, heat and bullets.

use mod_api::item::item_stack::ItemStack;
use mod_api::{
    ClipBlock, ClipFluid, Host, LevelRef, LivingRef, ParticleOptions, PlayerRef, ServerHost, Text,
};

use crate::artillery::{self, Saved};
use crate::engine::armour;
use crate::engine::artillery::{self as rules, Class, Load as Fill, Piece, Rapid};
use crate::engine::ballistics::{self, V3};
use crate::engine::heat;
use crate::engine::load::Load;
use crate::engine::spec::GunSpec;
use crate::pieces::SHELLS;
use crate::vehicles::{self, Blow, Met};
use crate::{ID, bench, items, night, server, thrown, weapons};

/// The rounds of a belt, in the order of `Load::ALL`.
const ROUNDS: [&str; 4] = [
    "rifle_round",
    "rifle_round_tracer",
    "rifle_round_piercing",
    "rifle_round_incendiary",
];
/// Every so many plain bullets one glows, so that the gunner sees where they go.
const GLOWS: u32 = 3;
/// A flak shell bursts so near to what flies, and so far apart are two looks along its way.
const NEAR: f64 = 2.5;
const PIECE: f64 = 32.0;

/// What a gun can be loaded with, by the items' paths.
pub fn kinds(piece: &Piece) -> Vec<&'static str> {
    if piece.class == Class::Belt {
        return ROUNDS.to_vec();
    }
    let ours = SHELLS.iter().filter(|s| s.class == piece.class);
    ours.map(|s| s.id).collect()
}

/// How hot the gun is now, and whether it has to cool down.
pub fn heat(saved: &Saved, now: i64) -> (f64, bool) {
    let level = heat::cooled(saved.heat, (now - saved.fired).max(0) as f64 / 20.0);
    (level, saved.hot && heat::waits(level))
}

/// What is left in it, as things.
pub fn left(saved: &Saved) -> Vec<ItemStack> {
    let item = items::path(&saved.shell).filter(|_| saved.rounds > 0);
    item.map_or(Vec::new(), |i| items::stacks(i, saved.rounds, 64))
}

/// What the gunner sees from: over the barrel and behind, but closer the steeper it points, or the
/// eye would be under the gun.
pub fn eye(pos: [i32; 3], piece: &Piece, rapid: &Rapid, look: V3) -> V3 {
    let from = artillery::pivot(pos, piece);
    let [up, back] = rapid.sight;
    let flat = look[0].hypot(look[2]);
    let back = if look[1] > 0.0 {
        back * flat.powf(1.5)
    } else {
        back
    };
    let at = ballistics::along(from, look, -back);
    if flat < 1e-6 {
        return at;
    }
    // Over the barrel is square to it.
    let tilt = -look[1] / flat;
    [
        at[0] + up * tilt * look[0],
        at[1] + up * flat,
        at[2] + up * tilt * look[2],
    ]
}

/// Where the gun must point to hit what is under the crosshair.
pub fn aim(
    host: &dyn Host,
    level: LevelRef,
    player: PlayerRef,
    pos: [i32; 3],
    piece: &Piece,
    rapid: &Rapid,
    look: [f64; 2],
) -> [f64; 2] {
    let way = rules::way(look);
    let eye = eye(pos, piece, rapid, way);
    // Nothing behind the gun is in the way.
    let from = ballistics::along(eye, way, rapid.sight[1] + 0.8);
    let far = ballistics::along(eye, way, rapid.range);
    let to = artillery::looked_at(host, level, from, way, Some(pos)).unwrap_or(far);
    let bodies = level.ray_trace_entities(host, from, to, 0.2, Some(player.entity()));
    let body = bodies.unwrap_or_default().into_iter().find(|h| {
        LivingRef::new(h.entity)
            .health(host)
            .is_some_and(|h| h > 0.0)
    });
    let to = body.map_or(to, |h| h.location);
    rules::straight(artillery::pivot(pos, piece), to).unwrap_or(look)
}

/// Puts rounds in, of this kind first, by its place in `kinds`.
pub fn load(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    level: LevelRef,
    pos: [i32; 3],
    kind: u8,
    helped: bool,
) {
    let Some((piece, mut saved)) = artillery::standing(host, level, pos) else {
        return;
    };
    let Some(rapid) = piece.rapid else { return };
    let now = level.game_time(host).unwrap_or(0);
    if now < saved.ready {
        return;
    }
    let all = kinds(piece);
    let has = |id: &&'static str| items::path(id).map_or(0, |i| server::ammo(host, player, i));
    let wanted = all.get(usize::from(kind)).copied();
    let mut order = wanted.into_iter().chain(all.iter().copied());
    let Some(id) = order.find(|id| has(id) > 0) else {
        let name = Text::translate(format!("class.{ID}.{}", piece.class.name()), Vec::new());
        let _ = player.action_bar(host, artillery::message("gun_none", vec![name]));
        return;
    };
    let same = saved.shell == id;
    let stays = if same {
        saved.rounds.min(rapid.belt)
    } else {
        0
    };
    let n = has(&id).min(rapid.belt - stays);
    let Some(item) = items::path(id).filter(|_| n > 0) else {
        return;
    };
    let back = if same { Vec::new() } else { left(&saved) };
    saved.shell = id.to_owned();
    saved.rounds = stays + n;
    saved.ready = now + rules::reload(piece, helped);
    if !artillery::save(host, level, pos, &saved) {
        return;
    }
    server::take_ammo(host, player, item, n);
    if player.is_creative(host) != Some(true) {
        for stack in back {
            bench::give(host, player, stack.item(), stack.count(), 64);
        }
    }
    let at = artillery::pivot(pos, piece);
    artillery::sound(host, level, &format!("{ID}:artillery.load"), at, 1.0, 1.1);
}

/// The gun as the bullets know it: it shoots like the Lewis, but harder and farther.
fn bullets(piece: &'static Piece, rapid: &Rapid, load: Load) -> GunSpec {
    GunSpec {
        id: piece.id,
        country: match piece.id {
            "mg_08" | "flak_38" => "germany",
            "maxim_1910" => "russia",
            _ => "britain",
        },
        damage: rapid.damage,
        range: rapid.range,
        falloff_start: rapid.range / 2.0,
        load,
        ..weapons::LEWIS.clone()
    }
}

/// Fires, if it is time for the next shot. Whether it did.
pub fn shoot(
    host: &mut dyn ServerHost,
    level: LevelRef,
    player: PlayerRef,
    pos: [i32; 3],
    piece: &'static Piece,
    saved: &mut Saved,
) -> bool {
    let Some(rapid) = &piece.rapid else {
        return false;
    };
    let now = level.game_time(host).unwrap_or(0);
    let (hot, waits) = heat(saved, now);
    if saved.rounds == 0 || waits || now < saved.ready || now - saved.fired < rapid.every {
        return false;
    }
    let pivot = artillery::pivot(pos, piece);
    let [yaw, up] = saved.aim;
    let (u, v) = (thrown::random(), thrown::random());
    let dir = ballistics::scatter(yaw, -up, rapid.spread, u, v);
    let muzzle = ballistics::along(pivot, dir, piece.muzzle);
    let clear = ballistics::along(pivot, dir, piece.muzzle.min(1.0));
    let clip = level.clip(host, clear, muzzle, ClipBlock::Collider, ClipFluid::None);
    let from = if clip.is_some_and(|c| c.miss) {
        muzzle
    } else {
        clear // a wall before the muzzle
    };
    saved.rounds -= 1;
    saved.fired = now;
    saved.heat = (hot + rapid.heat).min(1.0);
    saved.hot = hot + rapid.heat >= 1.0;
    let name = format!("{ID}:mounted.fire_{}", piece.class.name());
    let pitch = 0.97 + 0.06 * u as f32;
    artillery::sound(host, level, &name, muzzle, 7.0, pitch);
    night::flash(host, level, muzzle, 1.3, None);
    if saved.hot || saved.rounds.is_multiple_of(GLOWS) {
        artillery::smoke(host, level, muzzle, if saved.hot { 24 } else { 1 });
    }
    if saved.hot {
        let hiss = "minecraft:block.fire.extinguish";
        artillery::sound(host, level, hiss, pivot, 1.0, 1.0);
    }
    let shell = SHELLS.iter().find(|s| s.id == saved.shell);
    if let Some(Fill::Blast { damage, radius }) = shell.map(|s| s.load) {
        let spec = bullets(piece, rapid, Load::Tracer);
        let (end, hits, met) = flak(host, level, player, from, dir, rapid.range);
        server::streaks(host, level, player, &spec, from, &[end], false);
        if let Some(met) = met {
            let (harm, pierce) = armour::shell(Fill::Blast { damage, radius }, 1.0);
            let blow = Blow {
                kind: vehicles::SHELL,
                harm,
                pierce,
                by: player.uuid(),
            };
            vehicles::hit(host, level, &met, dir, blow);
        }
        if hits {
            thrown::blast(host, level, end, damage, radius, player.uuid());
        } else {
            artillery::smoke(host, level, end, 10);
        }
        return true;
    }
    let n = ROUNDS.iter().position(|id| *id == saved.shell).unwrap_or(0);
    let load = match Load::ALL[n] {
        Load::Ball if saved.rounds.is_multiple_of(GLOWS) => Load::Tracer,
        load => load,
    };
    let spec = bullets(piece, rapid, load);
    server::bullets(host, level, player, &spec, from, vec![dir], false);
    true
}

/// Where a flak shell bursts, whether that is at something or only at the end of its fuse, and the
/// vehicle that it hit.
fn flak(
    host: &mut dyn ServerHost,
    level: LevelRef,
    player: PlayerRef,
    from: V3,
    dir: V3,
    range: f64,
) -> (V3, bool, Option<Met>) {
    let mut done = 0.0;
    while done < range {
        let a = ballistics::along(from, dir, done);
        done = (done + PIECE).min(range);
        let b = ballistics::along(from, dir, done);
        let clip = level.clip(host, a, b, ClipBlock::Collider, ClipFluid::None);
        let Some(clip) = clip else {
            return (a, false, None);
        };
        let end = if clip.miss { b } else { clip.location };
        let me = Some(player.entity());
        let mount = player.entity().vehicle(host);
        let ours: Vec<_> = me.into_iter().chain(mount).collect();
        let hull = vehicles::met(host, level, a, end, &ours);
        let end = hull.map_or(end, |h| h.at);
        let mut first = |wide: f64, flies: bool| {
            let all = level.ray_trace_entities(host, a, end, wide, me);
            let hit = all.unwrap_or_default().into_iter().find(|h| {
                let alive = LivingRef::new(h.entity)
                    .health(host)
                    .is_some_and(|h| h > 0.0);
                let up = h.entity.on_ground(host) == Some(false)
                    && !h.entity.is_in_water(host).unwrap_or(false);
                // One who flies a vehicle is not looked for, but any part of it.
                let counts = !flies || up && !vehicles::is(host, h.entity);
                alive && Some(h.entity) != mount && counts
            })?;
            let long = (0..3)
                .map(|i| (hit.location[i] - a[i]).powi(2))
                .sum::<f64>();
            // What it only passes is nearest a little farther on.
            Some(long.sqrt() + if flies { NEAR * 0.7 } else { 0.0 })
        };
        let mut hit = vec![first(0.1, false)];
        // A shell that meets a hull does not burst before.
        if hull.is_none() {
            hit.push(first(NEAR, true));
            hit.push(vehicles::passed(host, level, a, end, NEAR, &ours));
        }
        if let Some(far) = hit.into_iter().flatten().reduce(f64::min) {
            let most = (0..3).map(|i| (end[i] - a[i]).powi(2)).sum::<f64>().sqrt();
            return (ballistics::along(a, dir, far.min(most)), true, None);
        }
        if hull.is_some() {
            return (ballistics::along(end, dir, -0.3), true, hull);
        }
        if !clip.miss {
            // A little back, or it would burst inside what it hit.
            return (ballistics::along(end, dir, -0.3), true, None);
        }
    }
    (ballistics::along(from, dir, range), false, None)
}

/// Smoke at the muzzle, or where a shell burst.
pub fn puff(
    host: &mut dyn ServerHost,
    level: LevelRef,
    kind: mod_api::ParticleKey,
    at: V3,
    much: i32,
) {
    let smoke = ParticleOptions::simple(kind);
    let wide = if much > 1 { 0.3 } else { 0.03 };
    level.send_particles(host, &smoke, None, at, [wide; 3], 0.01, much);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pieces::PIECES;

    #[test]
    fn every_rapid_gun_has_its_rounds() {
        let rapid: Vec<_> = PIECES.iter().filter(|p| p.rapid.is_some()).collect();
        assert!(rapid.len() >= 4);
        for p in rapid {
            assert!(!kinds(p).is_empty(), "{}", p.id);
            let r = p.rapid.unwrap();
            assert!(r.belt > 0 && r.every > 0 && r.heat < 0.1, "{}", p.id);
        }
        assert!(
            PIECES
                .iter()
                .all(|p| p.rapid.is_some() == (p.class == Class::Belt || p.class.is_flak()))
        );
    }

    #[test]
    fn the_eye_stays_over_the_barrel() {
        for piece in PIECES {
            let Some(rapid) = piece.rapid else { continue };
            let from = artillery::pivot([0; 3], piece);
            for up in [piece.low, 0.0, 30.0, 60.0, piece.high] {
                let look = rules::way([35.0, up]);
                let eye = eye([0; 3], piece, &rapid, look);
                let off: Vec<f64> = (0..3).map(|i| eye[i] - from[i]).collect();
                let along = (0..3).map(|i| off[i] * look[i]).sum::<f64>();
                let far = off.iter().map(|o| o * o).sum::<f64>();
                let over = (far - along * along).sqrt();
                assert!((over - rapid.sight[0]).abs() < 1e-6, "{} {up}", piece.id);
                assert!(along < 1e-6 && eye[1] > from[1] - 0.5, "{} {up}", piece.id);
            }
        }
    }

    #[test]
    fn a_gun_that_got_too_hot_waits() {
        let mut s = Saved {
            fired: 100,
            heat: 1.0,
            hot: true,
            ..Default::default()
        };
        assert!(heat(&s, 101).1);
        assert!(!heat(&s, 100 + 20 * 60).1);
        s.hot = false;
        assert!(!heat(&s, 101).1);
    }
}
