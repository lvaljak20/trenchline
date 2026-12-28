//! The screens of the Weapon Station and the Attachment Bench. They only show and ask: what is
//! made or fitted is up to the server (`crate::bench`).

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard};

use mod_api::item::item_stack::ItemStack;
use mod_api::{
    ClientHost, CrosshairTarget, CursorShape, DrawContext, FocusKind, Hand, ItemKey, LivingRef,
    ScreenRenderPostEvent, Text,
};

use super::tailor::{self, Tailor};
use crate::bench::MOST;
use crate::engine::craft;
use crate::engine::fit::{Attachment, Slot};
use crate::engine::powder::{GIVES, TAKES};
use crate::items::{self, Catalog};
use crate::net::{self, Craft, Fit, Leave, Open, Picture, Sew};
use crate::recipes::{RECIPES, TABS};

pub type Rect = [f32; 4];

/// The least and the most a screen takes, where the window has the room.
const LEAST: [f32; 2] = [312.0, 212.0];
const MOST_WIDE: f32 = 404.0;
const ROW: f32 = 18.0;
const TAB_ROW: f32 = 14.0;
const TABS_WIDTH: f32 = 94.0;
const TOP: f32 = 24.0;
/// The tab whose page puts a uniform together.
const UNIFORMS: &str = "uniforms";
/// The boxes for what is fitted to a gun.
const BOX: f32 = 22.0;
const SHIFT: u32 = 1;

pub const FRAME: u32 = 0xFF12_110E;
const BOARD: u32 = 0xFF35_322B;
const HEAD: u32 = 0xFF29_2620;
const LIGHT: u32 = 0xFF4E_493D;
pub const BRASS: u32 = 0xFFB8_9450;
const SUNK: u32 = 0xFF1E_1C18;
pub const CHOSEN: u32 = 0xFF5C_5038;
pub const HOVERED: u32 = 0xFF3C_372C;
pub const TITLE: u32 = 0xFFE8_DCC0;
pub const TEXT: u32 = 0xFFFF_FFFF;
pub const FAINT: u32 = 0xFFA8_A090;
pub const ENOUGH: u32 = 0xFF8F_D16A;
pub const SHORT: u32 = 0xFFF0_6A5A;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Act {
    Tab(usize),
    /// On the page of the uniforms.
    Tailor(tailor::Pick),
    Sew,
    /// A recipe or an attachment, by its place in the whole list.
    Pick(usize),
    Craft(usize),
    Fit {
        part: usize,
        on: bool,
    },
}

#[derive(Default)]
struct State {
    /// The bench whose screen is open or about to be.
    at: Option<Open>,
    opening: bool,
    closing: bool,
    ticks: u32,
    tab: usize,
    picked: usize,
    /// Rows scrolled past, and how many there are to scroll.
    scrolled: usize,
    scrolls: usize,
    /// What a click does where, from the last frame drawn.
    spots: Vec<(Rect, Act)>,
    asked: Vec<(Act, bool)>,
    /// What the player carries, refreshed while the screen is open.
    carried: HashMap<ItemKey, u32>,
    creative: bool,
    held: Option<(usize, ItemStack)>,
    tailor: Tailor,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Whether the crosshair is on one of the benches.
pub fn pointed_at(host: &dyn ClientHost) -> bool {
    let (Some(c), Some(CrosshairTarget::Block { state, .. })) =
        (items::catalog(), host.crosshair_target())
    else {
        return false;
    };
    let block = state.block();
    block == c.station
        || block == c.bench
        || crate::bench::is_end(block)
        || crate::artillery::is_piece(block)
        || crate::traps::is_wire(block)
        || crate::base::is_used(block)
}

pub fn ask_open(m: &Open) {
    let mut st = state();
    st.at = Some(m.clone());
    st.opening = true;
    st.closing = false;
}

pub fn ask_close() {
    state().closing = true;
}

/// Whether this key, by the game's name for it, is the inventory's.
pub fn closes(host: &dyn ClientHost, key: &str) -> bool {
    let all = host.all_keybinds();
    all.iter()
        .any(|k| k.id == "key.inventory" && k.owner.is_empty() && k.key == key)
}

pub fn scroll(by: f64) {
    let mut st = state();
    let rows = if by > 0.0 { -1 } else { 1 };
    st.scrolled = st.scrolled.saturating_add_signed(rows).min(st.scrolls);
}

pub fn click(mouse: [f32; 2], button: i32, modifiers: u32) {
    if button != 0 {
        return;
    }
    let mut st = state();
    let spot = st.spots.iter().find(|(rect, _)| inside(*rect, mouse));
    match spot.map(|(_, act)| *act) {
        Some(Act::Tab(tab)) => {
            st.tab = tab;
            st.scrolled = 0;
            let first = RECIPES.iter().position(|r| r.tab == tab);
            st.picked = first.unwrap_or(0);
        }
        Some(Act::Pick(n)) => st.picked = n,
        Some(Act::Tailor(pick)) => st.tailor.pick(pick),
        Some(act) => st.asked.push((act, modifiers & SHIFT != 0)),
        None => {}
    }
}

/// Once a tick: opens and closes the screen, counts what is carried and sends what was asked.
pub fn tick(host: &mut dyn ClientHost) {
    let (opening, closing, at) = {
        let mut st = state();
        let st = &mut *st;
        let asked = (
            std::mem::take(&mut st.opening),
            std::mem::take(&mut st.closing),
        );
        (asked.0, asked.1, st.at.clone())
    };
    let Some(at) = at else { return };
    if opening && host.mod_screen_open(crate::ID) {
        let mut st = state();
        st.asked.clear();
        st.spots.clear();
        st.ticks = 0;
        st.scrolled = 0;
        st.tab = 0;
        st.picked = 0;
    }
    if closing {
        host.mod_screen_close(crate::ID);
    }
    if host.mod_screen() != Some(crate::ID) {
        state().at = None;
        if let Some(ch) = net::channels() {
            let _ = ch.leave.send(host, &Leave { at: at.at });
        }
        return;
    }
    let (asked, count) = {
        let mut st = state();
        st.ticks = st.ticks.wrapping_add(1);
        (std::mem::take(&mut st.asked), st.ticks % 4 == 1)
    };
    if count || !asked.is_empty() {
        look(host);
    }
    let Some(ch) = net::channels() else { return };
    let slot = state().held.as_ref().map(|(slot, _)| *slot as u8);
    for (act, many) in asked {
        match act {
            Act::Craft(recipe) => {
                let ask = Craft {
                    at: at.at,
                    recipe: recipe as u16,
                    times: if many { MOST as u8 } else { 1 },
                };
                let _ = ch.craft.send(host, &ask);
            }
            Act::Fit { part, on } => {
                let Some(slot) = slot else { continue };
                let ask = Fit {
                    at: at.at,
                    slot,
                    part: part as u8,
                    on,
                };
                let _ = ch.fit.send(host, &ask);
            }
            Act::Sew => {
                let ask = {
                    let st = state();
                    Sew {
                        at: at.at,
                        cuts: st.tailor.order.cuts.to_vec(),
                        colours: st.tailor.order.colours.to_vec(),
                        badge: st.tailor.badge().map(|(_, saved)| Picture::of(&saved)),
                    }
                };
                let _ = ch.sew.send(host, &ask);
            }
            Act::Tab(_) | Act::Pick(_) | Act::Tailor(_) => {}
        }
    }
}

fn look(host: &mut dyn ClientHost) {
    let Some(player) = host.local_player() else {
        return;
    };
    let mut carried = HashMap::new();
    let stacks = player.inventory(host).unwrap_or_default();
    let mut tailor = state().tailor.clone();
    tailor.look(host, &stacks);
    for stack in stacks {
        *carried.entry(stack.item()).or_insert(0) += stack.count();
    }
    let creative = player.is_creative(host) == Some(true);
    let stack = LivingRef::new(player.entity()).hand_item(host, Hand::Main);
    let held = player.selected_slot(host).zip(stack);
    let mut st = state();
    st.carried = carried;
    st.creative = creative;
    st.held = held;
    st.tailor = tailor;
}

pub fn inside([x, y, w, h]: Rect, [mx, my]: [f32; 2]) -> bool {
    (x..x + w).contains(&mx) && (y..y + h).contains(&my)
}

/// What the parts of a screen are drawn with. Each spot that does something is noted for `click`.
pub struct Page<'a, 'b> {
    pub host: &'a dyn ClientHost,
    pub draw: &'b mut dyn DrawContext,
    pub mouse: [f32; 2],
    spots: Vec<(Rect, Act)>,
    /// What is said at the mouse, over all else.
    pub hint: Option<Vec<Text>>,
}

impl Page<'_, '_> {
    pub fn name(&self, item: ItemKey) -> String {
        self.host.hover_name(&ItemStack::of(item))
    }

    /// Text that must fit `width`: it is cut, with dots, when it does not.
    pub fn line(&mut self, text: &str, at: [f32; 2], width: f32, colour: u32) {
        let mut shown = text.to_owned();
        if self.draw.text_width(&shown) > width {
            while !shown.is_empty() && self.draw.text_width(&shown) + 6.0 > width {
                shown.pop();
            }
            shown = format!("{}...", shown.trim_end());
        }
        self.draw.text(&shown, at, colour, false);
    }

    /// Text over as many lines as it takes. Returns the y below it.
    fn lines(&mut self, text: &str, [x, mut y]: [f32; 2], width: f32, colour: u32) -> f32 {
        let mut line = String::new();
        for word in text.split_whitespace() {
            let longer = format!("{line} {word}");
            if !line.is_empty() && self.draw.text_width(longer.trim_start()) > width {
                self.draw.text(&line, [x, y], colour, false);
                y += 10.0;
                line = word.to_owned();
            } else {
                line = longer.trim_start().to_owned();
            }
        }
        self.draw.text(&line, [x, y], colour, false);
        y + 10.0
    }

    /// A row's or tab's ground, which a click picks.
    pub fn ground(&mut self, rect: Rect, act: Act, chosen: bool, kind: FocusKind) {
        let hovered = inside(rect, self.mouse);
        if chosen || hovered {
            self.draw.fill(rect, if chosen { CHOSEN } else { HOVERED });
        }
        if chosen {
            self.draw.fill([rect[0], rect[1], 2.0, rect[3]], BRASS);
        }
        if hovered {
            self.draw.request_cursor(CursorShape::PointingHand);
        }
        self.draw.focus_target(rect, kind);
        self.spots.push((rect, act));
    }

    pub fn button(&mut self, rect: Rect, label: &str, act: Act, active: bool) {
        let hovered = active && inside(rect, self.mouse);
        let label = Text::translate(format!("screen.{}.{label}", crate::ID), Vec::new());
        let _ = self.draw.widget_button(rect, &label, active, hovered);
        if hovered {
            self.draw.request_cursor(CursorShape::PointingHand);
        }
        if active {
            self.spots.push((rect, act));
        }
    }

    /// Something that a click does, without a look of its own.
    pub fn spot(&mut self, rect: Rect, act: Act) {
        if inside(rect, self.mouse) {
            self.draw.request_cursor(CursorShape::PointingHand);
        }
        self.spots.push((rect, act));
    }

    /// The board all screens are on, `[x, y, w, h]`.
    fn panel(&mut self, title: &str) -> Rect {
        let size = self.draw.size();
        let [w, h] = [(size[0] - 8.0).clamp(LEAST[0], MOST_WIDE), LEAST[1]];
        let (x, y) = (((size[0] - w) / 2.0).floor(), ((size[1] - h) / 2.0).floor());
        self.draw
            .fill_gradient([0.0, 0.0, size[0], size[1]], 0xA010_100C, 0xC808_0806);
        self.draw.fill([x - 2.0, y - 2.0, w + 4.0, h + 4.0], FRAME);
        self.draw.fill([x - 1.0, y - 1.0, w + 2.0, h + 2.0], LIGHT);
        self.draw.fill([x, y, w, h], BOARD);
        self.draw.fill([x, y, w, 18.0], HEAD);
        self.draw.fill([x, y + 18.0, w, 1.0], BRASS);
        let title = self.words_of("block", title);
        self.draw.text(&title, [x + 7.0, y + 5.0], TITLE, true);
        [x, y, w, h]
    }

    /// A sunken box, darker at its upper edge.
    pub fn well(&mut self, [x, y, w, h]: Rect) {
        self.draw.fill([x - 1.0, y - 1.0, w + 2.0, h + 2.0], FRAME);
        self.draw.fill([x, y, w, h], SUNK);
        self.draw.fill([x - 1.0, y + h, w + 2.0, 1.0], LIGHT);
    }

    /// A bar beside a list that shows where in it one is.
    fn bar(&mut self, [x, y, w, h]: Rect, all: usize, first: usize, last: usize) {
        if last - first >= all {
            return;
        }
        let of = |n: usize| (n as f32 / all as f32 * h).round();
        let x = x + w - 3.0;
        self.draw.fill([x, y, 3.0, h], HEAD);
        self.draw
            .fill([x, y + of(first), 3.0, of(last) - of(first)], BRASS);
    }

    pub fn words_of(&self, kind: &str, path: &str) -> String {
        let key = format!("{kind}.{}.{path}", crate::ID);
        self.host.translate(&key).unwrap_or(key)
    }
}

/// How many rows fit a list, and which of `all` those are after `scrolled`.
fn window(all: usize, height: f32, scrolled: usize) -> (usize, usize, usize) {
    let fit = (height / ROW) as usize;
    let most = all.saturating_sub(fit);
    let first = scrolled.min(most);
    (first, all.min(first + fit), most)
}

pub fn draw(host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
    let Some(catalog) = items::catalog() else {
        return;
    };
    let mouse = event.screen.mouse;
    let mut page = Page {
        host,
        draw: &mut *event.draw,
        mouse,
        spots: Vec::new(),
        hint: None,
    };
    // Copied out, as nothing of the game may be called while the state is locked.
    let seen = {
        let st = state();
        let Some(at) = st.at.as_ref() else { return };
        Seen {
            kind: at.kind,
            ticks: st.ticks,
            tab: st.tab,
            picked: st.picked,
            scrolled: st.scrolled,
            carried: st.carried.clone(),
            creative: st.creative,
            held: st.held.as_ref().map(|(_, stack)| stack.clone()),
            tailor: st.tailor.clone(),
        }
    };
    let scrolls = if seen.kind == net::OPEN_BENCH {
        attachments(&mut page, catalog, &seen)
    } else {
        station(&mut page, catalog, &seen)
    };
    if let Some(hint) = page.hint.take() {
        let _ = page.draw.gui_tooltip(&hint, page.mouse);
    }
    let spots = page.spots;
    let mut st = state();
    st.spots = spots;
    st.scrolls = scrolls;
    st.scrolled = st.scrolled.min(scrolls);
}

struct Seen {
    /// One of the `net::OPEN_` numbers.
    kind: u8,
    ticks: u32,
    tab: usize,
    picked: usize,
    scrolled: usize,
    carried: HashMap<ItemKey, u32>,
    creative: bool,
    held: Option<ItemStack>,
    tailor: Tailor,
}

impl Seen {
    fn count(&self, items: &[ItemKey]) -> u32 {
        items.iter().filter_map(|i| self.carried.get(i)).sum()
    }
}

fn station(page: &mut Page<'_, '_>, catalog: &Catalog, seen: &Seen) -> usize {
    // The press makes the ammunition of the first tab only, more at a time.
    let press = seen.kind == net::OPEN_PRESS;
    let (title, tabs) = if press {
        ("shell_press", 1)
    } else {
        ("weapon_station", TABS.len())
    };
    let (takes, gives) = if press { (TAKES, GIVES) } else { (1, 1) };
    let [x, y, w, h] = page.panel(title);
    let height = h - TOP - 7.0;
    for (n, tab) in TABS[..tabs].iter().enumerate() {
        let rect = [
            x + 5.0,
            y + TOP + n as f32 * TAB_ROW,
            TABS_WIDTH,
            TAB_ROW - 1.0,
        ];
        let chosen = n == seen.tab;
        page.ground(
            rect,
            Act::Tab(n),
            chosen,
            FocusKind::Tab { selected: chosen },
        );
        let words = page.words_of("tab", tab);
        let colour = if chosen { TEXT } else { FAINT };
        page.line(&words, [x + 11.0, rect[1] + 3.0], TABS_WIDTH - 7.0, colour);
    }

    if TABS.get(seen.tab) == Some(&UNIFORMS) {
        let left = x + TABS_WIDTH + 11.0;
        let region = [left, y + TOP, x + w - 7.0 - left, height];
        tailor::draw(page, &seen.tailor, &seen.carried, seen.creative, region);
        return 0;
    }
    let list = station_list(x, y, w, height);
    let [list_x, list_y, wide, _] = list;
    page.well(list);
    let makings = catalog.makings.iter().enumerate();
    let rows: Vec<_> = makings.filter(|(_, m)| m.recipe.tab == seen.tab).collect();
    let (first, last, scrolls) = window(rows.len(), height, seen.scrolled);
    let row_wide = if scrolls > 0 { wide - 4.0 } else { wide };
    for (row, (n, making)) in rows[first..last].iter().enumerate() {
        let rect = [list_x, list_y + row as f32 * ROW, row_wide, ROW];
        page.ground(rect, Act::Pick(*n), *n == seen.picked, FocusKind::Row);
        let icon = ItemStack::of(making.result);
        page.draw
            .item_stack(&icon, [list_x + 3.0, rect[1] + 1.0], 16.0);
        // What can be made now stands out.
        let costs = making.cost.iter().zip(making.recipe.cost);
        let can =
            seen.creative || { costs }.all(|(items, cost)| seen.count(items) >= cost.count * takes);
        let name = page.name(making.result);
        page.line(
            &name,
            [list_x + 22.0, rect[1] + 5.0],
            row_wide - 24.0,
            if can { TEXT } else { FAINT },
        );
    }
    page.bar(list, rows.len(), first, last);

    let Some(making) = catalog.makings.get(seen.picked) else {
        return scrolls;
    };
    let recipe = making.recipe;
    let dx = list_x + wide + 8.0;
    let width = x + w - dx - 7.0;
    let icon = ItemStack::of(making.result);
    page.well([dx, y + TOP, width, 36.0]);
    page.draw
        .item_stack(&icon, [dx + (width - 32.0) / 2.0, y + TOP + 2.0], 32.0);
    if recipe.count * gives > 1 {
        let count = format!("x{}", recipe.count * gives);
        let at = dx + width - 3.0 - page.draw.text_width(&count);
        page.draw.text(&count, [at, y + TOP + 26.0], TEXT, true);
    }
    let name = page.name(making.result);
    let mut line_y = page.lines(&name, [dx, y + TOP + 41.0], width, TITLE);
    if let Some(gun) = items::gun(&icon) {
        let g = gun.base;
        for (key, value) in [
            ("damage", g.damage * f64::from(g.pellets)),
            ("range", g.falloff_start),
            ("magazine", g.magazine.into()),
        ] {
            let value = tidy(value);
            stat(page, key, &value, TEXT, [dx, line_y], width);
            line_y += 9.0;
        }
    }
    line_y += 3.0;
    let mut have = Vec::new();
    for (items, cost) in making.cost.iter().zip(recipe.cost) {
        let carried = seen.count(items);
        let needed = cost.count * takes;
        have.push(carried / takes);
        // Where any of a group will do, each is shown in turn.
        let shown = items[(seen.ticks / 20) as usize % items.len()];
        let icon = ItemStack::of(shown);
        let rect = [dx, line_y, width, COST];
        page.draw.item_stack(&icon, [dx, line_y], 16.0);
        let enough = seen.creative || carried >= needed;
        let count = format!("{carried}/{needed}");
        let colour = if enough { ENOUGH } else { SHORT };
        let at = dx + width - page.draw.text_width(&count);
        page.draw.text(&count, [at, line_y + 4.0], colour, false);
        let name = match cost.group {
            Some(group) => page.words_of("screen", &format!("any_{group}")),
            None => page.name(shown),
        };
        page.line(&name, [dx + 19.0, line_y + 4.0], at - dx - 22.0, TEXT);
        if inside(rect, page.mouse) {
            let words = Text::literal(name);
            let _ = page.draw.gui_tooltip(&[words], page.mouse);
        }
        line_y += COST;
    }
    let can = seen.creative || craft::times(recipe.cost, &have, 1) > 0;
    let rect = [dx, y + h - 27.0, width, 20.0];
    page.button(rect, "craft", Act::Craft(seen.picked), can);
    if can && inside(rect, page.mouse) {
        let hint = Text::translate(format!("screen.{}.craft_many", crate::ID), Vec::new());
        let _ = page.draw.gui_tooltip(&[hint], page.mouse);
    }
    scrolls
}

/// A row of what a recipe costs.
const COST: f32 = 17.0;

/// Where the list of recipes is: it takes most of what a wide screen has over.
fn station_list(x: f32, y: f32, w: f32, height: f32) -> Rect {
    let wide = 98.0 + ((w - LEAST[0]) * 0.6).floor();
    [x + TABS_WIDTH + 11.0, y + TOP, wide, height]
}

fn tidy(value: f64) -> String {
    ((value * 10.0).round() / 10.0).to_string()
}

/// A name on the left and its number on the right.
fn stat(
    page: &mut Page<'_, '_>,
    key: &str,
    value: &str,
    colour: u32,
    [x, y]: [f32; 2],
    width: f32,
) {
    let at = x + width - page.draw.text_width(value);
    page.draw.text(value, [at, y], colour, false);
    let words = page.words_of("stat", key);
    page.line(&words, [x, y], at - x - 3.0, FAINT);
}

/// What an attachment changes on a gun: the name of it, how much, and whether that is good.
fn changes(a: &Attachment, magazine: u32) -> Vec<(&'static str, String, bool)> {
    let mut out = Vec::new();
    if let Some(zoom) = a.zoom {
        out.push(("zoom", format!("{}x", tidy_two(zoom)), true));
    }
    if let Some(rounds) = a.magazine {
        out.push(("magazine", rounds.to_string(), rounds >= magazine));
    }
    if a.stab > 0.0 {
        out.push(("stab", tidy(a.stab), true));
    }
    // Of all these but the range, less is better.
    for (key, by, more) in [
        ("aim_spread", a.aim_spread, false),
        ("aim_seconds", a.aim_seconds, false),
        ("recoil", a.recoil, false),
        ("reload", a.reload, false),
        ("range", a.range, true),
    ] {
        let percent = ((by - 1.0) * 100.0).round();
        if percent != 0.0 {
            out.push((key, format!("{percent:+}%"), (percent > 0.0) == more));
        }
    }
    if a.hip_spread != 1.0 {
        out.push((
            "hip_spread",
            format!("{:+.0}%", (a.hip_spread - 1.0) * 100.0),
            true,
        ));
    }
    if a.rest < 1.0 {
        out.push(("rest", format!("{:+.0}%", (a.rest - 1.0) * 100.0), true));
    }
    for (key, is) in [
        ("hides_flash", a.hides_flash),
        ("lamp", a.lamp),
        ("bend", a.bend != 0.0),
        ("peek", a.peek[1] > 0.0),
        ("night", a.night),
        ("cuts", a.cuts),
        ("looks", a.slot == Slot::Finish),
    ] {
        if is {
            out.push((key, String::new(), true));
        }
    }
    if a.lobs {
        out.push(("lobs", String::new(), true));
    }
    if a.quiet {
        out.push(("quiet", String::new(), true));
    }
    out
}

fn tidy_two(value: f64) -> String {
    ((value * 100.0).round() / 100.0).to_string()
}

fn attachments(page: &mut Page<'_, '_>, catalog: &Catalog, seen: &Seen) -> usize {
    let [x, y, w, h] = page.panel("attachment_bench");
    let held = seen.held.as_ref();
    let Some((stack, gun)) = held.and_then(|s| Some((s, items::gun(s)?))) else {
        let words = page.words_of("screen", "no_gun");
        let at = x + (w - page.draw.text_width(&words)) / 2.0;
        page.draw.text(&words, [at, y + h / 2.0], FAINT, false);
        return 0;
    };
    let on: Vec<&Attachment> = items::attachments(stack);
    let parts = catalog.parts.iter().enumerate();
    let mut rows: Vec<_> = parts.filter(|(_, p)| p.spec.goes_on(gun.base)).collect();
    rows.sort_by_key(|(_, p)| Slot::ALL.iter().position(|s| *s == p.spec.slot));

    // The gun, and a box for each place it has for something.
    page.well([x + 7.0, y + TOP + 1.0, 36.0, 36.0]);
    page.draw.item_stack(stack, [x + 9.0, y + TOP + 3.0], 32.0);
    let name = page.host.hover_name(stack);
    let mut at = x + w - 7.0;
    for slot in Slot::ALL.iter().rev() {
        let first = rows.iter().find(|(_, p)| p.spec.slot == *slot);
        let Some(first) = first else { continue };
        let n = &first.0;
        let fitted = rows
            .iter()
            .find(|(_, p)| on.iter().any(|a| a.id == p.spec.id) && p.spec.slot == *slot);
        at -= BOX;
        let rect = [at, y + TOP + 3.0, BOX - 2.0, BOX - 2.0];
        page.well(rect);
        let act = Act::Pick(fitted.map_or(*n, |(n, _)| *n));
        page.ground(rect, act, false, FocusKind::Row);
        if fitted.is_none() {
            // What could go there, faintly
            let icon = ItemStack::of(first.1.item);
            page.draw.item_stack(&icon, [at + 2.0, y + TOP + 5.0], 16.0);
            page.draw.fill(rect, SUNK & 0x00FF_FFFF | 0xB800_0000);
        }
        if let Some((_, p)) = fitted {
            let icon = ItemStack::of(p.item);
            page.draw.item_stack(&icon, [at + 2.0, y + TOP + 5.0], 16.0);
            page.draw
                .fill([at, y + TOP + 3.0 + BOX - 3.0, BOX - 2.0, 1.0], ENOUGH);
        }
        if inside(rect, page.mouse) {
            let mut words = vec![Text::literal(page.words_of("slot", slot.name()))];
            words.push(Text::literal(match fitted {
                Some((_, p)) => page.name(p.item),
                None => page.words_of("screen", "empty_slot"),
            }));
            let _ = page.draw.gui_tooltip(&words, page.mouse);
        }
        at -= 3.0;
    }
    page.line(&name, [x + 50.0, y + TOP + 6.0], at - x - 54.0, TITLE);
    let fitted = page.words_of("screen", "fitted");
    let sum = format!("{} / {} {fitted}", on.len(), {
        let mut slots: Vec<_> = rows.iter().map(|(_, p)| p.spec.slot).collect();
        slots.dedup();
        slots.len()
    });
    page.draw
        .text(&sum, [x + 50.0, y + TOP + 18.0], FAINT, false);
    if rows.is_empty() {
        let words = page.words_of("screen", "no_fits");
        page.draw
            .text(&words, [x + 8.0, y + TOP + 48.0], FAINT, false);
        return 0;
    }

    let (top, wide) = (y + TOP + 44.0, (w * 0.46).floor());
    let height = y + h - 7.0 - top;
    let list = [x + 7.0, top, wide, height];
    page.well(list);
    let (first, last, scrolls) = window(rows.len(), height, seen.scrolled);
    let picked = rows.iter().find(|(n, _)| *n == seen.picked);
    let (n, part) = *picked.unwrap_or(&rows[0]);
    for (row, (m, p)) in rows[first..last].iter().enumerate() {
        let rect = [x + 7.0, top + row as f32 * ROW, wide, ROW];
        page.ground(rect, Act::Pick(*m), *m == n, FocusKind::Row);
        let icon = ItemStack::of(p.item);
        page.draw.item_stack(&icon, [x + 10.0, rect[1] + 1.0], 16.0);
        let is_on = on.iter().any(|a| a.id == p.spec.id);
        let has = is_on || seen.creative || seen.count(&[p.item]) > 0;
        let colour = match (is_on, has) {
            (true, _) => ENOUGH,
            (_, true) => TEXT,
            _ => FAINT,
        };
        let name = page.name(p.item);
        page.line(&name, [x + 30.0, rect[1] + 5.0], wide - 28.0, colour);
    }
    page.bar(list, rows.len(), first, last);

    let dx = x + wide + 16.0;
    let width = x + w - dx - 7.0;
    let name = page.name(part.item);
    let mut line_y = page.lines(&name, [dx, top], width, TITLE);
    let slot = page.words_of("slot", part.spec.slot.name());
    page.line(&slot, [dx, line_y], width, FAINT);
    line_y += 13.0;
    for (key, value, good) in changes(part.spec, gun.base.magazine) {
        let colour = if good { ENOUGH } else { SHORT };
        if value.is_empty() {
            let words = page.words_of("stat", key);
            page.line(&words, [dx, line_y], width, colour);
        } else {
            stat(page, key, &value, colour, [dx, line_y], width);
        }
        line_y += 10.0;
    }
    let note = page.words_of("tooltip", part.spec.id);
    let rect = [dx, y + h - 27.0, width, 20.0];
    let line_y = page.lines(&note, [dx, line_y + 4.0], width, TEXT);
    if on.iter().any(|a| a.id == part.spec.id) {
        page.button(rect, "remove", Act::Fit { part: n, on: false }, true);
        return scrolls;
    }
    let can = seen.creative || seen.count(&[part.item]) > 0;
    page.button(rect, "fit", Act::Fit { part: n, on: true }, can);
    if !can {
        let words = page.words_of("screen", "none_carried");
        page.line(&words, [dx, line_y + 2.0], width, SHORT);
    }
    scrolls
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_list_scrolls_to_its_end_and_no_further() {
        assert_eq!(window(3, 90.0, 5), (0, 3, 0));
        assert_eq!(window(12, 90.0, 0), (0, 5, 7));
        assert_eq!(window(12, 90.0, 99), (7, 12, 7));
    }

    #[test]
    fn every_tab_fits_the_screen_and_has_recipes_and_words() {
        assert!(TABS.len() as f32 * TAB_ROW <= LEAST[1] - TOP);
        let lang = include_str!("../../assets/trenchline/lang/en_us.json");
        for (n, tab) in TABS.iter().enumerate() {
            let made = RECIPES.iter().any(|r| r.tab == n);
            assert_eq!(made, *tab != UNIFORMS, "{tab}");
            assert!(lang.contains(&format!("\"tab.trenchline.{tab}\"")), "{tab}");
        }
    }

    /// The details must end above the button.
    #[test]
    fn every_recipe_fits_the_screen() {
        for r in RECIPES {
            let costs = r.cost.len() as f32 * COST;
            let stats = if crate::weapons::GUNS.iter().any(|g| g.id == r.result) {
                27.0
            } else {
                0.0
            };
            // A name may take two lines, but a gun's takes one or its costs are three at most.
            let name = if stats > 0.0 { 10.0 } else { 20.0 };
            let end = TOP + 41.0 + name + stats + 3.0 + costs;
            assert!(end <= LEAST[1] - 28.0, "{} ends at {end}", r.result);
        }
    }

    #[test]
    fn an_attachment_says_what_it_changes() {
        for a in crate::attachments::ATTACHMENTS {
            let all = changes(a, 5);
            assert!(!all.is_empty() && all.len() <= 6, "{}", a.id);
            assert!(all.iter().any(|(_, _, good)| *good), "{}", a.id);
        }
        let lang = include_str!("../../assets/trenchline/lang/en_us.json");
        for key in [
            "zoom",
            "magazine",
            "stab",
            "aim_seconds",
            "aim_spread",
            "recoil",
            "range",
            "reload",
            "quiet",
            "lobs",
            "hip_spread",
            "rest",
            "hides_flash",
            "lamp",
            "bend",
            "peek",
            "night",
            "cuts",
            "looks",
            "damage",
        ] {
            assert!(
                lang.contains(&format!("\"stat.trenchline.{key}\"")),
                "{key}"
            );
        }
    }
}
