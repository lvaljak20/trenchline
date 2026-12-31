//! What keeps the rain off. The game's own map of where rain stops does not know the blocks of
//! mods, whatever they are, so the mod looks for its own.

use std::sync::OnceLock;

use mod_api::{BlockKey, Host, LevelRef, ParticleKey, Registrar};

use crate::ID;

/// The blocks that rain and snow stop at.
const ROOFS: [&str; 62] = [
    "ammo_crate",
    "ammo_shelf",
    "attachment_bench",
    "barrage_balloon",
    "bench_end",
    "big_bertha",
    "bofors",
    "bridge_deck",
    "bunker_concrete",
    "bunker_slit",
    "corrugated_iron",
    "corrugated_iron_slab",
    "dragons_tooth",
    "duckboards",
    "field_bed",
    "field_post",
    "firestep",
    "fk_96",
    "flak_36",
    "flak_38",
    "french_75",
    "infantry_37",
    "katyusha",
    "m2_mortar",
    "m2a1_howitzer",
    "map_table",
    "maxim_1910",
    "medicine_cabinet",
    "mg_08",
    "minenwerfer",
    "nebelwerfer",
    "nitre_bed",
    "operating_table",
    "pak_40",
    "paris_gun",
    "pigeon_loft",
    "powder_mill",
    "putilov_1902",
    "qf_18_pounder",
    "qf_25_pounder",
    "radar",
    "radio_set",
    "rifle_rack",
    "sandbag_slab",
    "sandbag_wall",
    "sandbags",
    "searchlight",
    "shell_crate",
    "shell_press",
    "shooting_target",
    "siren",
    "skoda_m15",
    "stokes_mortar",
    "tank_trap",
    "trench_boards",
    "trench_stove",
    "type_92_gun",
    "vickers",
    "wattle_fence",
    "weapon_station",
    "wire_fence",
    "zis_3",
];
/// How far up a roof is looked for.
const HIGH: i32 = 48;

static KEYS: OnceLock<Vec<BlockKey>> = OnceLock::new();
static SPLASH: OnceLock<ParticleKey> = OnceLock::new();

pub fn stops(block: BlockKey) -> bool {
    KEYS.get().is_some_and(|keys| keys.contains(&block))
}

/// Where rain stops that falls on the block at `pos`, one of `ROOFS`.
pub fn top(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> f64 {
    let low = level.block_property(host, pos, "type").as_deref() == Some("bottom");
    f64::from(pos[1]) + if low { 0.5 } else { 1.0 }
}

/// Whether one of the mod's blocks is above a place, given what is at the others.
pub fn over([x, y, z]: [i32; 3], block: impl Fn([i32; 3]) -> Option<BlockKey>) -> bool {
    (y + 1..=y + HIGH).any(|y| block([x, y, z]).is_some_and(stops))
}

/// The game's particle of a drop that lands.
pub fn splash() -> Option<ParticleKey> {
    SPLASH.get().copied()
}

pub fn register(r: &mut dyn Registrar) {
    let keys = ROOFS.iter().map(|id| r.block_key(&format!("{ID}:{id}")));
    let _ = KEYS.set(keys.collect());
    let _ = SPLASH.set(r.particle_key("minecraft:rain"));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Parts of the names of what rain falls past: thin, small or full of holes.
    const OPEN: [&str; 27] = [
        "microphone",
        "code_machine",
        "listening_set",
        "dummy_gun",
        "bangalore_torpedo",
        "rat_trap",
        "hospital_screen",
        "rubble",
        "tunnel_prop",
        "splintered_trunk",
        "flag",
        "barbed_wire",
        "concertina_wire",
        "low_wire",
        "trip_wire",
        "camo_net",
        "mine",
        "bear_trap",
        "spikes",
        "dynamite",
        "satchel_charge",
        "knife_rest",
        "trench_ladder",
        "trench_lantern",
        "helmet_",
        "_stand",
        "field_telephone",
    ];

    #[test]
    fn every_block_is_a_roof_or_open() {
        let all = std::fs::read_dir("data/trenchline/horizon/block").unwrap();
        let mut roofs = 0;
        for file in all {
            let name = file.unwrap().file_name().into_string().unwrap();
            let id = name.strip_suffix(".json").unwrap();
            let roof = ROOFS.contains(&id);
            let small = ["gas_bell", "gun_rack"].contains(&id);
            let open = small || OPEN.iter().any(|o| id.contains(o) && id != "minenwerfer");
            assert!(roof != open, "{id}: roof {roof}, open {open}");
            roofs += usize::from(roof);
        }
        assert_eq!(roofs, ROOFS.len());
    }
}
