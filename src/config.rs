//! The server's settings, in `trenchline-server.toml`.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{LazyLock, Mutex};

use mod_api::{Config, ConfigFile, ConfigKind};

const FILE: &str = "trenchline-server.toml";
const BREAK_BLOCKS: &str = "explosions_break_blocks";
const DEFAULT: &str = "\
# Whether grenades and shells break blocks. true or false.
explosions_break_blocks = true
# Blocks that no explosion of this mod breaks, with commas between them. A # before a name means a
# whole block tag. Chests keep what is in them.
blocks_that_never_break = minecraft:chest, minecraft:trapped_chest, minecraft:ender_chest, minecraft:barrel, #minecraft:copper_chests, #minecraft:shulker_boxes, trenchline:ammo_crate, trenchline:shell_crate, trenchline:ammo_shelf
# Whether a player who would die lies wounded for half a minute while another player is near, and
# can be saved with morphine or a medkit. true or false.
wounded_can_be_saved = true
# How much saltpetre a Nitre Bed grows in a Minecraft day of 20 minutes. 0 to 1200.
nitre_bed_per_day = 12
# Whether a Powder Mill with powder in it explodes when fire, a bullet or a blast hits it.
# true or false.
powder_mills_explode = true
# Whether burning fuel, from flamethrowers, Molotovs and incendiary shells, sets buildings and woods
# on fire. If not, it only burns where it falls and then goes out. true or false.
fire_spreads = true
# Whether mist lies over the land on some mornings and nights. true or false.
mist = true
# Whether rats come out in dark trenches and steal food that lies about. true or false.
rats = true
";

const NEVER: &str = "blocks_that_never_break";
const SAVED: &str = "wounded_can_be_saved";
const GROWS: &str = "nitre_bed_per_day";
const EXPLODE: &str = "powder_mills_explode";
const SPREADS: &str = "fire_spreads";
const MIST: &str = "mist";
const RATS: &str = "rats";
/// What the bed grows if the file does not say.
const USUAL: u32 = 12;

static BREAKS: AtomicBool = AtomicBool::new(true);
static SPARED: LazyLock<Mutex<Vec<String>>> = LazyLock::new(|| Mutex::new(names(DEFAULT)));
static SAVES: AtomicBool = AtomicBool::new(true);
static PER_DAY: AtomicU32 = AtomicU32::new(USUAL);
static MILLS: AtomicBool = AtomicBool::new(true);
static FIRES: AtomicBool = AtomicBool::new(true);
static MISTS: AtomicBool = AtomicBool::new(true);
static VERMIN: AtomicBool = AtomicBool::new(true);

pub fn register(configs: &mut Vec<Config>) {
    configs.push(Config::new(crate::ID, ConfigKind::Server, DEFAULT).file(FILE));
}

pub fn read(config: &ConfigFile) {
    if config.mod_id == crate::ID && config.kind == ConfigKind::Server {
        // A file from before a setting has no such line, and it is as it usually is.
        let breaks = value(&config.text, BREAK_BLOCKS).is_none_or(|v| v == "true");
        BREAKS.store(breaks, Ordering::Relaxed);
        *SPARED.lock().unwrap_or_else(|e| e.into_inner()) = names(&config.text);
        let saves = !config.text.contains(SAVED) || is_true(&config.text, SAVED);
        SAVES.store(saves, Ordering::Relaxed);
        let mills = value(&config.text, EXPLODE).is_none_or(|v| v == "true");
        MILLS.store(mills, Ordering::Relaxed);
        for (key, to) in [(SPREADS, &FIRES), (MIST, &MISTS), (RATS, &VERMIN)] {
            let on = value(&config.text, key).is_none_or(|v| v == "true");
            to.store(on, Ordering::Relaxed);
        }
        PER_DAY.store(per_day(&config.text), Ordering::Relaxed);
    }
}

pub fn explosions_break_blocks() -> bool {
    BREAKS.load(Ordering::Relaxed)
}

/// Blocks, and with # before them tags, that blasts spare.
pub fn never_break() -> Vec<String> {
    SPARED.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// The list of the file, or the usual one. A # in it begins no comment.
fn names(text: &str) -> Vec<String> {
    let find = |text: &str| {
        let lines = text.lines().filter_map(|l| l.split_once('='));
        let mut ours = lines.filter(|(name, _)| name.trim() == NEVER);
        ours.next_back().map(|(_, all)| all.to_owned())
    };
    let all = find(text).or_else(|| find(DEFAULT)).unwrap_or_default();
    let all = all
        .split(',')
        .map(|n| n.trim().trim_matches('"').to_owned());
    all.filter(|n| n.contains(':')).collect()
}

pub fn wounded_can_be_saved() -> bool {
    SAVES.load(Ordering::Relaxed)
}

pub fn nitre_bed_per_day() -> u32 {
    PER_DAY.load(Ordering::Relaxed)
}

pub fn powder_mills_explode() -> bool {
    MILLS.load(Ordering::Relaxed)
}

pub fn fire_spreads() -> bool {
    FIRES.load(Ordering::Relaxed)
}

pub fn mist() -> bool {
    MISTS.load(Ordering::Relaxed)
}

pub fn rats() -> bool {
    VERMIN.load(Ordering::Relaxed)
}

fn per_day(text: &str) -> u32 {
    let set = value(text, GROWS).and_then(|v| v.parse::<u32>().ok());
    set.map_or(USUAL, |n| n.min(1200))
}

/// Whether a line of the file sets `key` to true. Anything unclear is no.
fn is_true(text: &str, key: &str) -> bool {
    value(text, key) == Some("true")
}

/// What the last line for `key` sets it to.
fn value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let mut lines = text.lines().filter_map(|line| {
        let (name, value) = line.split('#').next()?.split_once('=')?;
        (name.trim() == key).then(|| value.trim())
    });
    lines.next_back()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_that_never_break_are_listed() {
        assert!(names("").contains(&"minecraft:chest".to_owned()));
        assert!(names(DEFAULT).contains(&"#minecraft:shulker_boxes".to_owned()));
        assert_eq!(
            names("blocks_that_never_break = #a:b, c:d"),
            ["#a:b", "c:d"]
        );
        assert!(names("blocks_that_never_break =").is_empty());
    }

    #[test]
    fn blocks_break_unless_the_file_says_no() {
        assert!(is_true(DEFAULT, BREAK_BLOCKS));
        assert!(!is_true("", BREAK_BLOCKS));
        assert!(!is_true("# explosions_break_blocks = true", BREAK_BLOCKS));
        assert!(!is_true("explosions_break_blocks = yes", BREAK_BLOCKS));
        assert!(is_true("explosions_break_blocks=true # now", BREAK_BLOCKS));
    }

    #[test]
    fn a_nitre_bed_grows_as_the_file_says() {
        assert_eq!(per_day(DEFAULT), USUAL);
        assert_eq!(per_day(""), USUAL);
        assert_eq!(per_day("nitre_bed_per_day = lots"), USUAL);
        assert_eq!(per_day("nitre_bed_per_day = 48"), 48);
        assert_eq!(per_day("nitre_bed_per_day = 99999"), 1200);
        assert_eq!(value(DEFAULT, EXPLODE), Some("true"));
    }
}
