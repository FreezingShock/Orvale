//! Connected ground. On a block's top face, a neighbour of a higher-ranked ground block spills a ragged fringe over
//! it, so a patch of grass reads as one surface meeting sand or dirt. This module only finds where the fringe goes:
//! the mesher packs the result per quad, and the shader draws it. The ranks come from the game (one byte per block
//! id, 0 = never blends); with an all-zero table nothing spills, so the engine's output is unchanged.
use crate::block::{Block, BlockId};
use crate::mesh::pidx;

/// Bits 0-3 of a fringe mask: the side the spilling neighbour is on. 0 = +x, 1 = -x, 2 = +z, 3 = -z.
pub const SIDE_PX: u8 = 1 << 0;
pub const SIDE_NX: u8 = 1 << 1;
pub const SIDE_PZ: u8 = 1 << 2;
pub const SIDE_NZ: u8 = 1 << 3;
/// Bits 4-7: a corner where only the diagonal cell spills and neither side beside it does. 4 = (+x,+z), 5 = (-x,+z),
/// 6 = (+x,-z), 7 = (-x,-z).
pub const CORNER_PXPZ: u8 = 1 << 4;
pub const CORNER_NXPZ: u8 = 1 << 5;
pub const CORNER_PXNZ: u8 = 1 << 6;
pub const CORNER_NXNZ: u8 = 1 << 7;

/// Where a top face's fringe is drawn, and whose pattern it borrows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fringe {
    /// Side and corner bits (`SIDE_*`, `CORNER_*`). Zero means the face is plain.
    pub mask: u8,
    /// The pattern the fringe shows on the U-axis edges (+x and -x sides) and on corners: the highest-ranked of those
    /// spillers, or the best corner when no U side spills. Meaningful only when `mask != 0`.
    pub from: BlockId,
    /// The pattern on the V-axis edges (+z and -z sides), so an edge takes its own neighbour's colour. Zero when no V
    /// side spills.
    pub from_v: BlockId,
    /// Which source each edge reads: bit n set means slot n takes `from_v`, clear means `from`. Slots: 0 = +x, 1 = -x,
    /// 2 = +z, 3 = -z; a corner reads the slot of the side `CORNER_SLOT` names.
    pub sel: u8,
}

impl Fringe {
    pub const NONE: Fringe = Fringe {
        mask: 0,
        from: 0,
        from_v: 0,
        sel: 0,
    };
}

/// In-plane axes of a face with normal along axis `d` (0 = x, 1 = y, 2 = z): the first axis is `u`, the second `v`.
/// They match the shader's texel grid (shader.wgsl `fringe_over`): x faces run along z and y, y faces along x and z,
/// z faces along x and y.
const U_AXIS: [usize; 3] = [2, 0, 0];
const V_AXIS: [usize; 3] = [1, 2, 1];

/// The grass-type blocks: their sides carry dirt along the bottom edge, so they never spill down a side face.
fn is_grass(id: BlockId) -> bool {
    [
        Block::Grass,
        Block::ForestGrass,
        Block::OliveGrass,
        Block::PineGrass,
        Block::WornGrass,
    ]
    .iter()
    .any(|&b| b as BlockId == id)
}

/// The side slot a corner borrows its source from: one of the two sides beside it (never one that spills, since a corner
/// is only named when both are quiet). Indexed like the corner bits 4 to 7: (+x,+z), (-x,+z), (+x,-z), (-x,-z).
pub const CORNER_SLOT: [usize; 4] = [2, 1, 0, 3];

/// The fringe word the mesher stores per quad (40 bits): the mask in bits 0-7, the source selector in bits 8-11, the
/// source A block in bits 12-25 and the source B block in bits 26-39 (ids below 16384; a higher id draws no spill).
pub fn pack_word(f: Fringe) -> u64 {
    if f.mask == 0 {
        return 0;
    }
    f.mask as u64 | (f.sel as u64) << 8 | (f.from as u64) << 12 | (f.from_v as u64) << 26
}

/// The two in-plane axes of a face with normal along `d`, in blend's own naming: the `PX`/`NX` bits run along the
/// first, `PZ`/`NZ` along the second. The app samples the spilling cell's colour along these axes.
pub fn spill_axes(d: usize) -> (usize, usize) {
    (U_AXIS[d], V_AXIS[d])
}

/// The fringe on the top face of the block at padded cell (x, y, z) (see `mesh::pidx`). The caller only asks for
/// exposed top faces. `rank[id]` is the block's blend rank: a neighbour spills when its rank is strictly higher than the
/// block's own, so equal ranks never fight and the top-ranked block always keeps its surface.
pub fn top_fringe(p: &[BlockId], rank: &[u8], x: usize, y: usize, z: usize) -> Fringe {
    face_fringe(p, rank, [x, y, z], 1)
}

/// The fringe on the exposed face of the block at padded cell `c` whose normal is along axis `d`. Its neighbours are the
/// cells beside it in the face's own plane, so a side or bottom face blends with the blocks next to it as a top does.
pub fn face_fringe(p: &[BlockId], rank: &[u8], c: [usize; 3], d: usize) -> Fringe {
    let own = p[pidx(c[0], c[1], c[2])];
    let own_rank = rank[own as usize];
    if own_rank == 0 {
        return Fringe::NONE;
    }
    let (ua, va) = (U_AXIS[d], V_AXIS[d]);
    // The cell at (du, dv) in the face's plane.
    let at = |du: isize, dv: isize| {
        let mut q = [c[0] as isize, c[1] as isize, c[2] as isize];
        q[ua] += du;
        q[va] += dv;
        p[pidx(q[0] as usize, q[1] as usize, q[2] as usize)]
    };
    // Slabs share their base block's rank (the game's table), but only the flat tops that sit at the same height blend:
    // a top face beside a block whose top is level with it. Side and bottom faces ignore slabs.
    let top_of = |id: BlockId| crate::block::slab_info(id).map_or(16u8, |s| s.hi);
    let own_top = if d == 1 { top_of(own) } else { 16 };
    let spills = |id: BlockId| {
        rank[id as usize] > own_rank
            && id < 1 << 14
            // Stairs take a spill on their top but never give one: their top is level with a neighbour only on part of
            // the edge, which the cell-wide band cannot follow.
            && !crate::block::is_prop_block(id)
            && if d == 1 {
                top_of(id) == own_top
            } else {
                !crate::block::is_slab(id)
            }
    };
    // On a top face the spiller must show its own top at this height: a ground block (rank > 0) over the neighbour
    // means its surface is higher up, so the face is beside a wall, not beside a patch of grass, and gets no spill.
    let covered = |du: isize, dv: isize| {
        d == 1
            && c[1] + 1 < crate::mesh::P
            && rank[p[pidx(
                (c[0] as isize + du) as usize,
                c[1] + 1,
                (c[2] as isize + dv) as usize,
            )] as usize]
                > 0
    };
    // A side face takes no grass spill from the block above or below: a grass side has dirt along its bottom edge, so
    // green from above would sit on the dirt with nothing under it. Other blocks above or below do spill, since their
    // side at the shared edge is what the face shows (a path above gravel shows the path's side pattern).
    let beside_only = d != 1;
    let mut mask = 0u8;
    // Each named edge has its own spiller. Edges are keyed by a side slot (PX 0, NX 1, PZ 2, NZ 3); a corner borrows the
    // slot of one adjacent side, which is free because a corner is only named when both its sides are not spilling.
    let mut edge: [Option<(u8, BlockId)>; 4] = [None; 4];
    let sides = [
        (1isize, 0isize, SIDE_PX, 0usize),
        (-1, 0, SIDE_NX, 1),
        (0, 1, SIDE_PZ, 2),
        (0, -1, SIDE_NZ, 3),
    ];
    for &(du, dv, bit, slot) in &sides {
        let id = at(du, dv);
        if beside_only && dv != 0 && is_grass(id) {
            continue;
        }
        if spills(id) && !covered(du, dv) {
            mask |= bit;
            edge[slot] = Some((rank[id as usize], base_of(id)));
        }
    }
    // Corners: only when the diagonal spills and both sides beside it do not, so a corner never doubles an edge.
    let corners = [
        (1isize, 1isize, CORNER_PXPZ, SIDE_PX | SIDE_PZ, 2usize),
        (-1, 1, CORNER_NXPZ, SIDE_NX | SIDE_PZ, 1),
        (1, -1, CORNER_PXNZ, SIDE_PX | SIDE_NZ, 0),
        (-1, -1, CORNER_NXNZ, SIDE_NX | SIDE_NZ, 3),
    ];
    for &(du, dv, bit, sides_bit, slot) in &corners {
        let id = at(du, dv);
        if beside_only && dv != 0 && is_grass(id) {
            continue;
        }
        if spills(id) && !covered(du, dv) && mask & sides_bit == 0 {
            mask |= bit;
            edge[slot] = Some((rank[id as usize], base_of(id)));
        }
    }
    // The word holds two sources, so a face can draw at most two kinds of spiller. With three or four kinds around it
    // (a mosaic of stone, gravel, cobble and dirt), keep the two highest-ranked kinds and leave the other edges hard:
    // a hard edge is plain, where a borrowed source draws the wrong block's colour on that side (13 Dec, Nate).
    let mut kept: [Option<BlockId>; 2] = [None; 2];
    let mut order: Vec<(u8, BlockId)> = edge.iter().flatten().map(|&(r, id)| (r, id)).collect();
    order.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    for (_, id) in order {
        if kept.contains(&Some(id)) {
            continue;
        }
        if let Some(slot) = kept.iter_mut().find(|k| k.is_none()) {
            *slot = Some(id);
        }
    }
    for slot in 0..4 {
        if let Some((_, id)) = edge[slot] {
            if !kept.contains(&Some(id)) {
                edge[slot] = None;
                mask &= !(1 << slot);
                for (k, &cs) in CORNER_SLOT.iter().enumerate() {
                    if cs == slot {
                        mask &= !(1 << (4 + k));
                    }
                }
            }
        }
    }
    if mask == 0 {
        return Fringe::NONE;
    }
    // Two sources per face: A is the highest-ranked spiller, B the highest of the others. Every edge draws its own
    // block when that is A or B; a third kind (rare) borrows B. The selector says which source each slot reads.
    let mut best: Option<(u8, BlockId)> = None;
    for e in edge.iter().flatten() {
        if best.is_none_or(|(r, _)| e.0 > r) {
            best = Some(*e);
        }
    }
    let a = best.map_or(0, |(_, id)| id);
    let mut second: Option<(u8, BlockId)> = None;
    for e in edge.iter().flatten() {
        if e.1 != a && second.is_none_or(|(r, _)| e.0 > r) {
            second = Some(*e);
        }
    }
    let b = second.map_or(0, |(_, id)| id);
    let mut sel = 0u8;
    for (slot, e) in edge.iter().enumerate() {
        if let Some((_, id)) = e {
            if *id != a {
                sel |= 1 << slot;
            }
        }
    }
    Fringe {
        mask,
        from: a,
        from_v: b,
        sel,
    }
}

/// A slab spills with its base block's pattern.
fn base_of(id: BlockId) -> BlockId {
    crate::block::slab_info(id).map_or(id, |s| s.base)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block::{Block, ID_SPACE};
    use crate::mesh::P;

    const STONE: u8 = 1;
    const GRASS: u8 = 3;

    fn rank_table() -> Vec<u8> {
        let mut r = vec![0u8; ID_SPACE];
        r[Block::Stone as usize] = STONE;
        r[Block::Grass as usize] = GRASS;
        r[Block::Gravel as usize] = 2;
        r[Block::Path as usize] = 5;
        r
    }

    /// Air over every cell above layer `y`, so the tops at that height are exposed.
    fn open_sky(p: &mut [BlockId], y: usize) {
        for yy in y + 1..P {
            for xx in 0..P {
                for zz in 0..P {
                    p[pidx(xx, yy, zz)] = 0;
                }
            }
        }
    }

    /// A padded chunk of stone with one grass block at the given padded cell.
    fn stone_with_grass(x: usize, y: usize, z: usize) -> Vec<BlockId> {
        let mut p = vec![Block::Stone as BlockId; P * P * P];
        p[pidx(x, y, z)] = Block::Grass as BlockId;
        // Open sky over the whole layer, so every top at this height is exposed.
        for yy in y + 1..P {
            for xx in 0..P {
                for zz in 0..P {
                    p[pidx(xx, yy, zz)] = 0;
                }
            }
        }
        p
    }

    #[test]
    fn a_grass_block_with_ground_above_it_spills_nothing_onto_a_lower_top() {
        // Stone top at y = 4, grass beside it at y = 4 but covered by a stone block at y = 5: a wall, not a patch.
        let mut p = stone_with_grass(5, 4, 4);
        p[pidx(5, 5, 4)] = Block::Stone as BlockId;
        assert_eq!(top_fringe(&p, &rank_table(), 4, 4, 4), Fringe::NONE);
    }

    #[test]
    fn a_plain_grass_block_with_no_higher_neighbour_has_no_fringe() {
        let p = vec![Block::Grass as BlockId; P * P * P];
        assert_eq!(top_fringe(&p, &rank_table(), 4, 4, 4), Fringe::NONE);
    }

    #[test]
    fn an_all_zero_table_never_spills() {
        let p = stone_with_grass(4, 4, 4);
        let zero = vec![0u8; ID_SPACE];
        assert_eq!(top_fringe(&p, &zero, 5, 4, 4), Fringe::NONE);
    }

    #[test]
    fn a_lower_ranked_neighbour_does_not_spill_onto_a_higher_one() {
        // Grass (rank 3) with stone (rank 1) all round: the stone cannot spill onto the grass, so the grass face is plain.
        let p = stone_with_grass(4, 4, 4);
        assert_eq!(top_fringe(&p, &rank_table(), 4, 4, 4), Fringe::NONE);
    }

    #[test]
    fn grass_beside_stone_spills_onto_the_stone_on_the_side_it_touches() {
        // Stone (rank 1) face at (4,4,4) with grass (rank 3) to its +x side: the grass spills onto the stone.
        let mut q = vec![Block::Stone as BlockId; P * P * P];
        open_sky(&mut q, 4);
        q[pidx(5, 4, 4)] = Block::Grass as BlockId;
        let f = top_fringe(&q, &rank_table(), 4, 4, 4);
        assert_eq!(f.mask, SIDE_PX);
        assert_eq!(f.from, Block::Grass as BlockId);
    }

    #[test]
    fn a_diagonal_spill_is_a_corner_only_when_its_sides_are_plain() {
        let mut q = vec![Block::Stone as BlockId; P * P * P];
        open_sky(&mut q, 4);
        q[pidx(5, 4, 5)] = Block::Grass as BlockId;
        let f = top_fringe(&q, &rank_table(), 4, 4, 4);
        assert_eq!(f.mask, CORNER_PXPZ);
        // Once a side neighbour is also grass, the corner is covered by that side and is not set again.
        q[pidx(5, 4, 4)] = Block::Grass as BlockId;
        let g = top_fringe(&q, &rank_table(), 4, 4, 4);
        assert_eq!(g.mask, SIDE_PX);
    }

    #[test]
    fn the_highest_ranked_spiller_is_the_one_drawn() {
        let mut q = vec![Block::Stone as BlockId; P * P * P];
        open_sky(&mut q, 4);
        let mut r = rank_table();
        r[Block::Dirt as usize] = 2;
        q[pidx(3, 4, 4)] = Block::Dirt as BlockId; // rank 2 spills onto stone (rank 1)
        q[pidx(5, 4, 4)] = Block::Grass as BlockId; // rank 3 spills too and wins
        let f = top_fringe(&q, &r, 4, 4, 4);
        assert_eq!(f.from, Block::Grass as BlockId);
        assert_eq!(f.mask, SIDE_PX | SIDE_NX);
    }

    #[test]
    fn each_edge_keeps_its_own_neighbour_when_two_sides_spill() {
        // Stone top face with gravel on +x (the U edge) and grass on +z (the V edge): each edge keeps its own pattern.
        let mut q = vec![Block::Stone as BlockId; P * P * P];
        open_sky(&mut q, 4);
        q[pidx(5, 4, 4)] = Block::Gravel as BlockId;
        q[pidx(4, 4, 5)] = Block::Grass as BlockId;
        let f = face_fringe(&q, &rank_table(), [4, 4, 4], 1);
        assert_eq!(f.mask & (SIDE_PX | SIDE_PZ), SIDE_PX | SIDE_PZ);
        assert_eq!(source(&f, 0), Block::Gravel as BlockId);
        assert_eq!(source(&f, 2), Block::Grass as BlockId);
    }

    /// The block the edge in `slot` (0 = +x, 1 = -x, 2 = +z, 3 = -z) draws.
    fn source(f: &Fringe, slot: usize) -> BlockId {
        if f.sel >> slot & 1 == 1 {
            f.from_v
        } else {
            f.from
        }
    }

    #[test]
    fn opposite_sides_with_different_neighbours_each_draw_their_own() {
        // Stone with grass on +x and gravel on -x: the -x edge must not wear grass (the bug Nate saw on 13 Dec).
        let mut q = vec![Block::Stone as BlockId; P * P * P];
        open_sky(&mut q, 4);
        q[pidx(5, 4, 4)] = Block::Grass as BlockId;
        q[pidx(3, 4, 4)] = Block::Gravel as BlockId;
        let f = top_fringe(&q, &rank_table(), 4, 4, 4);
        assert_eq!(f.mask, SIDE_PX | SIDE_NX);
        assert_eq!(source(&f, 0), Block::Grass as BlockId);
        assert_eq!(source(&f, 1), Block::Gravel as BlockId);
        // And the same on the z axis, with the roles swapped.
        let mut q = vec![Block::Stone as BlockId; P * P * P];
        open_sky(&mut q, 4);
        q[pidx(4, 4, 5)] = Block::Gravel as BlockId;
        q[pidx(4, 4, 3)] = Block::Grass as BlockId;
        let f = top_fringe(&q, &rank_table(), 4, 4, 4);
        assert_eq!(source(&f, 2), Block::Gravel as BlockId);
        assert_eq!(source(&f, 3), Block::Grass as BlockId);
    }

    #[test]
    fn a_side_face_takes_its_in_plane_neighbours() {
        // A stone x-face: its plane runs along z and y, so grass at +z is the +u side (SIDE_PX).
        let mut q = vec![Block::Stone as BlockId; P * P * P];
        open_sky(&mut q, 4);
        q[pidx(4, 4, 5)] = Block::Grass as BlockId;
        let f = face_fringe(&q, &rank_table(), [4, 4, 4], 0);
        assert_eq!(f.mask, SIDE_PX);
        assert_eq!(f.from, Block::Grass as BlockId);
        // The same grass seen from the x-face direction only counts when it lies in that plane.
        let g = face_fringe(&q, &rank_table(), [4, 4, 4], 2);
        assert_eq!(g.mask, 0);
    }

    #[test]
    fn a_side_face_takes_no_spill_from_the_block_above_or_below() {
        // Grass above a stone x-face: the grass sits in the face's plane along y, so it must not spill down the side.
        let mut q = vec![Block::Stone as BlockId; P * P * P];
        open_sky(&mut q, 4);
        q[pidx(4, 5, 4)] = Block::Grass as BlockId;
        let above = face_fringe(&q, &rank_table(), [4, 4, 4], 0);
        assert_eq!(above.mask, 0);
        let mut r = vec![Block::Stone as BlockId; P * P * P];
        r[pidx(4, 3, 4)] = Block::Grass as BlockId;
        assert_eq!(face_fringe(&r, &rank_table(), [4, 4, 4], 0).mask, 0);
    }

    #[test]
    fn a_path_above_gravel_spills_down_the_side_face() {
        // A stepped edge: the path stands one block above the gravel. Its side is the shared edge, so it spills.
        let mut q = vec![Block::Gravel as BlockId; P * P * P];
        q[pidx(4, 5, 4)] = Block::Path as BlockId;
        let f = face_fringe(&q, &rank_table(), [4, 4, 4], 0);
        assert_ne!(f.mask, 0);
        assert_eq!(f.from, Block::Path as BlockId);
    }

    /// Stress: a 14 x 14 layer of seven ground blocks laid out pseudo-randomly. Every named side must draw the block that
    /// is actually on that side, and every corner the block on its diagonal. Counts the faces that need three or more
    /// kinds of spiller (the word holds two sources, so the third borrows B).
    #[test]
    fn dense_mixed_ground_draws_each_edge_from_its_own_neighbour() {
        let mut r = vec![0u8; ID_SPACE];
        let kinds = [
            (Block::Stone, 1u8),
            (Block::Gravel, 2),
            (Block::Cobble, 3),
            (Block::Sand, 4),
            (Block::Path, 5),
            (Block::Dirt, 6),
            (Block::Grass, 7),
        ];
        for (b, k) in kinds {
            r[b as usize] = k;
        }
        let mut seed = 0x2545F491u32;
        let mut next = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 16) as usize
        };
        let (mut wrong, mut overloaded, mut faces) = (0, 0, 0);
        for _round in 0..40 {
            let mut p = vec![0 as BlockId; P * P * P];
            for x in 0..P {
                for z in 0..P {
                    for y in 0..=4 {
                        p[pidx(x, y, z)] = kinds[next() % kinds.len()].0 as BlockId;
                    }
                }
            }
            for x in 2..P - 2 {
                for z in 2..P - 2 {
                    let f = top_fringe(&p, &r, x, 4, z);
                    if f.mask == 0 {
                        continue;
                    }
                    faces += 1;
                    let at = |dx: isize, dz: isize| {
                        p[pidx((x as isize + dx) as usize, 4, (z as isize + dz) as usize)]
                    };
                    let own = r[at(0, 0) as usize];
                    let sides = [
                        (1, 0, SIDE_PX, 0),
                        (-1, 0, SIDE_NX, 1),
                        (0, 1, SIDE_PZ, 2),
                        (0, -1, SIDE_NZ, 3),
                    ];
                    let mut kinds_seen = Vec::new();
                    for (dx, dz, bit, slot) in sides {
                        let n = at(dx, dz);
                        assert!(
                            f.mask & bit == 0 || r[n as usize] > own,
                            "mask bit for side {slot} without a spiller"
                        );
                        if f.mask & bit != 0 {
                            if !kinds_seen.contains(&n) {
                                kinds_seen.push(n);
                            }
                        }
                    }
                    let corners = [
                        (1, 1, CORNER_PXPZ),
                        (-1, 1, CORNER_NXPZ),
                        (1, -1, CORNER_PXNZ),
                        (-1, -1, CORNER_NXNZ),
                    ];
                    for (dx, dz, bit) in corners {
                        let n = at(dx, dz);
                        if f.mask & bit != 0 && !kinds_seen.contains(&n) {
                            kinds_seen.push(n);
                        }
                    }
                    if kinds_seen.len() > 2 {
                        overloaded += 1;
                    }
                    for (dx, dz, bit, slot) in sides {
                        if f.mask & bit != 0 && source(&f, slot) != at(dx, dz) {
                            wrong += 1;
                        }
                    }
                    let cs = [
                        (1, 1, CORNER_PXPZ, 0),
                        (-1, 1, CORNER_NXPZ, 1),
                        (1, -1, CORNER_PXNZ, 2),
                        (-1, -1, CORNER_NXNZ, 3),
                    ];
                    for (dx, dz, bit, k) in cs {
                        if f.mask & bit != 0 && source(&f, CORNER_SLOT[k]) != at(dx, dz) {
                            wrong += 1;
                        }
                    }
                }
            }
        }
        eprintln!("blend stress: {faces} fringed faces, {overloaded} with 3+ spiller kinds, {wrong} edges drawn from the wrong block");
        assert_eq!(wrong, 0);
    }
}
