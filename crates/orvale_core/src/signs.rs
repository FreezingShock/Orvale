//! Signs of every wood: one item per wood, eight blocks behind it.
//!
//! A sign is a board on a post (standing) or a board against a wall (wall sign). The state is `wall * 4 + facing`, with
//! the facing in `Dir::ALL` order: for a standing sign it is the way the writing faces, for a wall sign it is the side
//! of the cell the wall is on (the writing faces the other way). State 0 (standing, facing east) is the item and what a
//! break drops (`StateDef::base_override`), so every list shows one "Sign" per wood (`variants`).
//!
//! The art is code: a plank board in the wood's own colours with a darker frame, a lighter field where the writing goes,
//! and on a standing sign a short post. Signs are walk-through, like a lantern.
use crate::blocks::{self, SIGNS};
use crate::models::GRID;
use std::sync::OnceLock;
use terrane_core::block::BlockId;
use terrane_core::fine::{Prop, Voxel};
use terrane_core::model::{Attach, Dir, StateDef};

type Rgb = [u8; 3];
const G: i32 = GRID as i32;

/// One sign state.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Sign {
    pub wall: bool,
    pub side: Dir,
}

fn side_index(d: Dir) -> usize {
    Dir::ALL.iter().position(|&x| x == d).expect("a side")
}

impl Sign {
    pub fn index(self) -> usize {
        self.wall as usize * 4 + side_index(self.side)
    }

    pub fn from_index(i: usize) -> Sign {
        Sign {
            wall: i >= 4,
            side: Dir::ALL[i % 4],
        }
    }

    /// The way the writing faces.
    pub fn facing(self) -> Dir {
        if self.wall {
            self.side.opposite()
        } else {
            self.side
        }
    }

    /// The box it fills, as fractions of its cell, from its voxels.
    pub fn bounds(self) -> [f32; 6] {
        let (mut lo, mut hi) = ([i32::MAX; 3], [0; 3]);
        for v in voxels(0, self) {
            for (a, p) in [v.x, v.y, v.z].into_iter().enumerate() {
                lo[a] = lo[a].min(p as i32);
                hi[a] = hi[a].max(p as i32 + 1);
            }
        }
        [lo[0], lo[1], lo[2], hi[0], hi[1], hi[2]].map(|p| p as f32 / G as f32)
    }
}

impl Sign {
    /// The four corners of the writing field, as fractions of the cell: top left, top right, bottom right, bottom
    /// left, as a player in front of the board sees them. The field is the lighter area of the board (12 by 6 voxels),
    /// a hair off the face so text drawn on it does not fight the board. Same turn as `voxels`.
    pub fn text_face(self) -> [[f32; 3]; 4] {
        let (z0, y0) = if self.wall { (0.0, 4.0) } else { (7.0, 7.0) };
        let (zf, top, bottom) = (z0 + 2.0 + 0.05, y0 + 7.0, y0 + 1.0);
        let g = G as f32;
        [(2.0, top), (14.0, top), (14.0, bottom), (2.0, bottom)].map(|(x, y)| {
            let (x, z) = match self.facing() {
                Dir::South => (x, zf),
                Dir::North => (g - x, g - zf),
                Dir::East => (zf, g - x),
                Dir::West => (g - zf, x),
            };
            [x / g, y / g, z / g]
        })
    }
}

/// The colour of the board's writing field for `wood`, to pick an ink that reads on it.
pub fn field_colour(wood: usize) -> [u8; 3] {
    crate::doors::palette(wood).1
}

/// The state a sign takes on a face: a side face holds a wall sign on that wall; the top of a block holds a standing
/// sign whose writing faces the player. The underside holds nothing (`None`).
pub fn place_from_aim(normal: [i32; 3], look: [f32; 3]) -> Option<Sign> {
    if let Some(n) = Dir::from_normal(normal) {
        return Some(Sign {
            wall: true,
            side: n.opposite(),
        });
    }
    if normal[1] <= 0 {
        return None;
    }
    let toward_player = if look[0].abs() >= look[2].abs() {
        if look[0] >= 0.0 {
            Dir::West
        } else {
            Dir::East
        }
    } else if look[2] >= 0.0 {
        Dir::North
    } else {
        Dir::South
    };
    Some(Sign {
        wall: false,
        side: toward_player,
    })
}

// ---- the table ------------------------------------------------------------------------------------------------------

fn ids() -> &'static Vec<BlockId> {
    static IDS: OnceLock<Vec<BlockId>> = OnceLock::new();
    IDS.get_or_init(|| {
        SIGNS
            .iter()
            .flat_map(|(_, names)| names.iter())
            .map(|n| blocks::REGISTRY.id_of(n).expect("sign block"))
            .collect()
    })
}

pub fn sign_id(wood: usize, state: usize) -> BlockId {
    ids()[wood * 8 + state]
}

pub fn sign_of(id: BlockId) -> Option<(usize, Sign)> {
    let i = ids().iter().position(|&d| d == id)?;
    Some((i / 8, Sign::from_index(i % 8)))
}

pub fn is_sign(id: BlockId) -> bool {
    sign_of(id).is_some()
}

pub fn base_of(wood: usize) -> BlockId {
    sign_id(wood, 0)
}

// ---- art --------------------------------------------------------------------------------------------------------------

/// The board's pixel at column `u` (0..14) and row `v` (0..8, from the top): frame, field, and a seam between planks.
fn board_px(wood: usize, u: i32, v: i32) -> Rgb {
    let (base, light, dark) = crate::doors::palette(wood);
    if u == 0 || u == 13 || v == 0 || v == 7 {
        return dark;
    }
    if v == 1 {
        return base;
    }
    // The writing field: lighter, with a faint line between the four text lines.
    if v == 3 || v == 5 {
        return base;
    }
    light
}

/// The voxels of one state on the 16 grid, in the canonical pose (facing south), turned to the state's facing.
fn voxels(wood: usize, s: Sign) -> Vec<Voxel> {
    let (base, _, dark) = crate::doors::palette(wood);
    let mut out: Vec<(i32, i32, i32, Rgb)> = Vec::new();
    // The board: 14 wide, 8 high, 2 deep. A wall sign sits against the north wall, a standing one over its post.
    let (z0, y0) = if s.wall { (0, 4) } else { (7, 7) };
    for v in 0..8 {
        for u in 0..14 {
            for d in 0..2 {
                out.push((1 + u, y0 + 7 - v, z0 + d, board_px(wood, u, v)));
            }
        }
    }
    if !s.wall {
        for y in 0..7 {
            for (x, z) in [(7, 7), (8, 7), (7, 8), (8, 8)] {
                out.push((x, y, z, if x == 7 { base } else { dark }));
            }
        }
    }
    let f = s.facing();
    out.into_iter()
        .map(|(x, y, z, rgb)| {
            let (x, z) = match f {
                Dir::South => (x, z),
                Dir::North => (G - 1 - x, G - 1 - z),
                Dir::East => (z, G - 1 - x),
                Dir::West => (G - 1 - z, x),
            };
            Voxel {
                x: x as u8,
                y: y as u8,
                z: z as u8,
                rgb,
            }
        })
        .collect()
}

fn sprite_name(wood: usize, state: usize) -> &'static str {
    static NAMES: OnceLock<Vec<&'static str>> = OnceLock::new();
    NAMES.get_or_init(|| {
        SIGNS
            .iter()
            .flat_map(|(_, names)| names.iter())
            .map(|n| &*Box::leak(format!("model_{n}").into_boxed_str()))
            .collect()
    })[wood * 8 + state]
}

pub fn sprites() -> Vec<(&'static str, Vec<Voxel>)> {
    let mut out = Vec::new();
    for w in 0..SIGNS.len() {
        for s in 0..8 {
            out.push((sprite_name(w, s), voxels(w, Sign::from_index(s))));
        }
    }
    out
}

pub fn prop(block: BlockId, x: i32, y: i32, z: i32) -> Option<Prop> {
    let (wood, s) = sign_of(block)?;
    let id = crate::ground::sprites().get(sprite_name(wood, s.index()), None, 1)?;
    Some(Prop::at(x, y, z, id))
}

/// The model groups, for `model::register`: each state its own group, all breaking into the wood's item. Signs are
/// walked through.
pub fn groups() -> Vec<Vec<StateDef>> {
    let mut out = Vec::new();
    for w in 0..SIGNS.len() {
        for s in 0..8 {
            out.push(vec![StateDef {
                id: sign_id(w, s),
                attach: Attach::Floor,
                bounds: Sign::from_index(s).bounds(),
                collide: None,
                free: true,
                prop: true,
                joins: false,
                base_override: Some(base_of(w)),
            }]);
        }
    }
    out
}

/// The item as held: a standing sign facing the viewer.
pub fn item_voxels(wood: usize) -> Vec<Voxel> {
    voxels(
        wood,
        Sign {
            wall: false,
            side: Dir::South,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_state_is_a_block_and_a_sprite() {
        for w in 0..SIGNS.len() {
            for s in 0..8 {
                let id = sign_id(w, s);
                assert_eq!(sign_of(id), Some((w, Sign::from_index(s))));
                assert!(!voxels(w, Sign::from_index(s)).is_empty());
            }
        }
        assert_eq!(sprites().len(), SIGNS.len() * 8);
    }

    #[test]
    fn a_wall_sign_hugs_its_wall() {
        for side in Dir::ALL {
            let b = Sign { wall: true, side }.bounds();
            let touches = match side {
                Dir::North => b[2] == 0.0,
                Dir::South => b[5] == 1.0,
                Dir::West => b[0] == 0.0,
                Dir::East => b[3] == 1.0,
            };
            assert!(touches, "{side:?} {b:?}");
        }
    }

    #[test]
    fn placing_picks_wall_or_post() {
        let s = place_from_aim([1, 0, 0], [-1.0, 0.0, 0.0]).unwrap();
        assert_eq!((s.wall, s.side, s.facing()), (true, Dir::West, Dir::East));
        // On the floor looking north: the writing faces south, toward the player.
        let s = place_from_aim([0, 1, 0], [0.0, -0.5, -1.0]).unwrap();
        assert_eq!((s.wall, s.facing()), (false, Dir::South));
        assert!(place_from_aim([0, -1, 0], [0.0, 0.0, 1.0]).is_none());
    }
}

#[cfg(test)]
mod face_tests {
    use super::*;

    #[test]
    fn the_writing_face_looks_the_way_the_sign_faces_and_sits_inside_its_cell() {
        for i in 0..8 {
            let s = Sign::from_index(i);
            let [tl, tr, br, bl] = s.text_face();
            let sub = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
            let (right, down) = (sub(tr, tl), sub(bl, tl));
            // down x right points out of the board (the way the writing faces, seen from the front).
            let n = [
                right[1] * down[2] - right[2] * down[1],
                right[2] * down[0] - right[0] * down[2],
                right[0] * down[1] - right[1] * down[0],
            ];
            let step = s.facing().step();
            let out = [step[0] as f32, 0.0, step[1] as f32];
            let dot = -(n[0] * out[0] + n[1] * out[1] + n[2] * out[2]);
            assert!(dot > 0.0, "state {i}: the writing faces the wrong way");
            assert!(
                tl[1] > bl[1] && tr[1] == tl[1] && br[1] == bl[1],
                "state {i}: upright"
            );
            for p in [tl, tr, br, bl] {
                assert!(
                    p.iter().all(|&c| (0.0..=1.0).contains(&c)),
                    "state {i}: outside the cell"
                );
            }
        }
    }
}
