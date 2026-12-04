//! Greedy meshing: only faces that touch air or water are kept, and neighbouring faces of the same
//! block merge into one rectangle. Output is one packed u64 per rectangle, ready for the GPU.
//!
//! Water is meshed apart from solid blocks. Solid faces are kept where they meet air or water, so the
//! seabed shows through the water. Water faces are kept where they meet air. They are not merged,
//! because each one carries the depth of the seabed under it, and depth changes from column to column.
use crate::{
    block::{is_leaf, Block, GLASS},
    CS,
};
pub const P: usize = CS + 2; // padded edge: the chunk plus one cell of each neighbour
/// Block id of water. Kept as a constant so the hot loops compare bytes.
pub const WATER: u8 = Block::Water as u8;
/// Block id of a lantern: the one block that gives off light.
pub const LANTERN: u8 = Block::Lantern as u8;
/// Layers of a mesh cell (see `mesh_padded_opts`). Each layer holds two bytes: +d, then -d.
const LAYER_SOLID: usize = 0;
const LAYER_LEAF: usize = 2;
const LAYER_INNER: usize = 4;
const LAYER_GLASS: usize = 6;
pub struct Mesh {
    /// Opaque solid faces, greedy-merged. Drawn opaque. Each carries its ambient occlusion key (bits 48-55).
    pub quads: Vec<u64>,
    /// Leaf faces, greedy-merged, same packing as `quads`. Leaves merge only with the same leaf block.
    pub cutout: Vec<u64>,
    /// Leaf faces that look at another leaf (only with `inner_leaves`). They show through the holes of the
    /// outer leaves, so a canopy has depth. Same packing as `quads`; drawn with the cutout pass.
    pub inner: Vec<u64>,
    /// Glass faces, greedy-merged per glass block and plane, same packing as `quads`.
    /// Drawn after the solid and cutout lists and before water. Glass casts no shadow.
    pub glass: Vec<u64>,
    /** faces before merging, for comparison */
    pub faces: u32,
    /// Water faces, one per cell. Drawn translucent. Bits 40-47 hold the depth at the cell's low corner.
    pub water: Vec<u64>,
    /// One u32 per water quad, same order as `water`: for each of the cell's four corners (index
    /// dx + 2 dz), bits 4c..4c+3 count the land cells around that corner and bits 16+4c..16+4c+3 count
    /// the deeper-water cells. See `corner_counts`.
    pub water_corners: Vec<u32>,
    /// Lanterns in this chunk: chunk-local cell coordinates (0 to CS - 1), for the warm light the renderer adds
    /// around them. Only the chunk's own cells count, never the padding.
    pub lamps: Vec<[u8; 3]>,
    /// One u32 per water quad, same order as `water`: the depth in blocks at each of the four corners, a byte
    /// per corner (corner c in bits 8c..8c+7, with c = dx + 2 dz). The corners are grid points, so each level
    /// reads the same depth where two levels meet.
    pub water_depths: Vec<u32>,
}
/// Bits: x 0-5, y 6-11, z 12-17, width-1 18-22, height-1 23-27, face 28-30, block 32-39.
/// Water quads also use bits 40-47 for the depth of the seabed under them, in blocks.
/// Solid, leaf and inner quads use bits 48-55 for the ambient occlusion key (see `ao`).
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
/// `depth` holds one byte per grid corner of the chunk, indexed x + z * (CS + 1), in blocks of water above
/// the seabed (see `seabed::water_depths`). Missing entries count as depth 0.
pub fn mesh_padded_depth(p: &[u8], depth: &[u8]) -> Mesh {
    mesh_padded_opts(p, depth, false)
}
/// As `mesh_padded_depth`. With `inner_leaves` the faces between neighbouring leaf blocks are kept, in
/// `Mesh::inner`, so holes in the outer leaves show more leaves behind them (see-through canopies).
pub fn mesh_padded_opts(p: &[u8], depth: &[u8], inner_leaves: bool) -> Mesh {
    let mut quads = Vec::new();
    let mut cutout = Vec::new();
    let mut inner = Vec::new();
    let mut glass = Vec::new();
    let mut faces = 0u32;
    let mut lamps = Vec::new();
    // A padded index is x + z * P + y * P * P (see `pidx`), so one step along axis j is `stride[j]`.
    let stride = [1, P * P, P];
    // One cell per face position in a slice. Byte `layer + side` holds the block id of a face kept there,
    // 0 for none; side 0 faces +d and side 1 faces -d. Each voxel writes its whole cell with one store.
    let mut cells = [[0u16; 8]; CS * CS];
    for d in 0..3 {
        let (u, v) = ((d + 1) % 3, (d + 2) % 3);
        let (sd, su, sv) = (stride[d], stride[u], stride[v]);
        for i in 0..CS {
            // Whether any face in this slice uses a layer. Greedy runs only for those layers.
            let mut any = [false; 8];
            for b in 0..CS {
                for a in 0..CS {
                    let k = a + b * CS;
                    // The voxel sits one cell in from the padding on every axis.
                    let ci = (i + 1) * sd + (a + 1) * su + (b + 1) * sv;
                    let m = p[ci];
                    // The first axis pass visits every cell once, so lanterns are collected there only.
                    if d == 0 && m == LANTERN {
                        lamps.push([i as u8, a as u8, b as u8]);
                    }
                    // Outside the face on each side, and the two in-plane steps used for occlusion.
                    let (up, dn) = (sd as isize, -(sd as isize));
                    let (su, sv) = (su as isize, sv as isize);
                    let mut cell = [0u16; 8];
                    // Water is meshed on its own, so air and water hold no solid, leaf or glass faces.
                    if m != 0 && m != WATER {
                        let nu = p[ci + sd];
                        let nd = p[ci - sd];
                        if m == GLASS {
                            // A glass face shows against air, water and any block that is not glass. Glass to
                            // glass is hidden. Against water the glass face is kept and the water pass draws
                            // after it, so the water is seen through the glass.
                            let open_up = nu != GLASS;
                            let open_dn = nd != GLASS;
                            // Glass takes no ambient occlusion: it is see-through, so it stays evenly lit.
                            cell[LAYER_GLASS] = if open_up { m as u16 | NO_AO } else { 0 };
                            cell[LAYER_GLASS + 1] = if open_dn { m as u16 | NO_AO } else { 0 };
                            any[LAYER_GLASS] |= open_up;
                            any[LAYER_GLASS + 1] |= open_dn;
                            faces += open_up as u32 + open_dn as u32;
                        } else if is_leaf(m) {
                            // A leaf face shows against air, water and any non-leaf block. Leaf to leaf is hidden.
                            let open_up = is_open(nu) || !is_leaf(nu);
                            let open_dn = is_open(nd) || !is_leaf(nd);
                            cell[LAYER_LEAF] = if open_up { m as u16 | NO_AO } else { 0 };
                            cell[LAYER_LEAF + 1] = if open_dn { m as u16 | NO_AO } else { 0 };
                            any[LAYER_LEAF] |= open_up;
                            any[LAYER_LEAF + 1] |= open_dn;
                            // Toward another leaf: kept in its own list when see-through canopies are on.
                            // Only the first two layers of a canopy: deeper leaves are never seen through the holes.
                            // `i + 3 < P` is the padded-edge check for the leaf two cells out along d.
                            let in_up = inner_leaves
                                && !open_up
                                && is_leaf(nu)
                                && !(i + 3 < P && is_leaf(p[ci + 2 * sd]));
                            let in_dn = inner_leaves
                                && !open_dn
                                && is_leaf(nd)
                                && !(i >= 1 && is_leaf(p[ci - 2 * sd]));
                            cell[LAYER_INNER] = if in_up { m as u16 | NO_AO } else { 0 };
                            cell[LAYER_INNER + 1] = if in_dn { m as u16 | NO_AO } else { 0 };
                            any[LAYER_INNER] |= in_up;
                            any[LAYER_INNER + 1] |= in_dn;
                            faces += open_up as u32 + open_dn as u32;
                        } else {
                            let open_up = is_open(nu);
                            let open_dn = is_open(nd);
                            cell[LAYER_SOLID] = if open_up {
                                m as u16 | ao(p, ci, up, su, sv)
                            } else {
                                0
                            };
                            cell[LAYER_SOLID + 1] = if open_dn {
                                m as u16 | ao(p, ci, dn, su, sv)
                            } else {
                                0
                            };
                            any[LAYER_SOLID] |= open_up;
                            any[LAYER_SOLID + 1] |= open_dn;
                            faces += open_up as u32 + open_dn as u32;
                        }
                    }
                    cells[k] = cell;
                }
            }
            for side in 0..2 {
                if any[LAYER_SOLID + side] {
                    greedy(
                        &mut cells,
                        LAYER_SOLID + side,
                        [d, u, v],
                        i,
                        side,
                        &mut quads,
                    );
                }
                if any[LAYER_LEAF + side] {
                    greedy(
                        &mut cells,
                        LAYER_LEAF + side,
                        [d, u, v],
                        i,
                        side,
                        &mut cutout,
                    );
                }
                if any[LAYER_INNER + side] {
                    greedy(
                        &mut cells,
                        LAYER_INNER + side,
                        [d, u, v],
                        i,
                        side,
                        &mut inner,
                    );
                }
                if any[LAYER_GLASS + side] {
                    greedy(
                        &mut cells,
                        LAYER_GLASS + side,
                        [d, u, v],
                        i,
                        side,
                        &mut glass,
                    );
                }
            }
        }
    }
    let (water, water_corners, water_depths) = water_quads(p, depth);
    Mesh {
        quads,
        cutout,
        inner,
        glass,
        faces,
        lamps,
        water,
        water_corners,
        water_depths,
    }
}
/// Merge one layer of a slice into rectangles. `axes` is [d, u, v]; `i` the slice along d; `side` 0 (+d) or 1 (-d).
/// `layer` is the byte of `cells` to read, which already includes `side`. Consumed cells are cleared.
fn greedy(
    cells: &mut [[u16; 8]; CS * CS],
    layer: usize,
    axes: [usize; 3],
    i: usize,
    side: usize,
    out: &mut Vec<u64>,
) {
    let [d, u, v] = axes;
    for b in 0..CS {
        let mut a = 0;
        while a < CS {
            let m = cells[a + b * CS][layer];
            if m == 0 {
                a += 1;
                continue;
            }
            let mut w = 1;
            while a + w < CS && cells[a + w + b * CS][layer] == m {
                w += 1;
            }
            let mut h = 1;
            'grow: while b + h < CS {
                for k in 0..w {
                    if cells[a + k + (b + h) * CS][layer] != m {
                        break 'grow;
                    }
                }
                h += 1;
            }
            for l in 0..h {
                for k in 0..w {
                    cells[a + k + (b + l) * CS][layer] = 0;
                }
            }
            let mut o = [0usize; 3];
            o[d] = i;
            o[u] = a;
            o[v] = b;
            // The low byte is the block; the high byte is the occlusion key, stored at bits 48-55 of the quad.
            let block = (m & 0xff) as u8;
            let key = (m >> 8) as u64;
            out.push(pack(o[0], o[1], o[2], w, h, d * 2 + side, block) | key << 48);
            a += w;
        }
    }
}
/// Ambient occlusion for one face, as a key in the high byte of a cell (see `face_key` and `pack`).
/// `NO_AO` is the key with every corner fully lit, used for glass and leaves.
const NO_AO: u16 = 0xFF << 8;

/// Whether a block darkens the faces beside it. Air, water, glass and leaves let light through. Leaves are
/// left out on purpose: canopies would split most of the terrain's merged faces (about 45% more quads).
#[inline]
fn occludes(b: u8) -> bool {
    b != 0 && b != WATER && b != GLASS && !is_leaf(b)
}

/// Occlusion key for the face at padded index `ci` whose outside cell sits at `off` (`up` or `dn`).
/// For each of the face's four corners, the usual voxel rule: 3 when no neighbour blocks light there,
/// down to 0 in a deep crease. The two in-plane neighbours of a corner (`s1`, `s2`) and the one diagonal
/// (`c`) are read from the layer outside the face. Corners are numbered `ca + 2 cb` (u first), two bits each.
#[inline]
fn ao(p: &[u8], ci: usize, off: isize, su: isize, sv: isize) -> u16 {
    let o = ci as isize + off;
    let mut key = 0u16;
    for cb in 0..2isize {
        for ca in 0..2isize {
            let du = if ca == 0 { -su } else { su };
            let dv = if cb == 0 { -sv } else { sv };
            let s1 = occludes(p[(o + du) as usize]);
            let s2 = occludes(p[(o + dv) as usize]);
            let c = occludes(p[(o + du + dv) as usize]);
            let level = if s1 && s2 {
                0
            } else {
                3 - (s1 as u16 + s2 as u16 + c as u16)
            };
            key |= level << (2 * (ca + 2 * cb));
        }
    }
    key << 8
}

/// A solid face is drawn when the cell beside it is air, water or glass (it must show through the glass).
#[inline]
fn is_open(b: u8) -> bool {
    b == 0 || b == WATER || b == GLASS
}
/// Land and deeper-water counts around one grid corner of a water cell. The corner is shared by four
/// cells: the water cell and its neighbours toward the corner. Land is solid at the water's own level,
/// not the seabed beneath it (the seabed under water is solid too, and would flag every step). A cell
/// is deeper when it is water with water under it. Returns (land, deeper), each 0 to 4.
fn corner_counts(p: &[u8], gx: usize, yp: usize, gz: usize) -> (u32, u32) {
    let (mut land, mut deeper) = (0, 0);
    // The four cells with padded x in gx..=gx+1 and z in gz..=gz+1 touch the grid point (gx, gz)
    // in chunk coordinates.
    for pz in gz..gz + 2 {
        for px in gx..gx + 2 {
            let b = p[pidx(px, yp, pz)];
            if b != 0 && b != WATER {
                land += 1;
            }
            if b == WATER && p[pidx(px, yp - 1, pz)] == WATER {
                deeper += 1;
            }
        }
    }
    (land, deeper)
}

/// One quad per water face that touches air. Bits 40-47 carry the depth at the cell's low corner. The second
/// vector holds the packed corner counts for each cell (see `Mesh::water_corners`), and the third the depth
/// at each of its four corners (see `Mesh::water_depths`).
fn water_quads(p: &[u8], depth: &[u8]) -> (Vec<u64>, Vec<u32>, Vec<u32>) {
    let mut out = Vec::new();
    let mut corners = Vec::new();
    let mut depths = Vec::new();
    let n = CS + 1;
    let depth_at = |gx: usize, gz: usize| depth.get(gx + gz * n).copied().unwrap_or(0) as u32;
    for y in 0..CS {
        for z in 0..CS {
            for x in 0..CS {
                if p[pidx(x + 1, y + 1, z + 1)] != WATER {
                    continue;
                }
                // Only the faces that touch air make quads. Most water cells touch none, so the corner work
                // below runs for the few that do.
                let mut exposed = [false; 6];
                let mut any = false;
                for (face, open) in exposed.iter_mut().enumerate() {
                    let d = face / 2;
                    let mut n = [x + 1, y + 1, z + 1];
                    if face % 2 == 0 {
                        n[d] += 1;
                    } else {
                        n[d] -= 1;
                    }
                    *open = p[pidx(n[0], n[1], n[2])] == 0;
                    any |= *open;
                }
                if !any {
                    continue;
                }
                let dq = depth_at(x, z) as u64;
                // Corner c = dx + 2 dz is the grid point (x + dx, z + dz) in chunk coordinates.
                let yp = y + 1;
                let mut packed = 0u32;
                let mut at_corner = 0u32;
                for c in 0..4usize {
                    let (dx, dz) = (c & 1, c >> 1);
                    let (land, deeper) = corner_counts(p, x + dx, yp, z + dz);
                    packed |= (land << (4 * c)) | (deeper << (16 + 4 * c));
                    at_corner |= depth_at(x + dx, z + dz) << (8 * c);
                }
                for (face, &open) in exposed.iter().enumerate() {
                    if !open {
                        continue;
                    }
                    out.push(pack(x, y, z, 1, 1, face, WATER) | dq << 40);
                    corners.push(packed);
                    depths.push(at_corner);
                }
            }
        }
    }
    (out, corners, depths)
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
    /// Corner counts of the water quads at one cell (position bits only; the face is ignored).
    fn corners_at(m: &(Vec<u64>, Vec<u32>, Vec<u32>), x: u64, y: u64, z: u64) -> Vec<u32> {
        let at = (x & 63) | (y & 63) << 6 | (z & 63) << 12;
        m.0.iter()
            .zip(m.1.iter())
            .filter(|(&q, _)| (q & 0x3FFFF) == at)
            .map(|(_, &c)| c)
            .collect()
    }
    fn land_at(c: u32, corner: usize) -> u32 {
        (c >> (4 * corner)) & 15
    }
    fn deeper_at(c: u32, corner: usize) -> u32 {
        (c >> (16 + 4 * corner)) & 15
    }

    #[test]
    fn a_seabed_step_under_open_water_is_not_shore() {
        // Water over the whole chunk. Seabed stone at y = 1 and 2 for x up to 5, and at y = 1 only beyond.
        let mut p = vec![0u8; P * P * P];
        for z in 1..=CS {
            for x in 1..=CS {
                p[pidx(x, 3, z)] = WATER;
                p[pidx(x, 1, z)] = Block::Stone as u8;
                if x <= 6 {
                    p[pidx(x, 2, z)] = Block::Stone as u8;
                }
            }
        }
        let depth = vec![1u8; (CS + 1) * (CS + 1)];
        let m = water_quads(&p, &depth);
        // Chunk cell (6, 2, 5) has the seabed step on its -x side, and only water beside it.
        let cell = corners_at(&m, 6, 2, 5);
        assert!(!cell.is_empty());
        assert!(
            cell.iter().all(|&c| (0..4).all(|k| land_at(c, k) == 0)),
            "a seabed step is not a shore"
        );
    }

    #[test]
    fn a_shallow_cell_sees_the_deeper_water_at_its_corners() {
        // Water at the top level everywhere. Seabed at padded y = 2 for x up to 6 (depth 1 there),
        // and water one level lower beyond that (depth 2).
        let mut p = vec![0u8; P * P * P];
        for z in 1..=CS {
            for x in 1..=CS {
                p[pidx(x, 3, z)] = WATER;
                p[pidx(x, 1, z)] = Block::Stone as u8;
                if x <= 6 {
                    p[pidx(x, 2, z)] = Block::Stone as u8;
                } else {
                    p[pidx(x, 2, z)] = WATER;
                }
            }
        }
        let depth = vec![1u8; (CS + 1) * (CS + 1)];
        let m = water_quads(&p, &depth);
        // Chunk cell (5, 2, 5) is the last depth-1 column. Its +x corners (c = 1 and 3) touch two
        // deeper cells each; its -x corners touch none.
        let edge = corners_at(&m, 5, 2, 5);
        assert!(!edge.is_empty());
        for c in edge {
            assert_eq!(deeper_at(c, 1), 2, "+x corners see two deeper cells");
            assert_eq!(deeper_at(c, 3), 2, "+x corners see two deeper cells");
            assert_eq!(deeper_at(c, 0), 0);
            assert_eq!(deeper_at(c, 2), 0);
        }
        // Chunk cell (2, 2, 5) is well inside the shallow ring: no corner sees deeper water.
        let inner = corners_at(&m, 2, 2, 5);
        assert!(!inner.is_empty());
        assert!(inner.iter().all(|&c| (0..4).all(|k| deeper_at(c, k) == 0)));
    }

    #[test]
    fn only_water_beside_land_counts_land_at_its_corners() {
        // Water over the whole chunk, with one stone block standing in it at padded (11, 2, 11).
        let mut p = vec![0u8; P * P * P];
        for z in 1..=CS {
            for x in 1..=CS {
                p[pidx(x, 2, z)] = WATER;
            }
        }
        p[pidx(11, 2, 11)] = Block::Stone as u8;
        let depth = vec![1u8; (CS + 1) * (CS + 1)];
        let m = water_quads(&p, &depth);
        // Chunk cell (9, 1, 10) has the stone on its +x side: the two corners on that side see one land
        // cell each, and the two on the -x side see none.
        let beside = corners_at(&m, 9, 1, 10);
        assert!(!beside.is_empty());
        for c in beside {
            assert_eq!(land_at(c, 1), 1, "+x corner beside stone");
            assert_eq!(land_at(c, 3), 1, "+x corner beside stone");
            assert_eq!(land_at(c, 0), 0);
            assert_eq!(land_at(c, 2), 0);
        }
        // Open water far from the stone sees no land at any corner.
        let open = corners_at(&m, 3, 1, 3);
        assert!(!open.is_empty());
        assert!(open.iter().all(|&c| (0..4).all(|k| land_at(c, k) == 0)));
    }

    fn area(q: u64) -> u64 {
        (((q >> 18) & 31) + 1) * (((q >> 23) & 31) + 1)
    }
    fn face(q: u64) -> u64 {
        (q >> 28) & 7
    }

    #[test]
    fn water_is_meshed_apart_and_the_seabed_shows_through() {
        let depth = vec![3u8; (CS + 1) * (CS + 1)];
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
        assert!(m.water_depths.iter().all(|&d| d == 0));
    }

    #[test]
    fn each_water_quad_carries_the_depth_at_its_four_corners() {
        // Depth rises with x, so the four corners of a cell differ: corner c is at grid point (x + dx, z + dz).
        let n = CS + 1;
        let depth: Vec<u8> = (0..n * n).map(|i| (i % n) as u8 + 1).collect();
        let m = mesh_padded_depth(&floor_and_water(), &depth);
        let at = |x: u64, y: u64, z: u64| {
            let key = (x & 63) | (y & 63) << 6 | (z & 63) << 12;
            m.water
                .iter()
                .zip(m.water_depths.iter())
                .filter(|(&q, _)| (q & 0x3FFFF) == key)
                .map(|(_, &d)| d)
                .collect::<Vec<u32>>()
        };
        let quads = at(5, 1, 7);
        assert!(
            !quads.is_empty(),
            "the water top of cell (5, 1, 7) is meshed"
        );
        for d in quads {
            for c in 0..4u32 {
                let dx = c & 1;
                assert_eq!((d >> (8 * c)) & 255, 6 + dx, "corner {c}");
            }
        }
        // The same grid point gives the same depth whichever cell asks for it.
        let a = at(5, 1, 7)[0];
        let b = at(4, 1, 7)[0];
        // Cell 5's corner 0 (5, 7) is cell 4's corner 1.
        assert_eq!(a & 255, (b >> 8) & 255);
        // Cell 5's corner 2 (5, 8) is cell 4's corner 3.
        assert_eq!((a >> 16) & 255, (b >> 24) & 255);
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

    #[test]
    fn inner_leaf_faces_only_with_the_option() {
        // 3x3x3 leaves in the open: the plain mesh has no inner list; with it, faces between leaf blocks appear.
        let mut p = vec![0u8; P * P * P];
        for y in 1..=3 {
            for z in 1..=3 {
                for x in 1..=3 {
                    p[pidx(x, y, z)] = Block::Leaf as u8;
                }
            }
        }
        let plain = mesh_padded(&p);
        assert!(plain.inner.is_empty());
        let m = mesh_padded_opts(&p, &[], true);
        // The outer shell is unchanged. Only the first two layers keep inner faces: of the four faces on the two
        // planes between layers, the two that look at a leaf with air beyond it stay (2 per axis, each 3x3).
        assert_eq!(total(&m.cutout), total(&plain.cutout));
        assert_eq!(total(&m.inner), 3 * 2 * 9);
        assert!(m.quads.is_empty());
    }

    #[test]
    fn single_glass_pane_gives_two_quads() {
        // A one-block-thick pane, wide in x and y, one cell in z: front and back only on the big faces.
        let mut p = vec![0u8; P * P * P];
        for x in 3..7 {
            for y in 3..7 {
                p[pidx(x, y, 5)] = Block::Glass as u8;
            }
        }
        let m = mesh_padded(&p);
        assert!(m.quads.is_empty() && m.cutout.is_empty());
        let big: Vec<_> = m.glass.iter().filter(|&&q| face(q) >= 4).collect();
        assert_eq!(big.len(), 2);
        assert!(big.iter().all(|&&q| area(q) == 16));
    }

    #[test]
    fn glass_cube_interior_is_hidden() {
        let mut p = vec![0u8; P * P * P];
        for x in 3..6 {
            for y in 3..6 {
                for z in 3..6 {
                    p[pidx(x, y, z)] = Block::Glass as u8;
                }
            }
        }
        let m = mesh_padded(&p);
        assert_eq!(m.glass.len(), 6);
        assert_eq!(total(&m.glass), 6 * 9);
    }

    #[test]
    fn glass_beside_solid_and_water_keeps_both_faces() {
        let mut p = vec![0u8; P * P * P];
        p[pidx(5, 5, 5)] = Block::Glass as u8;
        p[pidx(6, 5, 5)] = Block::Stone as u8;
        p[pidx(4, 5, 5)] = WATER;
        let m = mesh_padded(&p);
        // Glass: 6 faces, none hidden (stone and water neighbours do not hide it).
        assert_eq!(m.glass.len(), 6);
        // Stone's face toward the glass is drawn, so the pane is not a hole.
        assert!(m.quads.iter().any(|&q| face(q) == 1));
        // Glass casts no shadow and leaves nothing in the cutout list.
        assert!(m.cutout.is_empty());
    }
}

#[cfg(test)]
mod ao_tests {
    use super::*;
    use crate::block::Block;

    const STONE: u8 = Block::Stone as u8;

    /// Occlusion levels (0 dark to 3 open) of a quad's four corners, in corner order ca + 2 cb.
    fn levels(q: u64) -> [u8; 4] {
        let key = (q >> 48) & 0xff;
        [0, 1, 2, 3].map(|c| ((key >> (2 * c)) & 3) as u8)
    }

    /// The top face (+y) of the stone at padded (5, 5, 5), which is chunk-local (4, 4, 4).
    fn top_face_of(m: &Mesh) -> u64 {
        *m.quads
            .iter()
            .find(|&&q| {
                (q >> 28) & 7 == 2
                    && (q >> 32) & 255 == STONE as u64
                    && q & 63 == 4
                    && (q >> 6) & 63 == 4
                    && (q >> 12) & 63 == 4
            })
            .expect("top face of the stone")
    }

    #[test]
    fn a_lone_block_has_no_occlusion() {
        let mut p = vec![0u8; P * P * P];
        p[pidx(5, 5, 5)] = STONE;
        let m = mesh_padded(&p);
        assert!(m.quads.iter().all(|&q| levels(q) == [3, 3, 3, 3]));
    }

    #[test]
    fn a_block_diagonal_above_darkens_the_two_corners_beside_it() {
        // Stone at (6, 6, 5) sits beside the top face's outside cell (5, 6, 5), on the +x side.
        let mut p = vec![0u8; P * P * P];
        p[pidx(5, 5, 5)] = STONE;
        p[pidx(6, 6, 5)] = STONE;
        let m = mesh_padded(&p);
        // Corners with cb = 1 (the +x edge) lose one level: 3, 3, 2, 2.
        assert_eq!(levels(top_face_of(&m)), [3, 3, 2, 2]);
    }

    #[test]
    fn a_crease_is_fully_dark_at_its_inner_corner() {
        // Stone on both the +x and +z sides above the face: the corner between them is fully occluded.
        let mut p = vec![0u8; P * P * P];
        p[pidx(5, 5, 5)] = STONE;
        p[pidx(6, 6, 5)] = STONE;
        p[pidx(5, 6, 6)] = STONE;
        let m = mesh_padded(&p);
        assert_eq!(levels(top_face_of(&m)), [3, 2, 2, 0]);
    }

    #[test]
    fn lanterns_are_listed_in_chunk_cells() {
        let mut p = vec![0u8; P * P * P];
        p[pidx(3, 4, 5)] = LANTERN; // chunk-local (2, 3, 4)
        p[pidx(20, 1, 20)] = LANTERN; // chunk-local (19, 0, 19)
        let m = mesh_padded(&p);
        assert_eq!(m.lamps, vec![[2, 3, 4], [19, 0, 19]]);
    }

    #[test]
    fn faces_with_the_same_occlusion_still_merge() {
        // A row of two stones on a floor: their top faces share every corner level, so they merge into one quad.
        let mut p = vec![0u8; P * P * P];
        for x in 1..=CS {
            for z in 1..=CS {
                p[pidx(x, 1, z)] = STONE;
            }
        }
        p[pidx(5, 2, 5)] = STONE;
        p[pidx(6, 2, 5)] = STONE;
        let m = mesh_padded(&p);
        // The two stones are chunk-local (4, 1, 4) and (5, 1, 4). Their top faces share one quad of area 2.
        let covers = m.quads.iter().any(|&q| {
            let (w, h) = (((q >> 18) & 31) + 1, ((q >> 23) & 31) + 1);
            (q >> 28) & 7 == 2
                && (q >> 32) & 255 == STONE as u64
                && (q & 63, (q >> 6) & 63, (q >> 12) & 63) == (4, 1, 4)
                && w * h == 2
        });
        assert!(
            covers,
            "two stones with equal occlusion merge into one quad"
        );
    }
}
