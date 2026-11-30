//! Height, climate and biome for any column in the world, with landmarks and trails blended in.
use crate::{block::Block, noise::*, plan::WorldPlan, SEA};

/// The ground block of a biome. Trees take their leaf color from the same block, so a forest's
/// leaves match the grass beside them.
pub fn grass_for(biome: Biome) -> Block {
    match biome {
        Biome::Ocean | Biome::Beach | Biome::Desert => Block::Sand,
        Biome::Snow => Block::Snow,
        Biome::Forest => Block::ForestGrass,
        Biome::Autumn => Block::OliveGrass,
        Biome::PineForest => Block::PineGrass,
        Biome::Meadow => Block::Grass,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Biome {
    Ocean,
    Beach,
    Meadow,
    Forest,
    PineForest,
    Autumn,
    Desert,
    Snow,
}
pub const BIOME_COUNT: usize = 8;

/// Raw land height before landmarks touch it. Continents, hills, and ridged mountains inland.
pub fn base_height(seed: u64, x: f32, z: f32) -> f32 {
    base_parts(seed, x, z).0
}
/// Raw height and the hill noise it is built from. `height` reuses the hill noise instead of computing it twice.
pub fn base_parts(seed: u64, x: f32, z: f32) -> (f32, f32) {
    // Bend the coordinates first so coasts and ranges meander instead of forming round blobs.
    let (wx, wz) = (
        x + (fbm(seed ^ 5, x * 0.0019, z * 0.0019, 2) - 0.5) * 300.0,
        z + (fbm(seed ^ 6, x * 0.0019, z * 0.0019, 2) - 0.5) * 300.0,
    );
    let cont = fbm(seed, wx * 0.0011, wz * 0.0011, 4);
    let hills = fbm(seed ^ 1, x * 0.008, z * 0.008, 4);
    let ridge = 1.0 - (value(seed ^ 2, wx * 0.0021, wz * 0.0021) * 2.0 - 1.0).abs();
    let mountains = smoothstep(0.52, 0.70, cont);
    let h = SEA as f32
        + (cont - 0.43) * 130.0
        + (hills - 0.5) * 24.0 * (0.4 + mountains)
        + mountains * ridge * ridge * 120.0
        + (fbm(seed ^ 3, x * 0.035, z * 0.035, 2) - 0.5) * 5.0 * (0.25 + mountains);
    (h, hills)
}
#[derive(Clone, Copy)]
pub struct Column {
    pub height: i32,
    /// Lowest fine ground under this column. Equal to `height` at level 0. A coarse cell is water
    /// if any fine column under it is under water, so the water test uses this value.
    pub low: i32,
    pub top: Block,
    pub biome: Biome,
    pub tree_density: f32,
}

pub struct Terrain {
    pub plan: std::sync::Arc<WorldPlan>,
}
impl Terrain {
    pub fn height(&self, x: f32, z: f32) -> (f32, bool) {
        let seed = self.plan.seed;
        let (base, hills) = base_parts(seed, x, z);
        let mut h = base;
        // Trails: level the small bumps so a path is walkable. The big shape of the land stays.
        let td = self.plan.trail_distance(x, z);
        let on_trail = td < 2.5 && h > SEA as f32 + 0.5;
        if td < 12.0 {
            let smooth = h - (hills - fbm(seed ^ 1, x * 0.008, z * 0.008, 1)) * 24.0;
            h += (smooth - h) * (1.0 - smoothstep(2.0, 12.0, td));
        }
        // Landmarks: pull the ground to the height the structure needs, fading out with distance.
        for lm in &self.plan.landmarks {
            let (dx, dz) = (x - lm.x as f32, z - lm.z as f32);
            let reach = lm.radius * 2.4;
            if dx.abs() > reach || dz.abs() > reach {
                continue;
            }
            let d = (dx * dx + dz * dz).sqrt() / lm.radius;
            let w = 1.0 - smoothstep(1.0, 2.4, d);
            h += (lm.ground - h) * w;
        }
        (h, on_trail)
    }
    pub fn column(&self, x: i32, z: i32, slope: i32) -> Column {
        let (h, t) = self.height(x as f32, z as f32);
        self.column_with(x, z, h, t, slope)
    }
    /// `slope` is the steepest height difference to a neighbouring column, in blocks per block.
    pub fn column_with(&self, x: i32, z: i32, h: f32, on_trail: bool, slope: i32) -> Column {
        let seed = self.plan.seed;
        let (xf, zf) = (x as f32, z as f32);
        let height = h.floor() as i32;
        let above = height - SEA;
        let temp = fbm(seed ^ 10, xf * 0.0014, zf * 0.0014, 3) - above.max(0) as f32 / 400.0;
        let moist = fbm(seed ^ 11, xf * 0.0017, zf * 0.0017, 3);
        let autumn = fbm(seed ^ 12, xf * 0.003, zf * 0.003, 2) > 0.63;
        let biome = if above < 0 {
            Biome::Ocean
        } else if above <= 2 {
            Biome::Beach
        } else if temp < 0.26 {
            Biome::Snow
        } else if temp > 0.60 && moist < 0.42 {
            Biome::Desert
        } else if moist > 0.45 {
            if temp < 0.40 {
                Biome::PineForest
            } else if autumn {
                Biome::Autumn
            } else {
                Biome::Forest
            }
        } else {
            Biome::Meadow
        };
        let top = if on_trail {
            Block::Path
        } else if slope >= 3 && above > 2 {
            if above > 90 {
                Block::DarkStone
            } else {
                Block::Stone
            }
        } else {
            grass_for(biome)
        };
        let tree_density = if on_trail || slope >= 3 {
            0.0
        } else {
            match biome {
                Biome::Forest | Biome::Autumn => 0.75,
                Biome::PineForest => 0.85,
                Biome::Meadow => 0.10,
                Biome::Snow => 0.18,
                _ => 0.0,
            }
        };
        Column {
            height,
            low: height,
            top,
            biome,
            tree_density,
        }
    }
}
