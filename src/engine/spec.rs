//! What makes one gun different from another. `tools/generate.py` writes the values from
//! `weapons/*.json` into `src/weapons.rs`.

#[derive(Debug, Clone, PartialEq)]
pub struct GunSpec {
    /// The item's path: `lee_enfield` for `trenchline:lee_enfield`.
    pub id: &'static str,
    /// Its key in `weapons/categories.json`, which its name in the tooltip goes by.
    pub category: &'static str,
    /// The path of the item it fires.
    pub ammo: &'static str,
    pub magazine: u32,
    /// Half hearts to the body, before armour.
    pub damage: f64,
    pub headshot_multiplier: f64,
    /// Blocks a bullet is followed. The ranges come from the gun's category.
    pub range: f64,
    /// Damage is whole up to here, then falls evenly to `falloff_end_multiplier` at `range`.
    pub falloff_start: f64,
    pub falloff_end_multiplier: f64,
    /// From one shot to the next.
    pub bolt_ticks: i64,
    /// From taking the gun in hand to the first shot.
    pub draw_ticks: i64,
    pub reload: ReloadSpec,
    pub spread: SpreadSpec,
    pub recoil: RecoilSpec,
    pub aim_seconds: f64,
    pub aim_zoom: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ReloadSpec {
    pub open_ticks: i64,
    /// Rounds in one stripper clip.
    pub clip_rounds: u32,
    pub clip_ticks: i64,
    /// One loose round, when a whole clip does not fit or the player has too few.
    pub round_ticks: i64,
    pub close_ticks: i64,
}

/// Degrees from the line of sight.
#[derive(Debug, Clone, PartialEq)]
pub struct SpreadSpec {
    pub hip: f64,
    pub aim: f64,
    pub moving: f64,
    pub airborne: f64,
    pub crouch_multiplier: f64,
}

/// Degrees the view is kicked.
#[derive(Debug, Clone, PartialEq)]
pub struct RecoilSpec {
    pub pitch: f64,
    pub yaw: f64,
    pub aim_multiplier: f64,
    /// The part of the kick that settles back by itself, 0 to 1.
    pub recovery: f64,
}

#[cfg(test)]
mod tests {
    use crate::weapons::GUNS;

    #[test]
    fn every_gun_weakens_with_distance_before_its_bullet_ends() {
        for gun in GUNS {
            let id = gun.id;
            assert!(0.0 < gun.falloff_start, "{id}");
            assert!(gun.falloff_start < gun.range, "{id}");
            assert!((0.0..=1.0).contains(&gun.falloff_end_multiplier), "{id}");
        }
    }
}
