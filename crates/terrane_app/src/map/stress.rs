//! Stress test for the map thread, without a window or a GPU. It starts the real map thread on a saved store, then
//! runs the requests a player makes: a zoom sweep (each level in turn), a pan sweep (one tile east at a time), and a
//! reopen (the same sweeps on a new thread, with the rendered tiles of the first run on disk). Every number is a time
//! from a request to the last image of that request. Ignored by default:
//!
//!   cargo test --release -p terrane_app map::stress -- --ignored --nocapture
//!
//! Set `TERRANE_MAP_RENDER_CACHE=0` or `TERRANE_MAP_THREADS=1` to compare the toggles.
use super::{start, Feed, Key, Palette};
use std::collections::HashSet;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use terrane_core::block::BlockId;
use terrane_core::map::{Cell, Look, MapStore, KIND_LEAF, TILE, TILE_PX};
use terrane_core::CS;

const LOOK: Look = Look {
    shade: [59, 53, 80],
    water: [60, 140, 190],
    deep: [30, 50, 100],
    foam: [230, 240, 245],
    cloud: [[246, 240, 246], [226, 222, 236], [196, 192, 216]],
};

fn color(b: BlockId) -> [u8; 3] {
    [(b as u8).wrapping_mul(37), 120, 80]
}

/// A saved explored area of `side` x `side` level-0 tiles, the size of a long session (about 2,700 tiles).
fn cell(x: i32, z: i32) -> Cell {
    let h = 40 + ((x * 7 + z * 3).rem_euclid(23) + (x / 5 + z / 7).rem_euclid(9)) as u16;
    Cell {
        h,
        rgb: [(60 + (x & 15) * 4) as u8, (120 + (z & 15) * 3) as u8, 70],
        water: if h < 46 { (47 - h) as u8 } else { 0 },
        kind: u8::from((x + z) % 11 == 0),
    }
}

fn saved_store(dir: &PathBuf, side: i32) {
    let cs = CS as i32;
    let per = TILE / cs;
    let mut store = MapStore::new();
    for tz in 0..side * per {
        for tx in 0..side * per {
            let cells: Vec<Cell> = (0..cs * cs)
                .map(|k| {
                    let (x, z) = (tx * cs + k % cs, tz * cs + k / cs);
                    let h = 40
                        + ((x * 7 + z * 3).rem_euclid(23) + (x / 5 + z / 7).rem_euclid(9)) as u16;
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
    let _ = std::fs::remove_dir_all(dir);
    store.save(dir).expect("save the stress store");
}

/// The tiles a view shows: a `w` x `h` block of tiles at `level` from `(x0, z0)`, and their parents as the app asks.
fn view_keys(level: u8, x0: i32, z0: i32, w: i32, h: i32) -> Vec<Key> {
    let mut keys: Vec<Key> = (0..h)
        .flat_map(|dz| (0..w).map(move |dx| (level, x0 + dx, z0 + dz)))
        .collect();
    if level + 1 < terrane_core::map::LEVELS {
        let mut parents: Vec<Key> = keys
            .iter()
            .map(|k| (level + 1, k.1.div_euclid(2), k.2.div_euclid(2)))
            .collect();
        parents.sort_unstable();
        parents.dedup();
        keys.extend(parents);
    }
    keys
}

/// Sends one request, as the app does (`missing` is what the view lacks), and waits for every key it asked for.
/// Returns the time to the last image, and how many images came back.
fn request(
    link: &super::Link,
    have: &mut HashSet<Key>,
    slot: usize,
    keys: Vec<Key>,
) -> (Duration, usize) {
    let missing: Vec<Key> = keys.iter().copied().filter(|k| !have.contains(k)).collect();
    // Only what the view lacks: the rest it already holds as textures, and the thread does not send them again.
    let want: HashSet<Key> = missing.iter().copied().collect();
    let t = Instant::now();
    link.tx
        .send(Feed::Show {
            slot,
            keys,
            missing: missing.clone(),
        })
        .unwrap();
    let mut got: HashSet<Key> = HashSet::new();
    let mut count = 0;
    if want.is_empty() {
        return (t.elapsed(), 0);
    }
    let deadline = t + Duration::from_secs(120);
    while !want.is_subset(&got) {
        let left = deadline.saturating_duration_since(Instant::now());
        match link.rx.recv_timeout(left) {
            Ok(img) => {
                count += 1;
                // The app keeps what it has been sent (a texture), so a later request does not ask for it again.
                have.insert(img.key);
                if want.contains(&img.key) {
                    got.insert(img.key);
                }
            }
            Err(_) => panic!(
                "map thread stopped answering: {} of {} tiles",
                got.len(),
                want.len()
            ),
        }
    }
    (t.elapsed(), count)
}

fn run_sweeps(dir: &PathBuf, label: &str) {
    let pal = Palette {
        color,
        water: 0,
        look: LOOK,
    };
    let t0 = Instant::now();
    let (link, handle) = start(Some(dir.clone()), pal);
    let open = t0.elapsed();
    let mut have: HashSet<Key> = HashSet::new();
    println!(
        "[{label}] thread started (store loaded) in {:.0} ms",
        open.as_secs_f64() * 1e3
    );

    // Zoom sweep: the same screen, one level at a time, from the finest to the coarsest.
    let (cx, cz) = (16, 16);
    for level in 0..terrane_core::map::LEVELS {
        let keys = view_keys(
            level,
            cx >> level,
            cz >> level,
            // A screen shows about 8 x 5 tiles at any level (each tile is 256 px on screen), plus its parents.
            8,
            5,
        );
        let (d, n) = request(&link, &mut have, 1, keys.clone());
        println!(
            "[{label}] zoom level {level}: {} keys, all in {:.0} ms ({n} images)",
            keys.len(),
            d.as_secs_f64() * 1e3
        );
    }

    // Pan sweep at level 1: 20 steps east, each asking for the next column of tiles.
    let mut worst = Duration::ZERO;
    let mut total = Duration::ZERO;
    for step in 0..20 {
        let keys = view_keys(1, cx / 2 + step, cz / 2, 8, 5);
        let (d, _) = request(&link, &mut have, 1, keys);
        worst = worst.max(d);
        total += d;
    }
    println!(
        "[{label}] pan sweep (20 steps, level 1): mean {:.0} ms, worst {:.0} ms",
        total.as_secs_f64() * 1e3 / 20.0,
        worst.as_secs_f64() * 1e3
    );

    let _ = link.tx.send(Feed::Quit);
    let _ = handle.join();
}

#[test]
#[ignore]
fn map_thread_sweeps_and_reopen() {
    let dir = std::env::temp_dir().join("terrane-map-stress");
    saved_store(&dir, 52);
    println!(
        "threads: {:?}, render cache: {:?}",
        std::env::var("TERRANE_MAP_THREADS").ok(),
        std::env::var("TERRANE_MAP_RENDER_CACHE").ok()
    );
    run_sweeps(&dir, "first open");
    run_sweeps(&dir, "reopen");
    let _ = std::fs::remove_dir_all(&dir);
}

/// How far the summary tiles are from the downsampled tiles, per level: mean and worst colour difference per channel.
/// Ignored by default; `cargo test --release -p terrane_app map::stress::summary_parity -- --ignored --nocapture`.
#[test]
#[ignore]
fn summary_parity() {
    use terrane_core::map::{downsample, raster, raster_smooth, summary_store, TILE_PX};
    let dir = std::env::temp_dir().join("terrane-map-parity");
    saved_store(&dir, 4);
    let mut store = MapStore::load(&dir);
    let _ = std::fs::remove_dir_all(&dir);
    // Tall single-block features, like trees and walls, on every fifth chunk column: the case that made thin streaks.
    if std::env::var_os("TERRANE_PARITY_SPIKES").is_some() {
        let cs = CS as i32;
        for cz in 0..8 * 2 {
            for cx in 0..8 * 2 {
                if (cx + cz) % 5 != 0 {
                    continue;
                }
                let cells: Vec<Cell> = (0..cs * cs)
                    .map(|k| {
                        let (x, z) = (cx * cs + k % cs, cz * cs + k / cs);
                        let base = cell(x, z);
                        if (x + z) % 3 == 0 {
                            Cell {
                                h: base.h + 36,
                                rgb: [40, 110, 40],
                                water: 0,
                                kind: KIND_LEAF,
                            }
                        } else {
                            base
                        }
                    })
                    .collect();
                store.put(0, cx, cz, &cells);
            }
        }
    }
    let n = TILE_PX * TILE_PX * 4;
    for level in 1..terrane_core::map::LEVELS {
        let (mut sum_abs, mut worst, mut count) = (0f64, 0u32, 0u64);
        for ty in 0..2 {
            for tx in 0..2 {
                let key = (tx, ty);
                let mut summary = vec![0u8; n];
                raster_smooth(&summary_store(&store, key, level), key, &LOOK, &mut summary);
                // The downsampled reference: four children of the level below, each drawn from its own level-0 tiles.
                let child = |l: u8, x: i32, z: i32| -> Vec<u8> {
                    let mut out = vec![0u8; n];
                    if l == 0 {
                        raster(&store, (x, z), &LOOK, &mut out);
                    }
                    out
                };
                let _ = child;
                let mut kids: Vec<Vec<u8>> = Vec::new();
                for (dx, dz) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let c = (level - 1, key.0 * 2 + dx, key.1 * 2 + dz);
                    kids.push(recur_draw(&store, c));
                }
                let mut reference = vec![0u8; n];
                downsample([&kids[0], &kids[1], &kids[2], &kids[3]], &mut reference);
                for (a, b) in summary.chunks(4).zip(reference.chunks(4)) {
                    for c in 0..3 {
                        let d = (a[c] as i32 - b[c] as i32).unsigned_abs();
                        sum_abs += d as f64;
                        worst = worst.max(d);
                        count += 1;
                    }
                }
            }
        }
        println!(
            "level {level}: summary vs downsample, mean colour difference {:.2}, worst {}",
            sum_abs / count as f64,
            worst
        );
    }
}

/// A tile at any level, drawn the way the map does without a cache: level 0 from the store, coarser from children.
fn recur_draw(store: &MapStore, k: (u8, i32, i32)) -> Vec<u8> {
    let n = TILE_PX * TILE_PX * 4;
    let mut out = vec![0u8; n];
    if k.0 == 0 {
        terrane_core::map::raster(store, (k.1, k.2), &LOOK, &mut out);
        return out;
    }
    let kids: Vec<Vec<u8>> = [(0, 0), (1, 0), (0, 1), (1, 1)]
        .iter()
        .map(|&(dx, dz)| recur_draw(store, (k.0 - 1, k.1 * 2 + dx, k.2 * 2 + dz)))
        .collect();
    terrane_core::map::downsample([&kids[0], &kids[1], &kids[2], &kids[3]], &mut out);
    out
}

/// The whole path a view takes, with no window: `MapView::show` asks, `MapView::pump` uploads (egui's context works
/// without a GPU), `MapView::texture` is what the view draws. Each zoom level is asked for the way the fullscreen map
/// asks (the tiles it shows, plus the parents), and the test reports how many of the shown tiles have a texture.
/// Ignored by default; `cargo test --release -p terrane_app map::stress::view_outer_zoom -- --ignored --nocapture`.
#[test]
#[ignore]
fn view_outer_zoom() {
    use super::MapView;
    let dir = std::env::temp_dir().join("terrane-map-view");
    saved_store(&dir, 16);
    let ctx = egui::Context::default();
    let pal = Palette {
        color,
        water: 0,
        look: LOOK,
    };
    let (link, _handle) = start(Some(dir.clone()), pal);
    let mut view = MapView::new(link);
    for level in (0..terrane_core::map::LEVELS).rev() {
        let (w, h) = (8, 5);
        let keys = view_keys(level, 4 >> level, 4 >> level, w, h);
        let shown: Vec<Key> = keys.clone();
        let t = Instant::now();
        view.show(1, keys);
        let deadline = Instant::now() + Duration::from_secs(60);
        let mut have = 0;
        loop {
            ctx.run_ui(Default::default(), |_| {
                view.pump(&ctx);
            });
            have = shown
                .iter()
                .filter(|k| view.texture(**k).is_some_and(|(src, _)| src == **k))
                .count();
            if have == shown.len() || Instant::now() > deadline {
                break;
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        println!(
            "view level {level}: {have} of {} shown tiles have their own texture after {:.0} ms (view holds {})",
            shown.len(),
            t.elapsed().as_secs_f64() * 1e3,
            view.textures()
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Whether the coarse tiles hold any drawn pixel (alpha above 0). A tile with none looks like the empty background.
/// Ignored by default; `cargo test --release -p terrane_app map::stress::coarse_has_pixels -- --ignored --nocapture`.
#[test]
#[ignore]
fn coarse_has_pixels() {
    let dir = std::env::temp_dir().join("terrane-map-pixels");
    saved_store(&dir, 16);
    let store = MapStore::load(&dir);
    let _ = std::fs::remove_dir_all(&dir);
    let opaque = |img: &[u8]| img.chunks(4).filter(|p| p[3] > 0).count();
    for level in 0..terrane_core::map::LEVELS {
        let key = (level, 4 >> level, 4 >> level);
        let by_children = recur_draw(&store, key);
        let by_summary = {
            let mut out = vec![0u8; TILE_PX * TILE_PX * 4];
            if level == 0 {
                terrane_core::map::raster(&store, (key.1, key.2), &LOOK, &mut out);
            } else {
                let sum = terrane_core::map::summary_store(&store, (key.1, key.2), level);
                terrane_core::map::raster_smooth(&sum, (key.1, key.2), &LOOK, &mut out);
            }
            out
        };
        println!(
            "level {level}: drawn pixels, from children {} of {}, summary {} of {}",
            opaque(&by_children),
            TILE_PX * TILE_PX,
            opaque(&by_summary),
            TILE_PX * TILE_PX
        );
    }
}

/// Writes side-by-side PNGs of a coarse tile drawn from the summary and from its children (the downsample), for
/// looking at. Ignored by default; set `TERRANE_PARITY_SPIKES=1` for the tall-feature store.
/// `cargo test --release -p terrane_app map::stress::summary_pictures -- --ignored --nocapture` writes /tmp/summary_L<level>.png.
#[test]
#[ignore]
fn summary_pictures() {
    use terrane_core::map::{raster, raster_smooth, summary_store};
    let dir = std::env::temp_dir().join("terrane-map-pictures");
    saved_store(&dir, 8);
    let mut store = MapStore::load(&dir);
    let _ = std::fs::remove_dir_all(&dir);
    if std::env::var_os("TERRANE_PARITY_SPIKES").is_some() {
        let cs = CS as i32;
        for cz in 0..16 {
            for cx in 0..16 {
                if (cx + cz) % 5 != 0 {
                    continue;
                }
                let cells: Vec<Cell> = (0..cs * cs)
                    .map(|k| {
                        let (x, z) = (cx * cs + k % cs, cz * cs + k / cs);
                        let base = cell(x, z);
                        if (x + z) % 3 == 0 {
                            Cell {
                                h: base.h + 36,
                                rgb: [40, 110, 40],
                                water: 0,
                                kind: KIND_LEAF,
                            }
                        } else {
                            base
                        }
                    })
                    .collect();
                store.put(0, cx, cz, &cells);
            }
        }
    }
    let w = TILE_PX * 2 + 8;
    for level in 1..4u8 {
        let key = (0, 0);
        let mut summary = vec![0u8; TILE_PX * TILE_PX * 4];
        raster_smooth(&summary_store(&store, key, level), key, &LOOK, &mut summary);
        let reference = recur_draw(&store, (level, key.0, key.1));
        let mut img = vec![40u8; w * TILE_PX * 4];
        for y in 0..TILE_PX {
            for x in 0..TILE_PX {
                let s = (y * TILE_PX + x) * 4;
                let d = (y * w + x) * 4;
                img[d..d + 4].copy_from_slice(&reference[s..s + 4]);
                let d2 = (y * w + x + TILE_PX + 8) * 4;
                img[d2..d2 + 4].copy_from_slice(&summary[s..s + 4]);
            }
        }
        let path = format!(
            "/tmp/summary_L{level}{}.png",
            if std::env::var_os("TERRANE_PARITY_SPIKES").is_some() {
                "_spikes"
            } else {
                ""
            }
        );
        let file = std::fs::File::create(&path).unwrap();
        let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w as u32, TILE_PX as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header().unwrap().write_image_data(&img).unwrap();
        println!("wrote {path}: left downsample, right summary");
    }
}
