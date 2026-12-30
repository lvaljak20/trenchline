//! The fire of flamethrowers in the air: puffs of burning fuel that fly along the stream, grow, and
//! burst over what they meet.

use std::sync::{LazyLock, Mutex, MutexGuard};

use mod_api::{ClientHost, ParticleOptions};

use super::glow::Lights;
use crate::engine::ballistics::V3;
use crate::engine::flame::{SPEED, at, wide};
use crate::net::Jet;

/// The puffs of one burst, and the seconds over which they leave the wand: until the next burst.
const PUFFS: u32 = 9;
const APART: f64 = 0.15;
/// Seconds that a puff burns on where the stream ended.
const BURSTS: f64 = 0.6;
const FUEL: [f64; 3] = [1.0, 0.50, 0.10];
/// No more bursts than this are kept.
const MOST: usize = 90;

struct Burst {
    from: V3,
    dir: V3,
    far: f64,
    own: u32,
    born: Option<u64>,
}

#[derive(Default)]
struct State {
    all: Vec<Burst>,
    count: u32,
    smokes: Vec<V3>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn on_jet(j: Jet) {
    let mut st = state();
    st.count = st.count.wrapping_add(1);
    if st.all.len() >= MOST {
        st.all.remove(0);
    }
    let burst = Burst {
        from: [j.x, j.y, j.z].map(f64::from),
        dir: [j.dx, j.dy, j.dz].map(f64::from),
        far: f64::from(j.far),
        own: st.count,
        born: None,
    };
    let end = at(burst.from, burst.dir, burst.far);
    if st.count % 3 == 0 {
        st.smokes.push(end);
    }
    st.all.push(burst);
}

/// A number from 0 to 1 that belongs to a puff.
fn lot(own: u32, n: u32) -> f64 {
    let v = (own.wrapping_mul(0x9E37_79B1) ^ n.wrapping_mul(0x85EB_CA77)).wrapping_mul(0x2C1B_3C6D);
    f64::from((v ^ (v >> 15)) & 0xFFFF) / 65536.0
}

/// Black smoke rises from where the fire ends.
pub fn tick(host: &mut dyn ClientHost) {
    let smokes = std::mem::take(&mut state().smokes);
    let Some(key) = crate::rockets::soot() else {
        return;
    };
    let soot = ParticleOptions::simple(key);
    for [x, y, z] in smokes {
        host.add_particle(&soot, [x, y + 0.8, z], [0.0, 0.09, 0.0]);
    }
}

/// A puff at this age: where, how large, and how much of its fire is left. None when it is out.
fn puff(b: &Burst, n: u32, age: f64) -> Option<(V3, f64, f64)> {
    let a = |i: u32| lot(b.own, n * 7 + i) * 2.0 - 1.0;
    let gone = age * SPEED * (1.0 + 0.10 * a(0));
    let sway: V3 = [a(1), a(2), a(3)];
    if gone < b.far {
        let r = wide(gone);
        let p = at(b.from, b.dir, gone);
        let p = std::array::from_fn(|i| p[i] + sway[i] * r * 0.55);
        return Some((p, r * (1.1 + 0.25 * a(4)), 1.0 - 0.018 * gone));
    }
    let after = (gone - b.far) / SPEED / (BURSTS * (0.8 + 0.2 * a(5)));
    if after >= 1.0 {
        return None;
    }
    let r = wide(b.far);
    let p = at(b.from, b.dir, b.far);
    // It splashes back and to the sides, and rises.
    let p = [
        p[0] + (sway[0] * 1.6 - b.dir[0] * 0.5) * after - b.dir[0] * r * 0.4,
        p[1] + (0.4 + sway[1].abs()) * after * 1.5,
        p[2] + (sway[2] * 1.6 - b.dir[2] * 0.5) * after - b.dir[2] * r * 0.4,
    ];
    let left = (1.0 - 0.018 * b.far) * (1.0 - after);
    Some((p, r * (1.1 + 0.9 * after), left))
}

pub fn shine(now: u64, l: &mut Lights) {
    let mut st = state();
    st.all.retain_mut(|b| {
        let born = *b.born.get_or_insert(now);
        let since = now.saturating_sub(born) as f64 / 1000.0;
        let mut burns = since < APART;
        for n in 0..PUFFS {
            let age = since - f64::from(n) / f64::from(PUFFS) * APART;
            if age < 0.0 {
                continue;
            }
            let Some((p, r, left)) = puff(b, n, age) else {
                continue;
            };
            burns = true;
            l.puff(p, r, b.own.wrapping_mul(5).wrapping_add(n), FUEL, left);
            if n % 3 == 0 {
                l.round(p, r * 3.2, FUEL, 0.22 * left);
            }
        }
        burns
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn burst() -> Burst {
        Burst {
            from: [0.0, 70.0, 0.0],
            dir: [0.0, 0.0, 1.0],
            far: 13.0,
            own: 5,
            born: None,
        }
    }

    #[test]
    fn puffs_fly_grow_and_go_out() {
        let b = burst();
        for n in 0..PUFFS {
            let (near, small, _) = puff(&b, n, 0.05).unwrap();
            let (far, large, _) = puff(&b, n, 0.35).unwrap();
            assert!(near[2] < far[2] && small < large);
            assert!(puff(&b, n, 0.6 + BURSTS).is_none());
        }
    }

    #[test]
    fn they_stop_at_the_wall() {
        let b = burst();
        for n in 0..PUFFS {
            for t in 0..120 {
                if let Some((p, ..)) = puff(&b, n, f64::from(t) / 100.0) {
                    assert!(p[2] < 13.0 + 1.7, "{}", p[2]);
                }
            }
        }
    }
}
