//! What one can say and call in over the radio or the telephone: lines of text over the world.

use std::sync::{LazyLock, Mutex, MutexGuard};

use mod_api::{ClientHost, CursorShape, FocusKind, ScreenRenderPostEvent};

use crate::ID;
use crate::net::{self, Call};
use crate::radio::{MISSIONS, WORDS};

const ROW: f32 = 14.0;
/// How wide each of the two lists is, and the room between them.
const WIDE: f32 = 132.0;
const GAP: f32 = 26.0;

const TITLE: u32 = 0xFFE8_DCC0;
const TEXT: u32 = 0xFFFF_FFFF;
const FAINT: u32 = 0xFFA8_A090;
const BRASS: u32 = 0xFFB8_9450;

#[derive(Default)]
struct State {
    opening: bool,
    closing: bool,
    /// The page is on the screen, and not a bench's.
    open: bool,
    /// Through a telephone, which only carries words.
    phone: bool,
    spots: Vec<([f32; 4], u8)>,
    picked: Option<u8>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn ask_open(phone: bool) {
    let mut st = state();
    st.opening = true;
    st.phone = phone;
}

pub fn ask_close() {
    state().closing = true;
}

pub fn is_open() -> bool {
    state().open
}

pub fn click(mouse: [f32; 2], button: i32) {
    let mut st = state();
    if button == 0 {
        st.picked = st
            .spots
            .iter()
            .find(|(r, _)| inside(*r, mouse))
            .map(|(_, n)| *n);
    }
}

fn inside([x, y, w, h]: [f32; 4], [mx, my]: [f32; 2]) -> bool {
    (x..x + w).contains(&mx) && (y..y + h).contains(&my)
}

/// Once a tick.
pub fn tick(host: &mut dyn ClientHost) {
    let (opening, closing, picked, open) = {
        let mut st = state();
        let st = &mut *st;
        (
            std::mem::take(&mut st.opening),
            std::mem::take(&mut st.closing),
            st.picked.take(),
            st.open,
        )
    };
    if opening && host.current_screen().is_none() && host.mod_screen_open(ID) {
        let mut st = state();
        st.open = true;
        st.spots.clear();
        return;
    }
    if !open {
        return;
    }
    if let (Some(what), Some(ch)) = (picked, net::channels()) {
        let _ = ch.call.send(host, &Call { what });
    }
    if closing || picked.is_some() {
        host.mod_screen_close(ID);
    }
    if host.mod_screen() != Some(ID) {
        state().open = false;
    }
}

pub fn draw(host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
    let phone = state().phone;
    let mouse = event.screen.mouse;
    let draw = &mut *event.draw;
    let words = |key: String| host.translate(&key).unwrap_or(key);
    let size = draw.size();
    draw.fill_gradient([0.0, 0.0, size[0], size[1]], 0x5010_100C, 0xB008_0806);
    let wide = if phone { WIDE } else { WIDE * 2.0 + GAP };
    let x = ((size[0] - wide) / 2.0).floor();
    let y = ((size[1] - ROW * 9.0) / 2.0).floor();
    let mut spots = Vec::new();
    let mut list =
        |at: [f32; 2], title: &str, lines: Vec<(String, Option<String>)>, first: usize| {
            let title = words(format!("screen.{ID}.{title}"));
            draw.text(&title, at, BRASS, true);
            draw.fill([at[0], at[1] + 11.0, WIDE, 1.0], 0x80B8_9450);
            let mut y = at[1] + 16.0;
            for (i, (line, under)) in lines.into_iter().enumerate() {
                let high = if under.is_some() { ROW + 10.0 } else { ROW };
                let rect = [at[0] - 8.0, y - 3.0, WIDE + 8.0, high];
                let hovered = inside(rect, mouse);
                if hovered {
                    draw.fill([at[0] - 8.0, y - 1.0, 2.0, high - 5.0], BRASS);
                    draw.request_cursor(CursorShape::PointingHand);
                }
                draw.text(&line, [at[0], y], if hovered { TEXT } else { TITLE }, true);
                if let Some(under) = under {
                    draw.text(&under, [at[0], y + 10.0], FAINT, true);
                }
                draw.focus_target(rect, FocusKind::Row);
                spots.push((rect, (first + i) as u8));
                y += high;
            }
        };
    let said = WORDS.map(|w| (words(format!("radio.{ID}.{w}")), None));
    list([x, y], "radio_words", said.into(), 0);
    if !phone {
        let called = MISSIONS.each_ref().map(|m| {
            let (item, n) = m.cost;
            let key = format!("item.{}", item.replace(':', "."));
            let line = words(format!("radio.{ID}.{}", m.id));
            (line, Some(format!("{n} × {}", words(key))))
        });
        let at = [x + WIDE + GAP, y];
        list(at, "radio_missions", called.into(), WORDS.len());
        let hint = words(format!("screen.{ID}.radio_hint"));
        draw.text(&hint, [at[0], y + ROW * 9.0 - 8.0], FAINT, true);
    }
    state().spots = spots;
}
