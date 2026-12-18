//! Lists every Garden water cell that is unsupported (air below), open at the side, or part of a fall that is cut off:
//! `gardenwaterscan [limit]`. Prints counts per kind and the first examples.
use orvale_core::garden_layout::{self as gl, Cell};

fn water(c: Cell) -> bool {
    matches!(c, Cell::Block("water"))
}
fn air(c: Cell) -> bool {
    matches!(c, Cell::Air)
}

fn main() {
    let lim: usize = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(25);
    let h = gl::BORDER_HALF;
    let (mut total, mut floating, mut open, mut top_orphan) =
        (0u64, Vec::new(), Vec::new(), Vec::new());
    for z in -h..=h {
        for x in -h..=h {
            let Some(c) = gl::column(x, z) else { continue };
            for y in (c.bottom - 2).max(1)..=gl::TOP_Y {
                let here = gl::cell_in(&c, x, y, z);
                if !water(here) {
                    continue;
                }
                total += 1;
                let below = gl::cell(x, y - 1, z);
                if air(below) {
                    floating.push((x, y, z));
                }
                for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    if air(gl::cell(x + dx, y, z + dz)) {
                        open.push((x, y, z));
                        break;
                    }
                }
                // topmost water of a column with air above and nothing feeding it from the side or above
                if air(gl::cell(x, y + 1, z)) {
                    let fed = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                        .iter()
                        .any(|&(dx, dz)| water(gl::cell(x + dx, y, z + dz)));
                    if !fed {
                        top_orphan.push((x, y, z));
                    }
                }
            }
        }
    }
    let n = orvale_core::garden_water::network();
    println!(
        "lakes {:?}\naqueduct {:?}\ntails {:?}\nstream ends {:?}",
        n.lakes, n.aqueduct, n.tails, n.stream_ends
    );
    let mut fl = n.falls();
    fl.sort_by_key(|f| std::cmp::Reverse(f.3 - f.2));
    println!(
        "falls {} (x z foot top): {:?}",
        fl.len(),
        &fl[..fl.len().min(12)]
    );
    let u = if std::env::var("ISLAND").is_ok() {
        orvale_core::garden_water::unsettled_island()
    } else {
        orvale_core::garden_water::unsettled()
    };
    println!("UNSETTLED by the fluid rules: {} cells", u.len());
    for (p, a, b) in u.iter().take(lim) {
        println!("unsettled {} {} {} was {a} -> {b}", p[0], p[1], p[2]);
    }
    println!(
        "water cells {total}; unsupported (air below) {}; open at a side {}; lone tops {}",
        floating.len(),
        open.len(),
        top_orphan.len()
    );
    for (n, v) in [
        ("unsupported", &floating),
        ("open", &open),
        ("lone", &top_orphan),
    ] {
        for p in v.iter().take(lim) {
            println!("{n} {} {} {}", p.0, p.1, p.2);
        }
    }
}
