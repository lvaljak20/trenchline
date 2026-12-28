//! The station's page where a uniform is put together: a cut and a colour for each slot, a flag for
//! the sleeves, and a figure that wears it.

use std::collections::HashMap;

use mod_api::item::item_stack::ItemStack;
use mod_api::{
    ClientHost, Compound, FocusKind, GuiEntity, GuiEntityLook, GuiEntityView, ItemKey, Tag, Text,
};

use super::bench::{
    Act, BRASS, CHOSEN, ENOUGH, FAINT, FRAME, HOVERED, Page, Rect, SHORT, TEXT, TITLE, inside,
};
use super::{flags as pictures, worn};
use crate::cuts::{COLOURS, READY};
use crate::designs;
use crate::engine::sewing::{HORSE, Order, SLOTS};
use crate::flags::{self, Saved};
use crate::uniform::{self, RAISED};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pick {
    /// The next outfit to start from, or the one before.
    Ready(isize),
    Slot(usize),
    Cut(usize, isize),
    Colour(u8),
    Badge(isize),
}

#[derive(Clone)]
pub struct Tailor {
    pub order: Order,
    slot: usize,
    ready: usize,
    /// 0 is none; then the flags that are carried, then the ready designs.
    badge: usize,
    carried: Vec<(String, Saved)>,
}

impl Default for Tailor {
    fn default() -> Self {
        Self {
            order: Order::of(&READY[0]),
            slot: 1,
            ready: 0,
            badge: 0,
            carried: Vec::new(),
        }
    }
}

fn round(place: usize, by: isize, all: usize) -> usize {
    (place as isize + by).rem_euclid(all.max(1) as isize) as usize
}

impl Tailor {
    pub fn pick(&mut self, pick: Pick) {
        match pick {
            Pick::Ready(by) => {
                self.ready = round(self.ready, by, READY.len());
                let horse = (self.order.cuts[HORSE], self.order.colours[HORSE]);
                self.order = Order::of(&READY[self.ready]);
                (self.order.cuts[HORSE], self.order.colours[HORSE]) = horse;
            }
            Pick::Slot(slot) => self.slot = slot,
            Pick::Cut(slot, by) => {
                self.slot = slot;
                self.order.turn(slot, by);
            }
            Pick::Colour(n) => self.order.colours[self.slot] = n,
            Pick::Badge(by) => {
                let all = 1 + self.carried.len() + designs::READY.len();
                self.badge = round(self.badge, by, all);
            }
        }
    }

    /// The flags that the player carries can go on the sleeves too.
    pub fn look(&mut self, host: &dyn ClientHost, stacks: &[ItemStack]) {
        let chosen = self.badge().map(|(_, saved)| saved);
        self.carried.clear();
        for stack in stacks.iter().filter(|s| flags::is_flag(s)) {
            let saved = flags::on_item(stack);
            if self.carried.iter().all(|(_, s)| *s != saved) {
                self.carried.push((host.hover_name(stack), saved));
            }
        }
        // What was chosen stays, wherever it is in the list now.
        let all = 1 + self.carried.len() + designs::READY.len();
        self.badge = chosen
            .and_then(|c| (1..all).find(|n| self.badge_at(*n).is_some_and(|(_, s)| s == c)))
            .unwrap_or(0);
    }

    /// Its name, or a ready design's id, and the picture.
    fn badge_at(&self, n: usize) -> Option<(Result<&str, &str>, Saved)> {
        let n = n.checked_sub(1)?;
        if let Some((name, saved)) = self.carried.get(n) {
            return Some((Ok(name), saved.clone()));
        }
        let ready = designs::READY.get(n - self.carried.len())?;
        Some((Err(ready.id), Saved::of(&ready.design())))
    }

    pub fn badge(&self) -> Option<(Result<&str, &str>, Saved)> {
        self.badge_at(self.badge)
    }
}

/// The figure's clothes as the game saves them.
fn figure(host: &dyn ClientHost, stacks: &[Option<ItemStack>]) -> Compound {
    let mut worn = Compound::default();
    for (slot, stack) in ["head", "chest", "legs", "feet"].into_iter().zip(stacks) {
        let saved = stack.as_ref().and_then(|s| s.to_saved_nbt(host));
        if let Some(saved) = saved {
            worn.insert(slot.into(), Tag::Compound(saved));
        }
    }
    Compound::from([
        ("equipment".into(), Tag::Compound(worn)),
        ("immovable".into(), Tag::Byte(1)),
        ("hide_description".into(), Tag::Byte(1)),
    ])
}

const LINE: f32 = 16.0;
const SWATCH: f32 = 10.0;
const ACROSS: usize = 12;
const FIGURE: f32 = 64.0;

/// A line with an arrow at each end.
fn arrows(page: &mut Page<'_, '_>, [x, y, w, h]: Rect, pick: impl Fn(isize) -> Pick) {
    for (at, sign, by) in [(x, "<", -1), (x + w - 11.0, ">", 1)] {
        let rect = [at, y, 11.0, h];
        let hovered = inside(rect, page.mouse);
        page.ground(rect, Act::Tailor(pick(by)), false, FocusKind::Row);
        let colour = if hovered { TEXT } else { BRASS };
        page.draw
            .text(sign, [at + 3.0, y + (h - 8.0) / 2.0], colour, false);
    }
}

/// Draws the page in `region`.
pub fn draw(
    page: &mut Page<'_, '_>,
    tailor: &Tailor,
    carried: &HashMap<ItemKey, u32>,
    creative: bool,
    [x, y, w, h]: Rect,
) {
    let Some(keys) = uniform::keys() else { return };
    let badge = tailor.badge();
    let picture = badge.as_ref().map(|(_, saved)| saved.clone());
    let order = &tailor.order;
    let stacks: [Option<ItemStack>; SLOTS] =
        std::array::from_fn(|slot| uniform::piece(page.host, order, slot, picture.as_ref()));

    // The figure, which looks at the mouse
    let well = [x, y, FIGURE, h];
    page.well(well);
    let raised: [Option<&ItemStack>; 3] = std::array::from_fn(|i| stacks[i + 1].as_ref());
    debug_assert!(raised.len() == RAISED.len());
    worn::preview(worn::Outfit::of(raised), stacks[0].as_ref());
    let entity = GuiEntity::with_data("minecraft:mannequin", figure(page.host, &stacks[..4]));
    let view = GuiEntityView::new(
        [x, y, x + FIGURE, y + h],
        52.0,
        0.0625,
        GuiEntityLook::At(page.mouse),
    );
    let _ = page.draw.entity(&entity, view);

    let (x, w) = (x + FIGURE + 8.0, w - FIGURE - 8.0);
    let mut y = y - 1.0;
    let head = [x, y, w, 13.0];
    page.draw.fill(head, FRAME);
    arrows(page, head, Pick::Ready);
    let name = page.words_of("outfit", READY[tailor.ready].id);
    let long = page.draw.text_width(&name).min(w - 26.0);
    page.line(
        &name,
        [x + (w - long) / 2.0, y + 3.0],
        w - 24.0,
        if *order == Order::of(&READY[tailor.ready]) {
            TITLE
        } else {
            FAINT
        },
    );
    y += 16.0;

    for (slot, stack) in stacks.iter().enumerate() {
        let row = [x, y, w, LINE];
        let chosen = slot == tailor.slot;
        // The arrows lie over the line, and what is said first is what a click finds.
        arrows(page, row, |by| Pick::Cut(slot, by));
        let middle = [x + 12.0, y, w - 24.0, LINE - 1.0];
        let hovered = inside(middle, page.mouse);
        if chosen || hovered {
            page.draw
                .fill(middle, if chosen { CHOSEN } else { HOVERED });
        }
        page.spot(middle, Act::Tailor(Pick::Slot(slot)));
        match stack {
            Some(stack) => {
                page.draw.item_stack(stack, [x + 13.0, y - 0.5], 16.0);
                let name = page.name(stack.item());
                let swatch = if order.colour(slot).is_some() {
                    11.0
                } else {
                    0.0
                };
                page.line(&name, [x + 31.0, y + 4.0], w - 45.0 - swatch, TEXT);
                if let Some(colour) = order.colour(slot) {
                    let at = [x + w - 23.0, y + 4.0, 8.0, 8.0];
                    page.draw.fill(at, 0xFF00_0000 | colour.rgb);
                }
                if hovered {
                    let id = order.cut(slot).map_or("", |c| c.id);
                    let words = [name, page.words_of("tooltip", id)].map(Text::literal);
                    page.hint = Some(words.to_vec());
                }
            }
            None => {
                let words = page.words_of(
                    "screen",
                    ["no_hat", "no_jacket", "no_trousers", "no_boots", "no_horse"][slot],
                );
                page.line(&words, [x + 31.0, y + 4.0], w - 45.0, FAINT);
            }
        }
        y += LINE;
    }

    // The colours: the cloths of the time first, then the dyes
    y += 2.0;
    let wide = (w / ACROSS as f32).min(14.0).floor();
    let can_dye = order.colour(tailor.slot).is_some();
    for (n, colour) in COLOURS.iter().enumerate() {
        let at = [
            x + (n % ACROSS) as f32 * wide,
            y + (n / ACROSS) as f32 * SWATCH,
            wide - 1.0,
            SWATCH - 1.0,
        ];
        let rgb = if can_dye { colour.rgb } else { dim(colour.rgb) };
        let mine = can_dye && usize::from(order.colours[tailor.slot]) == n;
        if mine || inside(at, page.mouse) {
            let [ax, ay, aw, ah] = at;
            let edge = if mine { 0xFFFF_FFFF } else { BRASS };
            page.draw
                .fill([ax - 1.0, ay - 1.0, aw + 2.0, ah + 2.0], edge);
        }
        page.draw.fill(at, 0xFF00_0000 | rgb);
        if can_dye {
            page.spot(at, Act::Tailor(Pick::Colour(n as u8)));
        }
        if inside(at, page.mouse) {
            let mut words = vec![Text::literal(page.words_of("colour", colour.id))];
            let key = match (can_dye, colour.dye) {
                (false, _) => "not_dyed",
                (true, Some(_)) => "takes_dye",
                (true, None) => "free_cloth",
            };
            words.push(Text::literal(page.words_of("screen", key)));
            page.hint = Some(words);
        }
    }
    y += SWATCH * 2.0 + 2.0;

    let row = [x, y, w, 13.0];
    arrows(page, row, Pick::Badge);
    let (words, colour) = match &badge {
        Some((Ok(name), _)) => ((*name).to_owned(), TEXT),
        Some((Err(id), _)) => (page.words_of("design", id), TEXT),
        None => (page.words_of("screen", "no_badge"), FAINT),
    };
    if let Some(texture) = picture.as_ref().and_then(pictures::picture) {
        let tall = picture.as_ref().is_some_and(|p| p.upright);
        let size = if tall { [6.0, 12.0] } else { [16.0, 8.0] };
        let src = if tall { [40.0, 80.0] } else { [80.0, 40.0] };
        let at = [x + 21.0 - size[0] / 2.0, y + 6.5 - size[1] / 2.0];
        page.draw.sprite(
            &texture,
            [0.0, 0.0, src[0], src[1]],
            [at[0], at[1], size[0], size[1]],
            None,
        );
    }
    page.line(&words, [x + 31.0, y + 3.0], w - 45.0, colour);
    if inside(row, page.mouse) {
        let words = ["badge", "badge_hint"].map(|k| Text::literal(page.words_of("screen", k)));
        page.hint = Some(words.to_vec());
    }
    y += 15.0;

    // What it costs
    let bill = order.bill();
    let goods = keys.goods.iter().zip(bill.goods).filter(|(_, n)| *n > 0);
    let mut costs: Vec<(Vec<ItemKey>, u32)> = goods.map(|(i, n)| (i.clone(), n)).collect();
    for (dye, n) in bill.dyes {
        let item = keys.dyes.iter().find(|(id, _)| *id == dye);
        costs.extend(item.map(|(_, item)| (vec![*item], n)));
    }
    let mut can = !order.is_empty();
    let step = (w / costs.len().max(5) as f32).min(24.0);
    for (i, (items, n)) in costs.iter().enumerate() {
        let have: u32 = items.iter().filter_map(|i| carried.get(i)).sum();
        let enough = creative || have >= *n;
        can &= enough;
        let at = [x + i as f32 * step, y];
        page.draw.item_stack(&ItemStack::of(items[0]), at, 16.0);
        let count = n.to_string();
        let left = at[0] + 17.0 - page.draw.text_width(&count);
        let colour = if enough { ENOUGH } else { SHORT };
        page.draw.text(&count, [left, y + 9.0], colour, true);
        if inside([at[0], y, 16.0, 16.0], page.mouse) {
            let name = if items.len() > 1 {
                page.words_of("screen", "any_wool")
            } else {
                page.name(items[0])
            };
            page.hint = Some(vec![Text::literal(format!("{name}: {have}/{n}"))]);
        }
    }
    page.button([x, y + 18.0, w, 18.0], "sew", Act::Sew, can);
}

fn dim(rgb: u32) -> u32 {
    let part = |shift: u32| ((rgb >> shift & 0xFF) / 4 + 24) << shift;
    part(16) | part(8) | part(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_fits_the_least_window() {
        // Outfit, slots, colours, badge, cost and button, in the 181 pixels of the panel.
        let high = 16.0 + LINE * SLOTS as f32 + 2.0 + SWATCH * 2.0 + 2.0 + 15.0 + 18.0 + 18.0;
        assert!(high <= 181.0, "{high}");
        assert!(COLOURS.len() <= ACROSS * 2);
    }

    #[test]
    fn a_new_outfit_leaves_the_horse_alone() {
        let mut t = Tailor::default();
        t.pick(Pick::Cut(HORSE, 1));
        t.pick(Pick::Colour(3));
        t.pick(Pick::Ready(1));
        assert_eq!((t.order.cuts[HORSE], t.order.colours[HORSE]), (1, 3));
        assert_eq!(t.order.cuts[..4], READY[1].cuts[..4]);
        t.pick(Pick::Ready(-1));
        assert_eq!(t.ready, 0);
    }

    #[test]
    fn every_design_can_be_a_badge() {
        let mut t = Tailor::default();
        for _ in designs::READY {
            t.pick(Pick::Badge(1));
            let (_, saved) = t.badge().unwrap();
            assert!(saved.read().is_some());
        }
        t.pick(Pick::Badge(1));
        assert!(t.badge().is_none());
    }
}
