//! Writes a top-down picture of the Garden's fixed layout as a PPM: `gardenmap [out.ppm]` (2 pixels per block).
use orvale_core::garden_layout::{column, Cell, Zone, BORDER_HALF};
use std::io::Write;

fn main() {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "garden_map.ppm".into());
    let n = (BORDER_HALF * 2 + 1) as usize;
    let mut px = vec![[20u8, 18, 36]; n * n];
    for z in -BORDER_HALF..=BORDER_HALF {
        for x in -BORDER_HALF..=BORDER_HALF {
            let Some(c) = column(x, z) else { continue };
            let mut rgb: [u8; 3] = match c.zone {
                Zone::Plaza => [200, 190, 170],
                Zone::Avenue => [160, 150, 140],
                Zone::Path => [90, 150, 70],
                Zone::HearthRows => [120, 84, 56],
                Zone::OrchardTerrace => [70, 160, 90],
                Zone::Wildmeadow => [110, 100, 50],
                Zone::RareBeds => [150, 90, 170],
                Zone::Rock => match c.surface {
                    Cell::Block("snow") => [245, 248, 255],
                    Cell::Block("grass") => [80, 140, 70],
                    Cell::Block("gravel") => [150, 145, 140],
                    Cell::Block("dark_stone") => [80, 80, 95],
                    _ => [125, 125, 135],
                },
                Zone::Void => [0, 0, 0],
            };
            match c.above {
                Cell::Crop(..) => rgb = [230, 200, 70],
                Cell::Hook(_) | Cell::Block(_) => rgb = rgb.map(|v| v.saturating_sub(35)),
                Cell::Air => {}
            }
            if matches!(c.surface, Cell::Hook(h) if h.want == "irrigation_channel") {
                rgb = [60, 140, 190];
            }
            // Hillshade from the north-west so ridges and spurs read.
            let h = |dx: i32, dz: i32| column(x + dx, z + dz).map_or(c.top, |o| o.top);
            let shade = ((h(-1, -1) - h(1, 1)) as f32 * 0.05).clamp(-0.35, 0.35);
            let k = 0.6 + (c.top - 60) as f32 / 140.0 + shade;
            rgb = rgb.map(|v| ((v as f32) * k).min(255.0) as u8);
            px[(z + BORDER_HALF) as usize * n + (x + BORDER_HALF) as usize] = rgb;
        }
    }
    if let Some(side) = std::env::args().nth(2) {
        // Side elevation from the south (max top over z per x), painted by surface, 2 px per block.
        let (w, hh) = (n, 100usize);
        let mut img = vec![[150u8, 190, 235]; w * hh];
        for x in -BORDER_HALF..=BORDER_HALF {
            for z in -BORDER_HALF..=BORDER_HALF {
                let Some(c) = column(x, z) else { continue };
                let rgb = px[(z + BORDER_HALF) as usize * n + (x + BORDER_HALF) as usize];
                let y = ((c.top - 55).clamp(0, 99)) as usize;
                let row = hh - 1 - y;
                let col = (x + BORDER_HALF) as usize;
                // Nearer (larger z) columns paint over farther ones at the same height.
                for r in row..hh.min(row + 1 + 0) {
                    img[r * w + col] = rgb;
                }
                for r in row..hh {
                    if img[r * w + col] == [150, 190, 235] {
                        img[r * w + col] = rgb.map(|v| v / 2);
                    }
                }
            }
        }
        let mut g = std::fs::File::create(side).expect("create");
        write!(g, "P6\n{} {}\n255\n", w, hh).unwrap();
        g.write_all(&img.concat()).unwrap();
    }
    let mut f = std::fs::File::create(out).expect("create");
    write!(f, "P6\n{} {}\n255\n", n * 2, n * 2).unwrap();
    let mut buf = Vec::with_capacity(n * n * 12);
    for row in 0..n * 2 {
        for col in 0..n * 2 {
            buf.extend_from_slice(&px[(row / 2) * n + col / 2]);
        }
    }
    f.write_all(&buf).unwrap();
}
