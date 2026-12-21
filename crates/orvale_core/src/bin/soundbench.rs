//! Cost of the sound clip cache warm-up (`sound::cache::warm`): every clip rendered once, as the background thread does
//! at start-up. Prints clips, samples, bytes kept and time, and the five dearest sounds. `soundbench`.
use orvale_core::sound::cache;
use std::time::Instant;

fn main() {
    let mut rows: Vec<(f64, String, usize)> = Vec::new();
    let (mut clips, mut samples) = (0usize, 0usize);
    let t0 = Instant::now();
    for sound in cache::every() {
        let t = Instant::now();
        let mut n = 0;
        for v in 0..cache::variants(sound) {
            let c = cache::render(sound, v);
            n += c.len();
            clips += 1;
        }
        samples += n;
        rows.push((t.elapsed().as_secs_f64() * 1000.0, format!("{sound:?}"), n));
    }
    let total = t0.elapsed().as_secs_f64() * 1000.0;
    println!(
        "soundbench: {} sounds, {clips} clips, {samples} samples ({:.1} MiB as i16), {total:.1} ms single thread",
        rows.len(),
        samples as f64 * 2.0 / 1048576.0
    );
    rows.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (ms, name, n) in rows.iter().take(5) {
        println!("  {ms:8.2} ms  {n:8} samples  {name}");
    }
}
