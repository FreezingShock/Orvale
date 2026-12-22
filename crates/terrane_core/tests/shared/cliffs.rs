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
                                solid[at(x, y, z)] =
                                    ground(blocks[terrane_core::chunk::idx(i, j, k)]);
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
                    loose += usize::from(solid[at(x, y, z)] && !seen[at(x, y, z)]);
                }
            }
        }
    }
    loose
}

/// Solid ground between y 96 and 192 round a place where a wide hollow runs under a mountain, at a level of detail.
/// Removing loose rock once took the whole mountainside there.
pub fn mountain_rock(lod: u8) -> usize {
    let gen = Generator::new(std::sync::Arc::new(WorldPlan::new(7)));
    let cell = 1i32 << lod;
    let span = CS as i32 * cell;
    let (xs, ys, zs) = (928..992i32, 96..192i32, 1600..1664i32);
    let mut solid = 0;
    for cx in xs.start.div_euclid(span)..=(xs.end - 1).div_euclid(span) {
        for cy in ys.start.div_euclid(span)..=(ys.end - 1).div_euclid(span) {
            for cz in zs.start.div_euclid(span)..=(zs.end - 1).div_euclid(span) {
                let blocks = gen.generate(ChunkPos::new(lod, cx, cy, cz)).to_dense();
                for n in 0..CS * CS * CS {
                    let (i, j, k) = (n % CS, n / CS % CS, n / CS / CS);
                    let x = cx * span + i as i32 * cell;
                    let y = cy * span + j as i32 * cell;
                    let z = cz * span + k as i32 * cell;
                    if xs.contains(&x)
                        && ys.contains(&y)
                        && zs.contains(&z)
                        && ground(blocks[terrane_core::chunk::idx(i, j, k)])
                    {
                        solid += (cell * cell * cell) as usize;
                    }
                }
            }
        }
    }
    solid
}
