//! Prop draw numbers, no GPU: `cargo run --release -p terrane_props --bin propbench`.
//! A synthetic field of grass-like tufts (generic voxels, no game content): 128 chunks of 8 blocks, 200 props each,
//! and the cost of a frame from three camera spots. Prints the library bytes in the old layout (six 16-byte vertices
//! a quad) and the new one (four 8-byte vertices and six u16 indices), and the frame cost with the far density
//! step off (as before) and on.
use terrane_core::fine::{Library, Lod, Prop, Voxel, LOD};
use terrane_props::Plan;

fn lcg(s: &mut u64) -> u64 {
    *s = s
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *s >> 33
}

/// A tuft: a few blades of different height on a 10 grid.
fn tuft(seed: u64) -> Vec<Voxel> {
    let mut s = seed;
    let mut out = Vec::new();
    for _ in 0..5 {
        let (x, z) = ((lcg(&mut s) % 8 + 1) as u8, (lcg(&mut s) % 8 + 1) as u8);
        let h = (lcg(&mut s) % 6 + 3) as u8;
        for y in 0..h {
            out.push(Voxel {
                x,
                y,
                z,
                rgb: [70 + y * 8, 120 + y * 6, 40],
            });
        }
    }
    out
}

fn main() {
    let mut lib = Library::new();
    let ids: Vec<u32> = (0..4).map(|k| lib.add(&tuft(k + 1), 10)).collect();

    let old_bytes: usize = (0..lib.mesh_count())
        .map(|m| lib.mesh(m).indices.len() / 6 * 6 * 16)
        .sum();
    let new_bytes: usize = (0..lib.mesh_count()).map(|m| lib.mesh(m).bytes()).sum();
    println!(
        "library: {} meshes, old layout {:.1} KiB, new layout {:.1} KiB ({:.0}% of old)",
        lib.mesh_count(),
        old_bytes as f64 / 1024.0,
        new_bytes as f64 / 1024.0,
        100.0 * new_bytes as f64 / old_bytes as f64
    );

    let mut plan = Plan::new(&lib);
    let mut s = 99u64;
    let mut key = 0;
    for cx in 0..16 {
        for cz in 0..8 {
            let (min, max) = (
                [cx as f32 * 8.0, 0.0, cz as f32 * 8.0],
                [cx as f32 * 8.0 + 8.0, 4.0, cz as f32 * 8.0 + 8.0],
            );
            let props: Vec<Prop> = (0..200)
                .map(|_| {
                    let px = min[0] as i32 + (lcg(&mut s) % 8) as i32;
                    let pz = min[2] as i32 + (lcg(&mut s) % 8) as i32;
                    Prop {
                        x: px,
                        y: 0,
                        z: pz,
                        prop: ids[(lcg(&mut s) % 4) as usize],
                    }
                })
                .collect();
            let lay = terrane_props::plan::layout(&props);
            plan.set_chunk([cx, 0, cz], min, max, &lay);
            key += 1;
        }
    }
    println!("chunks: {} (props: {})", plan.chunk_count(), key * 200);
    println!(
        "{:<16} {:<22} {:>6} {:>10} {:>10} {:>9}",
        "camera", "config", "draws", "instances", "vertices", "MiB"
    );
    let lod: Lod = LOD;
    for (name, cam) in [
        ("near (4,2,4)", [4.0f32, 2.0, 4.0]),
        ("mid (60,2,60)", [60.0, 2.0, 60.0]),
        ("far (120,2,30)", [120.0, 2.0, 30.0]),
    ] {
        // Before: the old layout with every far prop drawn (what main does). After: the new layout, with the
        // far density step off and on.
        let before = plan.cost(cam, lod, false);
        let after_off = before;
        let after_on = plan.cost(cam, lod, true);
        for (config, vertices, bytes, c) in [
            (
                "before (main)",
                before.legacy_vertices,
                before.legacy_bytes,
                before,
            ),
            (
                "after, density off",
                after_off.vertices,
                after_off.bytes,
                after_off,
            ),
            (
                "after, density on",
                after_on.vertices,
                after_on.bytes,
                after_on,
            ),
        ] {
            println!(
                "{:<16} {:<22} {:>6} {:>10} {:>10} {:>9.2}",
                name,
                config,
                c.draws,
                c.instances,
                vertices,
                bytes as f64 / (1024.0 * 1024.0)
            );
        }
    }
}
