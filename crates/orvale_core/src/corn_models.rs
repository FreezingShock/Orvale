//! The corn model: eight stages (0 just sown to 7 ripe, as `crops::RIPE`), in the same fine voxels and box as the
//! cereals (`crop_models::GRID` across, `crop_models::SIDE` up). Corn is the tall crop: a ripe stalk reaches the top of
//! the box, one and a half blocks.
//!
//! Three upright stalks stand in a cell in a loose square. Each is one cell thick with a lighter node every few cells,
//! and long leaves leave it in turn, rising and then drooping over at the tip:
//!
//! - 0 to 2: a spike of two or three leaves, then a short stalk with a rosette of arching leaves.
//! - 3 to 4: knee high, then shoulder high, leaves in a spiral up the stalk.
//! - 5: the tassel opens at the top, a golden-brown fan.
//! - 6: a green husk on the stalk with a tuft of pale silk.
//! - 7: ripe. The leaves turn olive, the silk browns and the husk opens to show rows of yellow kernels.
//!
//! Original art in the Orvale sunset palette: greens lean warm, the feet fall toward blue-purple, never black.
use terrane_core::fine::Voxel;

use crate::crop_models::{hash, mix, Model, Rgb, DUSK};
use crate::crops::RIPE;

const STEM: Rgb = [0x5E, 0x9A, 0x40];
const NODE: Rgb = [0x8C, 0xBC, 0x58];
const LEAF: Rgb = [0x54, 0x96, 0x3E];
const LEAF_L: Rgb = [0x8A, 0xC4, 0x56];
const SPROUT: Rgb = [0x9C, 0xCC, 0x62];
/// A ripe leaf: olive and straw.
const TURN: Rgb = [0x98, 0x9C, 0x46];
const TURN_L: Rgb = [0xBC, 0xB4, 0x5C];
const TASSEL: Rgb = [0xC4, 0x9A, 0x4A];
const TASSEL_L: Rgb = [0xE4, 0xC0, 0x6C];
const HUSK: Rgb = [0x4E, 0x8E, 0x3A];
const HUSK_L: Rgb = [0x7C, 0xB4, 0x4C];
const HUSK_DRY: Rgb = [0xA4, 0xA0, 0x54];
const SILK: Rgb = [0xE8, 0xDC, 0xA0];
const SILK_BROWN: Rgb = [0x9A, 0x6E, 0x3E];
const KERNEL: Rgb = [0xEC, 0xB8, 0x2C];
const KERNEL_L: Rgb = [0xFC, 0xDC, 0x5C];

/// The eight ways a leaf can leave the stalk.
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

/// Per stage: (stalk height in cells, leaves per stalk, leaf length).
const STAGES: [(i32, usize, i32); 8] = [
    (3, 2, 2),  // 0 sprout
    (6, 3, 3),  // 1 seedling
    (10, 4, 4), // 2 shoot
    (14, 5, 5), // 3 knee high
    (19, 6, 6), // 4 shoulder high
    (23, 6, 7), // 5 tassel
    (26, 6, 7), // 6 silk
    (29, 6, 7), // 7 ripe
];

/// Where the three stalks of a cell stand, in a loose square so a row of cells does not read as a grid. The second
/// variant shifts them a little.
pub const STALKS: [[(i32, i32); 3]; 2] = [[(5, 5), (14, 7), (8, 15)], [(6, 7), (15, 5), (6, 14)]];

pub fn model(stage: u8, v: u8) -> Vec<Voxel> {
    let stage = stage.min(RIPE);
    let mut m = Model::new();
    for (p, &(sx, sz)) in STALKS[usize::from(v.min(1))].iter().enumerate() {
        stalk(&mut m, sx, sz, stage, v, p as u32);
    }
    m.done()
}

fn stalk(m: &mut Model, sx: i32, sz: i32, stage: u8, v: u8, p: u32) {
    let (height, leaves, len) = STAGES[usize::from(stage)];
    let ripe = stage == RIPE;
    let rot = usize::from(v) * 3 + p as usize * 2 + usize::from(stage > 4);
    // The stalk: a dusk foot, then green with a lighter node every fifth cell.
    for y in 0..height {
        let c = if y == 0 {
            mix(STEM, DUSK, 0.3)
        } else if stage == 0 {
            SPROUT
        } else if y % 5 == 4 {
            if ripe {
                TURN_L
            } else {
                NODE
            }
        } else if ripe && y > 12 {
            mix(STEM, TURN, 0.5)
        } else {
            STEM
        };
        m.set(sx, y, sz, c);
    }
    // Leaves in a spiral, the lowest longest; each rises off the stalk, arches and droops over its tip.
    for i in 0..leaves {
        let h = hash(
            i as u32 * 29 + p * 71 + u32::from(v) * 13,
            u32::from(stage) * 17 + 3,
        );
        let d = DIR8[(i * 3 + rot) % 8];
        let span = (height - 5).max(1);
        let y0 = 1 + (i as i32 * span) / leaves as i32;
        let l = (len - (i as i32 / 3) - (h % 2) as i32).max(2);
        let (px, pz) = (-d.1, d.0);
        for t in 1..=l {
            // Up first, level at the arch, then drooping toward the tip.
            let rise = [1, 2, 2, 1, 0, -1, -2][(t - 1).min(6) as usize];
            let y = (y0 + rise).clamp(0, height - 1);
            let (x, z) = (sx + d.0 * t, sz + d.1 * t);
            let base = if ripe {
                TURN
            } else if stage == 0 {
                SPROUT
            } else {
                LEAF
            };
            let c = if t == 1 {
                mix(base, DUSK, 0.15)
            } else if t == l || (t > 2 && h.wrapping_add(t as u32) % 7 == 0) {
                if ripe {
                    TURN_L
                } else {
                    LEAF_L
                }
            } else {
                base
            };
            m.add(x, y, z, c);
            // The leaf blade is two cells broad through its middle, on the side it droops toward.
            if t > 1 && t < l && stage > 1 {
                m.add(x + px, y, z + pz, mix(c, LEAF_L, 0.15));
            }
        }
    }
    // The tassel: a fan of golden-brown spikes at the top, opening from stage 5.
    if stage >= 5 {
        let top = height - 1;
        let col = if ripe { TASSEL } else { TASSEL_L };
        for (k, &(dx, dz)) in DIR8.iter().enumerate().step_by(2) {
            let arm = if (k as u32 + p) % 2 == 0 { 3 } else { 2 };
            for t in 1..=arm {
                m.add(sx + dx * t, top - (t / 2), sz + dz * t, col);
            }
        }
        m.set(sx, top, sz, TASSEL_L);
    }
    // The ear: from stage 6 a husk stands against the stalk, silk at its tip; ripe, the husk opens on kernels.
    if stage >= 6 {
        let d = DIR8[(p as usize * 2 + usize::from(v)) % 8];
        let (ex, ez) = (sx + d.0, sz + d.1);
        let base = height * 11 / 20;
        let ear = if ripe { 6 } else { 5 };
        for k in 0..ear {
            let y = base + k;
            let husk = if ripe { HUSK_DRY } else { HUSK };
            let light = if ripe { HUSK } else { HUSK_L };
            // Ripe: the upper cells show kernels where the husk has peeled away.
            let c = if ripe && k >= 2 {
                if (k + p as i32) % 2 == 0 {
                    KERNEL
                } else {
                    KERNEL_L
                }
            } else if k % 2 == 1 {
                light
            } else {
                husk
            };
            m.add(ex, y, ez, c);
            // The ear is two cells thick: its second face beside the first.
            m.add(ex - d.1, y, ez + d.0, c);
        }
        // The silk leaves the tip of the ear: pale while green, brown when ripe.
        let silk = if ripe { SILK_BROWN } else { SILK };
        let tip = base + ear;
        m.add(ex, tip, ez, silk);
        m.add(ex + d.0, tip, ez + d.1, silk);
        m.add(ex + d.0, tip - 1, ez + d.1, silk);
    }
}
