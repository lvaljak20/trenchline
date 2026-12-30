//! Hands our models to the game, which keeps them. The game stops a mod whose call takes a tenth of
//! a second, and all the models at once take longer: each tick hands over a few, from the title
//! screen on.
//!
//! It keeps only so many for a mod. Guns, what is fitted to them, what they throw out and the guns
//! that stand on the ground are handed over when they are first drawn, and given back when others
//! need the place.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, OnceLock};

use mod_api::{ClientHost, Identifier};

use super::{guns, hand, worn};
use crate::models::{ALL, GEAR, KIT, Model, PLACED, WORN};

/// Faces to hand over in a tick, give or take a model.
const FACES: usize = 400;
/// The milliseconds after which no more of them are begun in a tick.
const PATIENCE: u64 = 3;
/// The most of these to be kept at once.
pub const IN_HAND: usize = 44;
/// Ticks since a model was last drawn before it may go.
const IDLE: u64 = 40;

/// A model that is only kept while it is seen.
#[derive(Clone)]
enum Kept {
    Hand(hand::Shape),
    Placed(Arc<guns::Parts>),
}

/// The models that are.
#[derive(Default)]
struct Held {
    now: u64,
    /// When each was last drawn.
    seen: HashMap<String, u64>,
    /// None is for one the game would not take.
    kept: HashMap<String, Option<Kept>>,
}

static HELD: LazyLock<Mutex<Held>> = LazyLock::new(Mutex::default);

fn in_hand() -> MutexGuard<'static, Held> {
    HELD.lock().unwrap_or_else(|e| e.into_inner())
}

/// A model for the hand, or None until the game has it.
pub fn held(name: &str) -> Option<hand::Shape> {
    match ask(name)? {
        Kept::Hand(shape) => Some(shape),
        Kept::Placed(_) => None,
    }
}

/// A gun that stands on the ground, or None until the game has it.
pub fn placed(id: &str) -> Option<Arc<guns::Parts>> {
    match ask(&format!("{PLACED}{id}"))? {
        Kept::Placed(parts) => Some(parts),
        Kept::Hand(_) => None,
    }
}

fn ask(name: &str) -> Option<Kept> {
    let mut held = in_hand();
    let now = held.now;
    if let Some(seen) = held.seen.get_mut(name) {
        *seen = now;
    } else {
        held.seen.insert(name.into(), now);
    }
    held.kept.get(name).cloned().flatten()
}

impl Held {
    /// The next model to hand over, and those to give back for it.
    fn next(&self) -> Option<(String, Vec<String>)> {
        let asked = |name: &&String| !self.kept.contains_key(*name);
        let name = self.seen.keys().filter(asked).min()?.clone();
        let idle = |name: &&String| {
            let seen = self.seen.get(*name).copied().unwrap_or(0);
            seen + IDLE < self.now
        };
        let mut old: Vec<_> = self.kept.keys().filter(idle).cloned().collect();
        old.sort_by_key(|name| self.seen.get(name).copied());
        old.truncate((self.kept.len() + 1).saturating_sub(IN_HAND));
        (self.kept.len() - old.len() < IN_HAND).then_some((name, old))
    }

    fn forget(&mut self, name: &str) {
        self.kept.remove(name);
        self.seen.remove(name);
    }
}

/// Hands over what was asked for: a few in a tick.
fn serve(host: &mut dyn ClientHost) {
    in_hand().now += 1;
    let mut faces = 0;
    let began = host.millis();
    while faces < FACES && host.millis().saturating_sub(began) < PATIENCE {
        let Some((name, old)) = in_hand().next() else {
            return;
        };
        for name in old {
            if let Ok(id) = Identifier::parse(&format!("{}:{name}", crate::ID)) {
                let _ = host.free_model(&id);
            }
            in_hand().forget(&name);
        }
        let model = ALL.iter().find(|m| m.name == name);
        faces += model.map_or(0, |m| m.parts.iter().map(|p| p.faces.len()).sum());
        let shape = model.and_then(|m| match kind(m).0 {
            PLACED => Some(Kept::Placed(Arc::new(guns::keep(host, m)?))),
            _ => Some(Kept::Hand(hand::keep(host, m)?)),
        });
        if shape.is_none() {
            eprintln!("trenchline: the model of {name} will not be seen");
        }
        in_hand().kept.insert(name, shape);
    }
}

/// What is known of each model once the game keeps it, by its name without `worn_` and the like.
pub struct Shapes<T: 'static>(LazyLock<HashMap<&'static str, OnceLock<T>>>);

impl<T> Shapes<T> {
    pub const fn new() -> Self {
        Self(LazyLock::new(|| {
            let names = ALL.iter().map(|m| kind(m).1);
            names.map(|name| (name, OnceLock::new())).collect()
        }))
    }

    pub fn get(&self, name: &str) -> Option<&T> {
        self.0.get(name)?.get()
    }

    fn set(&self, name: &str, shape: Option<T>) {
        match (self.0.get(name), shape) {
            (Some(place), Some(shape)) => _ = place.set(shape),
            _ => eprintln!("trenchline: the model of {name} will not be seen"),
        }
    }
}

/// How a model's name begins, and the rest of it.
fn kind(m: &'static Model) -> (&'static str, &'static str) {
    [GEAR, WORN, PLACED, KIT]
        .into_iter()
        .find_map(|k| Some((k, m.name.strip_prefix(k)?)))
        .unwrap_or(("", &m.name))
}

/// Whether the game is to keep it from the start.
pub fn always(m: &'static Model) -> bool {
    // The game itself draws what is only thrown.
    !matches!(kind(m).0, GEAR | PLACED | "")
}

/// The models to hand over from `next` on, in one tick.
fn batch(next: usize) -> &'static [Model] {
    let rest = ALL.get(next..).unwrap_or_default();
    let mut faces = 0;
    let long = rest.iter().take_while(|m| {
        let before = faces;
        if always(m) {
            faces += m.parts.iter().map(|p| p.faces.len()).sum::<usize>();
        }
        before == 0 || faces <= FACES
    });
    &rest[..long.count()]
}

/// Once a tick.
pub fn tick(host: &mut dyn ClientHost) {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    serve(host);
    let models = batch(NEXT.load(Ordering::Relaxed));
    NEXT.fetch_add(models.len(), Ordering::Relaxed);
    for m in models {
        if let (WORN | KIT, id) = kind(m) {
            worn::KEPT.set(id, worn::keep(host, m));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::{KEPT_MODEL_MAX_POLYGONS, KEPT_MODEL_MOD_MODELS, KEPT_MODEL_MOD_POLYGONS};

    /// The game keeps so many for a mod. The arms are four.
    #[test]
    fn the_game_can_keep_them_all() {
        let faces = |m: &Model| m.parts.iter().map(|p| p.faces.len()).sum::<usize>();
        assert!(
            ALL.iter()
                .all(|m| faces(m) <= KEPT_MODEL_MAX_POLYGONS as usize)
        );
        let from_start = || ALL.iter().filter(|m| always(m));
        let models = from_start().count();
        let most = KEPT_MODEL_MOD_MODELS as usize;
        assert!(models + IN_HAND + 4 <= most, "{models}");
        let mut hand: Vec<_> = ALL
            .iter()
            .filter(|m| matches!(kind(m).0, PLACED | ""))
            .map(faces)
            .collect();
        hand.sort_unstable();
        let all =
            from_start().map(faces).sum::<usize>() + hand.iter().rev().take(IN_HAND).sum::<usize>();
        assert!(all < KEPT_MODEL_MOD_POLYGONS as usize - 1000, "{all}");
    }

    #[test]
    fn what_was_not_seen_for_longest_makes_room() {
        let mut held = Held {
            now: 1000,
            ..Held::default()
        };
        for i in 0..IN_HAND as u64 {
            held.kept.insert(format!("gun{i}"), None);
            held.seen.insert(format!("gun{i}"), 100 + i);
        }
        assert!(held.next().is_none());
        held.seen.insert("new".into(), 1000);
        assert_eq!(held.next(), Some(("new".into(), vec!["gun0".into()])));
        // Nothing goes that is still being drawn.
        held.seen.values_mut().for_each(|seen| *seen = 1000);
        assert!(held.next().is_none());
    }

    #[test]
    fn every_model_is_handed_over_a_few_at_a_time() {
        let faces = |m: &Model| m.parts.iter().map(|p| p.faces.len()).sum::<usize>();
        let (mut next, mut ticks) = (0, 0);
        while next < ALL.len() {
            let models = batch(next);
            let kept: Vec<_> = models.iter().filter(|m| always(m)).collect();
            assert!(!models.is_empty());
            let all: usize = kept.iter().map(|m| faces(m)).sum();
            assert!(kept.len() == 1 || all <= FACES, "{all}");
            // Even the largest model alone is far from what a call may take.
            assert!(all < 2000, "{all}");
            next += models.len();
            ticks += 1;
        }
        assert!(batch(next).is_empty());
        assert!(ticks < 200, "{ticks}");
    }
}
