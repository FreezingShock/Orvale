//! Prints one digest per seed over the generated chunks around spawn, at three levels of detail. Run it before and
//! after a change that must not change the world, and compare the lines. Any difference means the world changed.
//!
//! Usage: `cargo run --release -p orvale_core --bin digest`
use std::sync::Arc;
use terrane_core::{gen::Generator, plan::WorldPlan, ChunkPos, WORLD_CHUNKS_Y};

/// FNV-1a over bytes, folded into `h`.
fn feed(h: &mut u64, bytes: &[u8]) {
    for &b in bytes {
        *h ^= b as u64;
        *h = h.wrapping_mul(0x0100_0000_01b3);
    }
}

fn main() {
    for seed in [7u64, 2026, 1] {
        let gen = Generator::new(Arc::new(WorldPlan::with_spawn(
            seed,
            &orvale_core::village::SPAWN,
        )));
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for lod in 0..3u8 {
            for x in -3..=3 {
                for y in 0..WORLD_CHUNKS_Y {
                    for z in -3..=3 {
                        let chunk = gen.generate_exact(ChunkPos::new(lod, x, y, z));
                        for id in &chunk.palette {
                            feed(&mut h, &id.to_le_bytes());
                        }
                        feed(&mut h, &[chunk.bits]);
                        for word in &chunk.data {
                            feed(&mut h, &word.to_le_bytes());
                        }
                    }
                }
            }
        }
        println!("seed {seed}: {h:016x}");
    }
}
