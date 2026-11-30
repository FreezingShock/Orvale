//! A water side face is walled only when the water beside it is really air. Where the neighbour chunk is
//! drawn at another level, its face is open; the pad there must still show neighbouring water, or a wall
//! is drawn inside the sea and reads as a vertical streak.
use std::collections::HashSet;
use terrane_core::{block::Block, lod, mesh::pidx, world::World, CS};

#[test]
fn no_water_walls_inside_the_sea_at_level_seams() {
    let water = Block::Water as u8;
    let mut w = World::new(7, 768 << 20, None);
    let sel = lod::select((250, 120, 100), 4, 4);
    let set: HashSet<_> = sel.iter().copied().collect();
    let mut open_water_faces = 0u64;
    let mut false_walls = Vec::new();
    for p in &sel {
        let open = lod::open_faces(&set, *p);
        if !open.iter().any(|&o| o) {
            continue;
        }
        let open_pad = w.padded(*p, open);
        let true_pad = w.padded(*p, [false; 6]);
        for z in 0..CS {
            for y in 0..CS {
                for x in 0..CS {
                    let c = [x + 1, y + 1, z + 1];
                    if open_pad[pidx(c[0], c[1], c[2])] != water {
                        continue;
                    }
                    for d in 0..3 {
                        for s in [-1i32, 1] {
                            let mut n = c;
                            n[d] = (c[d] as i32 + s) as usize;
                            if open_pad[pidx(n[0], n[1], n[2])] != 0 {
                                continue;
                            }
                            open_water_faces += 1;
                            if true_pad[pidx(n[0], n[1], n[2])] == water && false_walls.len() < 4 {
                                false_walls.push((*p, x, y, z, d, s));
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(open_water_faces > 0, "no water walls to test");
    assert!(
        false_walls.is_empty(),
        "water walled off inside the sea: {false_walls:?}"
    );
}
