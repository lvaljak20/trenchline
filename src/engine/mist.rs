//! When mist lies over the land: on some mornings, through a few nights, and thinly in rain.

const DAY: i64 = 24_000;
/// It comes and goes within this many ticks.
const RISES: f64 = 1_800.0;

/// A number from 0 to 1 that belongs to a day.
fn lot(day: i64) -> f64 {
    let mut v = (day as u64).wrapping_add(0x9E37_79B9_7F4A_7C15);
    v = (v ^ (v >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    v = (v ^ (v >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((v ^ (v >> 31)) >> 11) as f64 / (1u64 << 53) as f64
}

/// How thick it is at this time, 0 to 1. `wet`: 0 when dry, 1 in rain, 2 in a thunderstorm.
pub fn thick(day_time: i64, wet: u8) -> f64 {
    // The night and the morning after it belong together: counted from noon to noon.
    let since_noon = day_time - 6_000;
    let (night, t) = (
        since_noon.div_euclid(DAY),
        since_noon.rem_euclid(DAY) as f64,
    );
    let lot = lot(night);
    // From these ticks after noon until these.
    let lies = if lot < 0.15 {
        Some((8_500.0, 21_000.0, 1.0))
    } else if lot < 0.5 {
        Some((15_500.0, 20_500.0, 0.55 + lot))
    } else {
        None
    };
    let mist = lies.map_or(0.0, |(from, to, most): (f64, f64, f64)| {
        most * ((t - from) / RISES).min((to - t) / RISES).clamp(0.0, 1.0)
    });
    mist.max(match wet {
        0 => 0.0,
        1 => 0.22,
        _ => 0.36,
    })
    .min(1.0)
}

/// How far one sees in it, in blocks. None: as far as ever.
pub fn sight(thick: f64) -> Option<f64> {
    (thick > 0.01).then(|| 34.0 / thick.powf(1.35))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn some_mornings_have_it_and_noon_never() {
        let misty = (0..200)
            .filter(|d| thick(d * DAY + 23_500, 0) > 0.5)
            .count();
        assert!((60..140).contains(&misty), "{misty}");
        assert!((0..200).all(|d| thick(d * DAY + 6_000, 0) == 0.0));
    }

    #[test]
    fn it_comes_slowly() {
        for t in (0..40 * DAY).step_by(20) {
            assert!((thick(t, 0) - thick(t + 20, 0)).abs() < 0.02, "{t}");
        }
    }

    #[test]
    fn thick_mist_hides_and_thin_mist_hardly() {
        assert!(sight(1.0).unwrap() < 40.0 && sight(0.22).unwrap() > 200.0);
        assert_eq!(sight(0.0), None);
    }
}
