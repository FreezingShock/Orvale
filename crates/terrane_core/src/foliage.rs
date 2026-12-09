//! Ground foliage as data: grass, ferns and two flowers, each a small fine-voxel sprite.
//! A sprite is a SUB x SUB x SUB grid, one tenth of a block on each side, so a blade of grass is far
//! thinner than a block. Its base sits on the top face of one ground block.
//!
//! Which plant grows where is a pure function of the seed and one world column, so the same plant
//! comes out of any chunk, in any load order. Plants gather in patches: a low-frequency noise field
//! decides where the patches are, and a hash decides which cells inside a patch get a plant, which
//! plant, and which of its variants.
//! Generic on purpose: no landmark or story names here. The look (which plants sit where, their
//! colors) is the theme described in `docs/game/FOLIAGE.md`.
use crate::{
    noise::{fbm, hash, rand, smoothstep},
    plan::WorldPlan,
    salt,
    terrain::{grass_for, Biome, Column},
};

pub use crate::fine::{Voxel, SUB};

/// Seed for the shapes of the sprites. Changing it reshapes every sprite, so keep it fixed.
const SPRITE_SEED: u64 = 0x5EED_F011_A9E5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Plant {
    /// Tall blades, most of a block high. Open meadow.
    TallGrass,
    /// Low tufts, under half a block. Meadow, forest, autumn.
    ShortGrass,
    /// A stem with arching fronds. Forest and pine woods.
    Fern,
    /// White, pale yellow or pink petals around a gold centre. Meadow patches only.
    Daisy,
    /// Red, orange or crimson cup on a tall stem. Meadow patches only.
    Poppy,
}

pub const PLANTS: [Plant; 5] = [
    Plant::TallGrass,
    Plant::ShortGrass,
    Plant::Fern,
    Plant::Daisy,
    Plant::Poppy,
];

/// How many distinct sprites each plant has. A variant is a fixed shape; the world only picks one.
pub fn variants(plant: Plant) -> u8 {
    match plant {
        Plant::TallGrass | Plant::ShortGrass | Plant::Daisy | Plant::Poppy => 3,
        Plant::Fern => 2,
    }
}

/// One plant placed on one ground column.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Spot {
    pub plant: Plant,
    pub variant: u8,
}

/// The grass color of a biome (`terrain::grass_color`), so foliage reads as the ground under it.
pub fn tint(biome: Biome) -> [u8; 3] {
    crate::terrain::grass_color(biome)
}

/// Where foliage may grow, and what. `x` and `z` are the world block coordinates of the column, and
/// `c` is that column. Returns None for bare ground, sand, stone, snow, water, trails and landmarks.
pub fn spot(seed: u64, plan: &WorldPlan, x: i32, z: i32, c: &Column) -> Option<Spot> {
    // Only the grass the biome sets: trails, stone slopes and sand all fail this test.
    if c.height <= c.water + 1 || c.top != grass_for(c.biome) {
        return None;
    }
    let base = match c.biome {
        Biome::Meadow => 0.85,
        Biome::Forest => 0.55,
        Biome::Autumn => 0.45,
        Biome::PineForest => 0.35,
        Biome::Highland => 0.12,
        Biome::Marsh => 0.70,
        Biome::Steppe => 0.35,
        _ => return None,
    };
    if plan
        .landmarks
        .iter()
        .any(|l| ((x - l.x).pow(2) + (z - l.z).pow(2)) as f32 <= (l.radius * 1.15).powi(2))
    {
        return None;
    }
    let (fx, fz) = (x as f32, z as f32);
    // Patches: the field is near 0.5 on average, so only its high parts become grass.
    // Meadow takes a wider share of the field, so open country is grassed in drifts and not bare between them.
    let (lo, hi) = if c.biome == Biome::Meadow {
        (0.42, 0.56)
    } else {
        (0.50, 0.62)
    };
    let patch = smoothstep(
        lo,
        hi,
        fbm(seed ^ salt::FOLIAGE_PATCH, fx * 0.045, fz * 0.045, 3),
    );
    if rand(seed ^ salt::FOLIAGE_ROLL, x, z) >= base * patch {
        return None;
    }
    // Flowers come only in their own smaller patches inside the meadow.
    let flower_patch = c.biome == Biome::Meadow
        && rand(seed ^ salt::FOLIAGE_SPOT, x, z)
            < 0.45
                * smoothstep(
                    0.58,
                    0.68,
                    fbm(seed ^ salt::FOLIAGE_DENSITY, fx * 0.09, fz * 0.09, 2),
                );
    let pick = rand(seed ^ salt::FOLIAGE_PICK, x, z);
    let plant = if flower_patch {
        if pick < 0.6 {
            Plant::Daisy
        } else {
            Plant::Poppy
        }
    } else {
        match c.biome {
            Biome::Meadow => {
                if pick < 0.45 {
                    Plant::TallGrass
                } else {
                    Plant::ShortGrass
                }
            }
            Biome::Forest => {
                if pick < 0.25 {
                    Plant::Fern
                } else if pick < 0.6 {
                    Plant::ShortGrass
                } else {
                    Plant::TallGrass
                }
            }
            Biome::Autumn => {
                if pick < 0.3 {
                    Plant::Fern
                } else {
                    Plant::ShortGrass
                }
            }
            Biome::Highland | Biome::Steppe => Plant::ShortGrass,
            Biome::Marsh => Plant::TallGrass,
            Biome::PineForest => {
                if pick < 0.6 {
                    Plant::Fern
                } else {
                    Plant::ShortGrass
                }
            }
            _ => return None,
        }
    };
    let variant = (hash(seed ^ salt::FOLIAGE_VARIANT, x, z) % variants(plant) as u32) as u8;
    Some(Spot { plant, variant })
}

/// The sprite for one spot, in the colors of the biome's grass. Same spot and tint always give the same voxels.
pub fn sprite(spot: Spot, tint: [u8; 3]) -> Vec<Voxel> {
    let mut g = Grid::new();
    let mut rng = Rng::new(spot.plant, spot.variant);
    let v = spot.variant as i32;
    match spot.plant {
        Plant::TallGrass => {
            let (n, lo, hi) = [(6, 6, 9), (8, 5, 8), (5, 7, 9)][v as usize];
            blades(&mut g, &mut rng, tint, n, lo, hi);
        }
        Plant::ShortGrass => {
            let (n, lo, hi) = [(4, 2, 4), (5, 3, 4), (3, 3, 5)][v as usize];
            blades(&mut g, &mut rng, tint, n, lo, hi);
        }
        Plant::Fern => fern(&mut g, &mut rng, tint, v),
        Plant::Daisy | Plant::Poppy => flower(&mut g, &mut rng, tint, spot.plant, v),
    }
    g.voxels()
}

/// The color of the top-most voxel of a sprite: a blade tip, a fern frond, or a flower head.
/// Used for maps and thumbnails where one color per plant is enough.
pub fn dominant(voxels: &[Voxel]) -> [u8; 3] {
    voxels
        .iter()
        .max_by_key(|v| v.y)
        .map(|v| v.rgb)
        .unwrap_or([0, 0, 0])
}

/// Bunches of single-voxel blades. Each blade leans a little and gets lighter toward its tip.
fn blades(g: &mut Grid, rng: &mut Rng, tint: [u8; 3], count: i32, lo: i32, hi: i32) {
    for _ in 0..count {
        let (bx, bz) = (rng.range(3, 6), rng.range(3, 6));
        let h = rng.range(lo, hi);
        let (lx, lz) = (rng.range(-4, 4), rng.range(-4, 4));
        let jit = 0.9 + 0.2 * rng.below(100) as f32 / 100.0;
        for t in 0..h {
            // The blade bends outward toward the top: the offset grows with t squared.
            let (sx, sz) = (lx * t * t / (2 * h * h), lz * t * t / (2 * h * h));
            let k = (0.8 + 0.35 * t as f32 / h as f32) * jit;
            g.put(bx + sx, t, bz + sz, scale(tint, k));
        }
    }
}

/// A short stem with fronds that arch out and down, each frond with side leaflets.
fn fern(g: &mut Grid, rng: &mut Rng, tint: [u8; 3], v: i32) {
    let (cx, cz) = (rng.range(4, 5), rng.range(4, 5));
    let stem_h = 3 + v;
    let fronds = 5 + 2 * v;
    let turn = rng.below(360) as f32 * std::f32::consts::PI / 180.0;
    for t in 0..stem_h {
        g.put(cx, t, cz, scale(tint, 0.75));
    }
    for f in 0..fronds {
        let a = turn + f as f32 * std::f32::consts::TAU / fronds as f32;
        let (dx, dz) = (a.cos(), a.sin());
        for s in 1..=4 {
            let x = cx + (dx * s as f32).round() as i32;
            let z = cz + (dz * s as f32).round() as i32;
            let y = stem_h + 2 - s;
            let col = scale(tint, 0.85 + 0.05 * s as f32);
            g.put(x, y, z, col);
            if s >= 2 {
                let (px, pz) = ((-dz).round() as i32, dx.round() as i32);
                g.put(x + px, y, z + pz, scale(col, 0.9));
            }
        }
    }
}

/// A green stem with two leaves and a head. Daisies have a ring of petals; poppies a cup of four.
fn flower(g: &mut Grid, rng: &mut Rng, tint: [u8; 3], plant: Plant, v: i32) {
    let (bx, bz) = (rng.range(3, 6), rng.range(3, 6));
    let h = if plant == Plant::Poppy { 6 + v } else { 4 + v };
    for t in 0..h {
        g.put(bx, t, bz, scale(tint, 0.9));
    }
    g.put(bx - 1, 1, bz, scale(tint, 0.8));
    g.put(bx + 1, 2, bz, scale(tint, 1.0));
    match plant {
        Plant::Daisy => {
            let petal = [[246, 244, 236], [248, 228, 120], [240, 170, 200]][v as usize];
            for dx in -1..=1 {
                for dz in -1..=1 {
                    if dx != 0 || dz != 0 {
                        g.put(bx + dx, h, bz + dz, petal);
                    }
                }
            }
            g.put(bx, h, bz, [236, 190, 60]);
        }
        _ => {
            let red = [[222, 64, 48], [236, 116, 44], [196, 58, 96]][v as usize];
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                g.put(bx + dx, h, bz + dz, red);
            }
            g.put(bx, h, bz, [40, 28, 30]);
            g.put(bx, h + 1, bz, red);
        }
    }
}

/// Scale a color by k. Used for shade: below 1 is darker, above 1 is lighter. Never black: k stays near 1.
fn scale(c: [u8; 3], k: f32) -> [u8; 3] {
    [
        (c[0] as f32 * k).min(255.0) as u8,
        (c[1] as f32 * k).min(255.0) as u8,
        (c[2] as f32 * k).min(255.0) as u8,
    ]
}

/// A SUB x SUB x SUB box of optional colors. Later writes to a voxel replace earlier ones.
struct Grid {
    cells: Vec<Option<[u8; 3]>>,
}

impl Grid {
    fn new() -> Self {
        Grid {
            cells: vec![None; SUB * SUB * SUB],
        }
    }
    fn put(&mut self, x: i32, y: i32, z: i32, rgb: [u8; 3]) {
        let s = SUB as i32;
        if (0..s).contains(&x) && (0..s).contains(&y) && (0..s).contains(&z) {
            self.cells[x as usize + z as usize * SUB + y as usize * SUB * SUB] = Some(rgb);
        }
    }
    fn voxels(&self) -> Vec<Voxel> {
        let mut out = Vec::new();
        for y in 0..SUB {
            for z in 0..SUB {
                for x in 0..SUB {
                    if let Some(rgb) = self.cells[x + z * SUB + y * SUB * SUB] {
                        out.push(Voxel {
                            x: x as u8,
                            y: y as u8,
                            z: z as u8,
                            rgb,
                        });
                    }
                }
            }
        }
        out
    }
}

/// A small deterministic stream for sprite shapes. The same plant and variant always draw the same numbers.
struct Rng {
    key: i32,
    n: i32,
}

impl Rng {
    fn new(plant: Plant, variant: u8) -> Self {
        Rng {
            key: plant as i32 * 16 + variant as i32,
            n: 0,
        }
    }
    /// A value in 0..n.
    fn below(&mut self, n: u32) -> u32 {
        self.n += 1;
        hash(SPRITE_SEED, self.n, self.key) % n
    }
    /// A value in lo..=hi.
    fn range(&mut self, lo: i32, hi: i32) -> i32 {
        lo + self.below((hi - lo + 1) as u32) as i32
    }
}
