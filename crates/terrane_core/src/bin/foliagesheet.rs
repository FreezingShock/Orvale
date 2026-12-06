//! Offline pictures of the foliage, from the same generator the game uses. No window, no input.
//! `cargo run --release -p terrane_core --bin foliagesheet -- [seed] [out_dir]`
//! Writes `sprites.png` (every plant and variant, front view, 14 px per voxel) and `meadow.png`
//! (a top-down patch of ground, one pixel block per column, plants in their top-voxel color).
use std::{fs, path::PathBuf, sync::Arc};
use terrane_core::png;
use terrane_core::{
    block::COLORS,
    foliage::{dominant, spot, sprite, tint, variants, Spot, Voxel, PLANTS, SUB},
    plan::WorldPlan,
    terrain::Terrain,
};

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let seed: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(7);
    let out = PathBuf::from(
        args.get(2)
            .cloned()
            .unwrap_or_else(|| "foliagesheet".into()),
    );
    fs::create_dir_all(&out)?;

    // ---- every plant and variant, front view ----
    let vox = 14usize;
    let cell = SUB * vox + 16;
    let cols = 3usize;
    let (w, h) = (cell * cols, cell * PLANTS.len());
    let mut img = vec![[34u8, 38, 52]; w * h];
    for (row, &plant) in PLANTS.iter().enumerate() {
        for variant in 0..variants(plant) {
            let tile_x = variant as usize * cell + 8;
            let tile_y = row * cell + 8;
            let voxels = sprite(
                Spot { plant, variant },
                tint(terrane_core::terrain::Biome::Meadow),
            );
            // Draw far voxels first, so near ones (large z) cover them.
            let mut sorted: Vec<Voxel> = voxels;
            sorted.sort_by_key(|v| v.z);
            for v in sorted {
                for py in 0..vox {
                    for px in 0..vox {
                        let x = tile_x + v.x as usize * vox + px;
                        let y = tile_y + (SUB - 1 - v.y as usize) * vox + py;
                        img[x + y * w] = v.rgb;
                    }
                }
            }
        }
    }
    png::write_rgb(&out.join("sprites.png"), w, h, &flatten(&img))?;

    // ---- a meadow patch, top-down, from the generator ----
    let t = Terrain {
        plan: Arc::new(WorldPlan::new(seed)),
    };
    let plan = t.plan.clone();
    let (pw, ph, px) = (160usize, 160usize, 4usize);
    // Start at the first grass-rich area near spawn: scan a few windows and keep the one with most plants.
    let mut best = (0i32, 0i32, 0usize);
    for oz in (-300..300).step_by(160) {
        for ox in (-300..300).step_by(160) {
            let mut n = 0;
            for z in (oz..oz + pw as i32).step_by(4) {
                for x in (ox..ox + ph as i32).step_by(4) {
                    if spot(seed, &plan, x, z, &t.column(x, z, 0)).is_some() {
                        n += 1;
                    }
                }
            }
            if n > best.2 {
                best = (ox, oz, n);
            }
        }
    }
    let (ox, oz) = (best.0, best.1);
    let mut map = vec![[0u8; 3]; pw * ph];
    let mut plants = [0usize; 5];
    for j in 0..ph {
        for i in 0..pw {
            let (x, z) = (ox + i as i32, oz + j as i32);
            let c = t.column(x, z, 0);
            let mut col = COLORS[c.top as usize];
            if let Some(s) = spot(seed, &plan, x, z, &c) {
                plants[PLANTS.iter().position(|&p| p == s.plant).unwrap()] += 1;
                col = dominant(&sprite(s, tint(c.biome)));
            }
            map[i + j * pw] = col;
        }
    }
    let (mw, mh) = (pw * px, ph * px);
    let mut mimg = vec![[0u8; 3]; mw * mh];
    for j in 0..mh {
        for i in 0..mw {
            mimg[i + j * mw] = map[i / px + (j / px) * pw];
        }
    }
    png::write_rgb(&out.join("meadow.png"), mw, mh, &flatten(&mimg))?;
    let names = ["TallGrass", "ShortGrass", "Fern", "Daisy", "Poppy"];
    let mut report = format!("seed {seed}, window origin ({ox}, {oz}), {pw}x{ph} columns\n");
    for (n, c) in names.iter().zip(plants) {
        report += &format!("{n}: {c}\n");
    }
    fs::write(out.join("counts.txt"), report)?;
    println!("wrote {}", out.display());
    Ok(())
}

fn flatten(px: &[[u8; 3]]) -> Vec<u8> {
    px.iter().flat_map(|p| p.iter().copied()).collect()
}
