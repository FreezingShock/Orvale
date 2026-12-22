//! Times building the Garden's chunks near the arrival, and prints a digest of them: run before and after a speed change.
//! `cargo run --release -p orvale_core --example gardenbench [reach in blocks] [threads]`
use terrane_core::{world::World, ChunkPos};

fn main() {
    let arg = |i: usize, d: i32| {
        std::env::args()
            .nth(i)
            .and_then(|a| a.parse().ok())
            .unwrap_or(d)
    };
    let (reach, threads) = (arg(1, 96), arg(2, 1) as usize);
    let t = std::time::Instant::now();
    let mut w = World::new(orvale_core::thinway::GARDEN_SEED, 1 << 30, None)
        .with_blocks(orvale_core::thinway::dimension_blocks(1).expect("garden"));
    println!("world {:.0} ms", t.elapsed().as_secs_f64() * 1e3);
    // The layout's own tables (forest, water, lamps) are made once a run, on a thread of their own in the game.
    let t = std::time::Instant::now();
    w.get_block(0, 100, 0);
    println!("layout {:.0} ms", t.elapsed().as_secs_f64() * 1e3);
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for lod in 0..4u8 {
        // A coarser level covers the same distance on foot times its cell, as the streaming rings do.
        let c = 32 << lod;
        let n = ((reach << lod) / c).max(1);
        let all: Vec<ChunkPos> = (-n..n)
            .flat_map(|x| {
                (-n..n).flat_map(move |z| (0..=(256 / c)).map(move |y| ChunkPos { lod, x, y, z }))
            })
            .collect();
        let t = std::time::Instant::now();
        w.prepare(&all, threads);
        let s = t.elapsed().as_secs_f64();
        println!(
            "lod {lod}: {} chunks {:.0} ms, {:.2} ms a chunk",
            all.len(),
            s * 1e3,
            s * 1e3 / all.len() as f64
        );
        for p in &all {
            let chunk = w.chunk(*p);
            for i in 0..32 * 32 * 32 {
                hash = (hash ^ u64::from(chunk.get(i))).wrapping_mul(0x0100_0000_01b3);
            }
        }
    }
    println!("digest {hash:016x}");
}
