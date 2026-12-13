//! Cost of `landform::river_under` (the river net's nearest-channel and valley-floor lookup) over a stretch of land.
//! Ignored by default: `cargo test --release -p terrane_core --test river_sample_bench -- --ignored --nocapture`.
//! Prints a checksum so two builds can be compared for identical output.
use std::time::Instant;
use terrane_core::landform::river_under;

#[test]
#[ignore]
fn river_sample_bench() {
    let seed = 7u64;
    let (n, step) = (600, 3.0f32);
    for (name, cap) in [("cap 90", 90.0f32), ("no cap", f32::MAX)] {
        let t = Instant::now();
        let mut sum = 0u64;
        for i in 0..n {
            for j in 0..n {
                let (x, z) = (-900.0 + i as f32 * step, -900.0 + j as f32 * step);
                let r = river_under(seed, x, z, cap);
                sum = sum.rotate_left(5) ^ r.1.to_bits() as u64;
                for c in r.0 {
                    sum = sum.rotate_left(5)
                        ^ (c.depth.to_bits() as u64)
                        ^ ((c.valley.to_bits() as u64) << 7)
                        ^ ((c.past.to_bits() as u64) << 13)
                        ^ ((c.channel.to_bits() as u64) << 21);
                }
            }
        }
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        println!(
            "river_sample_bench {name}: {:.1} ns per sample, checksum {sum:016x}",
            ms * 1e6 / (n * n) as f64
        );
    }
}
