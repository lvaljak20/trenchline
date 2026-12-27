//! The grenades' numbers, from weapons/grenades.json.
//! Written by tools/generate.py: do not edit.

use crate::engine::cloud::Kind;
use crate::engine::thrown::{Effect, Grenade};

pub static GRENADES: &[Grenade] = &[
    Grenade {
        id: "mills_bomb",
        effect: Effect::Blast {
            damage: 26.0,
            radius: 7.0,
        },
        fuse: 80,
        impact: false,
        speed: 1.1,
    },
    Grenade {
        id: "f1_grenade",
        effect: Effect::Blast {
            damage: 24.0,
            radius: 7.0,
        },
        fuse: 80,
        impact: false,
        speed: 1.15,
    },
    Grenade {
        id: "stick_grenade",
        effect: Effect::Blast {
            damage: 22.0,
            radius: 5.0,
        },
        fuse: 90,
        impact: false,
        speed: 1.4,
    },
    Grenade {
        id: "egg_grenade",
        effect: Effect::Blast {
            damage: 16.0,
            radius: 4.5,
        },
        fuse: 80,
        impact: false,
        speed: 1.3,
    },
    Grenade {
        id: "no69_grenade",
        effect: Effect::Blast {
            damage: 16.0,
            radius: 4.5,
        },
        fuse: 200,
        impact: true,
        speed: 1.2,
    },
    Grenade {
        id: "bundled_charge",
        effect: Effect::Blast {
            damage: 50.0,
            radius: 10.0,
        },
        fuse: 100,
        impact: false,
        speed: 0.75,
    },
    Grenade {
        id: "smoke_grenade",
        effect: Effect::Cloud(Kind::Smoke),
        fuse: 40,
        impact: false,
        speed: 1.15,
    },
    Grenade {
        id: "incendiary_grenade",
        effect: Effect::Cloud(Kind::Fire),
        fuse: 200,
        impact: true,
        speed: 1.05,
    },
    Grenade {
        id: "tear_gas_grenade",
        effect: Effect::Cloud(Kind::Tear),
        fuse: 50,
        impact: false,
        speed: 1.15,
    },
    Grenade {
        id: "chlorine_grenade",
        effect: Effect::Cloud(Kind::Chlorine),
        fuse: 50,
        impact: false,
        speed: 1.15,
    },
    Grenade {
        id: "phosgene_grenade",
        effect: Effect::Cloud(Kind::Phosgene),
        fuse: 50,
        impact: false,
        speed: 1.15,
    },
    Grenade {
        id: "mustard_gas_grenade",
        effect: Effect::Cloud(Kind::Mustard),
        fuse: 50,
        impact: false,
        speed: 1.15,
    },
];

/// The items that a line under their name explains.
pub static NOTED: &[&str] = &[
    "mills_bomb",
    "f1_grenade",
    "stick_grenade",
    "egg_grenade",
    "no69_grenade",
    "bundled_charge",
    "smoke_grenade",
    "incendiary_grenade",
    "tear_gas_grenade",
    "chlorine_grenade",
    "phosgene_grenade",
    "mustard_gas_grenade",
    "flare_pistol",
    "white_flare",
    "red_flare",
    "green_flare",
    "gas_mask",
    "ghillie_woodland_hood",
    "ghillie_woodland_smock",
    "ghillie_woodland_trousers",
    "ghillie_desert_hood",
    "ghillie_desert_smock",
    "ghillie_desert_trousers",
    "ghillie_snow_hood",
    "ghillie_snow_smock",
    "ghillie_snow_trousers",
    "ghillie_autumn_hood",
    "ghillie_autumn_smock",
    "ghillie_autumn_trousers",
    "ghillie_jungle_hood",
    "ghillie_jungle_smock",
    "ghillie_jungle_trousers",
];
