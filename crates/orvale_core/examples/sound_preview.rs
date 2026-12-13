//! Writes every game sound as a WAV file, so the sounds can be heard (and compared) without running the game, and
//! prints what they cost: render time, clip count, and the memory the warm cache holds.
//!
//! `cargo run --release -p orvale_core --example sound_preview -- <out_dir>` (default `target/sound_preview`).
//! Each sound gets one file per variant: `<name>_<bucket>_<variant>.wav`, mono 16-bit at `sound::RATE`, and
//! `walk_demo.wav` is a scripted walk through the footstep logic and `ambient_demo.wav` a minute of the ambience, both
//! in stereo.
use orvale_core::sound::{self, cache};
use std::io::Write;
use std::time::Instant;

fn main() {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/sound_preview".into());
    std::fs::create_dir_all(&out).expect("make the output folder");
    let sounds = cache::every();
    let t = Instant::now();
    let mut clips = 0usize;
    let mut samples = 0usize;
    let mut peak_max = 0.0_f32;
    for s in &sounds {
        for v in 0..cache::variants(*s) {
            let c: Vec<f32> = cache::render(*s, v)
                .iter()
                .map(|&x| cache::to_f32(x))
                .collect();
            clips += 1;
            samples += c.len();
            let peak = c.iter().fold(0.0_f32, |m, x| m.max(x.abs()));
            peak_max = peak_max.max(peak);
            let path = format!("{out}/{}_{}_{}.wav", s.name(), s.bucket(), v);
            write_wav(&path, &c);
        }
    }
    let ms = t.elapsed().as_secs_f64() * 1000.0;
    println!(
        "{} sounds, {clips} clips, {samples} samples ({:.1} MB in the cache as i16), rendered in {ms:.0} ms, loudest peak {peak_max:.2}",
        sounds.len(),
        samples as f64 * 2.0 / 1_048_576.0
    );
    walk_demo(&out);
    ambient_demo(&out);
    rain_demo(&out);
}

fn write_wav(path: &str, clip: &[f32]) {
    let rate = sound::RATE;
    let data = clip.len() as u32 * 2;
    let mut f = std::io::BufWriter::new(std::fs::File::create(path).expect("create a wav"));
    f.write_all(b"RIFF").unwrap();
    f.write_all(&(36 + data).to_le_bytes()).unwrap();
    f.write_all(b"WAVEfmt ").unwrap();
    f.write_all(&16u32.to_le_bytes()).unwrap();
    f.write_all(&1u16.to_le_bytes()).unwrap();
    f.write_all(&1u16.to_le_bytes()).unwrap();
    f.write_all(&rate.to_le_bytes()).unwrap();
    f.write_all(&(rate * 2).to_le_bytes()).unwrap();
    f.write_all(&2u16.to_le_bytes()).unwrap();
    f.write_all(&16u16.to_le_bytes()).unwrap();
    f.write_all(b"data").unwrap();
    f.write_all(&data.to_le_bytes()).unwrap();
    for &x in clip {
        let v = (x.clamp(-1.0, 1.0) * 32767.0) as i16;
        f.write_all(&v.to_le_bytes()).unwrap();
    }
}

/// A walk through the world, as the game would play it: the footstep logic (`sound::steps`) fed a scripted body, its
/// cues mixed at their pans into one stereo file, `walk_demo.wav`. It shows the cadence, the feet alternating, the
/// scuff on stopping, a step up, a landing, wading, plants and armour.
fn walk_demo(out: &str) {
    use orvale_core::blocks::DEFS;
    use orvale_core::sound::{Footsteps, Gait};
    use terrane_core::block::{BlockId, AIR};
    use terrane_core::player::{EV_JUMP, EV_LAND, SPRINT_SPEED, WALK_SPEED};
    let id = |name: &str| DEFS.iter().position(|d| d.name == name).unwrap() as BlockId;
    let dt = 1.0 / 60.0;
    // (seconds, speed, ground, at feet, armour, crouch, feet height)
    let script: Vec<(f32, f32, BlockId, BlockId, f32, bool, f32)> = vec![
        (0.5, 0.0, id("grass"), AIR, 0.0, false, 0.0),
        (3.0, WALK_SPEED, id("grass"), AIR, 0.0, false, 0.0),
        (
            2.0,
            WALK_SPEED,
            id("grass"),
            id("tall_grass"),
            0.0,
            false,
            0.0,
        ),
        (2.5, SPRINT_SPEED, id("gravel"), AIR, 0.0, false, 0.0),
        (0.8, 0.0, id("gravel"), AIR, 0.0, false, 0.0),
        (2.0, WALK_SPEED, id("plank"), AIR, 0.0, false, 1.0),
        (2.0, WALK_SPEED * 0.4, id("stone"), AIR, 0.0, true, 1.0),
        (2.5, WALK_SPEED, id("stone"), AIR, 1.0, false, 1.0),
        (2.5, WALK_SPEED, id("snow"), AIR, 0.0, false, 1.0),
        (2.5, WALK_SPEED, id("sand"), id("water"), 0.0, false, 1.0),
        (2.0, WALK_SPEED, id("leaf"), AIR, 0.0, false, 1.0),
        (1.0, 0.0, id("leaf"), AIR, 0.0, false, 1.0),
    ];
    let total: f32 = script.iter().map(|s| s.0).sum::<f32>() + 1.5;
    let mut mix = vec![0.0_f32; (total * sound::RATE as f32) as usize * 2];
    let mut feet = Footsteps::new();
    let mut cues = Vec::new();
    let mut t = 0.0_f32;
    let mut variant = 0u8;
    let mut last_y = 0.0;
    for (i, &(secs, speed, ground, at_feet, armour, crouching, y)) in script.iter().enumerate() {
        let frames = (secs / dt) as usize;
        for f in 0..frames {
            let mut events = 0;
            // A jump from the gravel stretch's end onto the planks: push-off, then a landing a moment later.
            if i == 5 && f == 0 {
                events |= EV_LAND;
            }
            if i == 4 && f == frames - 20 {
                events |= EV_JUMP;
            }
            let g = Gait {
                dt,
                speed,
                on_ground: !(i == 4 && f >= frames - 20),
                crouching,
                feet_y: if y != last_y && f < 2 { last_y } else { y },
                events,
                land_speed: 12.0,
                ground,
                at_feet,
                armour,
                ..Gait::default()
            };
            cues.clear();
            feet.update(&g, &mut cues);
            for c in &cues {
                variant = (variant + 1) % cache::variants(c.sound);
                let clip = cache::render(c.sound, variant);
                let (l, r) = ((1.0 - c.pan).min(1.0), (1.0 + c.pan).min(1.0));
                let start = (t * sound::RATE as f32) as usize * 2;
                for (k, &x) in clip.iter().enumerate() {
                    let x = cache::to_f32(x) * c.gain;
                    if let Some(s) = mix.get_mut(start + 2 * k) {
                        *s += x * l;
                    }
                    if let Some(s) = mix.get_mut(start + 2 * k + 1) {
                        *s += x * r;
                    }
                }
            }
            t += dt;
        }
        last_y = y;
    }
    write_wav_stereo(&format!("{out}/walk_demo.wav"), &mix);
    println!("walk_demo.wav: {total:.1} s");
}

fn write_wav_stereo(path: &str, interleaved: &[f32]) {
    let rate = sound::RATE;
    let data = interleaved.len() as u32 * 2;
    let mut f = std::io::BufWriter::new(std::fs::File::create(path).expect("create a wav"));
    f.write_all(b"RIFF").unwrap();
    f.write_all(&(36 + data).to_le_bytes()).unwrap();
    f.write_all(b"WAVEfmt ").unwrap();
    f.write_all(&16u32.to_le_bytes()).unwrap();
    f.write_all(&1u16.to_le_bytes()).unwrap();
    f.write_all(&2u16.to_le_bytes()).unwrap();
    f.write_all(&rate.to_le_bytes()).unwrap();
    f.write_all(&(rate * 4).to_le_bytes()).unwrap();
    f.write_all(&4u16.to_le_bytes()).unwrap();
    f.write_all(&16u16.to_le_bytes()).unwrap();
    f.write_all(b"data").unwrap();
    f.write_all(&data.to_le_bytes()).unwrap();
    for &x in interleaved {
        let v = (x.clamp(-1.0, 1.0) * 32767.0) as i16;
        f.write_all(&v.to_le_bytes()).unwrap();
    }
}

/// A minute of the place's sound, as the ambience director plays it: a meadow by day, a forest by day, a lake shore,
/// a meadow at night, a cave and a mountain top. `ambient_demo.wav`, stereo.
fn ambient_demo(out: &str) {
    use orvale_core::sound::{Ambience, Scene};
    use terrane_core::terrain::Biome;
    let dt = 1.0 / 60.0;
    let base = Scene {
        dt,
        biome: Biome::Meadow,
        hour: 10.0,
        season: 1,
        eye_y: 70.0,
        open: 1.0,
        water: 0.0,
        leaves: 0.1,
        underwater: false,
        falls: 0.0,
        weather: Default::default(),
    };
    let script = [
        (12.0, base),
        (
            12.0,
            Scene {
                biome: Biome::Forest,
                leaves: 0.9,
                open: 0.6,
                ..base
            },
        ),
        (
            10.0,
            Scene {
                biome: Biome::Beach,
                water: 1.0,
                leaves: 0.0,
                eye_y: 50.0,
                ..base
            },
        ),
        (10.0, Scene { hour: 23.0, ..base }),
        (
            8.0,
            Scene {
                open: 0.0,
                leaves: 0.0,
                eye_y: 30.0,
                ..base
            },
        ),
        (
            10.0,
            Scene {
                biome: Biome::Highland,
                eye_y: 140.0,
                leaves: 0.0,
                ..base
            },
        ),
    ];
    let total: f32 = script.iter().map(|s| s.0).sum::<f32>() + 3.5;
    let mut mix = vec![0.0_f32; (total * sound::RATE as f32) as usize * 2];
    let mut amb = Ambience::new();
    let mut cues = Vec::new();
    let mut t = 0.0_f32;
    let mut variant = 0u8;
    for (secs, scene) in script {
        for _ in 0..(secs / dt) as usize {
            cues.clear();
            amb.update(&scene, &mut cues);
            for c in &cues {
                variant = (variant + 1) % cache::variants(c.sound);
                add(&mut mix, t, &cache::render(c.sound, variant), c.gain, c.pan);
            }
            t += dt;
        }
    }
    write_wav_stereo(&format!("{out}/ambient_demo.wav"), &mix);
    println!("ambient_demo.wav: {total:.1} s");
}

/// A rainy afternoon through the ambience: rain on a meadow, under a tree, a doorway, under a roof, a storm with
/// thunder, and the drips after. `rain_demo.wav`, stereo.
fn rain_demo(out: &str) {
    use orvale_core::sound::{Ambience, Scene, WeatherScene};
    use terrane_core::terrain::Biome;
    let dt = 1.0 / 60.0;
    let rain = WeatherScene {
        rain: 0.7,
        wind: 0.55,
        open: 1.0,
        leaves: 0.1,
        wet: 1.0,
        ..WeatherScene::default()
    };
    let base = Scene {
        dt,
        biome: Biome::Meadow,
        hour: 15.0,
        season: 0,
        eye_y: 70.0,
        open: 1.0,
        water: 0.0,
        leaves: 0.1,
        underwater: false,
        falls: 0.0,
        weather: rain,
    };
    let script = [
        (14.0, base, 0),
        (
            12.0,
            Scene {
                leaves: 0.8,
                weather: WeatherScene {
                    under_leaves: true,
                    open: 0.5,
                    leaves: 0.8,
                    ..rain
                },
                ..base
            },
            0,
        ),
        (
            10.0,
            Scene {
                open: 0.4,
                weather: WeatherScene {
                    roof: true,
                    open: 0.3,
                    ..rain
                },
                ..base
            },
            0,
        ),
        (
            16.0,
            Scene {
                open: 0.1,
                weather: WeatherScene {
                    roof: true,
                    open: 0.0,
                    ..rain
                },
                ..base
            },
            0,
        ),
        (
            16.0,
            Scene {
                weather: WeatherScene {
                    rain: 1.0,
                    wind: 0.95,
                    ..rain
                },
                ..base
            },
            3,
        ),
        (
            12.0,
            Scene {
                open: 0.4,
                weather: WeatherScene {
                    rain: 0.0,
                    roof: true,
                    open: 0.3,
                    wet: 0.8,
                    ..rain
                },
                ..base
            },
            0,
        ),
    ];
    let total: f32 = script.iter().map(|s| s.0).sum::<f32>() + 9.0;
    let mut mix = vec![0.0_f32; (total * sound::RATE as f32) as usize * 2];
    let mut amb = Ambience::new();
    let mut cues = Vec::new();
    let mut t = 0.0_f32;
    let mut variant = 0u8;
    for (secs, scene, thunders) in script {
        let frames = (secs / dt) as usize;
        for f in 0..frames {
            cues.clear();
            amb.update(&scene, &mut cues);
            if thunders > 0 && f % (frames / thunders) == frames / thunders / 2 {
                amb.thunder(
                    0.3 + 0.3 * (f as f32 / frames as f32),
                    0.0,
                    &scene,
                    &mut cues,
                );
            }
            for c in &cues {
                variant = (variant + 1) % cache::variants(c.sound);
                add(&mut mix, t, &cache::render(c.sound, variant), c.gain, c.pan);
            }
            t += dt;
        }
    }
    write_wav_stereo(&format!("{out}/rain_demo.wav"), &mix);
    println!("rain_demo.wav: {total:.1} s");
}

/// Adds a mono clip into an interleaved stereo mix at `t` seconds, at `gain` and `pan`.
fn add(mix: &mut [f32], t: f32, clip: &[i16], gain: f32, pan: f32) {
    let (l, r) = ((1.0 - pan).min(1.0), (1.0 + pan).min(1.0));
    let start = (t * sound::RATE as f32) as usize * 2;
    for (k, &x) in clip.iter().enumerate() {
        let x = cache::to_f32(x) * gain;
        if let Some(s) = mix.get_mut(start + 2 * k) {
            *s += x * l;
        }
        if let Some(s) = mix.get_mut(start + 2 * k + 1) {
            *s += x * r;
        }
    }
}
