//! `gardenslice x z y0 y1`: prints the cells of one column and its four neighbours as letters (W water, # solid, . air).
use orvale_core::garden_layout::{self as gl, Cell};
fn ch(c: Cell) -> char {
    match c {
        Cell::Air => '.',
        Cell::Block("water") => 'W',
        Cell::Block(n) if n.starts_with("flowing") => 'f',
        Cell::Hook(h) if h.want.contains("irrigation") => 'w',
        _ => '#',
    }
}
fn main() {
    let a: Vec<i32> = std::env::args()
        .skip(1)
        .filter_map(|s| s.parse().ok())
        .collect();
    let (x, z, y0, y1) = (a[0], a[1], a[2], a[3]);
    if let Some(c) = gl::column(x, z) {
        println!("column top {} bottom {} zone {:?}", c.top, c.bottom, c.zone);
    }
    for (dx, dz) in [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)] {
        println!(
            "  ({},{}) {}",
            x + dx,
            z + dz,
            orvale_core::garden_water::network().describe(x + dx, z + dz)
        );
    }
    println!("y   -x +x -z +z  here");
    for y in (y0..=y1).rev() {
        println!(
            "{y:3}  {}  {}  {}  {}   {}",
            ch(gl::cell(x - 1, y, z)),
            ch(gl::cell(x + 1, y, z)),
            ch(gl::cell(x, y, z - 1)),
            ch(gl::cell(x, y, z + 1)),
            ch(gl::cell(x, y, z))
        );
    }
}
