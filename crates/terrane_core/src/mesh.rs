//! Greedy meshing: only faces that touch air or water are kept, and neighbouring faces of the same
//! block merge into one rectangle. Output is one packed u64 per rectangle, ready for the GPU.
//!
//! Water is meshed apart from solid blocks. Solid faces are kept where they meet air or water, so the
//! seabed shows through the water. Water faces are kept where they meet air. They are not merged,
//! because each one carries the depth of the seabed under it, and depth changes from column to column.
use crate::{
    block::{is_leaf, Block},
    CS,
};
pub const P: usize = CS + 2; // padded edge: the chunk plus one cell of each neighbour
/// Block id of water. Kept as a constant so the hot loops compare bytes.
pub const WATER: u8 = Block::Water as u8;
pub struct Mesh {
    /// Opaque solid faces, greedy-merged. Drawn opaque.
    pub quads: Vec<u64>,
    /// Leaf faces, greedy-merged, same packing as `quads`. Leaves merge only with the same leaf block.
    pub cutout: Vec<u64>,
    /// Glass faces. Empty until the glass block exists.
    pub glass: Vec<u64>,
    /** faces before merging, for comparison */
    pub faces: u32,
    /// Water faces, one per cell. Drawn translucent, with the depth in bits 40-47.
    pub water: Vec<u64>,
}
/// Bits: x 0-5, y 6-11, z 12-17, width-1 18-22, height-1 23-27, face 28-30, block 32-39.
/// Water quads also use bits 40-47 for the depth of the seabed under them, in blocks.
#[inline]
pub fn pack(x: usize, y: usize, z: usize, w: usize, h: usize, face: usize, block: u8) -> u64 {
    x as u64
        | (y as u64) << 6
        | (z as u64) << 12
        | ((w - 1) as u64) << 18
        | ((h - 1) as u64) << 23
        | (face as u64) << 28
        | (block as u64) << 32
}
#[inline]
pub fn pidx(x: usize, y: usize, z: usize) -> usize {
    x + z * P + y * P * P
}
/// The plain mesh: no depth for water. Used by tests and tools; the app uses `mesh_padded_depth`.
pub fn mesh_padded(p: &[u8]) -> Mesh {
    mesh_padded_depth(p, &[])
}
/// `depth` holds one byte per column of the chunk, indexed x + z * CS, in blocks of water above the
/// seabed. Missing entries count as depth 0.
pub fn mesh_padded_depth(p: &[u8], depth: &[u8]) -> Mesh {
    let mut quads = Vec::new();
    let mut cutout = Vec::new();
    let mut faces = 0u32;
    // masks[0]: faces toward +d (even face index); masks[1]: toward -d (odd face index).
    // Both sides come from one read of each voxel and its two neighbours along the axis.
    // `lm` is the same for leaf faces, which go to the cutout list.
    let mut masks = [[0u8; CS * CS]; 2];
    let mut lm = [[0u8; CS * CS]; 2];
    for d in 0..3 {
        let (u, v) = ((d + 1) % 3, (d + 2) % 3);
        for i in 0..CS {
            let mut any = [false; 2];
            let mut any_leaf = [false; 2];
            for b in 0..CS {
                for a in 0..CS {
                    let mut c = [0usize; 3];
                    c[d] = i + 1;
                    c[u] = a + 1;
                    c[v] = b + 1;
                    let k = a + b * CS;
                    let m = p[pidx(c[0], c[1], c[2])];
                    // Water is meshed on its own; solid faces are drawn wherever air or water is beside them.
                    if m == 0 || m == WATER {
                        masks[0][k] = 0;
                        masks[1][k] = 0;
                        lm[0][k] = 0;
                        lm[1][k] = 0;
                        continue;
                    }
                    let (mut up, mut dn) = (c, c);
                    up[d] += 1;
                    dn[d] -= 1;
                    let nu = p[pidx(up[0], up[1], up[2])];
                    let nd = p[pidx(dn[0], dn[1], dn[2])];
                    if is_leaf(m) {
                        // A leaf face shows against air, water and any non-leaf block. Leaf to leaf is hidden.
                        let open_up = is_open(nu) || !is_leaf(nu);
                        let open_dn = is_open(nd) || !is_leaf(nd);
                        masks[0][k] = 0;
                        masks[1][k] = 0;
                        lm[0][k] = if open_up { m } else { 0 };
                        lm[1][k] = if open_dn { m } else { 0 };
                        any_leaf[0] |= open_up;
                        any_leaf[1] |= open_dn;
                        faces += open_up as u32 + open_dn as u32;
                    } else {
                        let open_up = is_open(nu);
                        let open_dn = is_open(nd);
                        masks[0][k] = if open_up { m } else { 0 };
                        masks[1][k] = if open_dn { m } else { 0 };
                        lm[0][k] = 0;
                        lm[1][k] = 0;
                        any[0] |= open_up;
                        any[1] |= open_dn;
                        faces += open_up as u32 + open_dn as u32;
                    }
                }
            }
            for side in 0..2 {
                if any[side] {
                    greedy(&mut masks[side], [d, u, v], i, side, &mut quads);
                }
                if any_leaf[side] {
                    greedy(&mut lm[side], [d, u, v], i, side, &mut cutout);
                }
            }
        }
    }
    let water = water_quads(p, depth);
    Mesh {
        quads,
        cutout,
        glass: Vec::new(),
        faces,
        water,
    }
}
/// Merge one slice mask into rectangles. `axes` is [d, u, v]; `i` the slice along d; `side` 0 (+d) or 1 (-d).
fn greedy(mask: &mut [u8; CS * CS], axes: [usize; 3], i: usize, side: usize, out: &mut Vec<u64>) {
    let [d, u, v] = axes;
    for b in 0..CS {
        let mut a = 0;
        while a < CS {
            let m = mask[a + b * CS];
            if m == 0 {
                a += 1;
                continue;
            }
            let mut w = 1;
            while a + w < CS && mask[a + w + b * CS] == m {
                w += 1;
            }
            let mut h = 1;
            'grow: while b + h < CS {
                for k in 0..w {
                    if mask[a + k + (b + h) * CS] != m {
                        break 'grow;
                    }
                }
                h += 1;
            }
            for l in 0..h {
                for k in 0..w {
                    mask[a + k + (b + l) * CS] = 0;
                }
            }
            let mut o = [0usize; 3];
            o[d] = i;
            o[u] = a;
            o[v] = b;
            out.push(pack(o[0], o[1], o[2], w, h, d * 2 + side, m));
            a += w;
        }
    }
}
/// A solid face is drawn when the cell beside it is air or water.
#[inline]
fn is_open(b: u8) -> bool {
    b == 0 || b == WATER
}
/// One quad per water face that touches air. Each carries the depth of its column in bits 40-47.
fn water_quads(p: &[u8], depth: &[u8]) -> Vec<u64> {
    let mut out = Vec::new();
    for y in 0..CS {
        for z in 0..CS {
            for x in 0..CS {
                if p[pidx(x + 1, y + 1, z + 1)] != WATER {
                    continue;
                }
                let dq = depth.get(x + z * CS).copied().unwrap_or(0) as u64;
                // Shore: land touches this water cell from a side, at this level or the one below.
                // Only shore water gets foam, so open water stays calm. Bit 48 carries the flag.
                let (xp, yp, zp) = (x + 1, y + 1, z + 1);
                let land = |b: u8| b != 0 && b != WATER;
                let shore = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dz)| {
                    let (nx, nz) = ((xp as i32 + dx) as usize, (zp as i32 + dz) as usize);
                    land(p[pidx(nx, yp, nz)]) || land(p[pidx(nx, yp - 1, nz)])
                });
                let shore_bit = if shore { 1u64 << 48 } else { 0 };
                for face in 0..6 {
                    let d = face / 2;
                    let mut n = [x + 1, y + 1, z + 1];
                    if face % 2 == 0 {
                        n[d] += 1;
                    } else {
                        n[d] -= 1;
                    }
                    if p[pidx(n[0], n[1], n[2])] != 0 {
                        continue;
                    }
                    out.push(pack(x, y, z, 1, 1, face, WATER) | dq << 40 | shore_bit);
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stone floor at y = 1 with a layer of water at y = 2 over the whole chunk.
    fn floor_and_water() -> Vec<u8> {
        let mut p = vec![0u8; P * P * P];
        for z in 1..=CS {
            for x in 1..=CS {
                p[pidx(x, 1, z)] = Block::Stone as u8;
                p[pidx(x, 2, z)] = WATER;
            }
        }
        p
    }
    #[test]
    fn only_water_beside_land_is_flagged_as_shore() {
        // Water over the whole chunk, with one stone block standing in it at (10, 1, 10).
        let mut p = vec![0u8; P * P * P];
        for z in 1..=CS {
            for x in 1..=CS {
                p[pidx(x, 2, z)] = WATER;
            }
        }
        p[pidx(11, 2, 11)] = Block::Stone as u8;
        let depth = vec![1u8; CS * CS];
        let qs = water_quads(&p, &depth);
        let at = |x: u64, y: u64, z: u64| (x & 63) | (y & 63) << 6 | (z & 63) << 12;
        let flag = |q: u64| (q >> 48) & 1 == 1;
        // Position bits only (x, y, z are the low 18 bits); the face is ignored.
        let cell_of = |x: u64, y: u64, z: u64| {
            qs.iter()
                .copied()
                .filter(move |&q| (q & 0x3FFFF) == at(x, y, z))
                .collect::<Vec<u64>>()
        };
        let beside = cell_of(9, 1, 10);
        assert!(!beside.is_empty());
        assert!(
            beside.iter().all(|&q| flag(q)),
            "water beside stone must be shore"
        );
        let open = cell_of(3, 1, 3);
        assert!(!open.is_empty());
        assert!(
            open.iter().all(|&q| !flag(q)),
            "open water must not be shore"
        );
    }

    fn area(q: u64) -> u64 {
        (((q >> 18) & 31) + 1) * (((q >> 23) & 31) + 1)
    }
    fn face(q: u64) -> u64 {
        (q >> 28) & 7
    }

    #[test]
    fn water_is_meshed_apart_and_the_seabed_shows_through() {
        let depth = vec![3u8; CS * CS];
        let m = mesh_padded_depth(&floor_and_water(), &depth);
        // Solid: the stone top is drawn under the water, one full square.
        let stone_top: u64 = m
            .quads
            .iter()
            .filter(|&&q| face(q) == 2)
            .map(|&q| area(q))
            .sum();
        assert_eq!(stone_top, (CS * CS) as u64);
        // Water: one top quad per column, no greedy merging, each carrying its depth.
        let water_top = m.water.iter().filter(|&&q| face(q) == 2).count();
        assert_eq!(water_top, CS * CS);
        assert!(m.water.iter().all(|&q| (q >> 40) & 255 == 3));
        assert!(m.water.iter().all(|&q| (q >> 32) & 255 == WATER as u64));
        // Water never enters the solid list.
        assert!(m.quads.iter().all(|&q| (q >> 32) & 255 != WATER as u64));
    }

    #[test]
    fn plain_mesh_has_depth_zero() {
        let m = mesh_padded(&floor_and_water());
        assert!(m.water.iter().all(|&q| (q >> 40) & 255 == 0));
    }

    fn total(v: &[u64]) -> u64 {
        v.iter().map(|&q| area(q)).sum()
    }

    #[test]
    fn leaf_column_goes_to_cutout_only() {
        let mut p = vec![0u8; P * P * P];
        for y in 1..=3 {
            p[pidx(5, y, 5)] = Block::Leaf as u8;
        }
        let m = mesh_padded(&p);
        assert!(m.quads.is_empty());
        assert!(m.glass.is_empty());
        // 4 side faces x 3 high + top + bottom = 14 unit faces.
        assert_eq!(total(&m.cutout), 14);
        assert_eq!(m.faces, 14);
        assert!(m.cutout.iter().all(|&q| is_leaf(((q >> 32) & 255) as u8)));
        // The top face (+y, face 2) exists once.
        assert_eq!(m.cutout.iter().filter(|&&q| face(q) == 2).count(), 1);
    }

    #[test]
    fn leaf_beside_stone_still_draws_its_face() {
        let mut p = vec![0u8; P * P * P];
        p[pidx(5, 1, 5)] = Block::Leaf as u8;
        p[pidx(6, 1, 5)] = Block::Stone as u8;
        let m = mesh_padded(&p);
        // Leaf: 6 faces, including the one against stone (+x, face 0).
        assert_eq!(total(&m.cutout), 6);
        assert!(m.cutout.iter().any(|&q| face(q) == 0));
        // Stone: the face against the leaf stays hidden, as before.
        assert_eq!(total(&m.quads), 5);
    }

    #[test]
    fn leaf_to_leaf_hidden_and_area_matches_old_solid_total() {
        // A 4x4x4 block of mixed leaves in the open: only the outer shell is visible.
        let mut p = vec![0u8; P * P * P];
        let mut old = vec![0u8; P * P * P];
        for y in 1..=4 {
            for z in 1..=4 {
                for x in 1..=4 {
                    let b = if (x + y + z) % 2 == 0 {
                        Block::Leaf
                    } else {
                        Block::AutumnLeaf
                    } as u8;
                    p[pidx(x, y, z)] = b;
                    // The old mesher saw the same set as a non-leaf solid; stone stands in for it.
                    old[pidx(x, y, z)] = Block::Stone as u8;
                }
            }
        }
        let m = mesh_padded(&p);
        assert!(m.quads.is_empty());
        // Checkerboard blocks never merge, so area equals face count (6 sides x 16, all single cells
        // here), and leaf-to-leaf faces inside are gone.
        assert_eq!(m.faces, 6 * 16);
        assert_eq!(total(&m.cutout), 6 * 16);
        // Same visible area as the old solid mesher gave for the same block set.
        assert_eq!(total(&m.cutout), total(&mesh_padded(&old).quads));
        // Leaves of one type still merge: a uniform block is six rectangles.
        let mut q = vec![0u8; P * P * P];
        for y in 1..=4 {
            for z in 1..=4 {
                for x in 1..=4 {
                    q[pidx(x, y, z)] = Block::Leaf as u8;
                }
            }
        }
        assert_eq!(mesh_padded(&q).cutout.len(), 6);
    }
}
