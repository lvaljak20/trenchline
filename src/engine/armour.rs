//! How much steel what is fired goes through, in millimetres.

use super::artillery::Load as Fill;
use super::ballistics;
use super::load::Load;
use super::spec::GunSpec;

/// Shell splinters and the balls of shrapnel and canister.
pub const SPLINTER: f64 = 3.0;
/// A shell that bursts on the plate itself.
const BURSTS: f64 = 15.0;
/// A solid shell of a field gun.
const SOLID: f64 = 60.0;

/// A bullet of this gun after so many blocks. It loses this as it loses damage.
pub fn bullet(gun: &GunSpec, distance: f64) -> f64 {
    let new = if gun.heavy {
        match gun.id {
            "ptrd_41" => 35.0,
            "lahti_l39" => 32.0,
            "boys" => 28.0,
            _ => 25.0,
        }
    } else {
        let plain = match gun.category {
            "pistol" | "submachine_gun" | "shotgun" => 2.0,
            "assault_rifle" => 5.0,
            _ => 7.0,
        };
        if gun.load == Load::Piercing {
            plain * 2.0
        } else {
            plain
        }
    };
    new * ballistics::damage(gun, distance, false) / gun.damage.max(f64::EPSILON)
}

/// A shaped charge does the same at any distance.
pub fn charge(launcher: &str) -> f64 {
    match launcher {
        "panzerfaust" => 140.0,
        "bazooka" => 80.0,
        _ => 75.0,
    }
}

/// A shell that hits: what it does by that alone, and the steel it goes through. What its burst does
/// comes on top. `power` is the gun's.
pub fn shell(load: Fill, power: f64) -> (f64, f64) {
    match load {
        Fill::Pierce { damage, .. } => (damage * power, SOLID * power),
        Fill::Blast { damage, .. } => (damage * power, BURSTS),
        _ => (8.0, SPLINTER),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::weapons::GUNS;

    /// The plate of a Rolls-Royce Armoured Car.
    const PLATE: f64 = 8.0;

    fn gun(id: &str) -> GunSpec {
        let all = GUNS.iter().find(|g| g.id == id);
        (*all.unwrap_or_else(|| panic!("no {id}"))).clone()
    }

    #[test]
    fn only_what_is_made_for_it_goes_through_an_armoured_car() {
        for g in GUNS.iter() {
            if matches!(g.category, "launcher" | "flamethrower") {
                continue;
            }
            assert_eq!(bullet(g, 0.0) > PLATE, g.heavy, "{}", g.id);
        }
        let mut rifle = gun("lee_enfield");
        rifle.load = Load::Piercing;
        assert!(bullet(&rifle, 20.0) > PLATE);
        let mut pistol = gun("luger_p08");
        pistol.load = Load::Piercing;
        assert!(bullet(&pistol, 0.0) < PLATE);
    }

    #[test]
    fn far_off_a_bullet_goes_through_less() {
        let g = gun("lee_enfield");
        assert!((bullet(&g, 0.0) - 7.0).abs() < 1e-9);
        assert!(bullet(&g, g.range) < bullet(&g, 0.0));
    }

    #[test]
    fn shells_and_charges_beat_bullets() {
        let most = GUNS.iter().map(|g| bullet(g, 0.0)).fold(0.0, f64::max);
        let solid = Fill::Pierce {
            damage: 60.0,
            blocks: 3.0,
        };
        assert!(shell(solid, 1.0).1 > most);
        for id in ["bazooka", "piat", "panzerfaust"] {
            assert!(charge(gun(id).id) > shell(solid, 1.0).1);
        }
        let burst = Fill::Blast {
            damage: 40.0,
            radius: 7.0,
        };
        assert!(shell(burst, 1.0).1 > PLATE);
    }
}
