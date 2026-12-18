//! The Hemwheel's slots and the Thinway each one opens: names, skill, colours and glyphs. The Keeper's hands lift a
//! hem of the Veil and a Thinway stands open onto a Hold (`docs/game/LORE.md`; plan of 14 Dec,
//! `memory/decisions/2026-12-14-thinway-conjure.md`). The Holds are not built yet: walking through shows a toast.
//!
//! The engine draws the wheel (`terrane_app::radial_wheel`) and the gateway (`terrane_core::gateway`); this file is
//! what fills them. Names are working lore names and may change.
use crate::theme::{self, Rgb};

/// Why a slot cannot be picked now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lock {
    /// It is where you stand (Home, on the surface).
    Here,
    /// Not opened in this build: the line says why.
    Sealed(&'static str),
}

/// One slot of the Hemwheel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hold {
    pub key: &'static str,
    pub name: &'static str,
    /// The skill line under the name.
    pub skill: &'static str,
    /// The rim and sparks, in the skill's colour.
    pub rim: Rgb,
    /// The heart of the swirl: the far side's sky.
    pub heart: Rgb,
    /// The glyph code (`glyphs::glyph`), a skill glyph where the Hold has one.
    pub glyph: &'static str,
    pub lock: Option<Lock>,
}

const LOCKED: Rgb = theme::STROKE;

/// The eight slots, clockwise from the top.
pub const HOLDS: [Hold; 8] = [
    Hold {
        key: "home",
        name: "Home",
        skill: "the surface",
        rim: theme::EMBER,
        heart: [0xE0, 0x7A, 0x5F],
        glyph: "E067",
        lock: Some(Lock::Here),
    },
    Hold {
        key: "delverhold",
        name: "Delverhold",
        skill: "Mining",
        rim: [0xFF, 0xAA, 0x00],
        heart: [0x3A, 0x24, 0x52],
        glyph: "E053",
        lock: None,
    },
    Hold {
        key: "mossmere",
        name: "Mossmere",
        skill: "Foraging · Fishing",
        rim: [0x00, 0xAA, 0x00],
        heart: [0x55, 0xFF, 0xFF],
        glyph: "E054",
        lock: None,
    },
    Hold {
        key: "ondras_garden",
        name: "Ondra's Garden",
        skill: "Farming",
        rim: [0xFF, 0xFF, 0x55],
        heart: [0xF6, 0xB0, 0x6A],
        glyph: "E051",
        lock: None,
    },
    Hold {
        key: "the_rent",
        name: "The Rent",
        skill: "Combat",
        rim: [0xFF, 0x55, 0x55],
        heart: [0x2A, 0x10, 0x18],
        glyph: "E050",
        lock: Some(Lock::Sealed("Sealed for now")),
    },
    Hold {
        key: "the_gilt",
        name: "The Gilt",
        skill: "unknown fold",
        rim: LOCKED,
        heart: theme::NIGHT,
        glyph: "E066",
        lock: Some(Lock::Sealed("Not yet found")),
    },
    Hold {
        key: "the_hush",
        name: "The Hush",
        skill: "unknown fold",
        rim: LOCKED,
        heart: theme::NIGHT,
        glyph: "E066",
        lock: Some(Lock::Sealed("Not yet found")),
    },
    Hold {
        key: "the_heart",
        name: "The Heart",
        skill: "sealed",
        rim: LOCKED,
        heart: theme::NIGHT,
        glyph: "E066",
        lock: Some(Lock::Sealed("Sealed")),
    },
];

/// The line under a slot's name on the wheel: the skill, or why it is shut.
pub fn note(h: &Hold) -> &'static str {
    match h.lock {
        None => h.skill,
        Some(Lock::Here) => "You are here",
        Some(Lock::Sealed(why)) => why,
    }
}

/// The toast when a Thinway is walked through: the Holds are not built yet.
pub fn arrival_toast(h: &Hold) -> String {
    format!(
        "The Thinway to {} holds, but the far side is not built yet",
        h.name
    )
}

/// Seconds before the wheel can conjure again (creative waits for nothing).
pub const COOLDOWN: f32 = 5.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eight_slots_with_real_glyphs_and_three_open() {
        assert_eq!(HOLDS.len(), 8);
        assert_eq!(HOLDS.iter().filter(|h| h.lock.is_none()).count(), 3);
        for h in HOLDS {
            assert!(
                crate::glyphs::GLYPHS.iter().any(|(c, _, _)| *c == h.glyph),
                "{}",
                h.key
            );
        }
    }
}

/// The designer table of blocks that regrow when broken, for dimension `id` (0 = the main world). Data only: the
/// rows are authored per block (Nate, 17 Dec), and a block not listed never respawns. Player-placed or changed cells
/// never regrow, whatever the table says (the break path checks).
pub fn respawn_table(id: u32) -> terrane_core::dimension::RespawnTable {
    let t = terrane_core::dimension::RespawnTable::default();
    match id {
        // Ondra's Garden: rows are added by the Garden content work.
        1 => t,
        _ => t,
    }
}
/// The Hold a Thinway leads to as a dimension of its own, or `None` while that Hold is not built (walking through
/// shows the toast). Ondra's Garden is the first: a fixed seed, the same on every world, endless for now (the map brings its border), saved in
/// `dim_garden` inside the world's folder. Its layout is a test plate (the spawn plaza on its seed) until the Garden
/// layout lands (dimensions plan, PR 7).
pub fn dimension(h: &Hold) -> Option<terrane_core::dimension::DimensionSpec> {
    match h.key {
        "ondras_garden" => Some(terrane_core::dimension::DimensionSpec {
            id: 1,
            seed: GARDEN_SEED,
            // 0: the main world's budget (Nate, 17 Dec: same budget on the MacBook).
            budget: 0,
            // No border while the ground is the placeholder plaza: its village sits about 180 blocks from the
            // origin, so a 160 border left the spawn in empty air (PC run, 18 Dec). The Garden map brings its own.
            limit: None,
            save_dir: "dim_garden".into(),
        }),
        _ => None,
    }
}

/// The Garden's seed: fixed, so every world has the same Garden and its generation cache is shared.
pub const GARDEN_SEED: u64 = 0x0DDA_6A2D;
