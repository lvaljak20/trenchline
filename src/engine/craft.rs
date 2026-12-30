//! What the Weapon Station makes and what it costs.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cost {
    /// Any of these will do, mixed or not.
    pub items: &'static [&'static str],
    /// The name of a group of items: `planks` for any planks.
    pub group: Option<&'static str>,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recipe {
    /// The path of the item made: `lee_enfield` for `trenchline:lee_enfield`.
    pub result: &'static str,
    pub count: u32,
    /// Its place in `TABS`.
    pub tab: usize,
    pub cost: &'static [Cost],
}

/// How many times a recipe can be made, up to `most`, with `have` of each of its costs.
pub fn times(cost: &[Cost], have: &[u32], most: u32) -> u32 {
    let each = cost.iter().zip(have).map(|(c, have)| have / c.count.max(1));
    each.fold(most, u32::min)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::attachments::ATTACHMENTS;
    use crate::grenades::NOTED;
    use crate::recipes::{RECIPES, TABS};
    use crate::weapons::GUNS;

    #[test]
    fn the_scarcest_ingredient_decides() {
        let cost = [("a", 2), ("b", 1)].map(|(_, count)| Cost {
            items: &[],
            group: None,
            count,
        });
        assert_eq!(times(&cost, &[9, 9], 64), 4);
        assert_eq!(times(&cost, &[9, 0], 64), 0);
        assert_eq!(times(&cost, &[9, 9], 1), 1);
    }

    /// Everything can be made, from vanilla items only, and no item counts for two costs.
    #[test]
    fn everything_has_a_vanilla_recipe() {
        let made = |id: &str| RECIPES.iter().filter(|r| r.result == id).count();
        for gun in GUNS {
            assert_eq!(made(gun.id), 1, "{}", gun.id);
            assert_eq!(made(gun.ammo), 1, "{}", gun.ammo);
        }
        // Saltpetre is grown, not made.
        // Uniforms are sewn (`engine::sewing`), and the old ones of the countries no longer made.
        let sewn = |id: &str| id.starts_with("uniform_") && id != "uniform_stand";
        let old = |id: &str| id.ends_with("_horse_armor");
        // Rubble is what blasts leave.
        let rubble = |id: &str| id.ends_with("_rubble");
        // The stew is cooked.
        let cooked = |id: &str| id == "trench_stew";
        let left = |id: &str| id == "saltpetre" || cooked(id) || rubble(id) || sewn(id) || old(id);
        for id in NOTED.iter().filter(|id| !left(id)) {
            // Blocks of the field are made at a crafting table.
            let by_hand = format!("data/trenchline/recipe/{id}.json");
            let by_hand = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(by_hand);
            assert_eq!(made(id) + usize::from(by_hand.exists()), 1, "{id}");
        }
        for a in ATTACHMENTS {
            assert_eq!(made(a.id), 1, "{}", a.id);
        }
        for r in RECIPES {
            assert!(r.tab < TABS.len() && r.count > 0 && !r.cost.is_empty());
            let mut items: Vec<_> = r.cost.iter().flat_map(|c| c.items).collect();
            assert!(items.iter().all(|i| i.starts_with("minecraft:")));
            assert!(r.cost.iter().all(|c| c.count > 0 && !c.items.is_empty()));
            let all = items.len();
            items.sort();
            items.dedup();
            assert_eq!(items.len(), all, "{}", r.result);
        }
    }
}
