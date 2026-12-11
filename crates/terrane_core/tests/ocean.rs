//! The ocean and its islands: deterministic, load-order independent, sea level 47, shaped islands with
//! beaches, sea-floor bands, plausible island frequency, and no seams across chunk borders.
use std::{collections::HashMap, sync::Arc};
use terrane_core::{
    block::Block,
    gen::Generator,
    plan::WorldPlan,
    terrain::{Biome, Column},
    CS, SEA,
};

const SEEDS: [u64; 4] = [7, 2026, 1, 42];

fn generator(seed: u64) -> Generator {
    Generator::new(Arc::new(WorldPlan::new(seed)))
}

/// Land is anything at or above sea level; water is anything below it.
fn is_land(h: i32) -> bool {
    h >= SEA
}

/// True when (x, z) is inside a landmark's footprint. Landmarks have their own flat ground, so the island
/// shape rules do not apply there.
fn near_landmark(plan: &WorldPlan, x: i32, z: i32) -> bool {
    plan.landmarks
        .iter()
        .any(|lm| lm.rim_distance(x as f32, z as f32) < lm.radius * 1.6)
}

/// Heights and biomes on a square grid of step `step`, centred on the origin with half-width `r`.
struct Grid {
    n: usize,
    step: i32,
    r: i32,
    h: Vec<i32>,
    wet: Vec<i32>,
    biome: Vec<Biome>,
    top: Vec<Block>,
}

impl Grid {
    fn new(g: &Generator, r: i32, step: i32) -> Grid {
        let n = (2 * r / step) as usize;
        let (mut h, mut wet, mut biome, mut top) = (
            Vec::with_capacity(n * n),
            Vec::new(),
            Vec::new(),
            Vec::new(),
        );
        for j in 0..n {
            for i in 0..n {
                let x = -r + i as i32 * step;
                let z = -r + j as i32 * step;
                let c = g.terrain.column(x, z, 0);
                h.push(c.height);
                wet.push(c.water);
                biome.push(c.biome);
                top.push(c.top);
            }
        }
        Grid {
            n,
            step,
            r,
            h,
            wet,
            biome,
            top,
        }
    }
    fn at(&self, i: usize, j: usize) -> i32 {
        self.h[j * self.n + i]
    }
    fn xz_of(&self, k: usize) -> (i32, i32) {
        self.xz(k % self.n, k / self.n)
    }
    fn xz(&self, i: usize, j: usize) -> (i32, i32) {
        (
            -self.r + i as i32 * self.step,
            -self.r + j as i32 * self.step,
        )
    }
    /// Connected land components (4-neighbour), each as a list of cell indices.
    fn land_components(&self, plan: &WorldPlan) -> Vec<Vec<usize>> {
        let mut seen = vec![false; self.n * self.n];
        let mut out = Vec::new();
        for s in 0..self.n * self.n {
            if seen[s] || !is_land(self.h[s]) {
                continue;
            }
            seen[s] = true;
            let mut stack = vec![s];
            let mut cells = Vec::new();
            while let Some(p) = stack.pop() {
                cells.push(p);
                let (i, j) = (p % self.n, p / self.n);
                let (x, z) = self.xz(i, j);
                if near_landmark(plan, x, z) {
                    continue;
                }
                for (di, dj) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                    let (qi, qj) = (i as i32 + di, j as i32 + dj);
                    if qi < 0 || qj < 0 || qi >= self.n as i32 || qj >= self.n as i32 {
                        continue;
                    }
                    let q = qj as usize * self.n + qi as usize;
                    if !seen[q] && is_land(self.h[q]) {
                        seen[q] = true;
                        stack.push(q);
                    }
                }
            }
            out.push(cells);
        }
        out
    }
}

#[test]
fn sea_level_is_47() {
    assert_eq!(SEA, 47, "the sea level is fixed at 47 (water top 48)");
}

#[test]
fn ocean_is_deterministic_across_generators() {
    for seed in SEEDS {
        let (a, b) = (generator(seed), generator(seed));
        for z in (-600..600).step_by(7) {
            for x in (-600..600).step_by(7) {
                assert_eq!(
                    a.terrain.column(x, z, 1),
                    b.terrain.column(x, z, 1),
                    "seed {seed} at ({x}, {z})"
                );
            }
        }
    }
}

#[test]
fn chunks_do_not_depend_on_load_order() {
    for seed in SEEDS {
        let chunks: Vec<(i32, i32)> = (-12..=12)
            .step_by(3)
            .flat_map(|cz| (-12..=12).step_by(3).map(move |cx| (cx, cz)))
            .collect();
        let forward = generator(seed);
        let reverse = generator(seed);
        let mut fwd: HashMap<(i32, i32), Arc<Vec<Column>>> = HashMap::new();
        for &(cx, cz) in &chunks {
            fwd.insert((cx, cz), forward.columns(0, cx, cz));
        }
        for &(cx, cz) in chunks.iter().rev() {
            let got = reverse.columns(0, cx, cz);
            assert_eq!(*got, *fwd[&(cx, cz)], "seed {seed} chunk ({cx}, {cz})");
        }
        // A fresh generator asked for one chunk alone must match the chunk built in sequence.
        let solo = generator(seed);
        assert_eq!(
            *solo.columns(0, 0, 0),
            *fwd[&(0, 0)],
            "seed {seed} solo chunk (0, 0)"
        );
    }
}

#[test]
fn underwater_is_ocean_with_seabed_material() {
    for seed in SEEDS {
        let g = generator(seed);
        let grid = Grid::new(&g, 900, 6);
        for k in 0..grid.h.len() {
            let h = grid.h[k];
            // Sea water only: a lake or river bed sunk under the sea's level is not Ocean (it keeps its land biome).
            let water = h < SEA && grid.wet[k] <= SEA;
            assert_eq!(
                water,
                grid.biome[k] == Biome::Ocean,
                "seed {seed}: sea water and Ocean biome disagree at height {h}"
            );
            if water {
                let (x, z) = grid.xz_of(k);
                if near_landmark(&g.terrain.plan, x, z) {
                    continue;
                }
                assert!(
                    matches!(grid.top[k], Block::Sand | Block::Gravel | Block::Clay),
                    "seed {seed}: seabed at height {h} is {:?}, not sand, gravel or clay",
                    grid.top[k]
                );
            }
        }
    }
}

#[test]
fn shore_is_beach_then_land() {
    for seed in SEEDS {
        let g = generator(seed);
        let grid = Grid::new(&g, 900, 4);
        for j in 0..grid.n {
            for i in 0..grid.n {
                let h = grid.at(i, j);
                let (x, z) = grid.xz(i, j);
                if near_landmark(&g.terrain.plan, x, z) {
                    continue;
                }
                // Land in the first three blocks above the sea is beach on the coast, and sand lines the water edge.
                // A river bank is low too, but cut from higher ground, so it keeps the country's biome (7 Dec 2026).
                // Beach is the strip within about six blocks of the real ocean (10 Dec 2026): low ground farther out is
                // the land biome, even at the sea's level.
                let coast = terrane_core::terrain::coarse_height(seed, x as f32, z as f32)
                    < (SEA + 4) as f32
                    && terrane_core::terrain::near_ocean(seed, x as f32, z as f32);
                if is_land(h) && h <= SEA + 2 && coast {
                    assert_eq!(
                        grid.biome[j * grid.n + i],
                        Biome::Beach,
                        "seed {seed} at ({x}, {z}): height {h} above the sea is not beach"
                    );
                }
            }
        }
    }
}

#[test]
fn islands_are_shaped_not_flat_plates() {
    for seed in SEEDS {
        let g = generator(seed);
        let grid = Grid::new(&g, 1200, 4);
        for cells in grid.land_components(&g.terrain.plan) {
            // Only islands with real area are judged. A few cells of shoreline are not islands.
            if cells.len() < 40 {
                continue;
            }
            let heights: Vec<i32> = cells.iter().map(|&p| grid.h[p]).collect();
            let peak = *heights.iter().max().unwrap();
            let mut distinct = heights.clone();
            distinct.sort();
            distinct.dedup();
            let (x, z) = grid.xz(cells[0] % grid.n, cells[0] / grid.n);
            // Flat plates have one level. A real island (or the sea-level shelf it sits on) has a range of heights.
            let low = *heights.iter().min().unwrap();
            // A sand bar that only reaches just above the sea (peak under SEA + 5) is beach, not an island.
            if peak < SEA + 5 {
                continue;
            }
            // Land that rivers cut off from the rest is not an island; wet flats beside a river are flat on purpose.
            let by_river = cells.iter().any(|&p| {
                let (x, z) = grid.xz_of(p);
                terrane_core::terrain::river_strength(seed, x as f32, z as f32) > 0.3
            });
            if by_river {
                continue;
            }
            assert!(
                peak - low >= 3,
                "seed {seed}: island near ({x}, {z}) of {} samples spans only {low} to {peak}, a flat plate",
                cells.len()
            );
            assert!(
                distinct.len() >= 4,
                "seed {seed}: island near ({x}, {z}) has only {} distinct heights",
                distinct.len()
            );
        }
    }
}

#[test]
fn island_ground_has_gentle_slopes() {
    // On the 4-block grid, a rise of more than 1.5 blocks per block is a cliff on the shore or an island. Deep seabed
    // basins are not checked here: their walls are steeper and were like that before islands.
    for seed in SEEDS {
        let g = generator(seed);
        let grid = Grid::new(&g, 1200, 4);
        for j in 0..grid.n {
            for i in 0..grid.n - 1 {
                let (x, z) = grid.xz(i, j);
                if near_landmark(&g.terrain.plan, x, z) {
                    continue;
                }
                let (a, b) = (grid.at(i, j), grid.at(i + 1, j));
                // Mountains are steep on purpose; the rule is for the sea, its shore and its islands.
                // The shore band only: inland of it the landforms (terraces, tors, river banks) are steep on purpose.
                // River banks are left out too: a river is cut from the land behind it, so its bank can be a short step.
                // Lake shores too: a lake now sits wherever its basin is, at its own level, with a shore of its own.
                let river = |x: i32| {
                    terrane_core::terrain::river_strength(seed, x as f32, z as f32) > 0.2
                        || terrane_core::landform::lake_strength(seed, x as f32, z as f32) > 0.0
                };
                if a.min(b) >= SEA - 6 && a.max(b) < SEA + 8 && !river(x) && !river(x + grid.step) {
                    assert!(
                        (a - b).abs() as f32 <= 1.5 * grid.step as f32,
                        "seed {seed} at ({x}, {z}): step of {} blocks in 4 is a cliff",
                        (a - b).abs()
                    );
                }
            }
        }
    }
}

#[test]
fn ocean_coverage_and_island_frequency() {
    for seed in SEEDS {
        let g = generator(seed);
        let grid = Grid::new(&g, 1200, 8);
        let water = grid.h.iter().filter(|&&h| h < SEA).count() as f32 / grid.h.len() as f32;
        assert!(
            (0.10..=0.60).contains(&water),
            "seed {seed}: {:.0}% of the area is water, outside 10 to 60%",
            water * 100.0
        );
        // Inside the mainland window there are no islands: a land mass wholly inside this grid, rising 5 blocks or more
        // above sea, fails. Masses that touch the grid edge are the mainland cut by the window.
        let n = grid.n;
        let interior: Vec<(usize, (i32, i32))> = grid
            .land_components(&g.terrain.plan)
            .iter()
            .filter(|c| {
                // A sand bar that only reaches just above the sea (peak under SEA + 5) is beach, as in
                // `islands_are_shaped_not_flat_plates`. Only a mass that rises above that counts as an island.
                c.len() >= 6
                    && c.iter().map(|&p| grid.h[p]).max().unwrap_or(0) >= SEA + 5
                    && !c.iter().any(|&p| {
                        let (i, j) = (p % n, p / n);
                        i == 0 || j == 0 || i + 1 == n || j + 1 == n
                    })
            })
            .map(|c| (c.len(), grid.xz(c[0] % n, c[0] / n)))
            .collect();
        assert!(
            interior.is_empty(),
            "seed {seed}: islands inside the mainland window (samples, at): {interior:?}"
        );
    }
}

#[test]
fn spawn_stands_on_the_mainland_not_an_islet() {
    // Spawn is at the origin. Where the origin is sea, a causeway joins it to the mainland, so the land under spawn
    // must reach the grid edge (the mainland) or be the biggest mass. Unlike `land_components`, this flood does not stop
    // at landmark footprints, because the plaza is the land being judged.
    for seed in [7u64, 2026, 1, 2, 8, 21, 29, 42] {
        let g = generator(seed);
        let grid = Grid::new(&g, 1200, 8);
        let n = grid.n;
        let origin = (1200 / 8) as usize * n + (1200 / 8) as usize;
        assert!(is_land(grid.h[origin]), "seed {seed}: spawn is sea");
        let mut seen = vec![false; n * n];
        let mut stack = vec![origin];
        seen[origin] = true;
        let (mut size, mut edge) = (0usize, false);
        while let Some(p) = stack.pop() {
            size += 1;
            let (i, j) = (p % n, p / n);
            edge |= i == 0 || j == 0 || i + 1 == n || j + 1 == n;
            for (di, dj) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let (qi, qj) = (i as i32 + di, j as i32 + dj);
                if qi < 0 || qj < 0 || qi >= n as i32 || qj >= n as i32 {
                    continue;
                }
                let q = qj as usize * n + qi as usize;
                if !seen[q] && is_land(grid.h[q]) {
                    seen[q] = true;
                    stack.push(q);
                }
            }
        }
        let biggest = grid.land_components(&g.terrain.plan).iter().map(|c| c.len()).max().unwrap_or(0);
        assert!(
            // A spawn landmass is big and irregular: at least 2000 samples (about 300 blocks across on the 8 block grid),
            // or half the biggest mass, or it reaches the edge.
            edge || size * 2 >= biggest || size >= 2000,
            "seed {seed}: spawn stands on an islet of {size} samples (mainland {biggest})"
        );
    }
}

#[test]
fn chunk_borders_are_continuous() {
    for seed in SEEDS {
        let g = generator(seed);
        for cz in -20..=20 {
            for cx in -20..20 {
                let left = g.columns(0, cx, cz);
                let right = g.columns(0, cx + 1, cz);
                let ox = cx * CS as i32;
                let oz = cz * CS as i32;
                for k in 0..CS {
                    let edge = &left[k * CS + (CS - 1)];
                    let next = &right[k * CS];
                    // The shared border is the same column seen from both chunks.
                    let want = g.terrain.column(ox + CS as i32, oz + k as i32, 1).height;
                    assert_eq!(
                        next.height, want,
                        "seed {seed}: right chunk seam at ({cx}, {cz})"
                    );
                    // Beside the sea the ground is gentle: a jump there of more than 4 blocks is a seam.
                    // Only the shore band counts: inland, terraces and river banks step on purpose (7 Dec 2026).
                    let (bx, bz) = ((ox + CS as i32) as f32, (oz + k as i32) as f32);
                    let river = terrane_core::terrain::river_strength(seed, bx, bz) > 0.2
                        || terrane_core::terrain::river_strength(seed, bx - 1.0, bz) > 0.2;
                    if edge.height < SEA + 8 && next.height < SEA + 8 && !river {
                        assert!(
                            (edge.height - next.height).abs() <= 4,
                            "seed {seed}: seam jump of {} at chunk ({cx}, {cz})",
                            (edge.height - next.height).abs()
                        );
                    }
                }
            }
        }
    }
}
