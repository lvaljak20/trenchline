//! The guns' numbers, from weapons/*.json.
//! Written by tools/generate.py: do not edit.

use crate::engine::spec::{GunSpec, RecoilSpec, ReloadSpec, SpreadSpec};

pub static LEE_ENFIELD: GunSpec = GunSpec {
    id: "lee_enfield",
    category: "bolt_action_rifle",
    ammo: "rifle_round",
    magazine: 10,
    damage: 13.0,
    headshot_multiplier: 2.0,
    range: 224.0,
    falloff_start: 96.0,
    falloff_end_multiplier: 0.7,
    bolt_ticks: 20,
    draw_ticks: 10,
    reload: ReloadSpec {
        open_ticks: 8,
        clip_rounds: 5,
        clip_ticks: 28,
        round_ticks: 12,
        close_ticks: 10,
    },
    spread: SpreadSpec {
        hip: 3.0,
        aim: 0.08,
        moving: 2.0,
        airborne: 4.0,
        crouch_multiplier: 0.7,
    },
    recoil: RecoilSpec {
        pitch: 3.4,
        yaw: 0.8,
        aim_multiplier: 0.75,
        recovery: 0.6,
    },
    aim_seconds: 0.22,
    aim_zoom: 1.35,
};

pub static GUNS: &[&GunSpec] = &[&LEE_ENFIELD];
