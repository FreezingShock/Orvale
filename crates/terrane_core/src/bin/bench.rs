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
    let mut per_chunk: Vec<(ChunkPos, Counts)> = Vec::with_capacity(selection.len());
    let drawn: std::collections::HashSet<ChunkPos> = selection.iter().copied().collect();
    for &p in &selection {
        let m = world.mesh_seams(p, lod::open_faces(&drawn, p));
        quads += m.quads.len();
        let c = Counts {
            solid: m.quads.len(),
            cutout: m.cutout.len(),
            inner: m.inner.len(),
            shell: match p.lod {
                0 => {
                    m.cutout.len()
                        + m.cutout
                            .iter()
                            .filter(|&&q| {
                                (q >> 28) & 7 != 3 && ((q ^ (q >> 7) ^ (q >> 13)) & 1) == 0
                            })
                            .count()
                }
                _ => 0,
            },
            glass: m.glass.len(),
            water: m.water.len(),
            ..Counts::default()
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
}
