//! Leaf cost accounting (11 Dec 2026 audit). `cargo test --release -p terrane_app leaf_budget -- --ignored --nocapture`
//! meshes the bench view (seed from `LEAF_BUDGET_SEED`, default 7) through the app's `expand` and prints, per level,
//! the vertices and bytes of each draw list, how many leaf quads fall inside each distance the shader keeps, and the
//! CPU time `expand` spends on cards. Ignored: it takes minutes. Numbers are counted, not timed on a GPU.
use crate::mesh::expand;
use std::time::Instant;
use terrane_core::{lod, world::World, ChunkPos};

fn colors(_: terrane_core::block::BlockId) -> [u8; 3] {
    [90, 140, 60]
}

#[test]
#[ignore]
fn leaf_budget() {
    let seed: u64 = std::env::var("LEAF_BUDGET_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(7);
    let cam = [0.0f32, 64.0, 0.0];
    let sel: Vec<ChunkPos> = lod::select((0, 64, 0), 6, 5);
    let drawn: std::collections::HashSet<ChunkPos> = sel.iter().copied().collect();
    let mut world = World::new(seed, 768 << 20, None);
    // per level: [solid verts, face verts, card verts, inner verts]
    let mut lv = [[0u64; 4]; 5];
    // cards by distance band: <4, <20, <30, <48 ; inner by <28 ; faces by <48, <180
    let mut cards_band = [0u64; 4];
    let mut inner_in = 0u64;
    let mut faces_band = [0u64; 3];
    let (mut t_full, mut t_nocards, mut t_lazy) = (0.0f64, 0.0f64, 0.0f64);
    let (mut lazy_kept, mut lazy_all) = (0u64, 0u64);
    for &p in &sel {
        let m = world.mesh_seams(p, lod::open_faces(&drawn, p));
        let t = Instant::now();
        let (v, r, _) = expand(p, &m, &world.gen, 3, colors, None, true);
        t_full += t.elapsed().as_secs_f64();
        let t = Instant::now();
        let _ = expand(p, &m, &world.gen, 1, colors, None, true);
        t_nocards += t.elapsed().as_secs_f64();
        if p.lod == 0 {
            let near = crate::lazy_cards::box_dist2(&p, cam)
                < crate::lazy_cards::ADD * crate::lazy_cards::ADD;
            if near {
                lazy_kept += (r.total - r.far) as u64;
            }
            lazy_all += (r.total - r.far) as u64;
            let t = Instant::now();
            let (v2, r2, _) = expand(p, &m, &world.gen, 3, colors, None, near);
            t_lazy += t.elapsed().as_secs_f64();
            if !near {
                assert_eq!(r2.far, r2.total);
                assert!(v2[..r2.far as usize]
                    .iter()
                    .zip(&v[..r.far as usize])
                    .all(|(a, b)| bytemuck::bytes_of(a) == bytemuck::bytes_of(b)));
            }
        }
        let l = p.lod as usize;
        let (s, sh, far, mid, tot) = (
            r.solid as u64,
            r.shadow as u64,
            r.far as u64,
            r.mid as u64,
            r.total as u64,
        );
        lv[l][0] += s;
        lv[l][1] += sh - s;
        lv[l][2] += mid - far;
        lv[l][3] += tot - mid;
        let d = |i: usize| {
            let q = v[i].pos;
            ((q[0] - cam[0]).powi(2) + (q[1] - cam[1]).powi(2) + (q[2] - cam[2]).powi(2)).sqrt()
        };
        for i in (r.solid as usize..r.shadow as usize).step_by(6) {
            let x = d(i);
            for (k, lim) in [48.0, 180.0, 1e9].iter().enumerate() {
                if x < *lim {
                    faces_band[k] += 1;
                    break;
                }
            }
        }
        for i in (r.far as usize..r.mid as usize).step_by(6) {
            let x = d(i);
            for (k, lim) in [4.0, 20.0, 30.0, 48.0].iter().enumerate() {
                if x < *lim {
                    cards_band[k] += 1;
                    break;
                }
            }
        }
        for i in (r.mid as usize..r.total as usize).step_by(6) {
            if d(i) < 28.0 {
                inner_in += 1;
            }
        }
    }
    println!("seed {seed}, {} chunks", sel.len());
    for (l, a) in lv.iter().enumerate() {
        let q = |x: u64| x / 6;
        println!(
            "lod {l}: solid {} quads, leaf faces {}, cards {}, inner {}",
            q(a[0]),
            q(a[1]),
            q(a[2]),
            q(a[3])
        );
    }
    let tot = |k: usize| lv.iter().map(|a| a[k]).sum::<u64>() / 6;
    let (s, f, c, i) = (tot(0), tot(1), tot(2), tot(3));
    println!(
        "total quads {} (96 bytes each: {:.1} MB)",
        s + f + c + i,
        (s + f + c + i) as f64 * 96.0 / 1e6
    );
    println!(
        "leaf quads: faces {f}, cards {c}, inner {i}; leaf share {:.1}%",
        (f + c + i) as f64 * 100.0 / (s + f + c + i) as f64
    );
    println!(
        "cards by distance from camera: <4 {}, <20 {}, <30 {}, <48 {}",
        cards_band[0], cards_band[1], cards_band[2], cards_band[3]
    );
    println!(
        "cards drawn (vs_main keeps all <20, half of 20..30+): <=20 {} + half of rest",
        cards_band[0] + cards_band[1]
    );
    println!("inner quads inside 28 blocks: {inner_in} of {i}");
    println!(
        "leaf faces: <48 {}, <180 {}, farther {}",
        faces_band[0], faces_band[1], faces_band[2]
    );
    println!(
        "expand time: with cards+inner {:.2} s, holes only {:.2} s",
        t_full, t_nocards
    );
    println!(
        "lazy cards (camera at spawn, ADD {}): card+inner quads kept {} of {} ({:.1}%), expand {:.2} s",
        crate::lazy_cards::ADD,
        lazy_kept / 6,
        lazy_all / 6,
        lazy_kept as f64 * 100.0 / lazy_all as f64,
        t_lazy
    );
}

/// How many remeshes lazy cards cause on a straight flight, and how many of them are for chunks with no leaves at all
/// (their meshes do not change). `cargo test --release -p terrane_app lazy_flips -- --ignored --nocapture`.
#[test]
#[ignore]
fn lazy_flips() {
    let sel: Vec<ChunkPos> = lod::select((0, 64, 0), 6, 5);
    let drawn: std::collections::HashSet<ChunkPos> = sel.iter().copied().collect();
    let mut world = World::new(7, 768 << 20, None);
    let finest: Vec<(ChunkPos, bool)> = sel
        .iter()
        .filter(|p| p.lod == 0)
        .map(|&p| {
            let m = world.mesh_seams(p, lod::open_faces(&drawn, p));
            (p, !m.cutout.is_empty())
        })
        .collect();
    let leafy = finest.iter().filter(|c| c.1).count();
    let (mut has, mut add, mut drop) = (vec![false; finest.len()], [0u32; 2], [0u32; 2]);
    for (i, (p, _)) in finest.iter().enumerate() {
        has[i] =
            crate::lazy_cards::wants(false, crate::lazy_cards::box_dist2(p, [-100.0, 64.0, 0.0]));
    }
    let mut x = -100.0f32;
    while x <= 100.0 {
        for (i, (p, leaf)) in finest.iter().enumerate() {
            let want =
                crate::lazy_cards::wants(has[i], crate::lazy_cards::box_dist2(p, [x, 64.0, 0.0]));
            if want != has[i] {
                let k = if want { &mut add } else { &mut drop };
                k[0] += 1;
                k[1] += u32::from(*leaf);
                has[i] = want;
            }
        }
        x += 2.0;
    }
    println!(
        "finest chunks {}, with leaves {}; flight of 200 blocks: adds {} (leafy {}), drops {} (leafy {})",
        finest.len(), leafy, add[0], add[1], drop[0], drop[1]
    );
}

/// Expand cost and output digest over the bench view (seed 7). The digest must not change in a perf-only PR.
/// `cargo test --release -p terrane_app leaf_budget::expand_digest -- --ignored --nocapture`
#[test]
#[ignore]
fn expand_digest() {
    let sel: Vec<ChunkPos> = lod::select((0, 64, 0), 6, 5);
    let drawn: std::collections::HashSet<ChunkPos> = sel.iter().copied().collect();
    let mut world = World::new(7, 768 << 20, None);
    let mut ms = Vec::new();
    for &p in &sel {
        ms.push((p, world.mesh_seams(p, lod::open_faces(&drawn, p))));
    }
    let a = world.gen.cache_counts().column_sets;
    let t = Instant::now();
    for (p, m) in &ms {
        let _ = expand(*p, m, &world.gen, 1, colors, None, true);
    }
    let t1 = t.elapsed();
    let b = world.gen.cache_counts().column_sets;
    let t = Instant::now();
    let mut h: u64 = 1469598103934665603;
    for (p, m) in &ms {
        let (v, _, _) = expand(*p, m, &world.gen, 3, colors, None, true);
        for b in bytemuck::cast_slice::<_, u8>(&v) {
            h = (h ^ *b as u64).wrapping_mul(1099511628211);
        }
    }
    println!("digest {h:x} fancy pass {:?}", t.elapsed());
    let t = Instant::now();
    for (p, m) in &ms {
        let _ = expand(*p, m, &world.gen, 1, colors, None, true);
    }
    println!(
        "sets before {a} after {b}; first pass {:?} second {:?}",
        t1,
        t.elapsed()
    );
}
