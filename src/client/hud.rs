//! What is on the screen with a gun in hand: its rounds, a crosshair as wide as its shots stray, how
//! far a reload is, and a mark when a shot hits.

use mod_api::{ClientHost, DrawContext, Text};

use super::{RELOAD_KEY, STAB_KEY, TICK, held_words, state, through_scope};
use crate::net::{self, Hit};

const PANEL: [f32; 2] = [108.0, 47.0];
const MARGIN: f32 = 5.0;
/// Half the hotbar, with the slot beside it.
const HOTBAR: f32 = 91.0 + 29.0;

const GROUND: u32 = 0xA814_1310;
const EDGE: u32 = 0xFFB8_9450;
const NAME: u32 = 0xFFE8_DCC0;
const FAINT: u32 = 0xFFA8_A090;
const WHITE: u32 = 0xFFFF_FFFF;
const LOW: u32 = 0xFFFF_C24A;
const EMPTY: u32 = 0xFFFF_5A4A;
const SPENT: u32 = 0x5000_0000;

/// Tangent of half the usual field of view, for the crosshair.
const HALF_VIEW: f64 = 0.7;
const MARK_SECONDS: f64 = 0.35;

/// Copied out of the state, as nothing of the game may be called while that is locked.
struct Seen {
    rounds: u32,
    magazine: u32,
    ammo: &'static str,
    pellets: u32,
    /// None in creative.
    reserve: Option<u32>,
    aim: f64,
    strays: f64,
    since_shot: f64,
    /// How much of the magazine is full while it is filled, 0 to 1.
    reload: Option<f64>,
    scope: bool,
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
        magazine: h.spec.magazine,
        ammo: h.spec.ammo,
        pellets: h.spec.pellets,
        reserve: st.reserve,
        aim: st.aim,
        strays: st.strays,
        since_shot: st.now - h.last_shot,
        reload,
        scope: through_scope(&st),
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
    LAYERS.contains(&layer.trim_start_matches("minecraft:")) && through_scope(&state())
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

/// The width of a round in the row, and from one to the next, so that the whole magazine fits.
fn pitch(magazine: u32) -> (f32, f32) {
    match magazine {
        0..=16 => (4.0, 6.0),
        17..=33 => (2.0, 3.0),
        _ => (1.0, 2.0),
    }
}

pub fn draw(host: &dyn ClientHost, draw: &mut dyn DrawContext) {
    // A screen has the window to itself.
    if host.current_screen().is_some() {
        return;
    }
    let Some(seen) = seen() else { return };
    let size = draw.size();
    if seen.scope {
        draw_scope(draw, size);
    }
    let middle = size.map(|v| (v / 2.0).floor());
    if seen.aim < 0.5 && seen.reload.is_none() && !super::guns::manned() {
        crosshair(draw, &seen, middle, size[1]);
    }
    prompt(host, draw, &seen, middle);
    panel(host, draw, &seen, place(size));
    if let Some((age, hit)) = seen.hit.as_ref().filter(|(age, _)| *age < MARK_SECONDS) {
        mark(draw, size, *age, hit);
    }
}

fn panel(host: &dyn ClientHost, draw: &mut dyn DrawContext, seen: &Seen, [x, y]: [f32; 2]) {
    let [w, h] = PANEL;
    let colour = match seen.rounds {
        0 => EMPTY,
        n if n * 4 <= seen.magazine => LOW,
        _ => WHITE,
    };
    draw.fill([x, y, w, h], GROUND);
    let edge = if colour == WHITE { EDGE } else { colour };
    draw.fill([x, y, 2.0, h], edge);

    let name = held_words(host).unwrap_or_default();
    draw.text(&name, [x + 7.0, y + 5.0], NAME, true);

    // The gun's rounds are large, and what a magazine holds stands small beside them.
    let loaded = seen.rounds.to_string();
    draw.text_scaled(&loaded, [x + 7.0, y + 16.0], colour, true, 2.0);
    let after = x + 9.0 + draw.text_width(&loaded) * 2.0;
    draw.text(
        &format!("/{}", seen.magazine),
        [after, y + 23.0],
        FAINT,
        true,
    );

    // Those carried are on the right, behind a round of their kind.
    let carried = seen.reserve.map_or("∞".to_owned(), |n| n.to_string());
    let colour = if seen.reserve == Some(0) {
        EMPTY
    } else {
        WHITE
    };
    let right = x + w - 6.0 - draw.text_width(&carried);
    draw.text(&carried, [right, y + 20.0], colour, true);
    round(draw, seen.ammo, [right - 8.0, y + 18.0], 4.0, 11.0, None);

    let (wide, step) = pitch(seen.magazine);
    for n in 0..seen.magazine {
        let at = [x + 7.0 + n as f32 * step, y + 35.0];
        if n < seen.rounds {
            round(draw, seen.ammo, at, wide, 8.0, None);
            continue;
        }
        round(draw, seen.ammo, at, wide, 8.0, Some(SPENT));
        // The one just fired fades away.
        let fades = 1.0 - seen.since_shot / 0.25;
        if n == seen.rounds && fades > 0.0 {
            let glow = ((fades * 255.0) as u32) << 24 | 0xFF_F0C0;
            round(draw, seen.ammo, at, wide, 8.0, Some(glow));
        }
    }
}

/// A round standing on its base, or its shape in one `colour`.
fn round(
    draw: &mut dyn DrawContext,
    ammo: &str,
    [x, y]: [f32; 2],
    w: f32,
    h: f32,
    colour: Option<u32>,
) {
    let paint = |c: u32| colour.unwrap_or(c);
    if ammo == "shotgun_shell" {
        draw.fill([x, y, w, h - 3.0], paint(0xFFB8_3A2E));
        draw.fill([x, y + h - 3.0, w, 3.0], paint(0xFFD8_AC52));
        return;
    }
    let tip = if ammo == "pistol_round" { 2.0 } else { 3.0 };
    let top = if ammo == "pistol_round" { 1.0 } else { 0.0 };
    let slim = if w >= 4.0 { 1.0 } else { 0.0 };
    draw.fill([x + slim, y + top, w - 2.0 * slim, tip], paint(0xFFC8_7848));
    let case = y + top + tip;
    draw.fill([x, case, w, y + h - 1.0 - case], paint(0xFFE0_B45A));
    draw.fill([x, y + h - 1.0, w, 1.0], paint(0xFF9A_7430));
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

/// Below the middle: how far a reload is, or what to do about an empty gun.
fn prompt(host: &dyn ClientHost, draw: &mut dyn DrawContext, seen: &Seen, [cx, cy]: [f32; 2]) {
    let words = |key: &str| {
        let key = format!("hud.{}.{key}", crate::ID);
        host.translate(&key).unwrap_or(key)
    };
    let y = cy + 26.0;
    if let Some(full) = seen.reload {
        let text = words("reloading");
        let x = (cx - draw.text_width(&text) / 2.0).round();
        draw.text(&text, [x, y], NAME, true);
        let (w, x) = (64.0, cx - 32.0);
        draw.fill([x - 1.0, y + 11.0, w + 2.0, 5.0], GROUND);
        draw.fill([x, y + 12.0, w, 3.0], SPENT);
        draw.fill([x, y + 12.0, (w * full as f32).round(), 3.0], EDGE);
        return;
    }
    if seen.rounds > 0 {
        return;
    }
    if seen.reserve == Some(0) {
        let text = words("no_ammo");
        let x = (cx - draw.text_width(&text) / 2.0).round();
        draw.text(&text, [x, y], EMPTY, true);
        return;
    }
    let (key, text) = (key_name(host, RELOAD_KEY), words("reload"));
    let wide = draw.text_width(&key) + 8.0;
    let x = (cx - (wide + 5.0 + draw.text_width(&text)) / 2.0).round();
    // The key as it looks on a keyboard
    draw.fill([x, y - 3.0, wide, 14.0], 0xFF8A_8270);
    draw.fill([x + 1.0, y - 2.0, wide - 2.0, 11.0], 0xFF2A_2721);
    draw.text(&key, [x + 4.0, y], WHITE, false);
    draw.text(&text, [x + wide + 5.0, y], NAME, true);
}

/// The key the player has set for one of ours.
fn key_name(host: &dyn ClientHost, key: &str) -> String {
    let usual = if key == STAB_KEY { "V" } else { "R" };
    let set = host.mapping(&format!("key.{}.{key}", crate::ID));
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
    fn every_magazine_fits_the_panel() {
        let more = ATTACHMENTS.iter().filter_map(|a| a.magazine);
        for rounds in GUNS.iter().map(|g| g.magazine).chain(more) {
            let (wide, step) = pitch(rounds);
            let end = 7.0 + (rounds - 1) as f32 * step + wide;
            assert!(end <= PANEL[0] - 4.0, "{rounds} rounds end at {end}");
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
        for key in ["reloading", "reload", "no_ammo"] {
            assert!(lang.contains(&format!("\"hud.trenchline.{key}\"")), "{key}");
        }
    }
}
