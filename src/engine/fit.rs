//! Attachments: which slot each takes, and what a gun becomes with them fitted.

use super::spec::{GunSpec, Overlay};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    Sight,
    Muzzle,
    Barrel,
    Magazine,
    Under,
    Stock,
    /// How the wood and steel look. It changes nothing else.
    Finish,
}

impl Slot {
    pub const ALL: [Slot; 7] = [
        Slot::Sight,
        Slot::Muzzle,
        Slot::Barrel,
        Slot::Magazine,
        Slot::Under,
        Slot::Stock,
        Slot::Finish,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Slot::Sight => "sight",
            Slot::Muzzle => "muzzle",
            Slot::Barrel => "barrel",
            Slot::Magazine => "magazine",
            Slot::Under => "under",
            Slot::Stock => "stock",
            Slot::Finish => "finish",
        }
    }
}

/// `tools/generate.py` writes these from `weapons/attachments.json`. What has no unit multiplies
/// the gun's own number.
#[derive(Debug, Clone, PartialEq)]
pub struct Attachment {
    pub id: &'static str,
    pub slot: Slot,
    /// The guns it fits.
    pub fits: &'static [&'static str],
    pub zoom: Option<f64>,
    pub overlay: Overlay,
    /// The middle of a sight, above its foot.
    pub height: Option<f64>,
    pub magazine: Option<u32>,
    pub aim_seconds: f64,
    pub aim_spread: f64,
    pub recoil: f64,
    pub range: f64,
    pub reload: f64,
    pub quiet: bool,
    pub stab: f64,
    /// Fires rifle grenades.
    pub lobs: bool,
    /// Multiplies the spread from the hip.
    pub hip_spread: f64,
    pub hides_flash: bool,
    /// See `SpreadSpec::rest`.
    pub rest: f64,
    pub lamp: bool,
    /// See `GunSpec` for these four.
    pub bend: f64,
    pub peek: [f64; 2],
    pub night: bool,
    pub cuts: bool,
    /// The left hand holds it.
    pub held: bool,
}

/// How far below its mount the hand holds a grip.
const HELD_BELOW: f64 = 1.2;

impl Attachment {
    pub fn goes_on(&self, gun: &GunSpec) -> bool {
        self.fits.contains(&gun.id)
    }

    /// Where its model goes on the gun. `tools/generate.py` (`mount`) says the same.
    pub fn mount(&self, gun: &GunSpec) -> [f64; 3] {
        let g = &gun.geometry;
        match self.slot {
            Slot::Sight => [g.side, g.rail[0], g.rail[1]],
            Slot::Muzzle => g.muzzle,
            Slot::Barrel => [0.0, g.lug, g.muzzle[2]],
            Slot::Magazine => [0.0, g.well[0], g.well[1]],
            Slot::Under => [0.0, g.under[0], g.under[1]],
            Slot::Stock => [0.0, g.butt[0], g.butt[1]],
            Slot::Finish => [0.0; 3],
        }
    }
}

/// The gun with `parts` on it.
pub fn fitted<'a>(gun: &GunSpec, parts: impl IntoIterator<Item = &'a Attachment>) -> GunSpec {
    let mut spec = gun.clone();
    let slower = |ticks: i64, by: f64| (ticks as f64 * by).round() as i64;
    for a in parts {
        if let Some(zoom) = a.zoom {
            spec.aim_zoom = zoom;
            spec.overlay = a.overlay;
        }
        if let Some(height) = a.height {
            spec.sight_line = gun.geometry.rail[0] + height;
        }
        if let Some(rounds) = a.magazine {
            spec.magazine = rounds;
        }
        spec.aim_seconds *= a.aim_seconds;
        spec.spread.aim *= a.aim_spread;
        spec.recoil.pitch *= a.recoil;
        spec.recoil.yaw *= a.recoil;
        spec.range *= a.range;
        spec.falloff_start *= a.range;
        let r = &mut spec.reload;
        r.open_ticks = slower(r.open_ticks, a.reload);
        r.clip_ticks = slower(r.clip_ticks, a.reload);
        r.round_ticks = slower(r.round_ticks, a.reload);
        r.close_ticks = slower(r.close_ticks, a.reload);
        spec.quiet |= a.quiet;
        spec.stab = spec.stab.max(a.stab);
        spec.lobs |= a.lobs;
        spec.spread.hip *= a.hip_spread;
        spec.hides_flash |= a.hides_flash;
        spec.spread.rest = spec.spread.rest.min(a.rest);
        spec.lamp |= a.lamp;
        spec.bend += a.bend;
        spec.peek = std::array::from_fn(|i| spec.peek[i] + a.peek[i]);
        spec.night |= a.night;
        spec.cuts |= a.cuts;
        if a.held {
            let [y, z] = gun.geometry.under;
            spec.geometry.fore = [-0.1, y - HELD_BELOW, z];
        }
    }
    spec
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::attachments::ATTACHMENTS;
    use crate::weapons::{GUNS, LEE_ENFIELD};

    fn part(id: &str) -> &'static Attachment {
        ATTACHMENTS.iter().find(|a| a.id == id).unwrap()
    }

    #[test]
    fn a_bare_gun_is_unchanged() {
        assert_eq!(fitted(&LEE_ENFIELD, []), LEE_ENFIELD);
    }

    #[test]
    fn parts_change_only_what_they_should() {
        let gun = fitted(
            &LEE_ENFIELD,
            [part("sniper_scope"), part("trench_magazine")],
        );
        assert_eq!((gun.aim_zoom, gun.magazine), (5.0, 25));
        assert_eq!(gun.overlay, Overlay::Scope);
        assert!(gun.sight_line > LEE_ENFIELD.sight_line);
        assert!(gun.aim_seconds > LEE_ENFIELD.aim_seconds);
        assert!(gun.reload.clip_ticks > LEE_ENFIELD.reload.clip_ticks);
        assert_eq!(gun.damage, LEE_ENFIELD.damage);
        assert!(!gun.quiet);
    }

    #[test]
    fn every_part_fits_a_gun_that_exists() {
        for a in ATTACHMENTS {
            assert!(!a.fits.is_empty(), "{}", a.id);
            for id in a.fits {
                assert!(GUNS.iter().any(|g| g.id == *id), "{} on {id}", a.id);
            }
        }
    }

    /// A sight must be looked through above whatever else is on the gun.
    #[test]
    fn a_sight_is_not_below_the_gun() {
        for gun in GUNS {
            for a in ATTACHMENTS.iter().filter(|a| a.goes_on(gun)) {
                let line = fitted(gun, [a]).sight_line;
                assert!(line >= gun.sight_line - 0.2, "{} on {}", a.id, gun.id);
            }
        }
    }
}
