//! Cherry bushes (14 Dec 2026): a round, leafy shrub of the spruce forests that grows through four stages and bears
//! dark red cherries (Nate's spec: small, grown, grown with cherries, grown with double cherries).
//!
//! Where it grows in the wild is the engine's rule (`terrane_core::shrubs`, patches of three to seven); this file is
//! what each stage looks like, how it grows and what it gives. Decisions (Nate let the thread pick):
//! - Each stage is its own model block, drawn as fine voxels on the 16 grid. The body walks through it.
//! - Growth: one stage per `TICKS_PER_STAGE` (12 minutes, half a game day) give or take a quarter, each bush on its own
//!   period and phase, while it is within `GROW_REACH` chunks of the player. Young to double cherries is about 36 minutes.
//! - Right click on a bush with cherries picks them (1 to 2, or 3 to 4 when doubled) and leaves it grown, so it fruits
//!   again. Breaking any bush gives one cherry plus what it carried; a cherry planted on grass or dirt is a young bush.
use crate::blocks;
use crate::models::GRID;
use std::sync::OnceLock;
use terrane_core::block::BlockId;
use terrane_core::fine::{Prop, Voxel};
use terrane_core::model::{Attach, StateDef};

type Rgb = [u8; 3];
const G: i32 = GRID as i32;

/// The stage block names, youngest first. The engine plants them in this order (`shrubs::set_block_ids`).
pub const STAGES: [&str; 4] = [
    "cherry_bush_young",
    "cherry_bush",
    "cherry_bush_fruit",
    "cherry_bush_ripe",
];
/// The stage a picked bush goes back to.
pub const GROWN: u8 = 1;
/// The last stage.
pub const RIPE: u8 = 3;
/// The cherry: the item a bush gives, and what plants a young bush.
pub const CHERRY: &str = "orvale:cherry";

/// Game ticks (20 a second) a bush needs at each stage, before its own spread of plus or minus a quarter.
pub const TICKS_PER_STAGE: u64 = 20 * 60 * 12;
/// Bushes grow only in chunks this many chunks (32 blocks each) from the player's, on each axis: about 140 blocks,
/// well past where a bush can be told apart. It bounds the growth scan (see `terrane_app::worker::grow_bushes`).
pub const GROW_REACH: i32 = 4;
/// The world looks at its bushes once every this many ticks (five seconds). A bush moves at most one stage a look.
pub const SCAN_TICKS: u64 = 20 * 5;

// The leaves: lit, mid and shade (blue-purple, never black), with a cooler young green. A deeper green than meadow
// grass so a bush reads against the forest floor.
const LEAF_LIT: Rgb = [104, 160, 92];
const LEAF_MID: Rgb = [70, 128, 80];
const LEAF_SHADE: Rgb = [50, 86, 92];
const LEAF_DEEP: Rgb = [46, 62, 92];
const YOUNG_LIT: Rgb = [128, 180, 104];
const STEM: Rgb = [104, 72, 66];
const STEM_SHADE: Rgb = [72, 52, 72];
// The cherries: dark red with a bright fleck where the light lands, plum in the shade, and a green stalk.
const CHERRY_LIT: Rgb = [206, 70, 82];
const CHERRY_MID: Rgb = [146, 26, 44];
const CHERRY_SHADE: Rgb = [90, 18, 50];
const STALK: Rgb = [112, 140, 70];

/// The id of stage `s`.
pub fn stage_id(s: u8) -> BlockId {
    static IDS: OnceLock<[BlockId; 4]> = OnceLock::new();
    IDS.get_or_init(|| STAGES.map(|n| blocks::REGISTRY.id_of(n).expect("cherry bush block")))
        [usize::from(s.min(RIPE))]
}

/// The stage `id` is, or `None` when it is no cherry bush. The four ids are consecutive (`blocks::BUSH_DEFS`), so
/// this is one subtraction: the growth scan calls it for every cell of a chunk.
#[inline]
pub fn stage_of(id: BlockId) -> Option<u8> {
    let d = id.wrapping_sub(stage_id(0));
    (d <= BlockId::from(RIPE)).then_some(d as u8)
}

/// Whether `id` is a cherry bush at any stage.
pub fn is_bush(id: BlockId) -> bool {
    stage_of(id).is_some()
}

/// Whether `id` is a bush with cherries on it (a right click picks them).
pub fn has_fruit(id: BlockId) -> bool {
    stage_of(id).is_some_and(|s| s >= 2)
}

/// Gives the forests their bushes (`terrane_core::shrubs`). Called with `ground::mark_prop_blocks`.
/// `TERRANE_CHERRY_BUSHES=0` grows none in the wild (an A/B switch for the generation bench; placed bushes still work).
pub fn register() {
    if std::env::var("TERRANE_CHERRY_BUSHES").is_ok_and(|v| v == "0") {
        return;
    }
    terrane_core::shrubs::set_block_ids([0, 1, 2, 3].map(stage_id));
}

/// Hash of a position, a tick and a salt (the crops' hash, so both stay in step with one rule).
fn hash(p: [i32; 3], t: u64, salt: u64) -> u64 {
    crate::crops::hash(p[0], p[1], p[2], t, salt)
}

/// This bush's own stage period: `TICKS_PER_STAGE` give or take a quarter, fixed per cell.
pub fn period(pos: [i32; 3]) -> u64 {
    let spread = TICKS_PER_STAGE / 2;
    TICKS_PER_STAGE - spread / 2 + hash(pos, 0, 0xC1) % (spread + 1)
}

/// The stage after the ticks `from` (exclusive) to `to` (inclusive): one on when one of the bush's periods ends inside
/// the window. Depends on the cell and the two ticks alone, never on load order.
pub fn grow(stage: u8, pos: [i32; 3], from: u64, to: u64) -> u8 {
    if stage >= RIPE || to <= from {
        return stage;
    }
    let p = period(pos);
    let phase = hash(pos, 0, 0xC2) % p;
    if (to + phase) / p > (from + phase) / p {
        stage + 1
    } else {
        stage
    }
}

/// The cherries a bush at `stage` carries on top of the one every bush gives (`loot::material_for_block`): none
/// bare, 0 to 1 with cherries, 2 to 3 doubled. So a pick (or a break) gives 1 to 2, or 3 to 4. `nonce` tells two
/// picks of one cell apart.
pub fn pick(stage: u8, pos: [i32; 3], nonce: u64) -> u32 {
    let coin = (hash(pos, nonce, 0xC3) & 1) as u32;
    match stage {
        2 => coin,
        3 => 2 + coin,
        _ => 0,
    }
}

/// Whether a bush may stand on `ground`: grass, pine grass, dirt and the forest floors (by name).
pub fn may_stand_on(ground: BlockId) -> bool {
    blocks::def(ground).is_some_and(|d| {
        matches!(
            d.name,
            "grass" | "pine_grass" | "dirt" | "coarse_dirt" | "forest_floor" | "moss_block"
        )
    })
}

/// A cell's own small offset (0 or 1 voxel) and its own leaf pattern, so a patch is not stamped copies.
fn hole(x: i32, y: i32, z: i32, salt: u64) -> u64 {
    hash([x, y, z], 0, salt)
}

/// The voxels of stage `s` on the 16 grid.
pub fn voxels(s: u8) -> Vec<Voxel> {
    // The crown: a squashed ball, centre (cx, cy, cz), radii rx and ry. Young is small and pale.
    let (rx, ry, cy) = if s == 0 {
        (3.6_f32, 3.2_f32, 4.0_f32)
    } else {
        (6.8, 5.6, 7.4)
    };
    let (cx, cz) = (7.5_f32, 7.5_f32);
    // The crown is a few chunky lobes (boxes with their edges rounded off), so it reads leafy and lumpy, and the
    // flat faces keep the mesh small. (x0, y0, z0, x1, y1, z1), inclusive.
    let lobes: &[[i32; 6]] = if s == 0 {
        &[[5, 1, 5, 10, 5, 10], [6, 5, 6, 9, 7, 9], [4, 2, 6, 5, 4, 9]]
    } else {
        &[
            [2, 2, 2, 13, 10, 13],
            [4, 10, 4, 11, 12, 11],
            [1, 4, 4, 2, 9, 11],
            [13, 3, 5, 14, 8, 10],
            [5, 5, 1, 10, 10, 1],
            [4, 4, 14, 11, 9, 14],
            [6, 12, 6, 9, 13, 9],
        ]
    };
    let inside = |x: i32, y: i32, z: i32| -> bool {
        lobes.iter().any(|l| {
            let inx = (l[0]..=l[3]).contains(&x);
            let iny = (l[1]..=l[4]).contains(&y);
            let inz = (l[2]..=l[5]).contains(&z);
            let edges = u8::from(x == l[0] || x == l[3])
                + u8::from(y == l[1] || y == l[4])
                + u8::from(z == l[2] || z == l[5]);
            inx && iny && inz && edges < 2
        })
    };
    let mut grid = vec![None::<Rgb>; (G * G * G) as usize];
    let at = |x: i32, y: i32, z: i32| ((y * G + z) * G + x) as usize;
    for y in 0..G {
        for z in 0..G {
            for x in 0..G {
                if !inside(x, y, z) {
                    continue;
                }
                // Light from above and the south-west; grid-snapped steps, darker underneath and inside.
                let up = (y as f32 + 0.5 - cy) / ry;
                let side = ((x as f32 - cx) - (z as f32 - cz)) / (2.0 * rx);
                let lum = up * 0.8 - side * 0.12;
                let fleck = hole(x, y, z, 0x5A) % 11 == 0;
                let rgb = if lum > 0.35 {
                    if s == 0 {
                        YOUNG_LIT
                    } else {
                        LEAF_LIT
                    }
                } else if lum > -0.05 {
                    if fleck {
                        LEAF_LIT
                    } else {
                        LEAF_MID
                    }
                } else if lum > -0.45 {
                    LEAF_SHADE
                } else {
                    LEAF_DEEP
                };
                grid[at(x, y, z)] = Some(rgb);
            }
        }
    }
    // The stem: a short woody foot under the crown, with two roots splaying out.
    let foot = (cy - ry).max(0.0) as i32 + 1;
    for y in 0..foot.max(1) {
        for (x, z) in [(7, 7), (8, 7), (7, 8), (8, 8)] {
            grid[at(x, y, z)] = Some(if x == 8 { STEM_SHADE } else { STEM });
        }
    }
    if s > 0 {
        grid[at(6, 0, 7)] = Some(STEM);
        grid[at(9, 0, 8)] = Some(STEM_SHADE);
    }
    // The cherries: pairs hung from the outer leaves, on the lit half more than the shade. Each cherry is 2 by 2 by 2
    // with a bright fleck on its upper corner and a green stalk above.
    if s >= 2 {
        let spots: &[(i32, i32, i32)] = &[
            (2, 8, 5),
            (11, 9, 3),
            (5, 11, 12),
            (12, 6, 10),
            (7, 12, 2),
            (3, 5, 10),
            (9, 4, 13),
            (13, 10, 7),
            (1, 9, 9),
            (8, 13, 8),
            (10, 7, 1),
            (4, 3, 3),
        ];
        let n = if s == 2 { 5 } else { spots.len() };
        for &(x, y, z) in &spots[..n] {
            // March out from the crown's middle toward the spot until the leaves end, and hang the cherry there,
            // sunk one voxel into the leaves so it sits on the crown.
            let (dx, dy, dz) = (x as f32 - 7.5, y as f32 - 7.0, z as f32 - 7.5);
            let len = (dx * dx + dy * dy + dz * dz).sqrt().max(0.01);
            let mut t = 0.0;
            let mut last = (7, 7, 7);
            while t < 12.0 {
                let (px, py, pz) = (
                    (7.5 + dx / len * t).floor() as i32,
                    (7.0 + dy / len * t).floor() as i32,
                    (7.5 + dz / len * t).floor() as i32,
                );
                if !(0..G).contains(&px) || !(0..G).contains(&py) || !(0..G).contains(&pz) {
                    break;
                }
                if grid[at(px, py, pz)].is_none() {
                    break;
                }
                last = (px, py, pz);
                t += 0.5;
            }
            let (px, py, pz) = last;
            put_cherry(
                &mut grid,
                px - i32::from(dx < 0.0),
                py - 1,
                pz - i32::from(dz < 0.0),
                at,
            );
        }
    }
    // Only the voxels with an open side are kept: the inside of the crown is never seen.
    let filled = |x: i32, y: i32, z: i32| {
        (0..G).contains(&x)
            && (0..G).contains(&y)
            && (0..G).contains(&z)
            && grid[at(x, y, z)].is_some()
    };
    let mut out = Vec::new();
    for y in 0..G {
        for z in 0..G {
            for x in 0..G {
                let Some(rgb) = grid[at(x, y, z)] else {
                    continue;
                };
                let open = [
                    (1, 0, 0),
                    (-1, 0, 0),
                    (0, 1, 0),
                    (0, -1, 0),
                    (0, 0, 1),
                    (0, 0, -1),
                ]
                .iter()
                .any(|&(dx, dy, dz)| !filled(x + dx, y + dy, z + dz));
                if open || y == 0 {
                    out.push(Voxel {
                        x: x as u8,
                        y: y as u8,
                        z: z as u8,
                        rgb,
                    });
                }
            }
        }
    }
    out
}

/// One 2-voxel cherry with its stalk, its low corner at (`x`, `y`, `z`), pushed out to the crown's surface side.
fn put_cherry(
    grid: &mut [Option<Rgb>],
    x: i32,
    y: i32,
    z: i32,
    at: impl Fn(i32, i32, i32) -> usize,
) {
    let mut set = |x: i32, y: i32, z: i32, rgb: Rgb| {
        if (0..G).contains(&x) && (0..G).contains(&y) && (0..G).contains(&z) {
            grid[at(x, y, z)] = Some(rgb);
        }
    };
    for dy in 0..2 {
        for dz in 0..2 {
            for dx in 0..2 {
                let rgb = match (dx, dy, dz) {
                    (0, 1, 0) => CHERRY_LIT,
                    (1, 0, 1) => CHERRY_SHADE,
                    _ => CHERRY_MID,
                };
                set(x + dx, y + dy, z + dz, rgb);
            }
        }
    }
    set(x, y + 2, z, STALK);
}

/// The cherry item: two cherries on stalks that meet at a leaf, on the 16 grid.
pub fn cherry_voxels() -> Vec<Voxel> {
    let mut grid = vec![None::<Rgb>; (G * G * G) as usize];
    let at = |x: i32, y: i32, z: i32| ((y * G + z) * G + x) as usize;
    // Two fat cherries, 4 voxels across, low and apart.
    for (ox, oy) in [(2, 1), (9, 2)] {
        for y in 0..4 {
            for z in 6..10 {
                for x in 0..4 {
                    let corner = (x == 0 || x == 3) && (y == 0 || y == 3);
                    let zedge = z == 6 || z == 9;
                    if corner && zedge {
                        continue;
                    }
                    let rgb = if (x, y) == (1, 2) || (x, y) == (1, 3) {
                        CHERRY_LIT
                    } else if x == 3 || y == 0 {
                        CHERRY_SHADE
                    } else {
                        CHERRY_MID
                    };
                    grid[at(ox + x, oy + y, z)] = Some(rgb);
                }
            }
        }
    }
    // The stalks climb inward to a joint, with a leaf off it.
    for (x, y) in [
        (4, 5),
        (5, 6),
        (5, 7),
        (6, 8),
        (7, 9),
        (10, 6),
        (9, 7),
        (9, 8),
        (8, 9),
        (7, 10),
    ] {
        grid[at(x, y, 8)] = Some(STALK);
    }
    for (x, y) in [(8, 11), (9, 11), (9, 12), (10, 12), (10, 13), (11, 12)] {
        grid[at(x, y, 8)] = Some(LEAF_MID);
    }
    let mut out = Vec::new();
    for (i, c) in grid.iter().enumerate() {
        if let Some(rgb) = *c {
            let i = i as i32;
            out.push(Voxel {
                x: (i % G) as u8,
                y: (i / (G * G)) as u8,
                z: (i / G % G) as u8,
                rgb,
            });
        }
    }
    out
}

const SPRITES: [&str; 4] = [
    "model_cherry_bush_0",
    "model_cherry_bush_1",
    "model_cherry_bush_2",
    "model_cherry_bush_3",
];

/// The sprites, for the library: one per stage.
pub fn sprites() -> Vec<(&'static str, Vec<Voxel>)> {
    (0..=RIPE)
        .map(|s| (SPRITES[usize::from(s)], voxels(s)))
        .collect()
}

/// The prop a placed bush is drawn as.
pub fn prop(block: BlockId, x: i32, y: i32, z: i32) -> Option<Prop> {
    let s = stage_of(block)?;
    let id = crate::ground::sprites().get(SPRITES[usize::from(s)], None, 1)?;
    Some(Prop::at(x, y, z, id))
}

/// The box a bush at stage `s` fills, as fractions of its cell.
pub fn bounds(s: u8) -> [f32; 6] {
    if s == 0 {
        [
            4.0 / 16.0,
            0.0,
            4.0 / 16.0,
            12.0 / 16.0,
            8.0 / 16.0,
            12.0 / 16.0,
        ]
    } else {
        [
            1.0 / 16.0,
            0.0,
            1.0 / 16.0,
            15.0 / 16.0,
            13.0 / 16.0,
            15.0 / 16.0,
        ]
    }
}

/// The model groups, for `model::register`: each stage on its own, standing on the ground, walked through.
pub fn groups() -> Vec<Vec<StateDef>> {
    (0..=RIPE)
        .map(|s| {
            vec![StateDef {
                id: stage_id(s),
                attach: Attach::Floor,
                bounds: bounds(s),
                collide: None,
                free: false,
                prop: true,
                joins: false,
                base_override: None,
            }]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_stages_are_walk_through_plant_models() {
        for s in 0..=RIPE {
            let id = stage_id(s);
            let d = blocks::def(id).unwrap();
            assert_eq!(d.material, terrane_core::registry::Material::Plant);
            assert_eq!(d.shape, terrane_core::registry::Shape::Model);
            assert!(!d.solid);
            assert_eq!(stage_of(id), Some(s));
        }
        assert!(!is_bush(terrane_core::block::AIR));
        assert!(!is_bush(stage_id(0) - 1) && !is_bush(stage_id(RIPE) + 1));
        assert!(has_fruit(stage_id(2)) && has_fruit(stage_id(3)) && !has_fruit(stage_id(1)));
    }

    #[test]
    fn a_bush_grows_one_stage_per_period_and_stops_ripe() {
        let pos = [12, 70, -40];
        let p = period(pos);
        assert!(
            p >= TICKS_PER_STAGE * 3 / 4 && p <= TICKS_PER_STAGE * 5 / 4,
            "{p}"
        );
        let (mut s, mut t) = (0, 0);
        while t < p * 5 {
            let n = grow(s, pos, t, t + SCAN_TICKS);
            assert!(n == s || n == s + 1);
            s = n;
            t += SCAN_TICKS;
        }
        assert_eq!(s, RIPE);
        // Two bushes do not keep step.
        assert_ne!(period([0, 0, 0]), period([1, 0, 0]));
    }

    #[test]
    fn picks_give_more_when_doubled_and_nothing_bare() {
        for n in 0..20 {
            assert_eq!(pick(1, [3, 4, 5], n), 0);
            assert!((0..=1).contains(&pick(2, [3, 4, 5], n)));
            assert!((2..=3).contains(&pick(3, [3, 4, 5], n)));
        }
    }

    #[test]
    fn the_art_stays_in_the_cell_and_fruit_shows_on_the_fruiting_stages() {
        for s in 0..=RIPE {
            let v = voxels(s);
            assert!(!v.is_empty());
            assert!(v
                .iter()
                .all(|q| (q.x as i32) < G && (q.y as i32) < G && (q.z as i32) < G));
            let red = v
                .iter()
                .filter(|q| q.rgb == CHERRY_MID || q.rgb == CHERRY_LIT)
                .count();
            match s {
                0 | 1 => assert_eq!(red, 0),
                2 => assert!(red > 10),
                _ => assert!(red > 2 * 10),
            }
        }
        assert!(voxels(0).len() < voxels(1).len());
        assert!(!cherry_voxels().is_empty());
    }
}
