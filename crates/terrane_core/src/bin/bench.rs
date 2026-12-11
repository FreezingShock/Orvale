//! Times the world core on this machine: generating and meshing the chunks in view.
//! Uses the same view as the app (radius and levels), so the numbers match what the game does.
//! Usage: cargo run --release -p terrane_core --bin bench -- [seed]
use std::time::Instant;
use terrane_core::{lod, world::World, ChunkPos};

const VIEW_RADIUS: i32 = 6; // same as terrane_app
const VIEW_LEVELS: u8 = 5; // same as terrane_app
const BUDGET: usize = 768 << 20;
/// What `expand` in terrane_app writes per quad: 6 vertices of 16 bytes each.
const BYTES_PER_QUAD: usize = 6 * 16;

/// Quad counts for one chunk, per draw list.
#[derive(Clone, Copy, Default)]
struct Counts {
    solid: usize,
    cutout: usize,
    /// Leaf faces toward other leaves (finest ring only).
    inner: usize,
    /// Bushy shells: one or two per outer leaf face (two at lod 0, one at lod 1), made by `expand` in the app.
    shell: usize,
    glass: usize,
    water: usize,
}

impl Counts {
    fn total(&self) -> usize {
        self.solid + self.cutout + self.inner + self.shell + self.glass + self.water
    }
    fn add(&mut self, o: &Counts) {
        self.solid += o.solid;
        self.cutout += o.cutout;
        self.inner += o.inner;
        self.shell += o.shell;
        self.glass += o.glass;
        self.water += o.water;
    }
}

fn print_counts(label: &str, c: &Counts) {
    println!(
        "{label:<14} solid {:>8}  cutout {:>6}  inner {:>6}  shell {:>6}  glass {:>6}  water {:>8}  | {:>9} quads  {:>10} vertices  {:>7.2} MiB",
        c.solid,
        c.cutout,
        c.inner,
        c.shell,
        c.glass,
        c.water,
        c.total(),
        c.total() * 6,
        (c.total() * BYTES_PER_QUAD) as f64 / (1 << 20) as f64
    );
}

fn report(label: &str, chunks: usize, secs: f64) {
    println!(
        "{label:<44} {chunks:>6} chunks  {secs:>8.3} s  {:>9.0} chunks/s",
        chunks as f64 / secs
    );
}

fn main() {
    let seed: u64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(7);
    let cam = (0, 64, 0);
    let selection: Vec<ChunkPos> = lod::select(cam, VIEW_RADIUS, VIEW_LEVELS);
    println!("seed {seed}, camera {cam:?}, view radius {VIEW_RADIUS}, levels {VIEW_LEVELS}");

    // Phase 1: generation alone, with no cache, one chunk at a time.
    let world = World::new(seed, BUDGET, None);
    let t = Instant::now();
    let mut bytes = 0usize;
    for &p in &selection {
        bytes += world.gen.generate(p).bytes();
    }
    let secs = t.elapsed().as_secs_f64();
    report("generate (no cache)", selection.len(), secs);

    // Phase 2: meshing through the world, as the app's worker does it (shared column cache, neighbours).
    let mut world = World::new(seed, BUDGET, None);
    let t = Instant::now();
    let mut quads = 0usize;
    let mut sum = Counts::default();
    // Extra quads by leaf quality: [0] unused, [1] base (solid+cutout), [2] + first shell, [3] + second shell, inner.
    let mut by_quality = [0usize; 4];
    let mut per_chunk: Vec<(ChunkPos, Counts)> = Vec::with_capacity(selection.len());
    let drawn: std::collections::HashSet<ChunkPos> = selection.iter().copied().collect();
    for &p in &selection {
        let m = world.mesh_seams(p, lod::open_faces(&drawn, p));
        quads += m.quads.len();
        // Bushy layers `expand` adds in the finest ring: the first shell skips downward faces, the second takes
        // about half of the rest (see `shell2_wanted` in the app).
        let (mut shell1, mut shell2) = (0, 0);
        if p.lod == 0 {
            for &q in &m.cutout {
                if (q >> 28) & 7 != 3 {
                    shell1 += 1;
                    if ((q ^ (q >> 7) ^ (q >> 13)) & 1) == 0 {
                        shell2 += 1;
                    }
                }
            }
        }
        by_quality[1] += m.quads.len() + m.cutout.len();
        by_quality[2] += shell1;
        by_quality[3] += shell2 + m.inner.len();
        let c = Counts {
            solid: m.quads.len(),
            cutout: m.cutout.len(),
            inner: m.inner.len(),
            shell: if p.lod == 0 { shell1 + shell2 } else { 0 },
            glass: m.glass.len(),
            water: m.water.len(),
        };
        sum.add(&c);
        per_chunk.push((p, c));
    }
    let secs = t.elapsed().as_secs_f64();
    report(
        "mesh_seams (world, as the app runs it)",
        selection.len(),
        secs,
    );
    println!(
        "quads: {quads} total, {:.0} per chunk, chunk data {} bytes total (sink {bytes})",
        quads as f64 / selection.len() as f64,
        bytes
    );
    // Render budget: quads and bytes per list, at 6 vertices of 16 bytes per quad (what `expand` writes).
    println!("\nrender budget, whole view:");
    print_counts("view total", &sum);
    let (q1, q2, q3) = (
        by_quality[1] + sum.water + sum.glass,
        by_quality[1] + by_quality[2] + sum.water + sum.glass,
        by_quality[1] + by_quality[2] + by_quality[3] + sum.water + sum.glass,
    );
    println!("quads by leaf quality: fast {q1}  balanced {q2}  fancy {q3}");
    println!("\nrender budget, per chunk:");
    let n = per_chunk.len().max(1);
    print_counts(
        "mean",
        &Counts {
            solid: sum.solid / n,
            cutout: sum.cutout / n,
            inner: sum.inner / n,
            shell: sum.shell / n,
            glass: sum.glass / n,
            water: sum.water / n,
        },
    );
    let mut worst = per_chunk.clone();
    worst.sort_by_key(|(_, c)| std::cmp::Reverse(c.total()));
    for (p, c) in worst.iter().take(5) {
        print_counts(&format!("L{} {},{},{}", p.lod, p.x, p.y, p.z), c);
    }
    println!();
    println!(
        "cache: generated {}, hits {}, evicted {}",
        world.stats.generated, world.stats.hits, world.stats.evicted
    );

    // TERRANE_BENCH_QUICK=1 stops here: phases 1 and 2 are the generate and mesh cost, and phase 3 is too long for callgrind.
    if std::env::var_os("TERRANE_BENCH_QUICK").is_some_and(|v| v == "1") {
        return;
    }

    // Phase 3: the order the app builds the view in. Each chunk is generated and meshed in turn, on one
    // world, and the clock is read after each one. Compares the old distance bias with `lod::load_order`.
    println!("\nbuild order, seed {seed}, camera {cam:?} (one thread, generate + mesh, in order):");
    println!(
        "{:<30} {:>10} {:>11} {:>11} {:>9}",
        "order", "gap s", "horizon s", "level2+ s", "all s"
    );
    let orders: Vec<(String, Vec<ChunkPos>)> = vec![
        (
            "old distance bias".to_string(),
            legacy_order(cam, &selection),
        ),
        (
            "coarse first, no near zone".to_string(),
            lod::load_order_within(cam, selection.clone(), 0),
        ),
        (
            "near zone 96, then coarse".to_string(),
            lod::load_order_within(cam, selection.clone(), 96),
        ),
        (
            format!("near zone {}, then coarse", lod::NEAR_BLOCKS),
            lod::load_order(cam, selection.clone()),
        ),
    ];
    for (name, order) in &orders {
        let t = time_order(seed, &drawn, cam, order);
        println!(
            "{name:<30} {:>10.3} {:>11.3} {:>11.3} {:>9.3}",
            t.gap, t.horizon, t.mid, t.all
        );
        if name.starts_with(&format!("near zone {}", lod::NEAR_BLOCKS)) {
            println!("\nwhere the time goes, shipped order:");
            for (lod, (n, secs)) in t.per_level.iter().enumerate() {
                println!(
                    "  level {lod}: {n:>5} chunks  {secs:>7.3} s  {:>6.2} ms per chunk",
                    secs * 1000.0 / (*n).max(1) as f64
                );
            }
            println!("\nsplit by stage, ms per chunk (columns | build | padded | mesh):");
            for (lod, st) in t.stages.iter().enumerate() {
                let n = t.per_level[lod].0.max(1) as f64;
                println!(
                    "  level {lod}: {:>7.2} | {:>7.2} | {:>7.2} | {:>7.2}   (mesh share {:>3.0}%)",
                    st[0] * 1000.0 / n,
                    st[1] * 1000.0 / n,
                    st[2] * 1000.0 / n,
                    st[3] * 1000.0 / n,
                    100.0 * st[3] / (st.iter().sum::<f64>()).max(1e-12)
                );
            }
        }
    }
    println!(
        "gap = every chunk centred within {} blocks of the camera (the ground around the player); horizon = level 3 and up; level2+ = level 2 and up.",
        lod::NEAR_BLOCKS
    );
}

/// The build order the app used before `lod::load_order`: nearest by squared distance shifted down by
/// 2 * level, so coarse chunks counted as nearer. Kept here only to measure against.
fn legacy_order(cam: (i32, i32, i32), chunks: &[ChunkPos]) -> Vec<ChunkPos> {
    let dist = |p: &ChunkPos| {
        let (x, y, z) = p.origin();
        let h = (terrane_core::CS as i32 * p.cell() / 2) as i64;
        let d = [
            x as i64 + h - cam.0 as i64,
            y as i64 + h - cam.1 as i64,
            z as i64 + h - cam.2 as i64,
        ];
        (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]) >> (2 * p.lod as i64)
    };
    let mut v = chunks.to_vec();
    v.sort_by_key(dist);
    v
}

struct Timing {
    /// Seconds per level for each stage (columns, build, padded, mesh).
    stages: [[f64; 4]; 5],
    /// Seconds until every chunk centred within NEAR_BLOCKS of the camera is built.
    gap: f64,
    /// Seconds until level 3 and up are all built.
    horizon: f64,
    /// Seconds until level 2 and up are all built.
    mid: f64,
    /// Seconds until everything is built.
    all: f64,
    /// (chunks, seconds) per level.
    per_level: Vec<(usize, f64)>,
}

/// Builds `order` on one world and reads the clock after each chunk.
fn time_order(
    seed: u64,
    drawn: &std::collections::HashSet<ChunkPos>,
    cam: (i32, i32, i32),
    order: &[ChunkPos],
) -> Timing {
    let mut world = World::new(seed, BUDGET, None);
    let in_gap = |p: &ChunkPos| {
        let s = (terrane_core::CS as i64) << p.lod;
        let half = s / 2;
        let dx = p.x as i64 * s + half - cam.0 as i64;
        let dz = p.z as i64 * s + half - cam.2 as i64;
        dx * dx + dz * dz <= lod::NEAR_BLOCKS * lod::NEAR_BLOCKS
    };
    let mut gap_left = order.iter().filter(|p| in_gap(p)).count();
    let mut horizon_left = order.iter().filter(|p| p.lod >= 3).count();
    let mut mid_left = order.iter().filter(|p| p.lod >= 2).count();
    let (mut gap_t, mut horizon_t, mut mid_t) = (0.0, 0.0, 0.0);
    let mut per_level = vec![(0usize, 0.0f64); 5];
    // Seconds per level for each stage: columns, build (prepare), padded, mesh. The stages are the steps of
    // `mesh_seams` run in turn, so their sum is the chunk's cost; the split is for reading, not for timing a real run.
    let mut stages = [[0.0f64; 4]; 5];
    let t0 = std::time::Instant::now();
    for &p in order {
        let open = lod::open_faces(drawn, p);
        let reads = World::padding_positions(p, open);
        let c = std::time::Instant::now();
        // 1. Columns: generate the height columns under every chunk the mesh reads.
        for r in &reads {
            let _ = world.gen.columns(r.lod, r.x, r.z);
        }
        let t_col = c.elapsed().as_secs_f64();
        // 2. Build: generate the blocks from the columns and convert them (prepare). Columns are cached, so this is
        //    what prepare adds on top.
        let c = std::time::Instant::now();
        world.prepare(&reads, 1);
        let t_build = c.elapsed().as_secs_f64();
        // 3. Padded: copy the chunk and its one-cell border into one array.
        let c = std::time::Instant::now();
        let shared = world.shared_for(&reads);
        let padded = shared.padded(p, open);
        let t_pad = c.elapsed().as_secs_f64();
        // 4. Mesh: faces, AO, greedy merge, water and collision from the padded array.
        let c = std::time::Instant::now();
        let _ = shared.mesh_from(p, open, &padded);
        let t_mesh = c.elapsed().as_secs_f64();
        let dt = t_col + t_build + t_pad + t_mesh;
        let st = &mut stages[p.lod as usize];
        st[0] += t_col;
        st[1] += t_build;
        st[2] += t_pad;
        st[3] += t_mesh;
        let slot = &mut per_level[p.lod as usize];
        slot.0 += 1;
        slot.1 += dt;
        let now = t0.elapsed().as_secs_f64();
        if in_gap(&p) {
            gap_left -= 1;
            if gap_left == 0 {
                gap_t = now;
            }
        }
        if p.lod >= 3 {
            horizon_left -= 1;
            if horizon_left == 0 {
                horizon_t = now;
            }
        }
        if p.lod >= 2 {
            mid_left -= 1;
            if mid_left == 0 {
                mid_t = now;
            }
        }
    }
    Timing {
        stages,
        gap: gap_t,
        horizon: horizon_t,
        mid: mid_t,
        all: t0.elapsed().as_secs_f64(),
        per_level,
    }
}
