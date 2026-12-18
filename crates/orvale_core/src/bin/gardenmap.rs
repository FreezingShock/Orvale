//! Writes a top-down picture of the Garden's fixed layout as a PPM: `gardenmap [out.ppm]` (2 pixels per block).
use orvale_core::garden_layout::{column, Cell, Zone, BORDER_HALF};
use std::io::Write;

/// `gardenmap --elev cx cz out.ppm`: a view from the south of the 41 x 41 blocks around (cx, cz), 8 pixels a block.
fn elevation(cx: i32, cz: i32, out: &str) {
    use orvale_core::garden_layout::cell;
    let has = |n: &str| orvale_core::blocks::REGISTRY.id_of(n).is_some();
    let y0 = orvale_core::garden_layout::column(cx, cz).map_or(64, |c| c.top);
    let (w, h, k) = (41usize, 30usize, 8usize);
    let mut img = vec![[150u8, 190, 235]; w * h * k * k];
    for gy in 0..h {
        for gx in 0..w {
            let (x, y) = (cx + gx as i32 - 20, y0 + (h as i32 - 1 - gy as i32) - 2);
            for z in (cz - 20..=cz + 20).rev() {
                if let Some(n) = cell(x, y, z).name(&has) {
                    let hh = n
                        .bytes()
                        .fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
                    let rgb = [
                        (hh & 255) as u8 / 2 + 90,
                        ((hh >> 8) & 255) as u8 / 2 + 90,
                        ((hh >> 16) & 255) as u8 / 2 + 90,
                    ];
                    for dy in 0..k {
                        for dx in 0..k {
                            img[(gy * k + dy) * w * k + gx * k + dx] = rgb;
                        }
                    }
                    break;
                }
            }
        }
    }
    let mut f = std::fs::File::create(out).expect("create");
    write!(f, "P6\n{} {}\n255\n", w * k, h * k).unwrap();
    f.write_all(&img.concat()).unwrap();
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).map(String::as_str) == Some("--trees") {
        println!("{:?}", orvale_core::garden_layout::tree_positions());
        return;
    }
    if a.get(1).map(String::as_str) == Some("--elev") {
        return elevation(a[2].parse().unwrap(), a[3].parse().unwrap(), &a[4]);
    }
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
                Zone::Path => [150, 130, 100],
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
                Zone::Pond => [90, 150, 210],
                Zone::Canal => [90, 150, 70],
                Zone::Building => [190, 90, 60],
                Zone::Fallow => [200, 180, 80],
                Zone::Wilds => [60, 130, 60],
                Zone::Foothill => [120, 140, 90],
                Zone::Void => [0, 0, 0],
            };
            if c.zone == Zone::Path && matches!(c.surface, Cell::Hook(_)) {
                rgb = [90, 160, 80];
            }
            match c.above {
                Cell::Crop(..) => rgb = [230, 200, 70],
                Cell::Hook(_) | Cell::Block(_) => rgb = rgb.map(|v| v.saturating_sub(35)),
                Cell::Air => {}
            }
            if matches!(c.surface, Cell::Hook(h) if h.want == "irrigation_channel") {
                rgb = [60, 140, 190];
            }
            if orvale_core::garden_layout::cell(x, orvale_core::garden_layout::AQUEDUCT_Y, z)
                == Cell::Block("water")
            {
                rgb = [60, 200, 240];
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
