//! The map's rendered tile cache: each drawn tile (256 px RGBA) kept on disk, LZ4-compressed, so a reopen does not
//! draw the explored ground again. The cell store (`terrane_core::map::MapStore`) stays the source of truth: a rendered
//! tile is only written at a save, after the cells it came from, and only deleted when its cells change (see
//! `Worker::save`). A file that is damaged, from another look or from another format is ignored and drawn again.
use std::fs;
use std::path::{Path, PathBuf};
use terrane_core::map::{Look, TILE_PX};

/// Bumped when the file layout or the drawing changes in a way the look does not show.
const FORMAT: u32 = 1;
const MAGIC: &[u8; 4] = b"TRC1";
/// Bytes of one tile image, RGBA.
const LEN: usize = TILE_PX * TILE_PX * 4;

/// A key that changes with the look, so tiles drawn with another palette are drawn again.
pub fn key_for(look: &Look) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325; // FNV-1a
    let mut eat = |bytes: &[u8]| {
        for &b in bytes {
            h ^= b as u64;
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    };
    eat(&FORMAT.to_le_bytes());
    eat(&look.shade);
    eat(&look.water);
    eat(&look.deep);
    eat(&look.foam);
    for c in &look.cloud {
        eat(c);
    }
    h
}

/// The file of tile `k` (level, x, z) under `dir`.
pub fn path(dir: &Path, k: (u8, i32, i32)) -> PathBuf {
    dir.join(format!("r{}_{}_{}.tile", k.0, k.1, k.2))
}

/// Compresses one tile image into the bytes of its file: magic, key, then the LZ4 block with its size.
pub fn encode(key: u64, rgba: &[u8]) -> Vec<u8> {
    debug_assert_eq!(rgba.len(), LEN);
    let mut out = Vec::with_capacity(16 + rgba.len() / 4);
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&key.to_le_bytes());
    out.extend_from_slice(&lz4_flex::compress_prepend_size(rgba));
    out
}

/// `encode` for many tiles at once, on `threads` threads (the map thread waits for them, so this keeps a round short).
pub fn encode_many(key: u64, rgba: &[Vec<u8>], threads: usize) -> Vec<Vec<u8>> {
    let mut out: Vec<Vec<u8>> = vec![Vec::new(); rgba.len()];
    let threads = threads.clamp(1, rgba.len().max(1));
    let work = std::sync::Mutex::new(rgba.iter().zip(out.iter_mut()));
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| loop {
                let item = work.lock().unwrap_or_else(|e| e.into_inner()).next();
                let Some((img, slot)) = item else { break };
                *slot = encode(key, img);
            });
        }
    });
    out
}

/// The tile image in `bytes`, if they are a file of `key` and decode to a whole tile.
pub fn decode(key: u64, bytes: &[u8]) -> Option<Vec<u8>> {
    if bytes.len() < 12 || &bytes[..4] != MAGIC {
        return None;
    }
    let stored = u64::from_le_bytes(bytes[4..12].try_into().ok()?);
    if stored != key {
        return None;
    }
    let rgba = lz4_flex::decompress_size_prepended(&bytes[12..]).ok()?;
    (rgba.len() == LEN).then_some(rgba)
}

/// Writes the file of tile `k` through a temporary file and a rename. Errors are reported, not fatal.
pub fn write(dir: &Path, k: (u8, i32, i32), bytes: &[u8]) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    let file = path(dir, k);
    let tmp = file.with_extension("tmp");
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, &file)
}

/// Reads the image of tile `k` if its file is there and valid for `key`.
pub fn read(dir: &Path, k: (u8, i32, i32), key: u64) -> Option<Vec<u8>> {
    decode(key, &fs::read(path(dir, k)).ok()?)
}

/// Deletes the file of tile `k`, if any.
pub fn remove(dir: &Path, k: (u8, i32, i32)) {
    let _ = fs::remove_file(path(dir, k));
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOOK: Look = Look {
        shade: [59, 53, 80],
        water: [60, 140, 190],
        deep: [30, 50, 100],
        foam: [230, 240, 245],
        cloud: [[246, 240, 246], [226, 222, 236], [196, 192, 216]],
    };

    fn sample() -> Vec<u8> {
        (0..LEN)
            .map(|i| if (i / 4) % 7 == 0 { 200 } else { 90 })
            .collect()
    }

    #[test]
    fn round_trip_and_key_check() {
        let img = sample();
        let key = key_for(&LOOK);
        let bytes = encode(key, &img);
        assert!(bytes.len() < LEN / 2, "flat art should compress well");
        assert_eq!(decode(key, &bytes).as_deref(), Some(&img[..]));
        assert_eq!(decode(key ^ 1, &bytes), None, "another look must not match");
    }

    #[test]
    fn damaged_files_are_ignored() {
        let key = key_for(&LOOK);
        assert_eq!(decode(key, b"nope"), None);
        let mut bytes = encode(key, &sample());
        bytes.truncate(bytes.len() / 2);
        assert_eq!(decode(key, &bytes), None);
    }

    #[test]
    fn look_changes_the_key() {
        let mut other = LOOK;
        other.foam = [1, 2, 3];
        assert_ne!(key_for(&LOOK), key_for(&other));
    }
}

/// Size and speed of the cache on real drawing: a synthetic explored area, drawn with the game's look. Ignored by
/// default; `cargo test --release -p terrane_app render_cache -- --ignored --nocapture`.
#[cfg(test)]
mod bench {
    use super::*;
    use std::time::Instant;
    use terrane_core::map::{raster, Cell, MapStore, TILE};
    use terrane_core::CS;

    #[test]
    #[ignore]
    fn cache_size_and_speed() {
        let cs = CS as i32;
        let side = 12;
        let mut store = MapStore::new();
        for tz in 0..side * (TILE / cs) {
            for tx in 0..side * (TILE / cs) {
                let cells: Vec<Cell> = (0..cs * cs)
                    .map(|k| {
                        let (x, z) = (tx * cs + k % cs, tz * cs + k / cs);
                        let h = 40
                            + ((x * 7 + z * 3).rem_euclid(23) + (x / 5 + z / 7).rem_euclid(9))
                                as u16;
                        Cell {
                            h,
                            rgb: [(60 + (x & 15) * 4) as u8, (120 + (z & 15) * 3) as u8, 70],
                            water: if h < 46 { (47 - h) as u8 } else { 0 },
                            kind: u8::from((x + z) % 11 == 0),
                        }
                    })
                    .collect();
                store.put(0, tx, tz, &cells);
            }
        }
        let look = Look {
            shade: [59, 53, 80],
            water: [60, 140, 190],
            deep: [30, 50, 100],
            foam: [230, 240, 245],
            cloud: [[246, 240, 246], [226, 222, 236], [196, 192, 216]],
        };
        let key = key_for(&look);
        let n = (side * side) as usize;
        let mut out = vec![0u8; LEN];
        let (mut raw, mut packed, mut draw, mut load) = (0usize, 0usize, 0.0f64, 0.0f64);
        let mut files = Vec::new();
        for k in 0..n {
            let xz = (k as i32 % side, k as i32 / side);
            let t = Instant::now();
            raster(&store, xz, &look, &mut out);
            draw += t.elapsed().as_secs_f64();
            let bytes = encode(key, &out);
            raw += LEN;
            packed += bytes.len();
            files.push(bytes);
        }
        for (k, bytes) in files.iter().enumerate() {
            let t = Instant::now();
            let img = decode(key, bytes).expect("valid");
            load += t.elapsed().as_secs_f64();
            assert_eq!(img.len(), LEN);
            let _ = k;
        }
        println!(
            "{n} tiles: draw {:.2} ms each, load {:.2} ms each; {:.1} KB each packed ({:.1}x smaller than RGBA)",
            draw * 1e3 / n as f64,
            load * 1e3 / n as f64,
            packed as f64 / n as f64 / 1024.0,
            raw as f64 / packed as f64
        );
    }
}
