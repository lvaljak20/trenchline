//! Written by tools/generate.py from tools/tunes.py. Do not edit.

/// The tunes of a radio set, and how long each is, in ticks.
pub const TUNES: [(&str, i64); 7] = [
    ("silent_night", 1005),
    ("auld_lang_syne", 871),
    ("blue_danube", 796),
    ("ode_to_joy", 709),
    ("fur_elise", 450),
    ("greensleeves", 905),
    ("marseillaise", 720),
];

/// The same for a harmonica.
pub const HARMONICA: [(&str, i64); 4] = [
    ("oh_susanna", 399),
    ("auld_lang_syne", 871),
    ("silent_night", 1005),
    ("greensleeves", 905),
];

/// The letters from home of tools/camp.py: who writes, what is in the parcel and how many.
pub const LETTERS: [(&str, &str, i32); 12] = [
    ("Mother", "minecraft:cookie", 8),
    ("Father", "minecraft:coal", 6),
    ("Rose", "minecraft:white_wool", 2),
    ("Grandfather", "minecraft:sweet_berries", 10),
    ("A Friend", "minecraft:paper", 6),
    ("Aunt May", "minecraft:honey_bottle", 2),
    ("The School", "minecraft:apple", 6),
    ("Mother", "minecraft:bread", 4),
    ("The Baker", "minecraft:pumpkin_pie", 2),
    ("Rose", "minecraft:poppy", 3),
    ("Father", "minecraft:string", 8),
    ("Uncle George", "minecraft:potato", 8),
];
