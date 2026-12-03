//! Contact sheet of all gear: `cargo run --release -p orvale --bin gearsheet -- <out_dir>`.
//! One row per piece. Three large views (grades 1 to 3, the same ray-cast as the icons, at 128 px), then the
//! three inventory icons at 32 px, shown at 2x. Writes `gear_sheet.png` and `names.txt`.
use orvale::gear_art::{icon_at, GEAR, ICON_SIZE};
use std::{fs, path::PathBuf};

const BIG: usize = 128;
const SMALL_SCALE: usize = 2;
const GAP: usize = 8;
const BG: [u8; 3] = [0x3A, 0x3F, 0x6B];

fn main() -> std::io::Result<()> {
    let out = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "gear_out".into()));
    fs::create_dir_all(&out)?;
    let small = ICON_SIZE * SMALL_SCALE;
    let row_h = BIG + GAP;
    let w = GAP + 3 * (BIG + GAP) + GAP + 3 * (small + GAP);
    let h = GAP + GEAR.len() * row_h;
    let mut img = vec![0u8; w * h * 3];
    for px in img.chunks_mut(3) {
        px.copy_from_slice(&BG);
    }
    let mut names = Vec::new();
    for (row, g) in GEAR.iter().enumerate() {
        let y0 = GAP + row * row_h;
        names.push(format!("{} {:?} {:?}", g.key, g.shape, g.family));
        for grade in 1..=3u8 {
            let x0 = GAP + (grade as usize - 1) * (BIG + GAP);
            let icon = icon_at(g.key, grade, BIG).expect("gear builds");
            blit(&mut img, w, x0, y0, &icon.cells, BIG, 1);
        }
        for grade in 1..=3u8 {
            let x0 = GAP + 3 * (BIG + GAP) + GAP + (grade as usize - 1) * (small + GAP);
            let icon = icon_at(g.key, grade, ICON_SIZE).expect("gear builds");
            blit(
                &mut img,
                w,
                x0,
                y0 + (BIG - small) / 2,
                &icon.cells,
                ICON_SIZE,
                SMALL_SCALE,
            );
        }
    }
    write_png(&out.join("gear_sheet.png"), w, h, &img)?;
    fs::write(out.join("names.txt"), names.join("\n") + "\n")?;
    println!("wrote {} pieces to {}", GEAR.len(), out.display());
    Ok(())
}

/// Copies an icon's cells into the sheet, `scale` pixels per cell. Empty cells show the background.
fn blit(
    img: &mut [u8],
    w: usize,
    x0: usize,
    y0: usize,
    cells: &[Option<[u8; 3]>],
    size: usize,
    scale: usize,
) {
    for cy in 0..size {
        for cx in 0..size {
            let Some(c) = cells[cy * size + cx] else {
                continue;
            };
            for dy in 0..scale {
                for dx in 0..scale {
                    let i = ((y0 + cy * scale + dy) * w + x0 + cx * scale + dx) * 3;
                    img[i..i + 3].copy_from_slice(&c);
                }
            }
        }
    }
}

fn write_png(path: &PathBuf, w: usize, h: usize, rgb: &[u8]) -> std::io::Result<()> {
    let mut raw = Vec::with_capacity(h * (w * 3 + 1));
    for y in 0..h {
        raw.push(0);
        raw.extend_from_slice(&rgb[y * w * 3..(y + 1) * w * 3]);
    }
    let mut z = vec![0x78, 0x01];
    let n = raw.chunks(65535).count();
    for (i, c) in raw.chunks(65535).enumerate() {
        z.push(if i + 1 == n { 1 } else { 0 });
        let len = c.len() as u16;
        z.extend_from_slice(&len.to_le_bytes());
        z.extend_from_slice(&(!len).to_le_bytes());
        z.extend_from_slice(c);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &v in &raw {
        a = (a + v as u32) % 65521;
        b = (b + a) % 65521;
    }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());
    let mut out = vec![137, 80, 78, 71, 13, 10, 26, 10];
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&(w as u32).to_be_bytes());
    ihdr.extend_from_slice(&(h as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    png_chunk(&mut out, b"IHDR", &ihdr);
    png_chunk(&mut out, b"IDAT", &z);
    png_chunk(&mut out, b"IEND", &[]);
    fs::write(path, out)
}

fn png_chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let mut body = kind.to_vec();
    body.extend_from_slice(data);
    out.extend_from_slice(&body);
    out.extend_from_slice(&crc32(&body).to_be_bytes());
}

fn crc32(data: &[u8]) -> u32 {
    let mut c = 0xFFFF_FFFFu32;
    for &b in data {
        c ^= b as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 {
                0xEDB8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
        }
    }
    !c
}
