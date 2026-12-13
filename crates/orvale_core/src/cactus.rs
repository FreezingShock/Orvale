//! The cactus (13 Dec 2026): a ribbed green plant that grows in desert sand and pricks whoever stands against it.
//!
//! Where it grows is the engine's rule (`terrane_core::cactus`); this file is what the block is and does. Decisions:
//! - It is a model block, 14/16 wide and long (one 1/16 pixel back on each side) and a whole block tall, drawn as fine
//!   voxels with ribs and pale spine tufts. A block with another cactus above it is a plain stem; the top one has a
//!   rounded, stepped cap with a dimple and four spine tufts. A body collides with the 14/16 box.
//! - It cannot be placed beside a solid block or another cactus (`may_stand`); the world never grows one that way.
//! - Touching means the body's box, grown by `REACH` on each side, overlaps a cactus cell. The margin covers the
//!   1/16 gap, so standing against it counts.
//! - A prick costs `DAMAGE` health before Defense every `INTERVAL` seconds while touching. It goes through Ward like
//!   every other damage source, does nothing in creative mode, and is not a fall (Fall Guard does not soften it).
//! - Breaking it by hand is quick (a plant) and drops itself. Hitting or aiming from reach never pricks.
use crate::blocks;
use crate::models::GRID;
use std::sync::OnceLock;
use terrane_core::block::{BlockId, AIR};
use terrane_core::fine::{Prop, Voxel};
use terrane_core::model::{Attach, StateDef};

type Rgb = [u8; 3];
const G: i32 = GRID as i32;

/// The flesh in the light, its mid tone, the furrow between ribs (leaning blue-purple, never black), and the pale spine.
const LIT: Rgb = [128, 200, 106];
const MID: Rgb = [94, 168, 94];
const FURROW: Rgb = [58, 112, 96];
const SPINE: Rgb = [246, 228, 170];
const CAP: Rgb = [140, 208, 112];
const DIMPLE: Rgb = [62, 120, 86];
/// The rib along a 14-pixel face, symmetric: a furrow at each edge, so corners read as the dark seam between faces.
const RIB: [u8; 14] = [0, 1, 2, 1, 0, 1, 2, 2, 1, 0, 1, 2, 1, 0];

/// Health lost per prick, before Defense.
pub const DAMAGE: f32 = 3.0;
/// Seconds between pricks while the body stays against the cactus. The first prick lands the moment it touches.
pub const INTERVAL: f32 = 0.6;
/// How far outside the body's box a cactus cell still pricks, in blocks: the 1/16 inset plus a little.
pub const REACH: f32 = 0.14;

/// The id of the cactus block.
pub fn id() -> BlockId {
    crate::blocks::REGISTRY
        .id_of("cactus")
        .expect("cactus block")
}

/// Gives the world its cactus block (`terrane_core::cactus::set_block_id`). Called with `ground::mark_prop_blocks`.
pub fn register() {
    terrane_core::cactus::set_block_id(id());
}

/// Whether a body standing with its feet at `feet` touches a cactus. `block(x, y, z)` reads the world. The body is
/// `terrane_core::player::HALF_WIDTH` either side of its feet and `HEIGHT` tall, so a column of cells is checked at
/// every block height it spans.
pub fn touching(feet: [f32; 3], block: &mut dyn FnMut(i32, i32, i32) -> BlockId) -> bool {
    use terrane_core::player::{HALF_WIDTH, HEIGHT};
    let cactus = id();
    let r = HALF_WIDTH + REACH;
    let (x0, x1) = ((feet[0] - r).floor() as i32, (feet[0] + r).floor() as i32);
    let (z0, z1) = ((feet[2] - r).floor() as i32, (feet[2] + r).floor() as i32);
    let (y0, y1) = (
        (feet[1] + 0.05).floor() as i32,
        (feet[1] + HEIGHT - 0.05).floor() as i32,
    );
    for y in y0..=y1 {
        for z in z0..=z1 {
            for x in x0..=x1 {
                if block(x, y, z) == cactus {
                    return true;
                }
            }
        }
    }
    false
}

/// The prick timer of a body against a cactus. `step` returns true on the frames a prick lands.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Prick {
    /// Seconds until the next prick while touching. 0 while clear of every cactus, so the first prick is at once.
    wait: f32,
}

impl Prick {
    /// Advance by `dt` seconds. `touching`: the body is against a cactus this frame.
    pub fn step(&mut self, touching: bool, dt: f32) -> bool {
        if !touching {
            self.wait = 0.0;
            return false;
        }
        self.wait -= dt;
        if self.wait <= 0.0 {
            self.wait = INTERVAL;
            return true;
        }
        false
    }
}

/// Whether `id` is the cactus.
pub fn is_cactus(id: BlockId) -> bool {
    static ID: OnceLock<BlockId> = OnceLock::new();
    id == *ID.get_or_init(self::id)
}

/// The colour of the side pixel at column `u` (0 to 13) and height `y` (0 to 15): a rib tone, and now and then a pale
/// spine tuft in a furrow.
fn side_px(u: usize, y: i32, face: i32) -> Rgb {
    let tone = RIB[u];
    if tone == 0
        && (y + u as i32 * 3 + face * 2) % 5 == 0
        && (u as i32 * 7 + y * 13 + face * 5) % 11 < 5
    {
        return SPINE;
    }
    [FURROW, MID, LIT][tone as usize]
}

/// The voxels of a cactus block on the 16 grid: 14 by 14 across, centred, 16 tall. `top` is the cap on the last block of
/// a stem: the corners are cut and the top layer steps in, lit, with a dimple and four spine tufts.
fn voxels(top: bool) -> Vec<Voxel> {
    let mut out = Vec::new();
    for y in 0..G {
        for z in 1..=G - 2 {
            for x in 1..=G - 2 {
                let (u, v) = ((x - 1) as usize, (z - 1) as usize);
                let (ex, ez) = (u == 0 || u == 13, v == 0 || v == 13);
                if top {
                    // The top two layers step in: the corners go at 14, the edge ring goes at 15.
                    if y == G - 2 && ex && ez {
                        continue;
                    }
                    if y == G - 1 && (ex || ez || (u == 1 || u == 12) && (v == 1 || v == 12)) {
                        continue;
                    }
                }
                let rgb = if top && y == G - 1 {
                    // The cap: lit, a darker dimple in the middle, a pale spine tuft on each diagonal.
                    if (6..=7).contains(&u) && (6..=7).contains(&v) {
                        DIMPLE
                    } else if (u == 3 || u == 10) && (v == 3 || v == 10) {
                        SPINE
                    } else {
                        CAP
                    }
                } else if top && y == G - 2 && (ex || ez) {
                    // The shoulder under the cap, in the rib tones of its face.
                    MID
                } else if ex || ez {
                    if ex && !ez {
                        side_px(v, y, 0)
                    } else if ez && !ex {
                        side_px(u, y, 1)
                    } else {
                        FURROW
                    }
                } else {
                    MID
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

/// The box a cactus fills, as fractions of its cell: 14/16 across, a whole block tall.
pub const BOUNDS: [f32; 6] = [1.0 / 16.0, 0.0, 1.0 / 16.0, 15.0 / 16.0, 1.0, 15.0 / 16.0];

const SPRITE_TOP: &str = "model_cactus_top";
const SPRITE_STEM: &str = "model_cactus_stem";

/// The sprites, for the library: the capped top and the plain stem.
pub fn sprites() -> Vec<(&'static str, Vec<Voxel>)> {
    vec![(SPRITE_TOP, voxels(true)), (SPRITE_STEM, voxels(false))]
}

/// The prop a placed cactus is drawn as: a stem when another cactus stands on it, else the capped top.
pub fn prop(block: BlockId, x: i32, y: i32, z: i32, above: BlockId) -> Option<Prop> {
    if !is_cactus(block) {
        return None;
    }
    let name = if is_cactus(above) {
        SPRITE_STEM
    } else {
        SPRITE_TOP
    };
    let id = crate::ground::sprites().get(name, None, 1)?;
    Some(Prop::at(x, y, z, id))
}

/// The model group, for `model::register`: it stands on the ground (or a cactus) and the body collides with its box.
pub fn groups() -> Vec<Vec<StateDef>> {
    vec![vec![StateDef {
        id: id(),
        attach: Attach::Floor,
        bounds: BOUNDS,
        collide: Some(BOUNDS),
        free: false,
        prop: true,
        joins: false,
        base_override: None,
    }]]
}

/// The item as held and in icons: the capped cactus.
pub fn item_voxels() -> Vec<Voxel> {
    voxels(true)
}

/// Whether a cactus may be placed in `cell`: no solid block and no other cactus on any of its four sides. `block` reads
/// the world.
pub fn may_stand(cell: [i32; 3], block: &mut dyn FnMut(i32, i32, i32) -> BlockId) -> bool {
    [(1, 0), (-1, 0), (0, 1), (0, -1)]
        .into_iter()
        .all(|(dx, dz)| {
            let b = block(cell[0] + dx, cell[1], cell[2] + dz);
            b == AIR || (!is_cactus(b) && blocks::def(b).is_some_and(|d| !d.solid))
        })
}

/// The cactus cells stacked straight above `cell`, bottom first. A cactus needs a cactus or ground below it, so when
/// `cell` has just gone, every one of these goes too. `block` reads the world.
pub fn stacked_above(
    cell: [i32; 3],
    block: &mut dyn FnMut(i32, i32, i32) -> BlockId,
) -> Vec<[i32; 3]> {
    let mut out = Vec::new();
    let mut y = cell[1] + 1;
    while is_cactus(block(cell[0], y, cell[2])) {
        out.push([cell[0], y, cell[2]]);
        y += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breaking_a_cactus_takes_every_one_stacked_above_it() {
        let c = id();
        let col = |x: i32, y: i32, z: i32| {
            if x == 3 && z == 4 && (10..14).contains(&y) {
                c
            } else {
                AIR
            }
        };
        // Cell 11 was just broken: 12 and 13 follow, 10 below stays, and nothing past a gap is taken.
        assert_eq!(
            stacked_above([3, 11, 4], &mut |x, y, z| col(x, y, z)),
            vec![[3, 12, 4], [3, 13, 4]]
        );
        assert!(stacked_above([3, 13, 4], &mut |x, y, z| col(x, y, z)).is_empty());
        let gap = |x: i32, y: i32, z: i32| {
            if x == 3 && z == 4 && (y == 12 || y == 14) {
                c
            } else {
                AIR
            }
        };
        assert_eq!(
            stacked_above([3, 11, 4], &mut |x, y, z| gap(x, y, z)),
            vec![[3, 12, 4]]
        );
    }

    #[test]
    fn the_cactus_is_a_quick_plant_model_that_drops_itself() {
        let d = crate::blocks::def(id()).unwrap();
        assert_eq!(d.material, terrane_core::registry::Material::Plant);
        assert!(!d.solid && d.hardness.unwrap() < 1.0);
        assert_eq!(d.shape, terrane_core::registry::Shape::Model);
        assert!(is_cactus(id()) && !is_cactus(AIR));
    }

    #[test]
    fn the_voxels_fill_fourteen_by_fourteen_and_a_whole_block_tall() {
        for top in [false, true] {
            let v = voxels(top);
            let (mut lo, mut hi) = ([i32::MAX; 3], [0i32; 3]);
            for q in &v {
                for (a, p) in [q.x, q.y, q.z].into_iter().enumerate() {
                    lo[a] = lo[a].min(p as i32);
                    hi[a] = hi[a].max(p as i32 + 1);
                }
            }
            assert_eq!(
                [lo[0], lo[1], lo[2], hi[0], hi[1], hi[2]],
                [1, 0, 1, 15, 16, 15],
                "top {top}"
            );
            assert!(v.iter().any(|q| q.rgb == SPINE), "spine tufts");
        }
        assert!(
            voxels(true).len() < voxels(false).len(),
            "the cap is cut away"
        );
    }

    #[test]
    fn it_stands_only_with_open_sides() {
        let c = id();
        let stone = crate::blocks::REGISTRY.id_of("stone").unwrap();
        let mut open = |_: i32, _: i32, _: i32| AIR;
        assert!(may_stand([5, 10, 5], &mut open));
        let mut beside_stone = |x: i32, _: i32, _: i32| if x == 6 { stone } else { AIR };
        assert!(!may_stand([5, 10, 5], &mut beside_stone));
        let mut beside_cactus = |_: i32, _: i32, z: i32| if z == 4 { c } else { AIR };
        assert!(!may_stand([5, 10, 5], &mut beside_cactus));
        // Directly above another cactus is the way a stem grows, and a plant beside it is no wall.
        let mut stacked = |_: i32, y: i32, _: i32| if y == 9 { c } else { AIR };
        assert!(may_stand([5, 10, 5], &mut stacked));
    }

    #[test]
    fn standing_against_one_pricks_and_standing_clear_does_not() {
        let c = id();
        // A cactus at cell (5, 10, 5); feet at (5.5, 10, 4.3): the body's edge (4.3 + 0.3 = 4.6) is 0.4 short of it.
        let mut at = |x: i32, y: i32, z: i32| if (x, y, z) == (5, 10, 5) { c } else { 0 };
        assert!(!touching([5.5, 10.0, 4.3], &mut at));
        // Pressed against its 14/16 box (a 1/16 gap from the cell's edge): the body's edge is at 5 + 1/16.
        assert!(touching([5.5, 10.0, 4.7], &mut at));
        // A body standing above or below it, at another height, is clear.
        assert!(!touching([5.5, 12.0, 4.69], &mut at));
        assert!(!touching([5.5, 8.0, 4.69], &mut at));
    }

    #[test]
    fn a_prick_lands_at_once_then_every_interval() {
        let mut p = Prick::default();
        assert!(p.step(true, 0.016));
        let mut pricks = 0;
        for _ in 0..100 {
            if p.step(true, 0.016) {
                pricks += 1;
            }
        }
        // 1.6 s against it: pricks at 0.6 and 1.2 s.
        assert_eq!(pricks, 2);
        assert!(!p.step(false, 0.016));
        assert!(p.step(true, 0.016), "stepping away resets the timer");
    }
}
