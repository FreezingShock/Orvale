//! Times the prop work for glass panes against fences on a dense grid: the props each cell draws, and the time per
//! cell. A dev tool: no window, no GPU.
//! Usage: cargo run --release -p orvale_core --bin panebench
use std::time::Instant;
use terrane_core::block::BlockId;

fn main() {
    orvale_core::ground::mark_prop_blocks();
    let pane = orvale_core::blocks::REGISTRY
        .id_of(orvale_core::blocks::PANE)
        .expect("pane block");
    let fence = orvale_core::carpentry::fence_id(0);
    let cobble = orvale_core::blocks::REGISTRY.id_of("cobble").unwrap();
    const N: i32 = 18;
    let rounds = 400;

    // A full grid of panes (every neighbour is a pane), and a chequerboard of panes and cubes.
    for (label, cell) in [
        (
            "pane field (all panes)",
            Box::new(move |x: i32, z: i32| -> BlockId {
                if (0..N).contains(&x) && (0..N).contains(&z) {
                    pane
                } else {
                    cobble
                }
            }) as Box<dyn Fn(i32, i32) -> BlockId>,
        ),
        (
            "pane chequer (panes and cubes)",
            Box::new(move |x: i32, z: i32| -> BlockId {
                if !((0..N).contains(&x) && (0..N).contains(&z)) {
                    cobble
                } else if (x + z) % 2 == 0 {
                    pane
                } else {
                    cobble
                }
            }),
        ),
    ] {
        let (props, ns) = run(&*cell, N, rounds);
        println!(
            "{label}: {ns:.0} ns per cell, {:.1} props per cell",
            props as f64 / (rounds as f64 * (N * N) as f64)
        );
    }
    // The fence field, for the same grid, as the reference.
    let fence_cell = move |x: i32, z: i32| -> BlockId {
        if (0..N).contains(&x) && (0..N).contains(&z) {
            fence
        } else {
            cobble
        }
    };
    let (props, ns) = run(&fence_cell, N, rounds);
    println!(
        "fence field (all fences): {ns:.0} ns per cell, {:.1} props per cell",
        props as f64 / (rounds as f64 * (N * N) as f64)
    );
}

fn run(cell: &dyn Fn(i32, i32) -> BlockId, n: i32, rounds: i32) -> (usize, f64) {
    let mut props = 0usize;
    let t = Instant::now();
    for _ in 0..rounds {
        let mut out = Vec::new();
        for z in 0..n {
            for x in 0..n {
                let near = |dx: i32, dy: i32, dz: i32| {
                    if dy == 0 {
                        cell(x + dx, z + dz)
                    } else if dy == 1 {
                        cell(x + dx, z + dz)
                    } else {
                        cell(x + dx, z + dz)
                    }
                };
                let b = cell(x, z);
                if orvale_core::panes::is_pane(b) {
                    orvale_core::panes::props(b, x, 0, z, &near, &mut out);
                } else {
                    orvale_core::carpentry::post_prop(b, x, 0, z).map(|p| out.push(p));
                    orvale_core::carpentry::rail_props(b, x, 0, z, &near, &mut out);
                }
            }
        }
        props += out.len();
    }
    let ns = t.elapsed().as_secs_f64() * 1e9 / (rounds * n * n) as f64;
    (props, ns)
}
