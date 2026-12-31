//! The raised parts of uniforms and ghillie suits: packs, pouches, collars, coat skirts. The game
//! wraps the cloth itself round the body; these are drawn over it, on the arms, legs and body as
//! the game has posed them.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};

use mod_api::item::item_stack::ItemStack;
use mod_api::{
    BlockEntityDrawContext, ClientHost, EntityLayers, EntityRenderLayer, EntityRenderState, Holder,
    HumanoidPart, Identifier, ItemDisplayContext, KeptModel, LayerTarget, LivingRef, ModelPart,
    ModelPolygon, ModelVertex, PartOverride, PartPose, PlayerModel, PosedParts, RenderTypeRef,
};

use super::flags as pictures;
use super::keep::Shapes;
use super::kit::canopy;
use crate::flags::Saved;
use crate::grenades::CLOTHES;
use crate::items;
use crate::kit;
use crate::models::{DYE, KIT, Model, Part};
use crate::net::Dress;
use crate::skis;
use crate::uniform::{self, NO_TINT, RAISED};

const PARTS: [(&str, HumanoidPart); 6] = [
    ("head", HumanoidPart::Head),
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
/// The server says it again in less.
const SAID: u32 = 260;
const CLOTH: &str = "trenchline:entity/worn_materials";
const GEAR: &str = "trenchline:entity/kit_materials";
/// The tint of what was just hurt.
const HURT: u32 = 0xFF_8080;

pub struct Shape {
    pub model: KeptModel,
    /// Which part of the model goes with which of the body's.
    pub parts: Vec<(u32, HumanoidPart)>,
    /// The same for its dyed cloth.
    pub cloth: Vec<(u32, HumanoidPart)>,
    /// The picture it is drawn with.
    pub sprite: &'static str,
}

/// By the ids in `CLOTHES`.
pub static KEPT: Shapes<Shape> = Shapes::new();

/// On chest, legs and feet: the places in `CLOTHES`, and what the cloth is dyed with.
#[derive(Clone, Default, PartialEq)]
pub struct Outfit {
    clothes: [Option<(usize, u32)>; 3],
    badge: Option<Saved>,
}

impl Outfit {
    pub fn of(stacks: [Option<&ItemStack>; 3]) -> Self {
        let piece = |s: Option<&ItemStack>| Some((items::clothes(s?)?, uniform::tint(s?)));
        Self {
            clothes: stacks.map(piece),
            badge: stacks[0].and_then(uniform::badge),
        }
    }

    fn said(m: &Dress) -> Self {
        let piece = |i: usize| {
            let worn = m.worn.get(i)?;
            let place = usize::try_from(worn.piece).ok()?;
            (place < CLOTHES.len()).then_some((place, worn.tint as u32 & NO_TINT))
        };
        Self {
            clothes: std::array::from_fn(piece),
            badge: m.badge.as_ref().map(|b| b.saved()),
        }
    }
}

/// What one in view wears.
#[derive(Default)]
struct Wearer {
    outfit: Outfit,
    /// The badge's picture, once it is made.
    badge: Option<RenderTypeRef>,
    /// The player's own id, None for anyone else.
    player: Option<u128>,
    skis: bool,
    /// The gear to be seen on them: models in `KEPT`.
    gear: Vec<&'static str>,
    seen: u32,
    /// It is the figure on the tailor's page.
    figure: bool,
}

#[derive(Default)]
struct State {
    ticks: u32,
    /// By the game's number for the entity.
    wearers: HashMap<u32, Wearer>,
    /// What the server said that others wear, and when.
    said: HashMap<u32, (Outfit, u32)>,
    /// The figure on the tailor's page, and when it was last drawn.
    preview: Option<(Outfit, u32)>,
    /// Its hat, which the game does not draw on it.
    hat: Option<ItemStack>,
}

impl State {
    /// The figure's clothes, for one that the level does not have.
    fn figure(&self) -> Option<Outfit> {
        let (outfit, seen) = self.preview.as_ref()?;
        (self.ticks.wrapping_sub(*seen) < 4).then(|| outfit.clone())
    }
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, Option<State>> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn on_dress(m: &Dress) {
    let mut st = state();
    let st = st.get_or_insert_default();
    let now = st.ticks;
    st.said.insert(m.who as u32, (Outfit::said(m), now));
}

/// Dresses the figure on the tailor's page.
pub fn preview(outfit: Outfit, hat: Option<&ItemStack>) {
    let mut st = state();
    let st = st.get_or_insert_default();
    st.preview = Some((outfit, st.ticks));
    st.hat = hat.cloned();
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
    let named = |begins: &str| {
        let index = |name: &str| tree.part_index(&format!("{begins}{name}"));
        let parts = PARTS.iter();
        parts
            .filter_map(|(name, part)| Some((index(name)?, *part)))
            .collect()
    };
    Some(Shape {
        parts: named(""),
        cloth: named(DYE),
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
        st.said
            .retain(|_, (_, said)| now.wrapping_sub(*said) < SAID);
        st.wearers.iter().map(|(id, w)| (*id, w.player)).collect()
    };
    let me = host.local_player().map(|p| p.entity().id());
    let worn: Vec<_> = ids
        .into_iter()
        .map(|(id, player)| {
            let entity = host.entity(id);
            let stacks = RAISED.map(|slot| LivingRef::new(entity?).equipment(host, slot));
            let mut outfit = Outfit::of(stacks.each_ref().map(Option::as_ref));
            // The game is not told of others' clothes.
            let said = {
                let mut st = state();
                let st = st.get_or_insert_default();
                match entity {
                    None => st.figure(),
                    Some(_) if me == Some(id) => None,
                    Some(_) => st.said.get(&id).map(|(o, _)| o.clone()),
                }
            };
            outfit = said.unwrap_or(outfit);
            let badge = outfit.badge.as_ref().and_then(pictures::picture);
            let badge = badge.and_then(|b| pictures::kind_of(host, &b));
            let skis = player.is_some_and(|p| skis::on(host, Holder::Player(p)));
            let gear = player.map_or(Vec::new(), |p| gear(host, Holder::Player(p)));
            (id, outfit, badge, skis, gear)
        })
        .collect();
    let mut st = state();
    let st = st.get_or_insert_default();
    for (id, outfit, badge, skis, gear) in worn {
        if let Some(w) = st.wearers.get_mut(&id) {
            w.outfit = outfit;
            w.badge = badge;
            w.skis = skis;
            w.gear = gear;
        }
    }
}

/// The models that show what a player wears besides clothes.
fn gear(host: &mut dyn ClientHost, who: Holder) -> Vec<&'static str> {
    const SEEN: [&str; 12] = [
        "m2_mortar",
        "field_radio",
        "fuel_tank",
        "night_battery",
        "backpack",
        "ammo_pouch",
        "medics_bag",
        "binoculars",
        "parachute",
        "dog_tag",
        "face_paint",
        "cloth_boots",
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
        let (outfit, badge, skis, gear, hat) = {
            let mut st = state();
            let st = st.get_or_insert_default();
            let now = st.ticks;
            // One that is new while the tailor's page is open is most likely the figure there.
            let figure = st.figure();
            let hat = figure.as_ref().and_then(|_| st.hat.clone());
            let wearer = st.wearers.entry(entity.id).or_insert_with(|| Wearer {
                figure: figure.is_some(),
                outfit: figure.unwrap_or_default(),
                ..Wearer::default()
            });
            wearer.seen = now;
            (
                wearer.outfit.clone(),
                wearer.badge,
                wearer.skis,
                wearer.gear.clone(),
                hat.filter(|_| wearer.figure),
            )
        };
        let Some(parts) = parts else {
            return Ok(());
        };
        if let (Some(hat), Some(head)) = (&hat, parts.get(HumanoidPart::Head)) {
            wear(draw, hat, head.pose);
        }
        // A child's body has other proportions.
        let living = entity.living.as_ref();
        if outfit.clothes == [None; 3] && !skis && gear.is_empty()
            || living.is_some_and(|l| l.is_baby)
        {
            return Ok(());
        }
        let hurt = living.is_some_and(|l| l.has_red_overlay);
        let tint = if hurt { HURT } else { 0xFF_FFFF };
        draw.push();
        draw.model_frame();
        let plain = skis.then_some("skis").into_iter().chain(gear);
        let clothes = outfit.clothes.iter().flatten();
        for (id, dye, shape) in clothes
            .map(|(i, dye)| (CLOTHES[*i], *dye))
            .chain(plain.map(|id| (id, NO_TINT)))
            .filter_map(|(id, dye)| Some((id, dye, KEPT.get(id)?)))
        {
            // First what keeps its colour, then the cloth; the other is hidden meanwhile.
            for cloth in [false, true] {
                let (shown, hidden) = if cloth {
                    (&shape.cloth, &shape.parts)
                } else {
                    (&shape.parts, &shape.cloth)
                };
                if shown.is_empty() {
                    continue;
                }
                let hide = |index: u32| PartOverride::new(index, PartPose::ZERO, false);
                let shown = shown.iter().map(|(index, part)| match parts.get(*part) {
                    Some(p) if id == "canopy" => PartOverride::new(*index, canopy(p.pose), true),
                    Some(p) => PartOverride::new(*index, p.pose, true),
                    None => hide(*index),
                });
                let posed: Vec<_> = shown
                    .chain(hidden.iter().map(|(index, _)| hide(*index)))
                    .collect();
                let tint = if cloth { blend(tint, dye) } else { tint };
                draw.kept_model(shape.model, &posed, shape.sprite, tint);
            }
        }
        if let (Some(kind), Some(saved)) = (badge, &outfit.badge) {
            for part in [HumanoidPart::RightArm, HumanoidPart::LeftArm] {
                if let Some(arm) = parts.get(part) {
                    let right = part == HumanoidPart::RightArm;
                    let at = sleeve(arm.pose, right, saved.upright);
                    let uv = [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]];
                    draw.textured_quad(kind, at, uv, tint);
                }
            }
        }
        draw.pop();
        Ok(())
    }
}

/// Draws a hat on a head, as the game does on those in the world.
fn wear(draw: &mut dyn BlockEntityDrawContext, hat: &ItemStack, head: PartPose) {
    const X: [f32; 3] = [1.0, 0.0, 0.0];
    const Y: [f32; 3] = [0.0, 1.0, 0.0];
    const Z: [f32; 3] = [0.0, 0.0, 1.0];
    draw.push();
    draw.model_frame();
    draw.translate([head.x / 16.0, head.y / 16.0, head.z / 16.0]);
    draw.rotate_about(Z, head.z_rot.to_degrees(), [0.0; 3]);
    draw.rotate_about(Y, head.y_rot.to_degrees(), [0.0; 3]);
    draw.rotate_about(X, head.x_rot.to_degrees(), [0.0; 3]);
    draw.translate([0.0, -0.25, 0.0]);
    draw.rotate_about(Y, 180.0, [0.0; 3]);
    draw.scale([0.625, -0.625, -0.625]);
    draw.item(hat, ItemDisplayContext::Head, None, 0);
    draw.pop();
}

/// One tint over another.
fn blend(a: u32, b: u32) -> u32 {
    let part = |shift: u32| ((a >> shift & 0xFF) * (b >> shift & 0xFF) / 0xFF) << shift;
    part(16) | part(8) | part(0)
}

/// Where the badge is on the outside of an arm: its corners as `textured_quad` takes them, in
/// blocks, seen from outside. In the body's frame +y is down, the front is -z and the right is -x.
fn sleeve(pose: PartPose, right: bool, upright: bool) -> [[f32; 3]; 4] {
    // A little over what is raised on the sleeve, in pixels.
    let out = if right { -4.6 } else { 4.6 };
    let [half, top, low] = if upright {
        [1.0, -0.5, 3.5]
    } else {
        [2.0, 0.5, 2.5]
    };
    // Outside the right arm the back is to the left.
    let left = if right { half } else { -half };
    let corners = [[left, top], [left, low], [-left, low], [-left, top]];
    corners.map(|[z, y]| {
        let [x, y, z] = [out, y, z];
        let (s, c) = pose.x_rot.sin_cos();
        let (y, z) = (y * c - z * s, y * s + z * c);
        let (s, c) = pose.y_rot.sin_cos();
        let (x, z) = (x * c + z * s, z * c - x * s);
        let (s, c) = pose.z_rot.sin_cos();
        let (x, y) = (x * c - y * s, x * s + y * c);
        [x + pose.x, y + pose.y, z + pose.z].map(|v| v / 16.0)
    })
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
                let name = part.name.strip_prefix(DYE).unwrap_or(&part.name);
                assert!(PARTS.iter().any(|(n, _)| *n == name), "{id}");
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
    fn the_badge_is_on_the_outside_and_is_not_mirrored() {
        for (right, side) in [(true, -1.0), (false, 1.0)] {
            let at = sleeve(PartPose::ZERO, right, false);
            assert!(at.iter().all(|c| c[0] * side > 0.25));
            // Its corners go round it so that it looks outward, as a face's do.
            assert!(normal(at)[0] * side > 0.9, "{:?}", normal(at));
            assert!(at[0][1] < at[1][1], "the top is up, where y is less");
        }
    }

    #[test]
    fn a_tint_darkens_another() {
        assert_eq!(blend(0xFF_FFFF, 0x12_3456), 0x12_3456);
        assert_eq!(blend(0xFF_8080, 0xFF_FFFF), 0xFF_8080);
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
