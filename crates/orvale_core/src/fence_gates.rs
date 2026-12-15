//! Fence gates of every wood: one item per wood, twelve blocks behind it.
//!
//! A gate fills the cell edge to edge along its axis: a post at each end (four voxels square, the fence's own post),
//! the leaf between them on a hinge at one post, and a latch arm on the other post that the leaf's end meets. Shut, the
//! leaf lies along the axis; open, it stands across it, against the hinge post, and the way between the latch post and
//! the leaf is clear. A fence or wall beside a gate runs its rail to the gate's post (`carpentry::connections`).
//!
//! The state is `closed` (4: axis times hinge end) then `open` (8: axis times hinge end times the side the leaf stands
//! on): `0..4 = axis * 2 + hinge`, `4..12 = 4 + axis * 4 + hinge * 2 + side`. Axis 0 runs along x, axis 1 along z;
//! hinge 0 is the low end of the axis; side 0 puts an open leaf on the high side of the cell across the axis. State 0
//! is the item and what a break drops (`StateDef::base_override`).
//!
//! The swing is `terrane_core::swing`: the world holds the new state at once and the leaf's picture turns about the
//! hinge post while the posts stand still (two swings of one cell, one at rest). Art is code, like the fences.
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
pub const STATES: usize = 12;
const IRON: Rgb = [58, 63, 85];
const BRASS: Rgb = [232, 176, 74];
/// The hinge post's width, and where the leaf starts and ends along the axis (voxels).
const POST_W: i32 = 4;
const LEAF: std::ops::Range<i32> = 4..10;

/// One gate state.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Gate {
    pub open: bool,
    /// Runs along z (else along x).
    pub z_axis: bool,
    /// The hinge post is at the high end of the axis.
    pub hinge_high: bool,
    /// An open leaf stands on the low side of the cell across the axis (else the high side).
    pub side_low: bool,
}

impl Gate {
    pub fn index(self) -> usize {
        let base = self.z_axis as usize * 2 + self.hinge_high as usize;
        if self.open {
            4 + self.z_axis as usize * 4 + self.hinge_high as usize * 2 + self.side_low as usize
        } else {
            base
        }
    }

    pub fn from_index(i: usize) -> Gate {
        if i < 4 {
            Gate {
                open: false,
                z_axis: i >= 2,
                hinge_high: i % 2 == 1,
                side_low: false,
            }
        } else {
            let j = i - 4;
            Gate {
                open: true,
                z_axis: j >= 4,
                hinge_high: (j / 2) % 2 == 1,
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

    /// The box the aim hits, and the box the body collides with (1.5 tall like a fence), as fractions of the cell.
    pub fn boxes(self) -> ([f32; 6], [f32; 6]) {
        let f = |v: i32| v as f32 / G as f32;
        // Along the axis (u) and across it (w), as ranges in voxels.
        let (u, w) = if !self.open {
            ((0, G), (6, 10))
        } else {
            let hu = if self.hinge_high {
                (G - POST_W, G)
            } else {
                (0, POST_W)
            };
            let across = if self.side_low { (0, 10) } else { (6, G) };
            // The aim covers the whole gate; the body is stopped by the hinge post and the leaf only.
            return (
                map_box(self, (0, G), across, 1.0, f),
                map_box(self, hu, across, 1.5, f),
            );
        };
        (map_box(self, u, w, 1.0, f), map_box(self, u, w, 1.5, f))
    }
}

fn map_box(g: Gate, u: (i32, i32), w: (i32, i32), h: f32, f: impl Fn(i32) -> f32) -> [f32; 6] {
    if g.z_axis {
        [f(w.0), 0.0, f(u.0), f(w.1), h, f(u.1)]
    } else {
        [f(u.0), 0.0, f(w.0), f(u.1), h, f(w.1)]
    }
}

/// The state a gate takes when set: it runs across the way the player looks, with its hinge at the end the aim fell
/// nearer to. `frac` is where the aim met the face along the gate's axis (0 to 1).
pub fn place_from_aim(look: [f32; 3], frac_x: f32, frac_z: f32) -> Gate {
    let z_axis = look[0].abs() >= look[2].abs();
    let frac = if z_axis { frac_z } else { frac_x };
    Gate {
        open: false,
        z_axis,
        hinge_high: frac >= 0.5,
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

/// The gate a use turns `id` into: shut when open; when shut, open with the leaf on the side away from `eye` (a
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
            // A player on the low side pushes the leaf to the high side.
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

/// A post whose axis-end is at `u0`, with the cap of the fence post: grain up the sides, a lighter top.
fn post(out: &mut Vec<Voxel>, u0: i32, pal: [Rgb; 3]) {
    let [base, grain, seam] = pal;
    for y in 0..G {
        for u in u0..u0 + POST_W {
            for w in 6..=9 {
                let edge = u == u0 || u == u0 + POST_W - 1 || w == 6 || w == 9;
                let c = if y == 0 {
                    seam
                } else if y >= G - 2 {
                    if edge {
                        crate::carpentry::mix(base, seam, 0.35)
                    } else {
                        crate::carpentry::mix(base, [255, 236, 200], 0.28)
                    }
                } else if edge && (u + w + y / 3) % 2 == 0 {
                    grain
                } else {
                    base
                };
                vox(out, u, y, w, c);
            }
        }
    }
}

/// What stands still and what turns, for a gate hinged at the low end of an axis running along x, shut. Voxels are
/// (u along the axis, y, w across it) as (x, y, z).
fn closed_parts(wood: usize) -> (Vec<Voxel>, Vec<Voxel>) {
    let pal = crate::carpentry::palette(wood);
    let [base, grain, seam] = pal;
    let mut fixed = Vec::new();
    post(&mut fixed, 0, pal);
    post(&mut fixed, G - POST_W, pal);
    // The latch arm: the rails' last two voxels, from the latch post toward the leaf, and a brass catch.
    for rows in crate::carpentry::RAIL_ROWS.iter() {
        for (row, &y) in rows.iter().enumerate() {
            for u in LEAF.end..G - POST_W {
                for w in 7..=8 {
                    vox(
                        &mut fixed,
                        u,
                        y,
                        w,
                        crate::carpentry::rail_colour(pal, u, row),
                    );
                }
            }
        }
    }
    for y in 8..=9 {
        for u in LEAF.end..G - POST_W {
            for w in [6, 9] {
                vox(&mut fixed, u, y, w, BRASS);
            }
        }
    }
    // The leaf: two rails, a diagonal brace between them, and iron straps at the hinge end.
    let mut leaf = Vec::new();
    for rows in crate::carpentry::RAIL_ROWS.iter() {
        for (row, &y) in rows.iter().enumerate() {
            for u in LEAF {
                for w in 7..=8 {
                    vox(
                        &mut leaf,
                        u,
                        y,
                        w,
                        crate::carpentry::rail_colour(pal, u, row),
                    );
                }
            }
        }
    }
    for (k, u) in LEAF.enumerate() {
        let y = 7 + (k as i32 * 4) / 5;
        for w in 7..=8 {
            vox(&mut leaf, u, y, w, if k % 2 == 0 { grain } else { base });
        }
    }
    // The end boards: an upright at each end of the leaf, so it reads as a frame.
    for u in [LEAF.start, LEAF.end - 1] {
        for y in 7..=10 {
            for w in 7..=8 {
                vox(&mut leaf, u, y, w, seam);
            }
        }
    }
    for u in LEAF.start..LEAF.start + 2 {
        for w in [6, 9] {
            for y in [5, 6, 11, 12] {
                vox(&mut leaf, u, y, w, IRON);
            }
        }
    }
    (fixed, leaf)
}

/// The leaf turned a quarter about the hinge post's middle onto the high side (u from the hinge, w across).
fn turned(leaf: &[Voxel]) -> Vec<Voxel> {
    leaf.iter()
        .map(|v| Voxel {
            x: (9 - v.z as i32) as u8,
            z: (v.x as i32 + 6) as u8,
            ..*v
        })
        .collect()
}

/// A part's local voxel (u, w) on the world grid of gate `g`.
fn to_world(g: Gate, v: &Voxel) -> Voxel {
    let u = if g.hinge_high {
        G - 1 - v.x as i32
    } else {
        v.x as i32
    };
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

/// The posts and the leaf of state `g` of `wood`, on the world grid: (standing still, turning).
fn pose(wood: usize, g: Gate) -> (Vec<Voxel>, Vec<Voxel>) {
    let (fixed, leaf) = closed_parts(wood);
    let leaf = if g.open { turned(&leaf) } else { leaf };
    (
        fixed.iter().map(|v| to_world(g, v)).collect(),
        leaf.iter().map(|v| to_world(g, v)).collect(),
    )
}

fn voxels(wood: usize, g: Gate) -> Vec<Voxel> {
    let (mut a, b) = pose(wood, g);
    a.extend(b);
    a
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
                collide: Some(collide),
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

/// The direction (x, z) from the hinge toward the leaf's free end in state `g`.
fn leaf_dir(g: Gate) -> [i32; 2] {
    let (along, across) = if g.z_axis {
        ([0, 1], [1, 0])
    } else {
        ([1, 0], [0, 1])
    };
    if g.open {
        let t = if g.side_low { -1 } else { 1 };
        [across[0] * t, across[1] * t]
    } else {
        let s = if g.hinge_high { -1 } else { 1 };
        [along[0] * s, along[1] * s]
    }
}

/// The picture of gate `old` of `wood` in `cell` turning to `new`: the posts standing still and the leaf turning
/// about the hinge post's middle. Take them with `door_edits::take_swings`.
pub fn swing(cell: [i32; 3], wood: usize, old: Gate, new: Gate) -> Vec<Swing> {
    let (fixed, leaf) = pose(wood, old);
    let all: HashSet<[i32; 3]> = fixed
        .iter()
        .chain(leaf.iter())
        .map(|v| [v.x as i32, v.y as i32, v.z as i32])
        .collect();
    let u = 1.0 / G as f32;
    let boxes = |part: &[Voxel]| -> Vec<SwingBox> {
        part.iter()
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
            .collect()
    };
    // The hinge post's middle: two voxels in from the axis' end, half way across.
    let pu = (if old.hinge_high {
        G - POST_W / 2
    } else {
        POST_W / 2
    }) as f32
        * u;
    let pivot = if old.z_axis { [0.5, pu] } else { [pu, 0.5] };
    // A quarter turn about +y takes (x, z) to (z, -x).
    let (d, e) = (leaf_dir(old), leaf_dir(new));
    let angle = if e == [d[1], -d[0]] {
        std::f32::consts::FRAC_PI_2
    } else {
        -std::f32::consts::FRAC_PI_2
    };
    vec![
        Swing {
            cell,
            pivot: [0.0, 0.0],
            angle: 0.0,
            boxes: boxes(&fixed),
        },
        Swing {
            cell,
            pivot,
            angle,
            boxes: boxes(&leaf),
        },
    ]
}

/// Turns the gate at `cell`: the world takes the new state at once, the old picture is queued to turn in its place
/// (`door_edits::take_swings` and `take_held`). `eye` decides which side an opening leaf swings to (away from it).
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
            let (lo, hi) = (
                v.iter().map(along).min().unwrap(),
                v.iter().map(along).max().unwrap(),
            );
            assert_eq!((lo, hi), (0, 15), "state {s} posts at both ends");
            // The middle of the doorway (a voxel column of the gap, rail height) is filled shut, empty open.
            let mid = |v: &Voxel| along(v) >= 6 && along(v) <= 9 && (5..=6).contains(&v.y);
            assert_eq!(v.iter().any(mid), !g.open, "state {s}");
            if g.open {
                // The leaf stands on its side of the cell, to the cell's edge.
                let far = v.iter().map(across).max().unwrap();
                let near = v.iter().map(across).min().unwrap();
                assert_eq!(
                    if g.side_low { near } else { far },
                    if g.side_low { 0 } else { 15 }
                );
            }
        }
    }

    #[test]
    fn the_leaf_turns_onto_its_open_pose() {
        // Turn each box centre of the shut leaf by the swing's angle about its pivot: it lands on the open leaf's voxels.
        for (s, open) in [(0, 4), (1, 6), (2, 8), (3, 10), (0, 5), (3, 11)] {
            let (shut, opened) = (Gate::from_index(s), Gate::from_index(open));
            if shut.z_axis != opened.z_axis || shut.hinge_high != opened.hinge_high {
                continue;
            }
            let sw = swing([0, 0, 0], 1, shut, opened);
            let leaf = &sw[1];
            let (c, s_) = (leaf.angle.cos(), leaf.angle.sin());
            let want: HashSet<[i32; 3]> = pose(1, opened)
                .1
                .iter()
                .map(|v| [v.x as i32, v.y as i32, v.z as i32])
                .collect();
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
                    "state {s}->{open}: {cell:?} off the open leaf"
                );
            }
        }
    }

    #[test]
    fn a_rail_meets_a_gate_only_along_its_axis() {
        let g = gate_id(0, 0); // along x
        assert!(joins(g, true));
        assert!(!joins(g, false));
        let z = gate_id(0, 2);
        assert!(joins(z, false) && !joins(z, true));
    }

    #[test]
    fn opening_swings_away_from_the_player() {
        let id = gate_id(0, 0); // along x, hinge low
        let low = toggled(id, [0, 0, 0], Some([0.5, 1.0, 0.2])).unwrap();
        assert_eq!(gate_of(low).unwrap().1.side_low, false);
        let high = toggled(id, [0, 0, 0], Some([0.5, 1.0, 0.8])).unwrap();
        assert_eq!(gate_of(high).unwrap().1.side_low, true);
        assert_eq!(toggled(low, [0, 0, 0], None), Some(id));
    }
}
