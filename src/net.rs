//! The messages between client and server. The client only asks; the server decides.

use std::sync::OnceLock;

use mod_api::{IPayloadContext, PayloadCodec, PayloadId, Registrar, ToClient, ToServer};

use crate::flags::Saved;
use crate::spotting::Ask;
use crate::{battery, bench, client, doors, flags, kit, radio, server, spotting, thrown, uniform};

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
    /// With the pistol in the other hand.
    pub off: bool,
}

/// Start a reload, or cut one short.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Reload {
    pub slot: u8,
    pub start: bool,
}

/// A thrust with the bayonet.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Stab {
    pub slot: u8,
}

/// The pin of the grenade in hand was pulled.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Prime {
    pub slot: u8,
}

/// The primed grenade is let go.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Throw {
    pub yaw: f32,
    pub pitch: f32,
    /// A short throw.
    pub soft: bool,
}

/// The flare pistol's trigger was pulled.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Fire {
    pub slot: u8,
    pub yaw: f32,
    pub pitch: f32,
}

/// Where a block is.
#[derive(Debug, Clone, Copy, PartialEq, PayloadCodec)]
pub struct BlockAt {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl From<[i32; 3]> for BlockAt {
    fn from([x, y, z]: [i32; 3]) -> Self {
        Self { x, y, z }
    }
}

impl From<BlockAt> for [i32; 3] {
    fn from(b: BlockAt) -> Self {
        [b.x, b.y, b.z]
    }
}

/// Make something at the Weapon Station.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Craft {
    pub at: BlockAt,
    /// Its place in the recipes.
    pub recipe: u16,
    pub times: u8,
}

/// What a player painted: on the flag in the hand, or on one that stands somewhere.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Paint {
    pub at: Option<BlockAt>,
    /// The hotbar slot of the flag in the hand.
    pub slot: u8,
    pub upright: bool,
    pub big: bool,
    /// As `engine::design` packs it.
    pub packed: Vec<u8>,
}

/// A flag's picture, as `engine::design` packs it.
#[derive(Debug, Clone, PartialEq, PayloadCodec)]
pub struct Picture {
    pub upright: bool,
    pub packed: Vec<u8>,
}

impl Picture {
    pub fn of(saved: &Saved) -> Self {
        Self {
            upright: saved.upright,
            packed: saved.packed.clone(),
        }
    }

    pub fn saved(&self) -> Saved {
        Saved {
            upright: self.upright,
            big: false,
            packed: self.packed.clone(),
        }
    }
}

/// Make a uniform at the Weapon Station.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Sew {
    pub at: BlockAt,
    /// As in `engine::sewing::Order`.
    pub cuts: Vec<u8>,
    pub colours: Vec<u8>,
    /// For the sleeves.
    pub badge: Option<Picture>,
}

/// A piece of clothing on a player.
#[derive(Debug, Clone, PartialEq, PayloadCodec)]
pub struct Worn {
    /// Its place in `CLOTHES`, or -1.
    pub piece: i32,
    pub tint: i32,
}

/// What another player wears. Their game alone is told of it.
#[derive(Debug, Clone, PartialEq, PayloadCodec)]
pub struct Dress {
    /// The player's number in this level.
    pub who: i32,
    /// On chest, legs and feet.
    pub worn: Vec<Worn>,
    pub badge: Option<Picture>,
}

/// Put an attachment on the gun in hand, or take it off, at the Attachment Bench.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Fit {
    pub at: BlockAt,
    pub slot: u8,
    /// Its place in the attachments.
    pub part: u8,
    pub on: bool,
}

/// Open the window with what the player wears.
#[derive(Debug, Clone, PayloadCodec)]
pub struct OpenGear {
    /// The backpack instead, if there is one.
    pub pack: bool,
}

/// A click on a slot of the gear beside the inventory.
#[derive(Debug, Clone, PayloadCodec)]
pub struct GearClick {
    pub slot: u8,
    pub right: bool,
    pub shift: bool,
    /// `slot` is one of the inventory instead, and what is there is to be worn.
    pub from_inventory: bool,
}

/// Open the parachute, or let go of it.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Chute {
    pub open: bool,
}

/// This player opened a bench.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Open {
    pub at: BlockAt,
    /// One of the `OPEN_` numbers.
    pub kind: u8,
}

pub const OPEN_STATION: u8 = 0;
pub const OPEN_BENCH: u8 = 1;
pub const OPEN_PRESS: u8 = 2;

/// The gunner works the gun.
#[derive(Debug, Clone, PayloadCodec)]
pub struct WorkGun {
    /// One of the `GUN_` numbers.
    pub what: u8,
    /// The shell to load, by its place in `SHELLS`.
    pub kind: u8,
}

pub const GUN_FIRE: u8 = 0;
pub const GUN_LOAD: u8 = 1;
/// Throw the shells high, or flat again.
pub const GUN_ARC: u8 = 2;
/// Aim where the gunner looks again.
pub const GUN_BY_EYE: u8 = 3;
/// The trigger of a gun that goes on firing is held, or let go.
pub const GUN_HOLD: u8 = 4;
pub const GUN_REST: u8 = 5;

/// Lay the gun on a place, or on something that the radar sees.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Lay {
    pub x: i32,
    pub z: i32,
    /// Its number in this level, or -1.
    pub who: i32,
}

/// Mark what the player looks at through binoculars, or what the radar at hand sees.
#[derive(Debug, Clone, PayloadCodec)]
pub struct MarkIt {
    /// Its number in this level, or `LOOKED_AT` or `NO_MARKS`.
    pub who: i32,
    /// One of `spotting`'s kinds of marks.
    pub kind: u8,
}

/// What the player looks at through binoculars.
pub const LOOKED_AT: i32 = -1;
/// Take all marks of this player away.
pub const NO_MARKS: i32 = -2;

/// The player looks at a radar's screen, or no longer.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Watch {
    pub on: bool,
}

/// Something the radar sees.
#[derive(Debug, Clone, PartialEq, PayloadCodec)]
pub struct Blip {
    /// One of `spotting`'s kinds.
    pub kind: u8,
    /// Its number in this level, or -1.
    pub who: i32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    /// Blocks a tick.
    pub vx: f32,
    pub vz: f32,
}

/// A target that someone marked.
#[derive(Debug, Clone, PartialEq, PayloadCodec)]
pub struct Mark {
    /// Its own number, for the radio.
    pub id: i32,
    /// One of `spotting`'s kinds of marks.
    pub kind: u8,
    /// Whether this player marked it.
    pub mine: bool,
    /// What it is, or nothing for a place.
    pub name: String,
    pub who: i32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    /// Who marked it.
    pub by: String,
}

/// What is known of the enemy.
#[derive(Debug, Clone, Default, PartialEq, PayloadCodec)]
pub struct Known {
    /// There is a radar at hand, here.
    pub radar: Option<BlockAt>,
    pub blips: Vec<Blip>,
    pub marks: Vec<Mark>,
}

/// This player took hold of a gun that stands on the ground, or loads it, or let go of it.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Crew {
    pub on: bool,
    pub at: BlockAt,
    /// They load for the one who aims.
    pub loads: bool,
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
    /// Of the pistol in the other hand.
    pub off: bool,
}

pub const PHASE_DONE: u8 = 0;
pub const PHASE_OPEN: u8 = 1;
pub const PHASE_LOAD: u8 = 2;
pub const PHASE_CLOSE: u8 = 3;

/// Over the radio: one of `radio::WORDS`, or after those, of `radio::MISSIONS`.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Call {
    pub what: u8,
    /// The mark to call it on, or -1 for what the player looks at.
    pub mark: i32,
}

/// The observer wants the next round of their guns so many blocks further right and further away.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Correct {
    pub right: i16,
    pub add: i16,
}

/// How many guns answer this player's radio, and the shells they have.
#[derive(Debug, Clone, Copy, Default, PartialEq, PayloadCodec)]
pub struct Battery {
    pub guns: i32,
    pub shells: i32,
}

/// Something that was called in and is on its way.
#[derive(Debug, Clone, PartialEq, PayloadCodec)]
pub struct Strike {
    /// By its place in `radio::MISSIONS`.
    pub what: u8,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub wide: f32,
    /// Ticks until it is there. Below 0 while it comes down.
    pub left: i32,
}

/// All that is on its way for this player's side.
#[derive(Debug, Clone, Default, PartialEq, PayloadCodec)]
pub struct Strikes {
    pub all: Vec<Strike>,
}

/// Something went off, at this place and this strong.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Boom {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub power: f32,
}

/// The fire at the muzzle of someone else's gun.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Flash {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    /// 1 for a rifle.
    pub power: f32,
}

/// One burst of a flamethrower: from the wand, this way, this far.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Jet {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub dx: f32,
    pub dy: f32,
    pub dz: f32,
    pub far: f32,
}

/// A flare in the air.
#[derive(Debug, Clone, PartialEq, PayloadCodec)]
pub struct GlowAt {
    pub id: u16,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub r: u8,
    pub g: u8,
    pub b: u8,
    /// It burns at its full height, and drifts down.
    pub lit: bool,
}

/// All the flares near this player.
#[derive(Debug, Clone, Default, PartialEq, PayloadCodec)]
pub struct Glows {
    pub all: Vec<GlowAt>,
}

/// How thick the mist is, 0 to 255.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Air {
    pub mist: u8,
}

/// A block that a blast broke, and whether the player can pay for a new one.
#[derive(Debug, Clone, PartialEq, PayloadCodec)]
pub struct Gap {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub paid: bool,
}

/// What is broken near a player with a Pioneer Hammer.
#[derive(Debug, Clone, Default, PartialEq, PayloadCodec)]
pub struct Broken {
    pub cells: Vec<Gap>,
}

/// Turn the gun's lever: single shots or automatic.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Lever {
    pub slot: u8,
}

/// Open or shut the door that the player looks at.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Door {}

/// Unload the gun, and load the next kind of round.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Swap {
    pub slot: u8,
}

/// Lie down, or stand up.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Lie {
    pub down: bool,
}

/// The screen of a bench was closed.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Leave {
    pub at: BlockAt,
}

/// Another player, or this one, lies on the ground.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Lies {
    /// The player's number in this level.
    pub who: i32,
    pub down: bool,
    /// Wounded, and unable to do anything but crawl.
    pub hurt: bool,
}

/// A player sits at a gun on the ground, or got up.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Sits {
    /// The player's number in this level.
    pub who: i32,
    pub on: bool,
    pub at: BlockAt,
}

/// A player lies on a stretcher, with the head this way.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Borne {
    /// The player's number in this level.
    pub who: i32,
    pub yaw: f32,
}

/// How the player holds a pistol: 0 has none in hand, 1 holds one, 2 looks over its sights. The
/// others' games are not told what is in a hand.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Aim {
    pub hold: u8,
}

/// Another player does.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Aims {
    pub who: i32,
    pub hold: u8,
}

/// A bullet's way, for those it passes and those who see its trace.
#[derive(Debug, Clone, PayloadCodec)]
pub struct Streak {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub dx: f32,
    pub dy: f32,
    pub dz: f32,
    pub far: f32,
    pub glows: bool,
    /// The colour of its trace, by its place in `engine::load::TRACES`.
    pub tint: u8,
    /// This player fired it.
    pub mine: bool,
}

pub struct Channels {
    pub draw: ToServer<Draw>,
    pub shoot: ToServer<Shoot>,
    pub reload: ToServer<Reload>,
    pub stab: ToServer<Stab>,
    pub prime: ToServer<Prime>,
    pub throw: ToServer<Throw>,
    pub flare: ToServer<Fire>,
    /// A rifle grenade, from the cup on the rifle in hand.
    pub lob: ToServer<Fire>,
    pub craft: ToServer<Craft>,
    pub paint: ToServer<Paint>,
    pub sew: ToServer<Sew>,
    pub dress: ToClient<Dress>,
    pub fit: ToServer<Fit>,
    pub work_gun: ToServer<WorkGun>,
    pub lay: ToServer<Lay>,
    pub mark: ToServer<MarkIt>,
    pub watch: ToServer<Watch>,
    pub known: ToClient<Known>,
    pub gear: ToServer<OpenGear>,
    pub gear_click: ToServer<GearClick>,
    pub chute: ToServer<Chute>,
    pub call: ToServer<Call>,
    pub swap: ToServer<Swap>,
    pub lever: ToServer<Lever>,
    pub door: ToServer<Door>,
    pub lie: ToServer<Lie>,
    pub leave: ToServer<Leave>,
    pub aim: ToServer<Aim>,
    pub aims: ToClient<Aims>,
    pub sits: ToClient<Sits>,
    pub borne: ToClient<Borne>,
    pub streak: ToClient<Streak>,
    pub lies: ToClient<Lies>,
    pub crew: ToClient<Crew>,
    pub strikes: ToClient<Strikes>,
    pub boom: ToClient<Boom>,
    pub flash: ToClient<Flash>,
    pub jet: ToClient<Jet>,
    pub glows: ToClient<Glows>,
    pub air: ToClient<Air>,
    pub broken: ToClient<Broken>,
    pub battery: ToClient<Battery>,
    pub correct: ToServer<Correct>,
    pub open: ToClient<Open>,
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
    let id = |path: &str| PayloadId(format!("{}:{path}", crate::ID));
    let mut payloads = r.payload_handlers();
    // Raise this when a message changes, so an old client is told instead of misread.
    let mut v = payloads.registrar("24");
    let draw = v.play_to_server_typed::<Draw>(id("draw"), |m, cx| {
        on_server(cx, |host, player| server::draw(host, player, m.slot))
    });
    let shoot = v.play_to_server_typed::<Shoot>(id("shoot"), |m, cx| {
        on_server(cx, |host, player| server::shoot(host, player, &m))
    });
    let reload = v.play_to_server_typed::<Reload>(id("reload"), |m, cx| {
        on_server(cx, |host, player| server::reload(host, player, &m))
    });
    let stab = v.play_to_server_typed::<Stab>(id("stab"), |m, cx| {
        on_server(cx, |host, player| server::stab(host, player, m.slot))
    });
    let prime = v.play_to_server_typed::<Prime>(id("prime"), |m, cx| {
        on_server(cx, |host, player| thrown::prime(host, player, &m))
    });
    let throw = v.play_to_server_typed::<Throw>(id("throw"), |m, cx| {
        on_server(cx, |host, player| thrown::throw(host, player, &m))
    });
    let flare = v.play_to_server_typed::<Fire>(id("flare"), |m, cx| {
        on_server(cx, |host, player| thrown::fire_flare(host, player, &m))
    });
    let lob = v.play_to_server_typed::<Fire>(id("lob"), |m, cx| {
        on_server(cx, |host, player| thrown::lob(host, player, &m))
    });
    let craft = v.play_to_server_typed::<Craft>(id("craft"), |m, cx| {
        on_server(cx, |host, player| bench::craft(host, player, &m))
    });
    let fit = v.play_to_server_typed::<Fit>(id("fit"), |m, cx| {
        on_server(cx, |host, player| bench::fit(host, player, &m))
    });
    let paint = v.play_to_server_typed::<Paint>(id("paint"), |m, cx| {
        on_server(cx, |_, player| flags::asked(player, m))
    });
    let sew = v.play_to_server_typed::<Sew>(id("sew"), |m, cx| {
        on_server(cx, |_, player| uniform::asked(player, m))
    });
    let dress = v.play_to_client_typed::<Dress>(id("dress"), |m, _| {
        client::worn::on_dress(&m);
        Ok(())
    });
    let work_gun = v.play_to_server_typed::<WorkGun>(id("work_gun"), |m, cx| {
        on_server(cx, |_, player| spotting::asked(player, Ask::Work(m)))
    });
    let lay = v.play_to_server_typed::<Lay>(id("lay"), |m, cx| {
        on_server(cx, |_, player| spotting::asked(player, Ask::Lay(m)))
    });
    let mark = v.play_to_server_typed::<MarkIt>(id("mark"), |m, cx| {
        on_server(cx, |_, player| spotting::asked(player, Ask::Mark(m)))
    });
    let watch = v.play_to_server_typed::<Watch>(id("watch"), |m, cx| {
        on_server(cx, |host, player| spotting::watch(host, player, m.on))
    });
    let known = v.play_to_client_typed::<Known>(id("known"), |m, _| {
        client::plot::on_known(m);
        Ok(())
    });
    let gear = v.play_to_server_typed::<OpenGear>(id("gear"), |m, cx| {
        on_server(cx, |host, player| kit::open(host, player, m.pack))
    });
    let gear_click = v.play_to_server_typed::<GearClick>(id("gear_click"), |m, cx| {
        on_server(cx, |_, player| kit::asked(player, m))
    });
    let chute = v.play_to_server_typed::<Chute>(id("chute"), |m, cx| {
        on_server(cx, |_, player| kit::pulled(player, m.open))
    });
    let call = v.play_to_server_typed::<Call>(id("call"), |m, cx| {
        on_server(cx, |_, player| radio::asked(player, m))
    });
    let lever = v.play_to_server_typed::<Lever>(id("lever"), |m, cx| {
        on_server(cx, |host, player| server::lever(host, player, m.slot))
    });
    let door = v.play_to_server_typed::<Door>(id("door"), |_, cx| {
        on_server(cx, |_, player| doors::asked(player))
    });
    let swap = v.play_to_server_typed::<Swap>(id("swap"), |m, cx| {
        on_server(cx, |host, player| server::swap(host, player, m.slot))
    });
    let lie = v.play_to_server_typed::<Lie>(id("lie"), |m, cx| {
        on_server(cx, |host, player| server::lie(host, player, m.down))
    });
    let leave = v.play_to_server_typed::<Leave>(id("leave"), |m, cx| {
        on_server(cx, |_, player| bench::left(player, m.at.into()))
    });
    let aim = v.play_to_server_typed::<Aim>(id("aim"), |m, cx| {
        on_server(cx, |host, player| server::aims(host, player, m.hold))
    });
    let aims = v.play_to_client_typed::<Aims>(id("aims"), |m, _| {
        client::body::on_aims(&m);
        Ok(())
    });
    let borne = v.play_to_client_typed::<Borne>(id("borne"), |m, _| {
        client::body::on_borne(&m);
        Ok(())
    });
    let sits = v.play_to_client_typed::<Sits>(id("sits"), |m, _| {
        client::body::on_sits(&m);
        Ok(())
    });
    let streak = v.play_to_client_typed::<Streak>(id("streak"), |m, _| {
        client::shots::on_streak(m);
        Ok(())
    });
    let lies = v.play_to_client_typed::<Lies>(id("lies"), |m, _| {
        client::prone::on_lies(&m);
        Ok(())
    });
    let crew = v.play_to_client_typed::<Crew>(id("crew"), |m, _| {
        client::guns::on_crew(&m);
        Ok(())
    });
    let strikes = v.play_to_client_typed::<Strikes>(id("strikes"), |m, _| {
        client::strikes::on_strikes(m);
        Ok(())
    });
    let battery = v.play_to_client_typed::<Battery>(id("battery"), |m, _| {
        client::kit::on_battery(m);
        Ok(())
    });
    let correct = v.play_to_server_typed::<Correct>(id("correct"), |m, cx| {
        on_server(cx, |_, player| battery::asked(player, m))
    });
    let broken = v.play_to_client_typed::<Broken>(id("broken"), |m, _| {
        client::repair::on_broken(m);
        Ok(())
    });
    let boom = v.play_to_client_typed::<Boom>(id("boom"), |m, _| {
        client::night::on_boom(&m);
        client::blast::on_boom(m);
        Ok(())
    });
    let flash = v.play_to_client_typed::<Flash>(id("flash"), |m, _| {
        client::night::on_flash(&m);
        Ok(())
    });
    let jet = v.play_to_client_typed::<Jet>(id("jet"), |m, _| {
        client::flame::on_jet(m);
        Ok(())
    });
    let glows = v.play_to_client_typed::<Glows>(id("glows"), |m, _| {
        client::night::on_glows(m);
        Ok(())
    });
    let air = v.play_to_client_typed::<Air>(id("air"), |m, _| {
        client::night::on_air(&m);
        Ok(())
    });
    let open = v.play_to_client_typed::<Open>(id("open"), |m, _| {
        client::bench::ask_open(&m);
        Ok(())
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
        stab,
        prime,
        throw,
        flare,
        lob,
        craft,
        fit,
        paint,
        sew,
        dress,
        work_gun,
        lay,
        mark,
        watch,
        known,
        gear,
        gear_click,
        chute,
        call,
        swap,
        lever,
        door,
        lie,
        leave,
        aim,
        aims,
        sits,
        borne,
        streak,
        lies,
        crew,
        strikes,
        boom,
        flash,
        jet,
        glows,
        air,
        broken,
        battery,
        correct,
        open,
        hit,
        reload_phase,
    });
}
