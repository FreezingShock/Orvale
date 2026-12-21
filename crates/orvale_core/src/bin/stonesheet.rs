//! Dumps the painted faces of blocks and a wall run as text, for a mockup sheet (a dev tool: no window, no GPU).
//! Usage: cargo run --release -p orvale_core --bin stonesheet -- face <block>... | wall <wall block>
use terrane_core::art_paint::paint;

fn main() {
    orvale_core::ground::mark_prop_blocks();
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("face") => {
            for name in &args[1..] {
                let id = orvale_core::blocks::REGISTRY.id_of(name).expect("block");
                let art = orvale_core::block_art::art(id);
                for (label, face) in [("top", 2u8), ("x", 0), ("z", 4)] {
                    print!("{name} {label}");
                    for v in 0..16u32 {
                        for u in 0..16u32 {
                            let t = paint(&art, face, u, 15 - v);
                            let c = t.rgb.map(|c| (c.clamp(0.0, 1.0) * 255.0) as u8);
                            print!(" {:02x}{:02x}{:02x}", c[0], c[1], c[2]);
                        }
                    }
                    println!();
                }
            }
        }
        Some("wall") => {
            let id = orvale_core::blocks::REGISTRY.id_of(&args[1]).expect("wall");
            let i = orvale_core::carpentry::fence_index(id).expect("a wall");
            // A run: end post + arm east, two straight cells, a corner turning south, then two straight cells south.
            let cells: [(i32, i32, &[usize]); 6] = [
                (0, 0, &[0, 1]),
                (1, 0, &[1, 2]),
                (2, 0, &[1, 2]),
                (3, 0, &[0, 2, 3]),
                (3, 1, &[3, 4]),
                (3, 2, &[0, 4]),
            ];
            for (cx, cz, pieces) in cells {
                for &p in pieces {
                    for v in orvale_core::carpentry::piece_voxels(i, p) {
                        println!(
                            "{} {} {} {:02x}{:02x}{:02x}",
                            v.x as i32 + cx * 16,
                            v.y,
                            v.z as i32 + cz * 16,
                            v.rgb[0],
                            v.rgb[1],
                            v.rgb[2]
                        );
                    }
                }
            }
        }
        _ => eprintln!("usage: stonesheet face <block>... | wall <wall block>"),
    }
}
