//! Weapon lines. Every blade and spear is a `Layer::Tool(Action::Fight)` item; the line is read from the key's
//! suffix (`orvale:iron_spear`), so a new weapon is a row in `data.rs` and, if it has a new line, one arm here.
//! Pure logic: no graphics. The numbers are placeholders for the balance pass, like the rest of combat.

/// A kind of fighting weapon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The all-rounder: Strength only.
    Sword,
    /// Long and steady: Strength, and Reach for the first poke.
    Spear,
}

/// The weapon line an item key belongs to. Anything that is not a spear is a sword.
pub fn kind_of(item_key: &str) -> Kind {
    if item_key.ends_with("_spear") {
        Kind::Spear
    } else {
        Kind::Sword
    }
}

/// Press power for the placeholder damage line, by kind and tier. A spear hits a little lighter than a
/// sword.
pub const fn power(kind: Kind, tier: u8) -> f32 {
    let t = tier as f32;
    match kind {
        Kind::Sword => 1.0 + 3.0 * t,
        Kind::Spear => 1.0 + 2.6 * t,
    }
}

/// Blocks a spear adds to the Reach attribute while it is in the hand: 0.6 at tier 1, 1.8 at tier 7. Tenths only, so
/// the tooltip and the attribute page show it exactly.
pub fn spear_reach(tier: u8) -> f32 {
    (4 + 2 * i32::from(tier)) as f32 / 10.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_comes_from_the_key() {
        assert_eq!(kind_of("orvale:hunters_spear"), Kind::Spear);
        assert_eq!(kind_of("orvale:rime_sword"), Kind::Sword);
        assert_eq!(kind_of("orvale:oak_axe"), Kind::Sword);
    }

    #[test]
    fn spear_reach_climbs_in_whole_tenths() {
        assert_eq!(spear_reach(1), 0.6);
        assert_eq!(spear_reach(7), 1.8);
        assert!((1..8).all(|t| spear_reach(t + 1) > spear_reach(t)));
    }

    #[test]
    fn a_spear_hits_lighter_than_a_sword() {
        for t in 1..=8 {
            assert!(power(Kind::Spear, t) < power(Kind::Sword, t));
        }
    }
}
