//! The Field Manual as it lies open: chapters at its left edge, what is in them on the left page
//! and the text or the recipe on the right.

use std::sync::{LazyLock, Mutex, MutexGuard};

use mod_api::item::item_stack::ItemStack;
use mod_api::{
    ClientHost, CursorShape, DrawContext, FocusKind, ItemKey, ScreenRenderPostEvent, SoundPlay,
    Text,
};

use super::hud;
use crate::manual::{self, Book, Way};
use crate::pages::{CHAPTERS, PARTS};
use crate::{ID, items};

type Rect = [f32; 4];

const PAPER: u32 = 0xFFE9_DFC4;
const EDGE: u32 = 0xFFC9_BC98;
const INK: u32 = 0xFF2E_261A;
const FAINT: u32 = 0xFF7A_6C50;
const RED: u32 = 0xFF8A_2F22;
const RULE: u32 = 0xFFB9_AA84;
const CHOSEN: u32 = 0xFFD6_C79E;
const HOVERED: u32 = 0xFFDF_D3B2;
const COVER: u32 = 0xFF4A_4E34;
const DARK: u32 = 0xFF26_291B;

/// A bookmark at the left edge, and how far it stands out.
const MARK: f32 = 16.0;
const LINE: f32 = 10.0;
const ROW: f32 = 18.0;
/// The room between a page's edge and what is on it.
const MARGIN: f32 = 9.0;
/// How many pixels one step of the wheel moves the right page.
const STEP: f32 = 20.0;
const LONGEST: usize = 24;

/// What lies open. The chapter after the last is that of the recipes.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct View {
    chapter: usize,
    page: usize,
    /// Of the recipes.
    kind: Option<usize>,
    made: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Act {
    Chapter(usize),
    Page(usize),
    Kind(Option<usize>),
    Made(usize),
    /// Leaf to the recipe for something that is pictured.
    Find(usize),
    Search,
    Back,
}

#[derive(Default)]
struct State {
    opening: bool,
    closing: bool,
    open: bool,
    ticks: u32,
    turned: bool,
    view: View,
    /// Where `Back` leads.
    before: Vec<View>,
    search: String,
    typing: bool,
    /// The names of all that can be made, in lower case, from the first search on.
    names: Vec<String>,
    /// How far the left list, in rows, and the right page, in pixels, are scrolled, and how far they
    /// can be.
    list: (usize, usize),
    right: (f32, f32),
    /// Where the right page begins.
    middle: f32,
    spots: Vec<(Rect, Act)>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn ask_open() {
    state().opening = true;
}

pub fn ask_close() {
    state().closing = true;
}

pub fn is_open() -> bool {
    state().open
}

fn inside([x, y, w, h]: Rect, [mx, my]: [f32; 2]) -> bool {
    (x..x + w).contains(&mx) && (y..y + h).contains(&my)
}

impl State {
    fn turn(&mut self, to: View) {
        if to != self.view {
            self.turned = true;
            self.view = to;
            self.right.0 = 0.0;
        }
    }

    fn does(&mut self, act: Act) {
        let was = self.view;
        self.typing = act == Act::Search;
        match act {
            Act::Chapter(chapter) => {
                self.list.0 = 0;
                self.before.clear();
                self.search.clear();
                self.turn(View {
                    chapter,
                    ..View::default()
                });
            }
            Act::Page(page) => self.turn(View { page, ..was }),
            Act::Kind(kind) => {
                self.list.0 = 0;
                self.search.clear();
                self.turn(View {
                    kind,
                    made: None,
                    ..was
                });
            }
            Act::Made(n) => self.turn(View {
                made: Some(n),
                ..was
            }),
            Act::Find(n) => {
                self.search.clear();
                self.list.0 = 0;
                let kind = manual::book().and_then(|b| Some(b.made.get(n)?.kind));
                self.turn(View {
                    chapter: CHAPTERS.len(),
                    page: 0,
                    kind,
                    made: Some(n),
                });
                if self.view != was {
                    self.before.push(was);
                }
            }
            Act::Search => {}
            Act::Back => {
                if let Some(to) = self.before.pop() {
                    self.search.clear();
                    self.list.0 = 0;
                    self.turn(to);
                }
            }
        }
    }
}

pub fn click(mouse: [f32; 2], button: i32) {
    let mut st = state();
    if button != 0 {
        return;
    }
    let spot = st.spots.iter().find(|(r, _)| inside(*r, mouse));
    match spot.map(|(_, act)| *act) {
        Some(act) => st.does(act),
        None => st.typing = false,
    }
}

pub fn scroll(mouse: [f32; 2], by: f64) {
    let mut st = state();
    if mouse[0] < st.middle {
        let rows = if by > 0.0 { -1 } else { 1 };
        st.list.0 = st.list.0.saturating_add_signed(rows).min(st.list.1);
    } else {
        let to = st.right.0 - by.signum() as f32 * STEP;
        st.right.0 = to.clamp(0.0, st.right.1);
    }
}

/// Whether the key was for the book.
pub fn key(key: &str) -> bool {
    let mut st = state();
    if !st.open {
        return false;
    }
    let key = key.trim_start_matches("key.keyboard.");
    if st.typing {
        // Escape and the like still do what they do. A letter is typed, whatever else it does.
        match key {
            "backspace" => {
                st.search.pop();
                st.list.0 = 0;
            }
            "enter" | "keypad.enter" => st.typing = false,
            _ => return key.chars().count() == 1 || key == "space",
        }
        return true;
    }
    let (view, pages) = (st.view, CHAPTERS.get(st.view.chapter).map(|c| c.pages));
    match (key, pages) {
        ("backspace", _) => st.does(Act::Back),
        // Leafs through the pages, and on into the next chapter.
        ("right", Some(pages)) if view.page + 1 < pages.len() => st.does(Act::Page(view.page + 1)),
        ("right", Some(_)) => st.does(Act::Chapter(view.chapter + 1)),
        ("left", Some(_)) if view.page > 0 => st.does(Act::Page(view.page - 1)),
        ("left", _) if view.chapter > 0 => {
            st.does(Act::Chapter(view.chapter - 1));
            let last = CHAPTERS[st.view.chapter].pages.len() - 1;
            st.view.page = last;
        }
        _ => return false,
    }
    true
}

pub fn typed(c: char) {
    let mut st = state();
    if st.typing && !c.is_control() && st.search.chars().count() < LONGEST {
        st.search.push(c);
        st.list.0 = 0;
    }
}

/// Once a tick.
pub fn tick(host: &mut dyn ClientHost) {
    let (opening, closing, turned, open) = {
        let mut st = state();
        st.ticks = st.ticks.wrapping_add(1);
        (
            std::mem::take(&mut st.opening),
            std::mem::take(&mut st.closing),
            std::mem::take(&mut st.turned),
            st.open,
        )
    };
    let opened = opening && host.current_screen().is_none() && host.mod_screen_open(ID);
    if opened || (open && turned) {
        let leaf = SoundPlay::ui("minecraft:item.book.page_turn").with_volume(0.6);
        host.play_local_sound(&leaf, 0);
    }
    if opened {
        let mut st = state();
        st.open = true;
        st.typing = false;
        st.spots.clear();
        return;
    }
    if !open {
        return;
    }
    if closing {
        host.mod_screen_close(ID);
    }
    if host.mod_screen() != Some(ID) {
        state().open = false;
    }
}

/// What a page is drawn with.
struct Sheet<'a, 'b> {
    host: &'a dyn ClientHost,
    draw: &'b mut dyn DrawContext,
    mouse: [f32; 2],
    spots: Vec<(Rect, Act)>,
    hint: Option<String>,
    book: &'static Book,
    ticks: u32,
    /// Outside of this nothing is under the mouse.
    within: Rect,
}

impl Sheet<'_, '_> {
    fn words(&self, key: &str) -> String {
        self.host.translate(key).unwrap_or(key.to_owned())
    }

    fn own(&self, key: &str) -> String {
        self.words(&format!("screen.{ID}.manual_{key}"))
    }

    fn name(&self, item: ItemKey) -> String {
        self.host.hover_name(&ItemStack::of(item))
    }

    fn text(&mut self, text: &str, at: [f32; 2], colour: u32) {
        self.draw.text(text, at, colour, false);
    }

    /// Text that must fit: it is cut, with dots, when it does not.
    fn line(&mut self, text: &str, at: [f32; 2], width: f32, colour: u32) {
        let mut shown = text.to_owned();
        if self.draw.text_width(&shown) > width {
            while !shown.is_empty() && self.draw.text_width(&shown) + 6.0 > width {
                shown.pop();
            }
            shown = format!("{}...", shown.trim_end());
        }
        self.text(&shown, at, colour);
    }

    /// Text over as many lines as it takes. Returns the y below it.
    fn lines(&mut self, text: &str, [x, mut y]: [f32; 2], width: f32, colour: u32) -> f32 {
        let mut line = String::new();
        for word in text.split_whitespace() {
            let longer = format!("{line} {word}");
            let longer = longer.trim_start();
            if !line.is_empty() && self.draw.text_width(longer) > width {
                self.text(&line, [x, y], colour);
                y += LINE;
                line = word.to_owned();
            } else {
                line = longer.to_owned();
            }
        }
        self.text(&line, [x, y], colour);
        y + LINE
    }

    /// What a click does here. Returns whether the mouse is there.
    fn spot(&mut self, rect: Rect, act: Act, kind: FocusKind) -> bool {
        let [x, y, w, h] = rect;
        let [_, top, _, high] = self.within;
        let (y, end) = (y.max(top), (y + h).min(top + high));
        if end <= y {
            return false;
        }
        let rect = [x, y, w, end - y];
        self.spots.push((rect, act));
        self.draw.focus_target(rect, kind);
        let over = inside(rect, self.mouse);
        if over {
            self.draw.request_cursor(CursorShape::PointingHand);
        }
        over
    }

    /// A line of a list. Returns the colour of its words.
    fn row(&mut self, rect: Rect, act: Act, chosen: bool) -> u32 {
        let over = self.spot(rect, act, FocusKind::Row);
        if chosen || over {
            self.draw.fill(rect, if chosen { CHOSEN } else { HOVERED });
        }
        if chosen { RED } else { INK }
    }

    /// Something pictured, which leads to its recipe if it has one.
    fn picture(&mut self, items: &[ItemKey], at: [f32; 2], size: f32) {
        if items.is_empty() {
            return;
        }
        // Where any of a group will do, each is shown in turn.
        let item = items[(self.ticks / 20) as usize % items.len()];
        let rect = [at[0] - 1.0, at[1] - 1.0, size + 2.0, size + 2.0];
        let seen = inside(rect, self.mouse) && inside(self.within, self.mouse);
        if let Some(n) = self.book.recipe(item)
            && self.spot(rect, Act::Find(n), FocusKind::Row)
        {
            self.draw.fill(rect, CHOSEN);
        }
        self.draw.item_stack(&ItemStack::of(item), at, size);
        if seen {
            self.hint = Some(self.name(item));
        }
    }

    /// The text of a page, with the reader's own keys in it.
    fn told(&mut self, text: &str, [x, mut y]: [f32; 2], width: f32) -> f32 {
        let text = with_keys(text, |key| key_name(self.host, key));
        for line in text.lines() {
            let key = line.strip_prefix('[').and_then(|l| l.split_once("] "));
            if let Some((key, words)) = key {
                let key = key_name(self.host, key);
                let wide = self.draw.text_width(&key) + 7.0;
                self.draw.fill([x, y - 2.0, wide, 12.0], INK);
                self.draw
                    .fill([x + 1.0, y - 1.0, wide - 2.0, 9.0], 0xFFFB_F5E3);
                self.text(&key, [x + 4.0, y], INK);
                let left = (wide + 5.0).max(28.0);
                y = self.lines(words, [x + left, y], width - left, INK) + 5.0;
            } else if let Some((number, words)) = step(line) {
                self.text(&format!("{number}."), [x, y], RED);
                y = self.lines(words, [x + 12.0, y], width - 12.0, INK) + 4.0;
            } else {
                y = self.lines(line, [x, y], width, INK) + 4.0;
            }
        }
        y
    }

    /// A bar beside something long that shows where in it one is.
    fn bar(&mut self, [x, y, h]: [f32; 3], first: f32, seen: f32, all: f32) {
        if seen < all {
            self.draw.fill([x, y, 2.0, h], EDGE);
            let (from, long) = ((first / all * h).round(), (seen / all * h).round());
            self.draw.fill([x, y + from, 2.0, long], FAINT);
        }
    }
}

/// The number and the words of a line like `2. Do this.`
fn step(line: &str) -> Option<(&str, &str)> {
    let (number, words) = line.split_once(". ")?;
    number.parse::<u8>().is_ok().then_some((number, words))
}

/// Puts the names of the keys where a text has `{key}`.
fn with_keys(text: &str, name: impl Fn(&str) -> String) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('{') {
        let Some((key, end)) = after.split_once('}') else {
            break;
        };
        out.push_str(before);
        out.push_str(&name(key));
        rest = end;
    }
    out + rest
}

fn key_name(host: &dyn ClientHost, key: &str) -> String {
    match key {
        "attack" => hud::key_label(host, "key.attack", "Left Button"),
        "use" => hud::key_label(host, "key.use", "Right Button"),
        "sneak" | "sprint" | "jump" => hud::key_label(host, &format!("key.{key}"), key),
        _ => hud::own_key(host, key, key),
    }
}

pub fn draw(host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
    let Some(book) = manual::book() else { return };
    // Copied out, as nothing of the game may be called while the state is locked.
    let (view, search, typing, scrolled, ticks, back, needs_names) = {
        let st = state();
        let scrolled = (st.list.0, st.right.0);
        let needs = !st.search.is_empty() && st.names.is_empty();
        let back = !st.before.is_empty();
        let search = st.search.clone();
        (st.view, search, st.typing, scrolled, st.ticks, back, needs)
    };
    let mut on = Sheet {
        host,
        mouse: event.screen.mouse,
        draw: &mut *event.draw,
        spots: Vec::new(),
        hint: None,
        book,
        ticks,
        within: [0.0, 0.0, f32::MAX, f32::MAX],
    };
    if needs_names {
        let all = book.made.iter().map(|m| on.name(m.item).to_lowercase());
        let all: Vec<_> = all.collect();
        state().names = all;
    }
    let size = on.draw.size();
    let marks = CHAPTERS.len() + 1;
    let w = (size[0] - MARK - 14.0).clamp(290.0, 372.0);
    let h = (size[1] - 16.0).clamp(marks as f32 * MARK, 228.0);
    let x = ((size[0] - w + MARK) / 2.0).floor();
    let y = ((size[1] - h) / 2.0).floor();
    let left = (w * 0.44).floor();
    on.draw
        .fill_gradient([0.0, 0.0, size[0], size[1]], 0x9010_100C, 0xC008_0806);
    bookmarks(&mut on, view, [x, y, h]);
    // The cover, the leaves below, both pages and the fold.
    on.draw.fill([x - 4.0, y - 4.0, w + 8.0, h + 8.0], DARK);
    on.draw.fill([x - 3.0, y - 3.0, w + 6.0, h + 6.0], COVER);
    on.draw.fill([x - 1.0, y - 1.0, w + 2.0, h + 2.0], EDGE);
    on.draw.fill([x, y, w, h], PAPER);
    for (n, shade) in [0x3000_0000, 0x1C00_0000, 0x0C00_0000]
        .into_iter()
        .enumerate()
    {
        let n = n as f32;
        on.draw.fill([x + left - 1.0 - n, y, 1.0, h], shade);
        on.draw.fill([x + left + n, y, 1.0, h], shade);
    }
    let page = [
        x + MARGIN,
        y + MARGIN,
        left - MARGIN * 2.0,
        h - MARGIN * 2.0,
    ];
    let recipes = view.chapter >= CHAPTERS.len();
    let scrolls = if recipes {
        index(&mut on, view, &search, typing, scrolled.0, page)
    } else {
        contents(&mut on, view, page);
        0
    };
    let right_x = x + left + MARGIN + 2.0;
    let foot = if back { 13.0 } else { 0.0 };
    let right = [
        right_x,
        y + MARGIN,
        x + w - MARGIN - right_x,
        h - MARGIN * 2.0 - foot,
    ];
    if back {
        let words = format!("< {}", on.own("back"));
        let wide = on.draw.text_width(&words);
        let at = [right_x, y + h - MARGIN - 8.0];
        let rect = [at[0] - 2.0, at[1] - 2.0, wide + 4.0, 12.0];
        let over = on.spot(rect, Act::Back, FocusKind::Row);
        on.text(&words, at, if over { RED } else { FAINT });
    }
    let clipped = on.draw.push_clip(right).is_ok();
    on.within = right;
    let start = right[1] - scrolled.1;
    let end = if recipes {
        recipe(&mut on, view, [right[0], start, right[2] - 5.0])
    } else {
        told(&mut on, view, [right[0], start, right[2] - 5.0])
    };
    if clipped {
        let _ = on.draw.pop_clip();
    }
    let long = end - start;
    let most = (long - right[3]).max(0.0);
    on.bar(
        [x + w - 6.0, right[1], right[3]],
        scrolled.1,
        right[3],
        long,
    );
    if let Some(hint) = on.hint.take() {
        let _ = on.draw.gui_tooltip(&[Text::literal(hint)], on.mouse);
    }
    let spots = on.spots;
    let mut st = state();
    st.spots = spots;
    st.middle = x + left;
    st.list.1 = scrolls;
    st.list.0 = st.list.0.min(scrolls);
    st.right.1 = most;
    st.right.0 = st.right.0.min(most);
}

fn bookmarks(on: &mut Sheet<'_, '_>, view: View, [x, y, h]: [f32; 3]) {
    let marks = CHAPTERS.len() + 1;
    let high = (h / marks as f32).min(MARK + 2.0).floor();
    for n in 0..marks {
        let chosen = n == view.chapter.min(CHAPTERS.len());
        let out = if chosen { MARK + 5.0 } else { MARK + 1.0 };
        let rect = [x - 3.0 - out, y + n as f32 * high, out, high - 1.0];
        let over = on.spot(rect, Act::Chapter(n), FocusKind::Tab { selected: chosen });
        let colour = match (chosen, over) {
            (true, _) => PAPER,
            (_, true) => CHOSEN,
            _ => EDGE,
        };
        on.draw.fill(rect, DARK);
        on.draw.fill(
            [rect[0] + 1.0, rect[1] + 1.0, out - 1.0, high - 3.0],
            colour,
        );
        let icon = on.book.chapters.get(n).map_or(on.book.table, |c| c.icon);
        let icon = ItemStack::of(icon);
        let size = high - 4.0;
        on.draw
            .item_stack(&icon, [rect[0] + 2.0, rect[1] + 1.5], size);
        if over {
            on.hint = Some(title(on, n));
        }
    }
}

fn title(on: &Sheet<'_, '_>, chapter: usize) -> String {
    match CHAPTERS.get(chapter) {
        Some(c) => on.words(&format!("manual.{ID}.{}", c.id)),
        None => on.own("recipes"),
    }
}

/// The name at the top of a page, with a line under it. Returns the y below.
fn heading(on: &mut Sheet<'_, '_>, words: &str, [x, y]: [f32; 2], width: f32) -> f32 {
    let end = on.lines(words, [x, y], width, RED);
    on.draw.fill([x, end + 1.0, width, 1.0], RULE);
    end + 7.0
}

/// The left page of a chapter: the names of its pages.
fn contents(on: &mut Sheet<'_, '_>, view: View, [x, y, w, _]: Rect) {
    let Some(chapter) = CHAPTERS.get(view.chapter) else {
        return;
    };
    let words = title(on, view.chapter);
    let mut y = heading(on, &words, [x, y], w);
    for (n, page) in chapter.pages.iter().enumerate() {
        let rect = [x - 3.0, y, w + 6.0, ROW - 2.0];
        let colour = on.row(rect, Act::Page(n), n == view.page);
        let words = on.words(&format!("manual.{ID}.{}.{}", chapter.id, page.id));
        on.line(&words, [x + 2.0, y + 4.0], w - 4.0, colour);
        y += ROW;
    }
}

/// The right page of a chapter.
fn told(on: &mut Sheet<'_, '_>, view: View, [x, y, w]: [f32; 3]) -> f32 {
    let Some(chapter) = CHAPTERS.get(view.chapter) else {
        return y;
    };
    let Some(page) = chapter.pages.get(view.page) else {
        return y;
    };
    let key = format!("manual.{ID}.{}.{}", chapter.id, page.id);
    let words = on.words(&key);
    let mut y = heading(on, &words, [x, y], w);
    let book = on.book;
    let items = &book.chapters[view.chapter].pages[view.page];
    if !items.is_empty() {
        for (n, item) in items.iter().enumerate() {
            on.picture(&[*item], [x + 1.0 + n as f32 * 20.0, y], 16.0);
        }
        y += 23.0;
    }
    let text = on.words(&format!("{key}.text"));
    on.told(&text, [x, y + 1.0], w)
}

/// The left page of the recipes: their kinds, or what is of one kind or has the name searched for.
/// Returns how far it can be scrolled.
fn index(
    on: &mut Sheet<'_, '_>,
    view: View,
    search: &str,
    typing: bool,
    scrolled: usize,
    [x, top, w, h]: Rect,
) -> usize {
    let field = [x - 2.0, top - 1.0, w + 4.0, 13.0];
    on.spot(field, Act::Search, FocusKind::Row);
    on.draw.fill(field, if typing { RED } else { FAINT });
    on.draw.fill(
        [field[0] + 1.0, field[1] + 1.0, field[2] - 2.0, 11.0],
        0xFFFB_F5E3,
    );
    if search.is_empty() && !typing {
        let words = on.own("search");
        on.text(&words, [x + 2.0, top + 2.0], FAINT);
    } else {
        let mark = if typing && on.ticks / 6 % 2 == 0 {
            "_"
        } else {
            ""
        };
        on.line(
            &format!("{search}{mark}"),
            [x + 2.0, top + 2.0],
            w - 4.0,
            INK,
        );
    }
    let mut y = top + 18.0;
    let shown: Vec<usize> = match (search.is_empty(), view.kind) {
        (true, None) => {
            kinds(on, [x, y, w, top + h - y]);
            return 0;
        }
        (true, Some(kind)) => {
            let words = kind_name(on, kind);
            let rect = [x - 3.0, y, w + 6.0, 13.0];
            let over = on.spot(rect, Act::Kind(None), FocusKind::Row);
            let colour = if over { INK } else { RED };
            on.line(&format!("< {words}"), [x, y + 2.0], w, colour);
            on.draw.fill([x, y + 13.0, w, 1.0], RULE);
            y += 17.0;
            let made = on.book.made.iter().enumerate();
            made.filter(|(_, m)| m.kind == kind)
                .map(|(n, _)| n)
                .collect()
        }
        (false, _) => found(&state().names, search),
    };
    if shown.is_empty() {
        let words = on.own("none");
        on.lines(&words, [x, y], w, FAINT);
        return 0;
    }
    let fit = ((top + h - y) / ROW) as usize;
    let most = shown.len().saturating_sub(fit);
    let first = scrolled.min(most);
    let wide = if most > 0 { w } else { w + 3.0 };
    for n in shown.iter().skip(first).take(fit) {
        let item = on.book.made[*n].item;
        let colour = on.row(
            [x - 3.0, y, wide, ROW - 1.0],
            Act::Made(*n),
            view.made == Some(*n),
        );
        on.draw
            .item_stack(&ItemStack::of(item), [x - 1.0, y + 0.5], 16.0);
        let name = on.name(item);
        on.line(&name, [x + 18.0, y + 5.0], wide - 23.0, colour);
        y += ROW;
    }
    let high = fit as f32 * ROW;
    on.bar(
        [x + w + 1.0, y - high.min(shown.len() as f32 * ROW), high],
        first as f32,
        fit as f32,
        shown.len() as f32,
    );
    most
}

/// Whatever has all the words of `search` in its name.
fn found(names: &[String], search: &str) -> Vec<usize> {
    let search = search.to_lowercase();
    let has = |name: &&String| search.split_whitespace().all(|w| name.contains(w));
    let named = names.iter().enumerate();
    named.filter(|(_, n)| has(n)).map(|(n, _)| n).collect()
}

fn kind_name(on: &Sheet<'_, '_>, kind: usize) -> String {
    let (_, words, id) = manual::kinds().nth(kind).unwrap_or_default();
    on.words(&format!("{words}.{ID}.{id}"))
}

/// All kinds of recipes, each with the first thing of its kind.
fn kinds(on: &mut Sheet<'_, '_>, [x, y, w, h]: Rect) {
    let book = on.book;
    let first = |kind: usize| book.made.iter().find(|m| m.kind == kind);
    let all: Vec<_> = manual::kinds()
        .filter_map(|(n, _, _)| Some((n, first(n)?.item)))
        .collect();
    let high = (h / all.len() as f32).min(ROW).floor();
    for (row, (kind, item)) in all.into_iter().enumerate() {
        let y = y + row as f32 * high;
        let rect = [x - 3.0, y, w + 6.0, high];
        let colour = on.row(rect, Act::Kind(Some(kind)), false);
        let size = (high - 1.0).min(16.0);
        on.draw.item_stack(&ItemStack::of(item), [x, y], size);
        let words = kind_name(on, kind);
        let at = [x + 19.0, y + ((high - 8.0) / 2.0).round()];
        on.line(&words, at, w - 19.0, colour);
    }
}

/// The right page of the recipes: what the picked thing is, does and takes.
fn recipe(on: &mut Sheet<'_, '_>, view: View, [x, y, w]: [f32; 3]) -> f32 {
    let book = on.book;
    let Some(made) = view.made.and_then(|n| book.made.get(n)) else {
        let words = on.own("recipes");
        let y = heading(on, &words, [x, y], w);
        let words = on.own("pick");
        return on.lines(&words, [x, y], w, INK);
    };
    let name = on.name(made.item);
    let name = if made.count > 1 {
        format!("{name} x{}", made.count)
    } else {
        name
    };
    let mut y = heading(on, &name, [x, y], w);
    let stack = ItemStack::of(made.item);
    let by_hand = made.kind < PARTS.len();
    let place = on.own(if by_hand { "by_hand" } else { "station" });
    match &made.way {
        Way::Grid(cells) => {
            for (n, cell) in cells.iter().enumerate() {
                let at = [x + (n % 3) as f32 * 19.0, y + (n / 3) as f32 * 19.0];
                on.draw.fill([at[0], at[1], 18.0, 18.0], RULE);
                on.draw.fill([at[0] + 1.0, at[1] + 1.0, 17.0, 17.0], EDGE);
                on.picture(cell, [at[0] + 1.0, at[1] + 1.0], 16.0);
            }
            on.text("=", [x + 64.0, y + 25.0], INK);
            on.draw.item_stack(&stack, [x + 76.0, y + 12.0], 32.0);
            y = on.lines(&place, [x, y + 62.0], w, FAINT) + 4.0;
        }
        Way::Station(cost) => {
            on.draw.item_stack(&stack, [x + w - 34.0, y], 32.0);
            let below = y + 30.0;
            y = on.lines(&place, [x, y], w - 38.0, FAINT) + 3.0;
            for (items, count, group) in cost {
                on.picture(items, [x + 1.0, y], 16.0);
                let name = match group {
                    Some(group) => on.words(&format!("screen.{ID}.any_{group}")),
                    None => on.name(items[0]),
                };
                let count = format!("{count} x ");
                let wide = on.draw.text_width(&count);
                on.text(&count, [x + 22.0, y + 4.0], RED);
                // Clear of the picture on the right
                let taken = if y < below { 36.0 } else { 0.0 };
                let room = w - 22.0 - wide - taken;
                on.line(&name, [x + 22.0 + wide, y + 4.0], room, INK);
                y += 18.0;
            }
            y += 3.0;
        }
    }
    if let Some(gun) = items::gun(&stack) {
        let g = gun.base;
        let one = |v: f64| ((v * 10.0).round() / 10.0).to_string();
        for (key, value) in [
            ("damage", one(g.damage * f64::from(g.pellets))),
            ("range", one(g.falloff_start)),
            ("magazine", g.magazine.to_string()),
        ] {
            let words = on.words(&format!("stat.{ID}.{key}"));
            on.text(&words, [x, y], FAINT);
            let wide = on.draw.text_width(&value);
            on.text(&value, [x + w - wide, y], INK);
            y += LINE;
        }
        y += 3.0;
        let ammo = book.made.iter().find(|m| m.path == Some(g.ammo));
        if let Some(ammo) = ammo {
            let words = on.own("takes");
            on.text(&words, [x, y + 4.0], FAINT);
            let at = x + on.draw.text_width(&words) + 6.0;
            on.picture(&[ammo.item], [at, y], 16.0);
            let name = on.name(ammo.item);
            on.line(&name, [at + 20.0, y + 4.0], x + w - at - 20.0, INK);
            y += 21.0;
        }
    }
    let key = made.path.map(|p| format!("tooltip.{ID}.{p}"));
    if let Some(note) = key.and_then(|k| on.host.translate(&k)) {
        on.draw.fill([x, y, w, 1.0], RULE);
        y = on.lines(&note, [x, y + 5.0], w, INK);
    }
    y + 2.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_names_the_readers_keys() {
        let name = |key: &str| key.to_uppercase();
        assert_eq!(
            with_keys("Press {gear}, or {map}.", name),
            "Press GEAR, or MAP."
        );
        assert_eq!(with_keys("None {here", name), "None {here");
    }

    #[test]
    fn only_a_line_that_begins_with_its_number_is_a_step() {
        assert_eq!(step("2. Use it."), Some(("2", "Use it.")));
        assert_eq!(step("3 saltpetre make 2. With sulfur 4."), None);
    }

    #[test]
    fn a_search_finds_all_its_words_in_any_order() {
        let names = ["lee-enfield", "lee-enfield no. 4", "sandbags"].map(String::from);
        assert_eq!(found(&names, "No. LEE"), [1]);
        assert_eq!(found(&names, "sand "), [2]);
        assert!(found(&names, "tank").is_empty());
    }

    #[test]
    fn back_returns_to_where_a_picture_was_clicked() {
        let mut st = State::default();
        st.does(Act::Chapter(2));
        st.does(Act::Page(1));
        let was = st.view;
        st.does(Act::Find(0));
        assert_eq!((st.view.chapter, st.view.made), (CHAPTERS.len(), Some(0)));
        st.does(Act::Back);
        assert_eq!(st.view, was);
    }
}
