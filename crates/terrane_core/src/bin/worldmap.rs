//! Prints what the world core does for a seed and writes a top-down map.
//! Usage: cargo run --release --bin worldmap -- <seed> <output folder>
use std::{io::Write, time::Instant};
use terrane_core::{
    block::{Block, COLORS},
    lod,
    region::RegionStore,
    terrain::{Biome, Terrain},
    world::World,
    ChunkPos, CS3, SEA,
};

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let seed: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(7);
    let out = std::path::PathBuf::from(args.get(2).cloned().unwrap_or_else(|| ".".into()));
    std::fs::create_dir_all(&out)?;
    let save_dir = out.join("save");
    let _ = std::fs::remove_dir_all(&save_dir);
    let mut world = World::new(seed, 96 << 20, Some(RegionStore::open(&save_dir)?));
    println!("seed {seed}\n\nLANDMARKS (each exists once)");
    for l in &world.plan.landmarks {
        println!(
            "  {:<11} at x {:>6}, z {:>6}   ground {:>3}   {:>5.0} blocks from spawn",
            format!("{:?}", l.kind),
            l.x,
            l.z,
            l.ground,
            ((l.x as f32).powi(2) + (l.z as f32).powi(2)).sqrt()
        );
    }

    // ---- top-down map: 1024 px square, 4 blocks per pixel, spawn in the centre ----
    const N: usize = 1024;
    const STEP: i32 = 4;
    let t = Instant::now();
    let terrain = Terrain::new(world.plan.clone());
    let mut px = vec![0u8; N * N * 3];
    let mut hs = vec![0i32; N * N];
    let mut counts = [0usize; 14];
    for j in 0..N {
        for i in 0..N {
            let (x, z) = (
                (i as i32 - N as i32 / 2) * STEP,
                (j as i32 - N as i32 / 2) * STEP,
            );
            let c = terrain.column(x, z, 0);
            hs[i + j * N] = c.height;
            counts[c.biome as usize] += 1;
            let mut rgb = COLORS[c.top as usize].map(|v| v as f32);
            if c.biome == Biome::Ocean {
                let d = ((SEA - c.height) as f32 / 30.0).min(1.0);
                rgb = [92.0 - 60.0 * d, 182.0 - 90.0 * d, 196.0 - 40.0 * d];
            } else if c.tree_density > 0.5 {
                let leaf = terrane_core::terrain::grass_color(c.biome);
                for k in 0..3 {
                    rgb[k] = rgb[k] * 0.35 + leaf[k] as f32 * 0.65;
                }
            } else if c.height - SEA > 70 && c.top == terrane_core::terrain::grass_for(c.biome) {
                rgb = COLORS[Block::Stone as usize].map(|v| v as f32);
            }
            for k in 0..3 {
                px[(i + j * N) * 3 + k] = rgb[k] as u8;
            }
        }
    }
    for j in 1..N {
        for i in 1..N {
            if hs[i + j * N] <= SEA {
                continue;
            }
            let shade =
                (1.0 + (hs[i + j * N] - hs[i - 1 + (j - 1) * N]) as f32 * 0.06).clamp(0.6, 1.35);
            for k in 0..3 {
                let p = &mut px[(i + j * N) * 3 + k];
                *p = (*p as f32 * shade).min(255.0) as u8;
            }
        }
    }
    for l in &world.plan.landmarks {
        let (ci, cj) = (l.x / STEP + N as i32 / 2, l.z / STEP + N as i32 / 2);
        for dj in -6i32..=6 {
            for di in -6i32..=6 {
                let (i, j) = (ci + di, cj + dj);
                if i < 0 || j < 0 || i >= N as i32 || j >= N as i32 {
                    continue;
                }
                let edge = di.abs() == 6 || dj.abs() == 6;
                let c: [u8; 3] = if edge {
                    [30, 34, 51]
                } else if l.x == 0 && l.z == 0 {
                    [247, 180, 90]
                } else {
                    [253, 252, 193]
                };
                px[(i as usize + j as usize * N) * 3..][..3].copy_from_slice(&c);
            }
        }
    }
    let mut f = std::fs::File::create(out.join("world_map.ppm"))?;
    write!(f, "P6\n{N} {N}\n255\n")?;
    f.write_all(&px)?;
    println!(
        "\nMAP  {}x{} blocks sampled in {:.2} s -> world_map.ppm",
        N as i32 * STEP,
        N as i32 * STEP,
        t.elapsed().as_secs_f32()
    );
    let names = [
        "Ocean",
        "Beach",
        "Meadow",
        "Forest",
        "PineForest",
        "Autumn",
        "Desert",
        "Snow",
        "Highland",
        "Marsh",
        "Steppe",
        "MapleSpruce",
        "Cherry",
        "OldGrowth",
    ];
    println!(
        "BIOMES  {}",
        names
            .iter()
            .zip(counts)
            .map(|(n, c)| format!("{n} {:.0}%", c as f32 * 100.0 / (N * N) as f32))
            .collect::<Vec<_>>()
            .join(", ")
    );

    // ---- stand at spawn and build everything in view ----
    let ground = world.plan.landmarks[0].ground as i32;
    let cam = (0, ground + 2, 0);
    let levels = 5;
    let view = lod::select(cam, 6, levels);
    println!(
        "\nVIEW FROM SPAWN  radius 6 chunks x {levels} levels = {} chunks, reaching {} blocks",
        view.len(),
        (7 * 32) << (levels - 1)
    );
    println!("  level  cell  chunks  generate     mesh    faces -> rectangles   packed voxels");
    for l in 0..levels {
        let ps: Vec<ChunkPos> = view.iter().copied().filter(|p| p.lod == l).collect();
        let t = Instant::now();
        for p in &ps {
            world.chunk(*p);
        }
        let gen_t = t.elapsed();
        let bytes: usize = ps.iter().map(|p| world.chunk(*p).bytes()).sum();
        let t = Instant::now();
        let (mut faces, mut quads) = (0u64, 0u64);
        for p in &ps {
            let m = world.mesh(*p);
            faces += m.faces as u64;
            quads += m.quads.len() as u64;
        }
        let mesh_t = t.elapsed();
        println!(
            "  {l:>5}  {:>4}  {:>6}  {:>6.0} ms  {:>5.0} ms  {:>8} -> {:<8}  {:>6} KB of {} MB raw",
            1 << l,
            ps.len(),
            gen_t.as_secs_f32() * 1e3,
            mesh_t.as_secs_f32() * 1e3,
            faces,
            quads,
            bytes / 1024,
            (ps.len() * CS3) >> 20
        );
    }
    println!(
        "  in memory: {} chunks, {:.1} MB (budget {} MB)",
        world.loaded(),
        world.memory() as f32 / 1048576.0,
        world.budget >> 20
    );

    // ---- walk 1,500 blocks toward the first landmark ----
    let target = world.plan.landmarks[1].clone();
    let before = world.stats.clone();
    let t = Instant::now();
    let steps = 30;
    for s in 1..=steps {
        let k = s as f32 / steps as f32
            * (1500.0 / ((target.x as f32).powi(2) + (target.z as f32).powi(2)).sqrt()).min(1.0);
        for p in lod::select(
            (
                (target.x as f32 * k) as i32,
                ground + 2,
                (target.z as f32 * k) as i32,
            ),
            6,
            levels,
        ) {
            world.chunk(p);
        }
    }
    println!("\nWALK toward {:?}, {steps} steps: {} new chunks generated, {} reused from memory, {} dropped, {:.0} ms total", target.kind, world.stats.generated - before.generated, world.stats.hits - before.hits, world.stats.evicted - before.evicted, t.elapsed().as_secs_f32() * 1e3);
    println!(
        "  in memory now: {} chunks, {:.1} MB",
        world.loaded(),
        world.memory() as f32 / 1048576.0
    );

    // ---- dig at spawn, save, reopen ----
    let mut dug = Vec::new();
    for y in -4i32..=4 {
        for z in -4i32..=4 {
            for x in -4i32..=4 {
                if x * x + y * y + z * z <= 17 {
                    dug.push([14 + x, ground + y, 6 + z]);
                }
            }
        }
    }
    // Something has to be solid first, or a save that kept nothing would pass.
    let solid = dug
        .iter()
        .filter(|c| world.get_block(c[0], c[1], c[2]) != 0)
        .count();
    for c in &dug {
        world.set_block(c[0], c[1], c[2], 0);
    }
    let written = world.flush()?;
    drop(world);
    let mut again = World::new(seed, 96 << 20, Some(RegionStore::open(&save_dir)?));
    let back = dug
        .iter()
        .filter(|c| again.get_block(c[0], c[1], c[2]) != 0)
        .count();
    let ok = solid > 0 && written > 0 && back == 0;
    println!(
        "\nEDIT  dug {} blocks ({solid} solid) at spawn. Save file: {written} bytes. Reopened world {}.",
        dug.len(),
        if ok {
            "still has the hole"
        } else {
            "LOST THE EDIT"
        }
    );
    if !ok {
        return Err(std::io::Error::other(format!(
            "the edit did not survive reopening: {back} dug blocks are back"
        )));
    }
    Ok(())
}
