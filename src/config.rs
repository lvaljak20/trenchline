//! The server's settings, in `trenchline-server.toml`.

use std::sync::atomic::{AtomicBool, Ordering};

use mod_api::{Config, ConfigFile, ConfigKind};

const FILE: &str = "trenchline-server.toml";
const BREAK_BLOCKS: &str = "explosions_break_blocks";
const DEFAULT: &str = "\
# Whether grenades and shells break blocks. true or false.
explosions_break_blocks = false
";

static BREAKS: AtomicBool = AtomicBool::new(false);

pub fn register(configs: &mut Vec<Config>) {
    configs.push(Config::new(crate::ID, ConfigKind::Server, DEFAULT).file(FILE));
}

pub fn read(config: &ConfigFile) {
    if config.mod_id == crate::ID && config.kind == ConfigKind::Server {
        BREAKS.store(is_true(&config.text, BREAK_BLOCKS), Ordering::Relaxed);
    }
}

pub fn explosions_break_blocks() -> bool {
    BREAKS.load(Ordering::Relaxed)
}

/// Whether a line of the file sets `key` to true. Anything unclear is no.
fn is_true(text: &str, key: &str) -> bool {
    let mut lines = text.lines().filter_map(|line| {
        let (name, value) = line.split('#').next()?.split_once('=')?;
        (name.trim() == key).then(|| value.trim() == "true")
    });
    lines.next_back().unwrap_or(false)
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
}
