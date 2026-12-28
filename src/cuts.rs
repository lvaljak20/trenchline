//! The cuts, colours and outfits of the uniform a player puts together, from tools/cuts.py.
//! Written by tools/generate.py: do not edit.

use crate::engine::sewing::{Colour, Cut, Outfit};

pub static WOOL: &[&str] = &[
    "minecraft:white_wool",
    "minecraft:light_gray_wool",
    "minecraft:gray_wool",
    "minecraft:black_wool",
    "minecraft:brown_wool",
    "minecraft:red_wool",
    "minecraft:orange_wool",
    "minecraft:yellow_wool",
    "minecraft:lime_wool",
    "minecraft:green_wool",
    "minecraft:cyan_wool",
    "minecraft:light_blue_wool",
    "minecraft:blue_wool",
    "minecraft:purple_wool",
    "minecraft:magenta_wool",
    "minecraft:pink_wool",
];

/// By slot: head, chest, legs, feet, and a horse's.
pub static CUTS: [&[Cut]; 5] = [
    &[
        Cut {
            id: "uniform_brodie",
            colour: Some(1),
            cost: [0, 1, 3, 0],
        },
        Cut {
            id: "uniform_adrian",
            colour: Some(4),
            cost: [0, 1, 3, 0],
        },
        Cut {
            id: "uniform_stahlhelm",
            colour: Some(3),
            cost: [0, 1, 3, 0],
        },
        Cut {
            id: "uniform_pickelhaube",
            colour: Some(11),
            cost: [0, 3, 0, 2],
        },
        Cut {
            id: "uniform_m1",
            colour: Some(1),
            cost: [0, 1, 3, 0],
        },
        Cut {
            id: "uniform_turtle",
            colour: Some(1),
            cost: [0, 1, 3, 0],
        },
        Cut {
            id: "uniform_m40",
            colour: Some(3),
            cost: [0, 1, 3, 0],
        },
        Cut {
            id: "uniform_pot",
            colour: Some(1),
            cost: [0, 1, 3, 0],
        },
        Cut {
            id: "uniform_rimless",
            colour: Some(3),
            cost: [0, 1, 3, 0],
        },
        Cut {
            id: "uniform_medic_helmet",
            colour: Some(1),
            cost: [0, 1, 3, 0],
        },
        Cut {
            id: "uniform_peaked_cap",
            colour: Some(0),
            cost: [2, 1, 0, 0],
        },
        Cut {
            id: "uniform_general_cap",
            colour: Some(0),
            cost: [2, 1, 0, 2],
        },
        Cut {
            id: "uniform_kepi",
            colour: Some(4),
            cost: [2, 1, 0, 2],
        },
        Cut {
            id: "uniform_field_cap",
            colour: Some(5),
            cost: [2, 1, 0, 0],
        },
        Cut {
            id: "uniform_goggle_cap",
            colour: Some(8),
            cost: [2, 1, 0, 0],
        },
        Cut {
            id: "uniform_campaign",
            colour: Some(1),
            cost: [2, 1, 0, 0],
        },
        Cut {
            id: "uniform_beret",
            colour: Some(13),
            cost: [2, 1, 0, 0],
        },
        Cut {
            id: "uniform_side_cap",
            colour: Some(1),
            cost: [2, 1, 0, 0],
        },
        Cut {
            id: "uniform_papakha",
            colour: Some(0),
            cost: [2, 1, 0, 0],
        },
        Cut {
            id: "uniform_ushanka",
            colour: Some(1),
            cost: [2, 1, 0, 0],
        },
        Cut {
            id: "uniform_knit",
            colour: Some(0),
            cost: [2, 1, 0, 0],
        },
        Cut {
            id: "uniform_hood",
            colour: Some(1),
            cost: [2, 1, 0, 0],
        },
        Cut {
            id: "uniform_crash",
            colour: Some(7),
            cost: [0, 4, 0, 0],
        },
        Cut {
            id: "uniform_padded",
            colour: Some(11),
            cost: [2, 1, 0, 0],
        },
    ],
    &[
        Cut {
            id: "uniform_field_tunic",
            colour: Some(0),
            cost: [5, 2, 1, 0],
        },
        Cut {
            id: "uniform_greatpack_tunic",
            colour: Some(3),
            cost: [5, 2, 1, 0],
        },
        Cut {
            id: "uniform_battle_blouse",
            colour: Some(0),
            cost: [5, 2, 1, 0],
        },
        Cut {
            id: "uniform_combat_jacket",
            colour: Some(2),
            cost: [5, 2, 1, 0],
        },
        Cut {
            id: "uniform_officer_tunic",
            colour: Some(0),
            cost: [5, 2, 0, 4],
        },
        Cut {
            id: "uniform_general_tunic",
            colour: Some(0),
            cost: [5, 2, 0, 9],
        },
        Cut {
            id: "uniform_jump_smock",
            colour: Some(1),
            cost: [5, 2, 1, 0],
        },
        Cut {
            id: "uniform_commando_smock",
            colour: Some(17),
            cost: [5, 2, 1, 0],
        },
        Cut {
            id: "uniform_tank_jacket",
            colour: Some(11),
            cost: [5, 2, 1, 0],
        },
        Cut {
            id: "uniform_medic_tunic",
            colour: Some(0),
            cost: [5, 2, 1, 0],
        },
        Cut {
            id: "uniform_greatcoat",
            colour: Some(0),
            cost: [6, 3, 0, 0],
        },
        Cut {
            id: "uniform_desert_jacket",
            colour: Some(2),
            cost: [5, 2, 1, 0],
        },
    ],
    &[
        Cut {
            id: "uniform_trousers",
            colour: Some(0),
            cost: [4, 1, 0, 0],
        },
        Cut {
            id: "uniform_breeches",
            colour: Some(0),
            cost: [4, 1, 0, 0],
        },
        Cut {
            id: "uniform_striped_trousers",
            colour: Some(0),
            cost: [4, 1, 0, 2],
        },
    ],
    &[
        Cut {
            id: "uniform_puttee_boots",
            colour: Some(0),
            cost: [1, 4, 0, 0],
        },
        Cut {
            id: "uniform_gaiter_boots",
            colour: Some(2),
            cost: [1, 4, 0, 0],
        },
        Cut {
            id: "uniform_jackboots",
            colour: None,
            cost: [0, 4, 1, 0],
        },
        Cut {
            id: "uniform_riding_boots",
            colour: None,
            cost: [0, 4, 1, 0],
        },
    ],
    &[Cut {
        id: "uniform_horse_armor",
        colour: Some(0),
        cost: [5, 4, 2, 0],
    }],
];

pub static COLOURS: [Colour; 24] = [
    Colour {
        id: "khaki",
        rgb: 0x86744E,
        tint: 0xA79061,
        dye: None,
    },
    Colour {
        id: "olive",
        rgb: 0x625E3C,
        tint: 0x7A754B,
        dye: None,
    },
    Colour {
        id: "tan",
        rgb: 0x9C8C62,
        tint: 0xC2AE7A,
        dye: None,
    },
    Colour {
        id: "field_grey",
        rgb: 0x5C685C,
        tint: 0x728172,
        dye: None,
    },
    Colour {
        id: "horizon_blue",
        rgb: 0x7A92AC,
        tint: 0x98B6D6,
        dye: None,
    },
    Colour {
        id: "pike_grey",
        rgb: 0x7C8896,
        tint: 0x9AA9BB,
        dye: None,
    },
    Colour {
        id: "grey_green",
        rgb: 0x76806C,
        tint: 0x939F86,
        dye: None,
    },
    Colour {
        id: "leather_brown",
        rgb: 0x684228,
        tint: 0x815232,
        dye: None,
    },
    Colour {
        id: "white",
        rgb: 0xF9FFFE,
        tint: 0xF9FFFE,
        dye: Some("minecraft:white_dye"),
    },
    Colour {
        id: "light_gray",
        rgb: 0x9D9D97,
        tint: 0x9D9D97,
        dye: Some("minecraft:light_gray_dye"),
    },
    Colour {
        id: "gray",
        rgb: 0x474F52,
        tint: 0x474F52,
        dye: Some("minecraft:gray_dye"),
    },
    Colour {
        id: "black",
        rgb: 0x1D1D21,
        tint: 0x1D1D21,
        dye: Some("minecraft:black_dye"),
    },
    Colour {
        id: "brown",
        rgb: 0x835432,
        tint: 0x835432,
        dye: Some("minecraft:brown_dye"),
    },
    Colour {
        id: "red",
        rgb: 0xB02E26,
        tint: 0xB02E26,
        dye: Some("minecraft:red_dye"),
    },
    Colour {
        id: "orange",
        rgb: 0xF9801D,
        tint: 0xF9801D,
        dye: Some("minecraft:orange_dye"),
    },
    Colour {
        id: "yellow",
        rgb: 0xFED83D,
        tint: 0xFED83D,
        dye: Some("minecraft:yellow_dye"),
    },
    Colour {
        id: "lime",
        rgb: 0x80C71F,
        tint: 0x80C71F,
        dye: Some("minecraft:lime_dye"),
    },
    Colour {
        id: "green",
        rgb: 0x5E7C16,
        tint: 0x5E7C16,
        dye: Some("minecraft:green_dye"),
    },
    Colour {
        id: "cyan",
        rgb: 0x169C9C,
        tint: 0x169C9C,
        dye: Some("minecraft:cyan_dye"),
    },
    Colour {
        id: "light_blue",
        rgb: 0x3AB3DA,
        tint: 0x3AB3DA,
        dye: Some("minecraft:light_blue_dye"),
    },
    Colour {
        id: "blue",
        rgb: 0x3C44AA,
        tint: 0x3C44AA,
        dye: Some("minecraft:blue_dye"),
    },
    Colour {
        id: "purple",
        rgb: 0x8932B8,
        tint: 0x8932B8,
        dye: Some("minecraft:purple_dye"),
    },
    Colour {
        id: "magenta",
        rgb: 0xC74EBD,
        tint: 0xC74EBD,
        dye: Some("minecraft:magenta_dye"),
    },
    Colour {
        id: "pink",
        rgb: 0xF38BAA,
        tint: 0xF38BAA,
        dye: Some("minecraft:pink_dye"),
    },
];

pub static READY: &[Outfit] = &[
    Outfit {
        id: "britain_1916",
        cuts: [1, 1, 1, 1, 0],
        colours: [1, 0, 0, 0, 0],
    },
    Outfit {
        id: "france_1916",
        cuts: [2, 2, 1, 1, 0],
        colours: [4, 4, 4, 4, 0],
    },
    Outfit {
        id: "germany_1916",
        cuts: [3, 2, 1, 3, 0],
        colours: [3, 3, 3, 3, 0],
    },
    Outfit {
        id: "russia_1916",
        cuts: [19, 2, 1, 3, 0],
        colours: [2, 2, 2, 2, 0],
    },
    Outfit {
        id: "italy_1916",
        cuts: [2, 1, 1, 1, 0],
        colours: [6, 6, 6, 6, 0],
    },
    Outfit {
        id: "austria_1916",
        cuts: [14, 2, 1, 1, 0],
        colours: [5, 5, 5, 5, 0],
    },
    Outfit {
        id: "america_1918",
        cuts: [1, 1, 2, 1, 0],
        colours: [1, 1, 1, 1, 0],
    },
    Outfit {
        id: "britain_1944",
        cuts: [6, 3, 1, 2, 0],
        colours: [1, 0, 0, 2, 0],
    },
    Outfit {
        id: "america_1944",
        cuts: [5, 4, 1, 2, 0],
        colours: [1, 2, 1, 2, 0],
    },
    Outfit {
        id: "soviet_1943",
        cuts: [8, 2, 2, 3, 0],
        colours: [1, 2, 2, 2, 0],
    },
    Outfit {
        id: "germany_1940",
        cuts: [7, 2, 1, 3, 0],
        colours: [3, 3, 3, 3, 0],
    },
    Outfit {
        id: "japan_1941",
        cuts: [8, 2, 2, 1, 0],
        colours: [1, 2, 2, 2, 0],
    },
    Outfit {
        id: "paratrooper",
        cuts: [17, 7, 1, 2, 0],
        colours: [13, 1, 0, 2, 0],
    },
    Outfit {
        id: "commando",
        cuts: [21, 8, 1, 2, 0],
        colours: [11, 17, 1, 2, 0],
    },
    Outfit {
        id: "tank_crew",
        cuts: [23, 9, 1, 3, 0],
        colours: [7, 11, 11, 11, 0],
    },
    Outfit {
        id: "desert",
        cuts: [17, 12, 1, 2, 0],
        colours: [2, 2, 2, 2, 0],
    },
    Outfit {
        id: "winter",
        cuts: [20, 11, 1, 3, 0],
        colours: [8, 8, 8, 8, 0],
    },
    Outfit {
        id: "medic",
        cuts: [10, 10, 1, 2, 0],
        colours: [1, 0, 0, 2, 0],
    },
    Outfit {
        id: "officer",
        cuts: [11, 5, 2, 4, 0],
        colours: [0, 0, 0, 0, 0],
    },
    Outfit {
        id: "general",
        cuts: [12, 6, 3, 4, 0],
        colours: [0, 0, 0, 0, 0],
    },
];
