//! Writes WAV files so the game's procedural sounds can be heard: a short walk on each surface, a soft and a hard
//! landing on each, a block placed and a block broken. The clips are the same ones the game plays.
//!
//! Run: `cargo run --release -p orvale_core --example sound_wavs -- <out_dir>` (the default out_dir is `sound_wavs`).
use orvale_core::sound::{clip, Sound, Surface, RATE};
use std::{fs, path::PathBuf};
use terrane_core::registry::Material;

/// Writes mono 16-bit PCM WAV at `RATE`.
fn write_wav(path: &PathBuf, samples: &[f32]) -> std::io::Result<()> {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&RATE.to_le_bytes());
    out.extend_from_slice(&(RATE * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        let v = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    fs::write(path, out)
}

/// Six footsteps at a walk's pace, each with its own seed, so the variation can be heard.
fn walk(surface: Surface) -> Vec<f32> {
    let gap = (0.45 * RATE as f32) as usize;
    let steps = 6;
    let mut out = vec![0.0_f32; gap * steps + 2 * RATE as usize];
    for i in 0..steps {
        let seed = 100 + i as u64 + 10 * surface as u64;
        let c = clip(Sound::Step { surface, loud: 0.3 }, seed);
        let at = i * gap;
        for (k, v) in c.iter().enumerate() {
            out[at + k] += v;
        }
    }
    out
}

fn name(surface: Surface) -> &'static str {
    match surface {
        Surface::Grass => "grass",
        Surface::Dirt => "dirt",
        Surface::Stone => "stone",
        Surface::Wood => "wood",
        Surface::Sand => "sand",
        Surface::Snow => "snow",
        Surface::Gravel => "gravel",
    }
}

fn main() -> std::io::Result<()> {
    let dir = PathBuf::from(
        std::env::args()
            .nth(1)
            .unwrap_or_else(|| "sound_wavs".into()),
    );
    fs::create_dir_all(&dir)?;
    for surface in Surface::ALL {
        let n = name(surface);
        write_wav(&dir.join(format!("{n}_walk.wav")), &walk(surface))?;
        let soft = clip(
            Sound::Land {
                surface,
                force: 0.15,
            },
            7,
        );
        write_wav(&dir.join(format!("{n}_land_soft.wav")), &soft)?;
        let hard = clip(
            Sound::Land {
                surface,
                force: 1.0,
            },
            7,
        );
        write_wav(&dir.join(format!("{n}_land_hard.wav")), &hard)?;
    }
    write_wav(
        &dir.join("block_place_stone.wav"),
        &clip(Sound::Place(Material::Stone), 7),
    )?;
    write_wav(
        &dir.join("block_break_stone.wav"),
        &clip(Sound::Break(Material::Stone), 7),
    )?;
    write_wav(
        &dir.join("block_break_earth.wav"),
        &clip(Sound::Break(Material::Earth), 7),
    )?;
    println!("wrote sounds to {}", dir.display());
    Ok(())
}
