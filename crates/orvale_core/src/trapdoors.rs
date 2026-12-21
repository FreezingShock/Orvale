//! Trapdoors of every wood: one item per wood, sixteen blocks behind it.
//!
//! A trapdoor is a 3/16 thick board. Closed, it lies flat in the bottom or top of its cell; open, it stands against the
//! side of the cell its hinge is on. The state is open (2) times half (2) times the hinge side (4): `index = open * 8 +
//! half * 4 + side`, with the side in `Dir::ALL` order. State 0 (closed, bottom, east) is the item and what a break
//! drops (`StateDef::base_override`); the other fifteen are what a placement or a right click makes, so the bag, the
//! creative list and every name show one "Trapdoor" per wood (`variants`).
//!
//! The art is code, like the doors: a plank face on a 16 by 16 grid with a hinge pair at one edge and a brass pull at
//! the other, and one detail per wood (lattice holes, a brace, panels, straps, slits, a diamond, a ring, louvres).
use crate::blocks::{self, TRAPDOORS};
use crate::models::GRID;
use std::sync::OnceLock;
use terrane_core::block::BlockId;
use terrane_core::fine::{Prop, Voxel};
use terrane_core::model::{Attach, Dir, StateDef};

type Rgb = [u8; 3];
const G: i32 = GRID as i32;
const THICK: i32 = 3;
const IRON: Rgb = [58, 63, 85];
const BRASS: Rgb = [232, 176, 74];

/// One trapdoor state: open or shut, which half of the cell, and the side the hinge is on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Trap {
    pub open: bool,
    pub top: bool,
    pub side: Dir,
}

fn side_index(d: Dir) -> usize {
    Dir::ALL.iter().position(|&x| x == d).expect("a side")
}

impl Trap {
    pub fn index(self) -> usize {
        self.open as usize * 8 + self.top as usize * 4 + side_index(self.side)
    }

    pub fn from_index(i: usize) -> Trap {
        Trap {
            open: i >= 8,
            top: (i / 4) % 2 == 1,
            side: Dir::ALL[i % 4],
        }
    }

    /// The same trapdoor swung the other way.
    pub fn toggled(self) -> Trap {
        Trap {
            open: !self.open,
            ..self
        }
    }

    /// The box it fills, as fractions of its cell: `[x0, y0, z0, x1, y1, z1]`.
    pub fn bounds(self) -> [f32; 6] {
        let t = THICK as f32 / G as f32;
        if !self.open {
            return if self.top {
                [0.0, 1.0 - t, 0.0, 1.0, 1.0, 1.0]
            } else {
                [0.0, 0.0, 0.0, 1.0, t, 1.0]
            };
        }
        match self.side {
            Dir::North => [0.0, 0.0, 0.0, 1.0, 1.0, t],
            Dir::South => [0.0, 0.0, 1.0 - t, 1.0, 1.0, 1.0],
            Dir::West => [0.0, 0.0, 0.0, t, 1.0, 1.0],
            Dir::East => [1.0 - t, 0.0, 0.0, 1.0, 1.0, 1.0],
        }
    }
}

/// The state a trapdoor takes when set on a face: `normal` is the face's outward normal, `at_y` how high in its block
/// the aim met it (0 to 1) and `look` the way the player looks. A side face holds it on that wall, on the half that was
/// aimed at; the top of a block puts it flat on the floor and the underside flat on the ceiling, hinged on the far side.
pub fn place_from_aim(normal: [i32; 3], at_y: f32, look: [f32; 3]) -> Trap {
    let far = if look[0].abs() >= look[2].abs() {
        if look[0] >= 0.0 {
            Dir::East
        } else {
            Dir::West
        }
    } else if look[2] >= 0.0 {
        Dir::South
    } else {
        Dir::North
    };
    match Dir::from_normal(normal) {
        Some(n) => Trap {
            open: false,
            top: at_y >= 0.5,
            side: n.opposite(),
        },
        None => Trap {
            open: false,
            top: normal[1] < 0,
            side: far,
        },
    }
}

// ---- the table ------------------------------------------------------------------------------------------------------

fn ids() -> &'static Vec<BlockId> {
    static IDS: OnceLock<Vec<BlockId>> = OnceLock::new();
    IDS.get_or_init(|| {
        TRAPDOORS
            .iter()
            .flat_map(|(_, names)| names.iter())
            .map(|n| blocks::REGISTRY.id_of(n).expect("trapdoor block"))
            .collect()
    })
}

/// The block id of state `state` of wood `wood`.
pub fn trapdoor_id(wood: usize, state: usize) -> BlockId {
    ids()[wood * 16 + state]
}

/// Which trapdoor a block is: its wood and its state.
pub fn trapdoor_of(id: BlockId) -> Option<(usize, Trap)> {
    let i = ids().iter().position(|&d| d == id)?;
    Some((i / 16, Trap::from_index(i % 16)))
}

pub fn is_trapdoor(id: BlockId) -> bool {
    trapdoor_of(id).is_some()
}

/// The item a trapdoor drops and places: state 0 of its wood.
pub fn base_of(wood: usize) -> BlockId {
    trapdoor_id(wood, 0)
}

/// The block a right click turns trapdoor `id` into: the same one, open or shut the other way.
pub fn toggled(id: BlockId) -> Option<BlockId> {
    let (wood, t) = trapdoor_of(id)?;
    Some(trapdoor_id(wood, t.toggled().index()))
}

// ---- art --------------------------------------------------------------------------------------------------------------

#[derive(Clone, Copy)]
enum Style {
    Lattice,
    Brace,
    Panels,
    Straps,
    Slits,
    Diamond,
    Ring,
    Louvre,
    Blossom,
}

/// The detail of each wood, in `TRAPDOORS` order (the colours come from the wood's door, `doors::palette`).
const STYLES: [Style; 9] = [
    Style::Lattice,
    Style::Brace,
    Style::Panels,
    Style::Straps,
    Style::Slits,
    Style::Diamond,
    Style::Ring,
    Style::Louvre,
    Style::Blossom,
];

/// The plank face: `face[v][u]`, `v` from the hinge edge (0) to the pull edge (15). `None` is see-through.
fn face(wood: usize) -> [[Option<Rgb>; 16]; 16] {
    let (base, light, dark) = crate::doors::palette(wood);
    let mut f = [[Some(base); 16]; 16];
    let set = |f: &mut [[Option<Rgb>; 16]; 16], u: usize, v: usize, c: Option<Rgb>| f[v][u] = c;
    for i in 0..16 {
        set(&mut f, i, 0, Some(dark));
        set(&mut f, i, 15, Some(dark));
        set(&mut f, 0, i, Some(dark));
        set(&mut f, 15, i, Some(dark));
    }
    // A light edge inside the frame, and two seams between the boards.
    for u in 1..15 {
        set(&mut f, u, 1, Some(light));
        set(&mut f, u, 14, Some(light));
    }
    match STYLES[wood] {
        Style::Lattice => {
            for (u0, v0) in [(3, 4), (10, 4), (3, 9), (10, 9)] {
                for v in v0..v0 + 3 {
                    for u in u0..u0 + 3 {
                        set(&mut f, u, v, None);
                    }
                }
            }
        }
        Style::Brace => {
            for i in 0..11 {
                set(&mut f, 2 + i, 3 + i, Some(dark));
                set(&mut f, 3 + i, 3 + i, Some(dark));
            }
        }
        Style::Panels => {
            for i in 3..13 {
                for (u, v) in [(i, 3), (i, 12), (3, i), (12, i)] {
                    set(&mut f, u, v, Some(light));
                }
            }
            for (u, v) in [(4, 4), (11, 4), (4, 11), (11, 11)] {
                set(&mut f, u, v, Some(dark));
            }
        }
        Style::Straps => {
            for v in [4, 10] {
                for u in 1..15 {
                    set(&mut f, u, v, Some(IRON));
                }
                for u in [3, 12] {
                    set(&mut f, u, v, Some(BRASS));
                }
            }
        }
        Style::Slits => {
            for u in (3..13).step_by(2) {
                for v in 4..12 {
                    set(&mut f, u, v, Some(dark));
                }
            }
        }
        Style::Diamond => {
            for i in 0..5 {
                for (u, v) in [
                    (8 + i, 4 + i),
                    (7 - i, 4 + i),
                    (8 + i, 11 - i),
                    (7 - i, 11 - i),
                ] {
                    if u < 16 && v < 16 {
                        set(&mut f, u, v, Some(light));
                    }
                }
            }
        }
        Style::Ring => {
            for (u, v) in [
                (6, 5),
                (7, 4),
                (8, 4),
                (9, 5),
                (10, 6),
                (10, 7),
                (10, 8),
                (9, 9),
                (8, 10),
                (7, 10),
                (6, 9),
                (5, 8),
                (5, 7),
                (5, 6),
            ] {
                set(&mut f, u, v, Some(dark));
            }
        }
        Style::Blossom => {
            // Five-petal blossoms scattered over the boards, in the wood's light and dark.
            for (cu, cv) in [(4usize, 5usize), (10, 4), (7, 9), (12, 10)] {
                set(&mut f, cu, cv, Some(dark));
                for (du, dv) in [(0i32, -1i32), (0, 1), (-1, 0), (1, 0)] {
                    set(
                        &mut f,
                        (cu as i32 + du) as usize,
                        (cv as i32 + dv) as usize,
                        Some(light),
                    );
                }
            }
        }
        Style::Louvre => {
            for v in (3..13).step_by(2) {
                for u in 2..14 {
                    set(&mut f, u, v, Some(dark));
                }
            }
        }
    }
    // The hinges at the hinge edge and the brass pull at the other.
    for u in [2, 3, 12, 13] {
        for v in 1..4 {
            set(&mut f, u, v, Some(IRON));
        }
    }
    for u in 7..9 {
        for v in 12..14 {
            set(&mut f, u, v, Some(BRASS));
        }
    }
    f
}

/// The voxels of one state on the 16 grid.
fn voxels(wood: usize, t: Trap) -> Vec<Voxel> {
    let f = face(wood);
    let mut out = Vec::new();
    for v in 0..G {
        for u in 0..G {
            // The pull edge is a rail of plain wood, so a see-through hole never reaches the thickness's end.
            let Some(rgb) = f[v as usize][u as usize] else {
                continue;
            };
            for d in 0..THICK {
                let (x, y, z) = if !t.open {
                    // Flat: the face covers the cell, the hinge on `side`; thickness runs up from the floor or down from the roof.
                    let y = if t.top { G - 1 - d } else { d };
                    let (x, z) = match t.side {
                        Dir::North => (u, v),
                        Dir::South => (u, G - 1 - v),
                        Dir::West => (v, u),
                        Dir::East => (G - 1 - v, u),
                    };
                    (x, y, z)
                } else {
                    // Standing against the hinge wall: the hinge at the bottom for a bottom trapdoor, at the top for a top one.
                    let y = if t.top { G - 1 - v } else { v };
                    let (x, z) = match t.side {
                        Dir::North => (u, d),
                        Dir::South => (u, G - 1 - d),
                        Dir::West => (d, u),
                        Dir::East => (G - 1 - d, u),
                    };
                    (x, y, z)
                };
                out.push(Voxel {
                    x: x as u8,
                    y: y as u8,
                    z: z as u8,
                    rgb,
                });
            }
        }
    }
    out
}

fn sprite_name(wood: usize, state: usize) -> &'static str {
    static NAMES: OnceLock<Vec<&'static str>> = OnceLock::new();
    NAMES.get_or_init(|| {
        TRAPDOORS
            .iter()
            .flat_map(|(_, names)| names.iter())
            .map(|n| &*Box::leak(format!("model_{n}").into_boxed_str()))
            .collect()
    })[wood * 16 + state]
}

/// Every trapdoor sprite (every wood, 16 states), for the sprite table.
pub fn sprites() -> Vec<(&'static str, Vec<Voxel>)> {
    let mut out = Vec::new();
    for w in 0..TRAPDOORS.len() {
        for s in 0..16 {
            out.push((sprite_name(w, s), voxels(w, Trap::from_index(s))));
        }
    }
    out
}

/// The picture of trapdoor `old` of `wood` in `cell` turning to `new`: the board turns a quarter about its hinge edge.
/// The hinge is the middle of the board's thickness at that edge, so it lands exactly on the other state's cells.
pub fn swing(
    cell: [i32; 3],
    wood: usize,
    old: Trap,
    new: Trap,
) -> Option<terrane_core::swing::Swing> {
    let t = THICK as f32 / G as f32;
    let h = t / 2.0;
    // The hinge's height: low for a bottom trapdoor, high for a top one; and its place along the hinge wall.
    let y = if old.top { 1.0 - h } else { h };
    let (pivot, axis) = match old.side {
        Dir::North => ([0.0, y, h], [1.0, 0.0, 0.0]),
        Dir::South => ([0.0, y, 1.0 - h], [1.0, 0.0, 0.0]),
        Dir::West => ([h, y, 0.0], [0.0, 0.0, 1.0]),
        Dir::East => ([1.0 - h, y, 0.0], [0.0, 0.0, 1.0]),
    };
    let mut s = terrane_core::swing::Swing {
        cell,
        pivot,
        axis,
        angle: 0.0,
        boxes: crate::hinge::boxes(&voxels(wood, old)),
        sides: Vec::new(),
        light: Vec::new(),
    };
    s.angle = s.quarter_turn(old.bounds(), new.bounds())?;
    Some(s)
}

/// Swings the trapdoor at `cell`: the world takes the new state at once, the old picture is queued to turn in its place
/// (`door_edits::take_swings` and `take_held`, as for a gate).
pub fn toggle(
    world: &mut terrane_core::world::World,
    remesh: &mut dyn FnMut([i32; 3]),
    cell: [i32; 3],
) -> Option<[i32; 3]> {
    let old = world.get_block(cell[0], cell[1], cell[2]);
    let (wood, was) = trapdoor_of(old)?;
    let to = toggled(old)?;
    let (_, now) = trapdoor_of(to)?;
    crate::door_edits::queue(swing(cell, wood, was, now).into_iter().collect(), cell);
    world.set_block(cell[0], cell[1], cell[2], to);
    remesh(cell);
    Some(cell)
}

/// The prop of a placed trapdoor.
pub fn prop(block: BlockId, x: i32, y: i32, z: i32) -> Option<Prop> {
    let (wood, t) = trapdoor_of(block)?;
    let id = crate::ground::sprites().get(sprite_name(wood, t.index()), None, 1)?;
    Some(Prop::at(x, y, z, id))
}

/// The model groups, for `model::register`: each state its own group, all breaking into the wood's item.
pub fn groups() -> Vec<Vec<StateDef>> {
    let mut out = Vec::new();
    for w in 0..TRAPDOORS.len() {
        for s in 0..16 {
            let bounds = Trap::from_index(s).bounds();
            out.push(vec![StateDef {
                id: trapdoor_id(w, s),
                attach: Attach::Floor,
                bounds,
                collide: Some(bounds),
                free: true,
                prop: true,
                joins: false,
                base_override: Some(base_of(w)),
            }]);
        }
    }
    out
}

/// The item as held and in icons: the shut board, which reads as a hatch from above.
pub fn item_voxels(wood: usize) -> Vec<Voxel> {
    voxels(
        wood,
        Trap {
            open: false,
            top: false,
            side: Dir::North,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_state_turns_a_quarter_onto_its_other_state_and_back() {
        for i in 0..16 {
            let t = Trap::from_index(i);
            let there = swing([0; 3], 0, t, t.toggled()).expect("a quarter turn");
            let back = swing([0; 3], 0, t.toggled(), t).expect("a quarter turn back");
            assert!((there.angle.abs() - std::f32::consts::FRAC_PI_2).abs() < 1e-5);
            assert!((back.angle.abs() - std::f32::consts::FRAC_PI_2).abs() < 1e-5);
            assert!(!there.boxes.is_empty());
        }
    }

    #[test]
    fn state_indices_round_trip() {
        for i in 0..16 {
            assert_eq!(Trap::from_index(i).index(), i);
        }
        assert_eq!(Trap::from_index(0).toggled().index(), 8);
    }

    #[test]
    fn every_state_is_a_block_that_breaks_into_state_zero() {
        for w in 0..TRAPDOORS.len() {
            for s in 0..16 {
                let id = trapdoor_id(w, s);
                assert_eq!(trapdoor_of(id), Some((w, Trap::from_index(s))));
                assert!(!voxels(w, Trap::from_index(s)).is_empty());
            }
            assert_eq!(toggled(trapdoor_id(w, 3)), Some(trapdoor_id(w, 11)));
        }
    }

    #[test]
    fn the_art_stays_inside_the_box() {
        for s in 0..16 {
            let t = Trap::from_index(s);
            let b = t.bounds();
            for v in voxels(2, t) {
                for (a, p) in [v.x, v.y, v.z].into_iter().enumerate() {
                    let lo = (b[a] * G as f32).round() as u8;
                    let hi = (b[a + 3] * G as f32).round() as u8;
                    assert!(
                        p >= lo && p < hi,
                        "state {s} axis {a}: {p} not in {lo}..{hi}"
                    );
                }
            }
        }
    }

    #[test]
    fn placing_picks_half_and_hinge() {
        // On the east face of a block, high up: the top half, hinged on the west (the block's side).
        let t = place_from_aim([1, 0, 0], 0.8, [-1.0, 0.0, 0.0]);
        assert_eq!((t.top, t.side, t.open), (true, Dir::West, false));
        // On the top of a block: the bottom half, hinged on the far side.
        let t = place_from_aim([0, 1, 0], 1.0, [0.0, -0.3, -1.0]);
        assert_eq!((t.top, t.side), (false, Dir::North));
        // Under a block: the top half.
        assert!(place_from_aim([0, -1, 0], 0.0, [1.0, 0.2, 0.0]).top);
    }
}
