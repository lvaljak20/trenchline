//! Painted flags as they are seen: the cloth in the wind, the picture on the item's icon, and the
//! screen on which a flag is painted. Each picture is a texture of its own, made when it is first
//! seen and given back when it no longer is.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard};

use mod_api::item::item_stack::ItemStack;
use mod_api::{
    BlockEntityDrawContext, BlockEntitySubmitEvent, ClientHost, CubeFace, CursorShape, DrawContext,
    FocusKind, Hand, Identifier, ItemDecorationsEvent, LivingRef, RenderTypeRef,
    ScreenRenderPostEvent, SoundPlay, Text,
};

use crate::ID;
use crate::base::turned;
use crate::designs::{EMBLEMS, READY};
use crate::engine::design::{COLOURS, DYES, Design, EMBLEM, colour};
use crate::flags::{self, Saved};
use crate::net::{self, Paint};

type Rect = [f32; 4];

// ---------------------------------------------------------------- textures

/// Ticks after which a picture that nobody sees goes, and how many are made in one tick.
const FORGET: u64 = 400;
const MAKES: usize = 4;
/// The picture that is being painted.
const CANVAS: &str = "trenchline:flag/canvas";

struct Texture {
    saved: Saved,
    made: Option<bool>,
    seen: u64,
}

#[derive(Default)]
struct Textures {
    now: u64,
    all: HashMap<u64, Texture>,
}

static TEXTURES: LazyLock<Mutex<Textures>> = LazyLock::new(Mutex::default);

fn textures() -> MutexGuard<'static, Textures> {
    TEXTURES.lock().unwrap_or_else(|e| e.into_inner())
}

/// A number for the picture, the same whatever the flag's size.
fn mark(saved: &Saved) -> u64 {
    // FNV-1a
    let start = 0xCBF2_9CE4_8422_2325 ^ u64::from(saved.upright);
    let step = |h: u64, p: &u8| (h ^ u64::from(*p)).wrapping_mul(0x100_0000_01B3);
    saved.packed.iter().fold(start, step)
}

fn name(mark: u64) -> String {
    format!("{ID}:flag/{mark:016x}")
}

fn emblem_name(id: &str) -> String {
    format!("{ID}:flag/emblem_{id}")
}

/// The texture with this picture, once it is made.
pub fn picture(saved: &Saved) -> Option<String> {
    let mark = mark(saved);
    let mut all = textures();
    let now = all.now;
    let texture = all.all.entry(mark).or_insert_with(|| Texture {
        saved: saved.clone(),
        made: None,
        seen: now,
    });
    texture.seen = now;
    (texture.made == Some(true)).then(|| name(mark))
}

fn make(host: &mut dyn ClientHost, name: &str, [w, h]: [usize; 2], pixels: &[u8]) -> bool {
    let Ok(id) = Identifier::parse(name) else {
        return false;
    };
    let size = [w as u32, h as u32];
    if host
        .create_dynamic_texture(&id, size[0], size[1], pixels)
        .is_ok()
    {
        return true;
    }
    // It is there already.
    let new = host.update_dynamic_texture(&id, size[0], size[1], pixels);
    new.is_ok()
}

fn keep_textures(host: &mut dyn ClientHost) {
    let (new, old): (Vec<(u64, Saved)>, Vec<u64>) = {
        let mut all = textures();
        all.now += 1;
        let now = all.now;
        let old = |t: &Texture| t.seen + FORGET < now;
        let gone: Vec<u64> = { all.all.iter() }
            .filter(|(_, t)| old(t))
            .map(|(m, _)| *m)
            .collect();
        let new = all.all.iter().filter(|(_, t)| t.made.is_none() && !old(t));
        let new = new.take(MAKES).map(|(m, t)| (*m, t.saved.clone()));
        (new.collect(), gone)
    };
    for (mark, saved) in new {
        let made = saved
            .read()
            .is_some_and(|d| make(host, &name(mark), d.size(), &d.pixels()));
        if let Some(t) = textures().all.get_mut(&mark) {
            t.made = Some(made);
        }
    }
    for mark in old {
        let gone = textures().all.remove(&mark);
        if gone.is_some_and(|t| t.made == Some(true))
            && let Ok(id) = Identifier::parse(&name(mark))
        {
            let _ = host.free_dynamic_texture(&id);
        }
    }
}

// ---------------------------------------------------------------- the cloth

const MIDDLE: [f32; 3] = [0.5, 0.0, 0.5];
const UP: [f32; 3] = [0.0, 1.0, 0.0];
const WHITE: u32 = 0xFF_FFFF;
/// The cloth's long side in blocks, as a vanilla banner's. Its short side is half of that.
const CLOTH: f32 = 5.0 / 3.0;

/// How a flag hangs: the upper left corner of its cloth as seen from the front, which looks to -z,
/// and the pole's height, all in blocks.
struct Hang {
    corner: [f32; 3],
    wide: f32,
    tall: f32,
    pole: f32,
    /// How far the wind takes it.
    blows: f32,
}

fn hang(upright: bool, big: bool, wall: bool) -> Hang {
    let long = if big { CLOTH * 2.0 } else { CLOTH };
    let (wide, tall) = if upright {
        (long / 2.0, long)
    } else {
        (long, long / 2.0)
    };
    let blows = if big { 0.2 } else { 0.11 };
    if wall {
        return Hang {
            corner: [0.5 + wide / 2.0, 0.93, 0.9],
            wide,
            tall,
            pole: 0.0,
            // Before the wall, not into it.
            blows: blows * 0.3,
        };
    }
    let pole = tall
        + if upright {
            0.22
        } else if big {
            1.3
        } else {
            0.92
        };
    Hang {
        corner: if upright {
            [0.5 + wide / 2.0, pole - 0.06, 0.4]
        } else {
            [0.455, pole - 0.06, 0.5]
        },
        wide,
        tall,
        pole,
        blows,
    }
}

/// The cloth in strips across the way the wind goes along it, each a little farther on in the wave.
fn cloth(
    draw: &mut dyn BlockEntityDrawContext,
    kind: RenderTypeRef,
    at: &Hang,
    upright: bool,
    time: f32,
) {
    let long = if upright { at.tall } else { at.wide };
    let strips = (long * 6.0).round().max(4.0) as usize;
    let [x, y, z] = at.corner;
    let against = at.pole == 0.0;
    let point = |along: f32, across: f32| -> [f32; 3] {
        // It is held at one edge, and moves more the farther from that.
        let wave = (along * long * 3.6 - time * 0.17).sin() + (time * 0.045).sin() * 0.5;
        let mut out = wave * at.blows * along;
        if against {
            out = -out.abs();
        } else if upright {
            out -= at.blows * 0.4 * along;
        }
        if upright {
            [x - across * at.wide, y - along * at.tall, z + out]
        } else {
            // A little of its weight pulls the free end down.
            let sinks = along * along * at.tall * 0.06;
            [x - along * at.wide, y - across * at.tall - sinks, z + out]
        }
    };
    for i in 0..strips {
        let [a, b] = [i, i + 1].map(|n| n as f32 / strips as f32);
        let place = |u: f32, v: f32| if upright { point(v, u) } else { point(u, v) };
        let uv = if upright {
            [[0.0, a], [0.0, b], [1.0, b], [1.0, a]]
        } else {
            [[a, 0.0], [a, 1.0], [b, 1.0], [b, 0.0]]
        };
        let front = uv.map(|[u, v]| place(u, v));
        draw.textured_quad(kind, front, uv, WHITE);
        let back = [3, 2, 1, 0];
        draw.textured_quad(kind, back.map(|i| front[i]), back.map(|i| uv[i]), WHITE);
    }
}

/// A box of one material, in blocks.
fn post(draw: &mut dyn BlockEntityDrawContext, from: [f32; 3], to: [f32; 3], sprite: &str) {
    let face = Some(CubeFace::new(sprite).with_uv([0.0, 0.0, 16.0, 4.0]));
    let [from, to] = [from, to].map(|p| p.map(|v| v * 16.0));
    draw.cube(from, to, [face; 6], WHITE);
}

pub fn kind_of(host: &dyn ClientHost, texture: &str) -> Option<RenderTypeRef> {
    let id = Identifier::parse(texture).ok()?;
    Some(host.render_assets().entity_cutout(&id))
}

pub fn placed(host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>, wall: bool) {
    let saved = flags::saved(&event.entity.nbt).unwrap_or_else(|| Saved::of(&Design::default()));
    let texture = picture(&saved);
    let level = host.local_player().and_then(|p| p.level(host));
    let turn = level.map_or(0.0, |level| turned(host, level, event.pos));
    let hang = hang(saved.upright, saved.big, wall);
    let draw = &mut *event.draw;
    // Flags beside each other do not move as one.
    let [px, _, pz] = event.pos;
    let time = (draw.animation_time() % 48_000.0) as f32 + ((px * 7 + pz * 13) % 60) as f32;
    draw.push();
    draw.rotate_about(UP, -turn, MIDDLE);
    let (pole, gold) = ("trenchline:block/flagpole", "trenchline:block/finial");
    let [x, y, z] = hang.corner;
    if !wall {
        let half = 0.047;
        let near = |v: f32, high: f32| ([0.5 - v, high, 0.5 - v], [0.5 + v, high, 0.5 + v]);
        let (from, _) = near(half, 0.0);
        let (_, to) = near(half, hang.pole);
        post(draw, from, to, pole);
        let ((from, _), (_, to)) = (near(0.07, hang.pole), near(0.07, hang.pole + 0.12));
        post(draw, from, to, gold);
    }
    if saved.upright || wall {
        // The bar it hangs from
        let (left, right) = (x - hang.wide - 0.04, x + 0.04);
        let deep = if wall {
            [z - 0.02, 1.0]
        } else {
            [z - 0.02, 0.46]
        };
        post(
            draw,
            [left, y - 0.03, deep[0]],
            [right, y + 0.03, deep[0] + 0.05],
            pole,
        );
        if !wall {
            post(draw, [0.47, y - 0.03, z], [0.53, y + 0.03, deep[1]], pole);
        }
        for x in [left, right] {
            let (from, to) = (
                [x - 0.03, y - 0.045, z - 0.035],
                [x + 0.03, y + 0.045, z + 0.045],
            );
            post(draw, from, to, gold);
        }
    }
    if let Some(kind) = texture.and_then(|t| kind_of(host, &t)) {
        cloth(draw, kind, &hang, saved.upright, time);
    }
    draw.pop();
}

/// The picture over the item's icon, which is only a pole.
pub fn icon(event: &mut ItemDecorationsEvent<'_>) {
    if !flags::is_flag(event.stack) {
        return;
    }
    let saved = flags::on_item(event.stack);
    let Some(name) = picture(&saved) else {
        return;
    };
    let (src, size, off) = if saved.upright {
        ([0.0, 0.0, 40.0, 80.0], [6.0, 12.0], [5.0, 2.0])
    } else {
        ([0.0, 0.0, 80.0, 40.0], [12.0, 6.0], [4.0, 2.0])
    };
    let [x, y] = [event.x + off[0], event.y + off[1]];
    let dst = [x, y, size[0], size[1]];
    event.draw.sprite(&name, src, dst, None);
    // A big one has a gold edge.
    if saved.big {
        event.draw.fill([x, y + size[1], size[0], 1.0], 0xFFD8_B050);
    }
}

// ---------------------------------------------------------------- the editor

#[derive(Clone, Copy, Debug, PartialEq)]
enum Tool {
    Brush,
    Line,
    Slab,
    Disc,
    Fill,
    Pick,
    Emblem,
}

const TOOLS: [(Tool, &str); 7] = [
    (Tool::Brush, "brush"),
    (Tool::Line, "line"),
    (Tool::Slab, "box"),
    (Tool::Disc, "disc"),
    (Tool::Fill, "fill"),
    (Tool::Emblem, "emblem"),
    (Tool::Pick, "pick"),
];
/// The widths of the brush. An emblem is so many times its own size.
const BRUSHES: [i32; 4] = [1, 2, 4, 6];
/// How many steps can be taken back.
const STEPS: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Act {
    Tool(Tool),
    Size(usize),
    Colour(u8),
    Mirror,
    Undo,
    Redo,
    Copy,
    Paste,
    Turn,
    Big,
    Ready(usize),
    Emblem(usize),
    Done,
}

/// What is painted: the flag in the hand, by its hotbar slot, or one that stands somewhere.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Target {
    Hand(u8),
    Placed([i32; 3]),
}

struct Editor {
    target: Target,
    design: Design,
    /// As it was when it was last saved.
    first: Design,
    undo: Vec<Design>,
    redo: Vec<Design>,
    tool: Tool,
    size: usize,
    colour: u8,
    mirror: bool,
    emblem: usize,
    /// The first and the last point of a drag.
    drag: Option<[[i32; 2]; 2]>,
    scrolled: usize,
    /// The texture is not yet as the picture is.
    stale: bool,
}

/// The flag hung the other way. The emblem of a ready flag stays upright.
fn other_way(design: &Design) -> Design {
    let ready = READY.iter().find_map(|r| {
        let (flies, hangs) = (r.design(), r.hanging());
        if design.upright {
            (hangs.points == design.points).then_some(flies)
        } else {
            (flies.points == design.points).then_some(hangs)
        }
    });
    let mut other = ready.unwrap_or_else(|| design.turned());
    other.big = design.big;
    other
}

impl Editor {
    fn new(target: Target, design: Design) -> Self {
        Self {
            target,
            first: design.clone(),
            design,
            undo: Vec::new(),
            redo: Vec::new(),
            tool: Tool::Brush,
            size: 1,
            // Red
            colour: 16,
            mirror: false,
            emblem: 0,
            drag: None,
            scrolled: 0,
            stale: true,
        }
    }

    fn remember(&mut self) {
        self.undo.push(self.design.clone());
        if self.undo.len() > STEPS {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    /// Paints with the tool in hand from one point to another, and beyond the middle too when that
    /// is asked for.
    fn paint(&self, design: &mut Design, from: [i32; 2], to: [i32; 2]) {
        let wide = design.size()[0] as i32;
        let brush = BRUSHES[self.size];
        let c = self.colour;
        // The other side of a wide brush lies one point farther.
        let off = i32::from(brush % 2 == 0);
        for mirrored in [false, true] {
            if mirrored && !self.mirror {
                return;
            }
            let of =
                |[x, y]: [i32; 2], off: i32| [if mirrored { wide - 1 - x + off } else { x }, y];
            match self.tool {
                Tool::Brush | Tool::Line => design.line(of(from, off), of(to, off), brush, c),
                Tool::Slab => design.slab(of(from, 0), of(to, 0), c),
                Tool::Disc => design.disc(of(from, 0), of(to, 0), c),
                Tool::Fill => design.fill(of(to, 0), c),
                Tool::Emblem => design.stamp(&EMBLEMS[self.emblem], of(to, 1), brush, c),
                Tool::Pick => {}
            }
        }
    }

    /// The picture with the shape that is being drawn.
    fn shown(&self) -> Design {
        let mut design = self.design.clone();
        if let Some([from, to]) = self.drag
            && matches!(self.tool, Tool::Line | Tool::Slab | Tool::Disc)
        {
            self.paint(&mut design, from, to);
        }
        design
    }

    fn press(&mut self, at: [i32; 2], pick: bool) {
        if pick || self.tool == Tool::Pick {
            if let Some(c) = self.design.at(at) {
                self.colour = c;
            }
            return;
        }
        self.remember();
        self.drag = Some([at, at]);
        if matches!(self.tool, Tool::Brush | Tool::Fill | Tool::Emblem) {
            let mut design = std::mem::take(&mut self.design);
            self.paint(&mut design, at, at);
            self.design = design;
        }
        self.stale = true;
    }

    fn drag_to(&mut self, at: [i32; 2]) {
        let Some([from, last]) = self.drag.filter(|[_, last]| *last != at) else {
            return;
        };
        if self.tool == Tool::Brush {
            let mut design = std::mem::take(&mut self.design);
            self.paint(&mut design, last, at);
            self.design = design;
        }
        self.drag = Some([from, at]);
        self.stale = true;
    }

    fn let_go(&mut self) {
        self.design = self.shown();
        self.drag = None;
        self.stale = true;
    }

    /// Another picture in place of this one, as the same kind of flag.
    fn take(&mut self, design: Design) {
        self.remember();
        let big = self.design.big;
        self.design = if design.upright == self.design.upright {
            design
        } else {
            other_way(&design)
        };
        self.design.big = big;
        self.stale = true;
    }

    fn step(&mut self, back: bool) {
        let (from, to) = if back {
            (&mut self.undo, &mut self.redo)
        } else {
            (&mut self.redo, &mut self.undo)
        };
        if let Some(design) = from.pop() {
            to.push(std::mem::replace(&mut self.design, design));
            self.stale = true;
        }
    }

    fn act(&mut self, act: Act) {
        match act {
            Act::Tool(tool) => self.tool = tool,
            Act::Size(size) => self.size = size,
            Act::Colour(c) => {
                self.colour = c;
                if self.tool == Tool::Pick {
                    self.tool = Tool::Brush;
                }
            }
            Act::Mirror => self.mirror = !self.mirror,
            Act::Undo => self.step(true),
            Act::Redo => self.step(false),
            Act::Turn => {
                self.remember();
                self.design = other_way(&self.design);
                self.stale = true;
            }
            Act::Big => {
                self.remember();
                self.design.big = !self.design.big;
            }
            Act::Ready(n) if self.design.upright => self.take(READY[n].hanging()),
            Act::Ready(n) => self.take(READY[n].design()),
            Act::Emblem(n) => self.emblem = n,
            Act::Copy | Act::Paste | Act::Done => {}
        }
    }
}

#[derive(Default)]
struct State {
    opening: Option<Target>,
    closing: bool,
    editor: Option<Editor>,
    /// Copied from any flag, for any other.
    copied: Option<Design>,
    clicked: bool,
    spots: Vec<(Rect, Act)>,
    /// The canvas on the screen, and how many of the screen's units a point is.
    canvas: Rect,
    point: f32,
    /// Where the list of flags and emblems is, how far it can scroll.
    list: Rect,
    scrolls: usize,
    emblems_made: bool,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn is_open() -> bool {
    state().editor.is_some()
}

pub fn ask_close() {
    state().closing = true;
}

/// Opens the editor for a flag that stands somewhere.
pub fn ask_placed(pos: [i32; 3]) {
    state().opening = Some(Target::Placed(pos));
}

/// The player uses what is in the hand on nothing. Whether that is a flag, whose editor opens.
pub fn used(host: &dyn ClientHost, stack: &ItemStack, hand: Hand) -> bool {
    if hand != Hand::Main || !flags::is_flag(stack) {
        return false;
    }
    let slot = host.local_player().and_then(|p| p.selected_slot(host));
    if let Some(slot) = slot {
        state().opening = Some(Target::Hand(slot as u8));
    }
    true
}

/// The design of what is to be painted.
fn found(host: &dyn ClientHost, target: Target) -> Option<Design> {
    let player = host.local_player()?;
    let saved = match target {
        Target::Hand(_) => {
            let stack = LivingRef::new(player.entity()).hand_item(host, Hand::Main)?;
            flags::is_flag(&stack).then(|| flags::on_item(&stack))?
        }
        Target::Placed(pos) => {
            let entity = host.block_entity(player.level(host)?, pos)?;
            flags::saved(&entity.data(host)?).unwrap_or_else(|| Saved::of(&Design::default()))
        }
    };
    Some(saved.read().unwrap_or_default())
}

/// Once a tick.
pub fn tick(host: &mut dyn ClientHost) {
    keep_textures(host);
    if host.local_player().is_none() {
        state().editor = None;
        return;
    }
    let (opening, closing, clicked) = {
        let mut st = state();
        (
            st.opening.take(),
            std::mem::take(&mut st.closing),
            std::mem::take(&mut st.clicked),
        )
    };
    if clicked {
        let click = SoundPlay::ui("minecraft:ui.button.click").with_volume(0.25);
        host.play_local_sound(&click, 0);
    }
    if let Some(target) = opening
        && host.current_screen().is_none()
        && let Some(design) = found(host, target)
    {
        if !state().emblems_made {
            for e in EMBLEMS {
                let points = e.rows.iter().flat_map(|row| {
                    let row = *row;
                    let bit = move |col: i32| row >> (EMBLEM - 1 - col) & 1 == 1;
                    (0..EMBLEM).flat_map(move |col| [255, 255, 255, if bit(col) { 255 } else { 0 }])
                });
                let points: Vec<u8> = points.collect();
                make(host, &emblem_name(e.id), [EMBLEM as usize; 2], &points);
            }
        }
        if host.mod_screen_open(ID) {
            let mut st = state();
            st.emblems_made = true;
            st.editor = Some(Editor::new(target, design));
        }
        return;
    }
    if !is_open() {
        return;
    }
    if closing {
        host.mod_screen_close(ID);
    }
    if host.mod_screen() != Some(ID) {
        // However it was closed, what was painted stays.
        let editor = state().editor.take();
        if let Some(mut e) = editor {
            e.let_go();
            save(host, &e);
        }
    }
}

fn save(host: &mut dyn ClientHost, e: &Editor) {
    let Some(ch) = net::channels().filter(|_| e.design != e.first) else {
        return;
    };
    let (at, slot) = match e.target {
        Target::Hand(slot) => (None, slot),
        Target::Placed(pos) => (Some(pos.into()), 0),
    };
    let paint = Paint {
        at,
        slot,
        upright: e.design.upright,
        big: e.design.big,
        packed: e.design.packed(),
    };
    let _ = ch.paint.send(host, &paint);
}

/// Each frame: the canvas's texture is what has been painted.
pub fn frame(host: &mut dyn ClientHost) {
    let shown = {
        let mut st = state();
        let Some(e) = st.editor.as_mut().filter(|e| e.stale) else {
            return;
        };
        e.stale = false;
        e.shown()
    };
    make(host, CANVAS, shown.size(), &shown.pixels());
}

fn inside([x, y, w, h]: Rect, [mx, my]: [f32; 2]) -> bool {
    (x..x + w).contains(&mx) && (y..y + h).contains(&my)
}

/// The flag's point under the mouse, on it or beside it.
fn point_at(canvas: Rect, point: f32, mouse: [f32; 2]) -> [i32; 2] {
    std::array::from_fn(|i| ((mouse[i] - canvas[i]) / point.max(0.01)).floor() as i32)
}

pub fn click(mouse: [f32; 2], button: i32) {
    let mut st = state();
    let st = &mut *st;
    let Some(e) = st.editor.as_mut() else { return };
    if inside(st.canvas, mouse) {
        if button <= 1 {
            e.press(point_at(st.canvas, st.point, mouse), button == 1);
        }
        return;
    }
    let hit = st.spots.iter().find(|(r, _)| inside(*r, mouse));
    let Some(act) = hit.map(|(_, act)| *act).filter(|_| button == 0) else {
        return;
    };
    st.clicked = true;
    match act {
        Act::Copy => st.copied = Some(e.design.clone()),
        Act::Paste => {
            if let Some(design) = st.copied.clone() {
                e.take(design);
            }
        }
        Act::Done => st.closing = true,
        act => e.act(act),
    }
}

/// The mouse has moved with a button held, however many times in a frame.
pub fn drag(mouse: [f32; 2]) {
    let mut st = state();
    let st = &mut *st;
    if let Some(e) = st.editor.as_mut() {
        e.drag_to(point_at(st.canvas, st.point, mouse));
    }
}

pub fn let_go(mouse: [f32; 2]) {
    drag(mouse);
    if let Some(e) = state().editor.as_mut().filter(|e| e.drag.is_some()) {
        e.let_go();
    }
}

/// Over the lists the wheel scrolls them, elsewhere it takes a wider or narrower brush.
pub fn scroll(mouse: [f32; 2], by: f64) {
    let mut st = state();
    let st = &mut *st;
    let Some(e) = st.editor.as_mut() else { return };
    let step = |n: usize, last: usize, up: bool| {
        if up {
            (n + 1).min(last)
        } else {
            n.saturating_sub(1)
        }
    };
    if inside(st.list, mouse) {
        e.scrolled = step(e.scrolled, st.scrolls, by < 0.0);
    } else {
        e.size = step(e.size, BRUSHES.len() - 1, by > 0.0);
    }
}

/// A key on the open screen. Whether it was for this one.
pub fn key(key: &str, modifiers: u32) -> bool {
    let mut st = state();
    let st = &mut *st;
    let Some(e) = st.editor.as_mut() else {
        return false;
    };
    let ctrl = modifiers & 2 != 0;
    match key.trim_start_matches("key.keyboard.") {
        "z" if ctrl => e.step(modifiers & 1 == 0),
        "y" if ctrl => e.step(false),
        "c" if ctrl => st.copied = Some(e.design.clone()),
        "v" if ctrl => {
            if let Some(design) = st.copied.clone() {
                e.take(design);
            }
        }
        _ => return false,
    }
    true
}

// ---------------------------------------------------------------- how it looks

const FRAME: u32 = 0xFF12_110E;
const BOARD: u32 = 0xFF35_322B;
const HEAD: u32 = 0xFF29_2620;
const LIGHT: u32 = 0xFF4E_493D;
const BRASS: u32 = 0xFFB8_9450;
const SUNK: u32 = 0xFF1E_1C18;
const CHOSEN: u32 = 0xFF5C_5038;
const HOVERED: u32 = 0xFF45_4034;
const TITLE: u32 = 0xFFE8_DCC0;
const TEXT: u32 = 0xFFFF_FFFF;
const FAINT: u32 = 0xFFA8_A090;

const LEFT: f32 = 62.0;
const RIGHT: f32 = 88.0;
const TOP: f32 = 24.0;
const SWATCH: f32 = 9.0;
const ROW: f32 = 13.0;

struct Page<'a, 'b> {
    host: &'a dyn ClientHost,
    draw: &'b mut dyn DrawContext,
    mouse: [f32; 2],
    spots: Vec<(Rect, Act)>,
    /// What lies under the mouse.
    hint: Option<String>,
}

impl Page<'_, '_> {
    fn words(&self, kind: &str, key: &str) -> String {
        let key = format!("{kind}.{ID}.{key}");
        self.host.translate(&key).unwrap_or(key)
    }

    fn spot(&mut self, rect: Rect, act: Act) -> bool {
        let hovered = inside(rect, self.mouse);
        if hovered {
            self.draw.request_cursor(CursorShape::PointingHand);
        }
        self.draw.focus_target(rect, FocusKind::Row);
        self.spots.push((rect, act));
        hovered
    }

    fn row(&mut self, rect: Rect, key: &str, act: Act, chosen: bool, active: bool) {
        let hovered = active && self.spot(rect, act);
        if chosen || hovered {
            self.draw.fill(rect, if chosen { CHOSEN } else { HOVERED });
        }
        if chosen {
            self.draw.fill([rect[0], rect[1], 2.0, rect[3]], BRASS);
        }
        let words = self.words("screen", &format!("flag_{key}"));
        let colour = if chosen || hovered {
            TEXT
        } else if active {
            TITLE
        } else {
            LIGHT
        };
        let at = [rect[0] + 6.0, rect[1] + ((rect[3] - 8.0) / 2.0).floor()];
        self.draw.text(&words, at, colour, false);
    }

    /// Two words of which one is chosen. A click takes the other.
    fn either(&mut self, rect: Rect, keys: [&str; 2], second: bool, act: Act) {
        let half = (rect[2] / 2.0).floor();
        let hovered = self.spot(rect, act);
        self.draw.fill(rect, SUNK);
        for (n, key) in keys.into_iter().enumerate() {
            let chosen = second == (n == 1);
            let own = [rect[0] + half * n as f32, rect[1], half, rect[3]];
            if chosen {
                self.draw.fill(own, CHOSEN);
                self.draw
                    .fill([own[0], own[1] + own[3] - 1.0, half, 1.0], BRASS);
            }
            let words = self.words("screen", &format!("flag_{key}"));
            let x = own[0] + ((half - self.draw.text_width(&words)) / 2.0).round();
            let colour = if chosen || hovered { TEXT } else { FAINT };
            self.draw.text(&words, [x, own[1] + 3.0], colour, false);
        }
    }

    fn outline(&mut self, [x, y, w, h]: Rect, colour: u32) {
        for r in [
            [x - 1.0, y - 1.0, w + 2.0, 1.0],
            [x - 1.0, y + h, w + 2.0, 1.0],
            [x - 1.0, y, 1.0, h],
            [x + w, y, 1.0, h],
        ] {
            self.draw.fill(r, colour);
        }
    }
}

fn argb(c: u8) -> u32 {
    let [r, g, b] = colour(c).map(u32::from);
    0xFF00_0000 | r << 16 | g << 8 | b
}

pub fn draw(host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
    let mouse = event.screen.mouse;
    let seen = {
        let mut st = state();
        let st = &mut *st;
        let Some(e) = st.editor.as_mut() else { return };
        if e.drag.is_some() {
            e.drag_to(point_at(st.canvas, st.point, mouse));
        }
        Seen {
            size: e.design.size(),
            upright: e.design.upright,
            big: e.design.big,
            tool: e.tool,
            brush: e.size,
            colour: e.colour,
            mirror: e.mirror,
            emblem: e.emblem,
            undo: !e.undo.is_empty(),
            redo: !e.redo.is_empty(),
            paste: st.copied.is_some(),
            scrolled: e.scrolled,
        }
    };
    let mut page = Page {
        host,
        draw: &mut *event.draw,
        mouse,
        spots: Vec::new(),
        hint: None,
    };
    let screen = page.draw.size();
    let w = (screen[0] - 8.0).clamp(312.0, 460.0);
    let h = (screen[1] - 8.0).clamp(212.0, 260.0);
    let (x, y) = (
        ((screen[0] - w) / 2.0).floor(),
        ((screen[1] - h) / 2.0).floor(),
    );
    page.draw
        .fill_gradient([0.0, 0.0, screen[0], screen[1]], 0xA010_100C, 0xC808_0806);
    page.draw.fill([x - 2.0, y - 2.0, w + 4.0, h + 4.0], FRAME);
    page.draw.fill([x - 1.0, y - 1.0, w + 2.0, h + 2.0], LIGHT);
    page.draw.fill([x, y, w, h], BOARD);
    page.draw.fill([x, y, w, 18.0], HEAD);
    page.draw.fill([x, y + 18.0, w, 1.0], BRASS);
    let title = page.words("screen", "flag");
    page.draw.text(&title, [x + 7.0, y + 5.0], TITLE, true);

    tools(&mut page, &seen, [x + 5.0, y + TOP]);
    let (canvas, point) = middle(&mut page, &seen, [x, y, w, h]);
    let (list, scrolls) = shelf(
        &mut page,
        &seen,
        [x + w - RIGHT - 6.0, y + TOP, RIGHT, h - TOP - 6.0],
    );
    let hint = page.hint.take();
    if let Some(hint) = hint {
        let wide = page.draw.text_width(&hint);
        page.draw
            .text(&hint, [x + w - wide - 7.0, y + 5.0], FAINT, true);
    }
    let spots = page.spots;
    let mut st = state();
    st.spots = spots;
    st.canvas = canvas;
    st.point = point;
    st.list = list;
    st.scrolls = scrolls;
    if let Some(e) = st.editor.as_mut() {
        e.scrolled = e.scrolled.min(scrolls);
    }
}

struct Seen {
    size: [usize; 2],
    upright: bool,
    big: bool,
    tool: Tool,
    brush: usize,
    colour: u8,
    mirror: bool,
    emblem: usize,
    undo: bool,
    redo: bool,
    paste: bool,
    scrolled: usize,
}

/// The column on the left.
fn tools(page: &mut Page<'_, '_>, seen: &Seen, [x, mut y]: [f32; 2]) {
    let row = |y: f32| [x, y, LEFT, ROW - 1.0];
    for (tool, key) in TOOLS {
        page.row(row(y), key, Act::Tool(tool), tool == seen.tool, true);
        y += ROW;
    }
    y += 3.0;
    for (n, wide) in BRUSHES.into_iter().enumerate() {
        let rect = [x + n as f32 * 14.5, y, 13.0, 13.0];
        let hovered = page.spot(rect, Act::Size(n));
        let chosen = n == seen.brush;
        page.draw.fill(
            rect,
            match (chosen, hovered) {
                (true, _) => CHOSEN,
                (_, true) => HOVERED,
                _ => SUNK,
            },
        );
        let wide = wide as f32 + 1.0;
        let at = |from: f32| from + (13.0 - wide) / 2.0;
        page.draw
            .fill([at(rect[0]), at(rect[1]), wide, wide], TITLE);
        if hovered {
            page.hint = Some(page.words("screen", "flag_size_hint"));
        }
    }
    y += 17.0;
    page.row(row(y), "mirror", Act::Mirror, seen.mirror, true);
    y += ROW + 3.0;
    let half = (LEFT / 2.0).floor();
    for (keys, on) in [
        (
            [("undo", Act::Undo), ("redo", Act::Redo)],
            [seen.undo, seen.redo],
        ),
        (
            [("copy", Act::Copy), ("paste", Act::Paste)],
            [true, seen.paste],
        ),
    ] {
        for (n, (key, act)) in keys.into_iter().enumerate() {
            let rect = [x + half * n as f32, y, half, ROW - 1.0];
            let hovered = on[n] && page.spot(rect, act);
            if hovered {
                page.draw.fill(rect, HOVERED);
            }
            let words = page.words("screen", &format!("flag_{key}"));
            let colour = match (on[n], hovered) {
                (false, _) => LIGHT,
                (_, true) => TEXT,
                _ => TITLE,
            };
            let left = rect[0] + if n == 0 { 6.0 } else { 4.0 };
            page.draw.text(&words, [left, y + 2.0], colour, false);
        }
        y += ROW;
    }
}

/// The canvas and the colours under it. Where the canvas is, and the size of a point.
fn middle(page: &mut Page<'_, '_>, seen: &Seen, [x, y, w, h]: Rect) -> (Rect, f32) {
    let (left, right) = (x + LEFT + 12.0, x + w - RIGHT - 13.0);
    let colours = SWATCH * 3.0;
    let room = [right - left - 4.0, h - TOP - colours - 18.0];
    let size = seen.size.map(|v| v as f32);
    // Each point covers whole pixels of the window.
    let gui = page.host.gui_scale().unwrap_or(2).max(1) as f32;
    let point = (room[0] / size[0]).min(room[1] / size[1]);
    let point = (point * gui).floor().max(1.0) / gui;
    let [cw, ch] = size.map(|v| v * point);
    let snap = |v: f32| (v * gui).round() / gui;
    let canvas = [
        snap(left + (right - left - cw) / 2.0),
        snap(y + TOP + 2.0 + (room[1] - ch) / 2.0),
        cw,
        ch,
    ];
    let [cx, cy, ..] = canvas;
    page.draw
        .fill([cx - 2.0, cy - 2.0, cw + 4.0, ch + 4.0], FRAME);
    let src = [0.0, 0.0, size[0], size[1]];
    page.draw.sprite(CANVAS, src, canvas, None);
    if seen.mirror {
        page.draw
            .fill([cx + cw / 2.0 - 0.25, cy, 0.5, ch], 0x90FF_FFFF);
    }
    if inside(canvas, page.mouse) {
        aim(page, seen, canvas, point);
        page.hint = Some(page.words("screen", "flag_pick_hint"));
    }

    let wide = SWATCH * 16.0;
    let (px, py) = (
        (left + (right - left - wide) / 2.0).floor(),
        y + h - colours - 7.0,
    );
    page.draw
        .fill([px - 1.0, py - 1.0, wide + 2.0, colours + 2.0], FRAME);
    let mut chosen = None;
    for c in 0..COLOURS as u8 {
        // The light shades are on top.
        let (dye, shade) = (c / 3, 2 - c % 3);
        let rect = [
            px + f32::from(dye) * SWATCH,
            py + f32::from(shade) * SWATCH,
            SWATCH,
            SWATCH,
        ];
        page.draw.fill(rect, argb(c));
        if page.spot(rect, Act::Colour(c)) {
            page.outline(
                [rect[0] + 1.0, rect[1] + 1.0, SWATCH - 2.0, SWATCH - 2.0],
                TEXT,
            );
            let key = format!("color.minecraft.{}", DYES[dye as usize].0);
            page.hint = Some(page.host.translate(&key).unwrap_or(key));
        }
        if c == seen.colour {
            chosen = Some(rect);
        }
    }
    if let Some([rx, ry, ..]) = chosen {
        page.outline([rx, ry, SWATCH, SWATCH], FRAME);
        page.outline([rx + 1.0, ry + 1.0, SWATCH - 2.0, SWATCH - 2.0], TEXT);
    }
    (canvas, point)
}

/// What a click would paint, under the mouse.
fn aim(page: &mut Page<'_, '_>, seen: &Seen, canvas: Rect, point: f32) {
    let [mx, my] = point_at(canvas, point, page.mouse);
    let brush = BRUSHES[seen.brush];
    let on = |v: i32, k: usize| canvas[k] + v as f32 * point;
    let mut sides = vec![mx];
    if seen.mirror {
        let even = i32::from(brush % 2 == 0 || seen.tool == Tool::Emblem);
        let even = if matches!(seen.tool, Tool::Brush | Tool::Line | Tool::Emblem) {
            even
        } else {
            0
        };
        sides.push(seen.size[0] as i32 - 1 - mx + even);
    }
    if page.draw.push_clip(canvas).is_err() {
        return;
    }
    for x in sides {
        if seen.tool == Tool::Emblem {
            let half = EMBLEM * brush / 2;
            let long = (EMBLEM * brush) as f32 * point;
            let dst = [on(x - half, 0), on(my - half, 1), long, long];
            let name = emblem_name(EMBLEMS[seen.emblem].id);
            let src = [0.0, 0.0, EMBLEM as f32, EMBLEM as f32];
            let tint = argb(seen.colour) & 0xFF_FFFF | 0xD000_0000;
            page.draw.sprite(&name, src, dst, Some(tint));
        } else {
            let (from, long) = match seen.tool {
                Tool::Brush | Tool::Line => (brush / 2, brush),
                _ => (0, 1),
            };
            let long = long as f32 * point;
            let rect = [on(x - from, 0), on(my - from, 1), long, long];
            page.outline(rect, 0xC000_0000);
            page.outline(
                [rect[0] + 1.0, rect[1] + 1.0, long - 2.0, long - 2.0],
                0xE0FF_FFFF,
            );
        }
    }
    let _ = page.draw.pop_clip();
}

/// The column on the right: the flag's shape and size, then flags to begin with or emblems.
fn shelf(page: &mut Page<'_, '_>, seen: &Seen, [x, y, w, h]: Rect) -> (Rect, usize) {
    page.either([x, y, w, ROW], ["flies", "hangs"], seen.upright, Act::Turn);
    page.either(
        [x, y + ROW + 3.0, w, ROW],
        ["normal", "big"],
        seen.big,
        Act::Big,
    );
    let top = y + 2.0 * ROW + 9.0;
    let emblems = seen.tool == Tool::Emblem;
    let title = page.words(
        "screen",
        if emblems {
            "flag_emblems"
        } else {
            "flag_ready"
        },
    );
    page.draw.text(&title, [x, top], FAINT, false);
    let list = [x, top + 11.0, w, h - (top - y) - 11.0 - 21.0];
    page.draw
        .fill([x - 1.0, list[1] - 1.0, w + 2.0, list[3] + 2.0], FRAME);
    page.draw.fill(list, SUNK);
    let (across, cell, all) = if emblems {
        (4, [21.0, 21.0], EMBLEMS.len())
    } else {
        (2, [42.0, 22.0], READY.len())
    };
    let rows = all.div_ceil(across);
    let fit = (list[3] / cell[1]).floor().max(1.0) as usize;
    let scrolls = rows.saturating_sub(fit);
    let first = seen.scrolled.min(scrolls);
    let shown = (first * across..all).take(fit * across);
    for n in shown {
        let (row, col) = (n / across - first, n % across);
        let at = [
            x + 1.0 + col as f32 * cell[0],
            list[1] + 1.0 + row as f32 * cell[1],
        ];
        let rect = [at[0], at[1], cell[0] - 1.0, cell[1] - 1.0];
        if emblems {
            let e = &EMBLEMS[n];
            let hovered = page.spot(rect, Act::Emblem(n));
            if hovered || n == seen.emblem {
                page.draw
                    .fill(rect, if n == seen.emblem { CHOSEN } else { HOVERED });
            }
            let src = [0.0, 0.0, EMBLEM as f32, EMBLEM as f32];
            let dst = [at[0] + 2.0, at[1] + 2.0, 16.0, 16.0];
            page.draw
                .sprite(&emblem_name(e.id), src, dst, Some(0xFFE8_DCC0));
            if hovered {
                page.hint = Some(page.words("emblem", e.id));
            }
        } else {
            let ready = &READY[n];
            let hovered = page.spot(rect, Act::Ready(n));
            if hovered {
                page.draw.fill(rect, HOVERED);
                page.hint = Some(page.words("design", ready.id));
            }
            let saved = Saved {
                upright: false,
                big: false,
                packed: ready.packed.to_vec(),
            };
            if let Some(name) = picture(&saved) {
                let dst = [at[0] + 1.5, at[1] + 1.5, 38.0, 19.0];
                page.draw.sprite(&name, [0.0, 0.0, 80.0, 40.0], dst, None);
            }
        }
    }
    if scrolls > 0 {
        let part = list[3] / rows as f32;
        let bar = [
            x + w - 2.0,
            list[1] + part * first as f32,
            2.0,
            part * fit as f32,
        ];
        page.draw.fill(bar, BRASS);
    }
    let rect = [x, y + h - 17.0, w, 17.0];
    let words = Text::translate(format!("screen.{ID}.flag_done"), Vec::new());
    let hovered = page.spot(rect, Act::Done);
    let _ = page.draw.widget_button(rect, &words, true, hovered);
    (list, scrolls)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn editor() -> Editor {
        Editor::new(Target::Hand(0), Design::default())
    }

    #[test]
    fn painting_can_be_taken_back_and_done_again() {
        let mut e = editor();
        let plain = e.design.clone();
        e.press([10, 10], false);
        e.drag_to([20, 10]);
        e.let_go();
        let painted = e.design.clone();
        assert_eq!(painted.at([15, 10]), Some(16));
        e.act(Act::Undo);
        assert_eq!(e.design, plain);
        e.act(Act::Undo);
        assert_eq!(e.design, plain);
        e.act(Act::Redo);
        assert_eq!(e.design, painted);
        // Turning and turning back changes nothing.
        e.act(Act::Turn);
        assert!(e.design.upright);
        e.act(Act::Turn);
        assert_eq!(e.design, painted);
        for _ in 0..100 {
            e.press([1, 1], false);
            e.let_go();
        }
        assert!(e.undo.len() <= STEPS);
    }

    #[test]
    fn a_shape_is_only_seen_until_the_button_is_let_go() {
        let mut e = editor();
        e.act(Act::Tool(Tool::Slab));
        e.press([5, 5], false);
        e.drag_to([9, 9]);
        e.drag_to([7, 7]);
        assert_eq!(e.design.at([6, 6]), Some(1));
        assert_eq!(e.shown().at([6, 6]), Some(16));
        e.let_go();
        assert_eq!(
            (e.design.at([6, 6]), e.design.at([9, 9])),
            (Some(16), Some(1))
        );
    }

    #[test]
    fn a_mirror_paints_both_sides_alike() {
        for tool in [
            Tool::Brush,
            Tool::Line,
            Tool::Slab,
            Tool::Disc,
            Tool::Emblem,
        ] {
            for size in 0..BRUSHES.len() {
                for turned in [false, true] {
                    let mut e = editor();
                    (e.tool, e.size, e.mirror) = (tool, size, true);
                    if turned {
                        e.act(Act::Turn);
                    }
                    e.press([6, 9], false);
                    e.drag_to([14, 21]);
                    e.let_go();
                    let wide = e.design.size()[0] as i32;
                    for y in 0..40 {
                        for x in 0..wide {
                            let other = e.design.at([wide - 1 - x, y]);
                            assert_eq!(e.design.at([x, y]), other, "{tool:?} {size} {x} {y}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_ready_flag_and_a_pasted_one_keep_the_shape_and_size() {
        let mut e = editor();
        e.act(Act::Turn);
        e.act(Act::Big);
        e.act(Act::Ready(5));
        assert!(e.design.upright && e.design.big);
        assert_eq!(e.design.turned().points, READY[5].design().points);
        // The right button takes a colour and paints nothing.
        let was = e.design.clone();
        e.press([3, 3], true);
        assert_eq!((e.colour, &e.design), (was.at([3, 3]).unwrap(), &was));
    }

    #[test]
    fn a_flag_hangs_clear_of_the_ground_and_every_word_is_there() {
        for (upright, big) in [(false, false), (false, true), (true, false), (true, true)] {
            let h = hang(upright, big, false);
            assert!(h.corner[1] - h.tall > 0.1, "{upright} {big}");
            assert!(h.pole < 4.0);
        }
        let lang = include_str!("../../assets/trenchline/lang/en_us.json");
        let keys = TOOLS.iter().map(|(_, key)| *key);
        for key in keys.chain([
            "size_hint",
            "mirror",
            "undo",
            "redo",
            "copy",
            "paste",
            "pick_hint",
            "flies",
            "hangs",
            "normal",
            "big",
            "emblems",
            "ready",
            "done",
        ]) {
            let key = format!("\"screen.trenchline.flag_{key}\"");
            assert!(lang.contains(&key), "{key}");
        }
    }
}
