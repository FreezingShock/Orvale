//! Shared by the two cliff tests (each is its own process, because the world toggles are read once).
use terrane_core::{
    block::{self, Block as B, BlockId},
    gen::Generator,
    plan::WorldPlan,
    ChunkPos, CS,
};

/// Whether a block holds rock up: stone and every ground cover. Plants and trees do not count.
fn ground(b: BlockId) -> bool {
    b != B::Air as BlockId
        && !block::is_water(b)
        && !block::is_tree(b)
        && !block::is_soft_collider(b)
        && !block::is_prop_block(b)
}

/// Generates a box round two cliffs on seed 7 and returns how many ground blocks in its middle are joined to nothing:
/// no face-to-face path through ground leads from them to the box's floor or walls.
pub fn loose_blocks() -> usize {
    let gen = Generator::new(std::sync::Arc::new(WorldPlan::new(7)));
    let mut loose = 0;
    for (cx, cz) in [(32i32, 41i32), (30, 49)] {
        let (side, tall) = (6 * CS, 7 * CS);
        let mut solid = vec![false; side * side * tall];
        let at = |x: usize, y: usize, z: usize| x + side * (z + side * y);
        for a in 0..6 {
            for b in 0..6 {
                for c in 0..7 {
                    let pos = ChunkPos::new(0, cx - 3 + a, 1 + c, cz - 3 + b);
                    let blocks = gen.generate(pos).to_dense();
                    for j in 0..CS {
                        for k in 0..CS {
                            for i in 0..CS {
                                let x = a as usize * CS + i;
                                let y = c as usize * CS + j;
                                let z = b as usize * CS + k;
                                solid[at(x, y, z)] = ground(blocks[terrane_core::chunk::idx(i, j, k)]);
                            }
                        }
                    }
                }
            }
        }
        let mut seen = vec![false; solid.len()];
        let mut stack = Vec::new();
        for y in 0..tall {
            for z in 0..side {
                for x in 0..side {
                    let edge = y == 0 || x == 0 || z == 0 || x == side - 1 || z == side - 1;
                    if edge && solid[at(x, y, z)] {
                        seen[at(x, y, z)] = true;
                        stack.push((x, y, z));
                    }
                }
            }
        }
        while let Some((x, y, z)) = stack.pop() {
            let next = [
                (x.wrapping_sub(1), y, z),
                (x + 1, y, z),
                (x, y.wrapping_sub(1), z),
                (x, y + 1, z),
                (x, y, z.wrapping_sub(1)),
                (x, y, z + 1),
            ];
            for (a, b, c) in next {
                if a < side && b < tall && c < side && solid[at(a, b, c)] && !seen[at(a, b, c)] {
                    seen[at(a, b, c)] = true;
                    stack.push((a, b, c));
                }
            }
        }
        // Only the middle: a shape cut by the box's own walls is anchored there anyway.
        for y in 0..tall {
            for z in CS..side - CS {
                for x in CS..side - CS {
                    if solid[at(x, y, z)] && !seen[at(x, y, z)] {
                        loose += 1;
                        if loose % 20 == 1 {
                            eprintln!("loose at {} {} {} (site {cx} {cz})", (cx - 3) as isize * 32 + x as isize, y + 32, (cz - 3) as isize * 32 + z as isize);
                        }
                    }
                }
            }
        }
    }
    loose
}
