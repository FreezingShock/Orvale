//! The generated-chunk cache must return exactly what generation returns, must notice when the
//! generator's code changes, and must survive damaged or oversized folders without changing a mesh.
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};
use terrane_core::block::BlockId;
use terrane_core::{
    block::Block as B,
    gen::Generator,
    gencache::{generator_version, GenCache, SOURCES},
    plan::WorldPlan,
    region::RegionStore,
    world::World,
    ChunkPos,
};

/// A fresh folder for one test, removed at the start so reruns start empty.
fn test_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("terrane_gencache_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

/// Chunks spread over several regions and levels, so the test reaches more than one file.
fn sample_positions() -> Vec<ChunkPos> {
    let mut out = Vec::new();
    for lod in 0..2u8 {
        for x in [-9, -1, 0, 3, 8, 9] {
            for z in [-2, 0, 5, 11] {
                for y in 0..3 {
                    out.push(ChunkPos::new(lod, x, y, z));
                }
            }
        }
    }
    out
}

#[test]
fn stored_chunks_come_back_exactly_as_generated() {
    let dir = test_dir("round_trip");
    let seed = 7;
    let gen = Generator::new(std::sync::Arc::new(WorldPlan::new(seed)));
    let positions = sample_positions();
    {
        let mut cache = GenCache::open(&dir, seed, "").unwrap();
        for &p in &positions {
            assert!(cache.get(p).is_none(), "{p:?} cached before it was stored");
            cache.put(p, &gen.generate(p));
        }
        assert!(cache.flush().unwrap() > 0);
    }
    let mut cache = GenCache::open(&dir, seed, "").unwrap();
    for &p in &positions {
        let back = cache.get(p).expect("stored chunk missing after reopen");
        assert_eq!(
            back,
            gen.generate(p),
            "{p:?} differs after the cache round trip"
        );
    }
    assert_eq!(cache.stats.hits as usize, positions.len());
    assert_eq!(cache.stats.misses, 0);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_world_with_the_cache_meshes_exactly_like_one_without() {
    let dir = test_dir("mesh_match");
    let seed = 1;
    let mut plain = World::new(seed, 1 << 28, None);
    let mut cold = World::new(seed, 1 << 28, None)
        .with_gen_cache(Some(GenCache::open(&dir, seed, "").unwrap()));
    let positions = sample_positions();
    for &p in &positions {
        let a = plain.mesh(p);
        let b = cold.mesh(p);
        assert_eq!(a.quads, b.quads, "cold {p:?}");
        assert_eq!(a.water, b.water, "cold water {p:?}");
    }
    assert!(cold.flush().unwrap() > 0);
    drop(cold);
    let mut warm = World::new(seed, 1 << 28, None)
        .with_gen_cache(Some(GenCache::open(&dir, seed, "").unwrap()));
    for &p in &positions {
        let a = plain.mesh(p);
        let b = warm.mesh(p);
        assert_eq!(a.quads, b.quads, "warm {p:?}");
        assert_eq!(a.cutout, b.cutout, "warm cutout {p:?}");
        assert_eq!(a.water, b.water, "warm water {p:?}");
    }
    assert_eq!(warm.stats.generated, 0, "warm world generated chunks");
    assert!(warm.stats.cached > 0);
    for &p in &positions {
        assert!(
            warm.gen.has_columns(p.lod, p.x, p.z),
            "{p:?} columns not preloaded"
        );
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_player_edit_still_wins_over_the_cache() {
    let dir = test_dir("edits");
    let saves = dir.join("saves");
    let seed = 5;
    let ground = WorldPlan::new(seed).landmarks[0].ground as i32;
    {
        let mut w = World::new(seed, 1 << 28, Some(RegionStore::open(&saves).unwrap()))
            .with_gen_cache(Some(GenCache::open(dir.join("cache"), seed, "").unwrap()));
        w.set_block(3, ground + 20, 4, B::Marble as BlockId);
        assert!(w.flush().unwrap() > 0);
    }
    // With the saves: the edit is what the world shows.
    let mut w = World::new(seed, 1 << 28, Some(RegionStore::open(&saves).unwrap()))
        .with_gen_cache(Some(GenCache::open(dir.join("cache"), seed, "").unwrap()));
    assert_eq!(w.get_block(3, ground + 20, 4), B::Marble as BlockId);
    drop(w);
    // Without the saves but with the cache: the cache holds the unedited terrain, never the edit.
    let mut w = World::new(seed, 1 << 28, None)
        .with_gen_cache(Some(GenCache::open(dir.join("cache"), seed, "").unwrap()));
    assert_ne!(w.get_block(3, ground + 20, 4), B::Marble as BlockId);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_damaged_record_is_generated_again_without_panicking() {
    let dir = test_dir("damaged");
    let seed = 7;
    let gen = Generator::new(std::sync::Arc::new(WorldPlan::new(seed)));
    let p = ChunkPos::new(0, 1, 1, 1);
    let mut cache = GenCache::open(&dir, seed, "").unwrap();
    cache.put(p, &gen.generate(p));
    cache.flush().unwrap();
    let file = cache.dir().join("L0_0_0_0.gen");
    drop(cache);
    assert!(file.exists(), "expected region file {}", file.display());

    // Truncated in the middle of a record: the magic and the header are still right.
    let bytes = fs::read(&file).unwrap();
    fs::write(&file, &bytes[..bytes.len() / 2]).unwrap();
    let mut cache = GenCache::open(&dir, seed, "").unwrap();
    assert!(
        cache.get(p).is_none(),
        "a truncated region must not serve chunks"
    );
    assert_eq!(cache.stats.misses, 1);
    drop(cache);

    fs::write(&file, b"not a cache file").unwrap();
    let mut cache = GenCache::open(&dir, seed, "").unwrap();
    assert!(cache.get(p).is_none());
    // Storing the chunk again replaces the damaged file with a good one.
    cache.put(p, &gen.generate(p));
    cache.flush().unwrap();
    drop(cache);
    let mut cache = GenCache::open(&dir, seed, "").unwrap();
    assert_eq!(cache.get(p).unwrap(), gen.generate(p));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn folders_from_other_generator_versions_are_removed() {
    let base = test_dir("stale");
    let stale = base.join("v0000000000000001").join("seed_7");
    fs::create_dir_all(&stale).unwrap();
    fs::write(stale.join("L0_0_0_0.gen"), b"old").unwrap();
    let unrelated = base.join("keep_me");
    fs::create_dir_all(&unrelated).unwrap();

    let cache = GenCache::open(&base, 7, "").unwrap();
    assert!(
        !base.join("v0000000000000001").exists(),
        "stale version kept"
    );
    assert!(unrelated.exists(), "unrelated folder removed");
    assert!(cache.dir().starts_with(cache.base()));
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn column_sets_come_back_exactly() {
    let dir = test_dir("columns");
    let seed = 7;
    let gen = Generator::new(std::sync::Arc::new(WorldPlan::new(seed)));
    let sets = [(0u8, 3, -2), (1, -1, 4), (0, 0, 0)];
    {
        let mut cache = GenCache::open(&dir, seed, "").unwrap();
        for &(lod, x, z) in &sets {
            cache.put_columns(lod, x, z, &gen.columns(lod, x, z));
        }
    }
    let mut cache = GenCache::open(&dir, seed, "").unwrap();
    for &(lod, x, z) in &sets {
        let back = cache.get_columns(lod, x, z).expect("column set missing");
        assert_eq!(back, *gen.columns(lod, x, z), "{lod} {x} {z} differs");
    }
    assert!(cache.get_columns(0, 99, 99).is_none());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_folder_stays_under_its_cap() {
    let dir = test_dir("cap");
    let seed = 7;
    let gen = Generator::new(std::sync::Arc::new(WorldPlan::new(seed)));
    let cap: u64 = 96 << 10;
    let mut cache = GenCache::open(&dir, seed, "").unwrap();
    cache.set_disk_cap(cap);
    for x in 0..12 {
        for z in 0..12 {
            let p = ChunkPos::new(0, x * 3, 1, z * 3);
            cache.put(p, &gen.generate(p));
        }
        cache.sync().unwrap();
    }
    assert!(cache.stats.evicted > 0, "nothing was deleted");
    assert!(cache.disk_bytes() <= cap, "{} > {cap}", cache.disk_bytes());
    let on_disk: u64 = walk(&dir)
        .iter()
        .map(|p| fs::metadata(p).unwrap().len())
        .sum();
    assert!(on_disk <= cap, "files on disk {on_disk} > {cap}");
    assert_eq!(on_disk, cache.disk_bytes(), "size bookkeeping drifted");
    let _ = fs::remove_dir_all(&dir);
}

fn walk(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for e in fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            out.extend(walk(&p));
        } else if p.extension().is_some_and(|x| x == "gen") {
            out.push(p);
        }
    }
    out
}

/// True when `code` names `module` as a path segment (`module::`) or as `crate::module`.
fn refers_to(code: &str, module: &str) -> bool {
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    let bare = |i: usize| code[..i].chars().last().is_none_or(|c| !is_word(c));
    code.match_indices(&format!("{module}::"))
        .any(|(i, _)| bare(i))
        || code.match_indices("crate::").any(|(i, _)| {
            let rest = &code[i + 7..];
            let name: String = rest.chars().take_while(|c| is_word(*c)).collect();
            name == module
        })
}

#[test]
fn the_version_hash_covers_every_module_the_generator_uses() {
    // The modules `gen.rs` depends on, found by reading the source (test code excluded). Each must be in
    // SOURCES, or editing it would leave the cache serving chunks made by the old code.
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let listed: HashSet<&str> = SOURCES.iter().map(|(n, _)| *n).collect();
    for (name, _) in SOURCES {
        assert!(
            src.join(name).exists(),
            "{name} is listed in SOURCES but does not exist"
        );
    }
    let modules: Vec<String> = fs::read_dir(&src)
        .unwrap()
        .flatten()
        .filter_map(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            n.strip_suffix(".rs").map(str::to_string)
        })
        .collect();
    let mut todo = vec!["gen".to_string()];
    let mut seen: HashSet<String> = HashSet::new();
    while let Some(m) = todo.pop() {
        if !seen.insert(m.clone()) {
            continue;
        }
        let text = fs::read_to_string(src.join(format!("{m}.rs"))).unwrap();
        let code = text.split("#[cfg(test)]").next().unwrap();
        for other in &modules {
            if *other != m && refers_to(code, other) {
                todo.push(other.clone());
            }
        }
    }
    for m in &seen {
        assert!(
            listed.contains(format!("{m}.rs").as_str()),
            "{m}.rs decides the generated chunks but is missing from gencache::SOURCES"
        );
    }
    // The hash moves when a listed file changes: it is not a constant.
    assert_ne!(generator_version(), 0);
}
