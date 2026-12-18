//! The rice model: eight stages (0 just sown to 7 ripe, as `crops::RIPE`), in the same fine voxels and box as the
//! cereals (`crop_models::GRID` across, `crop_models::SIDE` up).
//!
//! A paddy plant is a dense hill, not a stand of single stalks: four hills to a cell, each a fan of slender blades that
//! arch out and over at the tips. The plant builds upward and fuller every stage (tested with the cereals):
//!
//! - 0 to 2: a few short, pale green blades, bright against the wet soil.
//! - 3 to 4: tillering, each hill fans out to five or six arching blades, a deeper green.
//! - 5: the first panicles push out of the sheath at the top of the hill, still green.
//! - 6: the panicles open and begin to droop, pale green going to straw at the tips.
//! - 7: ripe. The blades turn olive, and each hill carries heavy golden panicles bowed over under their grain.
//!
//! Original art in the Orvale sunset palette: greens lean warm, the feet fall toward blue-purple, never black.
use terrane_core::fine::Voxel;

use crate::crop_models::{hash, mix, Model, Rgb, DUSK};
use crate::crops::RIPE;

const LEAF: Rgb = [0x5E, 0xA6, 0x44];
const LEAF_L: Rgb = [0x92, 0xCC, 0x58];
/// The sheath and the pale new growth of a young hill.
const SHEATH: Rgb = [0x9C, 0xC4, 0x6C];
/// The ripe blade, turning: olive and straw.
const TURN: Rgb = [0x9A, 0x9A, 0x4A];
const GRAIN_G: Rgb = [0xB4, 0xD0, 0x62];
const GRAIN_P: Rgb = [0xDC, 0xD0, 0x7C];
const GRAIN: Rgb = [0xE8, 0xBE, 0x4C];
const GRAIN_L: Rgb = [0xFA, 0xDC, 0x88];

/// The eight ways a blade can lean.
const DIR8: [(i32, i32); 8] = [
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
];

/// Per stage: (blade height, blades per hill, how far the tips lean out, panicle length).
const STAGES: [(i32, usize, i32, i32); 8] = [
    (3, 2, 1, 0),  // 0 sprout
    (5, 3, 1, 0),  // 1 seedling
    (8, 3, 2, 0),  // 2 shoot
    (12, 4, 3, 0), // 3 tillering
    (15, 4, 3, 0), // 4 the hill fills out
    (18, 4, 4, 3), // 5 panicles pushing out
    (20, 4, 4, 5), // 6 panicles opening and bowing
    (22, 4, 5, 7), // 7 ripe, heavy golden panicles
];

/// Where the four hills of a cell stand, in a loose square so a row of cells does not read as a grid. The second
/// variant shifts them a little.
pub const HILLS: [[(i32, i32); 4]; 2] = [
    [(5, 5), (14, 6), (6, 14), (15, 15)],
    [(6, 6), (15, 5), (5, 15), (14, 14)],
];

pub fn model(stage: u8, v: u8) -> Vec<Voxel> {
    let stage = stage.min(RIPE);
    let mut m = Model::new();
    for (p, &(hx, hz)) in HILLS[usize::from(v.min(1))].iter().enumerate() {
        hill(&mut m, hx, hz, stage, v, p as u32);
    }
    m.done()
}

/// How far out a blade of height `l` has leaned at height `k`: a smooth arch, `out_max` cells at the tip.
fn arch(out_max: i32, k: i32, l: i32) -> i32 {
    (out_max * k * (k + l) + l * l) / (2 * l * l)
}

fn hill(m: &mut Model, hx: i32, hz: i32, stage: u8, v: u8, p: u32) {
    let (height, blades, spread, panicle) = STAGES[usize::from(stage)];
    let rot = usize::from(v) * 3 + p as usize * 2 + usize::from(stage);
    for i in 0..blades {
        let d = DIR8[(i * 8 / blades + rot) % 8];
        let h = hash(
            i as u32 * 31 + p * 97 + u32::from(v) * 11,
            u32::from(stage) * 13 + 5,
        );
        // Blades differ in height; the middle ones stand tallest.
        let l = (height - (h % 4) as i32 - i32::from(i % 2 == 1)).max(2);
        let out_max = (spread - i32::from(i % 3 == 0)).max(1);
        for k in 0..l {
            // Straight up from the foot, then arching out more and more toward the tip.
            let out = arch(out_max, k, l);
            // Odd blades stand one cell out from the hill's middle, so the foot is a clump and not one thick pole.
            let foot = i32::from(stage > 2);
            let (x, y, z) = (hx + d.0 * (out + foot), k, hz + d.1 * (out + foot));
            let base = if stage == RIPE {
                TURN
            } else if stage <= 2 {
                SHEATH
            } else {
                LEAF
            };
            // Smooth along the blade: a dusk foot, a pale sheath, then the blade colour; at most a rare light fleck
            // on the upper half, so a field reads as soft blades and not as speckled poles.
            let c = if k == 0 {
                mix(base, DUSK, 0.3)
            } else if k < 3 && stage > 2 {
                SHEATH
            } else if k > l / 2 && h.wrapping_add(k as u32) % 13 == 0 && stage < RIPE {
                LEAF_L
            } else if k * 3 > l * 2 && stage > 2 {
                mix(base, LEAF_L, 0.35)
            } else {
                base
            };
            m.add(x, y, z, c);
        }
        // A panicle on every other blade: a thin stem rises two cells above the blade's tip, then the head arcs out and
        // hangs down, a single string of grains with a short fringe, bowed over by its weight.
        if panicle > 0 && i % 2 == 0 {
            let out = arch(out_max, l - 1, l) + i32::from(i % 2 == 1);
            let (tx, tz) = (hx + d.0 * out, hz + d.1 * out);
            let (px, pz) = (-d.1, d.0);
            let top = l + 1;
            let stem = if stage < 6 { GRAIN_G } else { TURN };
            m.set(tx, l, tz, stem);
            m.set(tx, top, tz, stem);
            for k in 0..panicle {
                // From the stem top: out, out, then down and out, down, down.
                let (ox, dy) =
                    [(0, 1), (1, 1), (2, 0), (2, -1), (3, -2), (3, -3), (3, -4)][k.min(6) as usize];
                let col = if stage < 6 {
                    GRAIN_G
                } else if stage == 6 {
                    if k > panicle / 2 {
                        GRAIN_P
                    } else {
                        GRAIN_G
                    }
                } else if k % 2 == 1 {
                    GRAIN_L
                } else {
                    GRAIN
                };
                let (gx, gy, gz) = (tx + d.0 * ox, top + dy - 1, tz + d.1 * ox);
                m.set(gx, gy.max(3), gz, col);
                // A grain to the side on every third cell: the fringe that makes the head read as a head.
                if stage >= 6 && k % 3 == 2 {
                    m.add(gx + px, gy.max(3), gz + pz, GRAIN_P);
                }
            }
        }
    }
}
