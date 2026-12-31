//! How a player's body is held as others see it: a pistol in one hand at arm's length, and a gunner
//! in the seat of the gun.

use std::collections::HashMap;
use std::f32::consts::FRAC_PI_2;
use std::sync::{LazyLock, Mutex, MutexGuard};

use mod_api::{ClientHost, EquipmentSlot, HumanoidPart, LivingRef, PartPose, SetPlayerPoseEvent};

use super::guns;
use crate::engine::artillery::Piece;
use crate::items;
use crate::net::{self, Aim, Aims, Borne, Sits};

/// Model pixels to a block, as a player is drawn.
const PIXELS: f64 = 16.0 / 0.9375;
/// How high the hips are over the feet, and how thick a thigh is under them, in blocks.
const HIPS: f64 = 12.0 / PIXELS;
const THIGH: f64 = 2.0 / PIXELS;
/// How one with a pistol in each hand holds them, as `Aims` has it.
const PAIR: u8 = 3;
/// Ticks after which one whom the server no longer names has left the gun.
const FORGET: u32 = 100;
/// How near a gun one must be to be drawn at it, in blocks.
const NEAR: f64 = 6.0;

#[derive(Default)]
struct State {
    ticks: u32,
    /// By the game's number for the player: the gun, and when it was last said.
    sits: HashMap<u32, ([i32; 3], u32)>,
    /// Who lies on a stretcher.
    borne: HashMap<u32, Lies>,
    /// Who holds a pistol: how, as in `Aims`, and when it was last said.
    pistols: HashMap<u32, (u8, u32)>,
    /// What the server was told of this player, and when.
    told: (u8, u32),
}

/// How a stretcher is turned: where it was drawn last, where it is, and when that was said.
struct Lies {
    shown: f64,
    yaw: f64,
    said: u32,
}

/// The canvas is this high above the feet that the game gives one who rides a stretcher:
/// `hospital::RAISED` above it, less the way down to a seat.
const ON_CANVAS: f64 = 0.6 - crate::hospital::RAISED;

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn on_borne(m: &Borne) {
    let mut st = state();
    let (yaw, said) = (f64::from(m.yaw), st.ticks);
    let lies = st.borne.entry(m.who as u32).or_insert(Lies {
        shown: yaw,
        yaw,
        said,
    });
    (lies.yaw, lies.said) = (yaw, said);
}

pub fn on_sits(m: &Sits) {
    let mut st = state();
    let now = st.ticks;
    if m.on {
        let at = [m.at.x, m.at.y, m.at.z];
        st.sits.insert(m.who as u32, (at, now));
    } else {
        st.sits.remove(&(m.who as u32));
    }
}

pub fn on_aims(m: &Aims) {
    let mut st = state();
    let now = st.ticks;
    if m.hold > 0 {
        st.pistols.insert(m.who as u32, (m.hold, now));
    } else {
        st.pistols.remove(&(m.who as u32));
    }
}

/// Once a tick.
pub fn tick(host: &mut dyn ClientHost) {
    let Some(me) = host.local_player() else {
        *state() = State::default(); // the world was left
        return;
    };
    let id = me.entity().id();
    let hold = match pistol(host, id, EquipmentSlot::MainHand) {
        false => 0,
        true if pistol(host, id, EquipmentSlot::OffHand) => PAIR,
        true if super::aims() => 2,
        true => 1,
    };
    let tell = {
        let mut st = state();
        st.ticks = st.ticks.wrapping_add(1);
        let now = st.ticks;
        st.sits
            .retain(|_, (_, said)| now.wrapping_sub(*said) < FORGET);
        st.borne
            .retain(|_, b| now.wrapping_sub(b.said) < crate::hospital::SAYS as u32 * 3);
        for b in st.borne.values_mut() {
            b.shown += crate::engine::artillery::wrap(b.yaw - b.shown) * 0.5;
        }
        st.pistols
            .retain(|_, (_, said)| now.wrapping_sub(*said) < FORGET);
        if hold > 0 {
            st.pistols.insert(id, (hold, now));
        } else {
            st.pistols.remove(&id);
        }
        // Said again now and then, for those who came since.
        let (last, when) = st.told;
        let tell = last != hold || (hold > 0 && now.wrapping_sub(when) >= FORGET / 3);
        if tell {
            st.told = (hold, now);
        }
        tell
    };
    if tell && let Some(ch) = net::channels() {
        let _ = ch.aim.send(host, &Aim { hold });
    }
}

fn pistol(host: &dyn ClientHost, id: u32, hand: EquipmentSlot) -> bool {
    let hand = host
        .entity(id)
        .and_then(|e| LivingRef::new(e).equipment(host, hand));
    let gun = hand.as_ref().and_then(items::gun);
    gun.is_some_and(|g| g.base.pairs())
}

/// Where one who works a gun sits: how far behind the middle, and how high over the ground.
struct Seat {
    back: f64,
    high: f64,
}

/// As in tools/models/artillery.py. The machine guns have no seat: one sits on the ground.
fn seat(piece: &Piece) -> Option<Seat> {
    piece.rapid?;
    let (back, high) = match piece.id {
        "flak_38" => (0.93, 0.54),
        "bofors" => (0.46, 0.6),
        _ => (1.0, 0.0),
    };
    Some(Seat { back, high })
}

/// How the whole model moves from the feet to the seat, for one who faces `body` where the gun
/// points to `yaw`. `to` is from the feet, in blocks.
fn root(to: [f64; 3], body: f64, yaw: f64) -> PartPose {
    let (sin, cos) = body.to_radians().sin_cos();
    // The model's +x is the player's left, its front is -z, and +y is down.
    let left = to[0] * cos + to[2] * sin;
    let front = -to[0] * sin + to[2] * cos;
    let at = [left, -to[1], -front].map(|v| (v * PIXELS) as f32);
    let mut pose = PartPose::ZERO.translated(at[0], at[1], at[2]);
    let turn = crate::engine::artillery::wrap(yaw - body);
    pose.y_rot = turn.to_radians() as f32;
    pose
}

pub fn pose(host: &dyn ClientHost, event: &mut SetPlayerPoseEvent<'_>) {
    let id = event.player.id;
    let (sits, pistol) = {
        let st = state();
        let sits = st.sits.get(&id).map(|(at, _)| *at);
        (sits, st.pistols.get(&id).map(|(hold, _)| *hold))
    };
    if let Some(pos) = sits
        && sit(host, event, pos).is_some()
    {
        return;
    }
    if carried(host, event).is_some() {
        return;
    }
    if let Some(how) = pistol {
        hold(host, event, how);
    }
}

fn set(event: &mut SetPlayerPoseEvent<'_>, part: HumanoidPart, turned: [f32; 3]) {
    if let Some(mut rest) = event.pose.at_rest(part) {
        [rest.x_rot, rest.y_rot, rest.z_rot] = turned;
        let _ = event.pose.set(part, rest);
    }
}

fn sit(host: &dyn ClientHost, event: &mut SetPlayerPoseEvent<'_>, pos: [i32; 3]) -> Option<()> {
    let (piece, [yaw, up]) = guns::seen(host, pos)?;
    let seat = seat(piece)?;
    let feet = event.player_ref.entity().position(host)?;
    let (sin, cos) = yaw.to_radians().sin_cos();
    let at = [
        f64::from(pos[0]) + 0.5 + sin * seat.back,
        f64::from(pos[1]) + seat.high + THIGH - HIPS,
        f64::from(pos[2]) + 0.5 - cos * seat.back,
    ];
    let to: [f64; 3] = std::array::from_fn(|i| at[i] - feet[i]);
    if to.iter().map(|v| v * v).sum::<f64>() > NEAR * NEAR {
        return None;
    }
    let _ = event
        .pose
        .set_root(root(to, f64::from(event.player.body_yaw), yaw));
    let up = up.to_radians() as f32;
    set(event, HumanoidPart::Body, [0.0; 3]);
    set(event, HumanoidPart::Head, [-up * 0.7, 0.0, 0.0]);
    let raised = seat.high > 0.0;
    // Down to the hand wheels, or level to the grips behind the breech.
    let (reach, apart) = if raised { (-0.95, 0.12) } else { (-1.3, 0.1) };
    set(event, HumanoidPart::RightArm, [reach, -apart, 0.0]);
    set(event, HumanoidPart::LeftArm, [reach, apart, 0.0]);
    for (part, side) in [(HumanoidPart::RightLeg, 1.0), (HumanoidPart::LeftLeg, -1.0)] {
        let (thigh, spread, knee) = if raised {
            (-1.4, 0.3, 1.0)
        } else {
            (-FRAC_PI_2 - 0.25, 0.42, 0.5)
        };
        set(event, part, [thigh, spread * side, 0.0]);
        let _ = event.pose.set_bend(part, 0.0, knee);
    }
    Some(())
}

/// One on a stretcher lies on their back, the head to the front. The game does not tell where a stretcher is,
/// so the server says how it is turned.
fn carried(host: &dyn ClientHost, event: &mut SetPlayerPoseEvent<'_>) -> Option<()> {
    let yaw = state().borne.get(&event.player.id).map(|b| b.shown)?;
    event.player_ref.entity().vehicle(host)?;
    let (sin, cos) = yaw.to_radians().sin_cos();
    // It turns about the hips, which lie this much nearer to the feet than its middle.
    let hips = 4.0 / PIXELS;
    let to = [sin * hips, ON_CANVAS + 1.7 / PIXELS - HIPS, -cos * hips];
    let mut whole = root(to, f64::from(event.player.body_yaw), yaw + 180.0);
    whole.x_rot = -FRAC_PI_2;
    let _ = event.pose.set_root(whole);
    set(event, HumanoidPart::Body, [0.0; 3]);
    set(event, HumanoidPart::Head, [0.12, 0.25, 0.0]);
    // One hand on the wound.
    set(event, HumanoidPart::RightArm, [-0.55, -0.6, 0.0]);
    set(event, HumanoidPart::LeftArm, [0.0, 0.0, -0.12]);
    for (part, side) in [(HumanoidPart::RightLeg, 1.0), (HumanoidPart::LeftLeg, -1.0)] {
        set(event, part, [0.0, 0.12 * side, 0.03 * side]);
    }
    Some(())
}

/// One hand holds a pistol straight out. The other steadies it when aiming.
fn hold(host: &dyn ClientHost, event: &mut SetPlayerPoseEvent<'_>, how: u8) {
    let left = host.gui_options().main_hand_left && event.who.local;
    let (gun, other, side) = if left {
        (HumanoidPart::LeftArm, HumanoidPart::RightArm, -1.0)
    } else {
        (HumanoidPart::RightArm, HumanoidPart::LeftArm, 1.0)
    };
    let up = event.player.pitch.to_radians();
    let turn = event.player.head_yaw.to_radians();
    if how == PAIR {
        set(event, gun, [up - FRAC_PI_2 + 0.08, turn - 0.06 * side, 0.0]);
        set(
            event,
            other,
            [up - FRAC_PI_2 + 0.08, turn + 0.06 * side, 0.0],
        );
    } else if how > 1 {
        set(event, gun, [up - FRAC_PI_2, turn - 0.12 * side, 0.0]);
        set(
            event,
            other,
            [up - FRAC_PI_2 + 0.06, turn + 0.62 * side, 0.0],
        );
    } else {
        // Lower, and it sways with the walk like the rest of the body.
        let sway = (event.player.walk_position * 0.67).cos() * event.player.walk_speed * 0.08;
        set(event, gun, [up * 0.7 - 1.25 + sway, turn, 0.0]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_body_is_moved_to_the_seat_whichever_way_it_faces() {
        let near = |a: f32, b: f64| (f64::from(a) - b).abs() < 1e-3;
        // Facing south, east is to the left and south in front.
        let p = root([1.0, 0.5, 2.0], 0.0, 0.0);
        assert!(near(p.x, PIXELS) && near(p.y, -0.5 * PIXELS) && near(p.z, -2.0 * PIXELS));
        // Facing west, west is in front.
        let p = root([-1.0, 0.0, 0.0], 90.0, 100.0);
        assert!(near(p.x, 0.0) && near(p.z, -PIXELS));
        assert!(near(p.y_rot, 10_f64.to_radians()));
    }

    #[test]
    fn only_quick_guns_are_sat_at() {
        for p in crate::pieces::PIECES {
            assert_eq!(seat(p).is_some(), p.rapid.is_some(), "{}", p.id);
        }
    }
}
