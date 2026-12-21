//! The onion model: eight stages (0 just sown to 7 ripe, as `crops::RIPE`), in the same fine voxels and box as the
//! cereals (`crop_models::GRID` across). Onions are a low row crop: tidy plants of hollow green quills with a bulb
//! swelling at the foot.
//!
//! - 0 to 2: one, then a few thin quills, no bulb yet.
//! - 3 to 5: the quills stand up tall and the bulb starts to show, its top sitting just proud of the soil.
//! - 6: a full round bulb, the quills tall and starting to lean.
//! - 7: ripe. The quills stand tallest, bow over at the tip and turn straw yellow, the bulb is a big gold-brown dome with papery skin.
//!
//! Original art in the Orvale sunset palette: greens lean warm, the feet fall toward blue-purple, never black.
use terrane_core::fine::Voxel;

use crate::crop_models::{hash, mix, Model, Rgb, DUSK};
use crate::crops::RIPE;

const QUILL_D: Rgb = [0x4A, 0x8A, 0x3E];
const QUILL: Rgb = [0x6C, 0xAE, 0x48];
const QUILL_L: Rgb = [0x9C, 0xD0, 0x5E];
const SPROUT: Rgb = [0xA4, 0xD0, 0x68];
const STRAW: Rgb = [0xC4, 0xB0, 0x56];
const STRAW_L: Rgb = [0xE0, 0xCC, 0x74];
const WHITE: Rgb = [0xE8, 0xE4, 0xC4];
const SKIN_D: Rgb = [0xA8, 0x6A, 0x30];
const SKIN: Rgb = [0xCC, 0x8C, 0x40];
const SKIN_L: Rgb = [0xE8, 0xB0, 0x5C];
const ROOTS: Rgb = [0xD8, 0xCC, 0xA8];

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

/// Per stage: (quill height in cells, quills per plant, bulb radius in cells).
const STAGES: [(i32, usize, i32); 8] = [
    (3, 1, 0),  // 0 sprout
    (5, 2, 0),  // 1 seedling
    (7, 3, 0),  // 2 shoot
    (9, 4, 1),  // 3 quills
    (10, 5, 2), // 4 bulbing
    (11, 6, 2), // 5 swelling
    (12, 6, 3), // 6 full
    (16, 6, 3), // 7 ripe, quills bowed over at the tip
];

/// Where the four plants of a cell stand; the second variant shifts them a little.
pub const PLANTS: [[(i32, i32); 4]; 2] = [
    [(5, 5), (14, 6), (6, 14), (15, 14)],
    [(6, 6), (14, 5), (5, 15), (14, 15)],
];

pub fn model(stage: u8, v: u8) -> Vec<Voxel> {
    let stage = stage.min(RIPE);
    let mut m = Model::new();
    for (p, &(px, pz)) in PLANTS[usize::from(v.min(1))].iter().enumerate() {
        plant(&mut m, px, pz, stage, v, p as u32);
    }
    m.done()
}

fn plant(m: &mut Model, px: i32, pz: i32, stage: u8, v: u8, p: u32) {
    let (height, quills, br) = STAGES[usize::from(stage)];
    let ripe = stage == RIPE;
    // The bulb: a squat dome sitting on the soil, its crown tapering into the quills.
    if br > 0 {
        for y in 0..br {
            let r = if y == 0 { br } else { br - y / 2 };
            for x in -r..=r {
                for z in -r..=r {
                    if x * x + z * z > r * r + r / 2 {
                        continue;
                    }
                    let c = if ripe || stage == 6 {
                        if x + z > 0 {
                            SKIN_D
                        } else if y == br - 1 || (x < 0 && z < 0) {
                            SKIN_L
                        } else {
                            SKIN
                        }
                    } else if y == 0 {
                        mix(WHITE, DUSK, 0.1)
                    } else {
                        WHITE
                    };
                    m.add(px + x, y, pz + z, c);
                }
            }
        }
        // Wispy roots at the foot.
        if ripe {
            m.add(px - br, 0, pz, ROOTS);
            m.add(px, 0, pz + br, ROOTS);
        }
    }
    // The quills: thin hollow blades fanning up from the crown; ripe, they flop over and dry out.
    for i in 0..quills {
        let h = hash(
            i as u32 * 31 + p * 57 + u32::from(v) * 11,
            u32::from(stage) * 13 + 5,
        );
        let d = DIR8[(i * 3 + p as usize + usize::from(v)) % 8];
        let len = (height - (h % 3) as i32).max(2);
        let lean = if stage == 0 {
            0
        } else if ripe {
            2
        } else {
            1 + i32::from(stage >= 6)
        };
        let base_y = (br - 1).max(0);
        for t in 0..len {
            let (x, y, z);
            if ripe && t > len * 3 / 4 {
                // The top quarter droops over to the side.
                let k = t - len * 3 / 4;
                x = px + d.0 * (1 + (k + 1) / 2 + lean / 2);
                z = pz + d.1 * (1 + (k + 1) / 2 + lean / 2);
                y = base_y + len * 3 / 4 - k / 2;
            } else {
                x = px + d.0 * (t * lean / len.max(1)).min(2);
                z = pz + d.1 * (t * lean / len.max(1)).min(2);
                y = base_y + t;
            }
            let base = if ripe {
                STRAW
            } else if stage == 0 {
                SPROUT
            } else {
                QUILL
            };
            let c = if t == 0 {
                mix(WHITE, DUSK, 0.1)
            } else if t == len - 1 {
                if ripe {
                    STRAW_L
                } else {
                    QUILL_L
                }
            } else if t < 2 {
                if ripe {
                    STRAW
                } else {
                    QUILL_D
                }
            } else {
                base
            };
            m.add(x.clamp(0, 19), y.max(0), z.clamp(0, 19), c);
        }
    }
}
