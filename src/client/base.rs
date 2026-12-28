//! What stands on racks, as the things themselves, and the searchlight's lamp and beam.

use std::sync::{Mutex, MutexGuard};

use mod_api::{
    BlockEntityDrawContext, BlockEntitySubmitEvent, ClientHost, ClipBlock, ClipFluid,
    CrosshairTarget, CubeFace, DrawContext, Hand, ItemDisplayContext, LevelRef, LivingRef,
};

use crate::ID;
use crate::base::{self, Deed, LAMP, Lies, Rack, held, shining, turned, way};

/// How far the beam is drawn, in blocks. The light itself reaches farther.
pub const BEAM: f32 = 40.0;
const WHITE: u32 = 0xFF_FFFF;
/// How wide the beam is at its lamp, and how much wider it gets for each block, in blocks.
const BEAM_STARTS: f32 = 0.24;
const BEAM_SPREADS: f32 = 0.06;

const MIDDLE: [f32; 3] = [0.5, 0.0, 0.5];
const UP: [f32; 3] = [0.0, 1.0, 0.0];
const RIGHT: [f32; 3] = [1.0, 0.0, 0.0];
const HERE: [f32; 3] = [0.0; 3];

/// How far what is looked at comes forward on its rack, in blocks.
const COMES: f32 = 0.12;
const WORDS: u32 = 0xFFE8_DCC0;
const NAME: u32 = 0xFFFF_FFFF;

/// The rack that the player looks at, what a click would do there, and the name of what is there.
#[derive(Clone)]
struct Looked {
    pos: [i32; 3],
    deed: Deed,
    name: Option<String>,
}

static LOOKED: Mutex<Option<Looked>> = Mutex::new(None);

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, Option<Looked>> {
    LOOKED.lock().unwrap_or_else(|e| e.into_inner())
}

/// Once a tick: which rack the player looks at.
pub fn tick(host: &mut dyn ClientHost) {
    let looked = look(host);
    *state() = looked;
}

fn look(host: &dyn ClientHost) -> Option<Looked> {
    let CrosshairTarget::Block { pos, hit, .. } = host.crosshair_target()? else {
        return None;
    };
    let player = host.local_player()?;
    if player.is_spectator(host) == Some(true) {
        return None;
    }
    let hand = LivingRef::new(player.entity()).hand_item(host, Hand::Main);
    let level = player.level(host)?;
    let found = base::looked(host, level, [pos.x, pos.y, pos.z], hit.point, hand.as_ref())?;
    let name = found.stack.map(|s| host.hover_name(&s));
    let (pos, deed) = (found.pos, found.deed);
    Some(Looked { pos, deed, name })
}

/// What a click on the rack does, under the crosshair.
pub fn hud(host: &dyn ClientHost, draw: &mut dyn DrawContext) {
    let Some(looked) = state().clone() else {
        return;
    };
    let word = match looked.deed {
        Deed::Take(_) => "rack_take",
        Deed::Swap(_) => "rack_swap",
        Deed::Put(_) => "rack_put",
    };
    let key = format!("hud.{ID}.{word}");
    let word = host.translate(&key).unwrap_or(key);
    let button = super::hud::key_label(host, "key.use", "Right Button");
    let [w, h] = draw.size();
    let mut y = (h / 2.0).floor() + 14.0;
    let small = super::hud::crisp(host, 0.75);
    let lines = [
        looked.name.map(|name| (name, NAME, 1.0)),
        Some((format!("[{button}] {word}"), WORDS, small)),
    ];
    for (text, colour, scale) in lines.into_iter().flatten() {
        let wide = draw.text_width(&text) * scale;
        let at = [((w - wide) / 2.0).floor(), y];
        draw.text_scaled(&text, at, colour, true, scale);
        y += 11.0;
    }
}

pub fn rack(host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>, rack: &Rack) {
    let level = host.local_player().and_then(|p| p.level(host));
    let turn = level.map_or(0.0, |level| turned(host, level, event.pos));
    let draw = &mut *event.draw;
    draw.push();
    draw.rotate_about(UP, -turn, MIDDLE);
    let all = held(host, &event.entity.nbt, rack.spots.len());
    let looked = state()
        .as_ref()
        .filter(|l| l.pos == event.pos)
        .map(|l| l.deed);
    for (n, (stack, spot)) in all.iter().zip(rack.spots).enumerate() {
        let Some(stack) = stack else { continue };
        let glows = matches!(looked, Some(Deed::Take(i) | Deed::Swap(i)) if i == n);
        draw.push();
        draw.translate(spot.map(|v| v / 16.0));
        if glows {
            // The front of a rack looks to -z.
            draw.translate([0.0, 0.0, -COMES]);
            draw.unlit(true);
        }
        let shown = match rack.lies {
            Lies::Along => {
                draw.rotate_about(UP, -90.0, HERE);
                ItemDisplayContext::None
            }
            Lies::Upright => {
                draw.rotate_about(RIGHT, 82.0, HERE);
                ItemDisplayContext::None
            }
            Lies::Worn => {
                draw.rotate_about(UP, 180.0, HERE);
                draw.scale([0.5; 3]);
                ItemDisplayContext::Head
            }
            Lies::Shown => {
                draw.rotate_about(UP, 180.0, HERE);
                draw.scale([0.36; 3]);
                ItemDisplayContext::Fixed
            }
        };
        let flat = matches!(shown, ItemDisplayContext::None);
        if !(flat && super::hand::lying(draw, stack)) {
            draw.item(stack, shown, None, 0);
        }
        if glows {
            draw.unlit(false);
        }
        draw.pop();
    }
    draw.pop();
}

/// The gun that lies on a bench: along the Attachment Bench in its cradle, flat on the other.
pub fn bench(host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>, cradle: bool) {
    let now = event.draw.game_time();
    let Some(gun) = crate::bench::shown(host, &event.entity.nbt, now) else {
        return;
    };
    let level = host.local_player().and_then(|p| p.level(host));
    let turn = level.map_or(0.0, |level| turned(host, level, event.pos));
    let draw = &mut *event.draw;
    draw.push();
    draw.rotate_about(UP, -turn, MIDDLE);
    let at = if cradle {
        [-1.0, 18.4, 6.6]
    } else {
        [-1.0, 14.0, 3.0]
    };
    draw.translate(at.map(|v| v / 16.0));
    draw.rotate_about(UP, -90.0, HERE);
    if !cradle {
        draw.rotate_about([0.0, 0.0, 1.0], 90.0, HERE);
    }
    super::hand::lying(draw, &gun);
    draw.pop();
}

/// A box with one picture on all sides.
fn block(draw: &mut dyn BlockEntityDrawContext, from: [f32; 3], to: [f32; 3], sprite: &str) {
    let face = Some(CubeFace::new(sprite).with_uv([0.0, 0.0, 16.0, 16.0]));
    draw.cube(from, to, [face; 6], WHITE);
}

pub fn lamp(host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
    let (on, aim) = shining(&event.entity.nbt);
    let [yaw, up] = aim;
    let level = host.local_player().and_then(|p| p.level(host));
    let far = level.map_or(BEAM, |level| clear(host, level, event.pos, aim));
    let draw = &mut *event.draw;
    let about = LAMP.map(|v| v as f32);
    draw.push();
    // Now the lamp looks along +z, as yaw 0 does.
    draw.rotate_about(UP, -yaw, about);
    draw.rotate_about(RIGHT, -up, about);
    let green = "trenchline:block/army_green";
    block(draw, [3.4, 5.0, 4.4], [12.6, 14.0, 11.0], green);
    block(
        draw,
        [4.6, 6.2, 3.0],
        [11.4, 12.8, 4.4],
        "trenchline:block/dark_steel",
    );
    for (from, to) in [
        ([3.4, 5.0, 11.0], [12.6, 5.8, 12.2]),
        ([3.4, 13.2, 11.0], [12.6, 14.0, 12.2]),
        ([3.4, 5.8, 11.0], [4.2, 13.2, 12.2]),
        ([11.8, 5.8, 11.0], [12.6, 13.2, 12.2]),
    ] {
        block(draw, from, to, green);
    }
    if on {
        draw.unlit(true);
        block(
            draw,
            [4.2, 5.8, 11.0],
            [11.8, 13.2, 11.3],
            "trenchline:block/lens",
        );
        beam(draw, far);
        draw.unlit(false);
    } else {
        block(
            draw,
            [4.2, 5.8, 11.0],
            [11.8, 13.2, 11.3],
            "trenchline:block/lens_off",
        );
    }
    draw.pop();
}

/// How far a lamp's light goes before something stops it, up to `BEAM`.
fn clear(host: &dyn ClientHost, level: LevelRef, pos: [i32; 3], aim: [f32; 2]) -> f32 {
    let look = way(aim);
    let at = |far: f64| std::array::from_fn(|i| f64::from(pos[i]) + LAMP[i] + look[i] * far);
    let (from, to): ([f64; 3], [f64; 3]) = (at(0.9), at(f64::from(BEAM)));
    let hit = level.clip(host, from, to, ClipBlock::Collider, ClipFluid::None);
    hit.filter(|c| !c.miss).map_or(BEAM, |c| {
        let far: f64 = (0..3).map(|i| (c.location[i] - from[i]).powi(2)).sum();
        far.sqrt() as f32 + 0.7
    })
}

/// Sheets of light through each other, each seen from both sides.
fn beam(draw: &mut dyn BlockEntityDrawContext, far: f32) {
    let [x, y, z] = LAMP.map(|v| v as f32);
    let start = z + 0.21;
    let wide = BEAM_STARTS + BEAM_SPREADS * far;
    // The picture fades along the whole beam: a wall cuts it off where it stands.
    let shown = 16.0 * far / BEAM;
    for i in 0..4 {
        let (sin, cos) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
        let at = |wide: f32, z: f32| [x + cos * wide, y + sin * wide, z];
        let end = start + far;
        let sheet = [
            at(-wide, end),
            at(-BEAM_STARTS, start),
            at(BEAM_STARTS, start),
            at(wide, end),
        ];
        let back = [sheet[3], sheet[2], sheet[1], sheet[0]];
        for corners in [sheet, back] {
            let uv = [0.0, 16.0 - shown, 16.0, 16.0];
            draw.quad("trenchline:block/light_beam", corners, uv, WHITE);
        }
    }
}
