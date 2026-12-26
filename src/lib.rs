//! Trenchline: WW1 and WW2 weapons for Horizon. See PLAN.md for the milestones.
use mod_api::{self, Hooks, PlayerLoggedInEvent, ServerHost, Text};

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// Greets each player who joins, which shows that the mod has loaded.
    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        if let Some(player) = host.player(event.player) {
            let _ = player.tell(host, Text::literal(greeting(event.name)));
        }
    }
}

fn greeting(name: &str) -> String {
    format!("Trenchline is loaded. Welcome, {name}!")
}

#[cfg(test)]
mod tests {
    use super::greeting;

    #[test]
    fn greeting_names_the_player() {
        assert_eq!(greeting("Alex"), "Trenchline is loaded. Welcome, Alex!");
    }
}
