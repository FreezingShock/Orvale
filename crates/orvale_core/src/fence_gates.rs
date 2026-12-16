//! Fence gates of every wood: one item per wood, six blocks behind it.
//!
//! A gate has no posts of its own. It is two leaves that hang from the posts of the fences (or walls) on either side:
//! each leaf is the fence's own rails (same rows, same boards) running half the cell, with an upright at its free end, a
//! brace between, iron straps at the hinge and a brass catch where the two meet. Shut, the leaves meet in the middle;
//! open, both swing the same way and stand across the cell against the neighbouring posts. A fence or wall beside a gate
//! runs its rail up to the gate (`carpentry::connections`).
//!
//! The state is `closed` (2: the axis) then `open` (4: axis times the side the leaves stand on): `0..2 = axis`,
//! `2..6 = 2 + axis * 2 + side`. Axis 0 runs along x, axis 1 along z; side 0 puts open leaves on the high side of the
//! cell across the axis. State 0 is the item and what a break drops (`StateDef::base_override`).
//!
//! The swing is `terrane_core::swing`: the world holds the new state at once and the leaves' picture turns about their
//! hinges (one swing per leaf). Art is code, like the fences.
use crate::blocks::{self, FENCE_GATES};
use crate::models::GRID;
use std::collections::HashSet;
use std::sync::OnceLock;
use terrane_core::block::BlockId;
use terrane_core::fine::{Prop, Voxel};
use terrane_core::model::{Attach, StateDef};
use terrane_core::swing::{Swing, SwingBox};

type Rgb = [u8; 3];
const G: i32 = GRID as i32;
pub const STATES: usize = 6;
const IRON: Rgb = [58, 63, 85];
const BRASS: Rgb = [232, 176, 74];
/// A leaf runs from its hinge at the cell's edge this many voxels toward the middle.
const LEAF_LEN: i32 = G / 2;

/// One gate state.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Gate {
    pub open: bool,
    /// Runs along z (else along x).
    pub z_axis: bool,
    /// Open leaves stand on the low side of the cell across the axis (else the high side).
    pub side_low: bool,
}

impl Gate {
    pub fn index(self) -> usize {
        if self.open {
            2 + self.z_axis as usize * 2 + self.side_low as usize
        } else {
            self.z_axis as usize
        }
    }

    pub fn from_index(i: usize) -> Gate {
        if i < 2 {
            Gate {
                open: false,
                z_axis: i == 1,
                side_low: false,
            }
        } else {
            let j = i - 2;
            Gate {
                open: true,
                z_axis: j >= 2,
                side_low: j % 2 == 1,
            }
        }
    }

    /// The same gate shut (the side is forgotten).
    pub fn shut(self) -> Gate {
        Gate {
            open: false,
            side_low: false,
            ..self
        }
    }

    /// The box the aim hits, and the box the body collides with (1.5 tall like a fence; none when open: the leaves
    /// stand against the posts either side and leave the middle clear), as fractions of the cell.
    pub fn boxes(self) -> ([f32; 6], Option<[f32; 6]>) {
        let f = |v: i32| v as f32 / G as f32;
        let map = |u: (i32, i32), w: (i32, i32), h: f32| {
            if self.z_axis {
                [f(w.0), 0.0, f(u.0), f(w.1), h, f(u.1)]
            } else {
                [f(u.0), 0.0, f(w.0), f(u.1), h, f(w.1)]
            }
        };
        if self.open {
            let across = if self.side_low { (1, 9) } else { (7, 15) };
            (map((0, G), across, 1.0), None)
        } else {
            (map((0, G), (6, 10), 1.0), Some(map((0, G), (6, 10), 1.5)))
        }
    }
}

/// The state a gate takes when set: it runs across the way the player looks.
pub fn place_from_aim(look: [f32; 3]) -> Gate {
    Gate {
        open: false,
        z_axis: look[0].abs() >= look[2].abs(),
        side_low: false,
    }
}

// ---- the table ------------------------------------------------------------------------------------------------------

fn first_id() -> BlockId {
    static FIRST: OnceLock<BlockId> = OnceLock::new();
    *FIRST.get_or_init(|| {
        blocks::REGISTRY
            .id_of(FENCE_GATES[0].1[0])
            .expect("gate block")
    })
}

/// The block id of state `state` of wood `wood` (the gates' ids are one run, last of all).
pub fn gate_id(wood: usize, state: usize) -> BlockId {
    first_id() + (wood * STATES + state) as BlockId
}

/// Which gate a block is: its wood and its state.
#[inline]
pub fn gate_of(id: BlockId) -> Option<(usize, Gate)> {
    let i = (id as usize).checked_sub(first_id() as usize)?;
    (i < FENCE_GATES.len() * STATES).then(|| (i / STATES, Gate::from_index(i % STATES)))
}

#[inline]
pub fn is_gate(id: BlockId) -> bool {
    gate_of(id).is_some()
}

/// The item a gate drops and places: state 0 of its wood.
pub fn base_of(wood: usize) -> BlockId {
    gate_id(wood, 0)
}

/// Whether a gate in the cell a rail runs to meets it: the rail runs along x (`along_x`) or z, and a gate takes a rail
/// only at the ends of its own axis.
#[inline]
pub fn joins(id: BlockId, along_x: bool) -> bool {
    gate_of(id).is_some_and(|(_, g)| g.z_axis != along_x)
}

/// The gate a use turns `id` into: shut when open; when shut, open with the leaves on the side away from `eye` (a
/// position in blocks; `cell` is the gate's cell), or on the high side when nobody opens it.
pub fn toggled(id: BlockId, cell: [i32; 3], eye: Option<[f32; 3]>) -> Option<BlockId> {
    let (wood, g) = gate_of(id)?;
    let to = if g.open {
        g.shut()
    } else {
        let across = if g.z_axis { 0 } else { 2 };
        let player_low = eye.is_some_and(|e| e[across] - (cell[across] as f32) < 0.5);
        Gate {
            open: true,
            // A player on the low side pushes the leaves to the high side.
            side_low: eye.is_some() && !player_low,
            ..g
        }
    };
    Some(gate_id(wood, to.index()))
}

// ---- art --------------------------------------------------------------------------------------------------------------

fn vox(out: &mut Vec<Voxel>, x: i32, y: i32, z: i32, rgb: Rgb) {
    if (0..G).contains(&x) && (0..G).contains(&y) && (0..G).contains(&z) {
        out.push(Voxel {
            x: x as u8,
            y: y as u8,
            z: z as u8,
            rgb,
        });
    }
}

/// The leaf hinged at the low end of an axis running along x, shut: voxels are (u along the axis, y, w across it) as
/// (x, y, z). It carries the fence's rails on, so the boards run on unbroken from the post beside it.
fn closed_leaf(wood: usize) -> Vec<Voxel> {
    let pal = crate::carpentry::palette(wood);
    let [base, grain, seam] = pal;
    let mut leaf = Vec::new();
    for rows in crate::carpentry::RAIL_ROWS.iter() {
        for (row, &y) in rows.iter().enumerate() {
            for u in 0..LEAF_LEN {
                for w in 7..=8 {
                    // The strap at the hinge end is iron; the rest continues the fence's seams (a fence rail ends
                    // at k = 5, so the first board voxel here is k = 6).
                    let c = if u < 3 && row == 1 {
                        IRON
                    } else {
                        crate::carpentry::rail_colour(pal, u + 6, row)
                    };
                    vox(&mut leaf, u, y, w, c);
                }
            }
        }
    }
    // Between the rails: an upright at the free end, and a brace from the hinge up to it.
    let (lo, hi) = (
        crate::carpentry::RAIL_ROWS[1][2] + 1,
        crate::carpentry::RAIL_ROWS[0][0] - 1,
    );
    for u in [LEAF_LEN - 2, LEAF_LEN - 1] {
        for y in lo..=hi {
            for w in 7..=8 {
                vox(
                    &mut leaf,
                    u,
                    y,
                    w,
                    if u == LEAF_LEN - 1 { seam } else { base },
                );
            }
        }
    }
    let span = (LEAF_LEN - 3).max(1);
    for u in 1..LEAF_LEN - 2 {
        let y = lo + (u - 1) * (hi - lo) / (span - 1).max(1);
        for w in 7..=8 {
            vox(
                &mut leaf,
                u,
                y.min(hi),
                w,
                if u % 2 == 0 { grain } else { base },
            );
        }
    }
    // The brass catch on the free end's upright.
    for y in [lo + 1, lo + 2] {
        vox(&mut leaf, LEAF_LEN - 1, y, 7, BRASS);
        vox(&mut leaf, LEAF_LEN - 1, y, 8, BRASS);
    }
    leaf
}

/// The leaf turned a quarter about its hinge (the middle of the voxel row it stands in, one voxel in from the edge) onto
/// the high side: it stands across the cell, one voxel off the edge.
fn turned(leaf: &[Voxel]) -> Vec<Voxel> {
    leaf.iter()
        .filter_map(|v| {
            let (u, w) = (8 - v.z as i32, v.x as i32 + 7);
            ((0..G).contains(&u) && (0..G).contains(&w)).then_some(Voxel {
                x: u as u8,
                z: w as u8,
                ..*v
            })
        })
        .collect()
}

/// A part's local voxel (u, w) on the world grid of gate `g`; `far` is the leaf hinged at the other end.
fn to_world(g: Gate, far: bool, v: &Voxel) -> Voxel {
    let u = if far { G - 1 - v.x as i32 } else { v.x as i32 };
    let w = if g.side_low {
        G - 1 - v.z as i32
    } else {
        v.z as i32
    };
    let (x, z) = if g.z_axis { (w, u) } else { (u, w) };
    Voxel {
        x: x as u8,
        z: z as u8,
        ..*v
    }
}

/// The two leaves of state `g` of `wood` on the world grid: the low-end one, then the high-end one.
fn pose(wood: usize, g: Gate) -> [Vec<Voxel>; 2] {
    let leaf = closed_leaf(wood);
    let leaf = if g.open { turned(&leaf) } else { leaf };
    [false, true].map(|far| leaf.iter().map(|v| to_world(g, far, v)).collect())
}

fn voxels(wood: usize, g: Gate) -> Vec<Voxel> {
    pose(wood, g).concat()
}

fn sprite_name(wood: usize, state: usize) -> &'static str {
    static NAMES: OnceLock<Vec<&'static str>> = OnceLock::new();
    NAMES.get_or_init(|| {
        FENCE_GATES
            .iter()
            .flat_map(|(_, names)| names.iter())
            .map(|n| &*Box::leak(format!("model_{n}").into_boxed_str()))
            .collect()
    })[wood * STATES + state]
}

/// Every gate sprite (every wood, every state), for the sprite table.
pub fn sprites() -> Vec<(&'static str, Vec<Voxel>)> {
    let mut out = Vec::new();
    for w in 0..FENCE_GATES.len() {
        for s in 0..STATES {
            out.push((sprite_name(w, s), voxels(w, Gate::from_index(s))));
        }
    }
    out
}

/// The prop of a placed gate.
pub fn prop(block: BlockId, x: i32, y: i32, z: i32) -> Option<Prop> {
    let (wood, g) = gate_of(block)?;
    let id = crate::ground::sprites().get(sprite_name(wood, g.index()), None, 1)?;
    Some(Prop::at(x, y, z, id))
}

/// The model groups, for `model::register`: each state its own group, all breaking into the wood's item.
pub fn groups() -> Vec<Vec<StateDef>> {
    let mut out = Vec::new();
    for w in 0..FENCE_GATES.len() {
        for s in 0..STATES {
            let (aim, collide) = Gate::from_index(s).boxes();
            out.push(vec![StateDef {
                id: gate_id(w, s),
                attach: Attach::Floor,
                bounds: aim,
                collide,
                free: true,
                prop: true,
                joins: false,
                base_override: Some(base_of(w)),
            }]);
            // A gate that shuts on the body does not trap it.
            terrane_core::block::mark_soft_collider(gate_id(w, s));
        }
    }
    out
}

/// The item as held and in icons: the shut gate, upright like a fence.
pub fn item_voxels(wood: usize) -> Vec<Voxel> {
    voxels(wood, Gate::from_index(0))
}

// ---- the swing --------------------------------------------------------------------------------------------------------

/// The direction (x, z) from a hinge toward the leaf's free end in state `g`; `far` is the high-end leaf.
fn leaf_dir(g: Gate, far: bool) -> [i32; 2] {
    let (along, across) = if g.z_axis {
        ([0, 1], [1, 0])
    } else {
        ([1, 0], [0, 1])
    };
    if g.open {
        let t = if g.side_low { -1 } else { 1 };
        [across[0] * t, across[1] * t]
    } else {
        let s = if far { -1 } else { 1 };
        [along[0] * s, along[1] * s]
    }
}

/// The picture of gate `old` of `wood` in `cell` turning to `new`: two leaves, each turning about its hinge. Take them
/// with `door_edits::take_swings`.
pub fn swing(cell: [i32; 3], wood: usize, old: Gate, new: Gate) -> Vec<Swing> {
    let leaves = pose(wood, old);
    let u = 1.0 / G as f32;
    let mut out = Vec::new();
    for (far, leaf) in leaves.iter().enumerate() {
        let far = far == 1;
        let all: HashSet<[i32; 3]> = leaf
            .iter()
            .map(|v| [v.x as i32, v.y as i32, v.z as i32])
            .collect();
        let boxes = leaf
            .iter()
            .map(|v| {
                let p = [v.x as i32, v.y as i32, v.z as i32];
                let mut faces = 0u8;
                for (f, n) in [
                    [1, 0, 0],
                    [-1, 0, 0],
                    [0, 1, 0],
                    [0, -1, 0],
                    [0, 0, 1],
                    [0, 0, -1],
                ]
                .iter()
                .enumerate()
                {
                    if !all.contains(&[p[0] + n[0], p[1] + n[1], p[2] + n[2]]) {
                        faces |= 1 << f;
                    }
                }
                let min = [p[0] as f32 * u, p[1] as f32 * u, p[2] as f32 * u];
                SwingBox {
                    min,
                    max: [min[0] + u, min[1] + u, min[2] + u],
                    rgb: v.rgb,
                    faces,
                }
            })
            .collect();
        // The hinge: one voxel in from the cell's edge, half way across.
        let pu = (if far { G - 1 } else { 1 }) as f32 * u;
        let pivot = if old.z_axis { [0.5, pu] } else { [pu, 0.5] };
        // A quarter turn about +y takes (x, z) to (z, -x).
        let (d, e) = (leaf_dir(old, far), leaf_dir(new, far));
        let angle = if e == [d[1], -d[0]] {
            std::f32::consts::FRAC_PI_2
        } else {
            -std::f32::consts::FRAC_PI_2
        };
        out.push(Swing {
            cell,
            pivot,
            angle,
            boxes,
        });
    }
    out
}

/// Turns the gate at `cell`: the world takes the new state at once, the old picture is queued to turn in its place
/// (`door_edits::take_swings` and `take_held`). `eye` decides which side opening leaves swing to (away from it).
pub fn toggle(
    world: &mut terrane_core::world::World,
    remesh: &mut dyn FnMut([i32; 3]),
    cell: [i32; 3],
    eye: Option<[f32; 3]>,
) -> Option<[i32; 3]> {
    let old = world.get_block(cell[0], cell[1], cell[2]);
    let (wood, was) = gate_of(old)?;
    let to = toggled(old, cell, eye)?;
    let (_, now) = gate_of(to)?;
    crate::door_edits::queue(swing(cell, wood, was, now), cell);
    world.set_block(cell[0], cell[1], cell[2], to);
    remesh(cell);
    Some(cell)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_indices_round_trip() {
        for i in 0..STATES {
            assert_eq!(Gate::from_index(i).index(), i);
        }
    }

    #[test]
    fn every_state_is_a_block_that_breaks_into_state_zero() {
        for w in 0..FENCE_GATES.len() {
            for s in 0..STATES {
                let id = gate_id(w, s);
                assert_eq!(blocks::REGISTRY.id_of(FENCE_GATES[w].1[s]), Some(id));
                assert_eq!(gate_of(id), Some((w, Gate::from_index(s))));
                assert!(!voxels(w, Gate::from_index(s)).is_empty());
            }
        }
        assert_eq!(gate_of(gate_id(0, 0) - 1), None);
    }

    #[test]
    fn shut_gates_span_the_cell_and_open_ones_clear_the_way() {
        for s in 0..STATES {
            let g = Gate::from_index(s);
            let v = voxels(3, g);
            let along = |v: &Voxel| if g.z_axis { v.z } else { v.x };
            let across = |v: &Voxel| if g.z_axis { v.x } else { v.z };
            // The middle of the doorway at rail height is filled shut and empty open.
            let mid = |v: &Voxel| (6..=9).contains(&along(v)) && (4..=6).contains(&v.y);
            assert_eq!(v.iter().any(mid), !g.open, "state {s}");
            if g.open {
                // Both leaves stand on the chosen side, inside the cell, never across the middle.
                let (lo, hi) = (
                    v.iter().map(across).min().unwrap(),
                    v.iter().map(across).max().unwrap(),
                );
                assert!(
                    if g.side_low {
                        (1, 8) == (lo, hi)
                    } else {
                        (7, 14) == (lo, hi)
                    },
                    "state {s}: {lo}..{hi}"
                );
                assert!(
                    v.iter().all(|v| along(v) <= 1 || along(v) >= 14),
                    "state {s}"
                );
            } else {
                assert!(v.iter().any(|v| along(v) == 0) && v.iter().any(|v| along(v) == 15));
            }
        }
    }

    #[test]
    fn both_leaves_turn_onto_their_open_pose_the_same_way() {
        for (shut, open) in [(0, 2), (0, 3), (1, 4), (1, 5)] {
            let (shut, opened) = (Gate::from_index(shut), Gate::from_index(open));
            let sw = swing([0, 0, 0], 1, shut, opened);
            assert_eq!(sw.len(), 2);
            let want = pose(1, opened);
            for (n, leaf) in sw.iter().enumerate() {
                let want: HashSet<[i32; 3]> = want[n]
                    .iter()
                    .map(|v| [v.x as i32, v.y as i32, v.z as i32])
                    .collect();
                let (c, s_) = (leaf.angle.cos(), leaf.angle.sin());
                for b in &leaf.boxes {
                    let mid = [0, 1, 2].map(|a| (b.min[a] + b.max[a]) * 0.5);
                    let (rx, rz) = (mid[0] - leaf.pivot[0], mid[2] - leaf.pivot[1]);
                    let x = leaf.pivot[0] + rx * c + rz * s_;
                    let z = leaf.pivot[1] - rx * s_ + rz * c;
                    let cell = [
                        (x * 16.0).floor() as i32,
                        (mid[1] * 16.0).floor() as i32,
                        (z * 16.0).floor() as i32,
                    ];
                    assert!(
                        want.contains(&cell),
                        "{shut:?}->{opened:?} leaf {n}: {cell:?} off the open pose"
                    );
                }
            }
        }
    }

    #[test]
    fn a_rail_meets_a_gate_only_along_its_axis() {
        assert!(joins(gate_id(0, 0), true) && !joins(gate_id(0, 0), false));
        assert!(joins(gate_id(0, 1), false) && !joins(gate_id(0, 1), true));
    }

    #[test]
    fn opening_swings_away_from_the_player() {
        let id = gate_id(0, 0); // along x
        let low = toggled(id, [0, 0, 0], Some([0.5, 1.0, 0.2])).unwrap();
        assert!(!gate_of(low).unwrap().1.side_low);
        let high = toggled(id, [0, 0, 0], Some([0.5, 1.0, 0.8])).unwrap();
        assert!(gate_of(high).unwrap().1.side_low);
        assert_eq!(toggled(low, [0, 0, 0], None), Some(id));
    }
}
