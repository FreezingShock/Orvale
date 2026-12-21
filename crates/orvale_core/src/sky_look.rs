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

/// The sky of a place with a sky of its own (a dimension): a fixed golden-hour sun and a sea of cloud below. The app reads
/// this and nothing else about the place, so the engine never names the game.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RealmSky {
    /// Unit direction toward the sun (x east, y up, z south). Fixed: the realm stays at its golden hour.
    pub sun: [f32; 3],
    /// The clock hour the light follows (morning and evening light peak near 17.5 to 18.5).
    pub hour: f32,
    /// Sky and haze tint and haze density, as `tint`.
    pub tint: [f32; 4],
    /// Height of the cloud tops, in blocks; the sea is 96 blocks thick below that.
    pub cloud_top: f32,
}

/// The realm sky of dimension `id`, or `None` for the ordinary day and night. The Garden (1) floats in a golden-hour
/// cloud sea: the sun is ahead and a little to the right of the arrival view (which faces north, -z), 12 degrees up,
/// so the whole disc shows over the island; the cloud tops stand under the island's rim.
pub fn realm(id: u32) -> Option<RealmSky> {
    (id == 1).then(|| {
        let (x, y, z) = (0.36_f32, 0.21_f32, -0.90_f32);
        let n = (x * x + y * y + z * z).sqrt();
        RealmSky {
            sun: [x / n, y / n, z / n],
            hour: 17.9,
            tint: [1.04, 0.99, 0.95, 1.7],
            cloud_top: 104.0,
        }
    })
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

    #[test]
    fn the_garden_realm_sun_stands_clear_of_the_horizon() {
        let r = realm(1).unwrap();
        let len: f32 = r.sun.iter().map(|v| v * v).sum::<f32>().sqrt();
        assert!((len - 1.0).abs() < 1e-5);
        // Higher than the sun's disc is wide (so the whole disc shows), lower than the shadow floor would need.
        assert!(r.sun[1] > 0.15 && r.sun[1] < 0.35);
        assert!(realm(0).is_none());
    }
}
