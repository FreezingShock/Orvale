//! Side slice and underside depth map of the Garden: `gardenside <outdir>` writes slice_z*.ppm and below.ppm.
use orvale_core::garden_layout::{cell, column, Cell, BORDER_HALF};
use std::io::Write;

fn color(c: Cell) -> [u8; 3] {
    match c {
        Cell::Air => [150, 190, 235],
        Cell::Block(n) => match n {
            "water" => [60, 140, 200],
            "willow_log" => [110, 76, 44],
            "dirt" => [110, 80, 56],
            "mossy_cobble" | "moss_block" => [90, 130, 70],
            "dark_stone" => [80, 80, 96],
            "cobble" => [130, 130, 130],
            "gravel" => [150, 140, 130],
            "clay" => [170, 140, 120],
            "coal_ore" => [30, 30, 36],
            "iron_ore" => [190, 140, 100],
            _ => [120, 120, 130],
        },
        _ => [90, 160, 70],
    }
}

fn ppm(path: &str, w: usize, h: usize, px: &[[u8; 3]]) {
    let mut f = std::fs::File::create(path).unwrap();
    write!(f, "P6\n{w} {h}\n255\n").unwrap();
    for p in px {
        f.write_all(p).unwrap();
    }
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let n = (BORDER_HALF * 2 + 1) as usize;
    let (y0, y1) = (16i32, 120i32);
    let h = (y1 - y0) as usize;
    for z in [-120, 0, 120] {
        let mut px = vec![[0u8; 3]; n * h];
        for yy in 0..h {
            for xx in 0..n {
                let y = y1 - 1 - yy as i32;
                px[yy * n + xx] = color(cell(xx as i32 - BORDER_HALF, y, z));
            }
        }
        let big: Vec<[u8; 3]> = (0..h * 3)
            .flat_map(|r| (0..n).map(move |c| (r / 3, c)))
            .map(|(r, c)| px[r * n + c])
            .collect();
        ppm(&format!("{out}/slice_z{z}.ppm"), n, h * 3, &big);
    }
    let mut px = vec![[20u8, 18, 36]; n * n];
    for z in -BORDER_HALF..=BORDER_HALF {
        for x in -BORDER_HALF..=BORDER_HALF {
            if let Some(c) = column(x, z) {
                let k = ((c.bottom - 24) as f32 / 40.0).clamp(0.0, 1.0);
                px[(z + BORDER_HALF) as usize * n + (x + BORDER_HALF) as usize] = [
                    (60.0 + 180.0 * k) as u8,
                    (50.0 + 140.0 * k) as u8,
                    (90.0 + 80.0 * k) as u8,
                ];
            }
        }
    }
    ppm(&format!("{out}/below.ppm"), n, n, &px);
}
