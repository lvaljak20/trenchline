//! What one can say and call in over the radio or the telephone: lines of text over the world.

use std::sync::{LazyLock, Mutex, MutexGuard};

use mod_api::{ClientHost, CursorShape, FocusKind, ScreenRenderPostEvent};

use crate::ID;
use crate::battery::ORDERS;
use crate::net::{self, Call, Mark};
use crate::radio::{MISSIONS, WORDS};

const ROW: f32 = 14.0;
/// The most marks that are listed. In what is clicked, targets are counted from `TARGETS` on.
const LISTED: usize = 5;
const TARGETS: u8 = 100;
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
    /// The mark to call something in on, or -1 for where the player looks.
    target: i32,
    /// The marks as they are listed.
    marks: Vec<i32>,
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
        drop(st);
        // The last thing that this player marked is most likely what they want hit.
        let last = listed().into_iter().find(|m| m.mine);
        state().target = last.map_or(-1, |m| m.id);
        return;
    }
    if !open {
        return;
    }
    if let Some(n) = picked.filter(|n| *n >= TARGETS) {
        let mut st = state();
        let mark = usize::from(n - TARGETS).checked_sub(1);
        st.target = mark.and_then(|n| st.marks.get(n).copied()).unwrap_or(-1);
        return;
    }
    if let (Some(what), Some(ch)) = (picked, net::channels()) {
        let mark = state().target;
        let _ = ch.call.send(host, &Call { what, mark });
    }
    if closing || picked.is_some() {
        host.mod_screen_close(ID);
    }
    if host.mod_screen() != Some(ID) {
        state().open = false;
    }
}

/// One's own marks first, the latest at the top.
fn listed() -> Vec<Mark> {
    let mut all = super::plot::marks();
    all.sort_by_key(|m| (!m.mine, -m.id));
    all.truncate(LISTED);
    all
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
    let marks = if phone { Vec::new() } else { listed() };
    let target = {
        let mut st = state();
        st.marks = marks.iter().map(|m| m.id).collect();
        // A mark that is gone is no target.
        if !st.marks.contains(&st.target) {
            st.target = -1;
        }
        st.target
    };
    // Both titles, the targets, and what can be called in.
    let rows = marks.len() + 1 + MISSIONS.len();
    let high = if phone {
        ROW * 9.0
    } else {
        ROW * (rows.max(WORDS.len() + ORDERS.len())) as f32 + 54.0
    };
    // A little higher than the middle, clear of the hearts.
    let y = ((size[1] - high) / 2.0 - 12.0).max(6.0).floor();
    let mut spots = Vec::new();
    let mut under: Option<u8> = None;
    let mut list = |at: [f32; 2], title: &str, lines: Vec<Line>, first: u8| -> f32 {
        let title = words(format!("screen.{ID}.{title}"));
        draw.text(&title, at, BRASS, true);
        draw.fill([at[0], at[1] + 11.0, WIDE, 1.0], 0x80B8_9450);
        let mut y = at[1] + 16.0;
        for (i, line) in lines.into_iter().enumerate() {
            let rect = [at[0] - 8.0, y - 3.0, WIDE + 8.0, ROW];
            let hovered = inside(rect, mouse);
            let n = first + i as u8;
            if hovered {
                under = Some(n);
                draw.request_cursor(CursorShape::PointingHand);
            }
            if hovered || line.chosen {
                draw.fill([at[0] - 8.0, y - 1.0, 2.0, 9.0], BRASS);
            }
            let bright = hovered || line.chosen;
            draw.text(&line.sign, [at[0], y], line.colour, true);
            let left = at[0] + if line.sign.is_empty() { 0.0 } else { 11.0 };
            draw.text(
                &line.text,
                [left, y],
                if bright { TEXT } else { TITLE },
                true,
            );
            let wide = draw.text_width(&line.right);
            draw.text(&line.right, [at[0] + WIDE - wide, y], FAINT, true);
            draw.focus_target(rect, FocusKind::Row);
            spots.push((rect, n));
            y += ROW;
        }
        y
    };
    let said = WORDS.map(|w| Line::plain(words(format!("radio.{ID}.{w}"))));
    let said_to = list([x, y], "radio_words", said.into(), 0);
    let first_order = (WORDS.len() + MISSIONS.len()) as u8;
    let guns = super::kit::battery();
    if !phone {
        let orders = ORDERS.map(|w| Line::plain(words(format!("radio.{ID}.{w}"))));
        list([x, said_to + 8.0], "radio_guns", orders.into(), first_order);
    }
    if !phone {
        let right = x + WIDE + GAP;
        let me = host.local_player().and_then(|p| p.entity().position(host));
        let far = |m: &Mark| {
            let [x, _, z] = me.unwrap_or_default();
            (f64::from(m.x) - x).hypot(f64::from(m.z) - z)
        };
        let mut to = vec![Line {
            chosen: target < 0,
            ..Line::plain(words(format!("screen.{ID}.radio_look")))
        }];
        to.extend(marks.iter().map(|m| {
            let (sign, colour) = super::plot::mark_looks(m.kind);
            let place = || words(format!("screen.{ID}.radio_place"));
            Line {
                sign: sign.to_owned(),
                colour,
                text: if m.name.is_empty() {
                    place()
                } else {
                    m.name.clone()
                },
                right: format!("{:.0} m", far(m)),
                chosen: target == m.id,
            }
        }));
        let below = list([right, y], "radio_target", to, TARGETS);
        let calls = MISSIONS.each_ref();
        let calls = calls.map(|m| Line::plain(words(format!("radio.{ID}.{}", m.id))));
        let first = WORDS.len();
        let end = list(
            [right, below + 8.0],
            "radio_missions",
            calls.into(),
            first as u8,
        );
        // What is under the mouse takes this.
        let mission = under.and_then(|n| MISSIONS.get(usize::from(n).checked_sub(first)?));
        let hint = match mission {
            Some(m) => {
                let (item, n) = m.cost;
                let name = words(format!("item.{}", item.replace(':', ".")));
                format!("{n} × {name}")
            }
            None => {
                match under.and_then(|n| ORDERS.get(usize::from(n.checked_sub(first_order)?))) {
                    Some(order) => words(format!("screen.{ID}.{order}")),
                    None => words(format!("screen.{ID}.radio_hint")),
                }
            }
        };
        draw.text(&hint, [right, end + 4.0], FAINT, true);
        let has = words(format!("screen.{ID}.radio_shells"));
        let has = has.replacen("%s", &guns.guns.to_string(), 1);
        let has = has.replacen("%s", &guns.shells.to_string(), 1);
        let wide = draw.text_width(&has);
        draw.text(&has, [x + WIDE - wide, said_to + 8.0], FAINT, true);
    }
    state().spots = spots;
}

/// A line that can be clicked.
#[derive(Default)]
struct Line {
    sign: String,
    colour: u32,
    text: String,
    right: String,
    chosen: bool,
}

impl Line {
    fn plain(text: String) -> Self {
        Self {
            text,
            ..Self::default()
        }
    }
}
