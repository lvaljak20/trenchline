//! The screens of the Weapon Station and the Attachment Bench. They only show and ask: what is
//! made or fitted is up to the server (`crate::bench`).

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard};

use mod_api::item::item_stack::ItemStack;
use mod_api::{
    ClientHost, CrosshairTarget, CursorShape, DrawContext, FocusKind, Hand, ItemKey, LivingRef,
    ScreenRenderPostEvent, Text,
};

use crate::bench::MOST;
use crate::engine::craft;
use crate::engine::fit::Attachment;
use crate::items::{self, Catalog};
use crate::net::{self, Craft, Fit, Open};
use crate::recipes::{RECIPES, TABS};

type Rect = [f32; 4];

const PANEL: [f32; 2] = [316.0, 196.0];
const ROW: f32 = 18.0;
const TAB_ROW: f32 = 16.0;
const TABS_WIDTH: f32 = 84.0;
const LIST_WIDTH: f32 = 108.0;
const TOP: f32 = 20.0;
const SHIFT: u32 = 1;

const FRAME: u32 = 0xFF1B_1A17;
const BOARD: u32 = 0xF03A_362E;
const SUNK: u32 = 0xFF26_231E;
const CHOSEN: u32 = 0xFF6B_5F45;
const HOVERED: u32 = 0xFF4A_4437;
const TITLE: u32 = 0xFFE8_DCC0;
const TEXT: u32 = 0xFFFF_FFFF;
const FAINT: u32 = 0xFFA8_A090;
const ENOUGH: u32 = 0xFF8F_D16A;
const SHORT: u32 = 0xFFF0_6A5A;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Act {
    Tab(usize),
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
    block == c.station || block == c.bench || crate::artillery::is_piece(block)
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
    let Ok(Some(inventory)) = host.mapping("key.inventory") else {
        return false;
    };
    let pressed = Text::translate(key.to_owned(), Vec::new());
    let shown = [&pressed, &inventory.label].map(|t| host.text_string(t).ok());
    shown[0].is_some() && shown[0] == shown[1]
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
            Act::Tab(_) | Act::Pick(_) => {}
        }
    }
}

fn look(host: &mut dyn ClientHost) {
    let Some(player) = host.local_player() else {
        return;
    };
    let mut carried = HashMap::new();
    for stack in player.inventory(host).unwrap_or_default() {
        *carried.entry(stack.item()).or_insert(0) += stack.count();
    }
    let creative = player.is_creative(host) == Some(true);
    let stack = LivingRef::new(player.entity()).hand_item(host, Hand::Main);
    let held = player.selected_slot(host).zip(stack);
    let mut st = state();
    st.carried = carried;
    st.creative = creative;
    st.held = held;
}

fn inside([x, y, w, h]: Rect, [mx, my]: [f32; 2]) -> bool {
    (x..x + w).contains(&mx) && (y..y + h).contains(&my)
}

/// What the parts of a screen are drawn with. Each spot that does something is noted for `click`.
struct Page<'a, 'b> {
    host: &'a dyn ClientHost,
    draw: &'b mut dyn DrawContext,
    mouse: [f32; 2],
    spots: Vec<(Rect, Act)>,
}

impl Page<'_, '_> {
    fn name(&self, item: ItemKey) -> String {
        self.host.hover_name(&ItemStack::of(item))
    }

    /// Text that must fit `width`: it is cut, with dots, when it does not.
    fn line(&mut self, text: &str, at: [f32; 2], width: f32, colour: u32) {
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
    fn ground(&mut self, rect: Rect, act: Act, chosen: bool, kind: FocusKind) {
        let hovered = inside(rect, self.mouse);
        if chosen || hovered {
            self.draw.fill(rect, if chosen { CHOSEN } else { HOVERED });
        }
        if hovered {
            self.draw.request_cursor(CursorShape::PointingHand);
        }
        self.draw.focus_target(rect, kind);
        self.spots.push((rect, act));
    }

    fn button(&mut self, rect: Rect, label: &str, act: Act, active: bool) {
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

    /// The board all screens are on. Returns its upper left corner.
    fn panel(&mut self, title: &str) -> [f32; 2] {
        let size = self.draw.size();
        let [x, y] = [0, 1].map(|i| ((size[i] - PANEL[i]) / 2.0).floor());
        let [w, h] = PANEL;
        self.draw.fill([0.0, 0.0, size[0], size[1]], 0x9010_100C);
        self.draw.fill([x - 2.0, y - 2.0, w + 4.0, h + 4.0], FRAME);
        self.draw.fill([x, y, w, h], BOARD);
        let title = self.words_of("block", title);
        self.draw.text(&title, [x + 6.0, y + 6.0], TITLE, true);
        [x, y]
    }

    fn words_of(&self, kind: &str, path: &str) -> String {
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
    };
    // Copied out, as nothing of the game may be called while the state is locked.
    let seen = {
        let st = state();
        let Some(at) = st.at.as_ref() else { return };
        Seen {
            bench: at.bench,
            ticks: st.ticks,
            tab: st.tab,
            picked: st.picked,
            scrolled: st.scrolled,
            carried: st.carried.clone(),
            creative: st.creative,
            held: st.held.as_ref().map(|(_, stack)| stack.clone()),
        }
    };
    let scrolls = if seen.bench {
        attachments(&mut page, catalog, &seen)
    } else {
        station(&mut page, catalog, &seen)
    };
    let spots = page.spots;
    let mut st = state();
    st.spots = spots;
    st.scrolls = scrolls;
    st.scrolled = st.scrolled.min(scrolls);
}

struct Seen {
    bench: bool,
    ticks: u32,
    tab: usize,
    picked: usize,
    scrolled: usize,
    carried: HashMap<ItemKey, u32>,
    creative: bool,
    held: Option<ItemStack>,
}

impl Seen {
    fn count(&self, items: &[ItemKey]) -> u32 {
        items.iter().filter_map(|i| self.carried.get(i)).sum()
    }
}

fn station(page: &mut Page<'_, '_>, catalog: &Catalog, seen: &Seen) -> usize {
    let [x, y] = page.panel("weapon_station");
    let height = PANEL[1] - TOP - 6.0;
    for (n, tab) in TABS.iter().enumerate() {
        let rect = [
            x + 4.0,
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
        page.line(&words, [x + 8.0, rect[1] + 4.0], TABS_WIDTH - 6.0, colour);
    }

    let list_x = x + TABS_WIDTH + 8.0;
    page.draw.fill([list_x, y + TOP, LIST_WIDTH, height], SUNK);
    let makings = catalog.makings.iter().enumerate();
    let rows: Vec<_> = makings.filter(|(_, m)| m.recipe.tab == seen.tab).collect();
    let (first, last, scrolls) = window(rows.len(), height, seen.scrolled);
    for (row, (n, making)) in rows[first..last].iter().enumerate() {
        let rect = [list_x, y + TOP + row as f32 * ROW, LIST_WIDTH, ROW];
        page.ground(rect, Act::Pick(*n), *n == seen.picked, FocusKind::Row);
        let icon = ItemStack::of(making.result);
        page.draw
            .item_stack(&icon, [list_x + 1.0, rect[1] + 1.0], 16.0);
        let name = page.name(making.result);
        page.line(
            &name,
            [list_x + 20.0, rect[1] + 5.0],
            LIST_WIDTH - 22.0,
            TEXT,
        );
    }

    let Some(making) = catalog.makings.get(seen.picked) else {
        return scrolls;
    };
    let recipe = making.recipe;
    let dx = list_x + LIST_WIDTH + 6.0;
    let width = x + PANEL[0] - dx - 6.0;
    let icon = ItemStack::of(making.result);
    page.draw.item_stack(&icon, [dx, y + TOP], 32.0);
    if recipe.count > 1 {
        let count = format!("x{}", recipe.count);
        page.draw
            .text(&count, [dx + 36.0, y + TOP + 12.0], TEXT, true);
    }
    let name = page.name(making.result);
    let mut line_y = page.lines(&name, [dx, y + TOP + 36.0], width, TITLE) + 3.0;
    let mut have = Vec::new();
    for (items, cost) in making.cost.iter().zip(recipe.cost) {
        let carried = seen.count(items);
        have.push(carried);
        // Where any of a group will do, each is shown in turn.
        let shown = items[(seen.ticks / 20) as usize % items.len()];
        let icon = ItemStack::of(shown);
        page.draw.item_stack(&icon, [dx, line_y], 16.0);
        let name = match cost.group {
            Some(group) => page.words_of("screen", &format!("any_{group}")),
            None => page.name(shown),
        };
        page.line(&name, [dx + 19.0, line_y], width - 19.0, TEXT);
        let enough = seen.creative || carried >= cost.count;
        let count = format!("{carried} / {}", cost.count);
        let colour = if enough { ENOUGH } else { SHORT };
        page.line(&count, [dx + 19.0, line_y + 9.0], width - 19.0, colour);
        line_y += 20.0;
    }
    let can = seen.creative || craft::times(recipe.cost, &have, 1) > 0;
    let bottom = y + PANEL[1] - 6.0;
    let rect = [dx, bottom - 20.0, width, 20.0];
    page.button(rect, "craft", Act::Craft(seen.picked), can);
    if can && inside(rect, page.mouse) {
        let hint = Text::translate(format!("screen.{}.craft_many", crate::ID), Vec::new());
        let _ = page.draw.gui_tooltip(&[hint], page.mouse);
    }
    scrolls
}

fn attachments(page: &mut Page<'_, '_>, catalog: &Catalog, seen: &Seen) -> usize {
    let [x, y] = page.panel("attachment_bench");
    let held = seen.held.as_ref();
    let Some((stack, gun)) = held.and_then(|s| Some((s, items::gun(s)?))) else {
        let words = page.words_of("screen", "no_gun");
        page.draw
            .text(&words, [x + 8.0, y + TOP + 8.0], FAINT, false);
        return 0;
    };
    let on: Vec<&Attachment> = items::attachments(stack);
    page.draw.item_stack(stack, [x + 6.0, y + TOP], 32.0);
    let name = page.host.hover_name(stack);
    page.draw
        .text(&name, [x + 44.0, y + TOP + 4.0], TEXT, false);
    let fitted: Vec<_> = on.iter().map(|a| page.words_of("item", a.id)).collect();
    page.line(
        &fitted.join(", "),
        [x + 44.0, y + TOP + 16.0],
        PANEL[0] - 50.0,
        FAINT,
    );

    let parts = catalog.parts.iter().enumerate();
    let rows: Vec<_> = parts.filter(|(_, p)| p.spec.goes_on(gun.base)).collect();
    if rows.is_empty() {
        let words = page.words_of("screen", "no_fits");
        page.draw
            .text(&words, [x + 8.0, y + TOP + 44.0], FAINT, false);
        return 0;
    }
    let (top, wide) = (y + TOP + 38.0, 160.0);
    let height = PANEL[1] - TOP - 44.0;
    page.draw.fill([x + 6.0, top, wide, height], SUNK);
    let (first, last, scrolls) = window(rows.len(), height, seen.scrolled);
    let picked = rows.iter().find(|(n, _)| *n == seen.picked);
    let (n, part) = *picked.unwrap_or(&rows[0]);
    for (row, (m, p)) in rows[first..last].iter().enumerate() {
        let rect = [x + 6.0, top + row as f32 * ROW, wide, ROW];
        page.ground(rect, Act::Pick(*m), *m == n, FocusKind::Row);
        let icon = ItemStack::of(p.item);
        page.draw.item_stack(&icon, [x + 7.0, rect[1] + 1.0], 16.0);
        let is_on = on.iter().any(|a| a.id == p.spec.id);
        let colour = if is_on { ENOUGH } else { TEXT };
        let name = page.name(p.item);
        page.line(&name, [x + 26.0, rect[1] + 5.0], wide - 24.0, colour);
    }

    let dx = x + wide + 14.0;
    let width = x + PANEL[0] - dx - 6.0;
    let name = page.name(part.item);
    let line_y = page.lines(&name, [dx, top], width, TITLE);
    let slot = page.words_of("slot", part.spec.slot.name());
    page.line(&slot, [dx, line_y], width, FAINT);
    let note = page.words_of("tooltip", part.spec.id);
    let line_y = page.lines(&note, [dx, line_y + 14.0], width, TEXT);
    let bottom = y + PANEL[1] - 6.0;
    let rect = [dx, bottom - 20.0, width, 20.0];
    if on.iter().any(|a| a.id == part.spec.id) {
        page.button(rect, "remove", Act::Fit { part: n, on: false }, true);
        return scrolls;
    }
    let can = seen.creative || seen.count(&[part.item]) > 0;
    page.button(rect, "fit", Act::Fit { part: n, on: true }, can);
    if !can {
        let words = page.words_of("screen", "none_carried");
        page.line(&words, [dx, line_y + 4.0], width, SHORT);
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
        assert!(TABS.len() as f32 * TAB_ROW <= PANEL[1] - TOP);
        let lang = include_str!("../../assets/trenchline/lang/en_us.json");
        for (n, tab) in TABS.iter().enumerate() {
            assert!(RECIPES.iter().any(|r| r.tab == n), "{tab}");
            assert!(lang.contains(&format!("\"tab.trenchline.{tab}\"")), "{tab}");
        }
    }

    /// The details must end above the button.
    #[test]
    fn every_recipe_fits_the_screen() {
        for r in RECIPES {
            let costs = r.cost.len() as f32 * 20.0;
            assert!(TOP + 36.0 + 23.0 + costs <= PANEL[1] - 26.0, "{}", r.result);
        }
    }
}
