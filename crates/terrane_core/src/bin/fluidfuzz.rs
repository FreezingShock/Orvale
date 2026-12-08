//! Checks that flowing water settles on small random grids: every cell is checked until nothing is pending, within
//! a step cap. A grid that never settles keeps the world thread busy on a fixed camera (the app spins while the
//! fluid has pending cells), so it is printed with its seed. Usage: fluidfuzz [trials] [cap_ticks]
use std::collections::HashMap;
use terrane_core::block::BlockId;
use terrane_core::block::{Block, AIR};
use terrane_core::fluid::{Cells, Fluid};

struct Grid(HashMap<[i32; 3], BlockId>);

impl Cells for Grid {
    fn block(&mut self, p: [i32; 3]) -> BlockId {
        if p[1] == 0 {
            return Block::Stone as BlockId;
        }
        *self.0.get(&p).unwrap_or(&AIR)
    }
    fn put(&mut self, p: [i32; 3], block: BlockId) {
        self.0.insert(p, block);
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let trials: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(2000);
    let cap: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(200_000);
    let mut stuck = 0;
    for t in 0..trials {
        let mut rng = t.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03;
        let mut next = || {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            rng
        };
        let mut g = Grid(HashMap::new());
        let mut fl = Fluid::new();
        for x in -6..=6 {
            for z in -6..=6 {
                for y in 1..=4 {
                    let r = next() % 100;
                    let b = if r < 12 {
                        Block::Water as BlockId
                    } else if r < 30 {
                        Block::Stone as BlockId
                    } else {
                        AIR
                    };
                    if b != AIR {
                        g.0.insert([x, y, z], b);
                    }
                }
            }
        }
        let snapshot = g.0.clone();
        for p in snapshot.keys() {
            fl.touch(*p);
        }
        let mut ticks = 0usize;
        let mut settled = false;
        while ticks < cap {
            if fl.pending() == 0 {
                settled = true;
                break;
            }
            ticks += fl.tick(&mut g, 4096);
        }
        if !settled {
            stuck += 1;
            if stuck <= 3 {
                println!(
                    "trial {t}: not settled after {ticks} checks, {} pending",
                    fl.pending()
                );
            }
        }
    }
    println!("{trials} trials, {stuck} did not settle within {cap} checks");
}
