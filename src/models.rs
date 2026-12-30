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

/// Unpacked when they are first asked for. The game bakes items in a copy of the mod of its own, and
/// all the meshes at once take longer there than it lets a call run.
type Faces = LazyLock<Vec<Face>, Box<dyn FnOnce() -> Vec<Face> + Send>>;

pub struct Part {
    pub name: String,
    pub faces: Faces,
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

/// How the names begin of a model's parts that are dyed.
pub const DYE: &str = "dye_";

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
fn read(bytes: &'static [u8]) -> Option<Vec<Model>> {
    let mut bytes = Bytes(bytes);
    let models = bytes.u16()?;
    (0..models)
        .map(|_| {
            let name = bytes.name()?;
            let parts = bytes.take::<1>()?[0];
            let parts = (0..parts).map(|_| {
                let name = bytes.name()?;
                let faces = bytes.u16()?;
                let faces = bytes.split(usize::from(faces) * FACE)?;
                Some(Part {
                    name,
                    faces: unpacked(faces),
                })
            });
            let parts = parts.collect::<Option<_>>()?;
            Some(Model { name, parts })
        })
        .collect()
}

/// The bytes of a face: four corners of five numbers.
const FACE: usize = 4 * 5 * 2;

fn unpacked(faces: &'static [u8]) -> Faces {
    LazyLock::new(Box::new(move || {
        let mut bytes = Bytes(faces);
        std::iter::from_fn(|| bytes.face()).collect()
    }))
}

struct Bytes(&'static [u8]);

impl Bytes {
    fn split(&mut self, long: usize) -> Option<&'static [u8]> {
        let (head, rest) = self.0.split_at_checked(long)?;
        self.0 = rest;
        Some(head)
    }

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
        let name = self.split(long)?;
        String::from_utf8(name.to_vec()).ok()
    }

    fn face(&mut self) -> Option<Face> {
        let mut face = Face {
            corners: [[0.0; 3]; 4],
            uv: [[0.0; 2]; 4],
        };
        for i in 0..4 {
            for v in &mut face.corners[i] {
                *v = f32::from(i16::from_le_bytes(self.take()?)) / 400.0;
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

/// Which square a face lies in, of a sheet cut into so many across and down, and its corners' places
/// in that square. `save_tiles` in `tools/generate.py` numbers the squares alike.
fn square(uv: [[f32; 2]; 4], squares: [f32; 2]) -> (u32, [[f32; 2]; 4]) {
    let at: [f32; 2] = std::array::from_fn(|i| {
        let middle = uv.iter().map(|c| c[i]).sum::<f32>() / 4.0;
        (middle * squares[i]).floor()
    });
    let within = |c: [f32; 2]| std::array::from_fn(|i| (c[i] * squares[i] - at[i]).clamp(0.0, 1.0));
    ((at[1] * squares[0] + at[0]) as u32, uv.map(within))
}

/// The quads of an item's model: the parts its `mesh` names, moved by its `at`. Its sheet is cut into
/// `squares`, each a texture named by its number.
pub fn quads(config: &Tag) -> Vec<ModelLoaderQuad> {
    let Tag::Compound(config) = config else {
        return Vec::new();
    };
    let (Some(Tag::List(names)), Some(Tag::List(at)), Some(Tag::List(cut))) = (
        config.get(&"mesh".into()),
        config.get(&"at".into()),
        config.get(&"squares".into()),
    ) else {
        return Vec::new();
    };
    let mut squares = [1.0; 2];
    for (squares, cut) in squares.iter_mut().zip(cut.iter()) {
        *squares = number(cut);
    }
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
        .flat_map(|p| {
            // The game colours the cloth of what can be dyed.
            let tint = if p.name.starts_with(DYE) { 0 } else { -1 };
            p.faces.iter().map(move |f| (f, tint))
        })
        .map(|(f, tint)| {
            let (square, uvs) = square(f.uv, squares);
            ModelLoaderQuad {
                positions: f.corners.map(place),
                uvs,
                texture: square.to_string(),
                cull: None,
                tint_index: tint,
                shade: false,
            }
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
        let bytes: &'static [u8] = include_bytes!("meshes.bin");
        // No face is lost on the way, and none is made up.
        for part in ALL.iter().flat_map(|m| &m.parts) {
            assert!(!part.faces.is_empty(), "{}", part.name);
        }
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
            let link = gun.geometry.toggle.is_some() || gun.geometry.lever.is_some();
            assert_eq!(has("link"), link, "{}", gun.id);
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

    #[test]
    fn every_grenade_has_its_model() {
        for g in GRENADES {
            assert!(part(&format!("{GEAR}{}/all", g.id)).is_some(), "{}", g.id);
        }
    }

    #[test]
    fn a_face_is_found_in_its_square() {
        // The second across and the third down, of 8 by 4. What sticks out of it is cut off.
        let uv = [[0.125, 0.5], [0.26, 0.5], [0.26, 0.625], [0.125, 0.625]];
        let (n, uv) = square(uv, [8.0, 4.0]);
        assert_eq!(n, 17);
        assert_eq!(uv, [[0.0, 0.0], [1.0, 0.0], [1.0, 0.5], [0.0, 0.5]]);
        // A whole sheet is one square.
        assert_eq!(square([[0.5; 2]; 4], [1.0; 2]), (0, [[0.5; 2]; 4]));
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
