//! The raised parts of uniforms and ghillie suits: packs, pouches, collars, coat skirts. The game
//! wraps the cloth itself round the body; these are drawn over it, on the arms, legs and body as
//! the game has posed them.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};

use mod_api::{
    BlockEntityDrawContext, ClientHost, EntityLayers, EntityRenderLayer, EntityRenderState,
    EquipmentSlot, Holder, HumanoidPart, Identifier, KeptModel, LayerTarget, LivingRef, ModelPart,
    ModelPolygon, ModelVertex, PartOverride, PartPose, PlayerModel, PosedParts,
};

use super::keep::Shapes;
use super::kit::canopy;
use crate::grenades::CLOTHES;
use crate::items;
use crate::kit;
use crate::models::{KIT, Model, Part};
use crate::skis;

/// The slots with raised parts. What is on the head is an item's model already.
const SLOTS: [EquipmentSlot; 3] = [
    EquipmentSlot::Chest,
    EquipmentSlot::Legs,
    EquipmentSlot::Feet,
];
const PARTS: [(&str, HumanoidPart); 5] = [
    ("body", HumanoidPart::Body),
    ("right_arm", HumanoidPart::RightArm),
    ("left_arm", HumanoidPart::LeftArm),
    ("right_leg", HumanoidPart::RightLeg),
    ("left_leg", HumanoidPart::LeftLeg),
];
/// Whom clothes are drawn on besides players.
const OTHERS: [&str; 4] = [
    "minecraft:mannequin",
    "minecraft:armor_stand",
    "minecraft:zombie",
    "minecraft:skeleton",
];
/// Ticks after which one no longer in view is forgotten.
const FORGET: u32 = 40;
const CLOTH: &str = "trenchline:entity/worn_materials";
const GEAR: &str = "trenchline:entity/kit_materials";
/// The tint of what was just hurt.
const HURT: u32 = 0xFF_8080;

pub struct Shape {
    pub model: KeptModel,
    /// Which part of the model goes with which of the body's.
    pub parts: Vec<(u32, HumanoidPart)>,
    /// The picture it is drawn with.
    pub sprite: &'static str,
}

/// By the ids in `CLOTHES`.
pub static KEPT: Shapes<Shape> = Shapes::new();

/// What one in view wears: its places in `CLOTHES`.
#[derive(Default)]
struct Wearer {
    clothes: [Option<usize>; 3],
    /// The player's own id, None for anyone else.
    player: Option<u128>,
    skis: bool,
    /// The gear to be seen on them: models in `KEPT`.
    gear: Vec<&'static str>,
    seen: u32,
}

#[derive(Default)]
struct State {
    ticks: u32,
    /// By the game's number for the entity.
    wearers: HashMap<u32, Wearer>,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, Option<State>> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// The model of one piece, in the game's frame for a body: there +y is down and -x is the right.
fn bake(parts: &[Part]) -> ModelPart {
    let children = parts
        .iter()
        .map(|part| {
            let faces = part.faces.iter().map(|f| {
                let corners = f.corners.map(|[x, y, z]| [-x, -y, z]);
                let vertex = |i: usize| ModelVertex::new(corners[i], f.uv[i][0], f.uv[i][1]);
                ModelPolygon::new(std::array::from_fn(vertex), normal(corners))
            });
            let model = ModelPart::new(faces.collect(), Vec::new(), PartPose::ZERO);
            (part.name.clone(), model)
        })
        .collect();
    ModelPart::new(Vec::new(), children, PartPose::ZERO)
}

/// The way a face looks. Its corners go round it so that this points outward.
fn normal(c: [[f32; 3]; 4]) -> [f32; 3] {
    let to = |i: usize| -> [f32; 3] { std::array::from_fn(|k| c[i][k] - c[0][k]) };
    let cross = |a: [f32; 3], b: [f32; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let (one, two) = (cross(to(1), to(2)), cross(to(2), to(3)));
    let n: [f32; 3] = std::array::from_fn(|k| one[k] + two[k]);
    let long = n.iter().map(|v| v * v).sum::<f32>().sqrt().max(1e-9);
    n.map(|v| v / long)
}

pub fn keep(host: &mut dyn ClientHost, m: &Model) -> Option<Shape> {
    let tree = bake(&m.parts);
    let key = Identifier::parse(&format!("{}:{}", crate::ID, m.name)).ok()?;
    let parts = PARTS.iter();
    let parts = parts.filter_map(|(name, part)| Some((tree.part_index(name)?, *part)));
    Some(Shape {
        parts: parts.collect(),
        sprite: if m.name.starts_with(KIT) { GEAR } else { CLOTH },
        model: host.keep_model(&key, &tree).ok()?,
    })
}

/// Once a tick: what those in view wear. A layer cannot ask the game that itself.
pub fn tick(host: &mut dyn ClientHost) {
    let ids: Vec<(u32, Option<u128>)> = {
        let mut st = state();
        let st = st.get_or_insert_default();
        st.ticks = st.ticks.wrapping_add(1);
        let now = st.ticks;
        st.wearers.retain(|_, w| now.wrapping_sub(w.seen) < FORGET);
        st.wearers.iter().map(|(id, w)| (*id, w.player)).collect()
    };
    let worn: Vec<_> = ids
        .into_iter()
        .map(|(id, player)| {
            let clothes = SLOTS.map(|slot| {
                let living = LivingRef::new(host.entity(id)?);
                items::clothes(&living.equipment(host, slot)?)
            });
            let skis = player.is_some_and(|p| skis::on(host, Holder::Player(p)));
            let gear = player.map_or(Vec::new(), |p| gear(host, Holder::Player(p)));
            (id, clothes, skis, gear)
        })
        .collect();
    let mut st = state();
    let st = st.get_or_insert_default();
    for (id, clothes, skis, gear) in worn {
        if let Some(w) = st.wearers.get_mut(&id) {
            w.clothes = clothes;
            w.skis = skis;
            w.gear = gear;
        }
    }
}

/// The models that show what a player wears besides clothes.
fn gear(host: &mut dyn ClientHost, who: Holder) -> Vec<&'static str> {
    const SEEN: [&str; 9] = [
        "m2_mortar",
        "field_radio",
        "fuel_tank",
        "night_battery",
        "backpack",
        "ammo_pouch",
        "binoculars",
        "parachute",
        "dog_tag",
    ];
    let worn = kit::worn(host, who);
    let medals = ["medals_1", "medals_2", "medals_3"];
    let seen = SEEN.into_iter().filter(|id| worn.iter().any(|w| w == id));
    let medals = kit::medals(&worn).checked_sub(1).map(|n| medals[n.min(2)]);
    let canopy = kit::floats(host, who).then_some("canopy");
    seen.chain(medals).chain(canopy).collect()
}

/// Whether a player in view, by the game's number, is on skis.
pub fn on_skis(id: u32, player: u128) -> bool {
    let mut st = state();
    let st = st.get_or_insert_default();
    let now = st.ticks;
    let wearer = st.wearers.entry(id).or_default();
    wearer.seen = now;
    wearer.player = Some(player);
    wearer.skis
}

struct Clothes;

impl EntityRenderLayer for Clothes {
    fn submit(
        &self,
        entity: &EntityRenderState,
        parts: Option<&PosedParts>,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let (clothes, skis, gear) = {
            let mut st = state();
            let st = st.get_or_insert_default();
            let now = st.ticks;
            let wearer = st.wearers.entry(entity.id).or_default();
            wearer.seen = now;
            (wearer.clothes, wearer.skis, wearer.gear.clone())
        };
        let Some(parts) = parts else {
            return Ok(());
        };
        // A child's body has other proportions.
        let living = entity.living.as_ref();
        if clothes == [None; 3] && !skis && gear.is_empty() || living.is_some_and(|l| l.is_baby) {
            return Ok(());
        }
        let hurt = living.is_some_and(|l| l.has_red_overlay);
        let tint = if hurt { HURT } else { 0xFF_FFFF };
        draw.push();
        draw.model_frame();
        for (id, shape) in clothes
            .iter()
            .flatten()
            .map(|i| CLOTHES[*i])
            .chain(skis.then_some("skis"))
            .chain(gear)
            .filter_map(|id| Some((id, KEPT.get(id)?)))
        {
            let posed: Vec<_> = shape
                .parts
                .iter()
                .map(|(index, part)| match parts.get(*part) {
                    Some(p) if id == "canopy" => PartOverride::new(*index, canopy(p.pose), true),
                    Some(p) => PartOverride::new(*index, p.pose, true),
                    None => PartOverride::new(*index, PartPose::ZERO, false),
                })
                .collect();
            draw.kept_model(shape.model, &posed, shape.sprite, tint);
        }
        draw.pop();
        Ok(())
    }
}

pub fn register_layers(layers: &mut dyn EntityLayers) {
    let others = OTHERS.map(|id| LayerTarget::Entity(id.to_owned()));
    let players = [PlayerModel::Wide, PlayerModel::Slim].map(LayerTarget::Player);
    for target in players.into_iter().chain(others) {
        if let Err(e) = layers.add(target, Arc::new(Clothes)) {
            eprintln!("trenchline: no raised uniform parts: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{self, WORN};

    #[test]
    fn every_piece_of_clothing_has_raised_parts_that_fit_a_body() {
        for id in CLOTHES {
            let name = format!("{WORN}{id}");
            let model = models::ALL.iter().find(|m| m.name == name);
            let model = model.unwrap_or_else(|| panic!("{id} has no model"));
            assert!(!model.parts.is_empty(), "{id}");
            for part in &model.parts {
                assert!(PARTS.iter().any(|(n, _)| *n == part.name), "{id}");
                assert!(!part.faces.is_empty(), "{id}/{}", part.name);
                for c in part.faces.iter().flat_map(|f| f.corners) {
                    // Nothing hangs far off the body it is on.
                    let far = if *id == "skis" { 19.0 } else { 7.5 };
                    assert!(c[0].abs() < 7.5 && c[2].abs() < far, "{id} {c:?}");
                    assert!((-4.5..15.0).contains(&-c[1]), "{id} {c:?}");
                }
            }
        }
    }

    #[test]
    fn a_face_looks_outward_and_right_and_left_are_not_swapped() {
        // The front of the tunic, where the buckle is, must look to -z.
        let name = format!("{WORN}britain_soldier_tunic");
        let model = models::ALL.iter().find(|m| m.name == name).unwrap();
        let arm = |name: &str| {
            let part = model.parts.iter().find(|p| p.name == name).unwrap();
            let all = part.faces.iter().flat_map(|f| f.corners);
            let xs: Vec<f32> = all.map(|c| -c[0]).collect();
            xs.iter().sum::<f32>() / xs.len() as f32
        };
        // In the game's frame an arm reaches outward from its joint: the right one to -x.
        assert!(arm("right_arm") < 0.0 && arm("left_arm") > 0.0);
        let body = model.parts.iter().find(|p| p.name == "body").unwrap();
        let middle = |f: &models::Face| f.corners.iter().map(|c| c[2]).sum::<f32>() / 4.0;
        let first = body
            .faces
            .iter()
            .min_by(|a, b| middle(a).total_cmp(&middle(b)));
        let corners = first.unwrap().corners.map(|[x, y, z]| [-x, -y, z]);
        assert!(normal(corners)[2] < -0.9);
    }
}
