//! Sprite mesh numbers: `cargo run --release -p orvale_core --bin spritebench`.
//! For every template: voxels, vertices of the naive mesh and of the greedy-merged mesh (full detail), and
//! the time each takes to build, averaged over a few runs. Then the whole library build, which is what the
//! game pays once at start-up. Numbers only; the GPU side (frame time) is not measured here.
use orvale_core::sprites::{all, build_library};
use std::time::Instant;
use terrane_core::fine::{mesh, mesh_greedy};

const RUNS: u32 = 20;

fn main() {
    println!(
        "{:<18} {:>5} {:>6} {:>9} {:>9} {:>7} {:>10} {:>10}",
        "sprite", "grid", "voxels", "naive v", "greedy v", "ratio", "naive us", "greedy us"
    );
    let (mut tot_naive, mut tot_greedy) = (0usize, 0usize);
    for s in all() {
        let t = Instant::now();
        let mut naive = 0;
        for _ in 0..RUNS {
            naive = mesh(&s.voxels, s.grid).len();
        }
        let naive_us = t.elapsed().as_secs_f64() * 1e6 / RUNS as f64;
        let t = Instant::now();
        let mut greedy = 0;
        for _ in 0..RUNS {
            greedy = mesh_greedy(&s.voxels, s.grid).len();
        }
        let greedy_us = t.elapsed().as_secs_f64() * 1e6 / RUNS as f64;
        tot_naive += naive;
        tot_greedy += greedy;
        println!(
            "{:<18} {:>5} {:>6} {:>9} {:>9} {:>6.2}x {:>10.1} {:>10.1}",
            s.name,
            s.grid,
            s.voxels.len(),
            naive,
            greedy,
            naive as f64 / greedy.max(1) as f64,
            naive_us,
            greedy_us
        );
    }
    println!(
        "{:<18} {:>5} {:>6} {:>9} {:>9} {:>6.2}x",
        "total",
        "",
        "",
        tot_naive,
        tot_greedy,
        tot_naive as f64 / tot_greedy.max(1) as f64
    );
    let t = Instant::now();
    let (lib, ids) = build_library();
    let build_ms = t.elapsed().as_secs_f64() * 1e3;
    let bytes: usize = (0..lib.mesh_count()).map(|m| lib.mesh(m).bytes()).sum();
    let legacy: usize = (0..lib.mesh_count())
        .map(|m| lib.mesh(m).indices.len() / 6 * 6 * 16)
        .sum();
    println!(
        "library: {} props, {} meshes (full + half), {:.1} KiB in the old layout (6 x 16-byte vertices a quad), {:.1} KiB packed (4 x 8-byte vertices + 6 u16 indices a quad), built in {:.2} ms",
        ids.len(),
        lib.mesh_count(),
        legacy as f64 / 1024.0,
        bytes as f64 / 1024.0,
        build_ms
    );
}
