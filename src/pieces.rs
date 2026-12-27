//! Guns that stand on the ground and their shells, from weapons/artillery.json.
//! Written by tools/generate.py: do not edit.

use crate::engine::artillery::{Class, Load, Piece, Shell};
use crate::engine::cloud::Kind;

pub static PIECES: &[Piece] = &[
    Piece {
        id: "french_75",
        class: Class::Field,
        low: -6.0,
        high: 18.0,
        turn: 2.6,
        speed: 4.4,
        reload: 24,
        height: 0.9400000000000001,
        muzzle: 1.95,
    },
    Piece {
        id: "qf_18_pounder",
        class: Class::Field,
        low: -5.0,
        high: 16.0,
        turn: 2.4,
        speed: 4.6,
        reload: 34,
        height: 0.96,
        muzzle: 1.85,
    },
    Piece {
        id: "putilov_1902",
        class: Class::Field,
        low: -6.0,
        high: 17.0,
        turn: 2.0,
        speed: 4.9,
        reload: 42,
        height: 0.96,
        muzzle: 2.1,
    },
    Piece {
        id: "fk_96",
        class: Class::Field,
        low: -12.0,
        high: 15.0,
        turn: 3.4,
        speed: 4.3,
        reload: 32,
        height: 0.9199999999999999,
        muzzle: 1.45,
    },
    Piece {
        id: "skoda_m15",
        class: Class::Field,
        low: -9.0,
        high: 45.0,
        turn: 3.6,
        speed: 3.0,
        reload: 38,
        height: 0.74,
        muzzle: 1.0,
    },
    Piece {
        id: "infantry_37",
        class: Class::Small,
        low: -10.0,
        high: 16.0,
        turn: 5.0,
        speed: 4.4,
        reload: 14,
        height: 0.5599999999999999,
        muzzle: 1.15,
    },
    Piece {
        id: "stokes_mortar",
        class: Class::Mortar,
        low: 45.0,
        high: 82.0,
        turn: 4.0,
        speed: 2.1,
        reload: 12,
        height: 0.09,
        muzzle: 1.35,
    },
    Piece {
        id: "minenwerfer",
        class: Class::Mortar,
        low: 45.0,
        high: 78.0,
        turn: 3.0,
        speed: 2.5,
        reload: 30,
        height: 0.45999999999999996,
        muzzle: 0.86,
    },
    Piece {
        id: "big_bertha",
        class: Class::Heavy,
        low: 40.0,
        high: 70.0,
        turn: 0.6,
        speed: 3.3,
        reload: 160,
        height: 1.4,
        muzzle: 2.4,
    },
];

pub static SHELLS: &[Shell] = &[
    Shell {
        id: "small_shell_he",
        class: Class::Small,
        load: Load::Blast {
            damage: 22.0,
            radius: 3.5,
        },
    },
    Shell {
        id: "field_shell_he",
        class: Class::Field,
        load: Load::Blast {
            damage: 40.0,
            radius: 7.0,
        },
    },
    Shell {
        id: "field_shell_shrapnel",
        class: Class::Field,
        load: Load::Shrapnel {
            damage: 20.0,
            reach: 16.0,
        },
    },
    Shell {
        id: "field_shell_smoke",
        class: Class::Field,
        load: Load::Cloud(Kind::Smoke),
    },
    Shell {
        id: "field_shell_gas",
        class: Class::Field,
        load: Load::Cloud(Kind::Chlorine),
    },
    Shell {
        id: "mortar_bomb_he",
        class: Class::Mortar,
        load: Load::Blast {
            damage: 32.0,
            radius: 6.0,
        },
    },
    Shell {
        id: "mortar_bomb_smoke",
        class: Class::Mortar,
        load: Load::Cloud(Kind::Smoke),
    },
    Shell {
        id: "mortar_bomb_gas",
        class: Class::Mortar,
        load: Load::Cloud(Kind::Phosgene),
    },
    Shell {
        id: "heavy_shell_he",
        class: Class::Heavy,
        load: Load::Blast {
            damage: 110.0,
            radius: 14.0,
        },
    },
    Shell {
        id: "heavy_shell_gas",
        class: Class::Heavy,
        load: Load::Cloud(Kind::Mustard),
    },
];
