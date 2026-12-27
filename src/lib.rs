//! Trenchline: WW1 and WW2 weapons for Horizon. See PLAN.md for the milestones.
//!
//! This file connects the mod to the game. The rules are in `engine`, which knows nothing of the
//! game; `server` decides what happens and `client` shows it.

mod client;
mod engine;
mod items;
mod models;
mod net;
mod server;
mod weapons;

use mod_api::{
    self, CalculatePlayerTurnEvent, ClientHost, ClientTickPostEvent, ComputeFovEvent, Flow,
    GuiLayerPreEvent, GuiRenderPostEvent, Hooks, InteractionAttempt, InteractionKey,
    InteractionKeyMappingTriggeredEvent, ItemTooltipEvent, PlayerLoggedOutEvent, Registrar,
    RegistrationContext, RenderFramePreEvent, RenderHandEvent, ServerHost, ServerTickEvent,
    ServerTickPhase,
};

pub const ID: &str = "trenchline";

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        items::register(r);
        server::register(r);
        client::register(r);
        net::register(r);
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if matches!(event.phase, ServerTickPhase::ServerTickStart { .. }) {
            server::tick(host);
        }
    }

    fn player_logged_out(&self, _: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        server::logged_out(event.player);
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        client::tick(host);
    }

    fn render_frame_pre(&self, host: &mut dyn ClientHost, _: &mut RenderFramePreEvent) {
        client::frame(host);
    }

    /// With a gun in hand, attack fires it and use aims it: neither hits, digs or uses anything.
    fn interaction_key_mapping_triggered(
        &self,
        _: &mut dyn ClientHost,
        event: &mut InteractionKeyMappingTriggeredEvent,
    ) -> Flow {
        if !client::holds_gun() {
            return Flow::Continue;
        }
        match event.key {
            InteractionKey::Attack => {
                if event.attempt == InteractionAttempt::Press {
                    client::pull_trigger();
                }
            }
            InteractionKey::Use => client::raise_sights(),
            _ => return Flow::Continue,
        }
        event.swing_hand = false;
        event.cancelled = true;
        Flow::Cancel
    }

    fn compute_fov(&self, _: &dyn ClientHost, event: &mut ComputeFovEvent) {
        event.degrees /= client::current_zoom() as f32;
    }

    fn calculate_player_turn(&self, _: &dyn ClientHost, event: &mut CalculatePlayerTurnEvent) {
        event.mouse_sensitivity /= client::current_zoom();
    }

    fn gui_layer_pre(&self, _: &dyn ClientHost, event: &mut GuiLayerPreEvent<'_>) -> Flow {
        if event.layer == "minecraft:crosshair" && client::hides_crosshair() {
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn gui_render_post(&self, _: &dyn ClientHost, event: &mut GuiRenderPostEvent<'_>) {
        if !event.gui_hidden {
            client::hud(event.batch);
        }
    }

    fn item_tooltip(&self, _: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        client::tooltip(event.stack, event.lines);
    }

    fn render_hand(&self, host: &dyn ClientHost, event: &mut RenderHandEvent<'_, '_>) -> Flow {
        client::hand::render(host, event)
    }
}
