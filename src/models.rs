//! The guns' and attachments' meshes, which `tools/generate.py` writes to `meshes.bin`. The hand
//! draws them part by part; as items they are models of our own loader, `trenchline:mesh`.

use std::sync::LazyLock;

use mod_api::{ModelLoaderQuad, Tag};

/// A face: its corners in model units, and each corner's place in the texture, 0 to 1. The light
/// is in the texture.
#[derive(Debug, Clone, PartialEq)]
pub struct Face {
    pub corners: [[f32; 3]; 4],
    pub uv: [[f32; 2]; 4],
}

pub struct Part {
    pub name: String,
    pub faces: Vec<Face>,
}

pub struct Model {
    /// A gun's id, or `fitted_` and an attachment's.
    pub name: String,
    pub parts: Vec<Part>,
}

/// How the names begin of the models that are thrown or worn, not shot.
pub const GEAR: &str = "gear_";
/// The same for the raised parts of uniforms.
pub const WORN: &str = "worn_";
/// And for guns that stand on the ground.
pub const PLACED: &str = "placed_";

/// And for gear, as it is worn.
pub const KIT: &str = "kit_";

impl Model {
    /// Whether it is neither a gun nor a part of one.
    #[cfg(test)]
    pub fn is_gear(&self) -> bool {
        let kinds = [GEAR, WORN, PLACED, KIT];
        kinds.iter().any(|k| self.name.starts_with(k))
    }
}

pub static ALL: LazyLock<Vec<Model>> =
    LazyLock::new(|| read(include_bytes!("meshes.bin")).unwrap_or_default());

/// Reads what `meshes_file` in `tools/generate.py` describes. None if the file is cut short.
fn read(bytes: &[u8]) -> Option<Vec<Model>> {
    let mut bytes = Bytes(bytes);
    let models = bytes.u16()?;
    (0..models)
        .map(|_| {
            let name = bytes.name()?;
            let parts = bytes.take::<1>()?[0];
            let parts = (0..parts).map(|_| {
                let name = bytes.name()?;
                let faces = bytes.u16()?;
                let faces = (0..faces).map(|_| bytes.face()).collect::<Option<_>>()?;
                Some(Part { name, faces })
            });
            let parts = parts.collect::<Option<_>>()?;
            Some(Model { name, parts })
        })
        .collect()
}

struct Bytes<'a>(&'a [u8]);

impl Bytes<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (head, rest) = self.0.split_first_chunk()?;
        self.0 = rest;
        Some(*head)
    }

    fn u16(&mut self) -> Option<u16> {
        self.take().map(u16::from_le_bytes)
    }

    fn name(&mut self) -> Option<String> {
        let long = usize::from(self.take::<1>()?[0]);
        let (name, rest) = self.0.split_at_checked(long)?;
        self.0 = rest;
        String::from_utf8(name.to_vec()).ok()
    }

    fn face(&mut self) -> Option<Face> {
        let mut face = Face {
            corners: [[0.0; 3]; 4],
            uv: [[0.0; 2]; 4],
        };
        for i in 0..4 {
            for v in &mut face.corners[i] {
                *v = f32::from(i16::from_le_bytes(self.take()?)) / 1000.0;
            }
            for v in &mut face.uv[i] {
                *v = f32::from(self.u16()?) / 65535.0;
            }
        }
        Some(face)
    }
}

fn part(path: &str) -> Option<&'static Part> {
    let (model, part) = path.split_once('/')?;
    let model = ALL.iter().find(|m| m.name == model)?;
    model.parts.iter().find(|p| p.name == part)
}

/// The quads of an item's model: the parts its `mesh` names, moved by its `at`.
pub fn quads(config: &Tag) -> Vec<ModelLoaderQuad> {
    let Tag::Compound(config) = config else {
        return Vec::new();
    };
    let (Some(Tag::List(names)), Some(Tag::List(at))) =
        (config.get(&"mesh".into()), config.get(&"at".into()))
    else {
        return Vec::new();
    };
    let mut by = [0.0; 3];
    for (by, at) in by.iter_mut().zip(at.iter()) {
        *by = number(at);
    }
    let parts = names.iter().filter_map(|n| match n {
        Tag::String(n) => part(&n.to_string_lossy()),
        _ => None,
    });
    // A model unit is a pixel of the item's, about its middle.
    let place = |p: [f32; 3]| std::array::from_fn(|i| (p[i] + by[i]) / 16.0 + 0.5);
    parts
        .flat_map(|p| &p.faces)
        .map(|f| ModelLoaderQuad {
            positions: f.corners.map(place),
            uvs: f.uv,
            texture: "materials".into(),
            cull: None,
            tint_index: -1,
            shade: false,
        })
        .collect()
}

fn number(tag: &Tag) -> f32 {
    match tag {
        Tag::Double(v) => f64::from_bits(*v) as f32,
        Tag::Float(v) => f32::from_bits(*v),
        Tag::Int(v) => *v as f32,
        Tag::Long(v) => *v as f32,
        Tag::Short(v) => f32::from(*v),
        Tag::Byte(v) => f32::from(*v),
        _ => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::attachments::ATTACHMENTS;
    use crate::engine::fit::Slot;
    use crate::engine::litter::Piece;
    use crate::engine::spec::{Action, Feed};
    use crate::grenades::GRENADES;
    use crate::weapons::GUNS;

    #[test]
    fn the_whole_file_is_read() {
        let bytes: &[u8] = include_bytes!("meshes.bin");
        let gear = ALL.iter().filter(|m| m.is_gear()).count();
        assert!(gear > GRENADES.len());
        let fitted = ATTACHMENTS.iter().filter(|a| a.slot != Slot::Finish);
        assert_eq!(
            ALL.len(),
            GUNS.len() + fitted.count() + Piece::ALL.len() + gear
        );
        assert!(read(&bytes[..bytes.len() - 1]).is_none());
    }

    #[test]
    fn every_gun_has_the_parts_it_moves() {
        for gun in GUNS {
            let has =
                |p: &str| part(&format!("{}/{p}", gun.id)).is_some_and(|p| !p.faces.is_empty());
            assert!(has("body") && has("bolt"), "{}", gun.id);
            let r = &gun.reload;
            match gun.geometry.feed {
                Feed::Magazine => assert!(has("magazine"), "{}", gun.id),
                _ => {
                    assert_eq!(has("clip"), r.whole || r.clip_rounds > 0, "{}", gun.id);
                    assert_eq!(has("round"), r.round_ticks > 0, "{}", gun.id);
                }
            }
        }
        for gun in GUNS {
            let has = |p: &str| part(&format!("{}/{p}", gun.id)).is_some();
            assert_eq!(has("front"), gun.geometry.breaks.is_some(), "{}", gun.id);
            assert_eq!(has("link"), gun.geometry.toggle.is_some(), "{}", gun.id);
            let cased = Piece::ALL.contains(&Piece::Case(gun.ammo));
            assert_eq!(cased, gun.action != Action::Fixed, "{}", gun.id);
        }
        for piece in Piece::ALL {
            assert!(part(&format!("{}/all", piece.model())).is_some());
        }
        // A finish is only another texture.
        for a in ATTACHMENTS.iter().filter(|a| a.slot != Slot::Finish) {
            assert!(part(&format!("fitted_{}/all", a.id)).is_some(), "{}", a.id);
        }
    }

    /// The game keeps this many faces for a mod, and the arms need some.
    #[test]
    fn the_game_can_keep_them_all() {
        let faces = |m: &Model| m.parts.iter().map(|p| p.faces.len()).sum::<usize>();
        assert!(ALL.iter().all(|m| faces(m) <= 8192));
        // The game itself draws what is only an item.
        let kept = || ALL.iter().filter(|m| !m.name.starts_with(GEAR));
        assert!(kept().map(faces).sum::<usize>() < 64_000);
        assert!(kept().count() < 250);
        for g in GRENADES {
            assert!(part(&format!("{GEAR}{}/all", g.id)).is_some(), "{}", g.id);
        }
    }

    #[test]
    fn numbers_are_read_whatever_their_kind() {
        assert_eq!(number(&Tag::Double((-1.5f64).to_bits())), -1.5);
        assert_eq!(number(&Tag::Float(2.5f32.to_bits())), 2.5);
        assert_eq!(number(&Tag::Int(-3)), -3.0);
    }

    #[test]
    fn an_item_is_made_of_the_parts_it_names() {
        let json = include_str!("../assets/trenchline/models/item/m1911.json");
        for name in ["m1911/body", "m1911/bolt", "m1911/magazine"] {
            assert!(json.contains(name) && part(name).is_some(), "{name}");
        }
        assert!(json.contains("\"loader\": \"trenchline:mesh\""));
    }
}
