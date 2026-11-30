//! Turns the world plan into blocks, one chunk at a time, at any level of detail.
//! A chunk never looks at another chunk, so chunks can be generated in any order or in parallel.
use crate::{
    block::Block as B,
    chunk::{idx, Chunk},
    noise::rand,
    plan::{Kind, Landmark, WorldPlan},
    terrain::{Biome, Column, Terrain},
    ChunkPos, CS, CS3, SEA,
};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

pub struct Generator {
    pub terrain: Terrain,
    columns: Mutex<HashMap<(u8, i32, i32), Arc<Vec<Column>>>>,
}
impl Generator {
    pub fn new(plan: Arc<WorldPlan>) -> Self {
        Self {
            terrain: Terrain { plan },
            columns: Mutex::new(HashMap::new()),
        }
    }
    /// The 32x32 columns under a chunk. Shared by every chunk stacked above the same ground.
    pub fn columns(&self, lod: u8, cx: i32, cz: i32) -> Arc<Vec<Column>> {
        if let Some(c) = self.columns.lock().unwrap().get(&(lod, cx, cz)) {
            return c.clone();
        }
        let cell = 1i32 << lod;
        let (ox, oz) = (cx * CS as i32 * cell, cz * CS as i32 * cell);
        let n = CS + 2;
        let mut hs = vec![(0f32, false); n * n];
        for k in 0..n {
            for i in 0..n {
                hs[i + k * n] = self.terrain.height(
                    (ox + (i as i32 - 1) * cell + cell / 2) as f32,
                    (oz + (k as i32 - 1) * cell + cell / 2) as f32,
                );
            }
        }
        let mut cols = Vec::with_capacity(CS * CS);
        for k in 1..=CS {
            for i in 1..=CS {
                let (h, trail) = hs[i + k * n];
                let d = |a: usize| (hs[a].0 - h).abs();
                let slope = (d(i - 1 + k * n)
                    .max(d(i + 1 + k * n))
                    .max(d(i + (k - 1) * n))
                    .max(d(i + (k + 1) * n))
                    / cell as f32)
                    .round() as i32;
                cols.push(self.terrain.column_with(
                    ox + (i as i32 - 1) * cell + cell / 2,
                    oz + (k as i32 - 1) * cell + cell / 2,
                    h,
                    trail,
                    slope,
                ));
            }
        }
        let cols = Arc::new(cols);
        let mut map = self.columns.lock().unwrap();
        if map.len() > 512 {
            map.clear();
        }
        map.insert((lod, cx, cz), cols.clone());
        cols
    }
    pub fn generate(&self, pos: ChunkPos) -> Chunk {
        let cell = pos.cell();
        let (ox, oy, oz) = pos.origin();
        let span = CS as i32 * cell;
        let plan = &self.terrain.plan;
        let cols = self.columns(pos.lod, pos.x, pos.z);
        let (lo, hi) = cols.iter().fold((i32::MAX, i32::MIN), |(a, b), c| {
            (a.min(c.height), b.max(c.height))
        });
        let near: Vec<&Landmark> = plan
            .landmarks
            .iter()
            .filter(|l| {
                let r = l.radius as i32 + 2;
                l.x + r >= ox
                    && l.x - r < ox + span
                    && l.z + r >= oz
                    && l.z - r < oz + span
                    && oy < l.ground as i32 + 80
                    && oy + span > l.ground as i32 - 2
            })
            .collect();
        if near.is_empty() {
            // cheap exits: all sky, or all deep rock
            if oy > hi.max(SEA) + 16 {
                return Chunk::uniform(B::Air as u8);
            }
            if oy + span < lo - 4 * cell {
                return Chunk::uniform(B::Stone as u8);
            }
        }
        let mut d = vec![0u8; CS3];
        for k in 0..CS {
            for i in 0..CS {
                let c = &cols[i + k * CS];
                let under = match c.top {
                    B::Sand => B::Sand,
                    B::Stone | B::DarkStone => c.top,
                    _ => B::Dirt,
                };
                for j in 0..CS {
                    let y = oy + j as i32 * cell;
                    d[idx(i, j, k)] = if y > c.height {
                        if y <= SEA {
                            B::Water
                        } else {
                            B::Air
                        }
                    } else if y + cell > c.height {
                        c.top
                    } else if y + 4 * cell > c.height {
                        under
                    } else {
                        B::Stone
                    } as u8;
                }
                // Far away, a forest is drawn as a few leaf cells on top of the ground instead of single trees.
                if pos.lod > 0
                    && c.height > SEA
                    && rand(
                        plan.seed ^ 0x7EE,
                        ox + i as i32 * cell,
                        oz + k as i32 * cell,
                    ) < c.tree_density * 0.7
                {
                    let leaf = leaf_for(c.biome);
                    let tall = (8 / cell).max(1);
                    for j in 0..CS {
                        let y = oy + j as i32 * cell;
                        if y > c.height && y <= c.height + tall * cell {
                            d[idx(i, j, k)] = leaf as u8;
                        }
                    }
                }
            }
        }
        for lm in &near {
            for k in 0..CS {
                for i in 0..CS {
                    let (dx, dz) = (
                        ox + i as i32 * cell + cell / 2 - lm.x,
                        oz + k as i32 * cell + cell / 2 - lm.z,
                    );
                    if (dx * dx + dz * dz) as f32 > (lm.radius + 2.0).powi(2) {
                        continue;
                    }
                    for j in 0..CS {
                        let dy = oy + j as i32 * cell + cell / 2 - lm.ground as i32;
                        if let Some(b) = landmark_block(lm.kind, dx, dy, dz, plan.seed) {
                            d[idx(i, j, k)] = b as u8;
                        }
                    }
                }
            }
        }
        if pos.lod == 0 {
            self.plant_trees(&mut d, ox, oy, oz);
        }
        Chunk::from_dense(&d)
    }
    /// One possible tree per 7x7 cell of ground. Position and size come from the cell's hash,
    /// so a tree that straddles two chunks comes out identical from both sides.
    fn plant_trees(&self, d: &mut [u8], ox: i32, oy: i32, oz: i32) {
        const G: i32 = 7;
        let plan = &self.terrain.plan;
        let seed = plan.seed;
        for gz in (oz - 6).div_euclid(G)..=(oz + CS as i32 + 6).div_euclid(G) {
            for gx in (ox - 6).div_euclid(G)..=(ox + CS as i32 + 6).div_euclid(G) {
                let (tx, tz) = (
                    gx * G + (rand(seed ^ 0x51, gx, gz) * G as f32) as i32,
                    gz * G + (rand(seed ^ 0x52, gx, gz) * G as f32) as i32,
                );
                let c = self.terrain.column(tx, tz, 0);
                let r = rand(seed ^ 0x53, gx, gz);
                if r >= c.tree_density
                    || c.height <= SEA + 2
                    || c.height + 22 < oy
                    || c.height > oy + CS as i32
                {
                    continue;
                }
                if plan.landmarks.iter().any(|l| {
                    ((tx - l.x).pow(2) + (tz - l.z).pow(2)) as f32 <= (l.radius * 1.15).powi(2)
                }) {
                    continue;
                }
                let mut put = |x: i32, y: i32, z: i32, b: B| {
                    let (i, j, k) = (x - ox, y - oy, z - oz);
                    if i >= 0
                        && j >= 0
                        && k >= 0
                        && (i as usize) < CS
                        && (j as usize) < CS
                        && (k as usize) < CS
                    {
                        let a = idx(i as usize, j as usize, k as usize);
                        if d[a] == 0 || b == B::Trunk {
                            d[a] = b as u8;
                        }
                    }
                };
                let base = c.height;
                let size = (r / c.tree_density.max(0.01) * 5.0) as i32;
                if matches!(c.biome, Biome::PineForest | Biome::Snow) {
                    let th = 7 + size;
                    for y in 1..=th {
                        put(tx, base + y, tz, B::Trunk);
                    }
                    for (n, y) in (3..=th + 1).enumerate() {
                        let wide = 3 - (n as i32 * 3) / (th - 1);
                        let rad = if n % 2 == 1 { wide - 1 } else { wide }.max(1);
                        for a in -rad..=rad {
                            for b in -rad..=rad {
                                if a.abs() + b.abs() <= rad + 1 {
                                    put(tx + a, base + y, tz + b, B::PineLeaf);
                                }
                            }
                        }
                    }
                    put(tx, base + th + 2, tz, B::PineLeaf);
                } else {
                    let th = 4 + size % 3;
                    for y in 1..=th {
                        put(tx, base + y, tz, B::Trunk);
                    }
                    let (m1, m2) = if c.biome == Biome::Autumn {
                        (B::AutumnLeaf, B::GoldLeaf)
                    } else {
                        (B::Leaf, B::LightLeaf)
                    };
                    for y in -2i32..=2 {
                        for a in -3i32..=3 {
                            for b in -3i32..=3 {
                                if ((a * a + b * b) as f32) / 9.6 + ((y * y) as f32) / 4.6 <= 1.0 {
                                    put(
                                        tx + a,
                                        base + th + 2 + y,
                                        tz + b,
                                        if rand(seed ^ 0x54, tx + a + y * 7, tz + b - y * 3) < 0.3 {
                                            m2
                                        } else {
                                            m1
                                        },
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
fn leaf_for(b: Biome) -> B {
    match b {
        Biome::PineForest | Biome::Snow => B::PineLeaf,
        Biome::Autumn => B::AutumnLeaf,
        _ => B::Leaf,
    }
}

/// The shape of each landmark as a function: given an offset from its centre at ground level,
/// which block is there? Works at any level of detail because it can be sampled at any spacing.
pub fn landmark_block(kind: Kind, dx: i32, dy: i32, dz: i32, seed: u64) -> Option<B> {
    let r = ((dx * dx + dz * dz) as f32).sqrt();
    let y = dy as f32;
    let sq = dx.abs().max(dz.abs());
    let slot = |n: f32| {
        let a = (dz as f32).atan2(dx as f32) / std::f32::consts::TAU * n;
        a - a.floor()
    };
    match kind {
        Kind::SpawnPlaza => {
            if dy == 0 && r < 30.0 {
                return Some(
                    if (r > 12.0 && r < 14.0) || (slot(8.0) < 0.06 && r > 14.0) {
                        B::Marble
                    } else {
                        B::Cobble
                    },
                );
            }
            if dy >= 1 && dy <= 3 && r < 4.5 {
                return Some(B::Marble);
            }
            if dy >= 4 && dy <= 9 && r < 4.5 - (y - 3.0) * 0.6 {
                return Some(B::Stone);
            } // the cairn at the centre
            if dy == 10 && r < 1.0 {
                return Some(B::Lantern);
            }
            for q in 0..8 {
                let a = q as f32 * std::f32::consts::FRAC_PI_4 + 0.39;
                if dx == (a.cos() * 22.0).round() as i32 && dz == (a.sin() * 22.0).round() as i32 {
                    if dy >= 1 && dy <= 4 {
                        return Some(B::Plank);
                    }
                    if dy == 5 {
                        return Some(B::Lantern);
                    }
                }
            }
            for (hx, hz) in [(34, 0), (-34, 0), (0, 34), (0, -34)] {
                let (lx, lz) = ((dx - hx).abs(), (dz - hz).abs());
                let m = lx.max(lz);
                if m <= 4
                    && dy >= 1
                    && dy <= 4
                    && m == 4
                    && !(dy <= 3 && lx.min(lz) == 0 && ((dx - hx) * hx + (dz - hz) * hz) < 0)
                {
                    return Some(B::Plank);
                }
                if dy >= 5 && dy <= 8 && m <= 5 - (dy - 5) * 3 / 2 {
                    return Some(B::DarkStone);
                }
            }
            None
        }
        Kind::WatchTower => {
            if dy >= 1 && dy <= 3 && r <= 8.0 {
                return Some(B::Cobble);
            }
            if dy >= 1 && dy <= 44 && r <= 6.0 && r > 4.2 {
                return Some(B::Stone);
            }
            if dy == 44 && r <= 6.0 {
                return Some(B::Plank);
            }
            if dy >= 45 && dy <= 46 && r <= 7.0 && r > 5.2 && slot(12.0) < 0.5 {
                return Some(B::Stone);
            }
            if dy == 45 && r < 1.0 {
                return Some(B::Lantern);
            }
            None
        }
        Kind::GreatArch => {
            let rr = ((dx * dx + dy * dy) as f32).sqrt();
            if dy >= 1 && dz.abs() <= 3 && rr >= 17.0 && rr <= 21.0 {
                Some(B::Marble)
            } else {
                None
            }
        }
        Kind::ElderTree => {
            if dy >= 1 && dy <= 3 && r <= 7.0 - y {
                return Some(B::Trunk);
            }
            if dy >= 1 && dy <= 46 && r <= 4.0 - y * 0.03 {
                return Some(B::Trunk);
            }
            if (r / 22.0).powi(2) + ((y - 52.0) / 14.0).powi(2) <= 1.0 {
                return Some(if rand(seed ^ 0xE1, dx + dy * 5, dz - dy * 3) < 0.3 {
                    B::LightLeaf
                } else {
                    B::Leaf
                });
            }
            None
        }
        Kind::StoneRing => {
            if dy >= 1 && dy <= 2 && r < 3.0 {
                return Some(B::Marble);
            }
            if (r - 18.0).abs() <= 1.6 {
                if dy >= 1 && dy <= 9 && slot(10.0) < 0.32 {
                    return Some(B::DarkStone);
                }
                if dy >= 10 && dy <= 11 {
                    return Some(B::Stone);
                }
            }
            None
        }
        Kind::Ziggurat => {
            if dy >= 1 && dy <= 32 && sq <= 36 - ((dy - 1) / 4) * 4 {
                return Some(if (dy - 1) % 4 == 3 {
                    B::Marble
                } else {
                    B::Sand
                });
            }
            if dy >= 33 && dy <= 36 && sq <= 2 {
                return Some(if dy == 36 { B::Lantern } else { B::Marble });
            }
            None
        }
        Kind::Lighthouse => {
            if dy >= 1 && dy <= 50 && r <= 5.5 - y * 0.04 {
                return Some(if (dy / 8) % 2 == 0 {
                    B::Marble
                } else {
                    B::Cobble
                });
            }
            if dy >= 51 && dy <= 54 && r <= 2.5 {
                return Some(B::Lantern);
            }
            if dy == 55 && r <= 4.0 {
                return Some(B::DarkStone);
            }
            None
        }
        Kind::Obelisk => {
            if dy >= 1 && dy <= 2 && sq <= 6 {
                return Some(B::Marble);
            }
            if dy >= 3 && dy <= 60 && sq <= 3 - dy / 24 {
                return Some(B::DarkStone);
            }
            if dy == 61 && sq == 0 {
                return Some(B::Lantern);
            }
            None
        }
    }
}
