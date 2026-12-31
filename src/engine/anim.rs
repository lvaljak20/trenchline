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
    /// Degrees the barrel is tipped down on its hinge.
    pub broken: f64,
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

/// Where the bolt is with nothing going on: 0 in front, 1 at the back.
fn rest(gun: &GunSpec, dry: bool) -> f64 {
    let back = if dry { gun.holds_open } else { gun.open_bolt };
    f64::from(back && !gun.fixed_handle)
}

/// A point of the barrel once it is tipped down by `degrees`.
pub fn tipped(p: [f64; 3], gun: &GunSpec, degrees: f64) -> [f64; 3] {
    let Some([hy, hz, _]) = gun.geometry.breaks else {
        return p;
    };
    let (sin, cos) = (-degrees.to_radians()).sin_cos();
    let (y, z) = (p[1] - hy, p[2] - hz);
    [p[0], hy + y * cos - z * sin, hz + y * sin + z * cos]
}

/// A point of a lever that has gone `out`, from 0 to 1, of the way down.
pub fn swung(p: [f64; 3], [hy, hz, full]: [f64; 3], out: f64) -> [f64; 3] {
    let (sin, cos) = (full * out).to_radians().sin_cos();
    let (y, z) = (p[1] - hy, p[2] - hz);
    [p[0], hy + y * cos - z * sin, hz + y * sin + z * cos]
}

/// The knee of a toggle whose bolt is `back`: the radians its front and its rear arm turn, and how far
/// the knee is from its place.
pub fn knee([_, front, knee, rear]: [f64; 4], back: f64) -> ([f64; 2], [f64; 2]) {
    let (a, b, base) = (knee - front, rear - knee, rear - front - back);
    let along = (a * a - b * b + base * base) / (2.0 * base);
    let up = (a * a - along * along).max(0.0).sqrt();
    let turns = [-up.atan2(along), up.atan2(base - along)];
    (turns, [up, front + back + along - knee])
}

/// Degrees a pan has turned, as it does a step with each round.
pub fn pan(gun: &GunSpec, rounds: u32, doing: Doing) -> f64 {
    let fired = f64::from(gun.magazine.saturating_sub(rounds));
    let fired = match doing {
        Doing::Bolting(t) => fired - 1.0 + ramp(t, 0.0, 0.7),
        // The full one comes while neither is seen well.
        Doing::Loading { t, .. } if t > 0.42 => 0.0,
        _ => fired,
    };
    fired.max(0.0) * 13.0
}

/// How far the belt has moved toward the gun, as a part of the way from one round to the next. None
/// when it has run out.
pub fn belt(doing: Doing, dry: bool) -> Option<f64> {
    match doing {
        Doing::Bolting(t) if !dry => Some(ramp(t, 0.0, 0.8)),
        Doing::Loading { t, .. } if t > 0.42 => Some(0.0),
        Doing::Closing(_) => Some(0.0),
        _ => (!dry).then_some(0.0),
    }
}

/// `dry`: no round is left, or none was when the reload began.
pub fn moving(doing: Doing, gun: &GunSpec, dry: bool) -> Moving {
    let g = &gun.geometry;
    let work = match doing {
        Doing::Opening(t) => ramp(t, 0.0, 0.8),
        Doing::Loading { .. } => 1.0,
        Doing::Closing(t) => 1.0 - ramp(t, 0.3, 1.0),
        _ => 0.0,
    };
    let mut m = Moving {
        bolt_back: rest(gun, dry) * g.travel,
        bolt_lift: 0.0,
        load: None,
        magazine: [0.0; 3],
        right_hand: g.grip,
        left_hand: g.fore,
        work,
        broken: 0.0,
    };
    match (doing, gun.action) {
        // The last case stays in the barrel until the reload.
        (Doing::Bolting(_), a) if dry && a.by_hand() && !gun.holds_open => {}
        (Doing::Nothing, _) => m.bolt_lift = held_lift(gun, dry),
        (Doing::Bolting(t), Action::Pump) => {
            m.bolt_back = (ramp(t, 0.22, 0.50) - ramp(t, BOLT_CLOSES, 0.88)) * g.travel;
            m.left_hand[2] += m.bolt_back;
        }
        (Doing::Bolting(t), Action::SelfLoading) => {
            let back = if gun.fixed_handle {
                0.0
            } else if gun.open_bolt {
                // It runs forward to fire, and is thrown back.
                let returns = !dry || gun.holds_open;
                1.0 - ramp(t, 0.0, 0.25) + f64::from(returns) * ramp(t, 0.30, 0.85)
            } else {
                let stays = dry && gun.holds_open;
                ramp(t, 0.0, 0.3) - f64::from(!stays) * ramp(t, 0.35, 1.0)
            };
            m.bolt_back = back * g.travel;
        }
        (Doing::Bolting(_), Action::Fixed) => {}
        // One chamber on. A chamber looks like the next, so the turn need not be kept.
        (Doing::Bolting(t), Action::Revolver) => m.bolt_lift = ramp(t, 0.0, 0.6) * g.lift,
        (Doing::Bolting(_), _) => bolt_hand(doing, gun, dry, &mut m),
        _ => match g.feed {
            Feed::Top => bolt_hand(doing, gun, dry, &mut m),
            Feed::Magazine => change_magazine(doing, gun, dry, &mut m),
            Feed::Gate => load_gate(doing, gun, &mut m),
        },
    }
    m
}

/// The handle of a bolt that stays open stays up as well.
fn held_lift(gun: &GunSpec, dry: bool) -> f64 {
    if gun.action.by_hand() {
        rest(gun, dry) * gun.geometry.lift
    } else {
        0.0
    }
}

/// The right hand works the bolt, and loads through it from above.
fn bolt_hand(doing: Doing, gun: &GunSpec, dry: bool, m: &mut Moving) {
    let g = &gun.geometry;
    // How open the bolt is: the handle turns first, then the bolt slides.
    let (lift, back, on_knob) = match doing {
        Doing::Nothing => (0.0, 0.0, 0.0),
        // The empty magazine stops the bolt: it stays back.
        Doing::Bolting(t) if dry => (
            ramp(t, BOLT_OPENS, 0.35),
            ramp(t, 0.34, 0.50),
            ramp(t, 0.12, BOLT_OPENS) - ramp(t, 0.65, 0.95),
        ),
        Doing::Bolting(t) => (
            ramp(t, BOLT_OPENS, 0.35) - ramp(t, 0.72, 0.84),
            ramp(t, 0.34, 0.50) - ramp(t, BOLT_CLOSES, 0.73),
            ramp(t, 0.12, BOLT_OPENS) - ramp(t, 0.86, 1.0),
        ),
        Doing::Opening(t) if rest(gun, dry) > 0.0 => (1.0, 1.0, ramp(t, 0.2, 0.9)),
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
    let knob = match g.lever {
        Some(lever) => swung(g.knob, lever, back),
        None => [
            g.knob[0] * cos - g.knob[1] * sin,
            g.knob[0] * sin + g.knob[1] * cos,
            g.knob[2] + m.bolt_back,
        ],
    };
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
fn change_magazine(doing: Doing, gun: &GunSpec, dry: bool, m: &mut Moving) {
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
            let rack = gun.closes(dry);
            let (from, to) = (rest(gun, dry), rest(gun, false));
            let back = if !rack {
                to
            } else if from > to {
                1.0 - ramp(t, 0.62, 0.74) // it only has to be let go
            } else {
                ramp(t, 0.42, 0.62) - (1.0 - to) * ramp(t, 0.64, 0.74)
            };
            m.bolt_back = back * g.travel;
            let mut knob = g.knob;
            knob[2] += m.bolt_back;
            if let Some(joints) = g.toggle {
                let (_, [up, along]) = knee(joints, m.bolt_back);
                knob = [g.knob[0], g.knob[1] + up, g.knob[2] + along];
            }
            let pull = f64::from(rack) * (ramp(t, 0.0, 0.40) - ramp(t, 0.72, 1.0));
            if g.rack_left && rack {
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

/// The left hand feeds rounds through a port, or into the back of a barrel that is tipped down.
fn load_gate(doing: Doing, gun: &GunSpec, m: &mut Moving) {
    const OUT: f64 = 3.5;
    let g = &gun.geometry;
    let full = g.breaks.map_or(0.0, |b| b[2]);
    let open = |p| tipped(p, gun, full);
    let ready = open(along(g.load_at, g.load_dir, OUT));
    match doing {
        Doing::Opening(t) => {
            m.broken = full * ramp(t, 0.15, 0.75);
            m.left_hand = lerp(g.fore, ready, ramp(t, 0.1, 1.0));
        }
        Doing::Loading { t, .. } => {
            m.broken = full;
            let out = OUT * (1.0 - ramp(t, 0.10, 0.55));
            if t < 0.60 {
                m.load = Some(along([0.0; 3], g.load_dir, out));
            }
            let hand = OUT * (1.0 - ramp(t, 0.10, 0.55) + ramp(t, 0.65, 1.0));
            m.left_hand = open(along(g.load_at, g.load_dir, hand));
        }
        Doing::Closing(t) => {
            m.broken = full * (1.0 - ramp(t, 0.25, 0.65));
            m.left_hand = lerp(ready, g.fore, ramp(t, 0.0, 0.8));
        }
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
    /// 1 at the end of a blow with the butt.
    pub butt: f64,
    /// How far looking the gun over has gone, and how much of it is seen, both 0 to 1.
    pub look: f64,
    pub looks: f64,
}

/// Seconds it takes to look a gun over.
pub const LOOK: f64 = 3.6;

/// How far a thrust has gone `t` of the way through it.
pub fn thrust(t: f64) -> f64 {
    ramp(t, 0.0, 0.25) - ramp(t, 0.35, 0.9)
}

pub fn pose(s: Sway, gun: &GunSpec) -> Pose {
    let hip = gun.geometry.hip;
    let sights = [
        -gun.geometry.side * UNIT,
        -gun.sight_line * UNIT,
        gun.geometry.eye,
    ];
    let a = ease(s.aim);
    let mix = |x: f64, y: f64| x + (y - x) * a;
    let steady = 1.0 - 0.7 * a;
    let sprint = ease(s.sprint) * (1.0 - a);
    let low = ease(s.lowered);
    // First its left side, held up to the eye, then its right.
    let shown = ease(s.looks) * (1.0 - a);
    let left = (ramp(s.look, 0.0, 0.14) - ramp(s.look, 0.44, 0.60)) * shown;
    let right = (ramp(s.look, 0.44, 0.60) - ramp(s.look, 0.86, 1.0)) * shown;
    let up = left + right;
    Pose {
        at: [
            mix(hip[0], sights[0])
                - 0.05 * sprint
                - 0.04 * s.work
                - 0.08 * s.stab
                - 0.10 * left
                - 0.16 * right
                - 0.24 * s.butt,
            mix(hip[1], sights[1]) - 0.07 * sprint - 0.02 * s.work - 0.45 * low
                + 0.04 * s.stab
                + 0.12 * s.butt
                + 0.06 * up,
            mix(hip[2], sights[2]) + 0.07 * s.kick * steady
                - 0.42 * s.stab
                - 0.34 * s.butt
                - 0.10 * up,
        ],
        yaw: mix(4.0, 0.0) + 38.0 * sprint + 8.0 * s.work - 52.0 * left
            + 58.0 * right
            + 118.0 * s.butt,
        pitch: mix(1.5, 0.0) + 5.0 * s.kick * steady - 10.0 * sprint + 6.0 * s.work - 30.0 * low
            + 10.0 * up
            + 6.0 * s.butt,
        roll: 14.0 * s.work + 6.0 * sprint + 16.0 * left - 26.0 * right,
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
                    let at = pose(aimed, gun).place([gun.geometry.side, gun.sight_line, z]);
                    let on = at[0].abs() < 1e-9 && at[1].abs() < 1e-9 && at[2] < 0.0;
                    assert!(on, "{}: {at:?}", gun.id);
                }
            }
        }
    }

    #[test]
    fn the_action_ends_where_the_next_begins() {
        for gun in GUNS {
            for (doing, dry, then_dry) in [
                (Doing::Bolting(0.0), false, false),
                (Doing::Bolting(0.0), true, false),
                (Doing::Bolting(1.0), false, false),
                (Doing::Bolting(1.0), true, true),
                (Doing::Opening(0.0), false, false),
                (Doing::Opening(0.0), true, true),
                (Doing::Closing(1.0), false, false),
                (Doing::Closing(1.0), true, false),
            ] {
                let (m, rest) = (
                    moving(doing, gun, dry),
                    moving(Doing::Nothing, gun, then_dry),
                );
                let what = format!("{} {doing:?} {dry}", gun.id);
                let turned =
                    gun.action == Action::Revolver || (m.bolt_lift - rest.bolt_lift).abs() < 1e-9;
                assert!((m.bolt_back - rest.bolt_back).abs() < 1e-9, "{what}");
                assert!(turned && m.broken.abs() < 1e-9, "{what}");
                assert!(far(m.right_hand, rest.right_hand) < 1e-9, "{what}");
                assert!(far(m.left_hand, rest.left_hand) < 1e-9, "{what}");
            }
        }
    }

    #[test]
    fn the_bolt_waits_where_it_does_in_the_real_gun() {
        use crate::weapons::*;
        let back = |gun: &GunSpec, dry| moving(Doing::Nothing, gun, dry).bolt_back > 0.0;
        for (gun, loaded, empty) in [
            (&M1_GARAND, false, true),
            (&M1911, false, true),
            (&M1_CARBINE, false, false),
            (&KARABINER_98K, false, true),
            (&LEE_ENFIELD, false, false),
            (&MP40, true, false),
            (&THOMPSON, true, true),
            (&MG_42, false, false), // its handle; the bolt is not seen
        ] {
            assert_eq!(back(gun, false), loaded, "{} loaded", gun.id);
            assert_eq!(back(gun, true), empty, "{} empty", gun.id);
        }
    }

    #[test]
    fn a_lever_swings_down_and_forward() {
        let hand = [0.0, -2.0, 8.0];
        let [_, y, z] = swung(hand, [-1.5, 4.0, 60.0], 1.0);
        assert!(y < -4.0 && z < hand[2], "{y} {z}");
        assert_eq!(swung(hand, [-1.5, 4.0, 60.0], 0.0), hand);
    }

    #[test]
    fn a_toggle_keeps_its_arms_as_long_as_they_are() {
        let joints = crate::weapons::LUGER_P08.geometry.toggle.unwrap();
        let [_, front, bend, rear] = joints;
        let (flat, moved) = knee(joints, 0.0);
        assert!(flat.iter().chain(&moved).all(|v| v.abs() < 1e-6));
        let (_, [up, along]) = knee(joints, 1.2);
        let long = |z: f64| (up * up + (bend + along - z).powi(2)).sqrt();
        assert!(up > 0.5);
        assert!((long(front + 1.2) - (bend - front)).abs() < 1e-9);
        assert!((long(rear) - (rear - bend)).abs() < 1e-9);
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
            for dry in [false, true] {
                let mut last: Option<Moving> = None;
                for make in all {
                    for i in 0..=steps {
                        let doing = make(i as f64 / steps as f64);
                        let m = moving(doing, gun, dry);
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
}
