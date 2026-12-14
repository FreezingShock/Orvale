//! The names the game shows for a biome, such as in the debug panel. The world's biome table is in `terrane_core`;
//! this is only the words, so the engine stays free of them.
use terrane_core::terrain::Biome;

/// The name of a biome, as the player reads it.
pub fn name(biome: Biome) -> &'static str {
    match biome {
        Biome::Ocean => "Ocean",
        Biome::Beach => "Beach",
        Biome::Meadow => "Meadow",
        Biome::Forest => "Forest",
        Biome::PineForest => "Pine Forest",
        Biome::Autumn => "Autumn Woods",
        Biome::Desert => "Desert",
        Biome::Snow => "Snow",
        Biome::Highland => "Highland",
        Biome::Marsh => "Marsh",
        Biome::Steppe => "Steppe",
        Biome::MapleSpruce => "Maple Spruce Forest",
        Biome::Cherry => "Cherry Blossom Forest",
        Biome::OldGrowth => "Old Growth Spruce Forest",
    }
}

#[cfg(test)]
mod tests {
    use super::name;
    use terrane_core::terrain::Biome;

    #[test]
    fn every_biome_has_a_name() {
        for b in [
            Biome::Ocean,
            Biome::Beach,
            Biome::Meadow,
            Biome::Forest,
            Biome::PineForest,
            Biome::Autumn,
            Biome::Desert,
            Biome::Snow,
            Biome::Highland,
            Biome::Marsh,
            Biome::Steppe,
        ] {
            assert!(!name(b).is_empty());
        }
    }
}

/// The colour a biome's card wears: its plate border, flanking lines and name. Each is a bright enough hue to read
/// on the dark plate (`theme::NIGHT`), and the set stays inside the Orvale look (sunset tones, blue-purple shade).
pub fn color(biome: Biome) -> crate::theme::Rgb {
    match biome {
        Biome::Ocean => [0x4F, 0x9F, 0xD0],
        Biome::Beach => [0xE8, 0xCB, 0x8C],
        Biome::Meadow => [0xA3, 0xCC, 0x5E],
        Biome::Forest => [0x5C, 0xA8, 0x6A],
        Biome::PineForest => [0x3E, 0x9A, 0x8A],
        Biome::Autumn => [0xE0, 0x84, 0x3E],
        Biome::Desert => [0xEC, 0xB8, 0x52],
        Biome::Snow => [0xCF, 0xEA, 0xF8],
        Biome::Highland => [0x9E, 0x92, 0xD4],
        Biome::Marsh => [0x8A, 0xA0, 0x6E],
        Biome::Steppe => [0xC4, 0xA0, 0x72],
        Biome::MapleSpruce => [0xE0, 0x5A, 0x52],
        Biome::Cherry => [0xF2, 0xA8, 0xC8],
        Biome::OldGrowth => [0x3C, 0x86, 0x6A],
    }
}
