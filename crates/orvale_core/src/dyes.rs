//! Dyes, dyed wool and wool carpets (13 Dec 2026).
//!
//! Decisions:
//! - Sixteen dyes, one per wool colour, are materials keyed `orvale:<colour>_dye` (`COLOURS`). Dye replaces the old
//!   pigment recipes: white wool and one dye make that colour of wool, and wool of any colour is what beds and carpets
//!   are made from.
//! - Each wild flower is its own item (`blocks::FLOWER_DEFS`) and makes two dyes of its colour (`FLOWERS`). The
//!   colours the flowers do not give are the cactus (green), coal (black), a mushroom (brown) and white clover's leaf
//!   (lime); the rest are mixed from two dyes the way a painter would (`MIXES`).
//! - Two wool of a colour make three carpets of it. A carpet is a flat walk-through mat, one tenth of a block thick,
//!   drawn in the wool's colour (`sprites::carpet_sprites`); it breaks at once and drops itself.
use crate::blocks;

/// One colour of dye, wool and carpet.
pub struct Colour {
    /// The colour's name, as `blocks::WOOL_DEFS` has it before `_wool`.
    pub name: &'static str,
    pub dye: &'static str,
    pub dye_name: &'static str,
    pub wool: &'static str,
    pub carpet: &'static str,
    /// The flat sprite a carpet of this colour is drawn with.
    pub sprite: &'static str,
}

const fn colour(
    name: &'static str,
    dye: &'static str,
    dye_name: &'static str,
    wool: &'static str,
    carpet: &'static str,
    sprite: &'static str,
) -> Colour {
    Colour {
        name,
        dye,
        dye_name,
        wool,
        carpet,
        sprite,
    }
}

/// The sixteen colours, in `blocks::WOOL_DEFS` order.
pub const COLOURS: [Colour; 16] = [
    colour(
        "white",
        "orvale:white_dye",
        "White Dye",
        "white_wool",
        "white_carpet",
        "mat_white",
    ),
    colour(
        "light_gray",
        "orvale:light_gray_dye",
        "Light Gray Dye",
        "light_gray_wool",
        "light_gray_carpet",
        "mat_light_gray",
    ),
    colour(
        "gray",
        "orvale:gray_dye",
        "Gray Dye",
        "gray_wool",
        "gray_carpet",
        "mat_gray",
    ),
    colour(
        "black",
        "orvale:black_dye",
        "Black Dye",
        "black_wool",
        "black_carpet",
        "mat_black",
    ),
    colour(
        "brown",
        "orvale:brown_dye",
        "Brown Dye",
        "brown_wool",
        "brown_carpet",
        "mat_brown",
    ),
    colour(
        "red",
        "orvale:red_dye",
        "Red Dye",
        "red_wool",
        "red_carpet",
        "mat_red",
    ),
    colour(
        "orange",
        "orvale:orange_dye",
        "Orange Dye",
        "orange_wool",
        "orange_carpet",
        "mat_orange",
    ),
    colour(
        "yellow",
        "orvale:yellow_dye",
        "Yellow Dye",
        "yellow_wool",
        "yellow_carpet",
        "mat_yellow",
    ),
    colour(
        "lime",
        "orvale:lime_dye",
        "Lime Dye",
        "lime_wool",
        "lime_carpet",
        "mat_lime",
    ),
    colour(
        "green",
        "orvale:green_dye",
        "Green Dye",
        "green_wool",
        "green_carpet",
        "mat_green",
    ),
    colour(
        "cyan",
        "orvale:cyan_dye",
        "Cyan Dye",
        "cyan_wool",
        "cyan_carpet",
        "mat_cyan",
    ),
    colour(
        "light_blue",
        "orvale:light_blue_dye",
        "Light Blue Dye",
        "light_blue_wool",
        "light_blue_carpet",
        "mat_light_blue",
    ),
    colour(
        "blue",
        "orvale:blue_dye",
        "Blue Dye",
        "blue_wool",
        "blue_carpet",
        "mat_blue",
    ),
    colour(
        "purple",
        "orvale:purple_dye",
        "Purple Dye",
        "purple_wool",
        "purple_carpet",
        "mat_purple",
    ),
    colour(
        "magenta",
        "orvale:magenta_dye",
        "Magenta Dye",
        "magenta_wool",
        "magenta_carpet",
        "mat_magenta",
    ),
    colour(
        "pink",
        "orvale:pink_dye",
        "Pink Dye",
        "pink_wool",
        "pink_carpet",
        "mat_pink",
    ),
];

/// How many dyes one flower (or other plain source) gives.
pub const FLOWER_YIELD: u32 = 2;

/// What gives a dye by itself: a block or material key and the colour it gives.
pub const FLOWERS: [(&str, &str); 19] = [
    ("daisy_white", "white"),
    ("yarrow", "light_gray"),
    ("daisy_pink", "pink"),
    ("poppy", "red"),
    ("rose", "red"),
    ("poppy_orange", "orange"),
    ("marigold", "orange"),
    ("flower_yellow", "yellow"),
    ("sunflower", "yellow"),
    ("flower_blue", "blue"),
    ("aster", "purple"),
    ("lavender", "purple"),
    ("heather", "magenta"),
    ("foxglove", "magenta"),
    ("clover", "lime"),
    ("bluebell", "light_blue"),
    ("cactus", "green"),
    ("orvale:coal", "black"),
    ("mushroom", "brown"),
];

/// Dyes mixed from two dyes (one of each, two dyes made), the way painters mix: the result and its two parts.
pub const MIXES: [(&str, &str, &str); 6] = [
    ("gray", "black", "white"),
    ("light_blue", "blue", "white"),
    ("cyan", "blue", "green"),
    ("purple", "blue", "red"),
    ("magenta", "purple", "pink"),
    ("orange", "red", "yellow"),
];

/// The colour called `name`.
pub fn colour_of(name: &str) -> Option<&'static Colour> {
    COLOURS.iter().find(|c| c.name == name)
}

/// The colour whose dye item is `key`.
pub fn of_dye(key: &str) -> Option<&'static Colour> {
    COLOURS.iter().find(|c| c.dye == key)
}

/// Whether `id` is a wool carpet.
pub fn is_carpet(id: terrane_core::block::BlockId) -> bool {
    crate::blocks::def(id).is_some_and(|d| carpet_sprite(d.name).is_some())
}

/// The flat sprite of a carpet block, by block name.
pub fn carpet_sprite(block_name: &str) -> Option<&'static str> {
    COLOURS
        .iter()
        .find(|c| c.carpet == block_name)
        .map(|c| c.sprite)
}

/// A colour's own rgb: the wool block's table colour.
pub fn rgb(index: usize) -> [u8; 3] {
    blocks::WOOL_DEFS[index].color
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::data;

    #[test]
    fn the_table_follows_the_wool_blocks() {
        for (i, c) in COLOURS.iter().enumerate() {
            assert_eq!(blocks::WOOL_DEFS[i].name, c.wool);
            assert_eq!(blocks::CARPET_DEFS[i].name, c.carpet);
            assert_eq!(blocks::CARPET_DEFS[i].color, blocks::WOOL_DEFS[i].color);
            assert_eq!(c.dye, format!("orvale:{}_dye", c.name));
            assert_eq!(
                c.dye_name.to_lowercase().replace(' ', "_"),
                format!("{}_dye", c.name)
            );
            let m = data::material(c.dye).expect(c.dye);
            assert_eq!(m.name, c.dye_name);
        }
    }

    #[test]
    fn every_source_and_mix_names_real_things() {
        for (src, colour) in FLOWERS {
            assert!(colour_of(colour).is_some(), "{colour}");
            let known = data::material(src).is_some() || blocks::REGISTRY.id_of(src).is_some();
            assert!(known, "{src}");
        }
        for (made, a, b) in MIXES {
            for n in [made, a, b] {
                assert!(colour_of(n).is_some(), "{n}");
            }
        }
    }

    #[test]
    fn every_colour_can_be_made() {
        for c in COLOURS.iter() {
            let direct = FLOWERS.iter().any(|(_, n)| *n == c.name);
            let mixed = MIXES.iter().any(|(m, _, _)| *m == c.name);
            assert!(direct || mixed, "{}", c.name);
        }
    }
}
