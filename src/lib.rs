//! Trenchline: WW1 and WW2 weapons for Horizon. See PLAN.md for the milestones.
//!
//! This file connects the mod to the game. The rules are in `engine`, which knows nothing of the
//! game; `server` decides what happens and `client` shows it.

mod artillery;
mod attachments;
mod balloon;
mod base;
mod battery;
mod bench;
mod client;
mod config;
mod craters;
mod cuts;
mod designs;
mod doors;
mod downed;
mod engine;
mod field;
mod fire;
mod flags;
mod grapple;
mod grenades;
mod hospital;
mod items;
mod kit;
mod life;
mod link;
mod manual;
mod melee;
mod models;
mod mounted;
mod net;
mod nets;
mod night;
mod pages;
mod paradummy;
mod pieces;
mod pigeon;
mod powder;
mod radio;
mod rats;
mod recipes;
mod repair;
mod rockets;
mod roofs;
mod ruins;
mod sapper;
mod server;
mod skis;
mod spies;
mod spotting;
mod stealth;
mod stove;
mod thrown;
mod torpedo;
mod traps;
mod tunes;
mod uniform;
mod vehicles;
mod weapons;
mod weather;

use mod_api::{
    self, AttackEntityEvent, BakeModelLoaderEvent, BlockFormEvent, BlockPos,
    CalculatePlayerTurnEvent, CameraPoseEvent, ClientHost, ClientTickPostEvent,
    ComputeFogColorEvent, ComputeFovEvent, ConfigLoadingEvent, ConfigReloadingEvent,
    EntityInteractEvent, Flow, GuiLayerPreEvent, GuiRenderPostEvent, Hand, Hooks, HostSide,
    InteractionAttempt, InteractionKey, InteractionKeyMappingTriggeredEvent, InteractionResult,
    ItemTooltipEvent, LevelHost, LevelTickPostEvent, LivingDeathEvent, LivingDropsEvent,
    LivingVisibilityEvent, MovementInputEvent, NightVisionScaleEvent, PlayerDestroyedBlockEvent,
    PlayerLoggedOutEvent, PlayerRespawnedEvent, PlayerTickPreEvent, RegisterConfigsEvent,
    RegisterEntityLayersEvent, RegisterModelLoadersEvent, RegisterRenderPipelinesEvent, Registrar,
    RegistrationContext, RenderFogEvent, RenderFramePreEvent, RenderHandEvent, RenderLevelStage,
    RenderLevelStageEvent, RenderWeatherEvent, ScreenKeyPressedPreEvent,
    ScreenMouseButtonPressedPreEvent, ScreenMouseButtonReleasedPreEvent,
    ScreenMouseScrolledPreEvent, ScreenRenderPostEvent, ScreenWidgetClickEvent, ScreenWidgetsEvent,
    ServerHost, ServerStoppingEvent, ServerTickEvent, ServerTickPhase, SetPlayerPoseEvent,
    TickWeatherEffectsEvent,
};

pub const ID: &str = "trenchline";
const MESH_LOADER: &str = "trenchline:mesh";

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        items::register(r);
        server::register(r);
        thrown::register(r);
        fire::register(r);
        craters::register(r);
        field::register(r);
        flags::register(r);
        uniform::register(r);
        pigeon::register(r);
        artillery::register(r);
        rockets::register(r);
        spotting::register(r);
        skis::register(r);
        grapple::register(r);
        traps::register(r);
        torpedo::register(r);
        balloon::register(r);
        spies::register(r);
        melee::register(r);
        paradummy::register(r);
        kit::register(r);
        base::register(r);
        nets::register(r);
        roofs::register(r);
        ruins::register(r);
        repair::register(r);
        sapper::register(r);
        radio::register(r);
        bench::register(r);
        powder::register(r);
        client::register(r);
        net::register(r);
        weather::register(r);
        downed::register(r);
        doors::register(r);
        hospital::register(r);
        life::register(r);
        rats::register(r);
        stove::register(r);
        manual::register(r);
        vehicles::register(r);
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if matches!(event.phase, ServerTickPhase::ServerTickStart { .. }) {
            vehicles::tick(host);
            server::tick(host);
            thrown::tick(host);
            craters::tick(host);
            fire::tick(host);
            night::tick(host);
            ruins::tick(host);
            repair::tick(host);
            sapper::tick(host);
            flags::tick(host);
            uniform::tick(host);
            pigeon::tick(host);
            spotting::tick(host);
            artillery::tick(host);
            rockets::tick(host);
            skis::tick(host);
            grapple::tick(host);
            traps::tick(host);
            kit::tick(host);
            stealth::tick(host);
            balloon::tick(host);
            spies::tick(host);
            melee::tick(host);
            paradummy::tick(host);
            server::light_night(host);
            weather::tick(host);
            doors::tick(host);
            hospital::tick(host);
            life::tick(host);
            rats::tick(host);
            stove::tick(host);
            downed::tick(host);
            base::tick(host);
            radio::tick(host);
            battery::tick(host);
            powder::tick(host);
            bench::tick(host);
        }
    }

    fn player_logged_out(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        server::logged_out(event.player);
        thrown::logged_out(event.player);
        night::logged_out(event.player);
        flags::logged_out(event.player);
        uniform::logged_out(event.player);
        spotting::logged_out(event.player);
        battery::logged_out(event.player);
        skis::logged_out(event.player);
        grapple::logged_out(host, event.player);
        traps::logged_out(event.player);
        kit::logged_out(event.player);
        bench::left_by(event.player);
    }

    fn player_destroyed_block(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerDestroyedBlockEvent,
    ) {
        if let Some(player) = host.acting_player()
            && let Some(level) = player.level(host)
        {
            sapper::dug(level, event.pos, player.uuid());
        }
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        vehicles::stop();
        server::stop();
        thrown::stop();
        fire::stop(host);
        night::stop();
        craters::stop();
        ruins::stop(host);
        sapper::stop();
        flags::stop();
        uniform::stop();
        pigeon::stop();
        artillery::stop();
        rockets::stop();
        spotting::stop();
        skis::stop();
        grapple::stop();
        traps::stop();
        balloon::stop();
        spies::stop();
        melee::stop();
        paradummy::stop();
        stealth::stop();
        base::stop();
        radio::stop();
        battery::stop();
        powder::stop();
        bench::stop();
        kit::stop();
        doors::stop();
        hospital::stop(host);
        life::stop();
        rats::stop(host);
        stove::stop();
        downed::stop();
    }

    fn living_death(&self, host: &mut dyn ServerHost, event: &mut LivingDeathEvent<'_>) -> Flow {
        if downed::falls(host, event) {
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn block_drops(
        &self,
        level: &dyn mod_api::LevelHost,
        event: &mut mod_api::BlockDropsEvent<'_>,
    ) -> Flow {
        flags::drops(level, event);
        Flow::Continue
    }

    fn living_drops(&self, host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) -> Flow {
        kit::drops(host, event);
        Flow::Continue
    }

    fn player_respawned(&self, host: &mut dyn ServerHost, event: &mut PlayerRespawnedEvent<'_>) {
        kit::back(host, event.player);
    }

    fn camera_pose(&self, host: &dyn ClientHost, event: &mut CameraPoseEvent<'_>) {
        if client::mounted::look(host, event) {
            return;
        }
        client::peek(host, event);
        client::shots::shake(host, event);
        client::blast::shake(host, event);
        client::kit::raise(host, event);
    }

    fn night_vision_scale(&self, _: &dyn ClientHost, event: &mut NightVisionScaleEvent) {
        if let Some(scale) = client::night() {
            event.scale = scale;
        }
    }

    fn screen_widgets(&self, _: &dyn ClientHost, event: &mut ScreenWidgetsEvent<'_>) {
        client::kit::widgets(event);
    }

    fn screen_widget_click(
        &self,
        _: &dyn ClientHost,
        event: &mut ScreenWidgetClickEvent<'_>,
    ) -> Option<bool> {
        client::kit::pressed(event.id)
    }

    fn level_tick_post(&self, host: HostSide, event: &mut LevelTickPostEvent) {
        if let HostSide::Server(host) = host {
            pigeon::arrive(host, event.level);
            ruins::keep(host, event.level);
            battery::keep(host, event.level);
        }
    }

    fn player_tick_pre(&self, host: HostSide, event: &mut PlayerTickPreEvent) {
        if let HostSide::Client(host) = host {
            client::ski::tick(host, event.player);
            client::grapple::tick(host, event.player);
        }
    }

    fn movement_input(&self, _: &dyn ClientHost, event: &mut MovementInputEvent) {
        client::ski::walk(event);
        client::prone::crawl(event);
    }

    fn set_player_pose(&self, host: &dyn ClientHost, event: &mut SetPlayerPoseEvent<'_>) {
        client::body::pose(host, event);
        client::ski::pose(event);
        client::prone::pose(event);
    }

    fn entity_size(&self, _: &dyn mod_api::Host, event: &mut mod_api::EntitySizeEvent<'_>) {
        client::prone::size(event);
    }

    fn entity_interact(
        &self,
        host: HostSide,
        event: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.kind == "minecraft:mannequin" {
            let first = event.hand == mod_api::Hand::Main;
            // Only the server knows whether it is one of ours.
            let HostSide::Server(host) = host else {
                return None;
            };
            let stand = host.entity(event.entity as u32);
            let stand = stand.filter(|e| first && base::is_stand(host, *e))?;
            let player = host.players().acting_player()?;
            return base::dress(host, player, stand);
        }
        if hospital::PATIENTS.contains(&event.kind) && event.hand == mod_api::Hand::Main {
            let holds = match host {
                HostSide::Server(host) => {
                    let player = host.players().acting_player()?;
                    let holds = hospital::holds_stretcher(host, player);
                    if holds {
                        hospital::clicked(player, host.entity(event.entity as u32)?);
                    }
                    holds
                }
                HostSide::Client(host) => hospital::holds_stretcher(host, host.local_player()?),
            };
            return holds.then_some(InteractionResult::Success);
        }
        if event.kind != skis::SKIS {
            return None;
        }
        if let HostSide::Server(host) = host {
            let player = host.players().acting_player()?;
            let skis = host.entity(event.entity as u32)?;
            skis::used(host, player, skis);
        }
        Some(InteractionResult::Success)
    }

    fn attack_entity(&self, host: &mut dyn ServerHost, event: &mut AttackEntityEvent<'_>) -> Flow {
        let hit = host.entity(event.entity as u32);
        if let Some(stand) = hit.filter(|e| base::is_stand(host, *e)) {
            if let Some(player) = host.players().acting_player() {
                base::knock(host, player, stand);
            }
            event.cancelled = true;
            return Flow::Cancel;
        }
        if event.kind != skis::SKIS {
            return Flow::Continue;
        }
        let player = host.players().acting_player();
        if let (Some(player), Some(skis)) = (player, host.entity(event.entity as u32)) {
            skis::hit(host, player, skis);
        }
        event.cancelled = true;
        Flow::Cancel
    }

    fn living_visibility(&self, host: &dyn mod_api::Host, event: &mut LivingVisibilityEvent) {
        thrown::hide(host, event);
        night::hide(host, event);
        stealth::hide(host, event);
    }

    fn living_incoming_damage(
        &self,
        _: &mut dyn mod_api::LevelRandomHost,
        event: &mut mod_api::LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        melee::hurt(event);
        Flow::Continue
    }

    fn entity_footstep(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::EntityFootstepEvent<'_>,
    ) -> Flow {
        if client::kit::steps_quietly(host) {
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    /// What the others hear of a step is sent by the server.
    fn play_level_sound_at_position(
        &self,
        host: HostSide,
        event: &mut mod_api::PlayLevelSoundAtPositionEvent<'_>,
    ) -> Flow {
        let server = matches!(host, HostSide::Server(_));
        if server && stealth::swallows(event.level, event.position, &event.sound.to_string()) {
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn play_level_sound_at_entity(
        &self,
        host: HostSide,
        event: &mut mod_api::PlayLevelSoundAtEntityEvent<'_>,
    ) -> Flow {
        let server = matches!(host, HostSide::Server(_));
        let step = server && stealth::is_step(&event.sound.to_string());
        if step && stealth::is_quiet_entity(event.entity) {
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn vanilla_game_event(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::VanillaGameEventEvent<'_>,
    ) -> Flow {
        if event.event == "minecraft:step" && event.cause.is_some_and(stealth::is_quiet) {
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn register_configs(&self, _: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        config::register(event.configs);
    }

    fn config_loading(&self, _: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        config::read(event.config);
    }

    fn config_reloading(&self, _: HostSide, event: &mut ConfigReloadingEvent<'_>) {
        config::read(event.config);
    }

    fn register_model_loaders(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterModelLoadersEvent<'_>,
    ) {
        event.loaders.push(MESH_LOADER.to_owned());
    }

    fn bake_model_loader(&self, _: &RegistrationContext, event: &mut BakeModelLoaderEvent<'_>) {
        if event.loader == MESH_LOADER {
            event.quads.extend(models::quads(event.config));
        }
    }

    fn register_entity_layers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterEntityLayersEvent<'_>,
    ) {
        client::worn::register_layers(event.layers);
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        client::tick(host);
    }

    fn render_level_stage(&self, host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
        if event.stage == RenderLevelStage::AfterWeather {
            client::rain::draw(host, event);
        }
        if event.stage == RenderLevelStage::AfterLevel {
            client::night::draw(host, event);
            client::guns::draw_path(host, event);
            client::launch::draw(host, event);
            client::grapple::draw(host, event);
            client::plot::draw_marks(host, event);
            client::strikes::draw(host, event);
            client::repair::draw(host, event);
            client::sapper::draw(host, event);
        }
    }

    fn register_render_pipelines(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterRenderPipelinesEvent<'_>,
    ) {
        client::rain::pipelines(event.pipelines);
        client::glow::pipelines(event.pipelines);
    }

    fn render_fog(&self, _: &dyn ClientHost, event: &mut RenderFogEvent<'_>) {
        client::night::fog(event);
    }

    fn compute_fog_color(&self, _: &dyn ClientHost, event: &mut ComputeFogColorEvent<'_>) {
        client::night::fog_colour(event);
    }

    fn tick_weather_effects(
        &self,
        host: &mut dyn ClientHost,
        event: &mut TickWeatherEffectsEvent<'_>,
    ) -> Flow {
        client::rain::tick(host, event)
    }

    fn render_weather(&self, _: &mut dyn ClientHost, event: &mut RenderWeatherEvent<'_>) -> Flow {
        client::rain::frame(event)
    }

    /// Snow does not settle under the mod's roofs.
    fn block_form(&self, level: &dyn LevelHost, event: &mut BlockFormEvent) -> Flow {
        let BlockPos { x, y, z, .. } = event.pos;
        let over = roofs::over([x, y, z], |at| Some(level.block_state(at)?.block()));
        if over { Flow::Cancel } else { Flow::Continue }
    }

    fn render_frame_pre(&self, host: &mut dyn ClientHost, _: &mut RenderFramePreEvent) {
        client::frame(host);
    }

    /// With a gun in hand, attack fires it and use aims it: neither hits, digs or uses anything.
    fn interaction_key_mapping_triggered(
        &self,
        host: &mut dyn ClientHost,
        event: &mut InteractionKeyMappingTriggeredEvent,
    ) -> Flow {
        // At a gun on the ground, attack fires it and use loads it, whatever is in hand.
        if client::guns::manned() {
            let fire = match event.key {
                InteractionKey::Attack => true,
                InteractionKey::Use => false,
                _ => return Flow::Continue,
            };
            // The trigger of a quick gun is held (`client::mounted`).
            let quick = client::guns::rapid().is_some();
            if event.attempt == InteractionAttempt::Press && !quick {
                client::guns::press(fire);
            }
            event.swing_hand = false;
            event.cancelled = true;
            return Flow::Cancel;
        }
        if event.key == InteractionKey::Attack && client::kit::marks() {
            if event.attempt == InteractionAttempt::Press {
                client::kit::mark(host);
            }
            event.swing_hand = false;
            event.cancelled = true;
            return Flow::Cancel;
        }
        let raises = client::kit::holds_glass(host) && !client::points_at_use(host);
        if event.key == InteractionKey::Use && raises {
            event.swing_hand = false;
            event.cancelled = true;
            return Flow::Cancel;
        }
        if client::throw::holds() {
            let soft = match event.key {
                InteractionKey::Attack => false,
                InteractionKey::Use if client::points_at_use(host) => return Flow::Continue,
                InteractionKey::Use => true,
                _ => return Flow::Continue,
            };
            if event.attempt == InteractionAttempt::Press {
                client::throw::press(soft);
            }
            event.swing_hand = false;
            event.cancelled = true;
            return Flow::Cancel;
        }
        if !client::holds_gun() {
            return Flow::Continue;
        }
        match event.key {
            InteractionKey::Attack => {
                if event.attempt == InteractionAttempt::Press {
                    client::pull_trigger();
                }
            }
            // A gun must not keep its owner from the benches.
            InteractionKey::Use if client::points_at_use(host) => return Flow::Continue,
            InteractionKey::Use => client::raise_sights(),
            _ => return Flow::Continue,
        }
        event.swing_hand = false;
        event.cancelled = true;
        Flow::Cancel
    }

    fn right_click_block(
        &self,
        host: HostSide,
        event: &mut mod_api::RightClickBlockEvent<'_>,
    ) -> Flow {
        base::clicked(host, event)
    }

    fn right_click_item(
        &self,
        host: HostSide,
        event: &mut mod_api::RightClickItemEvent<'_>,
    ) -> Flow {
        let HostSide::Client(host) = host else {
            return Flow::Continue;
        };
        if client::flags::used(host, event.click.stack, event.click.hand) {
            *event.cancellation_result = InteractionResult::Success;
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn compute_fov(&self, _: &dyn ClientHost, event: &mut ComputeFovEvent) {
        event.degrees /= client::current_zoom() as f32;
    }

    fn calculate_player_turn(&self, _: &dyn ClientHost, event: &mut CalculatePlayerTurnEvent) {
        event.mouse_sensitivity /= client::current_zoom();
    }

    fn gui_layer_pre(&self, _: &dyn ClientHost, event: &mut GuiLayerPreEvent<'_>) -> Flow {
        let crosshair = event.layer == "minecraft:crosshair" && client::hides_crosshair();
        if crosshair || client::hud::hides(event.layer) {
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn gui_render_post(&self, host: &dyn ClientHost, event: &mut GuiRenderPostEvent<'_>) {
        if !event.gui_hidden {
            client::hud::draw(host, event.batch);
        }
    }

    fn item_tooltip(&self, _: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        client::tooltip(event.stack, event.lines);
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if host.mod_screen() == Some(ID) {
            if client::flags::is_open() {
                client::flags::draw(host, event);
            } else if client::plot::is_open() {
                client::plot::draw(host, event);
            } else if client::radio::is_open() {
                client::radio::draw(host, event);
            } else if client::manual::is_open() {
                client::manual::draw(host, event);
            } else {
                client::bench::draw(host, event);
            }
        } else {
            client::kit::column(host, event);
        }
    }

    fn screen_mouse_dragged_pre(
        &self,
        _: &dyn ClientHost,
        event: &mut mod_api::ScreenMouseDraggedPreEvent<'_>,
    ) -> Flow {
        client::flags::drag(event.screen.mouse);
        Flow::Continue
    }

    fn screen_mouse_button_released_pre(
        &self,
        _: &dyn ClientHost,
        event: &mut ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        client::flags::let_go(event.screen.mouse);
        if client::kit::let_go() {
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(ID) {
            if client::kit::click(host, event.screen, event.button, event.modifiers) {
                event.cancelled = true;
                return Flow::Cancel;
            }
            return Flow::Continue;
        }
        if client::flags::is_open() {
            client::flags::click(event.screen.mouse, event.button);
        } else if client::plot::is_open() {
            client::plot::click(event.screen.mouse, event.button);
        } else if client::radio::is_open() {
            client::radio::click(event.screen.mouse, event.button);
        } else if client::manual::is_open() {
            client::manual::click(event.screen.mouse, event.button);
        } else {
            client::bench::click(event.screen.mouse, event.button, event.modifiers);
        }
        event.cancelled = true;
        Flow::Cancel
    }

    fn screen_mouse_scrolled_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(ID) {
            return Flow::Continue;
        }
        if client::flags::is_open() {
            client::flags::scroll(event.screen.mouse, event.scroll[1]);
        } else if client::plot::is_open() {
            client::plot::scroll(event.scroll[1]);
        } else if client::manual::is_open() {
            client::manual::scroll(event.screen.mouse, event.scroll[1]);
        } else {
            client::bench::scroll(event.scroll[1]);
        }
        event.cancelled = true;
        Flow::Cancel
    }

    /// The inventory key closes the screen, as it does a vanilla one's.
    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        let ours = host.mod_screen() == Some(ID);
        if ours
            && (client::flags::key(event.key, event.modifiers)
                || client::plot::key(host, event.key)
                || client::manual::key(event.key))
        {
            event.cancelled = true;
            return Flow::Cancel;
        }
        if host.mod_screen() == Some(ID) && client::bench::closes(host, event.key) {
            client::flags::ask_close();
            client::plot::ask_close();
            client::bench::ask_close();
            client::radio::ask_close();
            client::manual::ask_close();
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn screen_char_typed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenCharTypedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(ID) {
            return Flow::Continue;
        }
        if client::plot::is_open() {
            client::plot::typed(event.c);
        } else if client::manual::is_open() {
            client::manual::typed(event.c);
        } else {
            return Flow::Continue;
        }
        event.cancelled = true;
        Flow::Cancel
    }

    /// At a gun on the ground, the wheel takes the next kind of shell. Behind binoculars, the next
    /// kind of mark.
    fn mouse_scrolling(
        &self,
        host: &mut dyn ClientHost,
        event: &mut mod_api::MouseScrollingEvent,
    ) -> Flow {
        if client::kit::marks() {
            client::kit::turn(host, -event.accumulated[1].signum());
            event.cancelled = true;
            return Flow::Cancel;
        }
        if !client::guns::manned() {
            return Flow::Continue;
        }
        client::guns::turn(-event.accumulated[1].signum());
        event.cancelled = true;
        Flow::Cancel
    }

    fn render_hand(&self, host: &dyn ClientHost, event: &mut RenderHandEvent<'_, '_>) -> Flow {
        if event.render.hand == Hand::Main {
            client::ski::draw_own(host, &mut *event.draw);
            client::kit::draw_own(host, &mut *event.draw);
        }
        let empty = client::grapple::is_out(event.render.hand);
        if empty || client::kit::looks() || client::guns::rapid().is_some() {
            event.cancelled = true;
            return Flow::Cancel;
        }
        client::hand::render(host, event)
    }
}
