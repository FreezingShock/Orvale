//! Measures every game sound for the sound-mix audit: one CSV row per clip with peak, loudness and brightness.
//!
//! `cargo run --release -p orvale_core --example sound_levels -- <out.csv>`
//! Columns: name, bucket, variant, seconds, peak_db, rms_db (over the audible part), short_db (loudest 300 ms,
//! a K-weight-like filter: high-pass 100 Hz and a gentle high shelf), centroid_hz, clipped (samples at full scale).
use orvale_core::sound::{cache, RATE};
use std::io::Write;

fn db(x: f32) -> f32 {
    20.0 * x.max(1e-9).log10()
}

/// A one-pole high-pass.
fn highpass(x: &[f32], hz: f32) -> Vec<f32> {
    let a = (-2.0 * std::f32::consts::PI * hz / RATE as f32).exp();
    let (mut py, mut px) = (0.0, 0.0);
    x.iter()
        .map(|&v| {
            let y = a * (py + v - px);
            py = y;
            px = v;
            y
        })
        .collect()
}

/// Spectral centroid from a zero-padded DFT of up to 8192 samples around the loudest part (crude, for ranking).
fn centroid(x: &[f32]) -> f32 {
    let n = 2048usize;
    if x.len() < n {
        return 0.0;
    }
    let mut best = 0usize;
    let mut bv = 0.0;
    let mut i = 0;
    while i + n <= x.len() {
        let e: f32 = x[i..i + n].iter().map(|v| v * v).sum();
        if e > bv {
            bv = e;
            best = i;
        }
        i += n / 2;
    }
    let w = &x[best..best + n];
    let (mut num, mut den) = (0.0f64, 0.0f64);
    for k in 1..n / 2 {
        let f = 2.0 * std::f64::consts::PI * k as f64 / n as f64;
        let (mut re, mut im) = (0.0f64, 0.0f64);
        for (t, v) in w.iter().enumerate() {
            let win = 0.5 - 0.5 * (2.0 * std::f64::consts::PI * t as f64 / n as f64).cos();
            let a = f * t as f64;
            re += *v as f64 * win * a.cos();
            im -= *v as f64 * win * a.sin();
        }
        let m = (re * re + im * im).sqrt();
        num += m * k as f64 * RATE as f64 / n as f64;
        den += m;
    }
    (num / den.max(1e-12)) as f32
}

fn main() {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "levels.csv".into());
    let mut f = std::fs::File::create(&out).unwrap();
    writeln!(
        f,
        "name,bucket,variant,seconds,peak_db,rms_db,short_db,centroid_hz,clipped"
    )
    .unwrap();
    for s in cache::every() {
        for v in 0..cache::variants(s) {
            let c: Vec<f32> = cache::render(s, v)
                .iter()
                .map(|&x| cache::to_f32(x))
                .collect();
            if c.is_empty() {
                continue;
            }
            let peak = c.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            let clipped = c.iter().filter(|x| x.abs() >= 0.9999).count();
            // audible part: samples within 40 dB of the peak
            let thr = peak * 0.01;
            let act: Vec<f32> = c.iter().copied().filter(|x| x.abs() > thr).collect();
            let rms = (act.iter().map(|x| x * x).sum::<f32>() / act.len().max(1) as f32).sqrt();
            let k = highpass(&c, 100.0);
            let win = (RATE as f32 * 0.3) as usize;
            let mut short = 0.0f32;
            let mut i = 0;
            while i < k.len() {
                let e = (k[i..(i + win).min(k.len())]
                    .iter()
                    .map(|x| x * x)
                    .sum::<f32>()
                    / win as f32)
                    .sqrt();
                short = short.max(e);
                i += win / 2;
            }
            writeln!(
                f,
                "{},{},{},{:.2},{:.1},{:.1},{:.1},{:.0},{}",
                s.name(),
                s.bucket(),
                v,
                c.len() as f32 / RATE as f32,
                db(peak),
                db(rms),
                db(short),
                centroid(&c),
                clipped
            )
            .unwrap();
        }
    }
}
