//! Draws the four huge old-oak variants from the Garden generator's own output, side view with depth shading.
//! A dev tool: no window, no GPU. Usage: cargo run --release -p orvale_core --bin oaksheet -- [height] [out.png]
use orvale_core::garden_layout::old_oak::{cell, variant_of, ABOVE, REACH};
use orvale_core::garden_layout::Cell;

fn color(n: &str) -> [f32; 3] {
    match n {
        "trunk" => [112.0, 78.0, 52.0],
        "moss_block" => [96.0, 140.0, 72.0],
        "light_leaf" => [150.0, 190.0, 86.0],
        _ => [84.0, 140.0, 62.0],
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let h: i32 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(24);
    let out = args.get(2).cloned().unwrap_or("oaks.png".into());
    // One seed per variant.
    let mut seeds = [None; 4];
    let mut s = 1u64;
    while seeds.iter().any(Option::is_none) {
        let v = variant_of(s) as usize;
        seeds[v].get_or_insert(s);
        s += 1;
    }
    let (px, w1, hh) = (7usize, (REACH * 2 + 1) as usize, (h + ABOVE + 2) as usize);
    let (w, hpx) = (w1 * px * 4, hh * px);
    let mut img = vec![[190.0f32, 205.0, 235.0]; w * hpx];
    for (i, seed) in seeds.iter().enumerate() {
        let seed = seed.unwrap();
        for dy in 0..hh as i32 {
            for dx in -REACH..=REACH {
                let mut pick = None;
                for dz in -REACH..=REACH {
                    if let Some(Cell::Block(n)) = cell(seed, h, dx, dy.max(1), dz) {
                        pick = Some((n, dz));
                        break;
                    }
                }
                let ground = dy == 0;
                let c = if ground {
                    [70.0, 100.0, 60.0]
                } else if let Some((n, dz)) = pick {
                    let k = 1.0 - (dz + REACH) as f32 / (REACH * 2) as f32 * 0.45;
                    let c = color(n);
                    [c[0] * k, c[1] * k, c[2] * k]
                } else {
                    continue;
                };
                for py in 0..px {
                    for pxx in 0..px {
                        let x = i * w1 * px + (dx + REACH) as usize * px + pxx;
                        let y = hpx - 1 - (dy as usize * px + py);
                        img[y * w + x] = c;
                    }
                }
            }
        }
    }
    let rgb: Vec<u8> = img
        .iter()
        .flat_map(|c| c.map(|v| v.clamp(0.0, 255.0) as u8))
        .collect();
    terrane_core::png::write_rgb(std::path::Path::new(&out), w, hpx, &rgb).unwrap();
    println!("wrote {out}: Spreader, Weeper, Twin, Gnarled (seeds {seeds:?})");
}
