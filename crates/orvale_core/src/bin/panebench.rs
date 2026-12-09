//! Times chunk meshing with glass panes: a full chunk of panes in a lattice (every cell has a neighbour on each side,
//! so arms and stacks both occur), against a plain stone chunk as the baseline. Reports the mesh time per chunk and
//! the translucent faces it makes. A dev tool: no window, no GPU.
//! Usage: cargo run --release -p orvale_core --bin panebench
use std::time::Instant;
use terrane_core::block::BlockId;
use terrane_core::mesh::{mesh_padded, pidx, P};

fn main() {
    orvale_core::ground::mark_prop_blocks();
    orvale_core::panes::register_shapes();
    let pane = orvale_core::blocks::REGISTRY
        .id_of(orvale_core::blocks::PANE)
        .expect("pane block");
    let stone = orvale_core::blocks::REGISTRY.id_of("stone").expect("stone");
    let rounds = 20;
    // Padded chunk: a lattice of panes every second cell in x and z, full height.
    let lattice = |f: &dyn Fn(usize, usize, usize) -> BlockId| -> Vec<BlockId> {
        let mut v = vec![0 as BlockId; P * P * P];
        for y in 1..=32 {
            for z in 1..=32 {
                for x in 1..=32 {
                    v[pidx(x, y, z)] = f(x, y, z);
                }
            }
        }
        v
    };
    let panes = lattice(&|x, _, z| if x % 2 == 0 && z % 2 == 0 { pane } else { 0 });
    let plain = lattice(&|_, y, _| if y <= 16 { stone } else { 0 });
    for (label, p) in [
        ("plain stone chunk", &plain),
        ("pane lattice chunk", &panes),
    ] {
        let t = Instant::now();
        let mut faces = 0usize;
        for _ in 0..rounds {
            let m = mesh_padded(p);
            faces = m.shaped_glass.len() + m.quads.len();
        }
        let ms = t.elapsed().as_secs_f64() * 1e3 / rounds as f64;
        println!("{label}: {ms:.2} ms per chunk mesh, {faces} faces");
    }
}
