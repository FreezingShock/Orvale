//! The Orvale look of the sky per biome: a tint on the sky, the fog and the ambient light, and how thick the
//! haze is. Kept small so the sky reads as one world; the tint only nudges each place toward its mood.
use terrane_core::terrain::Biome;

/// Tint (r, g, b, around 1.0) and haze density scale (1.0 normal) for the sky over `biome`.
pub fn tint(biome: Biome) -> [f32; 4] {
    match biome {
        // Dusty and warm, a thicker low haze.
        Biome::Desert => [1.06, 0.98, 0.86, 1.4],
        Biome::Steppe => [1.03, 1.0, 0.92, 1.15],
        // Thin, cool and clear air up high.
        Biome::Highland => [0.94, 1.0, 1.08, 0.65],
        Biome::Snow => [0.95, 0.99, 1.08, 0.8],
        // Green-grey haze over wet ground.
        Biome::Marsh => [0.93, 1.02, 0.97, 1.7],
        // Sea blue over the water and the beach.
        Biome::Ocean | Biome::Beach => [0.96, 1.02, 1.06, 1.0],
        // Warm amber light in the autumn woods; a cooler green shade under pines.
        Biome::Autumn => [1.04, 0.99, 0.93, 1.1],
        Biome::PineForest => [0.96, 1.0, 1.02, 1.1],
        Biome::Forest => [1.0, 1.0, 0.97, 1.05],
        Biome::Meadow => [1.0, 1.0, 1.0, 1.0],
        // Cool, crisp air in the maple-spruce wood; a soft rose haze in the blossom groves.
        Biome::MapleSpruce => [0.99, 0.99, 1.0, 1.1],
        Biome::Cherry => [1.04, 0.98, 1.02, 1.15],
        // Deep shade and a cool, damp haze under the giants.
        Biome::OldGrowth => [0.97, 0.99, 1.0, 1.2],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tints_stay_near_neutral() {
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
            let t = tint(b);
            assert!(t[..3].iter().all(|c| (0.85..=1.1).contains(c)), "{b:?}");
            assert!((0.5..=2.0).contains(&t[3]));
        }
    }
}
