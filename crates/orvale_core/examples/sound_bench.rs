//! Times the sound code: what one play costs before the cache (a fresh synth each time), what a play costs with the
//! cache warm, and how long the background warm-up takes for every clip. Run:
//!   cargo run --release -p orvale_core --example sound_bench
use orvale_core::sound::{cache, clip, Sound};
use std::time::Instant;

fn main() {
    let every = cache::every();
    let clips = every.len() * cache::VARIANTS as usize;

    // Before: every play synthesises its clip on the spot.
    let rounds = 20;
    let t = Instant::now();
    let mut sink = 0usize;
    for r in 0..rounds {
        for s in &every {
            sink += clip(*s, r as u64 + 1).len();
        }
    }
    let uncached = t.elapsed().as_secs_f64() * 1e3 / (rounds * every.len()) as f64;

    // The warm-up: every sound, every variant, once.
    let shared = cache::shared();
    let t = Instant::now();
    let made = cache::warm(&shared);
    let warm_ms = t.elapsed().as_secs_f64() * 1e3;

    // After: a play takes a cached clip (a lookup and a shared pointer).
    let t = Instant::now();
    let plays = 200_000usize;
    for i in 0..plays {
        let s = every[i % every.len()];
        sink += cache::fetch(&shared, s, (i % cache::VARIANTS as usize) as u8).len();
    }
    let cached_us = t.elapsed().as_secs_f64() * 1e6 / plays as f64;

    let sound: Sound = Sound::Ui(orvale_core::sound::Ui::LevelUp);
    println!(
        "sounds: {}  clips: {clips}  made by warm-up: {made}",
        every.len()
    );
    println!("play without cache: {uncached:.3} ms per sound (average over all sounds)");
    println!("warm-up, all clips: {warm_ms:.1} ms total, on a background thread");
    println!("play with cache:    {cached_us:.3} us per play (lookup, shared clip)");
    println!("(level-up clip is {:.0} ms long)", sound.length() * 1e3);
    std::hint::black_box(sink);
}
