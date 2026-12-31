//! Draws the gun and the player's arms in first person. The game keeps the models; each frame only
//! says where their parts are, which is what makes this cheap from WebAssembly.

use std::sync::OnceLock;

use mod_api::item::item_stack::ItemStack;
use mod_api::{
    BlockEntityDrawContext, ClientHost, Flow, Hand, Identifier, KeptModel, ModelPart, ModelPolygon,
    ModelVertex, PartOverride, PartPose, RenderHandEvent,
};

use super::keep::held;
use crate::engine::anim::{self, UNIT};
use crate::engine::fit::Slot;
use crate::engine::spec::{Feed, Overlay};
use crate::items;
use crate::models::{Model, Part};

const GUN_SPRITE: &str = "trenchline:entity/gun_materials";
const FLASH_SPRITE: &str = "trenchline:entity/muzzle_flash";
const RETICLE_SPRITE: &str = "trenchline:entity/reticle";
/// Degrees a bipod's legs turn to stand on.
const LEGS: f64 = -78.0;
const FLASH_SECONDS: f64 = 0.05;
/// From one round of a belt to the next, in model units.
const BELT_STEP: f64 = 0.30;
/// The arms are drawn smaller than vanilla's, to fit the gun, and longer, so their ends stay out of
/// view.
const ARM_SCALE: [f32; 3] = [0.30, 0.75, 0.30];

/// The arms' models, wide then slim, each right then left.
type Arms = [[KeptModel; 2]; 2];

#[derive(Clone, Copy)]
pub struct Shape {
    model: KeptModel,
    /// The place in the model of each part that moves, if it has it.
    bolt: Option<u32>,
    clip: Option<u32>,
    round: Option<u32>,
    magazine: Option<u32>,
    front: Option<u32>,
    link: Option<u32>,
    belt: Option<u32>,
}

static ARMS: OnceLock<Option<Arms>> = OnceLock::new();

fn id(path: &str) -> Option<Identifier> {
    Identifier::parse(&format!("{}:{path}", crate::ID)).ok()
}

pub fn keep(host: &mut dyn ClientHost, m: &Model) -> Option<Shape> {
    let tree = bake(&m.parts);
    Some(Shape {
        model: host.keep_model(&id(&m.name)?, &tree).ok()?,
        bolt: tree.part_index("bolt"),
        clip: tree.part_index("clip"),
        round: tree.part_index("round"),
        magazine: tree.part_index("magazine"),
        front: tree.part_index("front"),
        link: tree.part_index("link"),
        belt: tree.part_index("belt"),
    })
}

/// Hands the arms to the game, once.
pub fn keep_arms(host: &mut dyn ClientHost) {
    if ARMS.get().is_none() {
        let arms = arms(host);
        if arms.is_none() {
            eprintln!("trenchline: the arms that hold the guns could not be made");
        }
        let _ = ARMS.set(arms);
    }
}

fn arms(host: &mut dyn ClientHost) -> Option<Arms> {
    let mut arm = |layer: &str, side: &str, path: &str| {
        let body = host.bake_layer(layer)?;
        host.keep_model(&id(path)?, body.get_child(side)?).ok()
    };
    let (wide, slim) = ("minecraft:player#main", "minecraft:player_slim#main");
    Some([
        [
            arm(wide, "right_arm", "arm_right")?,
            arm(wide, "left_arm", "arm_left")?,
        ],
        [
            arm(slim, "right_arm", "arm_slim_right")?,
            arm(slim, "left_arm", "arm_slim_left")?,
        ],
    ])
}

pub fn bake(parts: &[Part]) -> ModelPart {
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

/// Draws a gun as a thing that lies somewhere, about where the drawing is. Whether it is one.
///
/// The game could draw the item itself, but it makes an item's whole model when it is first drawn,
/// with all that can be fitted to it, and that takes longer than a mod's call may.
pub fn lying(draw: &mut dyn BlockEntityDrawContext, stack: &ItemStack) -> bool {
    let Some((gun, spec)) = items::fitted(stack) else {
        return false;
    };
    let Some(shape) = held(gun.base.id) else {
        return true; // it comes with one of the next ticks
    };
    let fitted = items::attachments(stack);
    let drum = fitted.iter().any(|p| p.slot == Slot::Magazine);
    let hidden = [
        (shape.clip, true),
        (shape.round, true),
        (shape.magazine, drum),
    ];
    let hidden: Vec<PartOverride> = hidden
        .into_iter()
        .filter(|(_, hide)| *hide)
        .filter_map(|(part, _)| Some(PartOverride::new(part?, PartPose::ZERO, false)))
        .collect();
    let finish = fitted.iter().find(|p| p.slot == Slot::Finish);
    let painted = finish.map(|p| format!("{GUN_SPRITE}_{}", p.id));
    draw.set_shade(false);
    let sprite = painted.as_deref().unwrap_or(GUN_SPRITE);
    draw.kept_model(shape.model, &hidden, sprite, 0xFFFFFF);
    for part in fitted {
        if let Some(shape) = held(&format!("fitted_{}", part.id)) {
            draw.push();
            draw.translate(part.mount(&spec).map(|v| (v / 16.0) as f32));
            draw.kept_model(shape.model, &[], GUN_SPRITE, 0xFFFFFF);
            draw.pop();
        }
    }
    draw.set_shade(true);
    true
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
        let Some(Some(arms)) = ARMS.get() else {
            return Flow::Continue;
        };
        // A gun just taken in hand is known from the next tick on. Until then nothing is drawn: the
        // game would have to make the item's own model for a single frame.
        if let Some(view) = super::view(false)
            && !draw(host, &mut *event.draw, arms, &view)
        {
            return Flow::Continue;
        }
        if let Some(view) = super::view(true) {
            draw(host, &mut *event.draw, arms, &view);
        }
    }
    event.cancelled = true;
    Flow::Cancel
}

fn draw(
    host: &dyn ClientHost,
    draw: &mut dyn BlockEntityDrawContext,
    arms: &Arms,
    view: &super::View,
) -> bool {
    let gun = &view.spec;
    let Some(shape) = held(gun.id) else {
        return true; // it comes with the next tick
    };
    if view.through_scope {
        return true; // the scope's picture hides the gun
    }
    let moving = anim::moving(view.doing, gun, view.dry);
    let mut sway = view.sway;
    sway.work = moving.work;
    let mut pose = anim::pose(sway, gun);
    if view.left_handed {
        // The gun itself is no mirror image, so its sights stay on their side.
        let side = gun.geometry.side * UNIT * crate::engine::recoil::ease(sway.aim);
        pose.at[0] = -pose.at[0] - 2.0 * side;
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
    let mut link = PartPose::ZERO;
    if let Some(joints) = gun.geometry.toggle {
        let ([front, rear], _) = anim::knee(joints, moving.bolt_back);
        let [y, z, _, end] = joints;
        bolt = about([y, z], front);
        bolt.z += moving.bolt_back as f32;
        link = about([y, end], rear);
    }
    if let Some([y, z, full]) = gun.geometry.lever {
        let out = moving.bolt_back / gun.geometry.travel;
        link = about([y, z], (full * out).to_radians());
    }
    // What is on the barrel tips down with it.
    let tip = |p: PartPose| {
        let Some([y, z, _]) = gun.geometry.breaks else {
            return p;
        };
        if moving.broken == 0.0 {
            return p;
        }
        let by = [p.x, p.y, p.z].map(f64::from);
        let mut turned = about([y - by[1], z - by[2]], -moving.broken.to_radians());
        turned.x += p.x;
        turned.y += p.y;
        turned.z += p.z;
        (turned.y_rot, turned.z_rot) = (p.y_rot, p.z_rot);
        turned
    };
    let mut magazine = at(moving.magazine);
    if let Some(z) = gun.geometry.pan {
        let turn = -anim::pan(gun, view.rounds, view.doing).to_radians();
        let (sin, cos) = turn.sin_cos();
        magazine.x -= (z * sin) as f32;
        magazine.z += (z - z * cos) as f32;
        magazine.y_rot = turn as f32;
    }
    let moved = anim::belt(view.doing, view.dry);
    let mut belt = magazine;
    belt.x += (moved.unwrap_or_default() * BELT_STEP) as f32;
    // One that is fitted takes the place of the gun's own.
    let drum = view.parts.iter().any(|p| p.slot == Slot::Magazine);
    let load = tip(at(moving.load.unwrap_or_default()));
    let loading = moving.load.is_some();
    let clip = matches!(view.doing, anim::Doing::Loading { clip: true, .. });
    let parts: Vec<PartOverride> = [
        (shape.bolt, tip(bolt), true),
        (shape.front, tip(PartPose::ZERO), true),
        (shape.link, link, true),
        (shape.belt, belt, moved.is_some()),
        (shape.clip, load, loading && clip),
        (shape.round, load, loading && !clip),
        (shape.magazine, magazine, !drum),
    ]
    .into_iter()
    .filter_map(|(part, pose, seen)| Some(PartOverride::new(part?, pose, seen)))
    .collect();
    let finish = view.parts.iter().find(|p| p.slot == Slot::Finish);
    let painted = finish.map(|p| format!("{GUN_SPRITE}_{}", p.id));
    let sprite = painted.as_deref().unwrap_or(GUN_SPRITE);
    let drawn = draw.kept_model(shape.model, &parts, sprite, 0xFFFFFF);
    for part in &view.parts {
        let Some(shape) = held(&format!("fitted_{}", part.id)) else {
            continue;
        };
        let mut mount = part.mount(gun);
        if part.slot == Slot::Magazine && gun.geometry.feed == Feed::Magazine {
            mount = std::array::from_fn(|i| mount[i] + moving.magazine[i]);
        }
        let mount = mount.map(|v| (v / 16.0) as f32);
        draw.push();
        if let Some([y, z, _]) = gun.geometry.breaks {
            let hinge = [0.0, (y / 16.0) as f32, (z / 16.0) as f32];
            draw.rotate_about([1.0, 0.0, 0.0], -moving.broken as f32, hinge);
        }
        draw.translate(mount);
        if part.rest < 1.0 {
            draw.rotate_about([1.0, 0.0, 0.0], (view.stands * LEGS) as f32, [0.0; 3]);
        }
        draw.kept_model(shape.model, &[], GUN_SPRITE, 0xFFFFFF);
        if let (Overlay::Reflector, Some(height), true) =
            (part.overlay, part.height, view.sway.aim > 0.6)
        {
            draw_reticle(draw, height);
        }
        draw.pop();
    }
    for (piece, at, [x, y]) in &view.litter {
        if let Some(shape) = held(&piece.model()) {
            draw.push();
            draw.translate(at.map(|v| (v / 16.0) as f32));
            draw.rotate_about([0.0, 1.0, 0.0], *y as f32, [0.0; 3]);
            draw.rotate_about([1.0, 0.0, 0.0], *x as f32, [0.0; 3]);
            draw.kept_model(shape.model, &[], GUN_SPRITE, 0xFFFFFF);
            draw.pop();
        }
    }
    draw.set_shade(true);
    draw.pop();
    if !drawn {
        return false;
    }

    if view.since_shot < FLASH_SECONDS && !gun.quiet && !gun.hides_flash {
        draw_flash(draw, pose.place(gun.geometry.muzzle), view.since_shot);
    }
    if let Some((skin, slim)) = host.local_player_arm_skin() {
        let side = if view.left_handed { -1.0 } else { 1.0 };
        let arms = &arms[usize::from(slim)];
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
        ]
        .into_iter()
        .take(if view.alone { 1 } else { 2 })
        {
            let palm = if arm == 0 { -width } else { width };
            draw_arm(draw, arms[arm], skin, pose.place(hand), from, palm);
        }
    }
    true
}

/// A part turned by `turn` radians about a line across the gun, at a height and depth.
fn about([y, z]: [f64; 2], turn: f64) -> PartPose {
    let (sin, cos) = turn.sin_cos();
    let (dy, dz) = (y - (y * cos - z * sin), z - (y * sin + z * cos));
    let mut pose = PartPose::ZERO.translated(0.0, dy as f32, dz as f32);
    pose.x_rot = turn as f32;
    pose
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
    let (y, r) = ((height / 16.0) as f32, 0.50 / 16.0);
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
