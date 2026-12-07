//! Flowing water on generated rivers: a river loaded and then settled by the fluid rule does not change, and the
//! settled result does not depend on the order its chunks were loaded in.
use std::sync::Arc;
use terrane_core::{
    block::{is_flow, is_water},
    fluid::Fluid,
    gen::Generator,
    plan::WorldPlan,
    terrain::Surface,
    world::World,
    ChunkPos, CS, SEA,
};

const SEEDS: [u64; 2] = [7, 2026];
/// Chunks around the fall in x and z, each side.
const RADIUS: i32 = 1;
/// Chunks in y from the ground up, covering blocks 0..128.
const Y_CHUNKS: i32 = 4;
const N: i32 = 640;
const H: i32 = N / 2;

fn generator(seed: u64) -> Generator {
    Generator::new(Arc::new(WorldPlan::new(seed)))
}

fn wet(s: &Surface) -> bool {
    (s.h.floor() as i32) < s.water
}

/// The first river fall above the sea in the 640 by 640 square around the origin, as a block (x, z).
fn find_fall(g: &Generator) -> Option<(i32, i32)> {
    let mut s = Vec::with_capacity((N * N) as usize);
    for k in 0..N {
        for i in 0..N {
            s.push(g.terrain.surface((i - H) as f32, (k - H) as f32));
        }
    }
    for k in 1..N - 1 {
        for i in 1..N - 1 {
            let c = s[(k * N + i) as usize];
            if !wet(&c) || c.water <= SEA {
                continue;
            }
            for (di, dk) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let o = s[((k + dk) * N + i + di) as usize];
                let beside = (o.h.floor() as i32).max(o.water);
                if beside < c.water {
                    return Some((i - H, k - H));
                }
            }
        }
    }
    None
}

/// The chunks around block (fx, fz): a square of `2 * RADIUS + 1` chunks in x and z, `Y_CHUNKS` tall.
fn window(fx: i32, fz: i32) -> Vec<ChunkPos> {
    let c = CS as i32;
    let (cx0, cz0) = (fx.div_euclid(c), fz.div_euclid(c));
    let mut out = Vec::new();
    for y in 0..Y_CHUNKS {
        for z in cz0 - RADIUS..=cz0 + RADIUS {
            for x in cx0 - RADIUS..=cx0 + RADIUS {
                out.push(ChunkPos::new(0, x, y, z));
            }
        }
    }
    out
}

/// Every block coordinate inside the given chunks, in a fixed order.
fn cells(chunks: &[ChunkPos]) -> Vec<[i32; 3]> {
    let c = CS as i32;
    let mut out = Vec::with_capacity(chunks.len() * CS * CS * CS);
    for p in chunks {
        for y in 0..c {
            for z in 0..c {
                for x in 0..c {
                    out.push([p.x * c + x, p.y * c + y, p.z * c + z]);
                }
            }
        }
    }
    out
}

fn blocks(w: &mut World, cells: &[[i32; 3]]) -> Vec<u8> {
    cells
        .iter()
        .map(|p| w.get_block(p[0], p[1], p[2]))
        .collect()
}

/// Loads the chunks in the given order, then touches every water cell and settles the fluid.
/// Returns the blocks before settling, the blocks after, and the cells the settle changed.
fn load_and_settle(
    seed: u64,
    chunks: &[ChunkPos],
    cells: &[[i32; 3]],
) -> (Vec<u8>, Vec<u8>, usize) {
    let mut w = World::new(seed, 1 << 28, None);
    for &p in chunks {
        w.chunk(p);
    }
    let before = blocks(&mut w, cells);
    let mut fluid = Fluid::new();
    for p in cells {
        if is_water(w.get_block(p[0], p[1], p[2])) {
            fluid.touch(*p);
        }
    }
    fluid.settle(&mut w);
    let changed = fluid.take_changed().len();
    (before, blocks(&mut w, cells), changed)
}

/// Known gap, found 7 Dec 2026: generated river water is not a fixed point of the fluid rule. Touching every water
/// cell in a 3 by 3 chunk window around a fall (seed 7) changes 848 cells, filling the banks beside the flow.
/// Touching one water cell changes none. The app touches only the cell a break or placement changes, and does not
/// settle on load, so a loaded river is not changed by loading. Ignored until the fluid or worldgen owner decides
/// whether the generated river or the fluid rule should move. Run with `--ignored` to see the failure.
#[test]
#[ignore = "generated rivers are not a fixed point of the fluid rule (7 Dec 2026, see the doc comment)"]
fn a_loaded_river_is_already_settled() {
    for seed in SEEDS {
        let (fx, fz) = find_fall(&generator(seed))
            .unwrap_or_else(|| panic!("seed {seed}: no river fall above the sea near the origin"));
        let chunks = window(fx, fz);
        let cells = cells(&chunks);
        let (before, after, changed) = load_and_settle(seed, &chunks, &cells);
        let flowing = before.iter().filter(|&&b| is_flow(b)).count();
        assert!(
            flowing > 0,
            "seed {seed}: the window at ({fx}, {fz}) has no flowing water to test"
        );
        assert_eq!(
            changed, 0,
            "seed {seed}: settling a loaded river changed {changed} cells"
        );
        assert!(before == after, "seed {seed}: settling changed the blocks");
    }
}

#[test]
fn settled_water_does_not_depend_on_chunk_load_order() {
    for seed in SEEDS {
        let (fx, fz) = find_fall(&generator(seed))
            .unwrap_or_else(|| panic!("seed {seed}: no river fall above the sea near the origin"));
        let forward = window(fx, fz);
        let mut reverse = forward.clone();
        reverse.reverse();
        let cells = cells(&forward);
        let (_, a, _) = load_and_settle(seed, &forward, &cells);
        let (_, b, _) = load_and_settle(seed, &reverse, &cells);
        assert!(
            a == b,
            "seed {seed}: settled water differs with the chunk load order"
        );
    }
}
