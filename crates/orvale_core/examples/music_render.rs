//! Renders every music track to a stereo WAV, so the score can be heard without running the game, and prints what it
//! costs to make: seconds of music per second of one core, peak and loudness.
//!
//! `cargo run --release -p orvale_core --example music_render -- <out_dir> [title filter]`
//! (default `target/music`). Files are `NN_<title>.wav`, 16-bit stereo at `music::RATE`.
//!
//! `-- <out_dir> --journey` instead writes `journey.wav`: the title screen, then into a forest by day, with the
//! director choosing and the real gaps shortened to ten seconds so the arrival can be heard in a few minutes.
use orvale_core::music::{self, tracks, Moment, Music, Place};
use std::io::Write;
use std::time::Instant;
use terrane_core::terrain::Biome;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let out = args
        .get(1)
        .cloned()
        .unwrap_or_else(|| "target/music".into());
    let filter = args.get(2).cloned().unwrap_or_default();
    std::fs::create_dir_all(&out).expect("make the output folder");
    if filter == "--journey" {
        journey(&out);
        return;
    }
    if filter == "--stems" {
        stems(
            &out,
            args.get(3).map(|s| s.parse().unwrap_or(0)).unwrap_or(0),
        );
        return;
    }
    let mut total_secs = 0.0;
    let mut total_cpu = 0.0;
    for (i, t) in tracks::ALL.iter().enumerate() {
        if !filter.is_empty() && !t.title.to_lowercase().contains(&filter.to_lowercase()) {
            continue;
        }
        let mut m = Music::new(i as u64);
        m.start(i);
        let mut all: Vec<f32> = Vec::new();
        let mut buf = vec![0.0f32; 2 * 2048];
        let clock = Instant::now();
        while !m.silent() {
            m.render(&mut buf);
            all.extend_from_slice(&buf);
        }
        let cpu = clock.elapsed().as_secs_f64();
        let secs = all.len() as f64 / 2.0 / music::RATE as f64;
        let peak = all.iter().fold(0.0f32, |a, &x| a.max(x.abs()));
        let rms = (all.iter().map(|&x| (x * x) as f64).sum::<f64>() / all.len() as f64).sqrt();
        let name: String = t
            .title
            .to_lowercase()
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '_' })
            .collect();
        let path = format!("{out}/{:02}_{name}.wav", i + 1);
        write_wav(&path, &all);
        println!(
            "{:<18} {:>5.0} s  peak {:.2}  rms {:>5.1} dB  made in {:.2} s ({:.1}% of a core)",
            t.title,
            secs,
            peak,
            20.0 * rms.log10(),
            cpu,
            100.0 * cpu / secs
        );
        total_secs += secs;
        total_cpu += cpu;
    }
    println!(
        "all: {:.0} s of music made in {:.1} s ({:.2}% of a core while playing)",
        total_secs,
        total_cpu,
        100.0 * total_cpu / total_secs
    );
}

/// Each instrument of one track alone, for balancing: prints each one's loudness.
fn stems(out: &str, index: usize) {
    use orvale_core::music::score::Inst;
    for inst in [Inst::Piano, Inst::Pad, Inst::Bass, Inst::Bell] {
        let mut m = Music::new(1);
        m.start_only(index, |n| n.inst == inst);
        let mut all: Vec<f32> = Vec::new();
        let mut buf = vec![0.0f32; 2 * 2048];
        while !m.silent() {
            m.render(&mut buf);
            all.extend_from_slice(&buf);
        }
        let rms =
            (all.iter().map(|&x| (x * x) as f64).sum::<f64>() / all.len().max(1) as f64).sqrt();
        let peak = all.iter().fold(0.0f32, |a, &x| a.max(x.abs()));
        println!(
            "{inst:?}: rms {:.1} dB, peak {:.2}",
            20.0 * rms.log10(),
            peak
        );
        write_wav(&format!("{out}/stem_{index}_{inst:?}.wav"), &all);
    }
}

fn journey(out: &str) {
    let mut m = Music::new(2026);
    let mut all: Vec<f32> = Vec::new();
    let mut buf = vec![0.0f32; 2 * 2048];
    let block = 2048.0 / music::RATE as f32;
    let title = Moment {
        place: Place::Title,
        ..Moment::default()
    };
    let forest = Moment {
        place: Place::World,
        biome: Biome::Forest,
        hour: 9.0,
        ..Moment::default()
    };
    m.set(title);
    let mut t = 0.0f32;
    // Ninety seconds of the title, then into the world for one track.
    while t < 90.0 {
        m.render(&mut buf);
        all.extend_from_slice(&buf);
        t += block;
    }
    m.set(forest);
    // The title track fades, the world waits, its first track plays through.
    let mut stage = 0;
    while stage < 3 && t < 600.0 {
        m.render(&mut buf);
        all.extend_from_slice(&buf);
        t += block;
        stage = match (stage, m.silent()) {
            (0, true) => 1,
            (1, false) => 2,
            (2, true) => 3,
            (s, _) => s,
        };
    }
    // The hall's last tail.
    for _ in 0..((6.0 / block) as usize) {
        m.render(&mut buf);
        all.extend_from_slice(&buf);
    }
    write_wav(&format!("{out}/journey.wav"), &all);
    println!(
        "journey: {:.0} s",
        all.len() as f32 / 2.0 / music::RATE as f32
    );
}

fn write_wav(path: &str, stereo: &[f32]) {
    let rate = music::RATE;
    let data = (stereo.len() * 2) as u32;
    let mut f = std::io::BufWriter::new(std::fs::File::create(path).expect("create the wav"));
    let mut w = |b: &[u8]| f.write_all(b).expect("write the wav");
    w(b"RIFF");
    w(&(36 + data).to_le_bytes());
    w(b"WAVEfmt ");
    w(&16u32.to_le_bytes());
    w(&1u16.to_le_bytes());
    w(&2u16.to_le_bytes());
    w(&rate.to_le_bytes());
    w(&(rate * 4).to_le_bytes());
    w(&4u16.to_le_bytes());
    w(&16u16.to_le_bytes());
    w(b"data");
    w(&data.to_le_bytes());
    for &x in stereo {
        w(&((x.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
}
