//! How the gun and the hands on it move in first person. Lengths are in the gun's model units,
//! turns in degrees and times in seconds.

use super::recoil::ease;

/// How long after a shot the bolt starts to move, as a part of the bolt time.
pub const BOLT_OPENS: f64 = 0.25;
pub const BOLT_CLOSES: f64 = 0.55;
/// How far back the bolt slides and how far its handle turns up.
const TRAVEL: f64 = 3.0;
const LIFT: f64 = 62.0;
const KNOB: [f64; 3] = [1.3, -0.75, 6.55];
const GRIP: [f64; 3] = [0.15, -1.5, 8.6];
const FORE_END: [f64; 3] = [-0.1, -1.35, -4.2];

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
    /// The height of the clip or round above the bore, when there is one in hand.
    pub load: Option<f64>,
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

pub fn moving(doing: Doing) -> Moving {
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
    let (sin, cos) = (lift * LIFT).to_radians().sin_cos();
    let knob = [
        KNOB[0] * cos - KNOB[1] * sin,
        KNOB[0] * sin + KNOB[1] * cos,
        KNOB[2] + back * TRAVEL,
    ];
    let mut right_hand = lerp(GRIP, knob, on_knob);
    let mut load = None;
    if let Doing::Loading { clip, t } = doing {
        // Down to the charger bridge, a pause, then pressed into the magazine.
        let y = 4.6 - 3.7 * ramp(t, 0.0, 0.3) - 3.4 * ramp(t, 0.36, 0.68);
        if t < 0.70 {
            load = Some(y);
        }
        let top = y.max(0.9) + if clip { 1.9 } else { 0.5 };
        right_hand = lerp([0.3, top, 4.2], knob, on_knob);
    }
    let work = match doing {
        Doing::Opening(t) => ramp(t, 0.0, 0.8),
        Doing::Loading { .. } => 1.0,
        Doing::Closing(t) => 1.0 - ramp(t, 0.3, 1.0),
        _ => 0.0,
    };
    Moving {
        bolt_back: back * TRAVEL,
        bolt_lift: lift * LIFT,
        load,
        right_hand,
        left_hand: FORE_END,
        work,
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
/// The line through the sights, above the bore.
pub const SIGHT_LINE: f64 = 1.8;
const HIP: Pose = Pose {
    at: [0.19, -0.19, -0.46],
    yaw: 4.0,
    pitch: 1.5,
    roll: 0.0,
};
const SIGHTS: Pose = Pose {
    at: [0.0, -SIGHT_LINE * UNIT, -0.36],
    yaw: 0.0,
    pitch: 0.0,
    roll: 0.0,
};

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
}

pub fn pose(s: Sway) -> Pose {
    let a = ease(s.aim);
    let mix = |x: f64, y: f64| x + (y - x) * a;
    let steady = 1.0 - 0.7 * a;
    let sprint = ease(s.sprint) * (1.0 - a);
    let low = ease(s.lowered);
    Pose {
        at: [
            mix(HIP.at[0], SIGHTS.at[0]) - 0.05 * sprint - 0.04 * s.work,
            mix(HIP.at[1], SIGHTS.at[1]) - 0.07 * sprint - 0.02 * s.work - 0.45 * low,
            mix(HIP.at[2], SIGHTS.at[2]) + 0.07 * s.kick * steady,
        ],
        yaw: mix(HIP.yaw, SIGHTS.yaw) + 38.0 * sprint + 8.0 * s.work,
        pitch: mix(HIP.pitch, SIGHTS.pitch) + 5.0 * s.kick * steady - 10.0 * sprint + 6.0 * s.work
            - 30.0 * low,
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

    fn far(a: [f64; 3], b: [f64; 3]) -> f64 {
        (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt()
    }

    #[test]
    fn the_sights_meet_the_eye_line_when_aiming() {
        let p = pose(Sway {
            aim: 1.0,
            ..Sway::default()
        });
        for z in [-15.1, -0.6] {
            let at = p.place([0.0, SIGHT_LINE, z]);
            assert!(
                at[0].abs() < 1e-9 && at[1].abs() < 1e-9 && at[2] < 0.0,
                "{at:?}"
            );
        }
    }

    #[test]
    fn the_bolt_ends_where_it_began() {
        let rest = moving(Doing::Nothing);
        for doing in [
            Doing::Bolting(0.0),
            Doing::Bolting(1.0),
            Doing::Opening(0.0),
            Doing::Closing(1.0),
        ] {
            let m = moving(doing);
            assert!(m.bolt_back.abs() < 1e-9 && m.bolt_lift.abs() < 1e-9);
            assert!(far(m.right_hand, rest.right_hand) < 1e-9, "{doing:?}");
        }
        assert!(moving(Doing::Bolting(0.52)).bolt_back > 0.99 * TRAVEL);
    }

    #[test]
    fn nothing_jumps() {
        let steps = 400;
        type Make = fn(f64) -> Doing;
        let all: [Make; 5] = [
            Doing::Bolting,
            Doing::Opening,
            |t| Doing::Loading { clip: true, t },
            |t| Doing::Loading { clip: true, t },
            Doing::Closing,
        ];
        let mut last: Option<Moving> = None;
        for make in all {
            for i in 0..=steps {
                let m = moving(make(i as f64 / steps as f64));
                if let Some(l) = last {
                    assert!((m.bolt_back - l.bolt_back).abs() < 0.3);
                    assert!((m.work - l.work).abs() < 0.05);
                    let d = far(m.right_hand, l.right_hand);
                    assert!(
                        d < 0.4,
                        "the hand jumped {d} at {:?}",
                        make(i as f64 / 400.0)
                    );
                }
                last = Some(m);
            }
        }
    }
}
