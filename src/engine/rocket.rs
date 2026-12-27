//! How a rocket flies. The server flies it, and the player's game shows the way beforehand.

use super::ballistics::V3;
use super::spec::Rocket;

/// Ticks until a rocket that hit nothing is gone.
pub const LASTS: i64 = 160;
/// How far before the eye it leaves the tube, in blocks.
pub const STARTS: f64 = 1.2;

/// The way the tube points when the eye looks along `dir`: a little up, for the fall on the way.
pub fn raised(rocket: &Rocket, dir: V3) -> V3 {
    let up = rocket.drop * rocket.sights / (2.0 * rocket.speed * rocket.speed);
    let way = [dir[0], dir[1] + up, dir[2]];
    let long = way.iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-6);
    way.map(|v| v / long)
}

pub fn fall(rocket: &Rocket, motion: V3) -> V3 {
    [motion[0], motion[1] - rocket.drop, motion[2]]
}

/// Its way from here with the eye looking along `dir`, and whether that ends at something. `hit` says what is between two places.
pub fn way(
    rocket: &Rocket,
    from: V3,
    dir: V3,
    hit: impl Fn(V3, V3) -> Option<V3>,
) -> (Vec<V3>, bool) {
    let mut motion = raised(rocket, dir).map(|v| v * rocket.speed);
    let mut points = vec![from];
    let mut at = from;
    for _ in 0..LASTS {
        let to = std::array::from_fn(|i| at[i] + motion[i]);
        if let Some(end) = hit(at, to) {
            points.push(end);
            return (points, true);
        }
        points.push(to);
        at = to;
        motion = fall(rocket, motion);
    }
    (points, false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::spec::Fires;
    use crate::weapons::GUNS;

    #[test]
    fn rockets_meet_the_line_of_sight_where_the_sights_are_set() {
        for gun in GUNS {
            let Fires::Rocket(rocket) = gun.fires else {
                continue;
            };
            let (points, _) = way(&rocket, [0.0; 3], [0.0, 0.0, 1.0], |_, _| None);
            let near = |a: &&V3, b: &&V3| {
                let off = |p: &V3| (p[2] - rocket.sights).abs();
                off(a).total_cmp(&off(b))
            };
            let there = points.iter().min_by(near).unwrap();
            assert!(there[1].abs() < 0.5, "{} {there:?}", gun.id);
        }
    }

    #[test]
    fn rockets_reach_as_far_as_they_say() {
        let mut seen = 0;
        for gun in GUNS {
            let Fires::Rocket(rocket) = gun.fires else {
                continue;
            };
            seen += 1;
            let ground = |_: V3, to: V3| (to[1] < 0.0).then_some(to);
            let shoot = |up: f64| {
                let dir = [0.0, up.to_radians().sin(), up.to_radians().cos()];
                let (points, ends) = way(&rocket, [0.0, 1.6, 0.0], dir, ground);
                assert!(ends, "{}", gun.id);
                points.last().unwrap()[2]
            };
            let far = (0..20).map(|up| shoot(f64::from(up))).fold(0.0, f64::max);
            assert!(far > gun.falloff_start, "{} {far}", gun.id);
            assert!(shoot(0.0) > 14.0, "{} {}", gun.id, shoot(0.0));
        }
        assert_eq!(seen, 3);
    }
}
