//! The Field Manual: a book that tells how the mod works and how each thing is made. What is in it
//! comes from tools/manual.py and from the recipes themselves, so it cannot say what is not so.

use std::sync::OnceLock;

use mod_api::{HostSide, InteractionResult, ItemKey, ItemPart, Registrar, UseItemEvent};

use crate::pages::{CHAPTERS, GRIDS, PARTS};
use crate::recipes::{RECIPES, TABS};
use crate::{ID, client};

pub struct Chapter {
    pub id: &'static str,
    /// The whole id of the item that stands for it.
    pub icon: &'static str,
    pub pages: &'static [Page],
}

pub struct Page {
    pub id: &'static str,
    pub items: &'static [&'static str],
}

/// A recipe of the crafting table.
pub struct Grid {
    pub result: &'static str,
    pub count: u32,
    /// Its place in `PARTS`.
    pub part: usize,
    /// What lies where, row by row: any of these will do.
    pub cells: [&'static [&'static str]; 9],
}

/// What something is made of.
pub enum Way {
    /// At the Weapon Station: any of the items, how many, and the name of the group they are.
    Station(Vec<(Vec<ItemKey>, u32, Option<&'static str>)>),
    Grid([Vec<ItemKey>; 9]),
}

/// One thing in the chapter of recipes.
pub struct Made {
    pub item: ItemKey,
    /// Its path where it is ours, for the line that explains it.
    pub path: Option<&'static str>,
    pub count: u32,
    /// Its place in `kinds`.
    pub kind: usize,
    pub way: Way,
}

/// A chapter's icon and the things on each of its pages.
pub struct Pictures {
    pub icon: ItemKey,
    pub pages: Vec<Vec<ItemKey>>,
}

pub struct Book {
    pub made: Vec<Made>,
    pub chapters: Vec<Pictures>,
    /// What stands for the recipes.
    pub table: ItemKey,
}

static BOOK: OnceLock<Book> = OnceLock::new();

pub fn book() -> Option<&'static Book> {
    BOOK.get()
}

/// The kinds of recipes: the parts of the crafting table, then the station's tabs. Each has the
/// name of its words.
pub fn kinds() -> impl Iterator<Item = (usize, &'static str, &'static str)> {
    let parts = PARTS.iter().map(|p| ("part", *p));
    let tabs = TABS.iter().map(|t| ("tab", *t));
    let all = parts.chain(tabs).enumerate();
    all.map(|(n, (kind, id))| (n, kind, id))
}

impl Book {
    /// Where the recipe for this is, if there is one.
    pub fn recipe(&self, item: ItemKey) -> Option<usize> {
        self.made.iter().position(|m| m.item == item)
    }
}

struct Manual;

#[mod_api::horizon_part]
impl ItemPart for Manual {
    fn use_item(&self, host: HostSide, _: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        if let HostSide::Client(_) = host {
            client::manual::ask_open();
        }
        Some(InteractionResult::Success)
    }
}

pub fn register(r: &mut dyn Registrar) {
    let by_hand = GRIDS.iter().map(|g| Made {
        item: r.item_key(g.result),
        path: g.result.strip_prefix("trenchline:"),
        count: g.count,
        kind: g.part,
        way: Way::Grid(g.cells.map(|c| c.iter().map(|i| r.item_key(i)).collect())),
    });
    let mut made: Vec<_> = by_hand.collect();
    made.extend(RECIPES.iter().map(|m| {
        let cost = m.cost.iter().map(|c| {
            let items = c.items.iter().map(|i| r.item_key(i)).collect();
            (items, c.count, c.group)
        });
        Made {
            way: Way::Station(cost.collect()),
            item: r.item_key(&format!("{ID}:{}", m.result)),
            path: Some(m.result),
            count: m.count,
            kind: PARTS.len() + m.tab,
        }
    }));
    let chapters = CHAPTERS.iter().map(|c| Pictures {
        icon: r.item_key(c.icon),
        pages: { c.pages.iter() }
            .map(|p| p.items.iter().map(|i| r.item_key(i)).collect())
            .collect(),
    });
    let chapters = chapters.collect();
    let _ = BOOK.set(Book {
        made,
        chapters,
        table: r.item_key("minecraft:crafting_table"),
    });
    let manual = r.item_key(&format!("{ID}:field_manual"));
    r.item_part(manual, Manual);
}

#[cfg(test)]
mod tests {
    use super::*;

    const LANG: &str = include_str!("../assets/trenchline/lang/en_us.json");

    #[test]
    fn every_page_has_words() {
        for c in CHAPTERS {
            assert!(!c.pages.is_empty());
            for p in c.pages {
                let key = format!("\"manual.trenchline.{}.{}.text\"", c.id, p.id);
                assert!(LANG.contains(&key), "{key}");
            }
        }
        for (_, kind, id) in kinds() {
            assert!(
                LANG.contains(&format!("\"{kind}.trenchline.{id}\"")),
                "{id}"
            );
        }
    }

    /// What the crafting table makes of the mod is all in the book, and nothing else is.
    #[test]
    fn every_crafting_recipe_is_in_the_book() {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/data/trenchline/recipe");
        let files = std::fs::read_dir(folder).unwrap();
        let texts = files.map(|f| std::fs::read_to_string(f.unwrap().path()).unwrap());
        let all = texts.filter(|t| t.contains("\"minecraft:crafting_shape"));
        assert_eq!(all.count(), GRIDS.len());
        for g in GRIDS {
            assert!(g.part < PARTS.len() && g.count > 0, "{}", g.result);
            assert!(g.cells.iter().any(|c| !c.is_empty()), "{}", g.result);
        }
    }
}
