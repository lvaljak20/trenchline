//! Guns that stand on the ground, on the client: their models, and the keys of who is at one.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};

use mod_api::{BlockEntityDrawContext, ClientHost, Identifier, KeptModel};

use super::hand::{GUN_SPRITE, bake};
use crate::artillery::Saved;
use crate::engine::artillery::{self as rules, Piece};
use crate::models::{self, PLACED};
use crate::net::{self, WorkGun};

/// The models' unit is a tenth of a block, and the game takes sixteenths.
const SCALE: f32 = 1.6;
/// Blocks the barrel goes back, for each block of its length.
const RECOIL: f64 = 0.28;
/// Where the Stokes mortar's bipod holds the barrel and how long it is, as in
/// tools/models/artillery.py, in blocks.
const COLLAR: f64 = 0.86;
const LEG: f64 = 0.96;
/// Ticks in which a barrel gets two thirds of the way to where the server says it points.
const EASE: f64 = 1.2;

/// By the piece's id: each part's name and model.
static KEPT: OnceLock<HashMap<&'static str, Vec<(&'static str, KeptModel)>>> = OnceLock::new();

struct Shown {
    aim: [f64; 2],
    at: f64,
}

#[derive(Default)]
struct State {
    /// The player has hold of a gun.
    on: bool,
    /// Keys pressed since the last tick.
    fire: bool,
    load: bool,
    shown: HashMap<[i32; 3], Shown>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

fn keep(host: &mut dyn ClientHost) {
    let mut kept: HashMap<_, Vec<_>> = HashMap::new();
    for m in models::ALL.iter() {
        let Some(id) = m.name.strip_prefix(PLACED) else {
            continue;
        };
        for part in &m.parts {
            let key = format!("{}:{}/{}", crate::ID, m.name, part.name);
            let tree = bake(std::slice::from_ref(part));
            let model = Identifier::parse(&key)
                .ok()
                .and_then(|key| host.keep_model(&key, &tree).ok());
            match model {
                Some(model) => kept
                    .entry(id)
                    .or_default()
                    .push((part.name.as_str(), model)),
                None => eprintln!("trenchline: {key} will not be seen"),
            }
        }
    }
    let _ = KEPT.set(kept);
}

pub fn on_crew(on: bool) {
    let mut st = state();
    st.on = on;
    st.fire = false;
    st.load = false;
}

pub fn manned() -> bool {
    state().on
}

pub fn press(fire: bool) {
    let mut st = state();
    if fire {
        st.fire = true;
    } else {
        st.load = true;
    }
}

/// Once a tick.
pub fn tick(host: &mut dyn ClientHost) {
    if KEPT.get().is_none() {
        keep(host);
    }
    if host.local_player().is_none() {
        *state() = State::default(); // the world was left
        return;
    }
    let (fire, load) = {
        let mut st = state();
        (std::mem::take(&mut st.fire), std::mem::take(&mut st.load))
    };
    let Some(ch) = net::channels() else { return };
    for (asked, load) in [(load, true), (fire, false)] {
        if asked {
            let _ = ch.work_gun.send(host, &WorkGun { load });
        }
    }
}

/// Where the barrel is seen to point: it glides to where the server last said.
fn glide(pos: [i32; 3], aim: [f64; 2], now: f64) -> [f64; 2] {
    let mut st = state();
    if st.shown.len() > 256 {
        st.shown.retain(|_, s| (now - s.at).abs() < 200.0);
    }
    let s = st.shown.entry(pos).or_insert(Shown { aim, at: now });
    let dt = now - s.at;
    // Not seen for a while, or the clock began anew
    if !(0.0..40.0).contains(&dt) {
        s.aim = aim;
    } else {
        let part = 1.0 - (-dt / EASE).exp();
        s.aim[0] = rules::wrap(s.aim[0] + rules::wrap(aim[0] - s.aim[0]) * part);
        s.aim[1] += (aim[1] - s.aim[1]) * part;
    }
    s.at = now;
    s.aim
}

pub fn draw(draw: &mut dyn BlockEntityDrawContext, piece: &Piece, pos: [i32; 3], saved: &Saved) {
    let Some(parts) = KEPT.get().and_then(|k| k.get(piece.id)) else {
        return;
    };
    let [yaw, up] = glide(pos, saved.aim, draw.animation_time());
    let age = (draw.game_time() - saved.fired) as f64 + f64::from(draw.partial());
    let back = if saved.fired == 0 {
        0.0
    } else {
        rules::recoil(age) * RECOIL * piece.muzzle
    };
    // A mortar without a cradle stands on its plate, which does not give.
    let back = if parts.iter().any(|(n, _)| *n == "cradle") {
        back
    } else {
        back * 0.15
    };
    draw.set_shade(false); // the light is in the texture
    draw.push();
    draw.translate([0.5, piece.height as f32, 0.5]);
    // The models point north, which is a yaw of 180.
    draw.rotate_about([0.0, 1.0, 0.0], (180.0 - yaw) as f32, [0.0; 3]);
    for (name, model) in parts {
        draw.push();
        match *name {
            "barrel" => {
                draw.rotate_about([1.0, 0.0, 0.0], up as f32, [0.0; 3]);
                draw.translate([0.0, 0.0, back as f32]);
            }
            "cradle" => draw.rotate_about([1.0, 0.0, 0.0], up as f32, [0.0; 3]),
            "bipod" => {
                let (at, lean) = bipod(piece, up);
                draw.translate(at);
                draw.rotate_about([1.0, 0.0, 0.0], lean, [0.0; 3]);
            }
            _ => {}
        }
        draw.scale([SCALE; 3]);
        draw.kept_model(*model, &[], GUN_SPRITE, 0xFFFFFF);
        draw.pop();
    }
    draw.pop();
    draw.set_shade(true);
}

/// Where a mortar's bipod hangs from the barrel, and the degrees it leans forward to stand on the
/// ground.
fn bipod(piece: &Piece, up: f64) -> ([f32; 3], f32) {
    let (sin, cos) = up.to_radians().sin_cos();
    let high = COLLAR * sin + piece.height;
    let lean = (high / LEG).clamp(-1.0, 1.0).acos().to_degrees();
    (
        [0.0, (COLLAR * sin) as f32, (-COLLAR * cos) as f32],
        lean as f32,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pieces::PIECES;

    #[test]
    fn every_piece_has_its_model() {
        for p in PIECES {
            let model = models::ALL
                .iter()
                .find(|m| m.name.strip_prefix(PLACED) == Some(p.id))
                .unwrap_or_else(|| panic!("{}", p.id));
            let part = |name: &str| model.parts.iter().find(|x| x.name == name);
            assert!(part("carriage").is_some() && part("barrel").is_some());
            let far = |k: usize, name: &str| {
                let faces = part(name).unwrap().faces.iter();
                let all = faces.flat_map(|f| f.corners).map(|c| f64::from(c[k]));
                all.fold(f64::INFINITY, f64::min) / 10.0
            };
            // The muzzle is where the shell comes out, and nothing is far below the ground.
            assert!((far(2, "barrel") + p.muzzle).abs() < 0.01, "{}", p.id);
            assert!(far(1, "carriage") > -p.height - 0.2, "{}", p.id);
        }
    }

    #[test]
    fn a_bipod_stands_on_the_ground_at_every_angle() {
        let p = PIECES.iter().find(|p| p.id == "stokes_mortar").unwrap();
        for up in [p.low, 60.0, p.high] {
            let (at, lean) = bipod(p, up);
            let foot = f64::from(at[1]) - LEG * f64::from(lean).to_radians().cos();
            assert!((foot + p.height).abs() < 0.02, "{up} {foot}");
        }
    }

    #[test]
    fn a_barrel_glides_the_short_way_round() {
        let pos = [1, 2, 3];
        assert_eq!(glide(pos, [179.0, 0.0], 10.0), [179.0, 0.0]);
        let [yaw, up] = glide(pos, [-179.0, 10.0], 11.0);
        assert!(yaw > 179.0 || yaw < -179.0);
        assert!(up > 3.0 && up < 10.0);
    }
}
