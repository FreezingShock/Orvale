//! Scratch scan: coarse water cells with no real water near their height.
use std::sync::Arc;
use terrane_core::*;

fn idx(i: usize, j: usize, k: usize) -> usize {
    i + k * CS + j * CS * CS
}

#[test]
#[ignore]
fn scan() {
    let seed: u64 = std::env::var("SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(7);
    let lod: u8 = std::env::var("LOD")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(3);
    let span: i32 = std::env::var("SPAN")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(3000);
    let g = gen::Generator::new(Arc::new(plan::WorldPlan::new(seed)));
    let cell = 1i32 << lod;
    let csz = CS as i32 * cell;
    let (mut cells, mut bad, mut worst) = (0, 0, 0);
    let mut examples = Vec::new();
    for cy in 0..(256 / csz).max(1) {
        for cx in (-span / csz)..(span / csz) {
            for cz in (-span / csz)..(span / csz) {
                let p = ChunkPos::new(lod, cx, cy, cz);
                let d = g.generate(p).to_dense();
                let (ox, oy, oz) = p.origin();
                for k in 0..CS {
                    for i in 0..CS {
                        // topmost water cell of the column
                        let mut top = None;
                        for j in (0..CS).rev() {
                            if d[idx(i, j, k)] == block::Block::Water as block::BlockId {
                                top = Some(j);
                                break;
                            }
                        }
                        let Some(j) = top else { continue };
                        let ytop = oy + (j as i32 + 1) * cell - 1;
                        let (x0, z0) = (ox + i as i32 * cell, oz + k as i32 * cell);
                        let mut truth = i32::MIN;
                        let mut gmax = i32::MIN;
                        let step = (cell / 4).max(1);
                        let mut a = 0;
                        while a < cell {
                            let mut b = 0;
                            while b < cell {
                                let s = g.terrain.surface((x0 + a) as f32, (z0 + b) as f32);
                                gmax = gmax.max(s.h.floor() as i32);
                                if (s.h.floor() as i32) < s.water {
                                    truth = truth.max(s.water);
                                }
                                b += step;
                            }
                            a += step;
                        }
                        cells += 1;
                        let err = if truth == i32::MIN { 999 } else { ytop - truth };
                        if ytop > 47 + cell && err > cell && ytop > gmax {
                            bad += 1;
                            worst = worst.max(ytop - gmax);
                            if examples.len() < 12 {
                                examples.push((x0, ytop, z0, gmax));
                            }
                        }
                    }
                }
            }
        }
    }
    eprintln!("seed {seed} lod {lod}: {cells} water columns, {bad} bad, worst {worst}");
    for e in examples {
        eprintln!("  x {} top {} z {} ground max {}", e.0, e.1, e.2, e.3);
    }
}
