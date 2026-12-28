//! The server's settings, in `trenchline-server.toml`.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use mod_api::{Config, ConfigFile, ConfigKind};

const FILE: &str = "trenchline-server.toml";
const BREAK_BLOCKS: &str = "explosions_break_blocks";
const DEFAULT: &str = "\
# Whether grenades and shells break blocks. true or false.
explosions_break_blocks = false
# Whether a player who would die lies wounded for half a minute while another player is near, and
# can be saved with morphine or a medkit. true or false.
wounded_can_be_saved = true
# How much saltpetre a Nitre Bed grows in a Minecraft day of 20 minutes. 0 to 1200.
nitre_bed_per_day = 12
# Whether a Powder Mill with powder in it explodes when fire, a bullet or a blast hits it.
# true or false.
powder_mills_explode = true
";

const SAVED: &str = "wounded_can_be_saved";
const GROWS: &str = "nitre_bed_per_day";
const EXPLODE: &str = "powder_mills_explode";
/// What the bed grows if the file does not say.
const USUAL: u32 = 12;

static BREAKS: AtomicBool = AtomicBool::new(false);
static SAVES: AtomicBool = AtomicBool::new(true);
static PER_DAY: AtomicU32 = AtomicU32::new(USUAL);
static MILLS: AtomicBool = AtomicBool::new(true);

pub fn register(configs: &mut Vec<Config>) {
    configs.push(Config::new(crate::ID, ConfigKind::Server, DEFAULT).file(FILE));
}

pub fn read(config: &ConfigFile) {
    if config.mod_id == crate::ID && config.kind == ConfigKind::Server {
        BREAKS.store(is_true(&config.text, BREAK_BLOCKS), Ordering::Relaxed);
        // A file from before this setting has no such line, and it is on.
        let saves = !config.text.contains(SAVED) || is_true(&config.text, SAVED);
        SAVES.store(saves, Ordering::Relaxed);
        let mills = value(&config.text, EXPLODE).is_none_or(|v| v == "true");
        MILLS.store(mills, Ordering::Relaxed);
        PER_DAY.store(per_day(&config.text), Ordering::Relaxed);
    }
}

pub fn explosions_break_blocks() -> bool {
    BREAKS.load(Ordering::Relaxed)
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
    fn blocks_are_safe_unless_the_file_says_so() {
        assert!(DEFAULT.contains(BREAK_BLOCKS));
        assert!(!is_true(DEFAULT, BREAK_BLOCKS));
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
