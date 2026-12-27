//! Draws the gun and the player's arms in first person. The game keeps the models; each frame only
//! says where their parts are, which is what makes this cheap from WebAssembly.

use std::collections::HashMap;
use std::sync::OnceLock;

use mod_api::{
    BlockEntityDrawContext, ClientHost, Flow, Hand, Identifier, KeptModel, ModelPart, ModelPolygon,
    ModelVertex, PartOverride, PartPose, RenderHandEvent,
};

use crate::engine::anim::{self, UNIT};
use crate::engine::spec::Overlay;
use crate::items;
use crate::models::{self, Part};

const GUN_SPRITE: &str = "trenchline:entity/gun_materials";
const FLASH_SPRITE: &str = "trenchline:entity/muzzle_flash";
const RETICLE_SPRITE: &str = "trenchline:entity/reticle";
const FLASH_SECONDS: f64 = 0.05;
/// The arms are drawn smaller than vanilla's, to fit the gun, and longer, so their ends stay out of
/// view.
const ARM_SCALE: [f32; 3] = [0.30, 0.75, 0.30];

struct Kept {
    /// By the names of `models::ALL`.
    models: HashMap<&'static str, Shape>,
    /// Wide then slim, each right then left.
    arms: [[KeptModel; 2]; 2],
}

struct Shape {
    model: KeptModel,
    /// The place in the model of each part that moves, if it has it.
    bolt: Option<u32>,
    clip: Option<u32>,
    round: Option<u32>,
    magazine: Option<u32>,
}

static KEPT: OnceLock<Option<Kept>> = OnceLock::new();

/// Hands the models to the game, once.
pub fn keep_models(host: &mut dyn ClientHost) {
    if KEPT.get().is_none() {
        let kept = keep(host);
        if kept.is_none() {
            eprintln!("trenchline: the guns' own first-person models could not be made");
        }
        let _ = KEPT.set(kept);
    }
}

fn keep(host: &mut dyn ClientHost) -> Option<Kept> {
    let id = |path: &str| Identifier::parse(&format!("{}:{path}", crate::ID)).ok();
    let mut kept = HashMap::new();
    // The game itself draws what is only thrown or worn.
    let guns = models::ALL
        .iter()
        .filter(|m| !m.name.starts_with(models::GEAR));
    for m in guns {
        let tree = bake(&m.parts);
        let shape = Shape {
            model: host.keep_model(&id(&m.name)?, &tree).ok()?,
            bolt: tree.part_index("bolt"),
            clip: tree.part_index("clip"),
            round: tree.part_index("round"),
            magazine: tree.part_index("magazine"),
        };
        kept.insert(m.name.as_str(), shape);
    }
    let mut arm = |layer: &str, side: &str, path: &str| {
        let body = host.bake_layer(layer)?;
        host.keep_model(&id(path)?, body.get_child(side)?).ok()
    };
    let (wide, slim) = ("minecraft:player#main", "minecraft:player_slim#main");
    let arms = [
        [
            arm(wide, "right_arm", "arm_right")?,
            arm(wide, "left_arm", "arm_left")?,
        ],
        [
            arm(slim, "right_arm", "arm_slim_right")?,
            arm(slim, "left_arm", "arm_slim_left")?,
        ],
    ];
    Some(Kept { models: kept, arms })
}

fn bake(parts: &[Part]) -> ModelPart {
    let children = parts
        .iter()
        .map(|part| {
            let faces = part.faces.iter().map(|f| {
                let vertex = |i: usize| ModelVertex::new(f.corners[i], f.uv[i][0], f.uv[i][1]);
                // The light is in the texture, so the way a face looks does not matter.
                ModelPolygon::new(std::array::from_fn(vertex), [0.0, 1.0, 0.0])
            });
            let part_model = ModelPart::new(faces.collect(), Vec::new(), PartPose::ZERO);
            (part.name.clone(), part_model)
        })
        .collect();
    ModelPart::new(Vec::new(), children, PartPose::ZERO)
}

pub fn render(host: &dyn ClientHost, event: &mut RenderHandEvent<'_, '_>) -> Flow {
    let is_gun = match event.render.hand {
        // Both hands are on the gun.
        Hand::Off => super::holds_gun(),
        Hand::Main => event.render.stack.is_some_and(|s| items::gun(s).is_some()),
    };
    if !is_gun {
        return Flow::Continue;
    }
    if event.render.hand == Hand::Main {
        // Without the kept models the item's own model is drawn, which is still a rifle.
        let (Some(Some(kept)), Some(view)) = (KEPT.get(), super::view()) else {
            return Flow::Continue;
        };
        if !draw(host, &mut *event.draw, kept, &view) {
            return Flow::Continue;
        }
    }
    event.cancelled = true;
    Flow::Cancel
}

fn draw(
    host: &dyn ClientHost,
    draw: &mut dyn BlockEntityDrawContext,
    kept: &Kept,
    view: &super::View,
) -> bool {
    let gun = &view.spec;
    let Some(shape) = kept.models.get(gun.id) else {
        return false;
    };
    if view.through_scope {
        return true; // the scope's picture hides the gun
    }
    let moving = anim::moving(view.doing, gun);
    let mut sway = view.sway;
    sway.work = moving.work;
    let mut pose = anim::pose(sway, gun);
    if view.left_handed {
        pose.at[0] = -pose.at[0];
        pose.yaw = -pose.yaw;
        pose.roll = -pose.roll;
    }

    draw.push();
    draw.translate(pose.at.map(|v| v as f32));
    draw.rotate_about([0.0, 1.0, 0.0], pose.yaw as f32, [0.0; 3]);
    draw.rotate_about([1.0, 0.0, 0.0], pose.pitch as f32, [0.0; 3]);
    draw.rotate_about([0.0, 0.0, 1.0], pose.roll as f32, [0.0; 3]);
    // A model's texel is a sixteenth of a block; the gun's unit is smaller.
    draw.scale([(UNIT * 16.0) as f32; 3]);
    draw.set_shade(false);
    let at = |v: [f64; 3]| PartPose::ZERO.translated(v[0] as f32, v[1] as f32, v[2] as f32);
    // The bolt turns about a line of its own, which the model's origin need not be on.
    let (sin, cos) = moving.bolt_lift.to_radians().sin_cos();
    let axis = gun.geometry.axis;
    let mut bolt = at([axis * sin, axis - axis * cos, moving.bolt_back]);
    bolt.z_rot = moving.bolt_lift.to_radians() as f32;
    let load = at(moving.load.unwrap_or_default());
    let loading = moving.load.is_some();
    let clip = matches!(view.doing, anim::Doing::Loading { clip: true, .. });
    let parts: Vec<PartOverride> = [
        (shape.bolt, bolt, true),
        (shape.clip, load, loading && clip),
        (shape.round, load, loading && !clip),
        (shape.magazine, at(moving.magazine), true),
    ]
    .into_iter()
    .filter_map(|(part, pose, seen)| Some(PartOverride::new(part?, pose, seen)))
    .collect();
    let drawn = draw.kept_model(shape.model, &parts, GUN_SPRITE, 0xFFFFFF);
    for part in &view.parts {
        let Some(shape) = kept.models.get(format!("fitted_{}", part.id).as_str()) else {
            continue;
        };
        let mount = part.mount(gun).map(|v| (v / 16.0) as f32);
        draw.push();
        draw.translate(mount);
        draw.kept_model(shape.model, &[], GUN_SPRITE, 0xFFFFFF);
        if let (Overlay::Reflector, Some(height)) = (part.overlay, part.height) {
            draw_reticle(draw, height);
        }
        draw.pop();
    }
    draw.set_shade(true);
    draw.pop();
    if !drawn {
        return false;
    }

    if view.since_shot < FLASH_SECONDS && !gun.quiet {
        draw_flash(draw, pose.place(gun.geometry.muzzle), view.since_shot);
    }
    if let Some((skin, slim)) = host.local_player_arm_skin() {
        let side = if view.left_handed { -1.0 } else { 1.0 };
        let arms = &kept.arms[usize::from(slim)];
        let (trigger, fore) = if view.left_handed { (1, 0) } else { (0, 1) };
        let width = if slim { 0.5 } else { 1.0 };
        // The shoulders are behind and below the eye.
        let trigger_from = [0.42 * side, -0.62, 0.10];
        let fore_from = [-0.20 * side, -0.72, -0.30];
        let mut fore_hand = moving.left_hand;
        fore_hand[0] *= side;
        for (arm, hand, from) in [
            (trigger, moving.right_hand, trigger_from),
            (fore, fore_hand, fore_from),
        ] {
            let palm = if arm == 0 { -width } else { width };
            draw_arm(draw, arms[arm], skin, pose.place(hand), from, palm);
        }
    }
    true
}

/// Draws an arm whose hand is at `hand`, coming from `shoulder`. `palm` is the middle of the arm in
/// its own model, where it hangs down +y with the hand at 10.
fn draw_arm(
    draw: &mut dyn BlockEntityDrawContext,
    arm: KeptModel,
    skin: &str,
    hand: [f64; 3],
    shoulder: [f64; 3],
    palm: f32,
) {
    let d: [f64; 3] = std::array::from_fn(|i| hand[i] - shoulder[i]);
    let len = d.iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-6);
    let d = d.map(|v| v / len);
    // Turns +y onto the arm's direction while its flat sides stay square to the gun: turned the
    // shortest way, a corner of the arm would point at the eye and cut through the stock.
    let sideways = (-d[0]).clamp(-1.0, 1.0).asin().to_degrees() as f32;
    let forward = d[2].atan2(d[1]).to_degrees() as f32;
    draw.push();
    draw.translate(hand.map(|v| v as f32));
    draw.rotate_about([1.0, 0.0, 0.0], forward, [0.0; 3]);
    draw.rotate_about([0.0, 0.0, 1.0], sideways, [0.0; 3]);
    draw.scale(ARM_SCALE);
    draw.translate([-palm / 16.0, -10.0 / 16.0, 0.0]);
    let still = [PartOverride::new(0, PartPose::ZERO, true)];
    draw.kept_model(arm, &still, skin, 0xFFFFFF);
    draw.pop();
}

fn draw_flash(draw: &mut dyn BlockEntityDrawContext, at: [f64; 3], age: f64) {
    let r = 0.11 * (1.0 - 0.5 * age / FLASH_SECONDS) as f32;
    draw.push();
    draw.translate(at.map(|v| v as f32));
    draw.unlit(true);
    let corners = [[-r, r, 0.0], [-r, -r, 0.0], [r, -r, 0.0], [r, r, 0.0]];
    draw.quad(FLASH_SPRITE, corners, [0.0, 0.0, 16.0, 16.0], 0xFFFFFF);
    draw.unlit(false);
    draw.pop();
}

/// The glowing mark in a reflector sight's ring.
fn draw_reticle(draw: &mut dyn BlockEntityDrawContext, height: f64) {
    let (y, r) = ((height / 16.0) as f32, 0.55 / 16.0);
    draw.unlit(true);
    let corners = [
        [-r, y + r, 0.0],
        [-r, y - r, 0.0],
        [r, y - r, 0.0],
        [r, y + r, 0.0],
    ];
    draw.quad(RETICLE_SPRITE, corners, [0.0, 0.0, 16.0, 16.0], 0xFFFFFF);
    draw.unlit(false);
}
