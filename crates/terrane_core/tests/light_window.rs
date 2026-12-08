//! The wide light window (`World::wide_padded`) must match a cell-by-cell read of the 27 chunks around a chunk.
use terrane_core::block::BlockId;
use terrane_core::{block::Block as B, chunk::idx, light::REACH, world::World, ChunkPos, CS};

/// The window by the slow way: every neighbour cell, one at a time. The fast gather must agree with it exactly.
fn around(pos: ChunkPos) -> Vec<ChunkPos> {
    let mut v = Vec::new();
    for dy in -1..=1i32 {
        for dz in -1..=1i32 {
            for dx in -1..=1i32 {
                v.push(ChunkPos::new(pos.lod, pos.x + dx, pos.y + dy, pos.z + dz));
            }
        }
    }
    v
}

fn naive(w: &World, pos: ChunkPos) -> Vec<BlockId> {
    let m = REACH;
    let n = CS + 2 * m;
    let shared = w.shared_for(&around(pos));
    let mut out = vec![0 as BlockId; n * n * n];
    for dy in -1..=1i32 {
        for dz in -1..=1i32 {
            for dx in -1..=1i32 {
                let np = ChunkPos::new(pos.lod, pos.x + dx, pos.y + dy, pos.z + dz);
                let dense = shared.chunk(np).to_dense();
                for y in 0..CS {
                    for z in 0..CS {
                        for x in 0..CS {
                            let wx = dx as isize * CS as isize + x as isize + m as isize;
                            let wy = dy as isize * CS as isize + y as isize + m as isize;
                            let wz = dz as isize * CS as isize + z as isize + m as isize;
                            if wx < 0
                                || wy < 0
                                || wz < 0
                                || wx >= n as isize
                                || wy >= n as isize
                                || wz >= n as isize
                            {
                                continue;
                            }
                            out[wx as usize + wz as usize * n + wy as usize * n * n] =
                                dense[idx(x, y, z)];
                        }
                    }
                }
            }
        }
    }
    out
}

#[test]
fn the_window_matches_a_cell_by_cell_read_across_a_border() {
    let mut w = World::new(5, 1 << 28, None);
    let pos = ChunkPos::new(0, 2, 1, 3);
    let (x0, y0, z0) = (pos.x * CS as i32, pos.y * CS as i32, pos.z * CS as i32);
    // A lantern in the +x neighbour, two cells past this chunk's face.
    w.set_block(x0 + CS as i32 + 2, y0 + 10, z0 + 10, B::Lantern as BlockId);
    let shared = w.shared_for(&around(pos));
    let fast = shared.wide_padded(pos).expect("a lantern is in the window");
    assert_eq!(fast, naive(&w, pos));
}

#[test]
fn a_window_with_no_lantern_is_none_and_the_naive_read_agrees() {
    let w = World::new(5, 1 << 28, None);
    // Far below the ground, where generation makes no lanterns: the 27 chunks are stone and air only.
    let pos = ChunkPos::new(0, 0, -30, 0);
    let shared = w.shared_for(&around(pos));
    let slow = naive(&w, pos);
    assert!(!slow.contains(&(B::Lantern as BlockId)));
    assert!(shared.wide_padded(pos).is_none());
}

/// Timing, not a check: `cargo test --release -p terrane_core --test light_window -- --ignored --nocapture`.
/// Times the window gather and the whole light (gather, flood, crop) on real generated chunks around the spawn.
#[test]
#[ignore]
fn bench_window_on_generated_chunks() {
    bench_with(0);
}

/// The same bench with 30 lanterns set in the chunk east of the spawn: a built-up load.
#[test]
#[ignore]
fn bench_window_with_30_lanterns() {
    bench_with(30);
}

fn bench_with(lanterns: usize) {
    use terrane_core::light::{crop, flood_n};
    let mut w = World::new(5, 1 << 28, None);
    let g = w.plan.landmarks[0].ground as i32;
    let base = ChunkPos::new(0, 0, g.div_euclid(CS as i32), 0);
    // The mesher prepares every chunk it reads before it takes the view; the bench does the same, so it times the
    // gather and the flood and not generation.
    let mut all_pos = Vec::new();
    for dx in -2..=2 {
        for dz in -2..=2 {
            all_pos.extend(around(ChunkPos::new(0, base.x + dx, base.y, base.z + dz)));
        }
    }
    let cs = CS as i32;
    for i in 0..lanterns as i32 {
        let (x, y, z) = (
            (base.x + 1) * cs + 4 + (i % 8) * 3,
            base.y * cs + 3,
            base.z * cs + 4 + (i / 8) * 3,
        );
        w.set_block(x, y, z, B::Lantern as BlockId);
    }
    w.prepare(&all_pos, 1);
    let mut total_gather = 0.0;
    let mut total_all = 0.0;
    let mut lit = 0;
    let mut count = 0;
    for dx in -2..=2 {
        for dz in -2..=2 {
            let pos = ChunkPos::new(0, base.x + dx, base.y, base.z + dz);
            let shared = w.shared_for(&around(pos));
            let runs = 10;
            let t = std::time::Instant::now();
            let mut win = None;
            for _ in 0..runs {
                win = shared.wide_padded(pos);
            }
            let gather = t.elapsed().as_secs_f64() * 1e3 / runs as f64;
            let t = std::time::Instant::now();
            for _ in 0..runs {
                if let Some(wide) = shared.wide_padded(pos) {
                    let n = CS + 2 * REACH;
                    let mut l = vec![0u8; wide.len()];
                    flood_n(&wide, &mut l, n);
                    let _ = crop(&l, CS, REACH);
                }
            }
            let all = t.elapsed().as_secs_f64() * 1e3 / runs as f64;
            total_gather += gather;
            total_all += all;
            count += 1;
            if win.is_some() {
                lit += 1;
            }
        }
    }
    println!(
        "window gather {:.3} ms, gather+flood+crop {:.3} ms per chunk (avg of {count} chunks; {lit} of them see a lantern)",
        total_gather / count as f64,
        total_all / count as f64
    );
}
