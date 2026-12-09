//! A river ends at the coast. Near the sea, no river column stands raised over the ocean or under the sea, and no
//! river water stands above the sea beside it (the mouth is flat at the sea's level). Found 9 Dec 2026: the river
//! carve and levee read sea-floor columns (RIVER_SPAN reached 8 blocks under the sea), so banks rose out over the
//! ocean and the water of a river's last steps hung above the sea. Lakes had the same sea-floor rim.
use std::sync::Arc;
use terrane_core::{gen::Generator, landform, plan::WorldPlan, terrain::Surface};

const SEA: f32 = 47.0;
/// Seeds the scan covers. The window is centred on the origin, where the spawn plaza sits and the coast is near.
const SEEDS: [u64; 26] = [
    7, 2026, 1, 2198, 99, 3141, 42, 5, 13, 77, 555, 8080, 2, 3, 4, 6, 8, 9, 10, 11, 12, 14, 15, 16,
    17, 18,
];
const HALF: i32 = 150;
const STEP: i32 = 4;

/// Scans one seed's window. Returns the first offence found, as a message, or None.
fn scan(seed: u64) -> Option<String> {
    let g = Generator::new(Arc::new(WorldPlan::new(seed)));
    let n = (2 * HALF / STEP + 1) as usize;
    let at = |i: usize, k: usize| -> (f32, f32) {
        (
            (i as i32 * STEP - HALF) as f32,
            (k as i32 * STEP - HALF) as f32,
        )
    };
    let cells: Vec<Surface> = (0..n * n)
        .map(|q| {
            let (x, z) = at(q % n, q / n);
            g.terrain.surface(x, z)
        })
        .collect();
    let s = |i: usize, k: usize| cells[k * n + i];
    for k in 1..n - 1 {
        for i in 1..n - 1 {
            let c = s(i, k);
            let (x, z) = at(i, k);
            let river = landform::river(seed, x, z).great().present()
                || landform::river(seed, x, z).stream().present();
            if !river {
                continue;
            }
            // No bank is raised over the sea floor: a river column under the sea stands at its natural ground.
            // No river raises a bank over the sea floor: against the river-free ground, a sea-floor column may not
            // stand higher because of a river.
            let dry = g.terrain.surface_flags(x, z, false, false);
            let wr = g.terrain.surface_flags(x, z, false, true);
            if wr.h < SEA && dry.h < SEA && wr.h > dry.h + 0.5 {
                return Some(format!(
                    "seed {seed}: river raised the sea floor {:.1} -> {:.1} at ({x}, {z})",
                    dry.h, wr.h
                ));
            }
            // Water above the sea never stands over sea-floor ground.
            if c.water as f32 > SEA && c.h < SEA {
                return Some(format!(
                    "seed {seed}: river water {} over sea-floor ground {:.1} at ({x}, {z})",
                    c.water, c.h
                ));
            }
            // River water above the sea never stands beside the ocean: the mouth is flat at the sea's level.
            let wet = c.h < c.water as f32;
            if wet && c.water as f32 > SEA {
                for (di, dk) in [(1usize, 0usize), (0, 1)] {
                    for (ni, nk) in [(i + di, k + dk), (i - di, k - dk)] {
                        let o = s(ni, nk);
                        if o.h < SEA {
                            return Some(format!(
                                "seed {seed}: river water {} beside the sea at ({x}, {z})",
                                c.water
                            ));
                        }
                    }
                }
            }
        }
    }
    None
}

#[test]
fn rivers_end_flat_at_the_sea() {
    for seed in SEEDS {
        if let Some(msg) = scan(seed) {
            panic!("{msg}");
        }
    }
}
