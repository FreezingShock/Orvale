//! Times a stair field against a fence field, per cell: the work the mesher's prop layer does for each placed block
//! (the sprite id for a stair from its neighbours, or the fence's post and rails). A dev tool: no window, no GPU.
//! Usage: cargo run --release -p orvale_core --bin stairbench
use std::time::Instant;

fn main() {
    orvale_core::ground::mark_prop_blocks();
    let stair = orvale_core::stairs::stair_id(
        0,
        orvale_core::stairs::Stair {
            facing: terrane_core::model::Dir::South,
            half: orvale_core::stairs::Half::Bottom,
        },
    );
    let fence = orvale_core::carpentry::fence_id(0);
    const N: i32 = 32; // a chunk's width
    let rounds = 200;
    // A checkerboard of stairs of two facings (so every cell has neighbours that change its shape), and the same
    // footprint of a fence chequerboard for comparison.
    let stair_cell = |x: i32, z: i32| -> u16 {
        if (x + z) % 2 == 0 {
            stair
        } else {
            orvale_core::stairs::stair_id(
                0,
                orvale_core::stairs::Stair {
                    facing: terrane_core::model::Dir::East,
                    half: orvale_core::stairs::Half::Bottom,
                },
            )
        }
    };
    let fence_cell = |x: i32, z: i32| -> u16 {
        if (x + z) % 2 == 0 {
            fence
        } else {
            0
        }
    };
    let mut sink = 0usize;
    let t = Instant::now();
    for _ in 0..rounds {
        for z in 0..N {
            for x in 0..N {
                let near = |dx: i32, _dy: i32, dz: i32| stair_cell(x + dx, z + dz);
                if orvale_core::stairs::prop(stair_cell(x, z), x, 0, z, &near).is_some() {
                    sink += 1;
                }
            }
        }
    }
    let stair_ns = t.elapsed().as_nanos() as f64 / (rounds as f64 * (N * N) as f64);
    let t = Instant::now();
    for _ in 0..rounds {
        for z in 0..N {
            for x in 0..N {
                let near = |dx: i32, _dy: i32, dz: i32| fence_cell(x + dx, z + dz);
                if let Some(p) = orvale_core::carpentry::post_prop(fence_cell(x, z), x, 0, z) {
                    sink += p.x as usize & 1;
                }
                let mut out = Vec::new();
                orvale_core::carpentry::rail_props(fence_cell(x, z), x, 0, z, &near, &mut out);
                sink += out.len();
            }
        }
    }
    let fence_ns = t.elapsed().as_nanos() as f64 / (rounds as f64 * (N * N) as f64);
    println!("cells {} per round, {} rounds (sink {sink})", N * N, rounds);
    println!("stair cell: {stair_ns:.0} ns (sprite id from neighbours)");
    println!("fence cell: {fence_ns:.0} ns (post and rails, same footprint)");
}
