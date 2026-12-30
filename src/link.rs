//! What Trenchline can ask of a vehicle of another mod. Motorworks has this same trait: the same names,
//! arguments and answers in the same order, or the game refuses to connect the two.

use mod_api::{EntityCapabilityKey, ServerHost};

/// How a vehicle is struck.
pub const BULLET: u8 = 0;
/// A solid or armour-piercing shell, or a shaped charge.
pub const SHELL: u8 = 1;
/// Flames, once for each time they burn.
pub const FIRE: u8 = 2;
/// A blow by hand.
pub const BLOW: u8 = 3;

/// What came of it.
pub const NOTHING: u8 = 0;
/// The armour held.
pub const BOUNCED: u8 = 1;
pub const HURT: u8 = 2;
/// This one made it a wreck, or destroyed it.
pub const WRECKED: u8 = 3;

/// Answered by the entity `motorworks:car`, a vehicle that stands, and by `minecraft:player` for one
/// who drives. Places are in the world, in blocks. Harm is in the game's points, as to a player.
/// `by` is the player who did it, or 0.
#[mod_api::extension]
pub trait Vehicle: Send + Sync {
    /// How far along the way from `from` to `to` the hull is met, 0 to 1. None when it is missed.
    fn meets(&self, host: &mut dyn ServerHost, from: [f64; 3], to: [f64; 3]) -> Option<f64>;
    /// Something struck the hull at `at`, flying along `way`. `pierce` is the steel it goes through,
    /// in millimetres.
    #[allow(clippy::too_many_arguments)]
    fn struck(
        &self,
        host: &mut dyn ServerHost,
        at: [f64; 3],
        way: [f64; 3],
        kind: u8,
        harm: f64,
        pierce: f64,
        by: u128,
    ) -> u8;
    /// A blast at `at` that does `harm` in its middle and none at `radius`.
    fn blast(
        &self,
        host: &mut dyn ServerHost,
        at: [f64; 3],
        harm: f64,
        radius: f64,
        by: u128,
    ) -> u8;
    /// In tonnes, for mines that wait for something heavy.
    fn weight(&self, host: &mut dyn ServerHost) -> f64;
}

pub const VEHICLE: EntityCapabilityKey<dyn Vehicle> =
    EntityCapabilityKey::extension("motorworks:vehicle");

/// No part of a vehicle is further than this from its entity, in blocks.
pub const REACH: f64 = 5.0;
