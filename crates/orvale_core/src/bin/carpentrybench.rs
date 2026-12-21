//! Times the block-state paths of the carpentry set, the work a chunk's mesher does for fences, lanterns and slabs:
//! the fence props of a dense grid (post and rails, with diagonals), the placed-prop scan of a chunk with no state
//! blocks in it, and the slab lookups. A dev tool: no window, no GPU.
//! Usage: cargo run --release -p orvale_core --bin carpentrybench
use std::time::Instant;
use terrane_core::block::BlockId;
use terrane_core::{chunk::Chunk, CS};

fn main() {
    orvale_core::ground::mark_prop_blocks();
    let fence = orvale_core::carpentry::fence_id(0);
    let fence2 = orvale_core::carpentry::fence_id(1);
    let cobble = orvale_core::blocks::REGISTRY.id_of("cobble").unwrap();
    let slab = orvale_core::blocks::REGISTRY.id_of("plank_slab").unwrap();
    let lantern = orvale_core::models::lantern_id(terrane_core::model::Attach::Ceiling);

    // 1. A dense fence field: a chequerboard of two woods, so every post has diagonal neighbours and rails.
    const N: i32 = 18;
    let cell = |x: i32, z: i32| -> BlockId {
        if (0..N).contains(&x) && (0..N).contains(&z) {
            if (x + z) % 2 == 0 {
                fence
            } else {
                fence2
            }
        } else {
            cobble
        }
    };
    let rounds = 400;
    let mut props = 0usize;
    let t = Instant::now();
    for _ in 0..rounds {
        let mut out = Vec::new();
        for z in 0..N {
            for x in 0..N {
                let near = |dx: i32, _dy: i32, dz: i32| cell(x + dx, z + dz);
                if let Some(p) = orvale_core::carpentry::post_prop(cell(x, z), x, 0, z, &near) {
                    out.push(p);
                }
                orvale_core::carpentry::rail_props(cell(x, z), x, 0, z, &near, &mut out);
            }
        }
        props += out.len();
    }
    let ns = t.elapsed().as_secs_f64() * 1e9 / (rounds * N * N) as f64;
    println!(
        "fence cell (post + rails): {ns:.0} ns, {} props per field",
        props / rounds as usize
    );

    // 2. The scan a chunk with nothing marked in it still pays.
    let chunk = Chunk::uniform(cobble);
    let mut mixed = Chunk::uniform(cobble);
    mixed.set(5, orvale_core::blocks::REGISTRY.id_of("stone").unwrap());
    let marks = terrane_core::block::prop_block_marks();
    for (name, c) in [("uniform chunk", &chunk), ("mixed chunk", &mixed)] {
        let reps = 400;
        let mut hit = 0usize;
        let t = Instant::now();
        for _ in 0..reps {
            for i in 0..CS * CS * CS {
                let b = c.get(i);
                if marks[(b >> 6) as usize] & (1 << (b & 63)) != 0 {
                    hit += 1;
                }
            }
        }
        let us = t.elapsed().as_secs_f64() * 1e6 / reps as f64;
        println!("prop scan, {name} (every cell): {us:.1} us ({hit})");
        let t = Instant::now();
        let mut skipped = 0usize;
        for _ in 0..reps * 100 {
            if !c
                .palette
                .iter()
                .any(|&b| marks[(b >> 6) as usize] & (1 << (b & 63)) != 0)
            {
                skipped += 1;
            }
        }
        let us = t.elapsed().as_secs_f64() * 1e6 / (reps * 100) as f64;
        println!("prop scan, {name} (palette check): {us:.3} us ({skipped})");
    }

    // 3. The lookups placement and collision make per block.
    let ids = [slab, lantern, fence, cobble];
    let reps = 2_000_000;
    let t = Instant::now();
    let mut acc = 0usize;
    for i in 0..reps {
        let id = ids[i % 4];
        acc += orvale_core::carpentry::slab_of(id).is_some() as usize
            + orvale_core::carpentry::is_fence(id) as usize
            + orvale_core::models::sprite_of(id).is_some() as usize
            + orvale_core::carpentry::is_joinable_cube(id) as usize;
    }
    let ns = t.elapsed().as_secs_f64() * 1e9 / reps as f64;
    println!("slab_of + is_fence + sprite_of + joinable: {ns:.0} ns per block ({acc})");
}
