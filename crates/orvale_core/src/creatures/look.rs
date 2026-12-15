//! What the creatures look like and how they move: fine-voxel rigs on the engine's joint layout (`terrane_core::anim`)
//! and a pose worked out each frame from what the creature is doing. No textures: every voxel's colour is chosen
//! here from a flat palette, with a grid-snapped speckle so the fleece reads as pixel art up close. Shade is
//! blue-purple, never black.
//!
//! A sheep uses the two-legged layout as a four-legged one: the body hangs from the hips, the front legs from the
//! arm joints, the back legs from the leg joints, and the head from the head joint. Nothing in the engine needs to
//! know it is a quadruped.
//!
//! Model space: +y up, +z forward (the face), +x the creature's left; one unit is a tenth of a block, feet on y = 0.

use super::{Fleece, Kind};
use terrane_core::anim::{
    Cell, Joint, Part, Pose, Rig, ARM_L, ARM_R, EAR_L, EAR_R, HEAD, HIPS, JOINTS, LEG_L, LEG_R,
    TAIL, TORSO,
};

/// Which model to draw: the kind and its variant (the fleece colour, and whether it was shorn).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LookKey {
    pub kind: Kind,
    pub fleece: Fleece,
    pub shorn: bool,
}

impl LookKey {
    /// The one model of a kind that has no variants (the hostiles).
    pub fn of(kind: Kind) -> LookKey {
        LookKey {
            kind,
            fleece: Fleece::Cream,
            shorn: false,
        }
    }

    /// Every model the game draws, so the app can mesh them all once at start.
    pub fn all() -> Vec<LookKey> {
        let mut out = Vec::new();
        for fleece in Fleece::ALL {
            for shorn in [false, true] {
                out.push(LookKey {
                    kind: Kind::Sheep,
                    fleece,
                    shorn,
                });
            }
        }
        out.push(LookKey::of(Kind::Zombie));
        out.push(LookKey::of(Kind::Skeleton));
        out.push(LookKey::of(Kind::Hare));
        out.push(LookKey::of(Kind::Deer));
        for fleece in [Fleece::Cream, Fleece::Grey, Fleece::Maple] {
            out.push(LookKey {
                kind: Kind::Fox,
                fleece,
                shorn: false,
            });
        }
        // Three hens (white, brown, speckled grey) and one pig.
        for fleece in [Fleece::Cream, Fleece::Brown, Fleece::Grey] {
            out.push(LookKey {
                kind: Kind::Chicken,
                fleece,
                shorn: false,
            });
        }
        out.push(LookKey::of(Kind::Pig));
        out
    }

    /// This key's place in `all`, so the app can keep its models in a plain list.
    pub fn index(self) -> usize {
        let f = Fleece::ALL
            .iter()
            .position(|&f| f == self.fleece)
            .unwrap_or(0);
        let sheep = Fleece::ALL.len() * 2;
        match self.kind {
            Kind::Sheep => f * 2 + self.shorn as usize,
            Kind::Zombie => sheep,
            Kind::Skeleton => sheep + 1,
            Kind::Hare => sheep + 2,
            Kind::Deer => sheep + 3,
            // Three foxes: the red one (Cream), the grey one (Grey) and the maple-wood russet one (Maple).
            Kind::Fox => {
                sheep
                    + 4
                    + match self.fleece {
                        Fleece::Grey => 1,
                        Fleece::Maple => 2,
                        _ => 0,
                    }
            }
            Kind::Chicken => {
                sheep
                    + 7
                    + match self.fleece {
                        Fleece::Brown => 1,
                        Fleece::Grey => 2,
                        _ => 0,
                    }
            }
            Kind::Pig => sheep + 10,
        }
    }
}

/// Fleece colours: the main tone, a lighter and a darker speckle, and the shade under the belly.
fn fleece_tones(f: Fleece) -> [[u8; 3]; 4] {
    match f {
        Fleece::Cream => [
            [0xEC, 0xE2, 0xCC],
            [0xF7, 0xF0, 0xDE],
            [0xD9, 0xCC, 0xB6],
            [0xB8, 0xAC, 0xB4],
        ],
        Fleece::Grey => [
            [0xB4, 0xAE, 0xB8],
            [0xC6, 0xC0, 0xC8],
            [0x9E, 0x98, 0xA6],
            [0x86, 0x80, 0x96],
        ],
        Fleece::Brown => [
            [0x9A, 0x74, 0x5C],
            [0xAE, 0x86, 0x6A],
            [0x86, 0x64, 0x52],
            [0x6E, 0x58, 0x60],
        ],
        Fleece::Maple => MAPLE_FOX_COAT,
        Fleece::Dusk => [
            [0x5A, 0x50, 0x7E],
            [0x6A, 0x5E, 0x8E],
            [0x4E, 0x46, 0x70],
            [0x42, 0x3C, 0x62],
        ],
    }
}

/// A fleece's main colour (the puff when a sheep goes, an icon).
pub fn fleece_rgb(f: Fleece) -> [u8; 3] {
    fleece_tones(f)[0]
}

/// Face and legs: a warm taupe, darker at the hooves. The shorn skin is pink-taupe.
const FACE: [u8; 3] = [0x8E, 0x74, 0x70];
const FACE_DARK: [u8; 3] = [0x76, 0x60, 0x62];
const EAR_IN: [u8; 3] = [0xC2, 0x8E, 0x86];
const HOOF: [u8; 3] = [0x4E, 0x44, 0x5E];
const EYE: [u8; 3] = [0x2E, 0x28, 0x4A];
const NOSE: [u8; 3] = [0x5E, 0x4C, 0x56];
const SKIN: [u8; 3] = [0xD6, 0xB0, 0xA2];
const SKIN_DARK: [u8; 3] = [0xBE, 0x98, 0x8E];

/// A small hash of a voxel position and a salt, for the speckle. The same voxel always gets the same answer.
fn speck(x: i16, y: i16, z: i16, salt: u32) -> u32 {
    let mut h = (x as i32 as u32).wrapping_mul(0x9E37_79B1)
        ^ (y as i32 as u32).wrapping_mul(0x85EB_CA77)
        ^ (z as i32 as u32).wrapping_mul(0xC2B2_AE3D)
        ^ salt;
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h
}

/// A fleece voxel's colour: mostly the main tone, with light and dark specks on a fixed pattern, and the belly shade
/// on the bottom row.
fn fleece_at(f: Fleece, x: i16, y: i16, z: i16, bottom: i16) -> [u8; 3] {
    let t = fleece_tones(f);
    if y == bottom {
        return t[3];
    }
    match speck(x, y, z, 0x5EE9) % 9 {
        0 | 1 => t[1],
        2 => t[2],
        _ => t[0],
    }
}

/// The rig for `key`.
pub fn rig(key: LookKey) -> Rig {
    match key.kind {
        Kind::Sheep => sheep(key.fleece, key.shorn),
        Kind::Zombie => super::humanoid::zombie(),
        Kind::Skeleton => super::humanoid::skeleton(),
        Kind::Hare => hare(),
        Kind::Deer => deer(),
        Kind::Fox => fox(key.fleece),
        Kind::Chicken => chicken(key.fleece),
        Kind::Pig => pig(),
    }
}

/// Colours drawn unshaded (glowing eyes), for the app's models.
pub fn glow() -> [[u8; 3]; 2] {
    [super::humanoid::EMBER_EYE, super::humanoid::SOCKET_GLOW]
}

fn push(cells: &mut Vec<Cell>, x: i16, y: i16, z: i16, rgb: [u8; 3]) {
    cells.push(Cell { p: [x, y, z], rgb });
}

/// A sheep, about 1.2 blocks tall and 1.4 long. Full fleece is a rounded box with a tufted back; shorn, the body is a
/// slimmer pink-taupe box with a short stubble.
fn sheep(f: Fleece, shorn: bool) -> Rig {
    let mut body = Vec::new();
    let t = fleece_tones(f);
    if shorn {
        for x in -3..=3i16 {
            for y in 6..=10i16 {
                for z in -5..=4i16 {
                    let edge = (x.abs() == 3) as u8
                        + (y == 6 || y == 10) as u8
                        + (z == -5 || z == 4) as u8;
                    if edge >= 2 {
                        continue;
                    }
                    let rgb = if y == 6 {
                        SKIN_DARK
                    } else if y == 10 && speck(x, y, z, 0x57B).is_multiple_of(4) {
                        t[0]
                    } else {
                        SKIN
                    };
                    push(&mut body, x, y, z, rgb);
                }
            }
        }
    } else {
        for x in -4..=4i16 {
            for y in 5..=11i16 {
                for z in -6..=5i16 {
                    let edge = (x.abs() == 4) as u8
                        + (y == 5 || y == 11) as u8
                        + (z == -6 || z == 5) as u8;
                    if edge >= 2 {
                        continue;
                    }
                    push(&mut body, x, y, z, fleece_at(f, x, y, z, 5));
                }
            }
        }
        // A rounded hump of fleece along the back.
        for x in -2..=2i16 {
            for z in -4..=3i16 {
                push(&mut body, x, 12, z, fleece_at(f, x, 12, z, 5));
            }
        }
    }
    // The tail: a little tuft at the back.
    let tail = if shorn { SKIN } else { t[1] };
    let back = if shorn { -6 } else { -7 };
    let mut tail_cells = Vec::new();
    for x in -1..=0i16 {
        for y in 9..=10i16 {
            push(&mut tail_cells, x, y, back, tail);
        }
    }

    // The head, in front of the body: a taupe face with a darker muzzle, a fleece cap, ears out to the sides and
    // an eye on each side.
    let mut head = Vec::new();
    for x in -2..=2i16 {
        for y in 8..=11i16 {
            for z in 6..=9i16 {
                let edge = (x.abs() == 2) as u8 + (y == 8 || y == 11) as u8 + (z == 9) as u8;
                if edge >= 3 {
                    continue;
                }
                let rgb = if x.abs() == 2 && y == 10 && z == 8 {
                    EYE
                } else {
                    FACE
                };
                push(&mut head, x, y, z, rgb);
            }
        }
    }
    for x in -1..=1i16 {
        for y in 8..=9i16 {
            push(
                &mut head,
                x,
                y,
                10,
                if y == 9 && x == 0 { NOSE } else { FACE_DARK },
            );
        }
    }
    for x in -2..=2i16 {
        for z in 6..=8i16 {
            if x.abs() == 2 && z == 8 {
                continue;
            }
            push(&mut head, x, 12, z, fleece_at(f, x, 12, z, 99));
        }
    }
    let (mut ear_l, mut ear_r) = (Vec::new(), Vec::new());
    for x in [3i16, -3] {
        let ear = if x > 0 { &mut ear_l } else { &mut ear_r };
        push(ear, x, 11, 7, FACE);
        push(ear, x, 10, 7, EAR_IN);
    }

    // Legs: two by two voxels, hooves at the bottom, a fleece cuff at the top when not shorn.
    let leg = |x0: i16, z0: i16| {
        let mut cells = Vec::new();
        for x in x0..=x0 + 1 {
            for z in z0..=z0 + 1 {
                for y in 0..=5i16 {
                    let rgb = if y == 0 {
                        HOOF
                    } else if y >= 4 && !shorn {
                        fleece_at(f, x, y, z, 99)
                    } else if y >= 4 {
                        SKIN_DARK
                    } else {
                        FACE
                    };
                    push(&mut cells, x, y, z, rgb);
                }
            }
        }
        cells
    };
    let parts = vec![
        Part {
            joint: HIPS,
            cells: body,
        },
        Part {
            joint: HEAD,
            cells: head,
        },
        Part {
            joint: ARM_L,
            cells: leg(1, 3),
        },
        Part {
            joint: ARM_R,
            cells: leg(-3, 3),
        },
        Part {
            joint: LEG_L,
            cells: leg(1, -5),
        },
        Part {
            joint: LEG_R,
            cells: leg(-3, -5),
        },
    ];
    let mut parts = parts;
    extras(&mut parts, tail_cells, ear_l, ear_r);
    let mut pivots = [[0.0f32, 6.0, 0.0]; JOINTS];
    pivots[TAIL] = [0.0, 10.0, -6.0];
    pivots[EAR_L] = [2.5, 10.5, 7.0];
    pivots[EAR_R] = [-2.5, 10.5, 7.0];
    pivots[HIPS] = [0.0, 6.0, 0.0];
    pivots[TORSO] = [0.0, 8.0, 3.0];
    pivots[HEAD] = [0.0, 10.0, 6.0];
    pivots[ARM_L] = [2.0, 5.5, 4.0];
    pivots[ARM_R] = [-2.0, 5.5, 4.0];
    pivots[LEG_L] = [2.0, 5.5, -4.0];
    pivots[LEG_R] = [-2.0, 5.5, -4.0];
    Rig {
        parts,
        pivots,
        scale: 0.1,
    }
}

const HARE_FUR: [[u8; 3]; 4] = [
    [0xA2, 0x7E, 0x5C],
    [0xB6, 0x92, 0x6C],
    [0x88, 0x68, 0x50],
    [0xE2, 0xD4, 0xBA],
];
const DEER_COAT: [[u8; 3]; 4] = [
    [0x9C, 0x70, 0x52],
    [0xAC, 0x80, 0x5E],
    [0x84, 0x5E, 0x48],
    [0xDA, 0xC6, 0xA8],
];
const FOX_COAT: [[u8; 3]; 4] = [
    [0xD0, 0x74, 0x3A],
    [0xDE, 0x88, 0x4A],
    [0xB0, 0x58, 0x32],
    [0xF0, 0xE4, 0xCC],
];
/// The grey fox: ash and lilac, with rust on the legs.
const GREY_FOX_COAT: [[u8; 3]; 4] = [
    [0x92, 0x8C, 0x9C],
    [0xA6, 0xA0, 0xB2],
    [0x78, 0x72, 0x88],
    [0xF0, 0xE4, 0xCC],
];
const GREY_FOX_RUST: [u8; 3] = [0xB8, 0x6A, 0x48];
/// A fox's dark stockings and ear tips: a warm, blue-purple brown, never black.
const FOX_SOCK: [u8; 3] = [0x4E, 0x3A, 0x48];
/// The maple-wood fox: a deep russet coat like the red maple leaves, with a darker, plum-purple sock (never black).
const MAPLE_FOX_COAT: [[u8; 3]; 4] = [
    [0xA4, 0x40, 0x2A],
    [0xBC, 0x56, 0x36],
    [0x7C, 0x2E, 0x2C],
    [0xF0, 0xE4, 0xCC],
];
const MAPLE_FOX_SOCK: [u8; 3] = [0x3A, 0x2A, 0x3C];
/// Hens: white, brown and speckled grey, each with a lighter and darker speckle and a pale belly.
const HEN_WHITE: [[u8; 3]; 4] = [
    [0xF0, 0xE8, 0xDA],
    [0xFA, 0xF4, 0xE8],
    [0xD8, 0xCE, 0xC4],
    [0xC4, 0xB8, 0xC0],
];
const HEN_BROWN: [[u8; 3]; 4] = [
    [0xA8, 0x6A, 0x44],
    [0xBC, 0x80, 0x56],
    [0x88, 0x52, 0x42],
    [0xD8, 0xB8, 0x90],
];
const HEN_GREY: [[u8; 3]; 4] = [
    [0x9C, 0x98, 0xA8],
    [0xB6, 0xB2, 0xC0],
    [0x7C, 0x78, 0x90],
    [0xD0, 0xC8, 0xD0],
];
const HEN_BEAK: [u8; 3] = [0xE4, 0xA8, 0x3E];
const HEN_COMB: [u8; 3] = [0xCC, 0x40, 0x4C];
const PIG_COAT: [[u8; 3]; 4] = [
    [0xE8, 0xA8, 0xA4],
    [0xF2, 0xB8, 0xB0],
    [0xD2, 0x8E, 0x92],
    [0xF4, 0xCC, 0xC4],
];
const PIG_SNOUT: [u8; 3] = [0xF2, 0xB4, 0xB8];
const PIG_NOSTRIL: [u8; 3] = [0xA8, 0x68, 0x78];
const ANTLER: [u8; 3] = [0xE0, 0xD2, 0xB4];
const TAIL_WHITE: [u8; 3] = [0xF6, 0xF0, 0xE4];

/// A coat voxel: mostly the main tone with light and dark flecks, the belly shade on the bottom row.
fn coat_at(t: &[[u8; 3]; 4], x: i16, y: i16, z: i16, bottom: i16, salt: u32) -> [u8; 3] {
    if y == bottom {
        return t[3];
    }
    match speck(x, y, z, salt) % 9 {
        0 | 1 => t[1],
        2 => t[2],
        _ => t[0],
    }
}

/// A box of voxels with its corners rounded off.
fn rounded(
    cells: &mut Vec<Cell>,
    x: (i16, i16),
    y: (i16, i16),
    z: (i16, i16),
    mut rgb: impl FnMut(i16, i16, i16) -> [u8; 3],
) {
    for xx in x.0..=x.1 {
        for yy in y.0..=y.1 {
            for zz in z.0..=z.1 {
                let edge = (xx == x.0 || xx == x.1) as u8
                    + (yy == y.0 || yy == y.1) as u8
                    + (zz == z.0 || zz == z.1) as u8;
                if edge >= 3 {
                    continue;
                }
                push(cells, xx, yy, zz, rgb(xx, yy, zz));
            }
        }
    }
}

/// The four legs of a quadruped on the sheep's joint layout: `top` is the height of the leg's top, `front` and `back`
/// the z of each pair, `spread` the x of the right-hand pair's near edge.
fn legs(top: i16, front: i16, back: i16, coat: &[[u8; 3]; 4], salt: u32) -> [Vec<Cell>; 4] {
    let leg = |x0: i16, z0: i16| {
        let mut cells = Vec::new();
        for x in x0..=x0 + 1 {
            for z in z0..=z0 + 1 {
                for y in 0..=top {
                    let rgb = if y == 0 {
                        HOOF
                    } else if y <= 2 {
                        coat[2]
                    } else {
                        coat_at(coat, x, y, z, 99, salt)
                    };
                    push(&mut cells, x, y, z, rgb);
                }
            }
        }
        cells
    };
    [leg(1, front), leg(-2, front), leg(1, back), leg(-2, back)]
}

/// Adds the tail and the two ears as parts of their own, so the pose can swish and flick them.
fn extras(parts: &mut Vec<Part>, tail: Vec<Cell>, ear_l: Vec<Cell>, ear_r: Vec<Cell>) {
    for (joint, cells) in [(TAIL, tail), (EAR_L, ear_l), (EAR_R, ear_r)] {
        if !cells.is_empty() {
            parts.push(Part { joint, cells });
        }
    }
}

/// A hare, drawn on a smaller voxel (0.075 of a block): about 0.35 blocks tall to the back and 0.55 with the ears up: a round body on big hind legs, long ears and
/// a white scut.
fn hare() -> Rig {
    let t = &HARE_FUR;
    let mut body = Vec::new();
    rounded(&mut body, (-2, 2), (3, 8), (-5, 3), |x, y, z| {
        coat_at(t, x, y, z, 3, 0x4A5E)
    });
    // The haunch: a heavier rear.
    rounded(&mut body, (-3, 3), (3, 7), (-5, -2), |x, y, z| {
        coat_at(t, x, y, z, 3, 0x4A5F)
    });
    let mut tail_cells = Vec::new();
    for x in -1..=0i16 {
        for y in 5..=6i16 {
            push(&mut tail_cells, x, y, -6, TAIL_WHITE);
            push(&mut tail_cells, x, y, -7, TAIL_WHITE);
        }
    }
    let mut head = Vec::new();
    rounded(&mut head, (-2, 2), (6, 9), (4, 7), |x, y, z| {
        if x.abs() == 2 && y == 8 && z == 6 {
            EYE
        } else {
            coat_at(t, x, y, z, 6, 0x4A60)
        }
    });
    for x in -1..=0i16 {
        push(&mut head, x, 6, 8, t[3]);
        push(&mut head, x, 7, 8, if x == 0 { NOSE } else { t[3] });
    }
    // Ears: tall, pink inside, tipped dark.
    let (mut ear_l, mut ear_r) = (Vec::new(), Vec::new());
    for x in [-1i16, 1] {
        let ear = if x > 0 { &mut ear_l } else { &mut ear_r };
        for y in 10..=15i16 {
            let rgb = if y == 15 {
                t[2]
            } else if y > 10 {
                EAR_IN
            } else {
                t[0]
            };
            push(ear, x, y, 5, t[0]);
            push(ear, x, y, 6, rgb);
        }
    }
    let [fl, fr, bl, br] = legs(3, 2, -4, t, 0x4A61);
    let parts = vec![
        Part {
            joint: HIPS,
            cells: body,
        },
        Part {
            joint: HEAD,
            cells: head,
        },
        Part {
            joint: ARM_L,
            cells: fl,
        },
        Part {
            joint: ARM_R,
            cells: fr,
        },
        Part {
            joint: LEG_L,
            cells: bl,
        },
        Part {
            joint: LEG_R,
            cells: br,
        },
    ];
    let mut parts = parts;
    extras(&mut parts, tail_cells, ear_l, ear_r);
    let mut pivots = [[0.0f32, 4.0, 0.0]; JOINTS];
    pivots[HIPS] = [0.0, 4.0, 0.0];
    pivots[TORSO] = [0.0, 6.0, 2.0];
    pivots[HEAD] = [0.0, 7.0, 4.0];
    pivots[ARM_L] = [1.5, 3.5, 2.5];
    pivots[ARM_R] = [-1.5, 3.5, 2.5];
    pivots[LEG_L] = [1.5, 3.5, -3.5];
    pivots[LEG_R] = [-1.5, 3.5, -3.5];
    pivots[TAIL] = [0.0, 5.5, -5.0];
    pivots[EAR_L] = [1.0, 10.0, 5.0];
    pivots[EAR_R] = [-1.0, 10.0, 5.0];
    Rig {
        parts,
        pivots,
        scale: 0.075,
    }
}

/// A fox on a 0.07 voxel: about 0.9 blocks nose to rump and 1.4 with the brush, 0.45 to the back: a lean russet body,
/// dark stockings, a pointed face with cream cheeks, tall dark-tipped ears and a thick tail with a white tip.
fn fox(coat: Fleece) -> Rig {
    let t = match coat {
        Fleece::Grey => &GREY_FOX_COAT,
        Fleece::Maple => &MAPLE_FOX_COAT,
        _ => &FOX_COAT,
    };
    // The grey fox keeps rust on its legs and ear backs and a dark brush tip; the red one has dark stockings; the
    // maple fox has plum stockings.
    let (sock, tip) = match coat {
        Fleece::Grey => (GREY_FOX_RUST, FOX_SOCK),
        Fleece::Maple => (MAPLE_FOX_SOCK, TAIL_WHITE),
        _ => (FOX_SOCK, TAIL_WHITE),
    };
    let mut body = Vec::new();
    rounded(&mut body, (-2, 2), (3, 7), (-4, 2), |x, y, z| {
        coat_at(t, x, y, z, 3, 0xF0C1)
    });
    // The brush: thick, hanging a little low, tipped white.
    let mut tail_cells = Vec::new();
    rounded(&mut tail_cells, (-1, 1), (4, 7), (-8, -5), |x, y, z| {
        coat_at(t, x, y, z, 0, 0xF0C2)
    });
    rounded(&mut tail_cells, (-1, 1), (3, 6), (-11, -9), |_, _, _| tip);
    // A pale chest bib under the front.
    for x in -1..=1i16 {
        push(&mut body, x, 4, 3, t[3]);
    }
    let mut head = Vec::new();
    rounded(&mut head, (-2, 2), (5, 8), (2, 5), |x, y, z| {
        if x.abs() == 2 && y == 7 && z == 5 {
            EYE
        } else if y == 5 || (x.abs() == 2 && y == 6 && z >= 4) {
            // Chin and cheeks are cream.
            t[3]
        } else {
            coat_at(t, x, y, z, 0, 0xF0C3)
        }
    });
    // The muzzle: long and narrow, cream underneath, with a dark nose.
    for x in -1..=1i16 {
        for z in 6..=8i16 {
            push(&mut head, x, 6, z, t[3]);
            if x == 0 || z < 8 {
                push(
                    &mut head,
                    x,
                    7,
                    z,
                    if z == 8 && x == 0 { NOSE } else { t[0] },
                );
            }
        }
    }
    // Ears: tall and pointed, dark at the tip, pink inside.
    let (mut ear_l, mut ear_r) = (Vec::new(), Vec::new());
    for x in [-2i16, 2] {
        let ear = if x > 0 { &mut ear_l } else { &mut ear_r };
        for y in 9..=11i16 {
            let tip = y == 11;
            push(ear, x, y, 2, if tip { sock } else { t[0] });
            push(
                ear,
                x,
                y,
                3,
                if tip {
                    sock
                } else if y == 10 {
                    EAR_IN
                } else {
                    t[0]
                },
            );
        }
    }
    let [mut fl, mut fr, mut bl, mut br] = legs(3, 1, -4, t, 0xF0C4);
    // Stockings: the lower leg is dark.
    for leg in [&mut fl, &mut fr, &mut bl, &mut br] {
        for c in leg.iter_mut().filter(|c| c.p[1] <= 2) {
            c.rgb = sock;
        }
    }
    let parts = vec![
        Part {
            joint: HIPS,
            cells: body,
        },
        Part {
            joint: HEAD,
            cells: head,
        },
        Part {
            joint: ARM_L,
            cells: fl,
        },
        Part {
            joint: ARM_R,
            cells: fr,
        },
        Part {
            joint: LEG_L,
            cells: bl,
        },
        Part {
            joint: LEG_R,
            cells: br,
        },
    ];
    let mut parts = parts;
    extras(&mut parts, tail_cells, ear_l, ear_r);
    let mut pivots = [[0.0f32, 3.5, 0.0]; JOINTS];
    pivots[HIPS] = [0.0, 3.5, 0.0];
    pivots[TORSO] = [0.0, 5.0, 1.0];
    pivots[HEAD] = [0.0, 6.0, 2.5];
    pivots[ARM_L] = [1.5, 3.5, 1.5];
    pivots[ARM_R] = [-1.5, 3.5, 1.5];
    pivots[LEG_L] = [1.5, 3.5, -3.5];
    pivots[LEG_R] = [-1.5, 3.5, -3.5];
    pivots[TAIL] = [0.0, 5.5, -4.5];
    pivots[EAR_L] = [2.0, 9.0, 2.5];
    pivots[EAR_R] = [-2.0, 9.0, 2.5];
    Rig {
        parts,
        pivots,
        scale: 0.07,
    }
}

/// A hen on a 0.055 voxel: about 0.6 blocks to the top of her comb, a plump round body on two thin yellow legs, a
/// small head with a red comb, wattle and an orange beak, a fan of tail feathers and a folded wing on each side.
fn chicken(coat: Fleece) -> Rig {
    let t = match coat {
        Fleece::Brown => &HEN_BROWN,
        Fleece::Grey => &HEN_GREY,
        _ => &HEN_WHITE,
    };
    let mut body = Vec::new();
    rounded(&mut body, (-2, 2), (4, 8), (-3, 3), |x, y, z| {
        coat_at(t, x, y, z, 4, 0xC41C)
    });
    // The breast pushes out in front.
    rounded(&mut body, (-1, 1), (4, 7), (4, 4), |x, y, z| {
        coat_at(t, x, y, z, 4, 0xC41D)
    });
    let mut head = Vec::new();
    rounded(&mut head, (-1, 1), (8, 11), (3, 5), |x, y, z| {
        if x.abs() == 1 && y == 10 && z == 5 {
            EYE
        } else {
            coat_at(t, x, y, z, 0, 0xC41E)
        }
    });
    // Beak, comb and wattle.
    push(&mut head, 0, 9, 6, HEN_BEAK);
    push(&mut head, 0, 10, 6, HEN_BEAK);
    for z in 3..=5i16 {
        push(&mut head, 0, 12, z, HEN_COMB);
    }
    push(&mut head, 0, 8, 6, HEN_COMB);
    push(&mut head, 0, 7, 6, HEN_COMB);
    // Tail feathers: a short fan rising behind.
    let mut tail_cells = Vec::new();
    for x in -1..=1i16 {
        for y in 7..=10i16 {
            let rgb = if y >= 9 {
                t[2]
            } else {
                coat_at(t, x, y, -5, 0, 0xC41F)
            };
            push(&mut tail_cells, x, y, -4, rgb);
            if x == 0 || y == 8 {
                push(&mut tail_cells, x, y, -5, rgb);
            }
        }
    }
    // Wings lie along the sides, darker at the tips.
    let wing = |side: i16| {
        let mut cells = Vec::new();
        for y in 4..=7i16 {
            for z in -2..=2i16 {
                let rgb = if y == 4 || z == -2 {
                    t[2]
                } else {
                    coat_at(t, side * 3, y, z, 0, 0xC420)
                };
                push(&mut cells, side * 3, y, z, rgb);
            }
        }
        cells
    };
    // Thin yellow legs with a flat foot.
    let leg = |x: i16| {
        let mut cells = Vec::new();
        for y in 1..=3i16 {
            push(&mut cells, x, y, 0, HEN_BEAK);
        }
        for z in 0..=2i16 {
            push(&mut cells, x, 0, z, HEN_BEAK);
        }
        cells
    };
    let parts = vec![
        Part {
            joint: HIPS,
            cells: body,
        },
        Part {
            joint: HEAD,
            cells: head,
        },
        Part {
            joint: ARM_L,
            cells: wing(1),
        },
        Part {
            joint: ARM_R,
            cells: wing(-1),
        },
        Part {
            joint: LEG_L,
            cells: leg(1),
        },
        Part {
            joint: LEG_R,
            cells: leg(-1),
        },
        Part {
            joint: TAIL,
            cells: tail_cells,
        },
    ];
    let mut pivots = [[0.0f32, 4.0, 0.0]; JOINTS];
    pivots[HIPS] = [0.0, 4.0, 0.0];
    pivots[TORSO] = [0.0, 6.0, 1.0];
    pivots[HEAD] = [0.0, 8.0, 3.0];
    pivots[ARM_L] = [3.0, 7.5, 0.0];
    pivots[ARM_R] = [-3.0, 7.5, 0.0];
    pivots[LEG_L] = [1.0, 3.5, 0.0];
    pivots[LEG_R] = [-1.0, 3.5, 0.0];
    pivots[TAIL] = [0.0, 7.0, -3.5];
    Rig {
        parts,
        pivots,
        scale: 0.055,
    }
}

/// A pig on a 0.085 voxel: about 1.0 block nose to rump and 0.8 to the back, a round pink body on four short legs, a
/// broad head with a flat snout and two nostrils, ears that flop forward and a small curl of tail.
fn pig() -> Rig {
    let t = &PIG_COAT;
    let mut body = Vec::new();
    rounded(&mut body, (-3, 3), (4, 9), (-6, 5), |x, y, z| {
        coat_at(t, x, y, z, 4, 0x9167)
    });
    let mut head = Vec::new();
    rounded(&mut head, (-2, 2), (4, 9), (6, 9), |x, y, z| {
        if x.abs() == 2 && y == 8 && z == 8 {
            EYE
        } else {
            coat_at(t, x, y, z, 99, 0x9168)
        }
    });
    // The snout: a short, flat disc with two dark nostrils.
    for x in -1..=1i16 {
        for y in 4..=6i16 {
            push(&mut head, x, y, 10, PIG_SNOUT);
            push(
                &mut head,
                x,
                y,
                11,
                if y == 5 && x != 0 {
                    PIG_NOSTRIL
                } else {
                    PIG_SNOUT
                },
            );
        }
    }
    // Ears flop forward and out over the face.
    let (mut ear_l, mut ear_r) = (Vec::new(), Vec::new());
    for x in [-2i16, 2] {
        let ear = if x > 0 { &mut ear_l } else { &mut ear_r };
        let out = if x > 0 { 3 } else { -3 };
        for z in 6..=7i16 {
            push(ear, x, 10, z, t[2]);
            push(ear, out, 9, z, EAR_IN);
        }
        push(ear, x, 10, 8, t[2]);
    }
    // A little curl of tail.
    let mut tail_cells = Vec::new();
    push(&mut tail_cells, 0, 8, -7, t[2]);
    push(&mut tail_cells, 0, 9, -8, t[2]);
    push(&mut tail_cells, 1, 10, -8, t[2]);
    let mut legs4 = legs(3, 3, -5, t, 0x9169);
    // The legs stand under the sides of the broad body.
    for leg in legs4.iter_mut() {
        for c in leg.iter_mut() {
            c.p[0] += if c.p[0] > 0 { 1 } else { -1 };
            c.p[1] += 1;
        }
    }
    let [fl, fr, bl, br] = legs4;
    let mut parts = vec![
        Part {
            joint: HIPS,
            cells: body,
        },
        Part {
            joint: HEAD,
            cells: head,
        },
        Part {
            joint: ARM_L,
            cells: fl,
        },
        Part {
            joint: ARM_R,
            cells: fr,
        },
        Part {
            joint: LEG_L,
            cells: bl,
        },
        Part {
            joint: LEG_R,
            cells: br,
        },
    ];
    extras(&mut parts, tail_cells, ear_l, ear_r);
    let mut pivots = [[0.0f32, 4.0, 0.0]; JOINTS];
    pivots[HIPS] = [0.0, 4.0, 0.0];
    pivots[TORSO] = [0.0, 7.0, 3.0];
    pivots[HEAD] = [0.0, 7.0, 6.0];
    pivots[ARM_L] = [2.5, 4.5, 3.5];
    pivots[ARM_R] = [-2.5, 4.5, 3.5];
    pivots[LEG_L] = [2.5, 4.5, -4.5];
    pivots[LEG_R] = [-2.5, 4.5, -4.5];
    pivots[TAIL] = [0.0, 8.0, -6.5];
    pivots[EAR_L] = [2.0, 9.5, 6.5];
    pivots[EAR_R] = [-2.0, 9.5, 6.5];
    Rig {
        parts,
        pivots,
        scale: 0.085,
    }
}

/// A deer, about 1.3 blocks to the back and 2.2 to the antlers: long legs, a deep chest, a neck that carries the
/// head high, big ears and branched antlers.
fn deer() -> Rig {
    let t = &DEER_COAT;
    let mut body = Vec::new();
    rounded(&mut body, (-3, 3), (8, 14), (-8, 7), |x, y, z| {
        coat_at(t, x, y, z, 8, 0xDE31)
    });
    // A white rump patch and a short tail.
    let mut tail_cells = Vec::new();
    for x in -2..=2i16 {
        for y in 10..=13i16 {
            let part = if y >= 12 { &mut tail_cells } else { &mut body };
            push(part, x, y, -9, if y >= 12 { TAIL_WHITE } else { t[1] });
        }
    }
    for x in -1..=0i16 {
        push(&mut tail_cells, x, 14, -9, TAIL_WHITE);
        push(&mut tail_cells, x, 15, -9, TAIL_WHITE);
    }
    // Neck, rising forward from the shoulders, part of the head so it lifts with it.
    let mut head = Vec::new();
    for i in 0..7i16 {
        for x in -1..=1i16 {
            for z in 0..=2i16 {
                push(
                    &mut head,
                    x,
                    13 + i,
                    6 + i / 2 + z,
                    coat_at(t, x, 13 + i, z, 99, 0xDE32),
                );
            }
        }
    }
    rounded(&mut head, (-2, 2), (20, 24), (9, 13), |x, y, z| {
        if x.abs() == 2 && y == 23 && z == 12 {
            EYE
        } else {
            coat_at(t, x, y, z, 99, 0xDE33)
        }
    });
    // Muzzle.
    for x in -1..=1i16 {
        for y in 20..=22i16 {
            for z in 14..=15i16 {
                let rgb = if y == 22 && x == 0 && z == 15 {
                    NOSE
                } else {
                    t[3]
                };
                push(&mut head, x, y, z, rgb);
            }
        }
    }
    let (mut ear_l, mut ear_r) = (Vec::new(), Vec::new());
    for x in [3i16, -3] {
        let ear = if x > 0 { &mut ear_l } else { &mut ear_r };
        push(ear, x, 24, 10, t[0]);
        push(ear, x, 25, 10, t[0]);
        push(ear, x, 24, 11, EAR_IN);
        push(ear, x, 25, 11, EAR_IN);
    }
    // Antlers: a main beam with a forward tine, a middle tine and a fork at the top, on each side.
    for s in [-1i16, 1] {
        let a = |x: i16, y: i16, z: i16, h: &mut Vec<Cell>| push(h, s * x, y, z, ANTLER);
        for y in 25..=30 {
            a(2, y, 10, &mut head);
        }
        for y in 27..=28 {
            a(3, y, 10, &mut head);
        }
        a(3, 30, 10, &mut head);
        a(3, 31, 10, &mut head);
        a(2, 28, 11, &mut head);
        a(2, 29, 12, &mut head);
        a(2, 31, 10, &mut head);
        a(1, 32, 10, &mut head);
    }
    let [fl, fr, bl, br] = legs(7, 5, -7, t, 0xDE34);
    let parts = vec![
        Part {
            joint: HIPS,
            cells: body,
        },
        Part {
            joint: HEAD,
            cells: head,
        },
        Part {
            joint: ARM_L,
            cells: fl,
        },
        Part {
            joint: ARM_R,
            cells: fr,
        },
        Part {
            joint: LEG_L,
            cells: bl,
        },
        Part {
            joint: LEG_R,
            cells: br,
        },
    ];
    let mut parts = parts;
    extras(&mut parts, tail_cells, ear_l, ear_r);
    let mut pivots = [[0.0f32, 8.0, 0.0]; JOINTS];
    pivots[HIPS] = [0.0, 8.0, 0.0];
    pivots[TORSO] = [0.0, 11.0, 4.0];
    pivots[HEAD] = [0.0, 14.0, 7.0];
    pivots[ARM_L] = [1.5, 7.5, 5.5];
    pivots[ARM_R] = [-1.5, 7.5, 5.5];
    pivots[LEG_L] = [1.5, 7.5, -6.5];
    pivots[LEG_R] = [-1.5, 7.5, -6.5];
    pivots[TAIL] = [0.0, 12.0, -8.5];
    pivots[EAR_L] = [3.0, 24.0, 10.0];
    pivots[EAR_R] = [-3.0, 24.0, 10.0];
    Rig {
        parts,
        pivots,
        scale: 0.1,
    }
}

/// What a creature is doing, as the pose needs it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Gait {
    /// Stride phase in radians (it advances with the distance walked).
    pub phase: f32,
    /// Horizontal speed now, in blocks per second, and the kind's walking speed.
    pub speed: f32,
    pub walk: f32,
    /// 0 to 1: how far the head is down in the grass.
    pub graze: f32,
    /// Head turn to the side, radians (positive to the creature's left).
    pub turn: f32,
    /// In the air (a jump, a knock).
    pub airborne: bool,
    /// 0 to 1 through the fall onto its side when it dies.
    pub dying: f32,
    /// The clock, for the small idle sway.
    pub time: f32,
    /// 0 to 1 through a zombie's swing.
    pub strike: f32,
    /// 0 to 1: how far a skeleton's bow is drawn.
    pub draw: f32,
    /// It has a target (arms up, bow out).
    pub alert: bool,
    /// 1 at the moment of a hit, easing to 0: the flinch.
    pub hurt: f32,
    /// 1 at the moment a skeleton looses an arrow, easing to 0: the kick of the bow arm.
    pub shot: f32,
    /// A sheep running from a hit.
    pub fleeing: bool,
    /// 0 to 1, fixed per creature: staggers its flicks, glances and tail so a herd never moves in step.
    pub seed: f32,
    /// 0 to 1: how far up the level ladder a hostile is (0 for passive creatures); it stands a little bigger.
    pub level: f32,
}

/// A short smooth bump that comes round `rate` times a second: 0 most of the time, easing up to 1 and back over `width`
/// of the cycle. `seed` shifts the cycle, so each creature (and each ear) has its own rhythm.
fn pulse(time: f32, rate: f32, seed: f32, width: f32) -> f32 {
    let ph = (time * rate + seed * 7.31).rem_euclid(1.0);
    if ph < width {
        (std::f32::consts::PI * ph / width).sin()
    } else {
        0.0
    }
}

/// The ears and tail of a sheep, hare, deer or fox, laid over the pose: an ear flick now and then (each ear on its own
/// beat), ears laid back when it runs and perked when it looks up, a tail that swishes as it walks, wags as it grazes
/// and lifts as it flees. `stride` is 0 standing still to 1 at a walk; `look` is how far it has its head up, watching.
/// Positive ear and tail `swing` lays them back / down; a negative `spread` opens an ear outward.
fn ears_and_tail(p: &mut Pose, kind: Kind, g: &Gait, stride: f32, look: f32) {
    let t = g.time;
    let sd = g.seed;
    let calm = (1.0 - stride) * (1.0 - g.graze);
    // Ear size scales the swing: a hare's long ears swing slowly through a lot, a sheep's stubs barely move.
    let amp = match kind {
        Kind::Hare => 1.0,
        Kind::Deer => 0.9,
        Kind::Fox => 0.9,
        Kind::Pig => 1.1,
        _ => 0.6,
    };
    let rate = if kind == Kind::Sheep { 0.12 } else { 0.18 };
    let flick = [
        pulse(t, rate, sd, 0.07) * calm,
        pulse(t, rate * 0.85, sd + 0.5, 0.07) * calm,
    ];
    let back = if g.fleeing { 0.7 } else { 0.0 };
    let chew = (t * 9.0).sin() * 0.1 * g.graze;
    let walk = (g.phase * 2.0).sin() * 0.07 * stride;
    for (i, joint) in [EAR_L, EAR_R].into_iter().enumerate() {
        let side = if i == 0 { 0.0 } else { 1.3 };
        let swing = back + 0.6 * flick[i] + 0.12 * g.graze + chew + walk - 0.35 * look;
        p.joints[joint].swing = swing * amp;
        p.joints[joint].spread =
            -(0.3 * flick[i] + 0.12 * look + 0.1 * (t * 0.5 + sd * 6.0 + side).sin() * calm) * amp
                + if g.fleeing { 0.15 } else { 0.0 };
    }
    // The tail.
    let (sway, lift, wag_when_grazing) = match kind {
        Kind::Sheep => (0.2, 0.0, 0.45),
        Kind::Hare => (0.15, -0.1, 0.0),
        Kind::Deer => (0.2, 0.0, 0.25),
        Kind::Pig => (0.35, 0.1, 0.3),
        Kind::Chicken => (0.15, 0.0, 0.5),
        _ => (0.4, 0.15, 0.0),
    };
    let swish = (t * 1.1 + sd * 6.0).sin() * sway * (1.0 - 0.6 * stride);
    let gait = (g.phase).sin() * 0.3 * stride;
    let wag = (t * 8.0 + sd * 3.0).sin() * wag_when_grazing * g.graze;
    let raised = if g.fleeing {
        match kind {
            // A deer flags its white tail; a hare's scut and a fox's brush stream out; a sheep lifts it.
            Kind::Deer => -0.9,
            Kind::Hare => -0.5,
            Kind::Fox => -0.3,
            Kind::Chicken => 0.2,
            _ => -0.35,
        }
    } else {
        0.0
    };
    let flick_tail = pulse(t, 0.11, sd + 0.2, 0.1) * calm * 0.5;
    p.joints[TAIL].twist = swish + gait + wag;
    p.joints[TAIL].swing = lift + raised - flick_tail;
}

/// The fall of a dying creature as a curve of the 0..1 progress: it speeds up as it topples, lands a little past flat
/// and settles back. Reaches 1 at 0.85.
pub fn fall(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.85 {
        let u = t / 0.85;
        u * u
    } else {
        let u = (t - 0.85) / 0.15;
        1.0 + 0.07 * (u * std::f32::consts::PI).sin()
    }
}

/// The flinch of a fresh hit, laid over any pose: the body rocks back, the head snaps back and the whole figure
/// squashes a little and pops. Not while it is dying.
fn flinch(p: &mut Pose, g: &Gait, kind: Kind) {
    if g.hurt <= 0.0 || g.dying > 0.0 {
        return;
    }
    // Quick in, slow out.
    let k = g.hurt * g.hurt;
    let big = if !kind.hostile() { 0.7 } else { 1.0 };
    p.lean -= 0.28 * k * big;
    p.joints[HEAD].swing += 0.55 * k;
    p.squash *= 1.0 - 0.07 * k;
    if kind.hostile() {
        p.joints[ARM_L].swing -= 0.5 * k;
        p.joints[ARM_R].swing -= 0.5 * k;
    }
}

/// The pose for a creature facing `facing` (a yaw: it looks along (cos, 0, sin)).
pub fn pose(kind: Kind, facing: f32, g: &Gait) -> Pose {
    let mut p = Pose {
        facing,
        ..Pose::default()
    };
    match kind {
        Kind::Sheep | Kind::Hare | Kind::Deer | Kind::Fox | Kind::Chicken | Kind::Pig => {
            // Diagonal pairs move together: front left with back right.
            let stride = (g.speed / g.walk.max(0.1)).clamp(0.0, 1.8);
            let amp = match kind {
                Kind::Deer => 0.45,
                _ => 0.55,
            } * stride.min(1.0)
                + 0.15 * (stride - 1.0).max(0.0);
            // A fleeing sheep bounds: longer reach, a higher bob, the head thrown up.
            let amp = if g.fleeing { amp * 1.35 } else { amp };
            let s = g.phase.sin() * amp;
            let mut j = [Joint::default(); JOINTS];
            j[ARM_L].swing = s;
            j[LEG_R].swing = s;
            j[ARM_R].swing = -s;
            j[LEG_L].swing = -s;
            if g.airborne {
                // Legs tucked in a hop.
                j[ARM_L].swing = 0.5;
                j[ARM_R].swing = 0.5;
                j[LEG_L].swing = -0.5;
                j[LEG_R].swing = -0.5;
            }
            // Head: down to the grass when grazing (with a chewing bob), a slow sway when idle.
            // Chewing, and now and then a tug that lifts the head a little as it pulls up a tuft.
            let tug = (g.time * 2.1).sin().max(0.0).powi(6) * 0.22 * g.graze;
            let chew = (g.time * 9.0).sin() * 0.05 * g.graze + tug;
            let sway = (g.time * 0.7 + g.phase * 0.1).sin() * 0.05 * (1.0 - stride.min(1.0));
            let alarm = if g.fleeing { 0.2 } else { 0.0 };
            j[HEAD].swing = -1.05 * g.graze + chew + sway + alarm;
            // A deer, hare or fox stops now and then, head up, and scans left and right. A deer lifts out of the grass
            // between bites to look about.
            let calm = (1.0 - stride.min(1.0)) * (1.0 - g.graze);
            let lookout = if kind == Kind::Sheep || g.fleeing {
                0.0
            } else {
                pulse(g.time, 0.085, g.seed, 0.24) * calm
            };
            let scan = (g.time * 1.6 + g.seed * 6.0).sin() * 0.55 * lookout;
            let up = if kind == Kind::Deer {
                pulse(g.time, 0.14, g.seed + 0.3, 0.3).powi(2) * g.graze * 1.1
            } else {
                0.0
            };
            j[HEAD].swing += 0.3 * lookout + up;
            j[HEAD].twist = g.turn * (1.0 - g.graze) + scan + 0.4 * up * (g.time * 1.3).sin();
            p.joints = j;
            // A small bob with each step.
            let bob = if g.fleeing { 0.075 } else { 0.03 };
            p.lift = (g.phase * 2.0).sin().abs() * bob * stride.min(1.0);
            if g.fleeing {
                p.lean = -0.05 * stride.min(1.0);
            }
            // A hare hops: front legs together, then the hind pair, with a high arc.
            if kind == Kind::Hare {
                let hop = g.phase.sin() * amp * 1.5;
                j[ARM_L].swing = -hop;
                j[ARM_R].swing = -hop;
                j[LEG_L].swing = hop;
                j[LEG_R].swing = hop;
                p.joints = j;
                p.lift =
                    g.phase.sin().abs() * 0.1 * stride.min(1.0) * if g.fleeing { 1.6 } else { 1.0 };
                p.lean = -0.18 * g.phase.sin().abs() * stride.min(1.0);
            }
            // A hen pecks (head down, quick bobs) and her wings stay folded, then beat when she flees or falls.
            if kind == Kind::Chicken {
                j[HEAD].swing =
                    -0.9 * g.graze + (g.time * 14.0).sin().max(0.0) * 0.35 * g.graze + alarm;
                j[LEG_L].swing = s * 1.3;
                j[LEG_R].swing = -s * 1.3;
                j[ARM_L].swing = 0.0;
                j[ARM_R].swing = 0.0;
                let beat = if g.fleeing || g.airborne {
                    0.7 + 0.5 * (g.time * 38.0).sin()
                } else {
                    0.05
                };
                j[ARM_L].spread = beat;
                j[ARM_R].spread = beat;
                p.joints = j;
            }
            ears_and_tail(&mut p, kind, g, stride.min(1.0), lookout + up);
            // Death: the body tips onto its side.
            p.bank = fall(g.dying) * std::f32::consts::FRAC_PI_2;
        }
        Kind::Zombie => p = super::humanoid::zombie_pose(facing, g),
        Kind::Skeleton => p = super::humanoid::skeleton_pose(facing, g),
    }
    flinch(&mut p, g, kind);
    // A hostile far from the origin stands a little bigger (6% at level 100).
    p.size *= 1.0 + 0.06 * g.level;
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_is_the_place_in_all() {
        for (i, k) in LookKey::all().into_iter().enumerate() {
            assert_eq!(k.index(), i);
        }
    }

    #[test]
    fn every_look_has_a_body_a_head_and_four_legs() {
        for key in LookKey::all().into_iter().filter(|k| k.kind == Kind::Sheep) {
            let r = rig(key);
            let joints: Vec<usize> = r.parts.iter().map(|p| p.joint).collect();
            for j in [HIPS, HEAD, ARM_L, ARM_R, LEG_L, LEG_R] {
                assert!(joints.contains(&j), "{key:?} lacks joint {j}");
            }
            let h = r.height();
            assert!((1.1..=1.5).contains(&h), "{key:?} height {h}");
            // Never black: every colour has some light in it.
            for c in r.parts.iter().flat_map(|p| &p.cells) {
                assert!(
                    c.rgb.iter().map(|&v| v as u32).sum::<u32>() > 90,
                    "{key:?} {:?}",
                    c.rgb
                );
            }
        }
    }

    #[test]
    fn hens_and_pigs_have_the_joints_they_move_and_no_black() {
        for key in LookKey::all()
            .into_iter()
            .filter(|k| matches!(k.kind, Kind::Chicken | Kind::Pig))
        {
            let r = rig(key);
            let joints: Vec<usize> = r.parts.iter().map(|p| p.joint).collect();
            for j in [HIPS, HEAD, ARM_L, ARM_R, LEG_L, LEG_R, TAIL] {
                assert!(joints.contains(&j), "{key:?} lacks joint {j}");
            }
            let h = r.height();
            let (lo, hi) = if key.kind == Kind::Chicken {
                (0.4, 0.9)
            } else {
                (0.7, 1.2)
            };
            assert!((lo..=hi).contains(&h), "{key:?} height {h}");
            for c in r.parts.iter().flat_map(|p| &p.cells) {
                assert!(c.rgb.iter().map(|&v| v as u32).sum::<u32>() > 90, "{key:?}");
            }
        }
    }

    #[test]
    fn a_fleeing_hen_beats_her_wings() {
        let g = Gait {
            walk: 1.0,
            speed: 2.0,
            fleeing: true,
            ..Gait::default()
        };
        assert!(pose(Kind::Chicken, 0.0, &g).joints[ARM_L].spread.abs() > 0.1);
        assert!(
            pose(Kind::Chicken, 0.0, &Gait::default()).joints[ARM_L]
                .spread
                .abs()
                < 0.1
        );
    }

    #[test]
    fn grazing_puts_the_head_down_and_walking_swings_the_legs() {
        let g = Gait {
            walk: 1.0,
            graze: 1.0,
            ..Gait::default()
        };
        let p = pose(Kind::Sheep, 0.0, &g);
        assert!(p.joints[HEAD].swing < -0.9);
        let g = Gait {
            walk: 1.0,
            speed: 1.0,
            phase: std::f32::consts::FRAC_PI_2,
            ..Gait::default()
        };
        let p = pose(Kind::Sheep, 0.0, &g);
        assert!(p.joints[ARM_L].swing > 0.4 && p.joints[ARM_R].swing < -0.4);
        assert_eq!(p.joints[ARM_L].swing, p.joints[LEG_R].swing);
    }

    #[test]
    fn shorn_sheep_have_fewer_voxels() {
        let full = rig(LookKey {
            kind: Kind::Sheep,
            fleece: Fleece::Cream,
            shorn: false,
        });
        let shorn = rig(LookKey {
            kind: Kind::Sheep,
            fleece: Fleece::Cream,
            shorn: true,
        });
        let n = |r: &Rig| r.parts.iter().map(|p| p.cells.len()).sum::<usize>();
        assert!(n(&shorn) < n(&full) * 3 / 4);
    }

    #[test]
    fn animals_have_ears_and_a_tail_that_move() {
        for kind in [Kind::Sheep, Kind::Hare, Kind::Deer, Kind::Fox] {
            let key = LookKey::all().into_iter().find(|k| k.kind == kind).unwrap();
            let joints: Vec<usize> = rig(key).parts.iter().map(|p| p.joint).collect();
            for j in [TAIL, EAR_L, EAR_R] {
                assert!(joints.contains(&j), "{kind:?} lacks joint {j}");
            }
            // Over a minute standing still, an ear flicks and the tail swishes.
            let (mut ear, mut tail) = (0.0f32, 0.0f32);
            for i in 0..600 {
                let g = Gait {
                    walk: 1.0,
                    time: i as f32 * 0.1,
                    seed: 0.3,
                    ..Gait::default()
                };
                let p = pose(kind, 0.0, &g);
                ear = ear.max(p.joints[EAR_L].swing.abs());
                tail = tail.max(p.joints[TAIL].twist.abs());
            }
            assert!(ear > 0.2 && tail > 0.05, "{kind:?} {ear} {tail}");
        }
    }

    #[test]
    fn a_fleeing_deer_flags_its_tail_and_lays_its_ears_back() {
        let g = Gait {
            walk: 1.0,
            speed: 2.0,
            fleeing: true,
            ..Gait::default()
        };
        let p = pose(Kind::Deer, 0.0, &g);
        assert!(p.joints[TAIL].swing < -0.5);
        assert!(p.joints[EAR_L].swing > 0.3 && p.joints[EAR_R].swing > 0.3);
    }

    #[test]
    fn high_level_hostiles_stand_bigger() {
        let size = |level| {
            let g = Gait {
                walk: 1.0,
                level,
                ..Gait::default()
            };
            pose(Kind::Zombie, 0.0, &g).size
        };
        assert!(size(1.0) > size(0.0) * 1.05 && size(1.0) < size(0.0) * 1.07);
    }
}
