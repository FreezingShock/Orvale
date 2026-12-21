//! Greedy meshing: only faces that touch air or water are kept, and neighbouring faces of the same
//! block merge into one rectangle. Output is one packed u64 per rectangle, ready for the GPU.
//!
//! Water is meshed apart from solid blocks. Solid faces are kept where they meet air or water, so the
//! seabed shows through the water. Water faces are kept where they meet air. They are not merged,
//! because each one carries the depth of the seabed under it, and depth changes from column to column.
use crate::block::{is_translucent, BlockId, AIR};
use crate::{
    block::{is_glass, is_leaf, is_water, Block, MAX_BOXES},
    CS,
};
pub const P: usize = CS + 2; // padded edge: the chunk plus one cell of each neighbour
/// Padded index step along x, y and z (see `pidx`).
const STRIDE: [usize; 3] = [1, P * P, P];
/// Block id of water. Kept as a constant so the hot loops compare bytes.
pub const WATER: BlockId = Block::Water as BlockId;
/// Block id of a lantern: the one block that gives off light.
pub const LANTERN: BlockId = Block::Lantern as BlockId;
/// Layers of a mesh cell (see `mesh_padded_opts`). Each layer holds two bytes: +d, then -d.
const LAYER_SOLID: usize = 0;
const LAYER_LEAF: usize = 2;
const LAYER_INNER: usize = 4;
const LAYER_GLASS: usize = 6;
/// One rectangle of a shaped block's face (a stair's step, its riser or tread): the plane sits `at` sixteenths into
/// the cell along the face's axis, and the rectangle is `rect` = [u0, v0, u1, v1] in sixteenths along the other two
/// axes (u = (axis + 1) % 3, v = (axis + 2) % 3). `face` packs the axis and sign as the quads do (2 * axis, plus 1
/// for the negative side). The expander draws it with the block's own art.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShapeFace {
    pub cell: [u8; 3],
    pub face: u8,
    pub at: u8,
    pub rect: [u8; 4],
    pub block: BlockId,
    /// Occlusion key of the cell face this rectangle lies on (the same two bits per corner as a quad's bits 48-55,
    /// corner order `ca + 2 cb`). `0xFF` is fully open. The expander reads a rectangle's corners off it by
    /// bilinear weights, so a stair's tread darkens where it meets a wall.
    pub ao: u8,
}

#[derive(Default)]
pub struct Mesh {
    /// Faces of shaped blocks (stairs), cut to their boxes. Not greedy-merged; drawn with the solid faces.
    pub shaped: Vec<ShapeFace>,
    /// One fringe word per entry of `shaped`, same packing as `fringe` (zero when plain or blend is off). Only the flat
    /// top of a stair that sits at the cell top carries one.
    pub shaped_fringe: Vec<u64>,
    /// Faces of translucent shaped blocks (panes), cut to their boxes. Drawn by the glass pass, after the opaque world.
    pub shaped_glass: Vec<ShapeFace>,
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
    /// Water faces, one per cell. Drawn translucent. Bits 48-55 hold the depth at the cell's low corner.
    pub water: Vec<u64>,
    /// One u32 per water quad, same order as `water`: for each of the cell's four corners (index
    /// dx + 2 dz), bits 4c..4c+3 count the land cells around that corner and bits 16+4c..16+4c+3 count
    /// the deeper-water cells. See `corner_counts`.
    pub water_corners: Vec<u32>,
    /// Lanterns in this chunk: chunk-local cell coordinates (0 to CS - 1), for the warm light the renderer adds
    /// around them. Only the chunk's own cells count, never the padding.
    pub lamps: Vec<[u8; 4]>,
    /// One u32 per water quad, same order as `water`: the depth in blocks at each of the four corners, a byte
    /// per corner (corner c in bits 8c..8c+7, with c = dx + 2 dz). The corners are grid points, so each level
    /// reads the same depth where two levels meet.
    pub water_depths: Vec<u32>,
    /// One u32 per water quad, same order as `water`: for each corner (byte c, c = dx + 2 dz), the height above the
    /// cell's bottom, in sixteenths of a cell, that no vertex of the quad at that grid corner may rise over; 255 is no
    /// limit. Where a water surface meets a lower one beside it (a river step, a river mouth over the sea, a fall),
    /// the corners they share drop to the lower surface, so the step draws as a ramp instead of a wall of water. See
    /// `water_ramp`.
    pub water_ramps: Vec<u32>,
    /// The feet of falling water in this chunk, one u32 each (see `water_falls`): bits 0-5 x, 6-11 y, 12-17 z of the
    /// lowest cell of a falling sheet, bits 18-25 the sheet's height in cells (to 255). The app throws splashes and
    /// mist there. Bit 26 (`FALL_TOP_OPEN`): the sheet reaches the chunk's top and goes on in the chunk above; bit 27
    /// (`FALL_BOTTOM_OPEN`): it reaches the chunk's bottom and goes on below, so this piece is no foot. The app joins
    /// the pieces of a tall fall. Empty without water.
    pub water_falls: Vec<u32>,
    /// One u64 per quad of `quads`, same order: bits 0-7 the fringe side and corner mask, bits 8-23 the block whose
    /// pattern the U-axis edges and corners show, bits 24-39 the block for the V-axis edges (see `blend::face_fringe`).
    /// Zero everywhere when no rank table is given.
    pub fringe: Vec<u64>,
}
/// A slab quad: bit 58 is set, and bit 59 when the slab is the top half. The quad is one face of one cell (width and
/// height 1) and the expander cuts it to the half cell. The block bits hold the slab's own id.
pub const SLAB_BIT: u32 = 58;
pub const SLAB_TOP_BIT: u32 = 59;

/// Whether the neighbour of a translucent block at `off` is the same block with a box face on the shared plane that
/// covers `rect` exactly. `d` is the axis, `sign` 0 for the + side (the neighbour's face is its low plane) and 1 for the
/// - side (its high plane). `at` in the caller is the shared plane, so only a face on that plane counts.
fn coincident(
    p: &[BlockId],
    at: [i32; 3],
    b: BlockId,
    off: [i32; 3],
    d: usize,
    sign: usize,
    rect: [u8; 4],
) -> bool {
    let n = [at[0] + off[0], at[1] + off[1], at[2] + off[2]];
    let padded = |x: i32, y: i32, z: i32| -> BlockId {
        let r = 0..P as i32;
        if r.contains(&x) && r.contains(&y) && r.contains(&z) {
            p[pidx(x as usize, y as usize, z as usize)]
        } else {
            AIR
        }
    };
    // The neighbour may be another colour of translucent block: panes of any colour join with no line between them.
    let nb = padded(n[0], n[1], n[2]);
    if nb != b && !(is_translucent(nb) && is_translucent(b)) {
        return false;
    }
    let mut near = |dx: i32, dy: i32, dz: i32| padded(n[0] + dx, n[1] + dy, n[2] + dz);
    let Some(boxes) = crate::block::shaped_boxes(nb, &mut near) else {
        return false;
    };
    let (u, w) = ((d + 1) % 3, (d + 2) % 3);
    boxes.list().iter().any(|bx| {
        let g: [u8; 6] = bx.map(|c| (c * 16.0).round().clamp(0.0, 16.0) as u8);
        let plane = if sign == 0 { g[d] == 0 } else { g[d + 3] == 16 };
        plane && [g[u], g[w], g[u + 3], g[w + 3]] == rect
    })
}

/// Whether stairs and slabs take ambient occlusion (the default). `TERRANE_SHAPE_AO=0` turns it off, to compare.
fn shape_ao_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_SHAPE_AO").map_or(true, |v| v.trim() != "0"))
}

/// The faces of every shaped block in the chunk (stairs and panes): one rectangle per box face. A box face on the cell's edge
/// is dropped only when a whole cube covers it. Faces that meet another part of the same block stay.
fn shaped_faces(p: &[BlockId], out: &mut Vec<ShapeFace>, glass: &mut Vec<ShapeFace>) {
    for y in 0..CS {
        for z in 0..CS {
            for x in 0..CS {
                let (px, py, pz) = (x as i32 + 1, y as i32 + 1, z as i32 + 1);
                let b = p[pidx(px as usize, py as usize, pz as usize)];
                if b == 0 || !crate::block::is_prop_block(b) || crate::block::is_undrawn_shape(b) {
                    continue;
                }
                let mut near = |dx: i32, dy: i32, dz: i32| {
                    p[pidx((px + dx) as usize, (py + dy) as usize, (pz + dz) as usize)]
                };
                let Some(boxes) = crate::block::shaped_boxes(b, &mut near) else {
                    continue;
                };
                let translucent = is_translucent(b);
                // The boxes on the 16 grid, in a fixed array: this runs for every stair, fence and pane in a chunk.
                let mut grid_buf = [[0u8; 6]; MAX_BOXES];
                for (dst, bx) in grid_buf.iter_mut().zip(boxes.list()) {
                    *dst = bx.map(|v| (v * 16.0).round().clamp(0.0, 16.0) as u8);
                }
                let grid = &grid_buf[..boxes.n];
                for (bi, g) in grid.iter().copied().enumerate() {
                    for d in 0..3 {
                        let (u, v) = ((d + 1) % 3, (d + 2) % 3);
                        if g[u] == g[u + 3] || g[v] == g[v + 3] || g[d] == g[d + 3] {
                            continue;
                        }
                        let rect = [g[u], g[v], g[u + 3], g[v + 3]];
                        for sign in 0..2usize {
                            let at = if sign == 0 { g[d + 3] } else { g[d] };
                            // A translucent face that another box of the same block meets exactly (its opposite face
                            // on the same plane, same rectangle) is inside the joint: both are dropped, so a pane's
                            // post and arms read as one sheet with no line across it.
                            if translucent
                                && grid.iter().enumerate().any(|(k, o)| {
                                    let (ou, ov) = (o[u], o[v]);
                                    let meets = if sign == 0 {
                                        o[d] == at
                                    } else {
                                        o[d + 3] == at
                                    };
                                    k != bi
                                        && meets
                                        && [ou, ov, o[u + 3], o[v + 3]] == rect
                                        && o[d] != o[d + 3]
                                })
                            {
                                continue;
                            }
                            // A face on the cell's edge is hidden by a whole cube on the far side of it.
                            let outward = if sign == 0 { 16 } else { 0 };
                            // A translucent face on the cell's edge that a same-block neighbour has exactly (its
                            // opposite face, same rectangle) is inside the stack: both are dropped, so no seam shows.
                            if at == outward && is_translucent(b) {
                                let mut off = [0i32; 3];
                                off[d] = if sign == 0 { 1 } else { -1 };
                                if coincident(p, [px, py, pz], b, off, d, sign, rect) {
                                    continue;
                                }
                            }
                            if at == outward && rect == [0, 0, 16, 16] {
                                let mut off = [0i32; 3];
                                off[d] = if sign == 0 { 1 } else { -1 };
                                if occludes(near(off[0], off[1], off[2])) {
                                    continue;
                                }
                            }
                            let key = if translucent || !shape_ao_on() {
                                0xFF
                            } else {
                                // A face on the cell's edge reads the layer outside it; a face inside the cell (a
                                // step's tread) reads the cell's own layer, so walls beside it darken its corners.
                                let ci = pidx(px as usize, py as usize, pz as usize);
                                let step = STRIDE[d] as isize;
                                let off = if at == outward {
                                    if sign == 0 {
                                        step
                                    } else {
                                        -step
                                    }
                                } else {
                                    0
                                };
                                (ao(p, ci, off, STRIDE[u] as isize, STRIDE[v] as isize) >> 8) as u8
                            };
                            let dst = if translucent { &mut *glass } else { &mut *out };
                            dst.push(ShapeFace {
                                cell: [x as u8, y as u8, z as u8],
                                face: (2 * d + sign) as u8,
                                at,
                                rect,
                                block: b,
                                ao: key,
                            });
                        }
                    }
                }
            }
        }
    }
}

/// The faces of every slab in the chunk, one quad per face. A face is dropped when a
/// whole cube (or the same half of another slab) covers it. The top face of a bottom slab, the bottom face of a top
/// slab and the side faces cut at the half stay: nothing covers those.
fn slab_quads(p: &[BlockId], quads: &mut Vec<u64>, faces: &mut u32) {
    if !p.iter().any(|&b| crate::block::is_slab(b)) {
        return;
    }
    for z in 0..CS {
        for y in 0..CS {
            for x in 0..CS {
                let id = p[pidx(x + 1, y + 1, z + 1)];
                let Some(info) = crate::block::slab_info(id) else {
                    continue;
                };
                let top = info.lo >= 8;
                for face in 0..6usize {
                    let (d, plus) = (face / 2, face % 2 == 0);
                    let mut n = [x as i32 + 1, y as i32 + 1, z as i32 + 1];
                    n[d] += if plus { 1 } else { -1 };
                    let nb = p[pidx(n[0] as usize, n[1] as usize, n[2] as usize)];
                    let whole = class_of(nb) == C_SOLID;
                    let same_span = crate::block::slab_info(nb)
                        .is_some_and(|o| o.lo == info.lo && o.hi == info.hi);
                    // A flat face that sits inside the cell (the top of a span below the cell top, the bottom of a
                    // span above the cell bottom) is at the cut: nothing covers it.
                    let inner = d == 1 && if plus { info.hi < 16 } else { info.lo > 0 };
                    let hidden = !inner && if d == 1 { whole } else { whole || same_span };
                    if hidden {
                        continue;
                    }
                    // Flat faces take occlusion from the neighbours around them; the sides stay open (a slab's
                    // sides are cut at the half, which the cell's corner levels do not describe).
                    let key = if d == 1 && shape_ao_on() {
                        let ci = pidx(x + 1, y + 1, z + 1);
                        let off = if inner {
                            0
                        } else if plus {
                            STRIDE[1] as isize
                        } else {
                            -(STRIDE[1] as isize)
                        };
                        u64::from(ao(p, ci, off, STRIDE[2] as isize, STRIDE[0] as isize) >> 8)
                    } else {
                        0xFF
                    };
                    let q = pack(x, y, z, 1, 1, face, id)
                        | key << 48
                        | 1u64 << SLAB_BIT
                        | u64::from(top) << SLAB_TOP_BIT;
                    quads.push(q);
                    *faces += 1;
                }
            }
        }
    }
}

/// Bits: x 0-5, y 6-11, z 12-17, width-1 18-22, height-1 23-27, face 28-30, block 32-47 (a `BlockId`, 16 bits).
/// Water quads use bits 48-55 for the depth of the seabed under them, in blocks (no occlusion key on water).
/// Solid, leaf and inner quads use bits 48-55 for the ambient occlusion key (see `ao`).
#[inline]
pub fn pack(x: usize, y: usize, z: usize, w: usize, h: usize, face: usize, block: BlockId) -> u64 {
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
pub fn mesh_padded(p: &[BlockId]) -> Mesh {
    mesh_padded_depth(p, &[])
}
/// `depth` holds one byte per grid corner of the chunk, indexed x + z * (CS + 1), in blocks of water above
/// the seabed (see `seabed::water_depths`). Missing entries count as depth 0.
pub fn mesh_padded_depth(p: &[BlockId], depth: &[u8]) -> Mesh {
    mesh_padded_opts(p, depth, false)
}
/// Whether the inner leaf layers go three cells deep (the default) or two. `TERRANE_INNER_DEPTH=2` turns the third
/// layer off, so a GPU run can compare the fill cost of the two.
fn inner_depth_three() -> bool {
    static DEEP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *DEEP.get_or_init(|| std::env::var("TERRANE_INNER_DEPTH").map_or(true, |v| v.trim() != "2"))
}

/// Block classes for the bit-mask mesher. Each padded voxel has exactly one (see `class_of`).
const C_AIR: usize = 0;
const C_WATER: usize = 1;
const C_GLASS: usize = 2;
const C_LEAF: usize = 3;
const C_SOLID: usize = 4;
/// Interior bits of a padded row: the chunk's own cells, which sit at padded coordinates 1 to CS.
const INTERIOR: u64 = ((1u64 << CS) - 1) << 1;

/// The class of a block. A glass block is never a leaf (`is_leaf(GLASS)` is false, see the tests), so the order of
/// the two checks does not matter; leaves go first because most blocks that reach it are solid.
#[inline]
fn class_of(b: BlockId) -> usize {
    if b == 0 || crate::block::is_prop_block(b) || crate::block::is_slab(b) {
        // A slab lets the faces beside it show (it fills half a cell), and draws its own faces (`slab_quads`).
        C_AIR
    } else if is_water(b) {
        C_WATER
    } else if is_leaf(b) {
        C_LEAF
    } else if is_glass(b) {
        C_GLASS
    } else {
        C_SOLID
    }
}

/// Whether every cell of the chunk itself (the padding aside) is plain air.
fn interior_is_air(p: &[BlockId]) -> bool {
    (1..=CS).all(|y| (1..=CS).all(|z| p[pidx(1, y, z)..=pidx(CS, y, z)].iter().all(|&b| b == AIR)))
}

/// The padded grid as rows along axis `d`. Row `s * P + t`, with `s` the padded coordinate along `d` and `t`
/// along the second in-plane axis, holds for each class a bit per padded coordinate `a` along the first
/// in-plane axis, set when that voxel has the class.
fn class_rows(cls: &[u8], d: usize) -> Vec<[u64; 5]> {
    let (u, v) = ((d + 1) % 3, (d + 2) % 3);
    let (sd, su, sv) = (STRIDE[d], STRIDE[u], STRIDE[v]);
    // Each row is built in a local and pushed, so the buffer is written once and never zero-filled first.
    let mut rows = Vec::with_capacity(P * P);
    for s in 0..P {
        for t in 0..P {
            let mut row = [0u64; 5];
            for a in 0..P {
                row[cls[s * sd + a * su + t * sv] as usize] |= 1u64 << a;
            }
            rows.push(row);
        }
    }
    rows
}

/// Sets the cell of each bit in `bits` (padded coordinate `a1` along the first in-plane axis, cell row `b`)
/// to `value(a1)` on `layer`, and marks the layer as used for this slice.
#[inline]
fn set_bits(
    cells: &mut [[u64; 8]; CS * CS],
    occ: &mut [[u32; CS]; 8],
    any: &mut [bool; 8],
    layer: usize,
    bits: u64,
    b: usize,
    mut value: impl FnMut(usize) -> u64,
) {
    let mut m = bits;
    while m != 0 {
        let a1 = m.trailing_zeros() as usize;
        cells[a1 - 1 + b * CS][layer] = value(a1);
        occ[layer][b] |= 1 << (a1 - 1);
        any[layer] = true;
        m &= m - 1;
    }
}

/// `mesh_padded_depth` with the seabed depth and the inner-leaf option (see `mesh_padded_depth`). Faces are
/// found with bit masks over whole rows (see `class_rows`), then merged by `greedy` in the same order as the
/// per-voxel rules, so the output is the same.
pub fn mesh_padded_opts(p: &[BlockId], depth: &[u8], inner_leaves: bool) -> Mesh {
    mesh_padded_core(p, depth, inner_leaves, None)
}

/// `mesh_padded_opts` with connected ground: top faces carry a fringe where a higher-ranked ground block touches them
/// (see `blend`). `rank` holds one byte per block id, 0 = never blends. Quads split where a fringe changes.
pub fn mesh_padded_blend(p: &[BlockId], depth: &[u8], inner_leaves: bool, rank: &[u8]) -> Mesh {
    mesh_padded_core(p, depth, inner_leaves, Some(rank))
}

fn mesh_padded_core(p: &[BlockId], depth: &[u8], inner_leaves: bool, rank: Option<&[u8]>) -> Mesh {
    // Half of a view is open sky: no cell of the chunk's own means nothing to draw.
    if interior_is_air(p) {
        return Mesh::default();
    }
    let mut quads = Vec::new();
    let mut cutout = Vec::new();
    let mut inner = Vec::new();
    let mut glass = Vec::new();
    let mut faces = 0u32;
    // Lanterns in the order the padded loops find them: x, then z, then y.
    let mut lamps = Vec::new();
    let lamp_marks = crate::block::lamp_marks();
    let is_lamp = |b: BlockId| lamp_marks[(b >> 6) as usize] & (1 << (b & 63)) != 0;
    // One pass over the padded blocks: each voxel's class (read three times below, once per axis), and whether
    // the chunk holds any lantern or water at all (so the scans for them can be skipped). Output is the same.
    let mut cls = vec![0u8; p.len()];
    let (mut any_lamp, mut any_water) = (false, false);
    // Runs of one block are common (air, stone), so the last block's answers are reused while it repeats.
    let (mut last_b, mut last_c) = (BlockId::MAX, 0u8);
    let mut first = true;
    for (c, &b) in cls.iter_mut().zip(p.iter()) {
        if first || b != last_b {
            first = false;
            last_b = b;
            last_c = class_of(b) as u8;
            any_lamp |= is_lamp(b);
            any_water |= is_water(b);
        }
        *c = last_c;
    }
    // Nothing to draw where solid blocks run right through the padding (deep ground). A lantern still has to be
    // listed, so a solid chunk with one goes on.
    if !any_lamp && cls.iter().all(|&c| c as usize == C_SOLID) {
        return Mesh::default();
    }
    if any_lamp {
        for i in 0..CS {
            for b in 0..CS {
                for a in 0..CS {
                    let block = p[pidx(i + 1, a + 1, b + 1)];
                    if is_lamp(block) {
                        let level = crate::block::light_level(block);
                        lamps.push([i as u8, a as u8, b as u8, level]);
                    }
                }
            }
        }
    }
    slab_quads(p, &mut quads, &mut faces);
    let mut shaped = Vec::new();
    let mut shaped_glass = Vec::new();
    shaped_faces(p, &mut shaped, &mut shaped_glass);
    // A stair's top tread at the cell top blends with level neighbours like a cube's top. The band is drawn per cell
    // edge, so it shows only where the tread's rectangle reaches that edge.
    let shaped_fringe: Vec<u64> = match rank {
        Some(r) => shaped
            .iter()
            .map(|f| {
                if f.face == 2 && f.at == 16 {
                    let c = [
                        f.cell[0] as usize + 1,
                        f.cell[1] as usize + 1,
                        f.cell[2] as usize + 1,
                    ];
                    crate::blend::pack_word(crate::blend::face_fringe(p, r, c, 1))
                } else {
                    0
                }
            })
            .collect(),
        None => vec![0; shaped.len()],
    };
    // One fringe word per quad, kept in step with `quads`: slabs have none, solid quads take theirs from the cell.
    let mut fringe: Vec<u64> = vec![0; quads.len()];
    // A slab's flat top blends with level neighbours like a cube's top (`blend::face_fringe` reads the slab's span).
    if let Some(r) = rank {
        for (i, &q) in quads.iter().enumerate() {
            if (q >> SLAB_BIT) & 1 == 1 && (q >> 28) & 7 == 2 {
                let c = [
                    (q & 63) as usize + 1,
                    ((q >> 6) & 63) as usize + 1,
                    ((q >> 12) & 63) as usize + 1,
                ];
                let f = crate::blend::face_fringe(p, r, c, 1);
                fringe[i] = crate::blend::pack_word(f);
            }
        }
    }
    // One cell per face position in a slice. Every cell is zero between slices: `greedy` clears the cells it
    // consumes, and a layer is only merged when some cell in it is set.
    let deep = inner_depth_three();
    let mut cells = [[0u64; 8]; CS * CS];
    // Bit `a` of `occ[layer][b]` is set when `cells[a + b * CS][layer]` is set, so `greedy` visits only those.
    let mut occ = [[0u32; CS]; 8];
    for (d, &sd) in STRIDE.iter().enumerate() {
        let (u, v) = ((d + 1) % 3, (d + 2) % 3);
        let (su, sv) = (STRIDE[u], STRIDE[v]);
        let (up, dn) = (sd as isize, -(sd as isize));
        let (su_i, sv_i) = (su as isize, sv as isize);
        let rows = class_rows(&cls, d);
        for i in 0..CS {
            let s = i + 1;
            let mut any = [false; 8];
            for b in 0..CS {
                let t = b + 1;
                let r = rows[s * P + t];
                let n_up = rows[(s + 1) * P + t];
                let n_dn = rows[(s - 1) * P + t];
                // Two cells out: the shallow canopy depth (`TERRANE_INNER_DEPTH=2`), kept to compare fill cost.
                let n_up2 = if s + 2 < P {
                    rows[(s + 2) * P + t]
                } else {
                    [0; 5]
                };
                let n_dn2 = if s >= 2 {
                    rows[(s - 2) * P + t]
                } else {
                    [0; 5]
                };
                // Three cells out, for the inner-leaf test: a leaf face keeps its inner copy while a leaf lies one cell out and none
                // three cells out, so the canopy shows its second and third layers. Past the padding it counts as air.
                let n_up3 = if s + 3 < P {
                    rows[(s + 3) * P + t]
                } else {
                    [0; 5]
                };
                let n_dn3 = if s >= 3 {
                    rows[(s - 3) * P + t]
                } else {
                    [0; 5]
                };
                // A neighbour that lets light through: air, water or glass.
                let open = |n: &[u64; 5]| n[C_AIR] | n[C_WATER] | n[C_GLASS];
                let (leaf, glass_v, solid) = (r[C_LEAF], r[C_GLASS], r[C_SOLID]);
                // Solid faces show against open and leaf neighbours, leaf faces against non-leaf ones, glass faces
                // against non-glass ones. Same rules as the per-voxel code.
                // Leaves count as open for a solid face: the ground or a trunk behind a leaf shows through its holes
                // (Nate, 11 Dec: blocks vanished behind leaves).
                let solid_up = solid & (open(&n_up) | n_up[C_LEAF]) & INTERIOR;
                let solid_dn = solid & (open(&n_dn) | n_dn[C_LEAF]) & INTERIOR;
                let leaf_up = leaf & !n_up[C_LEAF] & INTERIOR;
                let leaf_dn = leaf & !n_dn[C_LEAF] & INTERIOR;
                let glass_up = glass_v & !n_up[C_GLASS] & INTERIOR;
                let glass_dn = glass_v & !n_dn[C_GLASS] & INTERIOR;
                faces += solid_up.count_ones()
                    + solid_dn.count_ones()
                    + leaf_up.count_ones()
                    + leaf_dn.count_ones()
                    + glass_up.count_ones()
                    + glass_dn.count_ones();
                let (in_up, in_dn) = if inner_leaves {
                    (
                        leaf & n_up[C_LEAF]
                            & !(if deep { n_up3 } else { n_up2 })[C_LEAF]
                            & INTERIOR,
                        leaf & n_dn[C_LEAF]
                            & !(if deep { n_dn3 } else { n_dn2 })[C_LEAF]
                            & INTERIOR,
                    )
                } else {
                    (0, 0)
                };
                let base = s * sd + t * sv;
                let voxel = |a1: usize| base + a1 * su;
                set_bits(
                    &mut cells,
                    &mut occ,
                    &mut any,
                    LAYER_SOLID,
                    solid_up,
                    b,
                    |a1| {
                        let ci = voxel(a1);
                        let fr = rank.map_or(0, |r| fringe_word(p, r, d, s, t, a1));
                        p[ci] as u64 | (ao(p, ci, up, su_i, sv_i) as u64) << 8 | fr << 24
                    },
                );
                set_bits(
                    &mut cells,
                    &mut occ,
                    &mut any,
                    LAYER_SOLID + 1,
                    solid_dn,
                    b,
                    |a1| {
                        let ci = voxel(a1);
                        let fr = rank.map_or(0, |r| fringe_word(p, r, d, s, t, a1));
                        p[ci] as u64 | (ao(p, ci, dn, su_i, sv_i) as u64) << 8 | fr << 24
                    },
                );
                set_bits(
                    &mut cells,
                    &mut occ,
                    &mut any,
                    LAYER_LEAF,
                    leaf_up,
                    b,
                    |a1| p[voxel(a1)] as u64 | (NO_AO as u64) << 8,
                );
                set_bits(
                    &mut cells,
                    &mut occ,
                    &mut any,
                    LAYER_LEAF + 1,
                    leaf_dn,
                    b,
                    |a1| p[voxel(a1)] as u64 | (NO_AO as u64) << 8,
                );
                set_bits(
                    &mut cells,
                    &mut occ,
                    &mut any,
                    LAYER_INNER,
                    in_up,
                    b,
                    |a1| p[voxel(a1)] as u64 | (NO_AO as u64) << 8,
                );
                set_bits(
                    &mut cells,
                    &mut occ,
                    &mut any,
                    LAYER_INNER + 1,
                    in_dn,
                    b,
                    |a1| p[voxel(a1)] as u64 | (NO_AO as u64) << 8,
                );
                set_bits(
                    &mut cells,
                    &mut occ,
                    &mut any,
                    LAYER_GLASS,
                    glass_up,
                    b,
                    |a1| p[voxel(a1)] as u64 | (NO_AO as u64) << 8,
                );
                set_bits(
                    &mut cells,
                    &mut occ,
                    &mut any,
                    LAYER_GLASS + 1,
                    glass_dn,
                    b,
                    |a1| p[voxel(a1)] as u64 | (NO_AO as u64) << 8,
                );
            }
            for side in 0..2 {
                if any[LAYER_SOLID + side] {
                    greedy(
                        &mut cells,
                        &mut occ,
                        LAYER_SOLID + side,
                        [d, u, v],
                        i,
                        side,
                        &mut quads,
                        Some(&mut fringe),
                    );
                }
                if any[LAYER_LEAF + side] {
                    greedy(
                        &mut cells,
                        &mut occ,
                        LAYER_LEAF + side,
                        [d, u, v],
                        i,
                        side,
                        &mut cutout,
                        None,
                    );
                }
                if any[LAYER_INNER + side] {
                    greedy(
                        &mut cells,
                        &mut occ,
                        LAYER_INNER + side,
                        [d, u, v],
                        i,
                        side,
                        &mut inner,
                        None,
                    );
                }
                if any[LAYER_GLASS + side] {
                    greedy(
                        &mut cells,
                        &mut occ,
                        LAYER_GLASS + side,
                        [d, u, v],
                        i,
                        side,
                        &mut glass,
                        None,
                    );
                }
            }
        }
    }
    let (water, water_corners, water_depths, water_ramps) = if any_water {
        water_quads(p, depth)
    } else {
        (Vec::new(), Vec::new(), Vec::new(), Vec::new())
    };
    let water_falls = if any_water {
        water_falls(p)
    } else {
        Vec::new()
    };
    Mesh {
        shaped,
        shaped_fringe,
        shaped_glass,
        fringe,
        quads,
        cutout,
        inner,
        glass,
        faces,
        lamps,
        water,
        water_corners,
        water_depths,
        water_ramps,
        water_falls,
    }
}

/// The fringe word of the solid face at padded cell (x, y, z), in cell bits 24-63: the mask in bits 0-7, the U-axis
/// source selector in bits 8-11, source A in 12-25 and source B in 26-39. Zero when the face is plain (see `blend::face_fringe`).
#[inline]
fn fringe_word(p: &[BlockId], rank: &[u8], d: usize, s: usize, t: usize, a1: usize) -> u64 {
    // The cell of this face in padded coordinates: `s` along the face's normal axis `d`, `a1` along `u` and `t` along
    // `v` (the mesher's axes, see `voxel` in `mesh_padded_core`).
    let (u, v) = ((d + 1) % 3, (d + 2) % 3);
    let mut c = [0usize; 3];
    c[d] = s;
    c[u] = a1;
    c[v] = t;
    let f = crate::blend::face_fringe(p, rank, c, d);
    crate::blend::pack_word(f)
}

/// Merge one layer of a slice into rectangles. `axes` is [d, u, v]; `i` the slice along d; `side` 0 (+d) or 1 (-d).
/// `layer` is the byte of `cells` to read, which already includes `side`. Consumed cells are cleared.
// Hot meshing loop: the arguments are the slice cursor, passed flat so the inner loop keeps them in registers.
#[allow(clippy::too_many_arguments)]
fn greedy(
    cells: &mut [[u64; 8]; CS * CS],
    occ: &mut [[u32; CS]; 8],
    layer: usize,
    axes: [usize; 3],
    i: usize,
    side: usize,
    out: &mut Vec<u64>,
    mut fr: Option<&mut Vec<u64>>,
) {
    let [d, u, v] = axes;
    for b in 0..CS {
        // Each pass takes the lowest set cell left in this row. Cells before it are consumed already.
        while occ[layer][b] != 0 {
            let a = occ[layer][b].trailing_zeros() as usize;
            let m = cells[a + b * CS][layer];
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
            // The `w` bits from `a` in the row, for the rows the rectangle covers.
            let span = (u32::MAX >> (32 - w)) << a;
            for l in 0..h {
                for k in 0..w {
                    cells[a + k + (b + l) * CS][layer] = 0;
                }
                occ[layer][b + l] &= !span;
            }
            let mut o = [0usize; 3];
            o[d] = i;
            o[u] = a;
            o[v] = b;
            // The low byte is the block; the high byte is the occlusion key, stored at bits 48-55 of the quad.
            let block = (m & 0xffff) as BlockId;
            let key = (m >> 16) & 0xff;
            out.push(pack(o[0], o[1], o[2], w, h, d * 2 + side, block) | key << 48);
            if let Some(f) = fr.as_deref_mut() {
                f.push((m >> 24) & 0xff_ffff_ffff);
            }
        }
    }
}
/// Ambient occlusion for one face, as a key in the high byte of a cell (see `face_key` and `pack`).
/// `NO_AO` is the key with every corner fully lit, used for glass and leaves.
const NO_AO: u16 = 0xFF << 8;

/// Whether a block darkens the faces beside it. Air, water, glass and leaves let light through. Leaves are
/// left out on purpose: canopies would split most of the terrain's merged faces (about 45% more quads).
#[inline]
pub fn occludes(b: BlockId) -> bool {
    b != 0
        && !is_water(b)
        && !is_glass(b)
        && !is_leaf(b)
        && !crate::block::is_prop_block(b)
        && !crate::block::is_slab(b)
}

/// Occlusion key for the face at padded index `ci` whose outside cell sits at `off` (`up` or `dn`).
/// For each of the face's four corners, the usual voxel rule: 3 when no neighbour blocks light there,
/// down to 0 in a deep crease. The two in-plane neighbours of a corner (`s1`, `s2`) and the one diagonal
/// (`c`) are read from the layer outside the face. Corners are numbered `ca + 2 cb` (u first), two bits each.
#[inline]
fn ao(p: &[BlockId], ci: usize, off: isize, su: isize, sv: isize) -> u16 {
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

/// Land and deeper-water counts around one grid corner of a water cell. The corner is shared by four
/// cells: the water cell and its neighbours toward the corner. Land is solid at the water's own level,
/// not the seabed beneath it (the seabed under water is solid too, and would flag every step). A cell
/// is deeper when it is water with water under it. Returns (land, deeper), each 0 to 4.
fn corner_counts(p: &[BlockId], gx: usize, yp: usize, gz: usize) -> (u32, u32) {
    let (mut land, mut deeper) = (0, 0);
    // The four cells with padded x in gx..=gx+1 and z in gz..=gz+1 touch the grid point (gx, gz)
    // in chunk coordinates.
    for pz in gz..gz + 2 {
        for px in gx..gx + 2 {
            let b = p[pidx(px, yp, pz)];
            if b != 0 && !is_water(b) {
                land += 1;
            }
            if is_water(b) && is_water(p[pidx(px, yp - 1, pz)]) {
                deeper += 1;
            }
        }
    }
    (land, deeper)
}

/// One quad per water face that touches air. Bits 48-55 carry the depth at the cell's low corner. The second
/// vector holds the packed corner counts for each cell (see `Mesh::water_corners`), and the third the depth
/// at each of its four corners (see `Mesh::water_depths`).
/// The surface height of the water column at padded (px, pz), seen from padded layer `yp`, in cells above the padded
/// origin: up through the water from `yp`, or down through at most two cells of air under `yp` to water, or the bottom
/// of `yp` when dry ground stands right under it. None when the column is solid at `yp`, or holds nothing that close
/// under it. A column that runs past the padding's top reads as
/// unlimited.
fn column_surface(p: &[BlockId], px: usize, yp: usize, pz: usize) -> Option<f32> {
    let b = p[pidx(px, yp, pz)];
    if is_water(b) {
        let (mut y, mut top) = (yp, b);
        while y + 1 < P && is_water(p[pidx(px, y + 1, pz)]) {
            y += 1;
            top = p[pidx(px, y, pz)];
        }
        if y + 1 >= P {
            return Some(f32::MAX);
        }
        return Some(y as f32 + crate::block::water_surface(top));
    }
    if b != AIR {
        return None;
    }
    for k in 1..=2 {
        if yp < k {
            return None;
        }
        let below = p[pidx(px, yp - k, pz)];
        if is_water(below) {
            return Some((yp - k) as f32 + crate::block::water_surface(below));
        }
        if below != AIR {
            // Dry ground with its top level with this layer's bottom: the water's edge runs down onto it, so a bank
            // a little lower than the water is not walled by a sheet of water. Lower ground keeps its wall.
            return (k == 1).then_some(yp as f32);
        }
    }
    None
}

/// The ramp word for the water cell at padded (xp, yp, zp) (see `Mesh::water_ramps`): at each grid corner, the lowest
/// surface of the up to four water columns around it, as a height over the cell's bottom in sixteenths, 255 when it
/// `TERRANE_RAMP_DEEP=on` lets ramps slope down into a drop of a block or more (the old look). Read once.
fn ramp_deep() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_RAMP_DEEP").as_deref() == Ok("on"))
}

/// is at or over the cell's top.
fn water_ramp(p: &[BlockId], xp: usize, yp: usize, zp: usize, own_top: f32) -> u32 {
    water_ramp_with(p, xp, yp, zp, own_top, ramp_deep())
}

/// `water_ramp`, with `deep` letting corners beside a generated fall slope into its pool. The fall-foot search reads
/// the deep word: a step is still a fall (spray, mist) though its surface no longer slopes (PC, seed 904, 14 Dec).
fn water_ramp_with(
    p: &[BlockId],
    xp: usize,
    yp: usize,
    zp: usize,
    own_top: f32,
    deep: bool,
) -> u32 {
    let mut word = 0u32;
    for c in 0..4usize {
        let (dx, dz) = (c & 1, c >> 1);
        let mut low = f32::MAX;
        // Whether a generated fall drops past this corner: a flowing cell standing on water in one of its columns
        // (`gen::add_falls`). A deep step with no fall (a river mouth onto the sea) still ramps.
        let fall_here = [(0usize, 0usize), (1, 0), (0, 1), (1, 1)]
            .iter()
            .any(|&(ax, az)| {
                let (px, pz) = (xp + dx - 1 + ax, zp + dz - 1 + az);
                (0..=1).any(|k| {
                    yp > k
                        && crate::block::is_flow(p[pidx(px, yp - k, pz)])
                        && is_water(p[pidx(px, yp - k - 1, pz)])
                })
            });
        for (ax, az) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            // The columns around grid corner (xp - 1 + dx + 1, zp - 1 + dz + 1) in padded cells.
            let (px, pz) = (xp + dx - 1 + ax, zp + dz - 1 + az);
            // A falling column (flow standing on water: a generated fall's lip) draws its own top (`pour_water`),
            // which meets this one at its level (`pour_corner`). Ramping down to it opened dark wedges at the lip.
            let here = p[pidx(px, yp, pz)];
            if crate::block::is_flow(here) && yp > 0 && is_water(p[pidx(px, yp - 1, pz)]) {
                continue;
            }
            if let Some(h) = column_surface(p, px, yp, pz) {
                // A surface under this cell's bottom is a fall's pool, not a lower reach: the step is a fall with its
                // own sheet, and sloping down to it bent the surface into a wedge over the drop at a bank corner
                // (Nate, seed 904 -540 50 286, 14 Dec). TERRANE_RAMP_DEEP=on keeps the old slope.
                if h < yp as f32 - 0.01 && fall_here && !deep {
                    continue;
                }
                low = low.min(h);
            }
        }
        let byte = if low >= yp as f32 + own_top {
            255
        } else {
            ((low - yp as f32 + 1.0) * 16.0).round().clamp(0.0, 254.0) as u32
        };
        word |= byte << (8 * c);
    }
    word
}

/// Bit of a water quad's position word (`Mesh::water`) that marks poured water: water the player's bucket made, a flowing
/// cell or a source with flowing water beside it. It is drawn as a body of its own (see `pour_water`).
pub const POURED_BIT: u32 = 60;
/// Set on a water side face whose neighbour along the face is air: the outer edge of a fall's sheet.
pub const EDGE_BIT: u32 = 61;

/// `TERRANE_WATER_POUR=off` (or `TERRANE_WATER_FIELD=off`) keeps the old look for water from a bucket (corners ramped to
/// the generated water around).
pub fn pour_look() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        std::env::var("TERRANE_WATER_POUR").as_deref() != Ok("off")
            && std::env::var("TERRANE_WATER_FIELD").as_deref() != Ok("off")
    })
}

/// Whether the water cell at padded (px, yp, pz) is poured: flowing water, or a source with flowing water beside it.
/// Generated water is all sources and never has a flowing neighbour (coarse levels do not call this).
fn poured_cell(p: &[BlockId], px: usize, yp: usize, pz: usize) -> bool {
    // A source counts a flowing neighbour only if that flow is not standing on water. A flow on water is part of a
    // falling column (a generated fall's lip and drop, `gen::add_falls`, or a bucket's water spilling over a step):
    // counting it marked the river row behind every generated lip as poured, and the river met that row in a seam
    // with a crack and stray dashes (Nate, seed 904 -540 50 290, 14 Dec). The falling cells keep their own look.
    let spilling = |x: usize, y: usize, z: usize| {
        crate::block::is_flow(p[pidx(x, y, z)]) && (y == 0 || !is_water(p[pidx(x, y - 1, z)]))
    };
    let b = p[pidx(px, yp, pz)];
    if crate::block::is_flow(b) {
        return true;
    }
    b == WATER
        && [
            (1i32, 0i32, 0i32),
            (-1, 0, 0),
            (0, 1, 0),
            (0, -1, 0),
            (0, 0, 1),
            (0, 0, -1),
        ]
        .iter()
        .any(|&(dx, dy, dz)| {
            // A neighbour outside the padded chunk says nothing. (Before this check, a cell on the pad's edge wrapped to
            // a huge index: a panic in debug, and in release a read of some other cell.)
            let (x, y, z) = (px as i32 + dx, yp as i32 + dy, pz as i32 + dz);
            let inside = |v: i32| (0..P as i32).contains(&v);
            inside(x) && inside(y) && inside(z) && spilling(x as usize, y as usize, z as usize)
        })
}

/// The drawn height of poured water in a column, 0 to 1 of a cell: a flow of amount 1 stands about a fifth of a block
/// high (so a thin sheet still shows), a source nine tenths. A column with water over it is full.
fn poured_height(b: BlockId) -> f32 {
    0.2 + 0.72 * crate::block::water_surface(b)
}

/// What the four columns around a grid corner say about poured water at layer `yp`: the corner's height (Minecraft's
/// way: the mean of the columns' levels, a source counting ten times, air as zero, solid ground not at all) and the
/// way the water runs there, down the gradient of the water columns' own levels. Air and ground say nothing about the
/// way, so a puddle's edge does not pull the flow off the water. Returns the height, and the way as `(x, z)`
/// scaled so that a step of one flow amount between neighbours is about 0.1.
fn pour_corner(
    p: &[BlockId],
    xp: usize,
    yp: usize,
    zp: usize,
    dx: usize,
    dz: usize,
) -> (f32, [f32; 2]) {
    let mut hs = [f32::NAN; 4];
    let (mut sum, mut weight, mut full) = (0.0f32, 0.0f32, false);
    let mut gen_top: Option<f32> = None;
    for (i, h) in hs.iter_mut().enumerate() {
        let (px, pz) = (xp + dx - 1 + (i & 1), zp + dz - 1 + (i >> 1));
        let b = p[pidx(px, yp, pz)];
        if is_water(b) {
            if is_water(p[pidx(px, yp + 1, pz)]) {
                full = true;
                *h = 1.0;
                continue;
            }
            // Generated water beside a fall's poured cells keeps its own level at the shared corner, so the river and
            // the fall's top meet with no crack or wedge (seed 904 -540 50 290, 14 Dec).
            if b == WATER && !poured_cell(p, px, yp, pz) {
                let s = crate::block::water_surface(b);
                gen_top = Some(gen_top.map_or(s, |g: f32| g.max(s)));
            }
            *h = poured_height(b);
            let w = if crate::block::is_flow(b) { 1.0 } else { 10.0 };
            sum += *h * w;
            weight += w;
        } else if b == AIR {
            weight += 1.0;
        }
    }
    let height = if full || weight == 0.0 {
        1.0
    } else if let Some(g) = gen_top {
        g
    } else {
        sum / weight
    };
    // The way: the mean level of the water columns on each side, solid or air columns filled with the mean.
    let known: Vec<f32> = hs.iter().copied().filter(|h| !h.is_nan()).collect();
    if known.len() < 2 {
        return (height, [0.0; 2]);
    }
    let mean = known.iter().sum::<f32>() / known.len() as f32;
    let h = hs.map(|v| if v.is_nan() { mean } else { v });
    let gx = ((h[1] + h[3]) - (h[0] + h[2])) * 0.5;
    let gz = ((h[2] + h[3]) - (h[0] + h[1])) * 0.5;
    (height, [-gx, -gz])
}

/// Marks the poured water of a finest-level chunk and gives it its own shape (`TERRANE_WATER_POUR=off` skips this).
/// For each poured quad: `POURED_BIT` is set, the shore and depth data that tie generated water to its surroundings are
/// cleared, the ramp word holds the cell's corner heights as they are (no other water is ramped to), and the
/// depth word holds, per corner, the way the water runs there: bits 6-7 its strength (0 still to 3 running), bits 0-5
/// its angle in 64 steps. The way is down the water level's gradient, so every streak follows the level downhill.
pub fn pour_water(m: &mut Mesh, p: &[BlockId]) {
    for i in 0..m.water.len() {
        let q = m.water[i];
        let (x, y, z) = (
            (q & 63) as usize + 1,
            ((q >> 6) & 63) as usize + 1,
            ((q >> 12) & 63) as usize + 1,
        );
        if !poured_cell(p, x, y, z) {
            continue;
        }
        m.water[i] = (q & !(255u64 << 48)) | 1u64 << POURED_BIT;
        m.water_corners[i] = 0;
        let (mut ramp, mut way) = (0u32, 0u32);
        for c in 0..4usize {
            let (h, w) = pour_corner(p, x, y, z, c & 1, c >> 1);
            ramp |= (((h + 1.0) * 16.0).round().clamp(16.0, 254.0) as u32) << (8 * c);
            let mag = (w[0] * w[0] + w[1] * w[1]).sqrt();
            let strength = if mag > 0.05 {
                3
            } else if mag > 0.025 {
                2
            } else if mag > 0.008 {
                1
            } else {
                0
            };
            let angle = if strength > 0 {
                let a = w[1].atan2(w[0]).rem_euclid(std::f32::consts::TAU);
                ((a / std::f32::consts::TAU * 64.0).round() as u32) & 63
            } else {
                0
            };
            way |= (strength << 6 | angle) << (8 * c);
        }
        m.water_ramps[i] = ramp;
        m.water_depths[i] = way;
    }
}

/// Shortest falling sheet that counts as a fall: two cells are the ramp's (`water_ramp`), not a fall.
const FALL_MIN: usize = 3;

/// A water cell at padded (px, py, pz) with air beside it, level with it: part of a sheet of water that shows.
fn water_shows_side(p: &[BlockId], px: usize, py: usize, pz: usize) -> bool {
    is_water(p[pidx(px, py, pz)])
        && [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)]
            .iter()
            .any(|&(dx, dz)| {
                p[pidx((px as i32 + dx) as usize, py, (pz as i32 + dz) as usize)] == AIR
            })
}

/// Bit 26 of a `Mesh::water_falls` word: the sheet starts at the chunk's top and carries on in the chunk above.
pub const FALL_TOP_OPEN: u32 = 1 << 26;
/// Bit 27: the sheet reaches the chunk's bottom and carries on in the chunk below (the piece is not a foot).
pub const FALL_BOTTOM_OPEN: u32 = 1 << 27;

/// Bits 28-31 of a `Mesh::water_falls` word: which sides of the lowest falling cell are open air (+x, -x, +z, -z). The
/// app throws foam out that way, so it lands outside the sheet and not inside it.
pub const FALL_OUT_SHIFT: u32 = 28;

/// The open-air sides of the cell at padded (px, py, pz), as the four bits at `FALL_OUT_SHIFT`.
fn fall_out_mask(p: &[BlockId], px: usize, py: usize, pz: usize) -> u32 {
    [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)]
        .iter()
        .enumerate()
        .map(|(i, &(dx, dz))| {
            let n = p[pidx((px as i32 + dx) as usize, py, (pz as i32 + dz) as usize)];
            ((n == AIR) as u32) << (FALL_OUT_SHIFT + i as u32)
        })
        .sum()
}

/// The feet of the falls in a chunk (`Mesh::water_falls`): in each column, every run of at least `FALL_MIN` water
/// cells that show air beside them, one above another, ends at a foot. A fall taller than a chunk crosses chunk
/// borders: a run that starts at the chunk's top and goes on above is flagged `FALL_TOP_OPEN` (of any length, since
/// its other part is in the chunk above), and a run that goes on below the chunk is emitted as a `FALL_BOTTOM_OPEN`
/// piece, no foot. The app adds the pieces up into one fall with one foot, as tall as the whole sheet. Each ramp step
/// (`water_ramp`) is a two-cell fall too.
fn water_falls(p: &[BlockId]) -> Vec<u32> {
    let mut out = Vec::new();
    for z in 0..CS {
        for x in 0..CS {
            let (px, pz) = (x + 1, z + 1);
            let mut run = 0usize;
            let mut open_top = false;
            for y in (0..CS).rev() {
                if water_shows_side(p, px, y + 1, pz) {
                    if run == 0 {
                        open_top = y == CS - 1 && water_shows_side(p, px, CS + 1, pz);
                    }
                    run += 1;
                    continue;
                }
                if run >= FALL_MIN || (open_top && run > 0) {
                    let foot = y + 1;
                    out.push(
                        x as u32
                            | (foot as u32) << 6
                            | (z as u32) << 12
                            | (run.min(255) as u32) << 18
                            | fall_out_mask(p, px, y + 2, pz)
                            | if open_top { FALL_TOP_OPEN } else { 0 },
                    );
                }
                run = 0;
            }
            if run > 0 {
                let open = if open_top { FALL_TOP_OPEN } else { 0 };
                if !water_shows_side(p, px, 0, pz) {
                    if run >= FALL_MIN || open_top {
                        out.push(
                            x as u32
                                | (z as u32) << 12
                                | (run.min(255) as u32) << 18
                                | fall_out_mask(p, px, 1, pz)
                                | open,
                        );
                    }
                } else {
                    out.push(
                        x as u32
                            | (z as u32) << 12
                            | (run.min(255) as u32) << 18
                            | open
                            | FALL_BOTTOM_OPEN,
                    );
                }
            }
            // A ramp's step: a top cell whose corner drops under its own bottom to a lower water beside it (a river
            // stepping down, a river meeting the sea). Its foot is the lower water's top cell, two cells down.
            for y in 2..CS {
                let yp = y + 1;
                let b = p[pidx(px, yp, pz)];
                if !is_water(b) || p[pidx(px, yp + 1, pz)] != AIR {
                    continue;
                }
                let lower_beside =
                    [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)]
                        .iter()
                        .any(|&(dx, dz)| {
                            let (nx, nz) = ((px as i32 + dx) as usize, (pz as i32 + dz) as usize);
                            p[pidx(nx, yp, nz)] == AIR
                                && (is_water(p[pidx(nx, yp - 1, nz)])
                                    || (p[pidx(nx, yp - 1, nz)] == AIR
                                        && is_water(p[pidx(nx, yp - 2, nz)])))
                        });
                if !lower_beside {
                    continue;
                }
                let ramp = water_ramp_with(p, px, yp, pz, crate::block::water_surface(b), true);
                if (0..4).any(|c| (ramp >> (8 * c)) & 255 < 16) {
                    out.push(x as u32 | ((y - 1) as u32) << 6 | (z as u32) << 12 | 2 << 18);
                }
            }
        }
    }
    out
}

fn water_quads(p: &[BlockId], depth: &[u8]) -> (Vec<u64>, Vec<u32>, Vec<u32>, Vec<u32>) {
    let mut out = Vec::new();
    let mut corners = Vec::new();
    let mut depths = Vec::new();
    let mut ramps = Vec::new();
    let n = CS + 1;
    let depth_at = |gx: usize, gz: usize| depth.get(gx + gz * n).copied().unwrap_or(0) as u32;
    for y in 0..CS {
        for z in 0..CS {
            for x in 0..CS {
                let block = p[pidx(x + 1, y + 1, z + 1)];
                if !is_water(block) {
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
                    // A prop or model block (a waterfall ribbon, a channel) or a slab does not fill its cell: the water face
                    // beside it stays, as the solid faces beside such blocks do (`class_of`).
                    *open = class_of(p[pidx(n[0], n[1], n[2])]) == C_AIR;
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
                // A cell with water over it has its top at the cell's top; the column's own surface is higher still.
                let own_top = if is_water(p[pidx(x + 1, y + 2, z + 1)]) {
                    1.0
                } else {
                    crate::block::water_surface(block)
                };
                let ramp = water_ramp(p, x + 1, yp, z + 1, own_top);
                for (face, &open) in exposed.iter().enumerate() {
                    if !open {
                        continue;
                    }
                    // A side face with air beside it along the face is the outer edge of a sheet (a fall seen side-on).
                    let d = face / 2;
                    let edge = d != 1 && {
                        let a = 2 - d;
                        let mut l = [x + 1, yp, z + 1];
                        let mut r = l;
                        l[a] -= 1;
                        r[a] += 1;
                        p[pidx(l[0], l[1], l[2])] == 0 || p[pidx(r[0], r[1], r[2])] == 0
                    };
                    out.push(
                        pack(x, y, z, 1, 1, face, block) | dq << 48 | (edge as u64) << EDGE_BIT,
                    );
                    corners.push(packed);
                    depths.push(at_corner);
                    ramps.push(ramp);
                }
            }
        }
    }
    (out, corners, depths, ramps)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block::GLASS;

    /// The class rules assume glass is never a leaf, so a glass voxel is glass and not a leaf.
    #[test]
    fn open_air_beside_solid_neighbours_has_no_mesh() {
        let mut p = vec![1 as BlockId; P * P * P];
        for y in 1..=CS {
            for z in 1..=CS {
                for x in 1..=CS {
                    p[pidx(x, y, z)] = AIR;
                }
            }
        }
        let m = mesh_padded(&p);
        assert_eq!(
            (m.faces, m.quads.len(), m.water.len(), m.shaped.len()),
            (0, 0, 0, 0)
        );
        // One block of its own, in the last corner, and it is meshed again.
        p[pidx(CS, CS, CS)] = 1;
        assert!(!mesh_padded(&p).quads.is_empty() || mesh_padded(&p).faces > 0);
    }

    #[test]
    fn glass_is_not_a_leaf() {
        assert!(!is_leaf(GLASS));
    }

    // Slab ids for the tests: nothing else in the engine's tests uses 244 to 247.
    const LOW: BlockId = 244;
    const HIGH: BlockId = 245;

    fn slabs_known() {
        crate::block::mark_slab_block(LOW, Block::Stone as BlockId, crate::block::SlabHalf::Bottom);
        crate::block::mark_slab_block(HIGH, Block::Stone as BlockId, crate::block::SlabHalf::Top);
    }

    fn slab_faces(m: &Mesh) -> Vec<u64> {
        m.quads
            .iter()
            .copied()
            .filter(|q| (q >> SLAB_BIT) & 1 == 1)
            .collect()
    }

    #[test]
    fn a_lone_bottom_slab_has_six_flagged_faces_and_a_top_slab_the_other_flag() {
        slabs_known();
        let mut p = vec![0 as BlockId; P * P * P];
        p[pidx(5, 5, 5)] = LOW;
        let m = mesh_padded(&p);
        let f = slab_faces(&m);
        assert_eq!(f.len(), 6);
        assert!(f
            .iter()
            .all(|q| (q >> SLAB_TOP_BIT) & 1 == 0 && (q >> 32) & 0xffff == LOW as u64));
        assert!(f
            .iter()
            .all(|q| (q & 63, (q >> 6) & 63, (q >> 12) & 63) == (4, 4, 4)));
        let mut p = vec![0 as BlockId; P * P * P];
        p[pidx(5, 5, 5)] = HIGH;
        let f = slab_faces(&mesh_padded(&p));
        assert_eq!(f.len(), 6);
        assert!(f.iter().all(|q| (q >> SLAB_TOP_BIT) & 1 == 1));
    }

    /// Occlusion levels of a slab quad's four corners, in corner order `ca + 2 cb`.
    fn slab_levels(q: u64) -> [u8; 4] {
        let key = (q >> 48) & 0xff;
        [0, 1, 2, 3].map(|c| ((key >> (2 * c)) & 3) as u8)
    }

    #[test]
    fn a_slabs_flat_faces_darken_beside_a_wall_and_a_lone_slab_stays_open() {
        slabs_known();
        let stone = Block::Stone as BlockId;
        let top_of = |m: &Mesh| {
            *slab_faces(m)
                .iter()
                .find(|q| (**q >> 28) & 7 == 2)
                .expect("the slab's top face")
        };
        let mut p = vec![0 as BlockId; P * P * P];
        p[pidx(5, 5, 5)] = LOW;
        assert_eq!(
            slab_levels(top_of(&mesh_padded(&p))),
            [3; 4],
            "a lone slab is open"
        );
        // A wall block in the slab's own layer, beside it: the cut top (inside the cell) takes shade on that side.
        p[pidx(6, 5, 5)] = stone;
        let lv = slab_levels(top_of(&mesh_padded(&p)));
        assert!(lv.iter().any(|&l| l < 3), "the wall side darkens: {lv:?}");
        assert!(lv.contains(&3), "the far side stays open: {lv:?}");
    }

    // A shaved block (tilled dirt): a full cell with its top at 15/16. Its faces are flagged like a slab's, the top
    // face is the cut (not the cell top), and a neighbour with the same span hides the side between them.
    const SHAVED: BlockId = 250;

    #[test]
    fn a_shaved_block_is_cut_at_its_top_and_hides_its_twin_neighbour() {
        crate::block::mark_shaved_block(SHAVED, Block::Dirt as BlockId, 15);
        let info = crate::block::slab_info(SHAVED).expect("shaved");
        assert_eq!((info.lo, info.hi), (0, 15));
        let mut p = vec![0 as BlockId; P * P * P];
        p[pidx(5, 5, 5)] = SHAVED;
        let f = slab_faces(&mesh_padded(&p));
        // A lone shaved cell has six faces, like a slab.
        assert_eq!(f.len(), 6);
        assert!(f.iter().all(|q| (q >> 32) & 0xffff == SHAVED as u64));
        // Two shaved cells side by side share a face: the shared side is dropped, so 10 faces remain.
        p[pidx(6, 5, 5)] = SHAVED;
        let f = slab_faces(&mesh_padded(&p));
        assert_eq!(f.len(), 10);
    }

    #[test]
    fn slab_spans_are_unchanged_by_the_generalisation() {
        slabs_known();
        let lo = crate::block::slab_info(LOW).expect("low");
        let hi = crate::block::slab_info(HIGH).expect("high");
        assert_eq!(
            (lo.lo, lo.hi, lo.half),
            (0, 8, crate::block::SlabHalf::Bottom)
        );
        assert_eq!(
            (hi.lo, hi.hi, hi.half),
            (8, 16, crate::block::SlabHalf::Top)
        );
    }

    #[test]
    fn a_cube_beside_a_slab_still_shows_its_face_and_a_slab_hides_against_a_cube() {
        slabs_known();
        let mut p = vec![0 as BlockId; P * P * P];
        p[pidx(5, 5, 5)] = LOW;
        p[pidx(6, 5, 5)] = Block::Stone as BlockId;
        let m = mesh_padded(&p);
        // The cube's west face (-x, face 1) is kept: the slab fills only the lower half of the cell beside it.
        assert!(m
            .quads
            .iter()
            .any(|&q| (q >> SLAB_BIT) & 1 == 0 && (q >> 28) & 7 == 1 && q & 63 == 5));
        // The slab's own east face (+x, face 0) against the cube is dropped.
        let f = slab_faces(&m);
        assert_eq!(f.len(), 5);
        assert!(!f.iter().any(|q| (q >> 28) & 7 == 0));
        // Over a stone floor, the slab's underside is hidden too, and its top (the inner face) stays.
        let mut p = vec![0 as BlockId; P * P * P];
        p[pidx(5, 4, 5)] = Block::Stone as BlockId;
        p[pidx(5, 5, 5)] = LOW;
        let f = slab_faces(&mesh_padded(&p));
        assert_eq!(f.len(), 5);
        assert!(f.iter().any(|q| (q >> 28) & 7 == 2), "the top face stays");
        assert!(
            !f.iter().any(|q| (q >> 28) & 7 == 3),
            "the underside is covered"
        );
    }

    #[test]
    fn two_bottom_slabs_in_a_row_hide_the_face_between_them_but_a_top_slab_does_not() {
        slabs_known();
        let mut p = vec![0 as BlockId; P * P * P];
        p[pidx(5, 5, 5)] = LOW;
        p[pidx(6, 5, 5)] = LOW;
        assert_eq!(slab_faces(&mesh_padded(&p)).len(), 10);
        let mut p = vec![0 as BlockId; P * P * P];
        p[pidx(5, 5, 5)] = LOW;
        p[pidx(6, 5, 5)] = HIGH;
        assert_eq!(slab_faces(&mesh_padded(&p)).len(), 12);
    }

    #[test]
    fn slabs_are_not_in_the_greedy_lists_and_do_not_darken_their_neighbours() {
        slabs_known();
        assert!(!occludes(LOW));
        let mut p = vec![0 as BlockId; P * P * P];
        p[pidx(5, 5, 5)] = LOW;
        assert_eq!(class_of(LOW), C_AIR);
        let m = mesh_padded(&p);
        assert!(m.quads.iter().all(|&q| (q >> SLAB_BIT) & 1 == 1));
    }

    /// A stone floor at y = 1 with a layer of water at y = 2 over the whole chunk.
    fn floor_and_water() -> Vec<BlockId> {
        let mut p = vec![0 as BlockId; P * P * P];
        for z in 1..=CS {
            for x in 1..=CS {
                p[pidx(x, 1, z)] = Block::Stone as BlockId;
                p[pidx(x, 2, z)] = WATER;
            }
        }
        p
    }
    /// Corner counts of the water quads at one cell (position bits only; the face is ignored).
    fn corners_at(
        m: &(Vec<u64>, Vec<u32>, Vec<u32>, Vec<u32>),
        x: u64,
        y: u64,
        z: u64,
    ) -> Vec<u32> {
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
        let mut p = vec![0 as BlockId; P * P * P];
        for z in 1..=CS {
            for x in 1..=CS {
                p[pidx(x, 3, z)] = WATER;
                p[pidx(x, 1, z)] = Block::Stone as BlockId;
                if x <= 6 {
                    p[pidx(x, 2, z)] = Block::Stone as BlockId;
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

    /// A prop or model block (a waterfall ribbon, a channel) beside water does not fill the cell, so the water's faces
    /// next to it must stay: the surface under a ribbon, and the sides against a channel.
    #[test]
    fn water_keeps_its_faces_against_prop_blocks() {
        const PROP: BlockId = 61000;
        crate::block::mark_prop_block(PROP);
        let (x, y, z) = (5, 5, 5);
        let mut p = vec![0 as BlockId; P * P * P];
        p[pidx(x, y, z)] = WATER;
        let depth = vec![0u8; (CS + 1) * (CS + 1)];
        let faces = |p: &[BlockId]| water_quads(p, &depth).0.len();
        assert_eq!(faces(&p), 6, "lone water has six faces");
        // A prop above (a ribbon), and props at all four sides (channel cells).
        p[pidx(x, y + 1, z)] = PROP;
        for (dx, dz) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
            p[pidx((x as i32 + dx) as usize, y, (z as i32 + dz) as usize)] = PROP;
        }
        assert_eq!(faces(&p), 6, "props do not hide water faces");
        // A solid cube still does.
        p[pidx(x, y + 1, z)] = Block::Stone as BlockId;
        assert_eq!(faces(&p), 5, "a cube hides the face it touches");
    }

    #[test]
    fn a_shallow_cell_sees_the_deeper_water_at_its_corners() {
        // Water at the top level everywhere. Seabed at padded y = 2 for x up to 6 (depth 1 there),
        // and water one level lower beyond that (depth 2).
        let mut p = vec![0 as BlockId; P * P * P];
        for z in 1..=CS {
            for x in 1..=CS {
                p[pidx(x, 3, z)] = WATER;
                p[pidx(x, 1, z)] = Block::Stone as BlockId;
                if x <= 6 {
                    p[pidx(x, 2, z)] = Block::Stone as BlockId;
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
        let mut p = vec![0 as BlockId; P * P * P];
        for z in 1..=CS {
            for x in 1..=CS {
                p[pidx(x, 2, z)] = WATER;
            }
        }
        p[pidx(11, 2, 11)] = Block::Stone as BlockId;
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

    #[test]
    fn a_river_two_cells_over_the_sea_ramps_down_at_the_step() {
        // Sea at padded layer 2 (x 1-8), a river reach two cells higher at layers 2-4 (x 9-CS), both over stone.
        let mut p = vec![0 as BlockId; P * P * P];
        for z in 1..=CS {
            for x in 1..=CS {
                p[pidx(x, 1, z)] = Block::Stone as BlockId;
                let top = if x <= 8 { 2 } else { 4 };
                for y in 2..=top {
                    p[pidx(x, y, z)] = WATER;
                }
            }
        }
        let depth = vec![1u8; (CS + 1) * (CS + 1)];
        let m = water_quads(&p, &depth);
        let ramps_at = |x: u64, y: u64, z: u64| -> Vec<u32> {
            let at = (x & 63) | (y & 63) << 6 | (z & 63) << 12;
            m.0.iter()
                .zip(m.3.iter())
                .filter(|(&q, _)| (q & 0x3FFFF) == at && (q >> 28) & 7 == 2)
                .map(|(_, &r)| r)
                .collect()
        };
        // The river's first cell (chunk x 8, top layer 3): its -x corners drop to the sea's surface, one cell plus
        // a full cell under its bottom (sea top at padded 3.0, cell bottom at padded 4, so 0 sixteenths over 3).
        let edge = ramps_at(8, 3, 5);
        assert_eq!(edge.len(), 1);
        assert_eq!(edge[0] & 255, 0, "-x corner falls to the sea");
        assert_eq!((edge[0] >> 16) & 255, 0, "-x corner falls to the sea");
        assert_eq!((edge[0] >> 8) & 255, 255, "+x corner stays");
        // Further up the river nothing ramps, and nor does the open sea.
        assert!(ramps_at(11, 3, 5).iter().all(|&r| r == u32::MAX));
        assert!(ramps_at(3, 1, 5).iter().all(|&r| r == u32::MAX));
    }

    #[test]
    fn a_falling_column_has_one_foot_and_a_ramp_has_none() {
        let mut p = vec![0 as BlockId; P * P * P];
        // A column of water five cells tall at chunk (4, 2..=6, 4), air all round, stone under it.
        p[pidx(5, 2, 5)] = Block::Stone as BlockId;
        for y in 3..=7 {
            p[pidx(5, y, 5)] = WATER;
        }
        // Two cells of water beside air (a ramp's step) elsewhere.
        for y in 3..=4 {
            p[pidx(10, y, 10)] = WATER;
        }
        let f = water_falls(&p);
        assert_eq!(f.len(), 1);
        let (x, y, z, h) = (
            f[0] & 63,
            (f[0] >> 6) & 63,
            (f[0] >> 12) & 63,
            (f[0] >> 18) & 255,
        );
        assert_eq!((x, y, z, h), (4, 2, 4, 5));
    }

    #[test]
    fn a_fall_across_a_chunk_border_comes_in_flagged_pieces() {
        // Water in one column from padded y 2 (stone under it at 1) to the top of the padding: the sheet goes on above.
        let mut p = vec![0 as BlockId; P * P * P];
        p[pidx(5, 1, 5)] = Block::Stone as BlockId;
        for y in 2..P {
            p[pidx(5, y, 5)] = WATER;
        }
        let f = water_falls(&p);
        assert_eq!(f.len(), 1);
        assert_ne!(f[0] & FALL_TOP_OPEN, 0);
        assert_eq!(f[0] & FALL_BOTTOM_OPEN, 0);
        // The foot plane is the stone's top (local y 1), the base of the lowest falling cell.
        assert_eq!((f[0] >> 6) & 63, 1);
        // Two cells only at the top of a chunk over a lower sheet: a stub, but flagged so the app can add it up.
        let mut p = vec![0 as BlockId; P * P * P];
        p[pidx(5, P - 4, 5)] = Block::Stone as BlockId;
        for y in P - 3..P {
            p[pidx(5, y, 5)] = WATER;
        }
        let f = water_falls(&p);
        assert_eq!(f.len(), 1);
        assert_eq!((f[0] >> 18) & 255, 2);
        assert_ne!(f[0] & FALL_TOP_OPEN, 0);
        // The upper chunk's piece: water down to padded y 0, beside air all the way: a bottom piece, no foot.
        let mut p = vec![0 as BlockId; P * P * P];
        for y in 0..6 {
            p[pidx(5, y, 5)] = WATER;
        }
        let f = water_falls(&p);
        assert_eq!(f.len(), 1);
        assert_ne!(f[0] & FALL_BOTTOM_OPEN, 0);
        assert_eq!((f[0] >> 18) & 255, 5);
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
        assert!(m.water.iter().all(|&q| (q >> 48) & 255 == 3));
        assert!(m.water.iter().all(|&q| (q >> 32) & 0xffff == WATER as u64));
        // Water never enters the solid list.
        assert!(m.quads.iter().all(|&q| (q >> 32) & 0xffff != WATER as u64));
    }

    #[test]
    fn plain_mesh_has_depth_zero() {
        let m = mesh_padded(&floor_and_water());
        assert!(m.water.iter().all(|&q| (q >> 48) & 255 == 0));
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
    fn the_underside_of_a_solid_chunk_is_one_quad() {
        // A whole stone chunk over empty air (the natural floor): its bottom is one merged face, not 1024.
        let mut p = vec![Block::Stone as BlockId; P * P * P];
        for z in 0..P {
            for x in 0..P {
                p[pidx(x, 0, z)] = Block::Air as BlockId;
            }
        }
        let m = mesh_padded(&p);
        assert_eq!(m.quads.len(), 1, "{} quads", m.quads.len());
        assert_eq!(total(&m.quads), (CS * CS) as u64);
    }

    #[test]
    fn leaf_column_goes_to_cutout_only() {
        let mut p = vec![0 as BlockId; P * P * P];
        for y in 1..=3 {
            p[pidx(5, y, 5)] = Block::Leaf as BlockId;
        }
        let m = mesh_padded(&p);
        assert!(m.quads.is_empty());
        assert!(m.glass.is_empty());
        // 4 side faces x 3 high + top + bottom = 14 unit faces.
        assert_eq!(total(&m.cutout), 14);
        assert_eq!(m.faces, 14);
        assert!(m
            .cutout
            .iter()
            .all(|&q| is_leaf(((q >> 32) & 0xffff) as BlockId)));
        // The top face (+y, face 2) exists once.
        assert_eq!(m.cutout.iter().filter(|&&q| face(q) == 2).count(), 1);
    }

    #[test]
    fn leaf_beside_stone_still_draws_its_face() {
        let mut p = vec![0 as BlockId; P * P * P];
        p[pidx(5, 1, 5)] = Block::Leaf as BlockId;
        p[pidx(6, 1, 5)] = Block::Stone as BlockId;
        let m = mesh_padded(&p);
        // Leaf: 6 faces, including the one against stone (+x, face 0).
        assert_eq!(total(&m.cutout), 6);
        assert!(m.cutout.iter().any(|&q| face(q) == 0));
        // Stone: its face against the leaf is drawn too, so it shows through the leaf's holes (11 Dec).
        assert_eq!(total(&m.quads), 6);
    }

    #[test]
    fn leaf_to_leaf_hidden_and_area_matches_old_solid_total() {
        // A 4x4x4 block of mixed leaves in the open: only the outer shell is visible.
        let mut p = vec![0 as BlockId; P * P * P];
        let mut old = vec![0 as BlockId; P * P * P];
        for y in 1..=4 {
            for z in 1..=4 {
                for x in 1..=4 {
                    let b = if (x + y + z) % 2 == 0 {
                        Block::Leaf
                    } else {
                        Block::AutumnLeaf
                    } as BlockId;
                    p[pidx(x, y, z)] = b;
                    // The old mesher saw the same set as a non-leaf solid; stone stands in for it.
                    old[pidx(x, y, z)] = Block::Stone as BlockId;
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
        let mut q = vec![0 as BlockId; P * P * P];
        for y in 1..=4 {
            for z in 1..=4 {
                for x in 1..=4 {
                    q[pidx(x, y, z)] = Block::Leaf as BlockId;
                }
            }
        }
        assert_eq!(mesh_padded(&q).cutout.len(), 6);
    }

    #[test]
    fn inner_leaf_faces_only_with_the_option() {
        // 3x3x3 leaves in the open: the plain mesh has no inner list; with it, faces between leaf blocks appear.
        let mut p = vec![0 as BlockId; P * P * P];
        for y in 1..=3 {
            for z in 1..=3 {
                for x in 1..=3 {
                    p[pidx(x, y, z)] = Block::Leaf as BlockId;
                }
            }
        }
        let plain = mesh_padded(&p);
        assert!(plain.inner.is_empty());
        let m = mesh_padded_opts(&p, &[], true);
        // The outer shell is unchanged. Inner faces look at a leaf one cell out with no leaf three cells out: in a
        // block three thick that is two layers each way, each 3x3, on three axes.
        assert_eq!(total(&m.cutout), total(&plain.cutout));
        assert_eq!(total(&m.inner), 3 * 4 * 9);
        assert!(m.quads.is_empty());
    }

    #[test]
    fn single_glass_pane_gives_two_quads() {
        // A one-block-thick pane, wide in x and y, one cell in z: front and back only on the big faces.
        let mut p = vec![0 as BlockId; P * P * P];
        for x in 3..7 {
            for y in 3..7 {
                p[pidx(x, y, 5)] = Block::Glass as BlockId;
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
        let mut p = vec![0 as BlockId; P * P * P];
        for x in 3..6 {
            for y in 3..6 {
                for z in 3..6 {
                    p[pidx(x, y, z)] = Block::Glass as BlockId;
                }
            }
        }
        let m = mesh_padded(&p);
        assert_eq!(m.glass.len(), 6);
        assert_eq!(total(&m.glass), 6 * 9);
    }

    #[test]
    fn glass_beside_solid_and_water_keeps_both_faces() {
        let mut p = vec![0 as BlockId; P * P * P];
        p[pidx(5, 5, 5)] = Block::Glass as BlockId;
        p[pidx(6, 5, 5)] = Block::Stone as BlockId;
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

    const STONE: BlockId = Block::Stone as BlockId;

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
                    && (q >> 32) & 0xffff == STONE as u64
                    && q & 63 == 4
                    && (q >> 6) & 63 == 4
                    && (q >> 12) & 63 == 4
            })
            .expect("top face of the stone")
    }

    #[test]
    fn a_lone_block_has_no_occlusion() {
        let mut p = vec![0 as BlockId; P * P * P];
        p[pidx(5, 5, 5)] = STONE;
        let m = mesh_padded(&p);
        assert!(m.quads.iter().all(|&q| levels(q) == [3, 3, 3, 3]));
    }

    #[test]
    fn a_block_diagonal_above_darkens_the_two_corners_beside_it() {
        // Stone at (6, 6, 5) sits beside the top face's outside cell (5, 6, 5), on the +x side.
        let mut p = vec![0 as BlockId; P * P * P];
        p[pidx(5, 5, 5)] = STONE;
        p[pidx(6, 6, 5)] = STONE;
        let m = mesh_padded(&p);
        // Corners with cb = 1 (the +x edge) lose one level: 3, 3, 2, 2.
        assert_eq!(levels(top_face_of(&m)), [3, 3, 2, 2]);
    }

    #[test]
    fn a_crease_is_fully_dark_at_its_inner_corner() {
        // Stone on both the +x and +z sides above the face: the corner between them is fully occluded.
        let mut p = vec![0 as BlockId; P * P * P];
        p[pidx(5, 5, 5)] = STONE;
        p[pidx(6, 6, 5)] = STONE;
        p[pidx(5, 6, 6)] = STONE;
        let m = mesh_padded(&p);
        assert_eq!(levels(top_face_of(&m)), [3, 2, 2, 0]);
    }

    #[test]
    fn lanterns_are_listed_in_chunk_cells() {
        let mut p = vec![0 as BlockId; P * P * P];
        p[pidx(3, 4, 5)] = LANTERN; // chunk-local (2, 3, 4)
        p[pidx(20, 1, 20)] = LANTERN; // chunk-local (19, 0, 19)
        let m = mesh_padded(&p);
        assert_eq!(m.lamps, vec![[2, 3, 4, 14], [19, 0, 19, 14]]);
    }

    #[test]
    fn faces_with_the_same_occlusion_still_merge() {
        // A row of two stones on a floor: their top faces share every corner level, so they merge into one quad.
        let mut p = vec![0 as BlockId; P * P * P];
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
                && (q >> 32) & 0xffff == STONE as u64
                && (q & 63, (q >> 6) & 63, (q >> 12) & 63) == (4, 1, 4)
                && w * h == 2
        });
        assert!(
            covers,
            "two stones with equal occlusion merge into one quad"
        );
    }
}

#[cfg(test)]
mod blend_mesh_tests {
    use super::*;
    use crate::blend::SIDE_PX;
    use crate::block::Block;

    /// Padded chunk: stone at padded height 5 everywhere, with one grass block at (10, 5, 10). Air above.
    fn stone_floor_with_grass() -> Vec<BlockId> {
        let mut p = vec![0 as BlockId; P * P * P];
        for x in 0..P {
            for z in 0..P {
                p[pidx(x, 5, z)] = Block::Stone as BlockId;
            }
        }
        p[pidx(10, 5, 10)] = Block::Grass as BlockId;
        p
    }

    fn rank() -> Vec<u8> {
        let mut r = vec![0u8; crate::block::ID_SPACE];
        r[Block::Stone as usize] = 1;
        r[Block::Grass as usize] = 7;
        r
    }

    #[test]
    fn an_all_zero_rank_gives_the_plain_mesh_with_no_fringe() {
        let p = stone_floor_with_grass();
        let zero = vec![0u8; crate::block::ID_SPACE];
        let plain = mesh_padded_opts(&p, &[], false);
        let blended = mesh_padded_blend(&p, &[], false, &zero);
        assert_eq!(plain.quads, blended.quads);
        assert!(blended.fringe.iter().all(|&f| f == 0));
        assert_eq!(blended.fringe.len(), blended.quads.len());
    }

    // Slab ids for the blend tests (246 and 247 are used by nothing else): grass slabs, upper and lower half.
    const GRASS_HIGH: BlockId = 246;
    const GRASS_LOW: BlockId = 247;

    /// Stone tops that have a grass fringe on their +x side, at the cell (11, 5, 10).
    fn stone_fringed_by_grass(m: &Mesh) -> bool {
        let want = SIDE_PX as u64 | (Block::Grass as u64) << 12;
        (0..m.quads.len()).any(|i| {
            m.fringe[i] == want
                && (m.quads[i] >> 28) & 7 == 2
                && (m.quads[i] >> SLAB_BIT) & 1 == 0
                && (m.quads[i] & 63) as usize <= 10
        })
    }

    #[test]
    fn a_level_grass_slab_spills_onto_stone_and_a_lower_one_does_not() {
        crate::block::mark_slab_block(
            GRASS_HIGH,
            Block::Grass as BlockId,
            crate::block::SlabHalf::Top,
        );
        crate::block::mark_slab_block(
            GRASS_LOW,
            Block::Grass as BlockId,
            crate::block::SlabHalf::Bottom,
        );
        let mut r = rank();
        r[GRASS_HIGH as usize] = r[Block::Grass as usize];
        r[GRASS_LOW as usize] = r[Block::Grass as usize];
        // Grass is not in the floor here: stone cells only, with one slab beside the stone at (11, 5, 10).
        for (slab, level) in [(GRASS_HIGH, true), (GRASS_LOW, false)] {
            let mut p = vec![0 as BlockId; P * P * P];
            for x in 0..P {
                for z in 0..P {
                    p[pidx(x, 5, z)] = Block::Stone as BlockId;
                }
            }
            p[pidx(12, 5, 10)] = slab;
            let m = mesh_padded_blend(&p, &[], false, &r);
            assert_eq!(
                stone_fringed_by_grass(&m),
                level,
                "slab {slab}: level = {level}"
            );
        }
    }

    #[test]
    fn the_stone_beside_grass_carries_grass_as_its_fringe() {
        let p = stone_floor_with_grass();
        let m = mesh_padded_blend(&p, &[], false, &rank());
        assert_eq!(m.fringe.len(), m.quads.len());
        // A top quad of stone with the grass on its +x side: mask SIDE_PX, spilling block Grass.
        let want = SIDE_PX as u64 | (Block::Grass as u64) << 12;
        let hits: Vec<usize> = (0..m.quads.len())
            .filter(|&i| m.fringe[i] == want && (m.quads[i] >> 28) & 7 == 2)
            .collect();
        assert!(
            !hits.is_empty(),
            "no stone top quad carries the grass fringe"
        );
        // The fringe splits the merged stone top: the grass cell is not inside a quad that claims it.
        for &i in &hits {
            let q = m.quads[i];
            let x = (q & 63) as usize;
            let w = ((q >> 18) & 31) as usize + 1;
            assert!(
                x + w <= 10,
                "a fringed quad must end before the grass column"
            );
        }
    }

    #[test]
    fn the_stone_away_from_grass_is_unchanged_by_the_blend() {
        let p = stone_floor_with_grass();
        let m = mesh_padded_blend(&p, &[], false, &rank());
        let plain = mesh_padded_opts(&p, &[], false);
        // Blending only splits quads; it never adds or removes covered area.
        let area = |v: &[u64]| -> u64 {
            v.iter()
                .map(|q| (((q >> 18) & 31) + 1) * (((q >> 23) & 31) + 1))
                .sum()
        };
        assert_eq!(area(&m.quads), area(&plain.quads));
    }
}

#[cfg(test)]
mod blend_bench {
    use super::*;
    use crate::block::Block;

    /// Mesh cost with and without connected ground on a patchwork chunk. Run by hand:
    /// `cargo test --release -p terrane_core blend_bench -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn blend_mesh_cost() {
        let mut p = vec![0 as BlockId; P * P * P];
        for x in 0..P {
            for z in 0..P {
                p[pidx(x, 1, z)] = Block::Stone as BlockId;
                let id = match (x / 6 + z / 5) % 4 {
                    0 => Block::Grass,
                    1 => Block::Dirt,
                    2 => Block::Sand,
                    _ => Block::Path,
                };
                p[pidx(x, 2, z)] = id as BlockId;
            }
        }
        let mut r = vec![0u8; crate::block::ID_SPACE];
        r[Block::Grass as usize] = 7;
        r[Block::Dirt as usize] = 4;
        r[Block::Sand as usize] = 3;
        r[Block::Path as usize] = 2;
        r[Block::Stone as usize] = 1;
        let n = 40;
        let t0 = std::time::Instant::now();
        let mut plain = 0;
        for _ in 0..n {
            plain = std::hint::black_box(mesh_padded_opts(&p, &[], false))
                .quads
                .len();
        }
        let plain_ms = t0.elapsed().as_secs_f64() * 1000.0 / n as f64;
        let t1 = std::time::Instant::now();
        let mut blended = 0;
        for _ in 0..n {
            blended = std::hint::black_box(mesh_padded_blend(&p, &[], false, &r))
                .quads
                .len();
        }
        let blend_ms = t1.elapsed().as_secs_f64() * 1000.0 / n as f64;
        eprintln!(
            "mesh cost per chunk: plain {plain_ms:.3} ms ({plain} quads), blend {blend_ms:.3} ms ({blended} quads)"
        );
    }

    /// A source with flowing water running away from it along +x on a stone floor (padded layer 4 over floor 3).
    fn poured_row() -> Vec<BlockId> {
        let mut p = vec![0 as BlockId; P * P * P];
        for z in 0..P {
            for x in 0..P {
                p[pidx(x, 3, z)] = Block::Stone as BlockId;
            }
        }
        p[pidx(10, 4, 10)] = WATER;
        for (k, a) in [7u8, 6, 5, 4].into_iter().enumerate() {
            p[pidx(11 + k, 4, 10)] = crate::block::flow_block(a).unwrap();
        }
        p
    }

    fn top_of(m: &Mesh, x: u64) -> usize {
        (0..m.water.len())
            .find(|&i| {
                (m.water[i] >> 28) & 7 == 2
                    && (m.water[i] & 63) == x - 1
                    && ((m.water[i] >> 12) & 63) == 9
            })
            .expect("top face")
    }

    #[test]
    fn poured_water_is_marked_and_stands_on_its_own_levels() {
        let p = poured_row();
        let mut m = mesh_padded(&p);
        pour_water(&mut m, &p);
        let src = top_of(&m, 10);
        let far = top_of(&m, 14);
        assert!(
            m.water.iter().all(|q| (q >> POURED_BIT) & 1 == 1),
            "every quad is poured"
        );
        assert!(
            m.water_corners.iter().all(|&c| c == 0),
            "no shore or deeper counts"
        );
        // No corner is at the 255 no-limit byte, so a poured quad never merges away.
        assert!(m
            .water_ramps
            .iter()
            .all(|r| (0..4).all(|c| (r >> (8 * c)) & 255 != 255)));
        let height = |i: usize, c: u32| ((m.water_ramps[i] >> (8 * c)) & 255) as f32 / 16.0 - 1.0;
        // The source's corners stand higher than the end of the run, and every corner is a visible height.
        assert!(
            height(src, 0) > height(far, 3) + 0.1,
            "{} vs {}",
            height(src, 0),
            height(far, 3)
        );
        assert!(
            height(far, 3) >= 0.1,
            "an edge tapers but never sinks under its floor"
        );
    }

    #[test]
    fn poured_water_runs_down_its_own_levels_in_one_direction() {
        let p = poured_row();
        let mut m = mesh_padded(&p);
        pour_water(&mut m, &p);
        // Along the run (+x) every corner that has a way points to +x (angle code 0 or 63..) within 45 degrees.
        for x in 11..=13u64 {
            let i = top_of(&m, x);
            for c in 0..4 {
                let b = (m.water_depths[i] >> (8 * c)) & 255;
                let (strength, angle) = (b >> 6, b & 63);
                assert!(strength > 0, "water on the run moves (x {x} corner {c})");
                assert!(
                    angle <= 8 || angle >= 56,
                    "x {x} corner {c} runs the wrong way: angle {angle}"
                );
            }
        }
    }

    #[test]
    fn generated_water_is_never_poured() {
        let mut p = poured_row();
        for k in 0..4 {
            p[pidx(11 + k, 4, 10)] = WATER;
        }
        let mut m = mesh_padded(&p);
        let before = (m.water.clone(), m.water_ramps.clone());
        pour_water(&mut m, &p);
        assert_eq!(
            before,
            (m.water.clone(), m.water_ramps.clone()),
            "a row of plain sources is left alone"
        );
    }
}
