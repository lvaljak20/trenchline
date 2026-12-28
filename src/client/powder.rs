//! What moves and what lies in the gunpowder stations: the crust on a Nitre Bed, the wheels of a
//! Powder Mill, and the ram of a Shell Press.

use mod_api::{BlockEntityDrawContext, BlockEntitySubmitEvent, ClientHost, CubeFace};

use crate::base::turned;
use crate::powder::{Works, bed_state, down, seen, wheels};

const WHITE: u32 = 0xFF_FFFF;
const MIDDLE: [f32; 3] = [0.5, 0.0, 0.5];
const UP: [f32; 3] = [0.0, 1.0, 0.0];
const RIGHT: [f32; 3] = [1.0, 0.0, 0.0];
/// Degrees that the wheels go round the pan in a tick, and the crank with them.
const ROUND: f64 = 3.0;
const CRANK: f64 = 9.0;

/// A box with the picture `name` on all sides. Lengths are in sixteenths of a block.
fn block(
    draw: &mut dyn BlockEntityDrawContext,
    from: [f32; 3],
    to: [f32; 3],
    name: &str,
    tint: u32,
) {
    let sprite = if name.contains(':') {
        name.to_owned()
    } else {
        format!("trenchline:block/{name}")
    };
    let face = Some(CubeFace::new(&sprite).with_uv([0.0, 0.0, 16.0, 16.0]));
    draw.cube(from, to, [face; 6], tint);
}

pub fn draw(host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>, works: Works) {
    let level = host.local_player().and_then(|p| p.level(host));
    let turn = level.map_or(0.0, |level| turned(host, level, event.pos));
    let data = &event.entity.nbt;
    let draw = &mut *event.draw;
    let now = draw.game_time() as f64 + f64::from(draw.partial());
    draw.push();
    draw.rotate_about(UP, -turn, MIDDLE);
    match works {
        Works::Bed => {
            let (full, wet) = bed_state(data);
            bed(draw, full, wet, seen(data, 3));
        }
        Works::Mill => mill(draw, data, wheels(data, now)),
        Works::Press => press(draw, down(data, now)),
    }
    draw.pop();
}

/// Where crystals grow on the bed and how high, in their order.
const CRYSTALS: [[f32; 3]; 10] = [
    [4.0, 4.4, 2.2],
    [10.6, 9.8, 2.6],
    [7.4, 11.6, 1.8],
    [11.4, 4.2, 1.9],
    [3.6, 9.2, 2.7],
    [7.8, 7.4, 3.2],
    [5.6, 11.8, 2.2],
    [8.2, 3.4, 2.4],
    [12.0, 7.0, 2.1],
    [5.4, 6.8, 2.8],
];

/// Wet earth is dark, what rots lies on it in a heap, and white crystals grow out of that.
fn bed(draw: &mut dyn BlockEntityDrawContext, full: f32, wet: bool, grown: u32) {
    if wet {
        let mud = "minecraft:block/mud";
        block(draw, [2.2, 1.0, 2.2], [13.8, 4.25, 13.8], mud, WHITE);
        for z in [3.0, 7.1, 11.2] {
            block(draw, [2.55, 4.2, z], [13.45, 4.87, z + 1.85], mud, WHITE);
        }
    }
    let mut top = 4.8;
    if full > 0.0 {
        let heap = "minecraft:block/composter_compost";
        for edge in [3.2, 4.8] {
            let to = 16.0 - edge;
            block(draw, [edge, 4.3, edge], [to, top + full, to], heap, WHITE);
            top += full;
        }
        for (x, z) in [(3.6, 5.6), (9.4, 4.0), (6.0, 9.6), (10.4, 11.0)] {
            let y = 4.9 + full;
            block(
                draw,
                [x, y, z],
                [x + 2.6, y + 0.4, z + 0.6],
                "thatch",
                WHITE,
            );
        }
    }
    // One for every two that can be picked.
    let many = (grown.div_ceil(2) as usize).min(CRYSTALS.len());
    for [x, z, high] in CRYSTALS[..many].iter().copied() {
        let to = top + high;
        // Each is three needles, the middle one the longest.
        for (dx, dz, half, less) in [
            (0.0, 0.0, 0.5, 0.0),
            (0.9, 0.1, 0.4, 1.0),
            (-0.7, 0.6, 0.4, 1.4),
        ] {
            let (x, z) = (x + dx, z + dz);
            let (from, to) = ([x - half, 4.4, z - half], [x + half, to - less, z + half]);
            block(draw, from, to, "saltpetre_heap", WHITE);
        }
    }
}

fn mill(draw: &mut dyn BlockEntityDrawContext, data: &mod_api::Compound, turned: f64) {
    if seen(data, 0) > 0 {
        block(
            draw,
            [2.0, 4.0, 2.0],
            [14.0, 4.5, 14.0],
            "saltpetre_heap",
            0xC8_C4BC,
        );
    }
    if seen(data, 3) > 0 {
        let high = 4.6 + 1.0 * (seen(data, 3) as f32 / 64.0);
        block(
            draw,
            [2.0, 4.0, 2.0],
            [14.0, high, 14.0],
            "gunpowder_heap",
            WHITE,
        );
    }
    let round = ((turned * ROUND) % 360.0) as f32;
    draw.push();
    draw.rotate_about(UP, round, MIDDLE);
    block(draw, [7.0, 4.0, 7.0], [9.0, 17.0, 9.0], "timber", WHITE);
    block(draw, [2.0, 8.4, 7.4], [14.0, 9.6, 8.6], "press_iron", WHITE);
    // A scraper that turns the powder over
    block(draw, [7.6, 4.2, 9.0], [8.4, 5.4, 13.6], "press_iron", WHITE);
    for (x, way) in [(3.0, 1.0), (10.6, -1.0)] {
        // Each rolls on the pan, about the axle.
        draw.push();
        draw.rotate_about(RIGHT, round * way, [0.5, 9.0 / 16.0, 0.5]);
        for k in 0..4 {
            draw.push();
            draw.rotate_about(RIGHT, 45.0 * k as f32, [0.5, 9.0 / 16.0, 0.5]);
            // Hair by hair apart, so that no two faces lie in each other.
            let thin = 0.02 * k as f32;
            block(
                draw,
                [x + thin, 4.1, 5.95],
                [x + 2.4 - thin, 13.9, 10.05],
                "millstone",
                WHITE,
            );
            draw.pop();
        }
        block(
            draw,
            [x - 0.4, 7.8, 6.8],
            [x + 2.8, 10.2, 9.2],
            "press_iron",
            WHITE,
        );
        draw.pop();
    }
    draw.pop();
    // The crank at its side
    let turn = ((turned * CRANK) % 360.0) as f32;
    draw.push();
    draw.rotate_about(RIGHT, turn, [0.5, 15.2 / 16.0, 0.5]);
    block(
        draw,
        [16.0, 14.7, 7.5],
        [17.6, 15.7, 8.5],
        "press_iron",
        WHITE,
    );
    block(
        draw,
        [17.0, 10.6, 7.5],
        [17.8, 15.7, 8.5],
        "press_iron",
        WHITE,
    );
    block(draw, [17.8, 10.6, 7.4], [20.6, 11.8, 8.6], "timber", WHITE);
    draw.pop();
}

fn press(draw: &mut dyn BlockEntityDrawContext, down: f32) {
    let y = -5.6 * down;
    block(
        draw,
        [6.8, 15.0 + y, 6.8],
        [9.2, 27.0 + y, 9.2],
        "bare_steel",
        WHITE,
    );
    block(
        draw,
        [4.0, 14.0 + y, 5.6],
        [12.0, 16.0 + y, 10.4],
        "dark_steel",
        WHITE,
    );
    block(
        draw,
        [6.4, 12.8 + y, 6.4],
        [9.6, 14.0 + y, 9.6],
        "bare_steel",
        WHITE,
    );
    // The lever, which swings from up to down
    draw.push();
    let pivot = [0.5, 25.0 / 16.0, 0.5];
    draw.rotate_about(RIGHT, 48.0 - 78.0 * down, pivot);
    block(
        draw,
        [15.0, 24.0, 7.0],
        [16.6, 26.0, 9.0],
        "dark_steel",
        WHITE,
    );
    block(
        draw,
        [15.3, 24.5, -4.0],
        [16.3, 25.5, 7.0],
        "bare_steel",
        WHITE,
    );
    block(
        draw,
        [15.0, 24.2, -7.0],
        [16.6, 25.8, -4.0],
        "red_paint",
        WHITE,
    );
    draw.pop();
}
