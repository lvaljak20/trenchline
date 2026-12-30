//! Where to shoot: a map of the land from above to lay a gun by, a radar's round screen, and the
//! marks on targets in the world.

use std::collections::HashMap;
use std::f32::consts::TAU;
use std::sync::{LazyLock, Mutex, MutexGuard};

use mod_api::{
    BlockState, ClientHost, CursorShape, DrawContext, FocusKind, Heightmap, Identifier,
    RenderLevelStageEvent, ScreenRenderPostEvent, SoundPlay, SurfaceColumn, WorldDepth, WorldText,
};

use super::guns::{self, Manned, Path};
use crate::engine::artillery::{self as rules, Reach};
use crate::engine::ballistics::V3;
use crate::net::{self, Blip, Known, Lay, Mark, MarkIt, Watch};
use crate::{ID, artillery, spotting};

const TEXTURE: &str = "trenchline:plot";
/// The map is so many points wide, and so many of its rows are drawn at once.
const POINTS: i32 = 160;
const ROWS: i32 = 2;
/// The most rows drawn in a tick, and the milliseconds after which no more are begun: the game
/// stops a mod that keeps it waiting.
const MOST_ROWS: i32 = 10;
const PATIENCE: u64 = 3;
/// Grass has one colour in a square of so many blocks. The game mixes it from the land all around,
/// which takes it long.
const TINTED: i32 = 8;
/// Milliseconds for which a map that was drawn is good.
const LASTS: u64 = 30_000;
/// How many blocks one point of the map can be.
const STEPS: [i32; 3] = [1, 2, 4];

/// Degrees a radar's dish turns in a tick. Its light on the screen goes with it.
pub const TURNS_A_TICK: f64 = 5.0;

const LIST: f32 = 124.0;
const GAP: f32 = 18.0;
const ROW: f32 = 13.0;
/// The most targets in the list.
const LISTED: usize = 7;

const TITLE: u32 = 0xFFE8_DCC0;
const TEXT: u32 = 0xFFFF_FFFF;
const FAINT: u32 = 0xFFA8_A090;
const BRASS: u32 = 0xFFB8_9450;
const GOOD: u32 = 0xFF8C_E86A;
const BAD: u32 = 0xFFFF_5A4A;
const GREEN: u32 = 0x5C_F07A;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Act {
    Field(usize),
    Lay,
    ByEye,
    Arc,
    /// Something that is known of, by its number or its place.
    Target(i32, [i32; 2]),
}

struct Map {
    middle: [i32; 2],
    step: i32,
    /// Rows drawn so far.
    done: i32,
    /// The heights of the last row, for the shade of the next.
    last: Vec<Option<i32>>,
    /// When it was begun, by the game's clock.
    began: u64,
    tints: HashMap<(BlockState, [i32; 2]), Option<u32>>,
}

/// Where the map is on the screen, and what of the land it shows.
#[derive(Clone, Copy, Default)]
struct View {
    at: [f32; 2],
    side: f32,
    middle: [f64; 2],
    /// Blocks for each pixel of the screen.
    scale: f64,
}

impl View {
    fn on_screen(&self, x: f64, z: f64) -> [f32; 2] {
        let half = self.side / 2.0;
        [
            self.at[0] + half + ((x - self.middle[0]) / self.scale) as f32,
            self.at[1] + half + ((z - self.middle[1]) / self.scale) as f32,
        ]
    }

    fn in_world(&self, [x, y]: [f32; 2]) -> [f64; 2] {
        let half = self.side / 2.0;
        [
            self.middle[0] + f64::from(x - self.at[0] - half) * self.scale,
            self.middle[1] + f64::from(y - self.at[1] - half) * self.scale,
        ]
    }

    fn holds(&self, [x, y]: [f32; 2]) -> bool {
        let inside = |v: f32, from: f32| (from..from + self.side).contains(&v);
        inside(x, self.at[0]) && inside(y, self.at[1])
    }
}

#[derive(Default)]
struct State {
    opening: Option<bool>,
    closing: bool,
    open: bool,
    /// A radar's own screen, not the map of a gun.
    scope: bool,
    /// X and Z as they are typed, which of them is typed at, and whether the next key begins anew.
    typed: [String; 2],
    field: usize,
    fresh: bool,
    zoom: usize,
    known: Known,
    /// When that came, by the game's clock.
    came: u64,
    map: Option<Map>,
    /// The map was opened since the last tick.
    anew: bool,
    view: View,
    spots: Vec<([f32; 4], Act)>,
    picked: Option<Act>,
    /// By the block: its colour on a map.
    colours: HashMap<BlockState, Paint>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn on_known(known: Known) {
    let mut st = state();
    st.known = known;
    st.came = 0;
}

pub fn ask_open(scope: bool) {
    state().opening = Some(scope);
}

pub fn ask_close() {
    state().closing = true;
}

pub fn is_open() -> bool {
    state().open
}

fn inside([x, y, w, h]: [f32; 4], [mx, my]: [f32; 2]) -> bool {
    (x..x + w).contains(&mx) && (y..y + h).contains(&my)
}

pub fn scroll(by: f64) {
    let mut st = state();
    let last = STEPS.len() - 1;
    st.zoom = if by > 0.0 {
        st.zoom.saturating_sub(1)
    } else {
        (st.zoom + 1).min(last)
    };
}

pub fn click(mouse: [f32; 2], button: i32) {
    if button != 0 {
        return;
    }
    let mut st = state();
    let hit = st.spots.iter().find(|(r, _)| inside(*r, mouse));
    st.picked = hit.map(|(_, act)| *act);
    if st.picked.is_none() && !st.scope && st.view.holds(mouse) {
        let [x, z] = st.view.in_world(mouse).map(|v| v.floor() as i32);
        st.picked = Some(Act::Target(-1, [x, z]));
    }
}

pub fn typed(c: char) {
    let mut st = state();
    if st.scope || !(c.is_ascii_digit() || c == '-') {
        return;
    }
    let (n, fresh) = (st.field, std::mem::take(&mut st.fresh));
    let text = &mut st.typed[n];
    if fresh {
        text.clear();
    }
    if text.len() < 8 && (c != '-' || text.is_empty()) {
        text.push(c);
    }
}

/// A key on the open screen. Whether it was for this one.
pub fn key(host: &dyn ClientHost, key: &str) -> bool {
    if !is_open() {
        return false;
    }
    let same = host.mod_key(ID, "map").is_some_and(|(set, _)| set == key);
    let mut st = state();
    match key.trim_start_matches("key.keyboard.") {
        _ if same => st.closing = true,
        "backspace" => {
            let n = st.field;
            if std::mem::take(&mut st.fresh) {
                st.typed[n].clear();
            }
            st.typed[n].pop();
        }
        "tab" => {
            st.field = 1 - st.field;
            st.fresh = true;
        }
        "enter" | "keypad.enter" => st.picked = Some(Act::Lay),
        _ => return false,
    }
    true
}

/// The place typed, if it is one.
fn place(typed: &[String; 2]) -> Option<[i32; 2]> {
    let [x, z] = typed.each_ref().map(|t| t.parse::<i32>().ok());
    Some([x?, z?])
}

/// Once a tick.
pub fn tick(host: &mut dyn ClientHost) {
    if host.local_player().is_none() {
        let mut st = state();
        let colours = std::mem::take(&mut st.colours);
        *st = State::default();
        st.colours = colours;
        return;
    }
    let (opening, closing, picked, open, scope) = {
        let mut st = state();
        let st = &mut *st;
        (
            st.opening.take(),
            std::mem::take(&mut st.closing),
            st.picked.take(),
            st.open,
            st.scope,
        )
    };
    if let Some(scope) = opening
        && host.current_screen().is_none()
        && host.mod_screen_open(ID)
    {
        opened(scope);
        return;
    }
    if !open {
        return;
    }
    if let Some(act) = picked {
        work(host, act, scope);
    }
    let left = !scope && !guns::manned();
    if closing || left {
        host.mod_screen_close(ID);
    }
    if host.mod_screen() != Some(ID) {
        state().open = false;
        if let Some(ch) = net::channels().filter(|_| scope) {
            let _ = ch.watch.send(host, &Watch { on: false });
        }
        return;
    }
    if !scope {
        survey(host);
    }
}

fn opened(scope: bool) {
    let gun = guns::at_hand();
    let mut st = state();
    st.open = true;
    st.anew = true;
    st.scope = scope;
    st.spots.clear();
    st.field = 0;
    st.fresh = true;
    if let Some((gun, path)) = gun {
        // As wide as the gun shoots.
        let far = (1..=14).map(|n| rules::range(gun.piece, f64::from(n) * 5.0));
        let far = far.fold(0.0, f64::max);
        st.zoom = if far > 180.0 { 2 } else { 1 };
        let at = gun.saved.laid.or(path.wanted.map(|(at, _)| at));
        let at = at.unwrap_or(artillery::pivot(gun.pos, gun.piece));
        st.typed = [at[0], at[2]].map(|v| format!("{:.0}", v.floor()));
    }
}

fn work(host: &mut dyn ClientHost, act: Act, scope: bool) {
    let Some(ch) = net::channels() else { return };
    let click = SoundPlay::ui("minecraft:ui.button.click").with_volume(0.3);
    host.play_local_sound(&click, 0);
    match act {
        Act::Field(n) => {
            let mut st = state();
            st.field = n;
            st.fresh = true;
        }
        Act::Lay => {
            let typed = state().typed.clone();
            if let Some([x, z]) = place(&typed) {
                let _ = ch.lay.send(host, &Lay { x, z, who: -1 });
            }
            state().fresh = true;
        }
        Act::Target(who, _) if scope => {
            let _ = ch.mark.send(host, &MarkIt { who, kind: 0 });
        }
        Act::Target(who, [x, z]) => {
            let _ = ch.lay.send(host, &Lay { x, z, who });
            let mut st = state();
            st.typed = [x, z].map(|v| v.to_string());
            st.fresh = true;
        }
        Act::ByEye => guns::ask(net::GUN_BY_EYE),
        Act::Arc => guns::ask(net::GUN_ARC),
    }
}

// ---------------------------------------------------------------- the map

/// How light a point of the map is, as on a vanilla map: by the height of the land to its north.
fn shade(here: i32, north: Option<i32>) -> u8 {
    match north {
        Some(n) if here > n => 2,
        Some(n) if here < n => 0,
        _ => 1,
    }
}

/// How light each of those is.
const LIGHT: [f32; 3] = [0.74, 0.9, 1.06];

/// What a block looks like from above.
#[derive(Clone, Copy)]
struct Paint {
    rgb: [u8; 3],
    /// Grass and leaves take their colour from where they are.
    tint: Option<i32>,
}

impl Default for Paint {
    fn default() -> Self {
        Self {
            rgb: [92, 88, 78],
            tint: None,
        }
    }
}

/// The mean colour of a picture, of its pixels that are not clear.
fn mean(rgba: &[u8]) -> Option<[u8; 3]> {
    let seen = rgba.as_chunks::<4>().0.iter().filter(|p| p[3] > 127);
    let (mut sum, mut n) = ([0u32; 3], 0);
    for p in seen {
        n += 1;
        for i in 0..3 {
            sum[i] += u32::from(p[i]);
        }
    }
    (n > 0).then(|| sum.map(|v| (v / n) as u8))
}

/// Learns the colours of the blocks here that were not seen before.
fn learn(host: &mut dyn ClientHost, columns: &[Option<SurfaceColumn>]) {
    let mut new: Vec<BlockState> = Vec::new();
    {
        let st = state();
        for c in columns.iter().flatten() {
            if !st.colours.contains_key(&c.block) && !new.contains(&c.block) {
                new.push(c.block);
            }
        }
    }
    if new.is_empty() {
        return;
    }
    const UP: usize = 1;
    let mut shown = Vec::new();
    for sprites in host.block_sprites(&new) {
        let top = sprites.as_ref().and_then(|s| s.sides[UP].first());
        let tint = top.map(|f| f.tint_index).filter(|n| *n >= 0);
        let sprite = top.map(|f| f.sprite).or(sprites.and_then(|s| s.particle));
        shown.push((sprite, tint));
    }
    let wanted: Vec<_> = shown.iter().filter_map(|(s, _)| *s).collect();
    let mut pixels = host.sprite_pixels(&wanted).unwrap_or_default().into_iter();
    for (block, (sprite, tint)) in new.into_iter().zip(shown) {
        let picture = sprite.and_then(|_| pixels.next().flatten());
        let rgb = if block.block().id(host) == "minecraft:water" {
            Some([170, 190, 214])
        } else {
            picture.and_then(|p| mean(&p))
        };
        let paint = rgb.map_or(Paint::default(), |rgb| Paint { rgb, tint });
        state().colours.insert(block, paint);
    }
}

/// Draws the next rows of the map.
fn survey(host: &mut dyn ClientHost) {
    let opened = std::mem::take(&mut state().anew);
    let Some((gun, _)) = guns::at_hand() else {
        return;
    };
    let Ok(id) = Identifier::parse(TEXTURE) else {
        return;
    };
    let middle = [gun.pos[0], gun.pos[2]];
    let step = STEPS[state().zoom];
    let began = host.millis();
    let kept = state().map.take();
    let good = |m: &Map| {
        // What is shown stays as it is until the map is opened again.
        let fresh = began.saturating_sub(m.began) < LASTS || !opened;
        m.middle == middle && m.step == step && fresh
    };
    let mut map = match kept.filter(good) {
        Some(map) => map,
        None => {
            let empty: Vec<u8> = [0x24, 0x22, 0x1C, 0xFF].repeat((POINTS * POINTS) as usize);
            let side = POINTS as u32;
            // It is there already after the first time.
            if host
                .update_dynamic_texture(&id, side, side, &empty)
                .is_err()
                && host
                    .create_dynamic_texture(&id, side, side, &empty)
                    .is_err()
            {
                return;
            }
            Map {
                middle,
                step,
                done: 0,
                last: Vec::new(),
                began,
                tints: HashMap::new(),
            }
        }
    };
    let until = map.done + MOST_ROWS;
    while map.done < POINTS.min(until) && host.millis().saturating_sub(began) < PATIENCE {
        let rows = ROWS.min(POINTS - map.done);
        let first = if map.last.is_empty() { -1 } else { 0 };
        let mut columns = Vec::new();
        for row in first..rows {
            for x in 0..POINTS {
                let at = |n: i32, middle: i32| middle + (n - POINTS / 2) * step;
                columns.push((at(x, middle[0]), at(map.done + row, middle[1])));
            }
        }
        let Ok(found) = host.client_surface_columns(&columns, Heightmap::MotionBlocking) else {
            break;
        };
        learn(host, &found);
        let mut found = found.chunks(POINTS as usize);
        if first < 0 {
            let row = found.next().unwrap_or_default();
            map.last = row.iter().map(|c| c.as_ref().map(|c| c.height)).collect();
        }
        let mut pixels = Vec::with_capacity((rows * POINTS * 4) as usize);
        for row in found {
            for (n, column) in row.iter().enumerate() {
                let at =
                    columns[(first.unsigned_abs() as usize) * POINTS as usize + pixels.len() / 4];
                let Some(c) = column else {
                    pixels.extend([0x24, 0x22, 0x1C, 0xFF]);
                    continue;
                };
                let paint = state().colours.get(&c.block).copied().unwrap_or_default();
                let tint = paint.tint.and_then(|index| {
                    let square = [at.0, at.1].map(|v| v.div_euclid(TINTED));
                    let kept = map.tints.entry((c.block, square));
                    *kept.or_insert_with(|| {
                        let [x, z] = square.map(|v| v * TINTED + TINTED / 2);
                        host.block_tint_color(c.block, index, [x, c.height - 1, z])
                    })
                });
                let [_, r, g, b] = tint.unwrap_or(0xFF_FFFF).to_be_bytes();
                let light = LIGHT[usize::from(shade(c.height, map.last[n]))];
                for (part, tint) in paint.rgb.into_iter().zip([r, g, b]) {
                    let part = f32::from(part) * f32::from(tint) / 255.0 * light;
                    pixels.push(part.min(255.0) as u8);
                }
                pixels.push(0xFF);
            }
            map.last = row.iter().map(|c| c.as_ref().map(|c| c.height)).collect();
        }
        let size = [POINTS as u32, rows as u32];
        let _ = host.update_dynamic_texture_region(&id, [0, map.done as u32], size, &pixels);
        map.done += rows;
    }
    state().map = Some(map);
}

// ---------------------------------------------------------------- drawing

fn stroke(draw: &mut dyn DrawContext, a: [f32; 2], b: [f32; 2], wide: f32, colour: u32) {
    let (x, y) = (b[0] - a[0], b[1] - a[1]);
    let long = x.hypot(y).max(1e-3);
    let (nx, ny) = (-y / long * wide / 2.0, x / long * wide / 2.0);
    draw.quad(
        [
            [a[0] + nx, a[1] + ny],
            [b[0] + nx, b[1] + ny],
            [b[0] - nx, b[1] - ny],
            [a[0] - nx, a[1] - ny],
        ],
        colour,
    );
}

fn circle(draw: &mut dyn DrawContext, [x, y]: [f32; 2], r: f32, wide: f32, colour: u32) {
    let parts = (r.sqrt() * 7.0).clamp(12.0, 96.0) as u32;
    let at = |n: u32| {
        let a = n as f32 / parts as f32 * TAU;
        [x + a.cos() * r, y + a.sin() * r]
    };
    for n in 0..parts {
        stroke(draw, at(n), at(n + 1), wide, colour);
    }
}

fn disc(draw: &mut dyn DrawContext, [x, y]: [f32; 2], r: f32, colour: u32) {
    let at = |n: u32| {
        let a = n as f32 / 72.0 * TAU;
        [x + a.cos() * r, y + a.sin() * r]
    };
    for n in (0..72).step_by(2) {
        draw.quad([[x, y], at(n + 2), at(n + 1), at(n)], colour);
    }
}

fn diamond(draw: &mut dyn DrawContext, [x, y]: [f32; 2], r: f32, colour: u32) {
    let shape = |r: f32| [[x, y - r], [x - r, y], [x, y + r], [x + r, y]];
    draw.quad(shape(r + 1.0), 0xC000_0000);
    draw.quad(shape(r), colour);
}

fn colour_of(kind: u8) -> u32 {
    match kind {
        spotting::FRIEND => 0xFF6C_B8FF,
        spotting::PLAYER => 0xFFFF_F0C0,
        spotting::FLYER => 0xFFFF_D24A,
        spotting::SHELL => 0xFFFF_FFFF,
        _ => 0xFFFF_5A4A,
    }
}

fn name_of(kind: u8) -> &'static str {
    match kind {
        spotting::FRIEND => "friend",
        spotting::PLAYER => "player",
        spotting::FLYER => "flyer",
        spotting::SHELL => "shell",
        _ => "enemy",
    }
}

/// Where a thing on the radar is by now.
fn now_at(b: &Blip, ticks: f64) -> [f64; 2] {
    let ticks = ticks.min(20.0);
    [
        f64::from(b.x) + f64::from(b.vx) * ticks,
        f64::from(b.z) + f64::from(b.vz) * ticks,
    ]
}

/// What is known, with its age in ticks.
fn known(host: &dyn ClientHost) -> (Known, f64) {
    let clock = host.millis();
    let mut st = state();
    if st.came == 0 {
        st.came = clock;
    }
    let age = clock.saturating_sub(st.came) as f64 / 50.0;
    (st.known.clone(), age)
}

pub fn draw(host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
    let scope = state().scope;
    let (known, age) = known(host);
    let mouse = event.screen.mouse;
    let draw = &mut *event.draw;
    let [w, h] = draw.size();
    draw.fill_gradient([0.0, 0.0, w, h], 0x7810_100C, 0xC808_0806);
    let side = (h - 52.0).min(w - LIST - GAP - 24.0).clamp(96.0, 260.0);
    let side = side.floor();
    let x = ((w - side - GAP - LIST) / 2.0).floor();
    let y = ((h - side) / 2.0 - 4.0).floor();
    let list = [x + side + GAP, y];
    let mut spots = Vec::new();
    let view = if scope {
        let Some(radar) = known.radar else { return };
        View {
            at: [x, y],
            side,
            middle: [f64::from(radar.x) + 0.5, f64::from(radar.z) + 0.5],
            scale: 2.0 * spotting::SEES / f64::from(side - 14.0),
        }
    } else {
        let Some((gun, path)) = guns::at_hand() else {
            return;
        };
        let zoom = STEPS[state().zoom];
        let view = View {
            at: [x, y],
            side,
            middle: [f64::from(gun.pos[0]) + 0.5, f64::from(gun.pos[2]) + 0.5],
            scale: f64::from(POINTS * zoom) / f64::from(side),
        };
        draw_map(draw, &view, &gun, &path);
        view
    };
    if scope {
        draw_scope(host, draw, &view);
    }
    let sweep = sweep(host);
    let mut under = None;
    let middle = view.on_screen(view.middle[0], view.middle[1]);
    for b in &known.blips {
        let at = now_at(b, age);
        let [px, py] = view.on_screen(at[0], at[1]);
        let off = (px - middle[0]).hypot(py - middle[1]);
        if !view.holds([px, py]) || (scope && off > side / 2.0 - 6.0) {
            continue;
        }
        let mut colour = colour_of(b.kind);
        if scope {
            // It is lit when the beam passes, and fades until the next time.
            let angle = (px - middle[0]).atan2(middle[1] - py);
            let since = (sweep - angle).rem_euclid(TAU) / TAU;
            let light = 0.3 + 0.7 * (1.0 - since).powi(2);
            colour = colour & 0xFF_FFFF | ((light * 255.0) as u32) << 24;
        }
        if b.kind == spotting::SHELL {
            draw.fill([px - 0.5, py - 0.5, 1.5, 1.5], colour);
            continue;
        }
        let half = 1.75;
        draw.fill([px - half, py - half, half * 2.0, half * 2.0], colour);
        let rect = [px - 5.0, py - 5.0, 10.0, 10.0];
        spots.push((rect, Act::Target(b.who, at.map(|v| v.floor() as i32))));
        if inside(rect, mouse) {
            circle(draw, [px, py], 5.0, 1.0, TEXT);
            under = Some((name_of(b.kind).to_owned(), at));
            draw.request_cursor(CursorShape::PointingHand);
        }
    }
    for m in &known.marks {
        let [px, py] = view.on_screen(m.x.into(), m.z.into());
        if view.holds([px, py]) {
            circle(draw, [px, py], 6.0, 1.0, mark_looks(m.kind).1);
            let rect = [px - 6.0, py - 6.0, 12.0, 12.0];
            spots.push((
                rect,
                Act::Target(m.who, [m.x, m.z].map(|v| v.floor() as i32)),
            ));
        }
    }
    let words = |key: &str| {
        let key = format!("screen.{ID}.{key}");
        host.translate(&key).unwrap_or(key)
    };
    // What lies under the mouse.
    if view.holds(mouse) {
        let (name, at) = match under {
            Some((name, at)) => (format!("{}   ", words(&name)), at),
            None => (String::new(), view.in_world(mouse)),
        };
        let far = (at[0] - view.middle[0]).hypot(at[1] - view.middle[1]);
        let place = format!("X {:.0}  Z {:.0}", at[0].floor(), at[1].floor());
        let line = format!("{name}{place}   {far:.0} m");
        draw.text(&line, [x, y + side + 6.0], TITLE, true);
    } else {
        let hint = words(if scope { "scope_hint" } else { "map_hint" });
        draw.text(&hint, [x, y + side + 6.0], FAINT, true);
    }
    let gun = guns::at_hand().filter(|_| !scope);
    column(host, draw, &mut spots, list, mouse, gun, &known, &view);
    let mut st = state();
    st.spots = spots;
    st.view = view;
}

/// Where a radar's beam points now, clockwise from north.
fn sweep(host: &dyn ClientHost) -> f32 {
    let ticks = (host.millis() % 3_600_000) as f64 / 50.0;
    ((ticks * TURNS_A_TICK).rem_euclid(360.0) as f32).to_radians()
}

/// The land, how far the gun shoots, and where it points and hits.
fn draw_map(draw: &mut dyn DrawContext, view: &View, gun: &Manned, path: &Path) {
    let ([x, y], side) = (view.at, view.side);
    draw.fill([x - 1.0, y - 1.0, side + 2.0, side + 2.0], 0xFF14_120E);
    let whole = POINTS as f32;
    let (from, to) = ([0.0, 0.0, whole, whole], [x, y, side, side]);
    draw.sprite(TEXTURE, from, to, None);
    if draw.push_clip([x, y, side, side]).is_err() {
        return;
    }
    let middle = view.on_screen(view.middle[0], view.middle[1]);
    let ups = (0..=24).map(|n| {
        let part = f64::from(n) / 24.0;
        rules::range(
            gun.piece,
            gun.piece.low + (gun.piece.high - gun.piece.low) * part,
        )
    });
    let ups: Vec<f64> = ups.collect();
    let far = ups.iter().copied().fold(0.0, f64::max);
    circle(draw, middle, (far / view.scale) as f32, 1.0, 0xC0FF_FFFF);
    // A gun that cannot shoot level has land before it that it cannot hit.
    if gun.piece.low > 20.0 {
        let near = ups.iter().copied().fold(f64::INFINITY, f64::min);
        circle(draw, middle, (near / view.scale) as f32, 1.0, 0x90FF_5A4A);
    }
    let dir = rules::way([gun.saved.aim[0], 0.0]);
    let tip = |long: f32| {
        [
            middle[0] + dir[0] as f32 * long,
            middle[1] + dir[2] as f32 * long,
        ]
    };
    if let Some(at) = path.lands() {
        let at = view.on_screen(at[0], at[2]);
        stroke(draw, middle, at, 1.0, 0x90FF_B347);
        circle(draw, at, 3.5, 1.2, 0xFFFF_B347);
    }
    stroke(draw, tip(-4.0), tip(8.0), 4.0, 0xD000_0000);
    stroke(draw, tip(-3.0), tip(7.0), 2.0, TEXT);
    if let Some(at) = gun.saved.laid {
        let [px, py] = view.on_screen(at[0], at[2]);
        for (wide, colour) in [(3.0, 0xC000_0000), (1.0, GOOD)] {
            stroke(draw, [px - 5.0, py], [px + 5.0, py], wide, colour);
            stroke(draw, [px, py - 5.0], [px, py + 5.0], wide, colour);
        }
    }
    let _ = draw.pop_clip();
}

/// A radar's round glass.
fn draw_scope(host: &dyn ClientHost, draw: &mut dyn DrawContext, view: &View) {
    let middle = view.on_screen(view.middle[0], view.middle[1]);
    let r = view.side / 2.0 - 7.0;
    disc(draw, middle, r + 5.0, 0xFF2A_2C2A);
    disc(draw, middle, r + 1.5, 0xFF04_1008);
    let sweep = sweep(host);
    let at = |a: f32, r: f32| [middle[0] + a.sin() * r, middle[1] - a.cos() * r];
    for n in 0..36 {
        let (a, b) = (n as f32 * 0.035, (n + 1) as f32 * 0.035);
        let light = (1.0 - n as f32 / 36.0).powi(2) * 90.0;
        let colour = (light as u32) << 24 | GREEN;
        draw.quad([middle, at(sweep - b, r), at(sweep - a, r), middle], colour);
    }
    stroke(draw, middle, at(sweep, r), 1.0, 0xC000_0000 | GREEN);
    for part in [0.25, 0.5, 0.75, 1.0] {
        circle(draw, middle, r * part, 1.0, 0x5000_0000 | GREEN);
    }
    for a in [0.0, TAU / 4.0] {
        stroke(draw, at(a, -r), at(a, r), 1.0, 0x3000_0000 | GREEN);
    }
    for (letter, a) in [("N", 0.0), ("E", 0.25), ("S", 0.5), ("W", 0.75)] {
        let [px, py] = at(a * TAU, r - 7.0);
        let wide = draw.text_width(letter);
        draw.text(
            letter,
            [px - wide / 2.0, py - 4.0],
            0xB000_0000 | GREEN,
            false,
        );
    }
}

/// Beside the map: what is typed, what can be done and what can be shot at.
#[allow(clippy::too_many_arguments)]
fn column(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    spots: &mut Vec<([f32; 4], Act)>,
    [x, y]: [f32; 2],
    mouse: [f32; 2],
    gun: Option<(Manned, Path)>,
    known: &Known,
    view: &View,
) {
    let words = |key: &str| {
        let key = format!("screen.{ID}.{key}");
        host.translate(&key).unwrap_or(key)
    };
    let title = match &gun {
        Some((g, _)) => host.translate(&format!("block.{ID}.{}", g.piece.id)),
        None => host.translate(&format!("block.{ID}.{}", spotting::RADAR)),
    };
    draw.text(&title.unwrap_or_default(), [x, y], BRASS, true);
    draw.fill([x, y + 11.0, LIST, 1.0], 0x80B8_9450);
    let mut top = y + 18.0;
    if let Some((gun, _)) = &gun {
        let (typed, field, fresh) = {
            let st = state();
            (st.typed.clone(), st.field, st.fresh)
        };
        let blink = host.millis() / 500 % 2 == 0;
        for (n, name) in ["X", "Z"].into_iter().enumerate() {
            let rect = [x, top - 2.0, LIST, ROW];
            let on = field == n;
            draw.text(name, [x, top], FAINT, true);
            if on && fresh {
                let wide = draw.text_width(&typed[n]);
                draw.fill([x + 15.0, top - 1.0, wide + 2.0, 10.0], 0x60B8_9450);
            }
            let caret = if on && !fresh && blink { "_" } else { "" };
            let colour = if on { TEXT } else { TITLE };
            draw.text(
                &format!("{}{caret}", typed[n]),
                [x + 16.0, top],
                colour,
                true,
            );
            let line = if on { BRASS } else { 0x40FF_FFFF };
            draw.fill([x + 14.0, top + 9.0, LIST - 14.0, 1.0], line);
            draw.focus_target(rect, FocusKind::Row);
            spots.push((rect, Act::Field(n)));
            top += ROW + 3.0;
        }
        // Whether the gun reaches what is typed.
        let from = artillery::pivot(gun.pos, gun.piece);
        let to = place(&typed).map(|[x, z]| [f64::from(x) + 0.5, from[1], f64::from(z) + 0.5]);
        if let Some(to) = to {
            let [_, far] = rules::bearing(from, to);
            let reach = artillery::aim_at(gun.piece, from, to, false).map(|(_, r)| r);
            let (key, colour) = match reach {
                Some(Reach::Good) => ("in_range", GOOD),
                Some(Reach::TooFar) => ("too_far", BAD),
                _ => ("too_near", BAD),
            };
            let line = format!("{far:.0} m   {}", words(key));
            draw.text(&line, [x, top], colour, true);
        }
        top += ROW + 3.0;
        let mut acts = vec![(Act::Lay, "lay")];
        if gun.saved.laid.is_some() {
            acts.push((Act::ByEye, "by_eye"));
        }
        if gun.piece.low < 40.0 {
            acts.push((
                Act::Arc,
                if gun.saved.steep {
                    "arc_flat"
                } else {
                    "arc_high"
                },
            ));
        }
        for (act, key) in acts {
            row(draw, spots, [x, top], mouse, act, &words(key), "", TITLE);
            top += ROW;
        }
        top += 6.0;
    }
    draw.text(&words("targets"), [x, top], BRASS, true);
    draw.fill([x, top + 11.0, LIST, 1.0], 0x80B8_9450);
    top += 17.0;
    let far = |x: f64, z: f64| (x - view.middle[0]).hypot(z - view.middle[1]);
    let mut all: Vec<(f64, String, u32, Act)> = Vec::new();
    for m in &known.marks {
        let at = [f64::from(m.x), f64::from(m.z)];
        let act = Act::Target(m.who, at.map(|v| v.floor() as i32));
        let name = [&m.name, &m.by].into_iter().find(|n| !n.is_empty());
        let name = name.cloned().unwrap_or_default();
        let colour = mark_looks(m.kind).1;
        all.push((far(at[0], at[1]) - 1e6, name, colour, act));
    }
    for b in &known.blips {
        if [spotting::FRIEND, spotting::SHELL].contains(&b.kind) {
            continue;
        }
        let at = [f64::from(b.x), f64::from(b.z)];
        let act = Act::Target(b.who, at.map(|v| v.floor() as i32));
        all.push((
            far(at[0], at[1]),
            words(name_of(b.kind)),
            colour_of(b.kind),
            act,
        ));
    }
    if all.is_empty() {
        let key = if known.radar.is_some() {
            "no_targets"
        } else {
            "no_radar"
        };
        draw.text(&words(key), [x, top], FAINT, true);
    }
    // The marks first, then what is nearest.
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (far, name, colour, act) in all.into_iter().take(LISTED) {
        let far = if far < 0.0 { far + 1e6 } else { far };
        diamond(draw, [x + 3.0, top + 3.5], 2.5, colour);
        let at = [x + 10.0, top];
        row(
            draw,
            spots,
            at,
            mouse,
            act,
            &name,
            &format!("{far:.0} m"),
            TITLE,
        );
        top += ROW;
    }
}

/// A line that can be clicked, with something at its right end.
#[allow(clippy::too_many_arguments)]
fn row(
    draw: &mut dyn DrawContext,
    spots: &mut Vec<([f32; 4], Act)>,
    [x, y]: [f32; 2],
    mouse: [f32; 2],
    act: Act,
    text: &str,
    right: &str,
    colour: u32,
) {
    let rect = [x - 8.0, y - 2.0, LIST + 8.0, ROW];
    let hovered = inside(rect, mouse);
    if hovered {
        draw.fill([x - 6.0, y - 1.0, 2.0, 9.0], BRASS);
        draw.request_cursor(CursorShape::PointingHand);
    }
    draw.text(text, [x, y], if hovered { TEXT } else { colour }, true);
    if !right.is_empty() {
        let wide = draw.text_width(right);
        let end = x + LIST - 10.0;
        draw.text(right, [end - wide, y], FAINT, true);
    }
    draw.focus_target(rect, FocusKind::Row);
    spots.push((rect, act));
}

/// The marks that this player's side has.
pub fn marks() -> Vec<Mark> {
    state().known.marks.clone()
}

/// How a mark looks in the world: its sign and its colour.
pub fn mark_looks(kind: u8) -> (&'static str, u32) {
    match kind {
        1 => ("◆", 0xFFFF_5A3C),
        2 => ("■", 0xFF6C_B8FF),
        _ => ("▼", 0xFFFF_C24A),
    }
}

/// The marked targets, seen in the world through everything.
pub fn draw_marks(host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    let mut marks = state().known.marks.clone();
    // At an anti-aircraft gun, what the radar sees fly is marked by itself.
    if guns::rapid().is_some_and(|g| g.piece.class.is_flak()) {
        let seen = state().known.blips.clone();
        let flyers = seen.into_iter().filter(|b| b.kind == spotting::FLYER);
        marks.extend(flyers.map(|b| Mark {
            who: b.who,
            x: b.x,
            y: b.y,
            z: b.z,
            by: String::new(),
            id: -1,
            kind: 0,
            mine: false,
            name: String::new(),
        }));
    }
    if marks.is_empty() || host.current_screen().is_some() {
        return;
    }
    let eye = host
        .local_player()
        .and_then(|p| p.entity().eye_position(host));
    let Some(eye) = eye else { return };
    for m in marks {
        let at: V3 = [m.x, m.y + 2.6, m.z].map(f64::from);
        let far = (0..3).map(|i| (at[i] - eye[i]).powi(2)).sum::<f64>().sqrt();
        let (sign, colour) = mark_looks(m.kind);
        let label = match (m.kind, spotting::MARKS.get(usize::from(m.kind))) {
            (1.., Some(key)) => {
                let key = format!("hud.{ID}.{key}");
                format!("{}  {far:.0} m", host.translate(&key).unwrap_or(key))
            }
            _ => format!("{far:.0} m"),
        };
        // Behind a glass they would be as many times larger.
        let zoom = super::kit::zoom();
        for (up, text, scale) in [(0.0, sign.to_owned(), 2.4), (1.0, label.clone(), 1.7)] {
            // The second line keeps its distance on the screen from the first.
            let at = [at[0], at[1] + up * 0.055 * far.max(6.0) / zoom, at[2]];
            let text = WorldText::new(at, text, colour, WorldDepth::ThroughWalls);
            let _ = event
                .draw
                .text(&text.scale(scale / zoom as f32).scale_with_distance());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_map_and_the_world_agree() {
        let view = View {
            at: [40.0, 20.0],
            side: 200.0,
            middle: [-512.5, 88.5],
            scale: 1.6,
        };
        assert_eq!(view.on_screen(-512.5, 88.5), [140.0, 120.0]);
        let [x, z] = view.in_world([60.0, 200.0]);
        let back = view.on_screen(x, z);
        assert!((back[0] - 60.0).abs() < 0.01 && (back[1] - 200.0).abs() < 0.01);
        assert!(view.holds([41.0, 21.0]) && !view.holds([39.0, 21.0]));
    }

    #[test]
    fn a_place_is_two_whole_numbers() {
        let typed = |x: &str, z: &str| place(&[x.to_owned(), z.to_owned()]);
        assert_eq!(typed("-120", "44"), Some([-120, 44]));
        assert_eq!(typed("-", "44"), None);
        assert_eq!(typed("12", ""), None);
    }

    #[test]
    fn a_colour_is_the_mean_of_what_is_seen() {
        assert_eq!(
            mean(&[10, 20, 30, 255, 30, 40, 50, 255, 200, 0, 0, 0]),
            Some([20, 30, 40])
        );
        assert_eq!(mean(&[1, 2, 3, 0]), None);
    }

    #[test]
    fn slopes_are_light_and_dark() {
        assert_eq!(shade(70, Some(69)), 2);
        assert_eq!(shade(70, Some(71)), 0);
        assert_eq!(shade(70, Some(70)), 1);
        assert_eq!(shade(70, None), 1);
    }

    #[test]
    fn it_has_words() {
        let lang = include_str!("../../assets/trenchline/lang/en_us.json");
        for key in [
            "lay",
            "by_eye",
            "arc_high",
            "arc_flat",
            "targets",
            "no_targets",
            "no_radar",
            "in_range",
            "too_far",
            "too_near",
            "map_hint",
            "scope_hint",
            "enemy",
            "player",
            "friend",
            "flyer",
        ] {
            assert!(lang.contains(&format!("\"screen.{ID}.{key}\"")), "{key}");
        }
    }
}
