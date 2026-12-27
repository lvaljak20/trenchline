//! Grenades and the flare pistol in the player's hand: a held button cooks a grenade, letting go
//! throws it.

use std::sync::{Mutex, MutexGuard};

use mod_api::{ClientHost, Hand, LivingRef};

use crate::items;
use crate::net::{self, Fire, Prime, Throw};

#[derive(Clone, Copy, PartialEq)]
enum Held {
    Grenade,
    FlarePistol,
}

struct State {
    held: Option<Held>,
    /// A button went down since the last tick; whether it was the one for a soft throw.
    pressed: Option<bool>,
    /// The pin is out: from which slot, and with which button.
    primed: Option<(usize, bool)>,
}

static STATE: Mutex<State> = Mutex::new(State {
    held: None,
    pressed: None,
    primed: None,
});

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn holds() -> bool {
    state().held.is_some()
}

pub fn press(soft: bool) {
    state().pressed = Some(soft);
}

fn in_hand(host: &dyn ClientHost) -> Option<(usize, Held)> {
    let player = host.local_player()?;
    let stack = LivingRef::new(player.entity()).hand_item(host, Hand::Main)?;
    let held = if items::grenade(&stack).is_some() {
        Held::Grenade
    } else if items::catalog()?.gear.flare_pistol == stack.item() {
        Held::FlarePistol
    } else {
        return None;
    };
    Some((player.selected_slot(host)?, held))
}

/// Once a tick.
pub fn tick(host: &mut dyn ClientHost) {
    let held = in_hand(host);
    let (pressed, primed) = {
        let mut st = state();
        st.held = held.map(|(_, h)| h);
        // Put away, the grenade falls at the feet: the server sees to that.
        if st
            .primed
            .is_some_and(|(slot, _)| held != Some((slot, Held::Grenade)))
        {
            st.primed = None;
        }
        (st.pressed.take(), st.primed)
    };
    let (Some((slot, held)), Some(ch)) = (held, net::channels()) else {
        return;
    };
    let look = host.local_player().and_then(|p| p.entity().rotation(host));
    let Some([yaw, pitch]) = look else { return };
    match (held, primed, pressed) {
        (Held::FlarePistol, _, Some(_)) => {
            let fire = Fire {
                slot: slot as u8,
                yaw,
                pitch,
            };
            let _ = ch.flare.send(host, &fire);
        }
        (Held::Grenade, None, Some(soft)) => {
            state().primed = Some((slot, soft));
            let _ = ch.prime.send(host, &Prime { slot: slot as u8 });
        }
        (Held::Grenade, Some((_, soft)), _) => {
            let key = if soft { "key.use" } else { "key.attack" };
            let down = matches!(host.mapping(key), Ok(Some(m)) if m.down);
            if !down {
                state().primed = None;
                let _ = ch.throw.send(host, &Throw { yaw, pitch, soft });
            }
        }
        _ => {}
    }
}
