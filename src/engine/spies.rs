//! Codes of three letters, and what a row of microphones makes of a shot.

use super::ballistics::V3;

const LETTERS: i32 = 26;
pub const CODES: i32 = LETTERS * LETTERS * LETTERS;
/// Messages in the same code after which it is broken.
pub const BROKEN: u8 = 3;
/// Microphones that stand nearer to each other than this hear as one, in blocks.
const SPREAD: f64 = 10.0;
/// How far off two microphones put a gun, in blocks. Three find it.
const ROUGH: f64 = 12.0;

fn letters(code: i32) -> [char; 3] {
    let n = code.rem_euclid(CODES);
    [n / (LETTERS * LETTERS), n / LETTERS, n].map(|v| (b'A' + (v % LETTERS) as u8) as char)
}

/// The code as it stands on its rotors, with only the first `known` letters.
pub fn shown(code: i32, known: u8) -> String {
    let one = |(i, c): (usize, char)| if i < usize::from(known) { c } else { '?' };
    let all = letters(code).into_iter().enumerate().map(one);
    all.map(String::from).collect::<Vec<_>>().join(" ")
}

/// What a message looks like in code: groups of five letters.
pub fn scrambled(seed: i64) -> String {
    let mut n = seed as u64 ^ 0x9e37_79b9_7f4a_7c15;
    let mut out = String::new();
    for i in 0..15 {
        if i > 0 && i % 5 == 0 {
            out.push(' ');
        }
        n = n.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        out.push((b'A' + (n >> 40) as u8 % 26) as char);
    }
    out
}

/// What microphones tell of a gun: only the way to it, or how far off the place they give may be.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fix {
    Way,
    Place(f64),
}

pub fn fix(ears: &[V3]) -> Option<Fix> {
    let mut apart: Vec<V3> = Vec::new();
    for e in ears {
        let near = |a: &V3| (a[0] - e[0]).hypot(a[2] - e[2]) < SPREAD;
        if !apart.iter().any(near) {
            apart.push(*e);
        }
    }
    match apart.len() {
        0 => None,
        1 => Some(Fix::Way),
        2 => Some(Fix::Place(ROUGH)),
        _ => Some(Fix::Place(0.0)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_is_found_letter_by_letter() {
        assert_eq!(shown(0, 3), "A A A");
        assert_eq!(shown(CODES - 1, 3), "Z Z Z");
        assert_eq!(shown(26 + 2, 2), "A B ?");
        assert_eq!(shown(5, 0), "? ? ?");
    }

    #[test]
    fn code_is_groups_of_letters() {
        let one = scrambled(7);
        assert_eq!(one.len(), 17);
        assert!(one.split(' ').all(|g| g.len() == 5));
        assert_ne!(one, scrambled(8));
    }

    #[test]
    fn microphones_must_stand_apart() {
        let at = |x: f64| [x, 64.0, 0.0];
        assert_eq!(fix(&[]), None);
        assert_eq!(fix(&[at(0.0), at(2.0), at(4.0)]), Some(Fix::Way));
        assert_eq!(fix(&[at(0.0), at(20.0)]), Some(Fix::Place(ROUGH)));
        assert_eq!(fix(&[at(0.0), at(20.0), at(40.0)]), Some(Fix::Place(0.0)));
    }
}
