//! The messages between client and server. The client only asks; the server decides.

use std::sync::OnceLock;

use mod_api::{IPayloadContext, PayloadCodec, PayloadId, Registrar, ToClient, ToServer};

use crate::{client, server};

/// The gun in `slot` was taken in hand, so its draw time starts.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Draw {
    pub slot: u8,
}

/// The trigger was pulled. `slot` is the hotbar slot fired from: a shot that arrives after the
/// player changed items is dropped.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Shoot {
    pub slot: u8,
    pub yaw: f32,
    pub pitch: f32,
    pub aiming: bool,
}

/// Start a reload, or cut one short.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Reload {
    pub slot: u8,
    pub start: bool,
}

/// This player's shot hit something living.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Hit {
    pub head: bool,
    pub kill: bool,
}

/// A phase of this player's reload began.
#[derive(Debug, Clone, PayloadCodec)]
pub struct ReloadPhase {
    /// One of the `PHASE_` numbers.
    pub phase: u8,
    /// The rounds going in, for `PHASE_LOAD`.
    pub count: u8,
    pub ticks: u16,
}

pub const PHASE_DONE: u8 = 0;
pub const PHASE_OPEN: u8 = 1;
pub const PHASE_LOAD: u8 = 2;
pub const PHASE_CLOSE: u8 = 3;

pub struct Channels {
    pub draw: ToServer<Draw>,
    pub shoot: ToServer<Shoot>,
    pub reload: ToServer<Reload>,
    pub hit: ToClient<Hit>,
    pub reload_phase: ToClient<ReloadPhase>,
}

static CHANNELS: OnceLock<Channels> = OnceLock::new();

pub fn channels() -> Option<&'static Channels> {
    CHANNELS.get()
}

pub fn register(r: &mut dyn Registrar) {
    fn on_server(
        cx: &mut dyn IPayloadContext,
        act: impl FnOnce(&mut dyn mod_api::ServerHost, mod_api::PlayerRef),
    ) -> Result<(), String> {
        let player = cx.player().map_err(|e| format!("{e:?}"))?;
        let host = cx.server_host().map_err(|e| format!("{e:?}"))?;
        act(host, player);
        Ok(())
    }
    let id = |path: &str| PayloadId(format!("{}:{path}", crate::ID).into());
    let mut payloads = r.payload_handlers();
    // Raise this when a message changes, so an old client is told instead of misread.
    let mut v = payloads.registrar("1");
    let draw = v.play_to_server_typed::<Draw>(id("draw"), |m, cx| {
        on_server(cx, |host, player| server::draw(host, player, m.slot))
    });
    let shoot = v.play_to_server_typed::<Shoot>(id("shoot"), |m, cx| {
        on_server(cx, |host, player| server::shoot(host, player, &m))
    });
    let reload = v.play_to_server_typed::<Reload>(id("reload"), |m, cx| {
        on_server(cx, |host, player| server::reload(host, player, &m))
    });
    let hit = v.play_to_client_typed::<Hit>(id("hit"), |m, _| {
        client::on_hit(&m);
        Ok(())
    });
    let reload_phase = v.play_to_client_typed::<ReloadPhase>(id("reload_phase"), |m, _| {
        client::on_reload_phase(&m);
        Ok(())
    });
    let _ = CHANNELS.set(Channels {
        draw,
        shoot,
        reload,
        hit,
        reload_phase,
    });
}
