//! What is on the screen with a gun in hand: its rounds, a crosshair as wide as its shots stray, how
//! far a reload is, and a mark when a shot hits.

use mod_api::{ClientHost, DrawContext, Text};

use super::{RELOAD_KEY, STAB_KEY, TICK, held_words, state, through_scope};
use crate::engine::load::Load;
use crate::net::{self, Hit};

/// The room the count takes in the corner. Nothing is drawn round it.
const PANEL: [f32; 2] = [64.0, 27.0];
const MARGIN: f32 = 7.0;
/// From the panel's left to the stroke between the rounds in the gun and those carried.
const STROKE: f32 = 40.0;
/// Half the hotbar, with the slot beside it.
const HOTBAR: f32 = 91.0 + 29.0;

const EDGE: u32 = 0xFFB8_9450;
const NAME: u32 = 0xFFE8_DCC0;
const FAINT: u32 = 0xFFA8_A090;
const WHITE: u32 = 0xFFFF_FFFF;
const LOW: u32 = 0xFFFF_C24A;
const EMPTY: u32 = 0xFFFF_5A4A;
/// The part of the ammo line that is used up.
const USED: u32 = 0x48FF_FFFF;

/// What is seen in the dark is green.
const INFRARED: u32 = 0x5030_E060;

/// Tangent of half the usual field of view, for the crosshair.
const HALF_VIEW: f64 = 0.7;
const MARK_SECONDS: f64 = 0.35;

/// Copied out of the state, as nothing of the game may be called while that is locked.
struct Seen {
    rounds: u32,
    /// In the pistol in the other hand.
    other: Option<u32>,
    magazine: u32,
    pellets: u32,
    /// None in creative.
    reserve: Option<u32>,
    aim: f64,
    strays: f64,
    since_shot: f64,
    /// How much of the magazine is full while it is filled, 0 to 1.
    reload: Option<f64>,
    scope: bool,
    /// How hot the gun is, and whether it has to cool down.
    heat: f64,
    stopped: bool,
    special: bool,
    /// Whether its lever stands at automatic; none without one.
    lever: Option<bool>,
    /// Seconds since it was turned.
    turned: f64,
    hit: Option<(f64, Hit)>,
}

fn seen() -> Option<Seen> {
    let st = state();
    let h = st.held.as_ref()?;
    let reload = st.phase.as_ref().map(|p| {
        let t = ((st.now - p.began) / p.lasts.max(TICK)).clamp(0.0, 1.0);
        filled(h.rounds, h.spec.magazine, p.phase, p.count, t)
    });
    Some(Seen {
        rounds: h.rounds,
        other: st.off.as_ref().map(|o| o.rounds),
        magazine: h.spec.magazine,
        pellets: h.spec.pellets,
        reserve: st.reserve,
        aim: st.aim,
        strays: st.strays,
        since_shot: st.now - h.last_shot,
        reload,
        scope: through_scope(&st),
        heat: st.heat.level(h.spec.id, st.now),
        stopped: st.heat.stopped(h.spec.id, st.now),
        special: h.spec.load != Load::Ball,
        lever: h.spec.selects.then_some(h.spec.automatic),
        turned: st.now - st.turned,
        hit: st.hit.as_ref().map(|(at, h)| (st.now - at, h.clone())),
    })
}

/// Whether the game's own `layer` stays away: a scope shows nothing but what it points at.
pub fn hides(layer: &str) -> bool {
    const LAYERS: [&str; 6] = [
        "hotbar",
        "player_health",
        "vehicle_health",
        "contextual_info_bar",
        "selected_item_name",
        "chat",
    ];
    LAYERS.contains(&layer.trim_start_matches("minecraft:"))
        && (through_scope(&state()) || super::kit::looks())
}

fn filled(rounds: u32, magazine: u32, phase: u8, count: u8, t: f64) -> f64 {
    let coming = if phase == net::PHASE_LOAD {
        f64::from(count) * t
    } else {
        0.0
    };
    ((f64::from(rounds) + coming) / f64::from(magazine.max(1))).min(1.0)
}

/// The upper left corner of the panel: in the lower right, above the hotbar where that is near.
fn place([w, h]: [f32; 2]) -> [f32; 2] {
    let beside = w / 2.0 - HOTBAR >= PANEL[0] + MARGIN;
    let up = if beside { MARGIN } else { 46.0 };
    [w - PANEL[0] - MARGIN, h - PANEL[1] - up]
}

/// Seconds that the lever's new place is written out.
const TURNED: f64 = 1.2;

/// With more rounds than this, the line has no gap after each.
const MOST_CUT: u32 = 20;

/// Where the part of the line for round `n` begins, and how wide it is.
fn cut(magazine: u32, n: u32) -> (f32, f32) {
    let at = |n: u32| n as f32 * (PANEL[0] + 1.0) / magazine.max(1) as f32;
    (at(n), at(n + 1) - at(n) - 1.0)
}

/// A size near `wanted` at which each pixel of a letter covers whole pixels of the window.
pub fn crisp(host: &dyn ClientHost, wanted: f32) -> f32 {
    let gui = host.gui_scale().unwrap_or(2).max(1) as f32;
    (gui * wanted).round().max(1.0) / gui
}

pub fn draw(host: &dyn ClientHost, draw: &mut dyn DrawContext) {
    // A screen has the window to itself.
    if host.current_screen().is_some() {
        return;
    }
    super::night::hud(draw);
    super::blast::draw(draw);
    super::kit::draw(host, draw);
    super::base::hud(host, draw);
    super::strikes::hud(host, draw);
    if super::prone::wounded() {
        let beat = 0.75 + 0.25 * (host.millis() as f64 / 280.0).sin();
        edges(draw, 0x7A_0808, beat);
    } else {
        edges(draw, 0x0A_0806, super::shots::pressed());
    }
    if super::guns::manned() {
        return super::guns::hud(host, draw);
    }
    let Some(seen) = seen() else { return };
    let size = draw.size();
    if seen.scope {
        if super::night().is_some() {
            draw.fill([0.0, 0.0, size[0], size[1]], INFRARED);
        }
        draw_scope(draw, size);
    }
    let middle = size.map(|v| (v / 2.0).floor());
    if seen.aim < 0.5 && seen.reload.is_none() {
        crosshair(draw, &seen, middle, size[1]);
    }
    let label = label(host, &seen);
    panel(host, draw, &seen, label, place(size));
    if let Some((age, hit)) = seen.hit.as_ref().filter(|(age, _)| *age < MARK_SECONDS) {
        mark(draw, size, *age, hit);
    }
}

/// The screen's edges darken, more towards the corners.
fn edges(draw: &mut dyn DrawContext, rgb: u32, much: f64) {
    if much < 0.02 {
        return;
    }
    let [w, h] = draw.size();
    let tint = ((much.min(1.0) * 255.0) as u32) << 24 | rgb;
    draw.sprite(
        "trenchline:edges",
        [0.0, 0.0, 256.0, 256.0],
        [0.0, 0.0, w, h],
        Some(tint),
    );
}

/// A belt in a gun that stands on the ground.
pub struct Belt {
    pub rounds: u32,
    pub full: u32,
    /// None in creative.
    pub reserve: Option<u32>,
    pub reload: Option<f64>,
    pub heat: f64,
    pub stopped: bool,
    /// The gun's name, or that of its special rounds.
    pub name: String,
    pub reload_key: String,
}

/// Shows it as that of a gun in the hands. Returns its upper right corner.
pub fn belt(host: &dyn ClientHost, draw: &mut dyn DrawContext, b: Belt) -> [f32; 2] {
    let words = |key: &str| {
        let key = format!("hud.{}.{key}", crate::ID);
        host.translate(&key).unwrap_or(key)
    };
    let (text, shade) = if b.reload.is_some() {
        (words("reloading"), EDGE)
    } else if b.stopped {
        (words("too_hot"), EMPTY)
    } else if b.rounds > 0 {
        (b.name, FAINT)
    } else if b.reserve == Some(0) {
        (words("no_ammo"), EMPTY)
    } else {
        (format!("[{}] {}", b.reload_key, words("reload")), WHITE)
    };
    let hit = {
        let st = state();
        st.hit.as_ref().map(|(at, h)| (st.now - at, h.clone()))
    };
    let seen = Seen {
        rounds: b.rounds,
        other: None,
        magazine: b.full,
        pellets: 1,
        reserve: b.reserve,
        aim: 1.0,
        strays: 0.0,
        since_shot: 1.0,
        reload: b.reload,
        scope: false,
        heat: b.heat,
        stopped: b.stopped,
        special: false,
        lever: None,
        turned: f64::INFINITY,
        hit,
    };
    let size = draw.size();
    let at = place(size);
    panel(host, draw, &seen, (text.to_uppercase(), shade), at);
    if let Some((age, hit)) = seen.hit.as_ref().filter(|(age, _)| *age < MARK_SECONDS) {
        mark(draw, size, *age, hit);
    }
    [at[0] + PANEL[0], at[1]]
}

/// The gun's rounds, large, then those carried, and a thin line that empties below them.
fn panel(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    seen: &Seen,
    (text, shade): (String, u32),
    [x, y]: [f32; 2],
) {
    let [w, h] = PANEL;
    let colour = match seen.rounds {
        _ if seen.reload.is_some() => NAME,
        0 => EMPTY,
        n if n * 4 <= seen.magazine => LOW,
        _ => WHITE,
    };

    let small = crisp(host, 0.5);
    let wide = draw.text_width(&text) * small;
    draw.text_scaled(&text, [x + w - wide, y], shade, true, small);

    // Both numbers stand on one line, at either side of the stroke.
    let base = y + h - 4.0;
    // The left hand's rounds stand to the left.
    let large = crisp(host, if seen.other.is_some() { 1.5 } else { 2.0 });
    let loaded = match seen.other {
        Some(other) => format!("{other} {}", seen.rounds),
        None => seen.rounds.to_string(),
    };
    let wide = draw.text_width(&loaded) * large;
    let at = [x + STROKE - 3.0 - wide, base - 7.0 * large];
    draw.text_scaled(&loaded, at, colour, true, large);
    draw.fill([x + STROKE, base - 12.0, 1.0, 12.0], 0x90FF_FFFF);
    let carried = seen.reserve.map_or("∞".to_owned(), |n| n.to_string());
    let shade = if seen.reserve == Some(0) { EMPTY } else { NAME };
    draw.text(&carried, [x + STROKE + 5.0, base - 7.0], shade, true);
    if let Some(automatic) = seen.lever {
        // Three small rounds, of which one or all fly.
        for n in 0..3 {
            let flies = n == 0 || automatic;
            let shade = if flies { EDGE } else { USED };
            draw.fill([x + w - 8.0 + 3.0 * n as f32, base - 4.0, 2.0, 4.0], shade);
        }
    }

    line(draw, seen, [x, y + h - 1.0], colour);
    if seen.heat > 0.03 {
        // It runs from the right, and glows more the hotter the gun is.
        let long = (w * seen.heat as f32).round();
        let shade = if seen.stopped { EMPTY } else { warm(seen.heat) };
        draw.fill([x + w - long, y + h + 1.0, long, 1.0], shade);
    }
}

/// From a dull yellow to red.
fn warm(heat: f64) -> u32 {
    let green = 190.0 - 110.0 * heat.clamp(0.0, 1.0);
    0xFF00_0000 | 0xFF << 16 | (green as u32) << 8 | 0x4A
}

fn line(draw: &mut dyn DrawContext, seen: &Seen, [x, y]: [f32; 2], colour: u32) {
    // A shadow keeps it in sight before snow and sky.
    draw.fill([x + 0.5, y + 0.5, PANEL[0], 1.0], 0x5000_0000);
    let mut part = |from: f32, wide: f32, colour: u32| {
        draw.fill([x + from, y, wide, 1.0], colour);
    };
    // It fills up again while the gun is loaded.
    if let Some(full) = seen.reload {
        let full = PANEL[0] * full as f32;
        part(0.0, full, EDGE);
        part(full, PANEL[0] - full, USED);
        return;
    }
    if seen.magazine > MOST_CUT {
        let full = PANEL[0] * seen.rounds.min(seen.magazine) as f32 / seen.magazine as f32;
        part(0.0, full, colour);
        part(full, PANEL[0] - full, USED);
        return;
    }
    for n in 0..seen.magazine {
        let (from, wide) = cut(seen.magazine, n);
        part(from, wide, if n < seen.rounds { colour } else { USED });
    }
}

/// Four lines, as far apart as a shot from the hip can stray.
fn crosshair(draw: &mut dyn DrawContext, seen: &Seen, [cx, cy]: [f32; 2], height: f32) {
    let kick = (-seen.since_shot / 0.12).exp() * 5.0;
    let gap = seen.strays.to_radians().tan() / HALF_VIEW * f64::from(height) / 2.0;
    let gap = (gap + kick).clamp(2.0, 40.0).round() as f32;
    let alpha = ((1.0 - seen.aim / 0.5) * 230.0) as u32;
    let (light, dark) = (alpha << 24 | 0xF4_EEDC, (alpha / 2) << 24);
    let mut line = |[x, y, w, h]: [f32; 4]| {
        draw.fill([x - 1.0, y - 1.0, w + 2.0, h + 2.0], dark);
        draw.fill([x, y, w, h], light);
    };
    let long = 5.0;
    line([cx - gap - long, cy, long, 1.0]);
    line([cx + gap + 1.0, cy, long, 1.0]);
    line([cx, cy + gap + 1.0, 1.0, long]);
    if seen.pellets == 1 {
        line([cx, cy - gap - long, 1.0, long]);
        line([cx, cy, 1.0, 1.0]);
    }
}

/// What stands above the count: the gun's name, or what is going on with it.
fn label(host: &dyn ClientHost, seen: &Seen) -> (String, u32) {
    let words = |key: &str| {
        let key = format!("hud.{}.{key}", crate::ID);
        host.translate(&key).unwrap_or(key)
    };
    let (text, colour) = if seen.reload.is_some() {
        (words("reloading"), EDGE)
    } else if seen.stopped {
        (words("too_hot"), EMPTY)
    } else if let Some(automatic) = seen.lever.filter(|_| seen.turned < TURNED) {
        (words(if automatic { "automatic" } else { "single" }), WHITE)
    } else if seen.rounds > 0 {
        let colour = if seen.special { EDGE } else { FAINT };
        (held_words(host).unwrap_or_default(), colour)
    } else if seen.reserve == Some(0) {
        (words("no_ammo"), EMPTY)
    } else {
        let key = key_name(host, RELOAD_KEY);
        (format!("[{key}] {}", words("reload")), WHITE)
    };
    (text.to_uppercase(), colour)
}

/// The key the player has set for one of ours.
fn key_name(host: &dyn ClientHost, key: &str) -> String {
    let usual = if key == STAB_KEY { "V" } else { "R" };
    own_key(host, key, usual)
}

/// The key the player has set for one of ours, as it is written on a key cap.
pub fn own_key(host: &dyn ClientHost, key: &str, usual: &str) -> String {
    let Some((set, _)) = host.mod_key(crate::ID, key) else {
        return usual.to_owned();
    };
    if let Some(letter) = cap(&set) {
        return letter;
    }
    let name = Text::translate(set, Vec::new());
    host.text_string(&name).unwrap_or(usual.to_owned())
}

/// The letter or number of a key that has no words of its own.
fn cap(key: &str) -> Option<String> {
    let end = key.strip_prefix("key.keyboard.")?;
    (end.chars().count() == 1).then(|| end.to_uppercase())
}

/// The key the player has set, by the game's whole name for what it does.
pub fn key_label(host: &dyn ClientHost, key: &str, usual: &str) -> String {
    let set = host.mapping(key);
    let name = |label: &Text| host.text_string(label).ok();
    match set {
        Ok(Some(m)) => name(&m.label).unwrap_or(usual.to_owned()),
        _ => usual.to_owned(),
    }
}

/// What is seen through a scope: a round picture with cross hairs, and black beside it.
fn draw_scope(draw: &mut dyn DrawContext, [w, h]: [f32; 2]) {
    let side = ((w - h) / 2.0).max(0.0).floor();
    draw.sprite(
        "trenchline:scope",
        [0.0, 0.0, 512.0, 512.0],
        [side, 0.0, w - 2.0 * side, h],
        None,
    );
    // They lie over the picture's black rim, so that no light comes between.
    draw.fill([0.0, 0.0, side + 1.0, h], 0xFF00_0000);
    draw.fill([w - side - 1.0, 0.0, side + 1.0, h], 0xFF00_0000);
}

fn mark(draw: &mut dyn DrawContext, size: [f32; 2], age: f64, hit: &Hit) {
    let left = 1.0 - age / MARK_SECONDS;
    let alpha = (left.min(0.6) / 0.6 * 255.0) as u32;
    let rgb = match (hit.kill, hit.head) {
        (true, _) => 0xFF_4A3A,
        (_, true) => 0xFF_CC44,
        _ => 0xFF_FFFF,
    };
    // It springs out as it appears.
    let near = 3.5 + (1.0 - (-age / 0.05).exp()) as f32 * 2.0;
    let long = if hit.kill { 6.0 } else { 4.5 };
    let [cx, cy] = size.map(|v| (v / 2.0).floor() + 0.5);
    for (thin, colour) in [(1.2, (alpha / 2) << 24), (0.6, alpha << 24 | rgb)] {
        for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let at = |r: f32, side: f32| [cx + sx * r - sy * side, cy + sy * r + sx * side];
            let far = near + long;
            draw.quad(
                [
                    at(near, thin),
                    at(far, thin),
                    at(far, -thin),
                    at(near, -thin),
                ],
                colour,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::attachments::ATTACHMENTS;
    use crate::weapons::GUNS;

    #[test]
    fn a_letter_is_its_own_name() {
        assert_eq!(cap("key.keyboard.m").as_deref(), Some("M"));
        assert_eq!(cap("key.keyboard.enter"), None);
        assert_eq!(cap("key.mouse.4"), None);
    }

    #[test]
    fn every_magazine_fits_the_line() {
        let more = ATTACHMENTS.iter().filter_map(|a| a.magazine);
        let all = GUNS.iter().map(|g| g.magazine).chain(more);
        for rounds in all.filter(|n| *n <= MOST_CUT) {
            let (from, wide) = cut(rounds, rounds - 1);
            assert!(wide >= 2.0, "{rounds} rounds are {wide} wide");
            assert!((from + wide - PANEL[0]).abs() < 0.01, "{rounds} rounds");
        }
    }

    #[test]
    fn the_panel_keeps_off_the_hotbar() {
        for size in [
            [320.0, 240.0],
            [427.0, 240.0],
            [640.0, 360.0],
            [960.0, 540.0],
        ] {
            let [x, y] = place(size);
            let beside = x >= size[0] / 2.0 + HOTBAR;
            assert!(beside || y + PANEL[1] <= size[1] - 40.0, "{size:?}");
            assert!(x > 0.0 && y > size[1] / 2.0);
        }
    }

    #[test]
    fn a_reload_fills_up_evenly() {
        assert_eq!(filled(0, 10, net::PHASE_OPEN, 0, 0.5), 0.0);
        assert_eq!(filled(0, 10, net::PHASE_LOAD, 5, 1.0), 0.5);
        assert_eq!(filled(5, 10, net::PHASE_LOAD, 5, 0.0), 0.5);
        assert_eq!(filled(10, 10, net::PHASE_LOAD, 5, 1.0), 1.0);
    }

    #[test]
    fn it_has_words() {
        let lang = include_str!("../../assets/trenchline/lang/en_us.json");
        for key in [
            "reloading",
            "reload",
            "no_ammo",
            "too_hot",
            "tracer",
            "piercing",
            "incendiary",
        ] {
            assert!(lang.contains(&format!("\"hud.trenchline.{key}\"")), "{key}");
        }
    }
}
