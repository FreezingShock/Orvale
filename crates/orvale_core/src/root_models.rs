//! The root crop models: carrot and potato, eight stages each (0 just sown to 7 ripe, as `crops::RIPE`), in the same
//! fine voxels and box as the cereals (`crop_models::GRID` across, `crop_models::SIDE` up).
//!
//! Nate's references (17 Dec 2026): a few full plants per cell rather than a stand, and the root itself shows. So:
//!
//! - A cell holds three carrots in a loose triangle. Each is a clump of broad, mottled blades fanning up and out from
//!   its crown, and from the second stage its orange shoulder sits on the soil under them, wider and taller every
//!   stage, banded and bevelled when ripe. Ripe they stand about one block high.
//! - A potato is a leafy vine: stems curving up and out from the middle, round leaves along them and a tuft at each
//!   tip. Each stem keeps its own way and its own tuber at the foot from stage to stage, so the plant builds upward:
//!   tubers swell from the third stage, it buds at stage 5, flowers pale lilac with a gold eye at 6, and when ripe its
//!   leaves turn and the tubers are full and plump.
//!
//! Every stage is taller and fuller than the last (tested with the cereals in `crop_models`). Original art in the
//! Orvale sunset palette: greens and roots lean warm, the low shade falls toward blue-purple, never black.
use terrane_core::fine::Voxel;

use crate::crop_models::{hash, mix, Model, Rgb, DUSK};
use crate::crops::{Crop, RIPE};

/// The eight ways a blade or a stem can lean, round the compass.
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

// Carrot greens: fresh and a little yellow, mottled light and dark like the references' broad tops.
const C_LEAF_D: Rgb = [0x3A, 0x76, 0x36];
const C_LEAF: Rgb = [0x56, 0x9E, 0x3C];
const C_LEAF_L: Rgb = [0x86, 0xC4, 0x4C];
const C_STEM: Rgb = [0x6E, 0xA8, 0x48];
// The carrot's root: deep orange low and at the rings, warm orange, a light top and a cream glint.
const ROOT_D: Rgb = [0xC2, 0x56, 0x24];
const ROOT: Rgb = [0xE8, 0x7E, 0x2C];
const ROOT_L: Rgb = [0xFA, 0xA6, 0x48];
const ROOT_HI: Rgb = [0xFF, 0xCE, 0x84];

// Potato greens: deeper and bluer than the carrot's, so the two rows tell apart at a glance.
const P_LEAF_D: Rgb = [0x2E, 0x62, 0x3A];
const P_LEAF: Rgb = [0x46, 0x86, 0x42];
const P_LEAF_L: Rgb = [0x72, 0xAE, 0x52];
const P_STEM: Rgb = [0x5A, 0x8E, 0x46];
// The ripe vine turning: straw and olive.
const P_TURN: Rgb = [0xB4, 0xA4, 0x52];
// Tubers: sandy tan with a lit top and darker eyes.
const TUBER_D: Rgb = [0xA6, 0x7C, 0x4A];
const TUBER: Rgb = [0xD2, 0xA8, 0x66];
const TUBER_L: Rgb = [0xEC, 0xCA, 0x88];
const TUBER_EYE: Rgb = [0x8A, 0x62, 0x40];
// The pale runner joining a tuber to the vine's foot.
const RUNNER: Rgb = [0xB8, 0xA0, 0x6C];
// Flowers: pale lilac petals round a gold eye; buds a cream green.
const PETAL: Rgb = [0xE4, 0xD4, 0xF2];
const PETAL_D: Rgb = [0xBC, 0xA6, 0xDA];
const EYE: Rgb = [0xFF, 0xC8, 0x3C];
const BUD: Rgb = [0xD6, 0xE2, 0xA8];

/// The model of a root crop at `stage` (0 to `RIPE`), variant `v` (0 or 1). Cereals are `crop_models::model`.
pub fn model(crop: Crop, stage: u8, v: u8) -> Vec<Voxel> {
    let mut m = Model::new();
    match crop {
        Crop::Potato => potato(&mut m, stage.min(RIPE), v),
        _ => carrot(&mut m, stage.min(RIPE), v),
    }
    m.done()
}

/// The crown cell a blade or stem leaves from: of the two-by-two crown round `(px, pz)` (cells `px - 1` and `px`),
/// the one on the side the lean points to, so stems leave the middle on their own side.
fn crown(px: i32, pz: i32, d: (i32, i32), i: usize) -> (i32, i32) {
    let pick = |c: i32, a: i32| match a.signum() {
        1 => c,
        -1 => c - 1,
        _ => c - 1 + (i % 2) as i32,
    };
    (pick(px, d.0), pick(pz, d.1))
}

/// A leaf colour from the mottle: mostly the mid green, a light fleck or a dark one by the cell's hash.
fn mottle(h: u32, d: Rgb, mid: Rgb, l: Rgb) -> Rgb {
    // Few flecks, so runs of one colour still merge in the mesh and a field stays cheap.
    match h % 9 {
        0 | 1 => l,
        2 => d,
        _ => mid,
    }
}

// --- Carrot ---------------------------------------------------------------------------------------------------

/// Per stage: (blade length, blades per plant, how far the tips lean out, root width, root height).
const CARROT: [(i32, usize, i32, i32, i32); 8] = [
    (3, 2, 1, 0, 0),  // 0 sprout: two tiny blades
    (5, 3, 1, 2, 1),  // 1 seedling: the first orange at the crown
    (7, 3, 2, 2, 1),  // 2 shoot
    (9, 4, 2, 2, 2),  // 3 leafy
    (11, 4, 3, 3, 2), // 4 bushy
    (12, 4, 3, 4, 2), // 5 the shoulder shows
    (14, 4, 4, 4, 3), // 6 swelling
    (16, 4, 4, 5, 3), // 7 ripe: full orange tops, about a block high with their leaves
];

/// Where the three carrots of a cell stand (Nate's references, 17 Dec: a few carrots to a block, not one), in a loose
/// triangle so a row of cells doesn't read as a grid. The second variant turns the triangle a quarter.
pub const CARROT_SPOTS: [[(i32, i32); 3]; 2] =
    [[(6, 6), (15, 9), (8, 15)], [(6, 14), (11, 5), (15, 13)]];

fn carrot(m: &mut Model, stage: u8, v: u8) {
    for (p, &(px, pz)) in CARROT_SPOTS[usize::from(v.min(1))].iter().enumerate() {
        carrot_plant(m, px, pz, stage, v, p as u32);
    }
}

/// One carrot standing at `(px, pz)`: its orange top sitting on the soil, and a clump of broad, mottled blades fanning
/// up and out from its crown.
fn carrot_plant(m: &mut Model, px: i32, pz: i32, stage: u8, v: u8, p: u32) {
    let (len, blades, spread, w, rh) = CARROT[usize::from(stage)];
    // The root first: a block of orange round the plant's foot, sitting on the soil.
    if w > 0 {
        let lo_x = px - w / 2;
        let lo_z = pz - w / 2;
        let (hi_x, hi_z) = (lo_x + w - 1, lo_z + w - 1);
        for y in 0..rh {
            for x in lo_x..=hi_x {
                for z in lo_z..=hi_z {
                    let edge_x = x == lo_x || x == hi_x;
                    let edge_z = z == lo_z || z == hi_z;
                    // Bevelled: a full root's top corners are cut, so it reads round, not a crate.
                    if w >= 4 && edge_x && edge_z && y == rh - 1 {
                        continue;
                    }
                    let top = y == rh - 1;
                    // Rings: on a tall root, the outside of the middle layer is a darker band.
                    let ring = rh >= 3 && y == 1 && (edge_x || edge_z);
                    let c = if top {
                        if x == hi_x - 1 && z == lo_z + 1 && w >= 3 {
                            ROOT_HI
                        } else {
                            ROOT_L
                        }
                    } else if ring || y == 0 && (x == lo_x || z == hi_z) {
                        ROOT_D
                    } else {
                        ROOT
                    };
                    m.set(x, y, z, c);
                }
            }
        }
    }
    let y0 = rh;
    let rot = usize::from(v) * 3 + usize::from(stage) + p as usize * 2;
    for i in 0..blades {
        let d = DIR8[(i * 8 / blades + rot) % 8];
        let h = hash(
            i as u32 * 37 + u32::from(v) * 7 + p * 101,
            u32::from(stage) * 11 + 3,
        );
        // Blades vary in length; some stand tall and straight, some lean out further.
        let l = (len - (h % 4) as i32).max(2);
        let out_max = (spread - i32::from(i % 3 == 0)).max(1);
        let (cx, cz) = crown(px, pz, d, i);
        // The side a blade's width and lobes go to: across its lean.
        let side = if d.0 != 0 && d.1 != 0 {
            (d.0, 0)
        } else {
            (-d.1, d.0)
        };
        for k in 0..l {
            // Leans out on a curve: straight up near the crown, out more toward the tip.
            let out = (out_max * k * k + (l * l) / 2) / (l * l);
            let (x, y, z) = (cx + d.0 * out, y0 + k, cz + d.1 * out);
            let stem = k < l / 3;
            let c = if k == 0 {
                // The stems' feet fall into the blue-purple shade.
                mix(C_STEM, DUSK, 0.25)
            } else {
                C_STEM
            };
            m.add(x, y, z, c);
            // Above the bare stem, a leaf pad every third cell on alternate sides: the blade is a stalk of rounded,
            // mottled leaflets, like a carrot top's divided leaves, not a stick.
            // Long blades space their pads further apart, so a ripe cell stays inside the crop budget.
            let step = if l >= 12 { 4 } else { 3 };
            if !stem && stage > 0 && (k - l / 3) % step == 0 {
                let s = if ((k - l / 3) / step + i as i32) % 2 == 0 {
                    1
                } else {
                    -1
                };
                let (lx, lz) = (x + side.0 * s, z + side.1 * s);
                leaflet(
                    m,
                    lx,
                    y,
                    lz,
                    (side.0 * s, side.1 * s),
                    h ^ (k as u32 * 29),
                    C_LEAF_D,
                    C_LEAF,
                    C_LEAF_L,
                );
            }
        }
        // The tip: a pad leaning on out the way the blade leans, lighter where the sun catches it.
        let out = (out_max * (l - 1) * (l - 1) + (l * l) / 2) / (l * l);
        let (tx, tz) = (cx + d.0 * out, cz + d.1 * out);
        if stage == 0 {
            m.add(tx + d.0, y0 + l - 1, tz + d.1, C_LEAF_L);
        } else {
            leaflet(
                m,
                tx + d.0,
                y0 + l - 1,
                tz + d.1,
                d,
                h.rotate_left(7),
                C_LEAF_D,
                C_LEAF,
                C_LEAF_L,
            );
        }
    }
}

// --- Potato ---------------------------------------------------------------------------------------------------

/// Per stage: (stem height, stems, lean, tubers). Every number only ever grows, and stem `n` keeps its own way and
/// its own tuber at every stage, so each stage is the last one, bigger (Nate, 17 Dec: it should build upward and get
/// fuller each time, the vines rising out of the potatoes).
const POTATO: [(i32, usize, i32, usize); 8] = [
    (3, 1, 0, 0),  // 0 sprout: one shoot with its first pair of leaves
    (5, 2, 1, 0),  // 1 seedling
    (7, 2, 2, 1),  // 2 shoot: the first tuber swells at the foot
    (9, 3, 2, 2),  // 3 vine
    (11, 4, 3, 3), // 4 bushy
    (13, 5, 4, 4), // 5 in bud
    (15, 5, 4, 5), // 6 in flower
    (18, 5, 5, 6), // 7 ripe: the vine turns, the tubers are full
];

/// The most stems a potato grows; stem `n` always leans the same way, spread round the compass.
const POTATO_STEMS: usize = 6;

/// The way stem `n` of a potato leans: fixed by `n` and the variant alone, never by the stage.
fn potato_dir(n: usize, v: u8) -> (i32, i32) {
    const ORDER: [usize; POTATO_STEMS] = [0, 4, 2, 6, 1, 5];
    DIR8[(ORDER[n] + usize::from(v) * 3) % 8]
}

fn potato(m: &mut Model, stage: u8, v: u8) {
    let (height, stems, spread, tubers) = POTATO[usize::from(stage)];
    let ripe = stage == RIPE;
    // The tubers first, each at the foot of its own stem, out the way that stem leans, so the vine rises from
    // among them and touches them. They swell with the stages.
    for n in 0..tubers {
        let d = potato_dir(n, v);
        let (sx, sy, sz) = match stage {
            0..=3 => (2, 1, 2),
            4..=6 => (2, 2, 2),
            _ if n < 3 => (3, 2, 3),
            _ => (2, 2, 3),
        };
        // A cell or two out from the crown (cells 9 and 10), further as the plant spreads, joined to it by a pale
        // runner along the soil, so the vine visibly grows out of its potatoes.
        let gap = if stage >= 5 { 2 } else { 1 };
        let place = |c: i32, a: i32, size: i32| match a.signum() {
            1 => c + 1 + gap,
            -1 => c - 1 - gap - size,
            _ => c - size / 2 + (n % 2) as i32,
        };
        let (tx, tz) = (place(10, d.0, sx), place(10, d.1, sz));
        let (cx, cz) = crown(10, 10, d, n);
        for r in 1..=gap + 1 {
            m.add(cx + d.0 * r, 0, cz + d.1 * r, RUNNER);
        }
        for y in 0..sy {
            for x in 0..sx {
                for z in 0..sz {
                    let corner = (x == 0 || x == sx - 1) && (z == 0 || z == sz - 1);
                    if sx == 3 && sz == 3 && corner && y == sy - 1 {
                        continue;
                    }
                    let top = y == sy - 1;
                    let eye = top && (x + z + n as i32) % 4 == 1 && sx * sz > 4;
                    let c = if eye {
                        TUBER_EYE
                    } else if top {
                        TUBER_L
                    } else if y == 0 && (x == 0 || z == 0) {
                        TUBER_D
                    } else {
                        TUBER
                    };
                    m.set(tx + x, y, tz + z, c);
                }
            }
        }
    }
    let (leaf_d, leaf, leaf_l) = if ripe {
        (
            mix(P_LEAF_D, P_TURN, 0.3),
            mix(P_LEAF, P_TURN, 0.4),
            mix(P_LEAF_L, P_TURN, 0.5),
        )
    } else {
        (P_LEAF_D, P_LEAF, P_LEAF_L)
    };
    let stem_c = if ripe {
        mix(P_STEM, P_TURN, 0.35)
    } else {
        P_STEM
    };
    for i in 0..stems {
        let d = potato_dir(i, v);
        // Each stem's own numbers come from the stem and variant alone, so it stays put as the plant grows.
        let h = hash(i as u32 * 53 + u32::from(v) * 19, 41);
        // The first stem is the leader and stands tallest; the others are a little shorter in turn.
        let tall = (height - (i as i32 + 1) / 2).max(2);
        let out_max = if i == 0 { spread.min(1) } else { spread };
        let (cx, cz) = crown(10, 10, d, i);
        let side = if d.0 != 0 && d.1 != 0 {
            (d.0, -d.1)
        } else {
            (-d.1, d.0)
        };
        let mut tip = (cx, cz);
        for k in 0..tall {
            // Up from the crown and leaning steadily out, so the plant widens as it grows.
            let out = (out_max * k + tall / 2) / tall;
            let (x, z) = (cx + d.0 * out, cz + d.1 * out);
            let c = if k == 0 {
                mix(stem_c, DUSK, 0.3)
            } else {
                stem_c
            };
            m.add(x, k, z, c);
            tip = (x, z);
            // A round leaf on a short stalk every third cell up, on alternate sides; the stalks lengthen as it grows.
            if k >= 2 && k % 3 == 2 && k + 1 < tall {
                let s = if (k / 3 + i as i32) % 2 == 0 { 1 } else { -1 };
                let reach = match stage {
                    0..=3 => 1,
                    4..=5 => 2,
                    // The ripe vine has dropped its lowest leaves; it is mostly tubers and a turning crown.
                    6 => 3,
                    _ => 2,
                };
                for r in 1..reach {
                    m.add(x + side.0 * s * r, k, z + side.1 * s * r, stem_c);
                }
                let (lx, lz) = (x + side.0 * s * reach, z + side.1 * s * reach);
                leaflet(
                    m,
                    lx,
                    k,
                    lz,
                    (side.0 * s, side.1 * s),
                    h ^ k as u32,
                    leaf_d,
                    leaf,
                    leaf_l,
                );
            }
        }
        // The tuft at the tip: a leaf either side and one on top, the same at every stage.
        let top = tall;
        let (tx, tz) = tip;
        m.add(tx, top, tz, leaf_l);
        for (n, s) in [1, -1].into_iter().enumerate() {
            leaflet(
                m,
                tx + side.0 * s,
                top - 1,
                tz + side.1 * s,
                (side.0 * s, side.1 * s),
                h.rotate_left(n as u32 * 5 + 3),
                leaf_d,
                leaf,
                leaf_l,
            );
        }
        // Buds at stage 5, and flowers on most stems at stage 6, above the tuft.
        if stage == 5 && i % 2 == 0 {
            m.set(tx, top + 1, tz, BUD);
        }
        if stage == 6 && i % 3 != 2 {
            flower(m, tx, top + 1, tz);
        }
    }
}

/// A round potato leaf at the end of its stalk at `(x, y, z)`, the stalk reaching toward `d`: a disc of five cells
/// across the stalk (a cross, standing up), filled out one cell on toward `d`, lit on top and flecked dark, so a few
/// of them read as the rounded leaves of the references from every side.
#[allow(clippy::too_many_arguments)]
fn leaflet(
    m: &mut Model,
    x: i32,
    y: i32,
    z: i32,
    d: (i32, i32),
    h: u32,
    dk: Rgb,
    mid: Rgb,
    l: Rgb,
) {
    let (ax, az) = (d.0.signum(), d.1.signum());
    // Across the stalk: the other horizontal axis.
    let (bx, bz) = if ax != 0 && az != 0 {
        (ax, -az)
    } else {
        (-az, ax)
    };
    m.add(x, y, z, mid);
    m.add(x + bx, y, z + bz, mottle(h, dk, mid, l));
    m.add(x - bx, y, z - bz, mottle(h >> 3, dk, mid, l));
    m.add(x, y + 1, z, l);
    m.add(x, y - 1, z, if h.is_multiple_of(3) { dk } else { mid });
    m.add(x + ax, y, z + az, mottle(h >> 6, dk, mid, l));
    m.add(x + ax, y + 1, z + az, l);
}

/// A potato flower: five pale lilac petals in a cross round a gold eye, opening flat on top of the vine.
fn flower(m: &mut Model, x: i32, y: i32, z: i32) {
    m.set(x, y, z, EYE);
    for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        m.set(x + dx, y, z + dz, PETAL);
    }
    m.set(x, y + 1, z, PETAL_D);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crop_models::{top_of, GRID};

    #[test]
    fn ripe_root_crops_stand_about_a_block_high() {
        for crop in [Crop::Carrot, Crop::Potato] {
            for v in 0..2 {
                let top = top_of(&model(crop, RIPE, v));
                assert!(
                    (17..=GRID + 2).contains(&top),
                    "{crop:?} v{v} ripe top {top}"
                );
            }
        }
    }

    #[test]
    fn the_root_shows_more_every_stage() {
        // Orange at the soil for the carrot, tubers for the potato: never fewer cells than the stage before, and the
        // ripe crop shows the most.
        let count = |crop: Crop, stage: u8| {
            let want: &[Rgb] = match crop {
                Crop::Carrot => &[ROOT_D, ROOT, ROOT_L, ROOT_HI],
                _ => &[TUBER_D, TUBER, TUBER_L, TUBER_EYE],
            };
            model(crop, stage, 0)
                .iter()
                .filter(|v| want.contains(&v.rgb))
                .count()
        };
        for crop in [Crop::Carrot, Crop::Potato] {
            let mut last = 0;
            for stage in 0..=RIPE {
                let n = count(crop, stage);
                assert!(n >= last, "{crop:?} {stage}: {n} < {last}");
                last = n;
            }
            assert!(count(crop, RIPE) > count(crop, 4));
            assert_eq!(count(crop, 0), 0, "a sprout shows no root yet");
        }
    }

    #[test]
    fn potatoes_flower_before_they_ripen() {
        let has = |stage: u8, c: Rgb| model(Crop::Potato, stage, 0).iter().any(|v| v.rgb == c);
        assert!(has(6, EYE) && has(6, PETAL));
        assert!(!has(RIPE, PETAL) && !has(4, PETAL));
        assert!(has(5, BUD));
    }

    #[test]
    fn root_crops_grow_from_their_spots() {
        // Every plant's foot (its lowest green) is at its crown: the potato's in the middle of the cell, each carrot's
        // on one of its three spots, so the plants stand on their block.
        for crop in [Crop::Carrot, Crop::Potato] {
            for v in 0..2u8 {
                let spots: Vec<(i32, i32)> = match crop {
                    Crop::Carrot => CARROT_SPOTS[usize::from(v)].to_vec(),
                    _ => vec![(10, 10)],
                };
                let near = |x: u8, z: u8| {
                    spots.iter().any(|&(px, pz)| {
                        (px - 3..=px + 2).contains(&i32::from(x))
                            && (pz - 3..=pz + 2).contains(&i32::from(z))
                    })
                };
                for stage in 0..=RIPE {
                    let m = model(crop, stage, v);
                    for c in m.iter().filter(|c| c.y == 0 && c.rgb[1] > c.rgb[0]) {
                        assert!(
                            near(c.x, c.z),
                            "{crop:?} v{v} {stage}: foot at {},{}",
                            c.x,
                            c.z
                        );
                    }
                }
            }
        }
    }
}
