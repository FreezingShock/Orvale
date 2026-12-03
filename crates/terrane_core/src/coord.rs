//! Typed coordinates in Minecraft's syntax. A plain number is a place on the world's own axis. `~` and a
//! number is an offset from the position: `~ ~10 ~` is ten blocks up. `^` and a number is an offset along
//! the view: `^ ^ ^5` is five blocks ahead, and `^-1` is one block to the right. A command takes `^` on all
//! three coordinates or on none, and `^` does not mix with `~` or plain numbers, as in Minecraft.
//!
//! This module reads the words and does the sums. The app supplies the position and the view. Plain text
//! and numbers in and out, no window, no dependencies, tested by `cargo test`.

/// One typed coordinate, read but not yet placed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Coord {
    /// A plain number: a place on the world's own axis.
    Absolute(f64),
    /// `~` and an offset: added to the position on that axis.
    Relative(f64),
    /// `^` and an offset: along the view's left-right (x), up-down (y) or forward-back (z) directions.
    Local(f64),
}

impl Coord {
    /// Read one typed word. `~` and `^` on their own mean no offset. None when the word is not a number.
    pub fn parse(word: &str) -> Option<Coord> {
        let (make, rest): (fn(f64) -> Coord, &str) = match word.as_bytes().first()? {
            b'~' => (Coord::Relative, &word[1..]),
            b'^' => (Coord::Local, &word[1..]),
            _ => (Coord::Absolute, word),
        };
        let n = if rest.is_empty() {
            0.0
        } else {
            rest.parse::<f64>().ok().filter(|n| n.is_finite())?
        };
        Some(make(n))
    }
}

/// Minecraft's rule: `^` takes all three coordinates or none. True when a list mixes `^` with the others.
pub fn mixes_local(coords: &[Coord]) -> bool {
    let local = coords
        .iter()
        .filter(|c| matches!(c, Coord::Local(_)))
        .count();
    local > 0 && local < coords.len()
}

/// The point the three coordinates name.
///
/// `from` is the position that `~` counts from. `forward`, `right` and `up` are the view's unit directions,
/// with right and up at right angles to forward. When all three are `^`, they are read along the view: x to
/// the left, y up, z forward. Otherwise each axis is read on its own: a plain number is the world's, and `~`
/// adds to `from`. The caller rejects a mix of `^` with the others first (see [`mixes_local`]).
pub fn resolve(
    coords: [Coord; 3],
    from: [f64; 3],
    forward: [f64; 3],
    right: [f64; 3],
    up: [f64; 3],
) -> [f64; 3] {
    if coords.iter().all(|c| matches!(c, Coord::Local(_))) {
        let along = |i: usize| match coords[i] {
            Coord::Local(n) => n,
            _ => 0.0,
        };
        let (left, above, ahead) = (along(0), along(1), along(2));
        std::array::from_fn(|i| from[i] - right[i] * left + up[i] * above + forward[i] * ahead)
    } else {
        std::array::from_fn(|i| match coords[i] {
            Coord::Absolute(n) => n,
            Coord::Relative(n) | Coord::Local(n) => from[i] + n,
        })
    }
}

/// A number as the chat shows it: at most two decimals, no trailing zeros, and never "-0".
pub fn tidy(n: f64) -> String {
    let s = format!("{n:.2}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s.is_empty() || s == "-0" {
        "0".to_string()
    } else {
        s.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Facing -z: left is -x, right is +x, up is +y.
    const NORTH: ([f64; 3], [f64; 3], [f64; 3]) =
        ([0.0, 0.0, -1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);

    #[test]
    fn plain_numbers_are_absolute() {
        assert_eq!(Coord::parse("10"), Some(Coord::Absolute(10.0)));
        assert_eq!(Coord::parse("-2.5"), Some(Coord::Absolute(-2.5)));
    }

    #[test]
    fn tilde_and_caret_take_an_optional_offset() {
        assert_eq!(Coord::parse("~"), Some(Coord::Relative(0.0)));
        assert_eq!(Coord::parse("~-5"), Some(Coord::Relative(-5.0)));
        assert_eq!(Coord::parse("~10"), Some(Coord::Relative(10.0)));
        assert_eq!(Coord::parse("^"), Some(Coord::Local(0.0)));
        assert_eq!(Coord::parse("^5"), Some(Coord::Local(5.0)));
        assert_eq!(Coord::parse("^-1.5"), Some(Coord::Local(-1.5)));
    }

    #[test]
    fn words_that_are_not_coordinates_are_refused() {
        for word in ["", "~~", "^x", "~nan", "inf", "5m", "~ 5"] {
            assert_eq!(Coord::parse(word), None, "{word:?}");
        }
    }

    #[test]
    fn caret_does_not_mix_with_the_others() {
        use Coord::*;
        assert!(!mixes_local(&[Local(1.0), Local(0.0), Local(2.0)]));
        assert!(!mixes_local(&[
            Relative(0.0),
            Absolute(5.0),
            Relative(-3.0)
        ]));
        assert!(mixes_local(&[Local(0.0), Absolute(5.0), Local(0.0)]));
        assert!(mixes_local(&[Local(0.0), Relative(1.0), Local(0.0)]));
        assert!(mixes_local(&[Absolute(1.0), Local(2.0)]));
    }

    #[test]
    fn tilde_counts_from_the_position() {
        use Coord::*;
        let from = [10.0, 47.0, 20.0];
        let (f, r, u) = NORTH;
        assert_eq!(
            resolve(
                [Relative(0.0), Relative(10.0), Relative(0.0)],
                from,
                f,
                r,
                u
            ),
            [10.0, 57.0, 20.0]
        );
        assert_eq!(
            resolve(
                [Absolute(5.0), Relative(0.0), Relative(-3.0)],
                from,
                f,
                r,
                u
            ),
            [5.0, 47.0, 17.0]
        );
    }

    #[test]
    fn caret_reads_along_the_view() {
        use Coord::*;
        let from = [10.0, 47.0, 20.0];
        let (f, r, u) = NORTH;
        // Five blocks ahead: facing -z, so z goes down.
        assert_eq!(
            resolve([Local(0.0), Local(0.0), Local(5.0)], from, f, r, u),
            [10.0, 47.0, 15.0]
        );
        // One block to the left is -x; one to the right is +x.
        assert_eq!(
            resolve([Local(1.0), Local(0.0), Local(0.0)], from, f, r, u),
            [9.0, 47.0, 20.0]
        );
        assert_eq!(
            resolve([Local(-1.0), Local(0.0), Local(0.0)], from, f, r, u),
            [11.0, 47.0, 20.0]
        );
        // Two blocks up.
        assert_eq!(
            resolve([Local(0.0), Local(2.0), Local(0.0)], from, f, r, u),
            [10.0, 49.0, 20.0]
        );
    }

    #[test]
    fn caret_follows_the_facing_direction() {
        use Coord::*;
        // Facing +x: right is +z, so left is -z.
        let f = [1.0, 0.0, 0.0];
        let r = [0.0, 0.0, 1.0];
        let u = [0.0, 1.0, 0.0];
        let origin = [0.0, 0.0, 0.0];
        assert_eq!(
            resolve([Local(0.0), Local(0.0), Local(2.0)], origin, f, r, u),
            [2.0, 0.0, 0.0]
        );
        assert_eq!(
            resolve([Local(1.0), Local(0.0), Local(0.0)], origin, f, r, u),
            [0.0, 0.0, -1.0]
        );
    }

    #[test]
    fn numbers_are_shown_tidily() {
        assert_eq!(tidy(47.0), "47");
        assert_eq!(tidy(2.5), "2.5");
        assert_eq!(tidy(1.234), "1.23");
        assert_eq!(tidy(9.999_999), "10");
        assert_eq!(tidy(-0.000_000_1), "0");
        assert_eq!(tidy(-3.0), "-3");
    }
}
