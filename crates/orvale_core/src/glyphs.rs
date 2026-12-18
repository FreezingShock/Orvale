//! Nate's icon set (Custom Icons, Dec 2026): 112 pixel glyphs, 14 by 14, one character per pixel. `X` is a set pixel,
//! `.` is clear. They are drawn in one colour with a hard drop shadow (`terrane_app::menu::sprite::draw_mono`), so each
//! takes the colour of the thing it marks. The codes follow the font's own layout: `E000` to `E02E` attributes, `E02F` to `E046` slots, XP and Hearthbook
//! tiles (11 Dec, source `tools/glyphs/new_glyphs.g7`), `E050` to `E05B` skills, `E060` to `E068` arrows and marks, `E070` to `E088` mob types, `E090` onward weather, `E0A0` to `E0A5`, `E0A7` and `E0A8` Bestiary creatures and `E0A6` the Bestiary's paw (13-15 Dec),
//! `2714` check, `2716` cross. The names in `NAME` are a reading of that layout and the shapes, not the font's own.
//! The font's pixels were read straight from its outlines (every outline sits on a 128 unit grid), so no pixel moved.
pub use orvale_shell::glyph_set::{glyph, Glyph, GLYPHS};

/// which keeps its own art. The codes are the skill range of the font: `E050` combat, `E051` farming,
/// `E052` fishing, `E053` mining, `E054` foraging, and `E05A` for General.
pub fn skill_glyph(key: &str) -> Option<&'static Glyph> {
    let code = match key {
        "skill_combat" => "E050",
        "skill_farming" => "E051",
        "skill_fishing" => "E052",
        "skill_mining" => "E053",
        "skill_foraging" => "E054",
        // General has no skill of its own; Nate picked the Social glyph for its icon (10 Dec). It is still "General".
        "skill_general" => "E05A",
        "skill_enchanting" => "E055",
        "skill_carpentry" => "E057",
        // The Misc attributes page: the same star as the Misc tile in Your Profile.
        "skill_misc" => "E01C",
        // Special is not a skill: Nate's pick for the Collections category (10 Dec).
        "skill_special" => "E01A",
        _ => return None,
    };
    Some(glyph(code))
}

/// The glyph code for a Hearthbook home tile key (`hub::Tile::key`), or None for a tile with no glyph of its own
/// (Your Profile draws the player, Waystones keeps the marker `E067`).
pub fn tile_code(key: &str) -> Option<&'static str> {
    Some(match key {
        "skills" => "E03A",
        "collections" => "E03B",
        "recipes" => "E03C",
        "level" => "E03D",
        "quests" => "E03E",
        "calendar" => "E03F",
        "storage" => "E040",
        "pets" => "E041",
        "talismans" => "E042",
        "workbench" | "crafting" => "E043",
        "options" => "E045",
        "resume" => "E046",
        "map" => "E05D",
        "profile" => "E05A",
        "bestiary" => "E0A6",
        _ => return None,
    })
}

/// The glyph code for a Bestiary sprite key: a family (`family_undead`, from Nate's mob-type glyphs) or one creature
/// (`mob_zombie`, the creature glyphs `E0A0` to `E0A5`, drawn for the Bestiary on 13 Dec). None for any other key.
pub fn bestiary_code(key: &str) -> Option<&'static str> {
    Some(match key {
        "family_undead" => "E081",
        "family_wild" => "E071",
        "mob_zombie" => "E0A0",
        "mob_skeleton" => "E0A1",
        "mob_sheep" => "E0A2",
        "mob_hare" => "E0A3",
        "mob_deer" => "E0A4",
        "mob_fox" => "E0A5",
        "mob_chicken" => "E0A7",
        "mob_pig" => "E0A8",
        _ => return None,
    })
}

/// The colour a HUD or Pack button glyph is drawn in, by the thing it opens: the Hearthbook's book is gold (the
/// ember of the Hearthbook), the Map's pin blue (as the Calendar and Waystones tiles), the Inventory's bag aqua (gear
/// and your profile), the Creative sparkle light purple (magic, as Talismans and Enchanting), Pause white (neutral,
/// as Options). Any other code is gold.
pub fn face_hue(code: &str) -> crate::theme::Rgb {
    use crate::chat_palette::Chat;
    match code {
        "E05D" => Chat::Blue,
        "E047" => Chat::Gray,
        "E05E" => Chat::Aqua,
        "E064" => Chat::LightPurple,
        "E05F" => Chat::White,
        "E031" => Chat::DarkAqua,
        "E023" => Chat::DarkPurple,
        "E048" => Chat::Red,
        "E049" => Chat::Yellow,
        "E04A" => Chat::Aqua,
        _ => Chat::Gold,
    }
    .rgb()
}

/// The glyph code of a game mode, by its command word (`GameMode::key`): a heart for Survival, the sparkle for
/// Creative, a banner for Adventure, a ghost for Spectator. Any other word gets the Survival heart.
pub fn mode_code(key: &str) -> &'static str {
    match key {
        "creative" => "E064",
        "adventure" => "E049",
        "spectator" => "E04A",
        _ => "E048",
    }
}

/// The glyph for a worn-gear slot name: the four armour slots and the four equipment slots.
pub fn slot_code(slot: &str) -> Option<&'static str> {
    Some(match slot {
        "helmet" => "E032",
        "chestplate" => "E033",
        "leggings" => "E034",
        "boots" => "E035",
        "necklace" => "E036",
        "cloak" => "E037",
        "belt" => "E038",
        "gloves" => "E039",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every glyph is a 7 by 7 design drawn with 2 by 2 pixels, and every code appears once.
    #[test]
    fn glyphs_are_doubled_and_unique() {
        for (c, n, g) in GLYPHS {
            for (y, row) in g.iter().enumerate() {
                assert_eq!(row.len(), 14, "{c} {n} row {y}");
                assert_eq!(row, &g[y & !1], "{c} {n} rows {y} differ");
                let b = row.as_bytes();
                assert!(
                    (0..14).step_by(2).all(|x| b[x] == b[x + 1]),
                    "{c} {n} row {y} not doubled"
                );
            }
        }
        let mut codes: Vec<_> = GLYPHS.iter().map(|g| g.0).collect();
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), GLYPHS.len());
    }

    #[test]
    fn mapped_codes_exist() {
        for k in [
            "skills",
            "collections",
            "recipes",
            "level",
            "quests",
            "calendar",
            "storage",
            "pets",
            "talismans",
            "workbench",
            "options",
            "resume",
            "map",
            "bestiary",
        ] {
            let c = tile_code(k).unwrap();
            assert!(GLYPHS.iter().any(|g| g.0 == c), "{k} {c}");
        }
        for s in [
            "helmet",
            "chestplate",
            "leggings",
            "boots",
            "necklace",
            "cloak",
            "belt",
            "gloves",
        ] {
            let c = slot_code(s).unwrap();
            assert!(GLYPHS.iter().any(|g| g.0 == c), "{s} {c}");
        }
        for e in &crate::gameplay::bestiary::ENTRIES {
            let c = bestiary_code(e.sprite).unwrap();
            assert!(GLYPHS.iter().any(|g| g.0 == c), "{} {c}", e.sprite);
        }
        for f in crate::gameplay::bestiary::Family::ALL {
            let c = bestiary_code(f.sprite()).unwrap();
            assert!(GLYPHS.iter().any(|g| g.0 == c), "{} {c}", f.sprite());
        }
    }
}
