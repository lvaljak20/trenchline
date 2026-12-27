//! Hands our models to the game, which keeps them. The game stops a mod whose call takes a tenth of
//! a second, and all the models at once take longer: each tick hands over a few, from the title
//! screen on.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{LazyLock, OnceLock};

use mod_api::ClientHost;

use super::{guns, hand, worn};
use crate::models::{ALL, GEAR, KIT, Model, PLACED, WORN};

/// Faces to hand over in a tick, give or take a model.
const FACES: usize = 400;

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

/// The models to hand over from `next` on, in one tick.
fn batch(next: usize) -> &'static [Model] {
    let rest = ALL.get(next..).unwrap_or_default();
    let mut faces = 0;
    let long = rest.iter().take_while(|m| {
        let before = faces;
        // The game itself draws what is only thrown.
        if kind(m).0 != GEAR {
            faces += m.parts.iter().map(|p| p.faces.len()).sum::<usize>();
        }
        before == 0 || faces <= FACES
    });
    &rest[..long.count()]
}

/// Once a tick.
pub fn tick(host: &mut dyn ClientHost) {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let models = batch(NEXT.load(Ordering::Relaxed));
    NEXT.fetch_add(models.len(), Ordering::Relaxed);
    for m in models {
        match kind(m) {
            (GEAR, _) => {}
            (WORN | KIT, id) => worn::KEPT.set(id, worn::keep(host, m)),
            (PLACED, id) => guns::KEPT.set(id, guns::keep(host, m)),
            (_, id) => hand::KEPT.set(id, hand::keep(host, m)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_model_is_handed_over_a_few_at_a_time() {
        let faces = |m: &Model| m.parts.iter().map(|p| p.faces.len()).sum::<usize>();
        let (mut next, mut ticks) = (0, 0);
        while next < ALL.len() {
            let models = batch(next);
            let kept: Vec<_> = models.iter().filter(|m| kind(m).0 != GEAR).collect();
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
