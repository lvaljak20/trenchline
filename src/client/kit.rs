//! What a player sees of the gear: its window, the button in the inventory, the view through
//! binoculars and a periscope, and the parachute overhead.

use std::sync::{LazyLock, Mutex, MutexGuard};

use mod_api::item::item_stack::ItemStack;
use mod_api::{
    BlockEntityDrawContext, CameraPoseEvent, ClientHost, ClipBlock, ClipFluid, DrawContext, Hand,
    Holder, KeyRegistration, LivingRef, MenuScreenClickEvent, MenuScreenDrawEvent,
    MenuScreenTooltipEvent, PartOverride, PartPose, Registrar, Screen, ScreenRenderPostEvent,
    ScreenView, ScreenWidget, ScreenWidgetsEvent, SoundPlay, Text,
};

use super::worn;
use crate::kit::{self, SLOTS};
use crate::net::{Chute, GearClick, MarkIt, OpenGear};
use crate::{ID, net};

const GEAR_KEY: &str = "gear";
const BUTTON: &str = "gear";

/// Where the slots are in the gear window.
const PLACES: [[f32; 2]; 8] = [
    [26.0, 22.0],
    [26.0, 46.0],
    [50.0, 22.0],
    [50.0, 46.0],
    [98.0, 22.0],
    [98.0, 46.0],
    [122.0, 46.0],
    [146.0, 46.0],
];
/// The button that opens the backpack: left, top, width, height.
const OPEN: [f32; 4] = [122.0, 22.0, 42.0, 16.0];

/// The faint text on a window, and what lies under the mouse.
const FAINT: u32 = 0xFF40_4040;
const WHITE: u32 = 0xFFFF_FFFF;

/// How long the eye takes to settle behind the glass, in seconds.
const RAISE: f64 = 0.18;
/// From here on the glass is before the eye.
const SETTLED: f64 = 0.85;
/// The eye goes up this far with a periscope, in blocks.
const TALL: f64 = 1.1;
/// How fast one must fall before a jump opens the parachute, in blocks a tick.
const FALLS: f64 = -0.35;
/// Blocks a tick under the canopy, and what each tick leaves of a faster fall.
const SINKS: f64 = 0.28;
const BRAKES: f64 = 0.85;
/// The game draws the canopy this many times as large as its model (tools/models/kit.py).
pub const CANOPY: f32 = 2.5;
/// From the eyes to the shoulders, where the lines begin, in texels.
const SHOULDERS: f32 = 5.0;

#[derive(Clone, Copy, PartialEq)]
enum Glass {
    Binoculars,
    Periscope,
}

impl Glass {
    fn zoom(self) -> f64 {
        match self {
            Self::Binoculars => 8.0,
            Self::Periscope => 2.5,
        }
    }

    fn of(stack: &ItemStack) -> Option<Self> {
        match kit::name(stack)? {
            "binoculars" => Some(Self::Binoculars),
            "trench_periscope" => Some(Self::Periscope),
            _ => None,
        }
    }
}

#[derive(Default)]
struct State {
    clock: u64,
    /// What is at hand to look through, and whether the player does.
    glass: Option<Glass>,
    looks: bool,
    aim: f64,
    /// By slot, what this player wears.
    worn: Vec<String>,
    floats: bool,
    jumped: bool,
    sneaked: bool,
    /// Whether the column of slots is shown beside the inventory.
    column: bool,
    /// A click on it, for the server.
    clicked: Vec<GearClick>,
    /// The mouse was pressed over the column: letting go is ours too, or what it carries is
    /// thrown away as outside the window.
    held: bool,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn register(r: &mut dyn Registrar) {
    r.register_key_mapping(
        KeyRegistration::new(GEAR_KEY, "key.keyboard.h").label("key.trenchline.gear"),
    );
}

fn down(host: &dyn ClientHost, key: &str) -> bool {
    matches!(host.mapping(key), Ok(Some(m)) if m.down)
}

fn glass(host: &dyn ClientHost) -> Option<Glass> {
    let me = LivingRef::new(host.local_player()?.entity());
    let hands = [Hand::Main, Hand::Off].into_iter();
    // A gun in the first hand is aimed instead.
    if super::holds_gun() || super::throw::holds() || super::guns::manned() {
        return None;
    }
    hands
        .filter_map(|hand| me.hand_item(host, hand))
        .find_map(|stack| Glass::of(&stack))
}

/// Once a tick.
pub fn tick(host: &mut dyn ClientHost) {
    let clicked = std::mem::take(&mut state().clicked);
    let mut pressed = false;
    while host.consume_click(ID, GEAR_KEY) {
        pressed = true;
    }
    let Some(player) = host.local_player() else {
        *state() = State::default();
        return;
    };
    let me = player.entity();
    let who = Holder::Player(player.uuid());
    let (worn, floats) = (kit::worn(host, who), kit::floats(host, who));
    let free = host.current_screen().is_none();
    let glass = glass(host);
    let looks = free && glass.is_some() && down(host, "key.use");
    let (jump, sneak) = (down(host, "key.jump"), down(host, "key.sneak"));
    // The server knows whether they stand on something.
    let speed = me.velocity(host);
    let falls = speed.is_some_and(|v| v[1] < FALLS);
    // Slow falling takes nothing off the speed there is already; a canopy brakes at once.
    if let Some([x, y, z]) = speed.filter(|v| floats && v[1] < -SINKS) {
        host.set_local_player_velocity([x, (y * BRAKES).min(-SINKS), z]);
    }
    let (opens, lets_go) = {
        let mut st = state();
        let opens = jump && !st.jumped && falls && !floats && free;
        let lets_go = sneak && !st.sneaked && floats && free;
        // The last glass stays while the eye leaves it.
        st.glass = glass.or(st.glass);
        (st.looks, st.worn, st.floats) = (looks, worn, floats);
        (st.jumped, st.sneaked) = (jump, sneak);
        (opens, lets_go)
    };
    let Some(ch) = net::channels() else { return };
    let radio = state().worn.iter().any(|id| id == "field_radio");
    if pressed && radio && !sneak && free {
        super::radio::ask_open(false);
    } else if pressed {
        // In creative the inventory is another screen, without the column.
        let pack = !sneak && player.is_creative(host) != Some(true);
        let _ = ch.gear.send(host, &OpenGear { pack });
    }
    for click in clicked {
        let _ = ch.gear_click.send(host, &click);
    }
    if opens || lets_go {
        let _ = ch.chute.send(host, &Chute { open: opens });
    }
}

pub fn frame(clock: u64) {
    let mut st = state();
    let dt = clock.saturating_sub(st.clock) as f64 / 1000.0;
    st.clock = clock;
    let to = if st.looks { 1.0 } else { 0.0 };
    let step = dt.min(0.25) / RAISE;
    st.aim += (to - st.aim).clamp(-step, step);
}

fn ease(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

/// Divides the field of view and the mouse's speed.
pub fn zoom() -> f64 {
    let st = state();
    let full = st.glass.map_or(1.0, Glass::zoom);
    1.0 + (full - 1.0) * ease(st.aim)
}

/// Whether there is only the picture in the glass to see.
pub fn looks() -> bool {
    state().aim > SETTLED
}

/// Whether use looks through what is in hand, and touches nothing.
pub fn holds_glass(host: &dyn ClientHost) -> bool {
    glass(host).is_some()
}

pub fn wears(id: &str) -> bool {
    state().worn.iter().any(|w| w == id)
}

/// A gun is reloaded faster with a pouch.
pub fn has_pouch() -> bool {
    kit::has_pouch(&state().worn)
}

/// The upper glass of a periscope is over the head, unless something is there.
pub fn raise(host: &dyn ClientHost, event: &mut CameraPoseEvent<'_>) {
    let up = {
        let st = state();
        match st.glass {
            Some(Glass::Periscope) if st.aim > 0.0 => ease(st.aim) * TALL,
            _ => return,
        }
    };
    let Some(level) = host.local_player().and_then(|p| p.level(host)) else {
        return;
    };
    let from = *event.position;
    let to = [from[0], from[1] + TALL + 0.2, from[2]];
    let clip = level.clip(host, from, to, ClipBlock::Visual, ClipFluid::None);
    let room = clip.map_or(0.0, |c| {
        if c.miss {
            TALL
        } else {
            c.location[1] - from[1] - 0.2
        }
    });
    event.position[1] += up.min(room.max(0.0));
}

/// Whether attack marks what is looked at.
pub fn marks() -> bool {
    let st = state();
    st.glass == Some(Glass::Binoculars) && st.aim > SETTLED
}

pub fn mark(host: &mut dyn ClientHost) {
    if let Some(ch) = net::channels() {
        let _ = ch.mark.send(host, &MarkIt { who: -1 });
    }
    host.play_local_sound(
        &SoundPlay::ui("minecraft:ui.button.click").with_volume(0.4),
        0,
    );
}

/// How far off is what is looked at, and where.
fn ranging(host: &dyn ClientHost, draw: &mut dyn DrawContext, bottom: f32) -> Option<()> {
    let player = host.local_player()?;
    let e = player.entity();
    let (eye, [yaw, pitch]) = (e.eye_position(host)?, e.rotation(host)?);
    let look = crate::engine::ballistics::look(f64::from(yaw), f64::from(pitch));
    let at = crate::artillery::looked_at(host, player.level(host)?, eye, look, None);
    let line = at.map_or("---".to_owned(), |at| {
        let far = (0..3).map(|i| (at[i] - eye[i]).powi(2)).sum::<f64>().sqrt();
        format!(
            "{far:.0} m    X {:.0}   Z {:.0}",
            at[0].floor(),
            at[2].floor()
        )
    });
    let key = super::hud::key_label(host, "key.attack", "LMB");
    let hint = host.translate(&format!("hud.{ID}.mark"))?;
    let middle = draw.size()[0] / 2.0;
    let level = player.level(host)?;
    let wind = crate::weather::wind(host, level);
    let to = host.translate(&format!("hud.{ID}.to_{}", crate::engine::wind::point(wind)))?;
    let word = host.translate(&format!("hud.{ID}.wind"))?;
    let speed = crate::engine::wind::speed(wind);
    for (text, y, colour) in [
        (
            format!("{word} {to}  {speed:.1} m/s"),
            bottom - 46.0,
            0xFFA8_C8D8,
        ),
        (line, bottom - 34.0, 0xFFFF_C24A),
        (format!("{key}  {hint}"), bottom - 22.0, 0xFFA8_A090),
    ] {
        let wide = draw.text_width(&text);
        draw.text(&text, [(middle - wide / 2.0).floor(), y], colour, true);
    }
    Some(())
}

pub fn draw(host: &dyn ClientHost, draw: &mut dyn DrawContext) {
    let glass = {
        let st = state();
        st.glass.filter(|_| st.aim > SETTLED)
    };
    let [w, h] = draw.size();
    const BLACK: u32 = 0xFF00_0000;
    match glass {
        Some(Glass::Binoculars) => {
            let wide = (h * 2.0).min(w * 1.25);
            let tall = wide / 2.0;
            let (x, y) = ((w - wide) / 2.0, (h - tall) / 2.0);
            let (src, dst) = ([0.0, 0.0, 512.0, 256.0], [x, y, wide, tall]);
            draw.sprite("trenchline:binoculars", src, dst, None);
            // They lie over the picture's black rim, so that no light comes between.
            draw.fill([0.0, 0.0, x + 1.0, h], BLACK);
            draw.fill([w - x - 1.0, 0.0, x + 1.0, h], BLACK);
            draw.fill([0.0, 0.0, w, y + 1.0], BLACK);
            draw.fill([0.0, h - y - 1.0, w, y + 1.0], BLACK);
            ranging(host, draw, h - y.max(0.0));
        }
        Some(Glass::Periscope) => {
            let (wide, tall) = (h * 1.1, h * 0.74);
            let (x, y) = ((w - wide) / 2.0, (h - tall) / 2.0);
            draw.fill([0.0, 0.0, x, h], BLACK);
            draw.fill([w - x, 0.0, x, h], BLACK);
            draw.fill([0.0, 0.0, w, y], BLACK);
            draw.fill([0.0, h - y, w, y], BLACK);
            // Dark inside the box, before the mirror.
            for i in 0..6 {
                let (inset, dark) = (i as f32 * 2.0, (0xB0 - i * 0x1C) << 24);
                let (left, top) = (x + inset, y + inset);
                let (wide, tall) = (wide - 2.0 * inset, tall - 2.0 * inset);
                draw.fill([left, top, wide, 2.0], dark);
                draw.fill([left, top + tall - 2.0, wide, 2.0], dark);
                draw.fill([left, top + 2.0, 2.0, tall - 4.0], dark);
                draw.fill([left + wide - 2.0, top + 2.0, 2.0, tall - 4.0], dark);
            }
        }
        None => {}
    }
}

/// The lines and the canopy as their wearer sees them, looking up.
pub fn draw_own(host: &dyn ClientHost, draw: &mut dyn BlockEntityDrawContext) {
    if !state().floats {
        return;
    }
    let Some([_, pitch]) = host.local_player().and_then(|p| p.entity().rotation(host)) else {
        return;
    };
    let Some(shape) = worn::KEPT.get("canopy") else {
        return;
    };
    draw.push();
    draw.rotate_about([1.0, 0.0, 0.0], pitch, [0.0; 3]);
    // A body's frame, in which +y is down.
    draw.rotate_about([0.0, 0.0, 1.0], 180.0, [0.0; 3]);
    let mut pose = canopy(PartPose::ZERO);
    pose.y = SHOULDERS;
    let posed: Vec<_> = shape
        .parts
        .iter()
        .map(|(index, _)| PartOverride::new(*index, pose, true))
        .collect();
    draw.kept_model(shape.model, &posed, shape.sprite, 0xFF_FFFF);
    draw.pop();
}

/// The canopy's own size, on a body posed like this.
pub fn canopy(mut pose: PartPose) -> PartPose {
    pose.x_scale *= CANOPY;
    pose.y_scale *= CANOPY;
    pose.z_scale *= CANOPY;
    pose
}

// ---------------------------------------------------------------- the windows

/// Where the slots beside the inventory begin, from its own corner, and what is around them.
const COLUMN: [f32; 2] = [-23.0, 11.0];
const EDGE: f32 = 7.0;
const STEP: f32 = 18.0;
/// The button is in the corner of the player's picture, as large as it can be there.
const CORNER: [f32; 4] = [27.0, 9.0, 12.0, 12.0];

/// The player's own inventory, with nothing of the recipe book where the column goes.
fn beside(screen: &ScreenView<'_>, width: Option<f32>) -> bool {
    let [x, _, w, _] = screen.rect;
    let middle = width.is_none_or(|wide| (x + w / 2.0 - wide / 2.0).abs() < 4.0);
    screen.id == "inventory" && screen.menu.is_none() && screen.title.is_none() && middle
}

pub fn widgets(event: &mut ScreenWidgetsEvent<'_>) {
    if !beside(event.screen, None) {
        return;
    }
    let [x, y, ..] = event.screen.rect;
    let [left, top, w, h] = CORNER;
    let place = [x + left, y + top, w, h];
    let none = Text::literal(String::new());
    event
        .widgets
        .push(ScreenWidget::button(BUTTON, none, place));
}

/// Whether the button pressed is ours: it shows the column, or puts it away.
pub fn pressed(id: &str) -> Option<bool> {
    (id == BUTTON).then(|| {
        let mut st = state();
        st.column = !st.column;
        true
    })
}

/// The slot of the column under the mouse; none in it but not on a slot; nothing beside it.
fn over(screen: &ScreenView<'_>) -> Option<Option<usize>> {
    let [x, y, ..] = screen.rect;
    let at = [
        screen.mouse[0] - x - COLUMN[0],
        screen.mouse[1] - y - COLUMN[1],
    ];
    let long = STEP * SLOTS.len() as f32;
    let whole = [-EDGE, -EDGE, STEP + EDGE, long + 2.0 * EDGE];
    let slot = within([0.0, 0.0, STEP, long], at).then(|| (at[1] / STEP) as usize);
    within(whole, at).then_some(slot)
}

/// The column of slots, drawn over the open inventory.
pub fn column(host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
    let wide = event.draw.size()[0];
    if !beside(event.screen, None) {
        return;
    }
    let (open, worn) = {
        let st = state();
        (st.column, st.worn.clone())
    };
    let [x, y, ..] = event.screen.rect;
    let draw = &mut *event.draw;
    let icon = [x + CORNER[0] + 1.0, y + CORNER[1] + 1.0, 10.0, 10.0];
    draw.sprite("trenchline:gear/button", [0.0, 0.0, 10.0, 10.0], icon, None);
    if !open || !beside(event.screen, Some(wide)) {
        return;
    }
    let (left, top) = (x + COLUMN[0], y + COLUMN[1]);
    let long = STEP * SLOTS.len() as f32;
    // The game's own light panel, with its edges cut at the corners.
    let [px, py] = [left - EDGE, top - EDGE];
    let [pw, ph] = [STEP + EDGE + 5.0, long + 2.0 * EDGE];
    draw.fill([px + 1.0, py, pw - 1.0, ph], 0xFF00_0000);
    draw.fill([px, py + 1.0, pw, ph - 2.0], 0xFF00_0000);
    draw.fill([px + 1.0, py + 1.0, pw - 1.0, ph - 2.0], 0xFF55_5555);
    draw.fill([px + 1.0, py + 1.0, pw - 1.0, ph - 4.0], WHITE);
    draw.fill([px + 3.0, py + 3.0, pw - 3.0, ph - 6.0], 0xFFC6_C6C6);
    let at = over(event.screen).flatten();
    for (i, kind) in SLOTS.iter().enumerate() {
        let (sx, sy) = (left, top + STEP * i as f32);
        draw.fill([sx, sy, STEP, STEP], 0xFF37_3737);
        draw.fill([sx + 1.0, sy + 1.0, STEP - 1.0, STEP - 1.0], WHITE);
        draw.fill([sx + 1.0, sy + 1.0, 16.0, 16.0], 0xFF8B_8B8B);
        let place = [sx + 1.0, sy + 1.0];
        match worn.get(i).and_then(|id| kit::item(id)) {
            Some(item) => _ = draw.item(item, place, 16.0),
            None => {
                let (src, dst) = ([0.0, 0.0, 16.0, 16.0], [place[0], place[1], 16.0, 16.0]);
                draw.sprite(&format!("{ID}:gear/{kind}"), src, dst, None);
            }
        }
        if at == Some(i) {
            draw.fill([place[0], place[1], 16.0, 16.0], 0x80FF_FFFF);
        }
    }
    let carries = host
        .local_player()
        .and_then(|p| p.container_menu(host))
        .and_then(|m| m.carried(host))
        .flatten();
    let Some(slot) = at.filter(|_| carries.is_none()) else {
        return;
    };
    let id = worn.get(slot).filter(|id| !id.is_empty());
    let mut lines = vec![match id {
        Some(id) => Text::translate(format!("item.{ID}.{id}"), Vec::new()),
        None => Text::translate(format!("slot.{ID}.gear.{}", SLOTS[slot]), Vec::new()),
    }];
    if id.is_some_and(|id| id == "backpack") {
        lines.push(Text::translate("screen.trenchline.right_opens", Vec::new()));
    }
    let _ = draw.gui_tooltip(&lines, event.screen.mouse);
}

/// A press of the mouse over the inventory. True if it was for the column.
pub fn click(host: &dyn ClientHost, screen: &ScreenView<'_>, button: i32, modifiers: u32) -> bool {
    const SHIFT: u32 = 1;
    state().held = false;
    if !state().column || !beside(screen, None) || button > 1 {
        return false;
    }
    let shift = modifiers & SHIFT != 0;
    let mut ask = GearClick {
        slot: 0,
        right: button == 1,
        shift,
        from_inventory: false,
    };
    match over(screen) {
        Some(Some(slot)) => ask.slot = slot as u8,
        Some(None) => {
            state().held = true;
            return true;
        }
        None => {
            // Shift moves what can be worn from the inventory into a free slot.
            let menu = host.local_player().and_then(|p| p.container_menu(host));
            let Some((menu, slot)) = menu.and_then(|m| Some((m, m.hovered_slot(host)?))) else {
                return false;
            };
            let stack = menu.slot(host, slot).flatten();
            if !shift || !stack.is_some_and(|s| kit::free_for(&s, &state().worn)) {
                return false;
            }
            (ask.slot, ask.from_inventory) = (slot as u8, true);
        }
    }
    let mut st = state();
    st.held = true;
    st.clicked.push(ask);
    true
}

/// The mouse was let go. True if it had been pressed for the column.
pub fn let_go() -> bool {
    std::mem::take(&mut state().held)
}

fn window(slots: Vec<Option<[f32; 2]>>) -> Screen {
    Screen {
        width: 176.0,
        height: 166.0,
        slots,
        inventory_y: 84.0,
        inventory_x: 8.0,
        ..Screen::default()
    }
}

pub fn gear_screen() -> Screen {
    window(PLACES.map(Some).into())
}

pub fn pack_screen() -> Screen {
    let place = |i: usize| [8.0 + (i % 9) as f32 * 18.0, 18.0 + (i / 9) as f32 * 18.0];
    window((0..27).map(|i| Some(place(i))).collect())
}

fn within([x, y, w, h]: [f32; 4], at: [f32; 2]) -> bool {
    (x..x + w).contains(&at[0]) && (y..y + h).contains(&at[1])
}

fn wears_pack() -> bool {
    state().worn.first().is_some_and(|w| !w.is_empty())
}

pub fn gear_click(_: &dyn ClientHost, event: &mut MenuScreenClickEvent<'_>) -> Option<i32> {
    (!event.right && wears_pack() && within(OPEN, event.at)).then_some(kit::OPEN_PACK)
}

pub fn gear_draw(host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
    let [left, top] = event.origin;
    let draw = &mut *event.draw;
    if !wears_pack() {
        return;
    }
    let [x, y, w, h] = OPEN;
    let (x, y) = (left + x, top + y);
    draw.fill([x, y, w, h], 0xFF37_3737);
    draw.fill([x, y, w - 1.0, h - 1.0], WHITE);
    draw.fill([x + 1.0, y + 1.0, w - 2.0, h - 2.0], 0xFFA8_A8A8);
    let label = Text::translate("screen.trenchline.open_backpack", Vec::new());
    let label = host.text_string(&label).unwrap_or_default();
    let wide = draw.text_width(&label);
    let at = [x + ((w - wide) / 2.0).floor(), y + 4.0];
    draw.text(&label, at, FAINT, false);
}

/// What goes into an empty slot.
pub fn gear_tooltip(host: &dyn ClientHost, event: &mut MenuScreenTooltipEvent<'_>) {
    let over = PLACES
        .iter()
        .position(|[x, y]| within([*x, *y, 16.0, 16.0], event.at));
    let Some(slot) = over else { return };
    let name = Text::translate(format!("slot.{ID}.gear.{}", SLOTS[slot]), Vec::new());
    if let Ok(name) = host.text_string(&name) {
        event.lines.push(name);
    }
}
