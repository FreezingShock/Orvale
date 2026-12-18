//! `gardennear x y z r`: lists water cells within r of a point.
use orvale_core::garden_layout::{self as gl, Cell};
fn main() {
    let a: Vec<i32> = std::env::args()
        .skip(1)
        .filter_map(|s| s.parse().ok())
        .collect();
    let (x0, y0, z0, r) = (a[0], a[1], a[2], a[3]);
    for y in y0 - r..=y0 + r {
        for z in z0 - r..=z0 + r {
            for x in x0 - r..=x0 + r {
                match gl::cell(x, y, z) {
                    Cell::Block(n) if n == "water" || n.starts_with("flowing") => {
                        println!("{x} {y} {z} {n}")
                    }
                    Cell::Hook(h) if h.want.contains("irrigation") => {
                        println!("{x} {y} {z} {}", h.want)
                    }
                    _ => {}
                }
            }
        }
    }
}
