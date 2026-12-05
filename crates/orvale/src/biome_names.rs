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
        Biome::PineForest => "Pine forest",
        Biome::Autumn => "Autumn woods",
        Biome::Desert => "Desert",
        Biome::Snow => "Snow",
        Biome::Highland => "Highland",
        Biome::Marsh => "Marsh",
        Biome::Steppe => "Steppe",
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
