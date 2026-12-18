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
                Zone::Path => [150, 130, 100],
                Zone::HearthRows => [120, 84, 56],
                Zone::OrchardTerrace => [70, 160, 90],
                Zone::Wildmeadow => [110, 100, 50],
                Zone::RareBeds => [150, 90, 170],
                Zone::Rock => [120, 120, 130],
                Zone::Pond => [90, 150, 210],
                Zone::Canal => [90, 150, 70],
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
            if orvale_core::garden_layout::cell(x, orvale_core::garden_layout::AQUEDUCT_Y, z)
                == Cell::Block("water")
            {
                rgb = [60, 200, 240];
            }
            let k = 0.6 + (c.top - 60) as f32 / 90.0;
            rgb = rgb.map(|v| ((v as f32) * k).min(255.0) as u8);
            px[(z + BORDER_HALF) as usize * n + (x + BORDER_HALF) as usize] = rgb;
        }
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
