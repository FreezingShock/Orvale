//! The ice ridge's tunnel (Nate, 20 Dec 2026): a straight tube bored into the snowy ridge from the pass between the
//! two water features, with a flat floor, hanging chains and lanterns and a small round chamber at its end. It is cut
//! only where the mountain is at least five blocks over the floor, so the outside of the ridge is never touched; at
//! the mouth it opens onto the pass through a stone-brick frame. Pure and deterministic, like the rest of the layout.
use super::*;
use std::sync::OnceLock;

/// The floor's height. Roughly level with the reservoir (166) and the spring pool (170).
const FLOOR: i32 = 169;
/// Blocks of rock that must stay over the tunnel's roof.
const COVER: i32 = 5;
/// Length of the tube, and the radius of the chamber at its end.
const LEN: f64 = 42.0;
const ROOM: f64 = 3.6;

struct Bore {
    start: (f64, f64),
    dir: (f64, f64),
}

fn bore() -> &'static Option<Bore> {
    static B: OnceLock<Option<Bore>> = OnceLock::new();
    B.get_or_init(|| {
        // From the pass (a valley on the line between the spring pool and the reservoir) towards the spring pool.
        let (from, to) = ((60.0f64, -110.0f64), (-42.0f64, -168.0f64));
        let l = ((to.0 - from.0).powi(2) + (to.1 - from.1).powi(2)).sqrt();
        let dir = ((to.0 - from.0) / l, (to.1 - from.1) / l);
        // The mouth: the first point along the line where the ridge is high enough to roof the tube.
        let mut t = 0.0;
        while t < l - LEN - 4.0 {
            let (x, z) = (from.0 + dir.0 * t, from.1 + dir.1 * t);
            let high = (0..=2).all(|k| {
                let (px, pz) = (x + dir.0 * k as f64 * 2.0, z + dir.1 * k as f64 * 2.0);
                column(px.round() as i32, pz.round() as i32).is_some_and(|c| c.top >= FLOOR + COVER)
            });
            if high {
                return Some(Bore { start: (x, z), dir });
            }
            t += 1.0;
        }
        None
    })
}

/// Distance along the tube and across it from its axis, for a cell.
fn frame(b: &Bore, x: i32, z: i32) -> (f64, f64) {
    let (dx, dz) = (x as f64 - b.start.0, z as f64 - b.start.1);
    (
        dx * b.dir.0 + dz * b.dir.1,
        (-dx * b.dir.1 + dz * b.dir.0).abs(),
    )
}

/// Where the tube starts (the mouth) and the chamber's centre, for the capture views and the tests.
pub fn ends() -> Option<((i32, i32), (i32, i32))> {
    let b = bore().as_ref()?;
    let e = |s: f64| {
        (
            (b.start.0 + b.dir.0 * s).round() as i32,
            (b.start.1 + b.dir.1 * s).round() as i32,
        )
    };
    Some((e(0.0), e(LEN)))
}

pub(super) fn tunnel_cell(x: i32, y: i32, z: i32) -> Option<Cell> {
    if !(FLOOR - 1..=FLOOR + 5).contains(&y) {
        return None;
    }
    let b = bore().as_ref()?;
    let (s, d) = frame(b, x, z);
    let room = {
        let (rx, rz) = (
            x as f64 - (b.start.0 + b.dir.0 * LEN),
            z as f64 - (b.start.1 + b.dir.1 * LEN),
        );
        (rx * rx + rz * rz).sqrt()
    };
    let in_tube = (-3.0..=LEN).contains(&s) && d <= 3.4;
    if !in_tube && room > ROOM + 1.6 {
        return None;
    }
    let top = column(x, z)?.top;
    let wide = if room <= ROOM { 99.0 } else { 2.3 };
    let inside = (s >= 0.0 && s <= LEN && d <= 2.3) || room <= ROOM;
    let carve_ok = top >= FLOOR + COVER;
    if inside && carve_ok {
        let centre = d <= 1.2 || room <= ROOM - 1.0;
        let _ = wide;
        return match y {
            y if y == FLOOR - 1 => Some(Cell::Block("stone")),
            y if y == FLOOR => Some(Cell::Block(if centre { "stone_brick" } else { "stone" })),
            y if y == FLOOR + 1 || y == FLOOR + 2 => {
                // A chain and a hanging lantern on each wall, every eight blocks (clear of the walking line).
                let on_wall = d > 1.5 && d <= 2.3 && (s.round() as i32).rem_euclid(8) == 4;
                if on_wall && y == FLOOR + 2 {
                    Some(Cell::Block("lantern_hanging"))
                } else {
                    Some(Cell::Air)
                }
            }
            y if y == FLOOR + 3 => {
                let on_wall = d > 1.5 && d <= 2.3 && (s.round() as i32).rem_euclid(8) == 4;
                Some(if on_wall {
                    Cell::Block("chain")
                } else if d <= 1.4 || room <= ROOM - 0.8 {
                    Cell::Air
                } else {
                    Cell::Block("stone")
                })
            }
            _ => None,
        };
    }
    // The mouth's frame: stone brick round the first blocks, where the ridge is not yet high enough to roof it.
    if (-3.0..=2.0).contains(&s) && d <= 3.4 && !carve_ok || (-1.0..=1.5).contains(&s) && d <= 3.4 {
        let open = d <= 1.9 && y > FLOOR && y <= FLOOR + 3 && !(d > 1.2 && y == FLOOR + 3);
        if d <= 3.4 && y == FLOOR {
            return Some(Cell::Block("stone_brick"));
        }
        if open {
            return Some(Cell::Air);
        }
        if d > 1.9 && d <= 3.2 && y > FLOOR && y <= FLOOR + 4 && s >= -1.0 && s <= 1.5 {
            return Some(Cell::Block("stone_brick"));
        }
        if d <= 3.2 && y == FLOOR + 4 && s >= -1.0 && s <= 1.5 {
            return Some(Cell::Block("stone_brick"));
        }
    }
    None
}
