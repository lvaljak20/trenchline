//! How the gun and the hands on it move in first person. Lengths are in the gun's model units,
//! turns in degrees and times in seconds.

use super::recoil::ease;
use super::spec::{Action, Feed, GunSpec};

/// How long after a shot the bolt starts to move, as a part of the bolt time.
pub const BOLT_OPENS: f64 = 0.25;
pub const BOLT_CLOSES: f64 = 0.55;
/// What the gun is doing now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Doing {
    Nothing,
    /// Since the last shot, as a part of the bolt time, 0 to 1.
    Bolting(f64),
    Opening(f64),
    /// A clip (or one round) going in, 0 to 1.
    Loading {
        clip: bool,
        t: f64,
    },
    Closing(f64),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Moving {
    pub bolt_back: f64,
    pub bolt_lift: f64,
    /// How far the clip or round in hand is from its place, when there is one.
    pub load: Option<[f64; 3]>,
    /// The same for the magazine, which is always seen.
    pub magazine: [f64; 3],
    pub right_hand: [f64; 3],
    pub left_hand: [f64; 3],
    /// How far the gun is lowered to be worked on, 0 to 1.
    pub work: f64,
}

/// Goes from 0 to 1 as `t` goes from `a` to `b`.
fn ramp(t: f64, a: f64, b: f64) -> f64 {
    ease((t - a) / (b - a))
}

fn lerp(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

fn along(at: [f64; 3], dir: [f64; 3], by: f64) -> [f64; 3] {
    std::array::from_fn(|i| at[i] + dir[i] * by)
}

pub fn moving(doing: Doing, gun: &GunSpec) -> Moving {
    let g = &gun.geometry;
    let work = match doing {
        Doing::Opening(t) => ramp(t, 0.0, 0.8),
        Doing::Loading { .. } => 1.0,
        Doing::Closing(t) => 1.0 - ramp(t, 0.3, 1.0),
        _ => 0.0,
    };
    let mut m = Moving {
        bolt_back: 0.0,
        bolt_lift: 0.0,
        load: None,
        magazine: [0.0; 3],
        right_hand: g.grip,
        left_hand: g.fore,
        work,
    };
    match (doing, gun.action) {
        (Doing::Nothing, _) => {}
        (Doing::Bolting(t), Action::Pump) => {
            m.bolt_back = (ramp(t, 0.22, 0.50) - ramp(t, BOLT_CLOSES, 0.88)) * g.travel;
            m.left_hand[2] += m.bolt_back;
        }
        (Doing::Bolting(t), Action::SelfLoading) => {
            m.bolt_back = (ramp(t, 0.0, 0.3) - ramp(t, 0.35, 1.0)) * g.travel;
        }
        // One chamber on. A chamber looks like the next, so the turn need not be kept.
        (Doing::Bolting(t), Action::Revolver) => m.bolt_lift = ramp(t, 0.0, 0.6) * g.lift,
        (Doing::Bolting(_), _) => bolt_hand(doing, gun, &mut m),
        _ => match g.feed {
            Feed::Top => bolt_hand(doing, gun, &mut m),
            Feed::Magazine => change_magazine(doing, gun, &mut m),
            Feed::Gate => load_gate(doing, gun, &mut m),
        },
    }
    m
}

/// The right hand works the bolt, and loads through it from above.
fn bolt_hand(doing: Doing, gun: &GunSpec, m: &mut Moving) {
    let g = &gun.geometry;
    // How open the bolt is: the handle turns first, then the bolt slides.
    let (lift, back, on_knob) = match doing {
        Doing::Nothing => (0.0, 0.0, 0.0),
        Doing::Bolting(t) => (
            ramp(t, BOLT_OPENS, 0.35) - ramp(t, 0.72, 0.84),
            ramp(t, 0.34, 0.50) - ramp(t, BOLT_CLOSES, 0.73),
            ramp(t, 0.12, BOLT_OPENS) - ramp(t, 0.86, 1.0),
        ),
        Doing::Opening(t) => (ramp(t, 0.3, 0.6), ramp(t, 0.55, 1.0), ramp(t, 0.0, 0.3)),
        Doing::Loading { t, .. } => (1.0, 1.0, 1.0 - ramp(t, 0.0, 0.15) + ramp(t, 0.85, 1.0)),
        Doing::Closing(t) => (
            1.0 - ramp(t, 0.4, 0.65),
            1.0 - ramp(t, 0.05, 0.42),
            1.0 - ramp(t, 0.7, 1.0),
        ),
    };
    m.bolt_back = back * g.travel;
    m.bolt_lift = lift * g.lift;
    let (sin, cos) = m.bolt_lift.to_radians().sin_cos();
    let knob = [
        g.knob[0] * cos - g.knob[1] * sin,
        g.knob[0] * sin + g.knob[1] * cos,
        g.knob[2] + m.bolt_back,
    ];
    m.right_hand = lerp(g.grip, knob, on_knob);
    if let Doing::Loading { clip, t } = doing {
        // Down to the charger bridge, a pause, then pressed into the magazine.
        let y = 4.6 - 3.7 * ramp(t, 0.0, 0.3) - 3.4 * ramp(t, 0.36, 0.68);
        if t < 0.70 {
            m.load = Some([0.0, y, 0.0]);
        }
        let top = y.max(0.9) + if clip { 1.9 } else { 0.5 };
        m.right_hand = lerp([0.3, top, g.load_at[2]], knob, on_knob);
    }
}

/// The left hand takes the magazine out, brings a new one, and one hand works the action.
fn change_magazine(doing: Doing, gun: &GunSpec, m: &mut Moving) {
    const OUT: f64 = 9.0;
    let g = &gun.geometry;
    match doing {
        Doing::Opening(t) => m.left_hand = lerp(g.fore, g.load_at, ramp(t, 0.1, 1.0)),
        Doing::Loading { t, .. } => {
            let out = OUT * (ramp(t, 0.05, 0.40) - ramp(t, 0.45, 0.88));
            m.magazine = along([0.0; 3], g.load_dir, out);
            m.left_hand = along(g.load_at, g.load_dir, out);
        }
        Doing::Closing(t) => {
            m.bolt_back = (ramp(t, 0.42, 0.62) - ramp(t, 0.64, 0.74)) * g.travel;
            let mut knob = g.knob;
            knob[2] += m.bolt_back;
            let pull = ramp(t, 0.0, 0.40) - ramp(t, 0.72, 1.0);
            if g.rack_left {
                let away = if t < 0.6 { g.load_at } else { g.fore };
                m.left_hand = lerp(away, knob, pull);
            } else {
                m.left_hand = lerp(g.load_at, g.fore, ramp(t, 0.0, 0.6));
                m.right_hand = lerp(g.grip, knob, pull);
            }
        }
        _ => {}
    }
}

/// The left hand feeds rounds through a port.
fn load_gate(doing: Doing, gun: &GunSpec, m: &mut Moving) {
    const OUT: f64 = 3.5;
    let g = &gun.geometry;
    let ready = along(g.load_at, g.load_dir, OUT);
    match doing {
        Doing::Opening(t) => m.left_hand = lerp(g.fore, ready, ramp(t, 0.1, 1.0)),
        Doing::Loading { t, .. } => {
            let out = OUT * (1.0 - ramp(t, 0.10, 0.55));
            if t < 0.60 {
                m.load = Some(along([0.0; 3], g.load_dir, out));
            }
            let hand = OUT * (1.0 - ramp(t, 0.10, 0.55) + ramp(t, 0.65, 1.0));
            m.left_hand = along(g.load_at, g.load_dir, hand);
        }
        Doing::Closing(t) => m.left_hand = lerp(ready, g.fore, ramp(t, 0.0, 0.8)),
        _ => {}
    }
}

/// Where the gun is in the view: blocks from the eye, then turned in degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    pub at: [f64; 3],
    pub yaw: f64,
    pub pitch: f64,
    pub roll: f64,
}

/// Blocks to a model unit.
pub const UNIT: f64 = 0.5 / 16.0;
/// What sways the gun, each from 0 to 1.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Sway {
    pub aim: f64,
    /// 1 just after the shot.
    pub kick: f64,
    pub sprint: f64,
    pub work: f64,
    /// 1 when the gun is out of view, before it is raised.
    pub lowered: f64,
    /// 1 at the end of a bayonet's thrust.
    pub stab: f64,
}

/// How far a thrust has gone `t` of the way through it.
pub fn thrust(t: f64) -> f64 {
    ramp(t, 0.0, 0.25) - ramp(t, 0.35, 0.9)
}

pub fn pose(s: Sway, gun: &GunSpec) -> Pose {
    let hip = gun.geometry.hip;
    let sights = [0.0, -gun.sight_line * UNIT, gun.geometry.eye];
    let a = ease(s.aim);
    let mix = |x: f64, y: f64| x + (y - x) * a;
    let steady = 1.0 - 0.7 * a;
    let sprint = ease(s.sprint) * (1.0 - a);
    let low = ease(s.lowered);
    Pose {
        at: [
            mix(hip[0], sights[0]) - 0.05 * sprint - 0.04 * s.work - 0.08 * s.stab,
            mix(hip[1], sights[1]) - 0.07 * sprint - 0.02 * s.work - 0.45 * low + 0.04 * s.stab,
            mix(hip[2], sights[2]) + 0.07 * s.kick * steady - 0.42 * s.stab,
        ],
        yaw: mix(4.0, 0.0) + 38.0 * sprint + 8.0 * s.work,
        pitch: mix(1.5, 0.0) + 5.0 * s.kick * steady - 10.0 * sprint + 6.0 * s.work - 30.0 * low,
        roll: 14.0 * s.work + 6.0 * sprint,
    }
}

impl Pose {
    /// Where a point of the gun, in model units, is in the view.
    pub fn place(&self, p: [f64; 3]) -> [f64; 3] {
        let [x, y, z] = p.map(|v| v * UNIT);
        let (s, c) = self.roll.to_radians().sin_cos();
        let (x, y) = (x * c - y * s, x * s + y * c);
        let (s, c) = self.pitch.to_radians().sin_cos();
        let (y, z) = (y * c - z * s, y * s + z * c);
        let (s, c) = self.yaw.to_radians().sin_cos();
        let (x, z) = (x * c + z * s, -x * s + z * c);
        [x + self.at[0], y + self.at[1], z + self.at[2]]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::fit::fitted;
    use crate::weapons::GUNS;

    fn far(a: [f64; 3], b: [f64; 3]) -> f64 {
        (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt()
    }

    #[test]
    fn the_sights_meet_the_eye_line_when_aiming() {
        let aimed = Sway {
            aim: 1.0,
            ..Sway::default()
        };
        for gun in GUNS {
            let scoped = fitted(gun, crate::attachments::ATTACHMENTS);
            for gun in [gun, &&scoped] {
                for z in [-4.0, 0.5] {
                    let at = pose(aimed, gun).place([0.0, gun.sight_line, z]);
                    let on = at[0].abs() < 1e-9 && at[1].abs() < 1e-9 && at[2] < 0.0;
                    assert!(on, "{}: {at:?}", gun.id);
                }
            }
        }
    }

    #[test]
    fn the_action_ends_where_it_began() {
        for gun in GUNS {
            let rest = moving(Doing::Nothing, gun);
            for doing in [
                Doing::Bolting(0.0),
                Doing::Bolting(1.0),
                Doing::Opening(0.0),
                Doing::Closing(1.0),
            ] {
                let m = moving(doing, gun);
                let turned = gun.action == Action::Revolver || m.bolt_lift.abs() < 1e-9;
                assert!(m.bolt_back.abs() < 1e-9 && turned, "{} {doing:?}", gun.id);
                assert!(far(m.right_hand, rest.right_hand) < 1e-9, "{doing:?}");
                assert!(far(m.left_hand, rest.left_hand) < 1e-9, "{doing:?}");
            }
        }
    }

    #[test]
    fn nothing_jumps() {
        let steps = 400;
        type Make = fn(f64) -> Doing;
        for gun in GUNS {
            let clip = gun.reload.clip_rounds > 0;
            let load: Make = if clip {
                |t| Doing::Loading { clip: true, t }
            } else {
                |t| Doing::Loading { clip: false, t }
            };
            let all: [Make; 5] = [Doing::Bolting, Doing::Opening, load, load, Doing::Closing];
            let mut last: Option<Moving> = None;
            for make in all {
                for i in 0..=steps {
                    let doing = make(i as f64 / steps as f64);
                    let m = moving(doing, gun);
                    if let Some(l) = last {
                        let id = gun.id;
                        assert!((m.bolt_back - l.bolt_back).abs() < 0.3, "{id} {doing:?}");
                        assert!((m.work - l.work).abs() < 0.05, "{id} {doing:?}");
                        assert!(far(m.magazine, l.magazine) < 0.4, "{id} {doing:?}");
                        let (r, l) = (
                            far(m.right_hand, l.right_hand),
                            far(m.left_hand, l.left_hand),
                        );
                        assert!(r < 0.4 && l < 0.4, "a hand jumped: {id} {doing:?}");
                    }
                    last = Some(m);
                }
            }
        }
    }
}
