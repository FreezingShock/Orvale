//! One accent hue per skill, shared by everything that shows a skill: the Hearthbook slot edge and tint, the
//! tooltip border, XP bars, level-up toasts and page crumbs. Each hue is muted and taken from the sunset range, so
//! seven of them sit beside the palette without a rainbow. The icon stays the main cue: no meaning is carried by
//! colour alone, so a colourblind player still reads every skill from its sprite and name.

use super::collections::Cat;
use super::skills::HubSkill;
use crate::buttons::Skill;
use crate::theme::Rgb;

/// The neutral for anything that is not a skill (the page chrome, the Hearth tile).
pub const NEUTRAL: Rgb = [150, 140, 150];

/// The accent of one skill on the Skills page.
pub const fn of(s: HubSkill) -> Rgb {
    match s {
        HubSkill::Combat => [196, 96, 64],       // ember
        HubSkill::Mining => [124, 114, 166],     // slate-violet
        HubSkill::Foraging => [126, 150, 86],    // moss
        HubSkill::Farming => [222, 180, 92],     // wheat
        HubSkill::Fishing => [86, 160, 158],     // teal
        HubSkill::Enchanting => [170, 112, 150], // dusk rose
        HubSkill::Carpentry => [152, 108, 88],   // cedar
    }
}

/// The Special category's gold: not a skill, so it gets the gold of the Hearth rather than a hue of its own.
pub const SPECIAL: Rgb = [246, 206, 110];

/// The accent of a button skill, for the Profile's skill slots. General has no Skills-page slot, so it stays
/// neutral (None).
pub fn of_button(s: Skill) -> Option<Rgb> {
    HubSkill::ALL
        .iter()
        .find(|h| h.button() == Some(s))
        .map(|&h| of(h))
}

/// The accent of a Collections or Recipe Book category: its skill's hue. General stays neutral (None), and
/// Special is gold.
pub const fn of_cat(c: Cat) -> Option<Rgb> {
    match c {
        Cat::Combat => Some(of(HubSkill::Combat)),
        Cat::Mining => Some(of(HubSkill::Mining)),
        Cat::Foraging => Some(of(HubSkill::Foraging)),
        Cat::Farming => Some(of(HubSkill::Farming)),
        Cat::Fishing => Some(of(HubSkill::Fishing)),
        Cat::General => None,
        Cat::Special => Some(SPECIAL),
        Cat::Carpentry => Some(of(HubSkill::Carpentry)),
    }
}

/// The accent of the skill whose sprite is `key`, or None for any other sprite.
pub fn of_sprite(key: &str) -> Option<Rgb> {
    HubSkill::ALL
        .iter()
        .find(|s| s.sprite() == key)
        .map(|&s| of(s))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dist(a: Rgb, b: Rgb) -> i32 {
        (0..3).map(|i| (a[i] as i32 - b[i] as i32).abs()).sum()
    }

    #[test]
    fn every_skill_has_its_own_hue() {
        for (i, &a) in HubSkill::ALL.iter().enumerate() {
            for &b in &HubSkill::ALL[i + 1..] {
                assert!(dist(of(a), of(b)) >= 40, "{a:?} and {b:?} look alike");
            }
            assert!(
                dist(of(a), NEUTRAL) >= 40,
                "{a:?} is too close to the neutral"
            );
        }
    }

    #[test]
    fn sprites_map_to_their_skill_and_other_sprites_do_not() {
        assert_eq!(
            of_sprite(HubSkill::Mining.sprite()),
            Some(of(HubSkill::Mining))
        );
        assert_eq!(of_sprite("dust"), None);
        assert_eq!(of_sprite("options"), None);
    }
}
