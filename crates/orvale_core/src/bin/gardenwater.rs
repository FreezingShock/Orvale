//! Top-down picture of the Garden's water on its layout: `gardenwater out.ppm [cx cz half scale]`.
//! Default is the whole island at 2 px per block; give a centre, half-size and scale for a close crop.
use orvale_core::garden_layout::{self as gl, Cell};
use orvale_core::garden_water as gw;

fn colour(name: &str) -> [f32; 3] {
    match name {
        "water" => [52.0, 120.0, 190.0],
        "sand" => [222.0, 204.0, 150.0],
        "gravel" => [150.0, 140.0, 128.0],
        "clay" => [160.0, 130.0, 120.0],
        "plank" | "plank_fence" => [150.0, 100.0, 60.0],
        "stone_brick" => [150.0, 150.0, 156.0],
        "mossy_stone_brick" => [110, 140, 100].map(|v| v as f32),
        "tall_grass" | "fern" => [60.0, 130.0, 60.0],
        "flower_blue" => [90.0, 110.0, 230.0],
        "lantern" => [255.0, 210.0, 100.0],
        "stone" | "cobble" => [120.0, 120.0, 130.0],
        "dark_stone" => [90.0, 90.0, 102.0],
        _ => [96.0, 160.0, 76.0],
    }
}

fn top(x: i32, z: i32) -> Option<(i32, [f32; 3])> {
    let c = gl::column(x, z)?;
    let touched = gw::footprint(x, z).is_some();
    let hi = if touched { c.top + 14 } else { c.top + 1 };
    for y in (c.top - 30..=hi + 12).rev() {
        let cell = gw::cell(x, y, z);
        let name = match cell {
            Cell::Air => continue,
            other => other.name(&|_| false)?,
        };
        if !touched {
            let zc: [f32; 3] = match c.zone {
                gl::Zone::HearthRows => [120.0, 84.0, 56.0],
                gl::Zone::OrchardTerrace => [70.0, 160.0, 90.0],
                gl::Zone::Wildmeadow => [110.0, 100.0, 50.0],
                gl::Zone::RareBeds => [150.0, 90.0, 170.0],
                gl::Zone::Plaza | gl::Zone::Avenue => [190.0, 180.0, 160.0],
                gl::Zone::Rock => [120.0, 120.0, 130.0],
                _ => [90.0, 150.0, 70.0],
            };
            return Some((y, zc));
        }
        return Some((y, colour(name)));
    }
    None
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let out = a
        .get(1)
        .cloned()
        .unwrap_or_else(|| "garden_water.ppm".into());
    let num = |i: usize, d: i32| a.get(i).and_then(|s| s.parse().ok()).unwrap_or(d);
    let (cx, cz, half, sc) = (num(2, 0), num(3, 0), num(4, gl::BORDER_HALF), num(5, 2));
    let n = (half * 2 + 1) as usize;
    let mut px = vec![[20f32, 18.0, 36.0]; n * n];
    let mut hgt = vec![i32::MIN; n * n];
    for z in 0..n as i32 {
        for x in 0..n as i32 {
            if let Some((y, c)) = top(cx - half + x, cz - half + z) {
                px[z as usize * n + x as usize] = c;
                hgt[z as usize * n + x as usize] = y;
            }
        }
    }
    for z in 1..n - 1 {
        for x in 1..n - 1 {
            let h = hgt[z * n + x];
            if h == i32::MIN {
                continue;
            }
            let (w, nn) = (hgt[z * n + x - 1], hgt[(z - 1) * n + x]);
            let sh = if w == i32::MIN || nn == i32::MIN {
                0
            } else {
                (h - w) + (h - nn)
            };
            let k = (0.78 + 0.07 * sh as f32 + (h - 60) as f32 / 140.0).clamp(0.45, 1.3);
            for c in px[z * n + x].iter_mut() {
                *c = (*c * k).min(255.0);
            }
        }
    }
    let s = sc as usize;
    let mut buf = Vec::with_capacity(n * n * s * s * 3);
    for row in 0..n * s {
        for col in 0..n * s {
            buf.extend(px[(row / s) * n + col / s].map(|v| v as u8));
        }
    }
    use std::io::Write;
    let mut f = std::fs::File::create(out).unwrap();
    write!(f, "P6\n{} {}\n255\n", n * s, n * s).unwrap();
    f.write_all(&buf).unwrap();
}
