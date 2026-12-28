//! Lying on the ground. The server decides who lies and tells everyone. A client guesses its own
//! player's stance, so here it is told the size, and the body is laid down.

use std::collections::HashSet;
use std::f32::consts::{FRAC_PI_2, PI};
use std::sync::{LazyLock, Mutex, MutexGuard};

use mod_api::{
    ClientHost, EntityRef, EntitySizeEvent, HumanoidPart, KeyRegistration, MovementInputEvent,
    PartPose, Pose, Registrar, SetPlayerPoseEvent,
};

use crate::net::{self, Lie, Lies};

use crate::engine::ballistics;

const LIE_KEY: &str = "lie";
const CROUCH_KEY: &str = "crouch";
/// How fast one crawls, as a part of a walk.
const CRAWL: f32 = 0.3;
/// Width, height and the eyes' height, as when crawling.
const SIZE: [f32; 3] = [0.6, 0.6, 0.4];
/// How far the middle of the body goes down, in pixels.
const DOWN: f32 = 9.5;

#[derive(Default)]
struct State {
    /// This client's own player.
    me: Option<EntityRef>,
    lie: HashSet<u32>,
    hurt: HashSet<u32>,
    /// The game itself has it crawl, under a low roof.
    crawls: bool,
    /// The player stays crouched until the key is pressed again.
    stoops: bool,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn register(r: &mut dyn Registrar) {
    r.register_key_mapping(
        KeyRegistration::new(LIE_KEY, "key.keyboard.z").label("key.trenchline.lie"),
    );
    r.register_key_mapping(
        KeyRegistration::new(CROUCH_KEY, "key.keyboard.c").label("key.trenchline.crouch"),
    );
}

pub fn on_lies(m: &Lies) {
    let mut st = state();
    if m.hurt {
        st.hurt.insert(m.who as u32);
    } else {
        st.hurt.remove(&(m.who as u32));
    }
    if m.down {
        st.lie.insert(m.who as u32);
    } else {
        st.lie.remove(&(m.who as u32));
    }
}

/// Whether this client's player lies.
pub fn lies() -> bool {
    let st = state();
    st.me.is_some_and(|me| st.lie.contains(&me.id()))
}

/// Whether this client's player is wounded and waits for help.
pub fn wounded() -> bool {
    let st = state();
    st.me.is_some_and(|me| st.hurt.contains(&me.id()))
}

/// Whether a wounded player is right before this one.
pub fn before_wounded(host: &dyn ClientHost) -> bool {
    let hurt: Vec<u32> = state().hurt.iter().copied().collect();
    let near = || {
        let me = host.local_player()?.entity();
        let eye = me.eye_position(host)?;
        let [yaw, pitch] = me.rotation(host)?.map(f64::from);
        let look = ballistics::look(yaw, pitch);
        let mut there = hurt.iter().filter(|id| **id != me.id());
        Some(there.any(|id| {
            let at = host.entity(*id).and_then(|e| e.position(host));
            at.is_some_and(|at| ballistics::points_at(eye, look, at, true))
        }))
    };
    near().unwrap_or(false)
}

/// Lies down or stands up. The server says whether one can.
pub fn tick(host: &mut dyn ClientHost) {
    let key = super::clicked(host, LIE_KEY);
    let stoop = super::clicked(host, CROUCH_KEY);
    let sneak = matches!(host.mapping("key.sneak"), Ok(Some(m)) if m.down);
    let jump = matches!(host.mapping("key.jump"), Ok(Some(m)) if m.down);
    let me = host.local_player().map(|p| p.entity());
    let crawls = me.and_then(|e| e.pose(host)) == Some("swimming");
    let rides = me.is_some_and(|e| e.vehicle(host).is_some());
    let busy = crawls || rides || super::guns::manned();
    {
        let mut st = state();
        st.crawls = crawls;
        // The game's own key, a jump, or whatever crouching would let go of ends it.
        st.stoops = (st.stoops != stoop) && !(sneak || jump || key || busy || me.is_none());
        if me.is_none() {
            st.lie.clear();
            st.hurt.clear();
        }
        st.me = me;
    }
    let lying = lies();
    if me.is_some()
        && (key || lying && jump)
        && let Some(ch) = net::channels()
    {
        let _ = ch.lie.send(host, &Lie { down: !lying });
    }
}

/// Who lies crawls, and gets up instead of jumping.
pub fn crawl(event: &mut MovementInputEvent) {
    if state().stoops {
        event.sneak = true;
        event.sprint = false;
    }
    if lies() {
        // It slows who crawls itself.
        let part = if state().crawls { 1.0 } else { CRAWL };
        event.forward *= part;
        event.strafe *= part;
        event.jump = false;
        event.sprint = false;
    }
}

pub fn size(event: &mut EntitySizeEvent<'_>) {
    let mine = state().me == Some(event.entity);
    if mine && matches!(event.pose, Pose::Standing | Pose::Crouching) && lies() {
        *event.size = SIZE;
    }
}

/// The game lays the others down itself, but knows nothing of the gun before them.
pub fn pose(event: &mut SetPlayerPoseEvent<'_>) {
    if !state().lie.contains(&event.player.id) {
        return;
    }
    if event.who.local {
        let mut root = PartPose::ZERO.translated(0.0, DOWN, 0.0);
        root.x_rot = FRAC_PI_2;
        let _ = event.pose.set_root(root);
    }
    let up = event.player.pitch.to_radians();
    let bent = [
        (HumanoidPart::Head, -FRAC_PI_2 * 0.8 + up, 0.0),
        (HumanoidPart::RightArm, -PI + up, 0.12),
        (HumanoidPart::LeftArm, -PI + up, 0.55),
    ];
    for (part, x, z) in bent {
        if let Some(mut rest) = event.pose.at_rest(part) {
            (rest.x_rot, rest.y_rot, rest.z_rot) = (x, 0.0, z);
            let _ = event.pose.set(part, rest);
        }
    }
    for part in [HumanoidPart::RightLeg, HumanoidPart::LeftLeg] {
        if let Some(mut rest) = event.pose.at_rest(part) {
            let side = if part == HumanoidPart::RightLeg {
                1.0
            } else {
                -1.0
            };
            let swing = (event.player.walk_position * 0.67 * side).cos() * event.player.walk_speed;
            rest.x_rot = 0.25 * swing;
            rest.z_rot = 0.14 * side;
            let _ = event.pose.set(part, rest);
        }
    }
}
