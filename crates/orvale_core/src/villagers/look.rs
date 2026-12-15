//! What villagers look like: fine-voxel figures on the engine's two-legged joint layout, one per trade and face.
//!
//! Model space as in `creatures::look`: +y up, +z forward (the face), +x the figure's left, one unit a tenth of a
//! block, feet on y = 0. A villager is 1.9 blocks to the top of the hair, a hand shorter than a zombie's hunch is
//! tall.
//!
//! The trade shows in the clothes (tunic colour, apron, a long robe for the book trades) and the headwear (a straw
//! brim for the Grower, goggles for the Armourer, a toque for the Cook ...). The face is one of [`FACES`]: skin, hair
//! colour, hair style, beard. Colours are flat palette values with a grid-snapped speckle; the darkest shade is
//! blue-purple, never black. Nothing here copies another game's villager: no hunched robe-and-nose silhouette, the
//! figure stands upright with its arms free and a small round nose.
use super::Job;
use std::collections::BTreeMap;
use terrane_core::anim::{Cell, Part, Rig, ARM_L, ARM_R, HEAD, HIPS, JOINTS, LEG_L, LEG_R, TORSO};

type Rgb = [u8; 3];

/// A small hash of a voxel position and a salt.
fn speck(x: i16, y: i16, z: i16, salt: u32) -> u32 {
    let mut h = (x as i32 as u32).wrapping_mul(0x9E37_79B1)
        ^ (y as i32 as u32).wrapping_mul(0x85EB_CA77)
        ^ (z as i32 as u32).wrapping_mul(0xC2B2_AE3D)
        ^ salt;
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^ (h >> 12)
}

/// Voxels of one part under construction; later writes replace earlier ones.
#[derive(Default)]
struct Cells(BTreeMap<(i16, i16, i16), Rgb>);

impl Cells {
    fn set(&mut self, x: i16, y: i16, z: i16, c: Rgb) {
        self.0.insert((x, y, z), c);
    }
    fn fill(
        &mut self,
        lo: [i16; 3],
        hi: [i16; 3],
        mut paint: impl FnMut(i16, i16, i16) -> Option<Rgb>,
    ) {
        for x in lo[0]..=hi[0] {
            for y in lo[1]..=hi[1] {
                for z in lo[2]..=hi[2] {
                    if let Some(c) = paint(x, y, z) {
                        self.set(x, y, z, c);
                    }
                }
            }
        }
    }
    fn solid(&mut self, lo: [i16; 3], hi: [i16; 3], c: Rgb) {
        self.fill(lo, hi, |_, _, _| Some(c));
    }
    fn part(self, joint: usize) -> Part {
        Part {
            joint,
            cells: self
                .0
                .into_iter()
                .map(|((x, y, z), rgb)| Cell { p: [x, y, z], rgb })
                .collect(),
        }
    }
}

/// Shades a colour toward the blue-purple shadow (`t` 0 = none, 1 = all shadow).
fn dusk(c: Rgb, t: u8) -> Rgb {
    let s: Rgb = [0x3B, 0x35, 0x50];
    let m = |a: u8, b: u8| ((a as u16 * (8 - t as u16) + b as u16 * t as u16) / 8) as u8;
    [m(c[0], s[0]), m(c[1], s[1]), m(c[2], s[2])]
}

/// Lightens a colour by an eighth step toward cream.
fn light(c: Rgb, t: u8) -> Rgb {
    let s: Rgb = [0xFA, 0xEE, 0xD8];
    let m = |a: u8, b: u8| ((a as u16 * (8 - t as u16) + b as u16 * t as u16) / 8) as u8;
    [m(c[0], s[0]), m(c[1], s[1]), m(c[2], s[2])]
}

// ---- Faces ----

/// Hair styles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hair {
    /// Short and neat.
    Short,
    /// Long, tied in a tail down the back.
    Tail,
    /// A fringe of hair round the back and sides, bald on top.
    Crown,
    /// A thick curly top.
    Curls,
}

/// One face: skin, hair colour, hair style, and whether there is a beard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Face {
    pub skin: Rgb,
    pub hair: Rgb,
    pub style: Hair,
    pub beard: bool,
}

const SKIN_FAIR: Rgb = [0xEC, 0xC4, 0xA6];
const SKIN_TAN: Rgb = [0xD2, 0xA0, 0x7C];
const SKIN_OLIVE: Rgb = [0xBE, 0x92, 0x6C];
const SKIN_DEEP: Rgb = [0x8E, 0x62, 0x4E];
const HAIR_CHESTNUT: Rgb = [0x7A, 0x4C, 0x38];
const HAIR_PLUM: Rgb = [0x62, 0x4A, 0x66];
const HAIR_AUBURN: Rgb = [0xB0, 0x5A, 0x3A];
const HAIR_FLAX: Rgb = [0xD8, 0xBC, 0x7A];
const HAIR_SILVER: Rgb = [0xD0, 0xCC, 0xD8];

/// The faces a villager is drawn with. A villager's face never changes; the spawn picks one from its seed.
pub const FACES: [Face; 8] = [
    Face {
        skin: SKIN_TAN,
        hair: HAIR_CHESTNUT,
        style: Hair::Short,
        beard: false,
    },
    Face {
        skin: SKIN_FAIR,
        hair: HAIR_AUBURN,
        style: Hair::Tail,
        beard: false,
    },
    Face {
        skin: SKIN_DEEP,
        hair: HAIR_PLUM,
        style: Hair::Curls,
        beard: false,
    },
    Face {
        skin: SKIN_OLIVE,
        hair: HAIR_SILVER,
        style: Hair::Crown,
        beard: true,
    },
    Face {
        skin: SKIN_FAIR,
        hair: HAIR_FLAX,
        style: Hair::Short,
        beard: true,
    },
    Face {
        skin: SKIN_DEEP,
        hair: HAIR_SILVER,
        style: Hair::Tail,
        beard: false,
    },
    Face {
        skin: SKIN_TAN,
        hair: HAIR_PLUM,
        style: Hair::Crown,
        beard: false,
    },
    Face {
        skin: SKIN_OLIVE,
        hair: HAIR_CHESTNUT,
        style: Hair::Curls,
        beard: true,
    },
];

const EYE: Rgb = [0x34, 0x2C, 0x52];
const EYE_GLINT: Rgb = [0xF4, 0xF0, 0xE8];
const BOOT: Rgb = [0x5A, 0x44, 0x48];
const BOOT_D: Rgb = [0x44, 0x38, 0x4C];

// ---- Outfits ----

/// Headwear.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Hat {
    None,
    /// A wide straw brim with a band.
    Straw(Rgb),
    /// A knitted cap with a turned-up band and a bobble.
    Knit(Rgb),
    /// A cloth band round the brow.
    Band(Rgb),
    /// Smith's goggles pushed up on the brow, amber lenses.
    Goggles,
    /// A flat cap with a short bill.
    Flat(Rgb),
    /// A cloth tied over the head, the knot at the back.
    Bandana(Rgb),
    /// A short cook's toque.
    Toque,
    /// A deep hood with a trim, open at the face.
    Hood(Rgb, Rgb),
    /// Round spectacles (no hat).
    Spectacles,
    /// A headscarf over the top and back.
    Scarf(Rgb),
    /// A peaked cap with a feather.
    Feather(Rgb, Rgb),
    /// A leather skullcap with a brim at the front.
    Skull(Rgb),
    /// A broad-brimmed travelling hat with a band.
    Wide(Rgb, Rgb),
}

/// What a trade wears.
#[derive(Clone, Copy, Debug)]
struct Outfit {
    tunic: Rgb,
    /// Collar, cuffs and hem.
    trim: Rgb,
    apron: Option<Rgb>,
    /// A stripe pattern on the apron (the Smokehand's butcher's stripes).
    stripes: Option<Rgb>,
    trousers: Rgb,
    belt: Rgb,
    /// Sleeves rolled to the elbow (the forge trades).
    rolled: bool,
    /// A robe to the shins in place of a tunic and trousers.
    robe: bool,
    hat: Hat,
    /// Something on the back: a quiver, a satchel strap, a knife roll.
    back: Back,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Back {
    None,
    Quiver,
    Satchel,
    Shawl(Rgb),
    Pencil,
    Soot,
}

const LINEN: Rgb = [0xD8, 0xC6, 0xA2];
const LEATHER: Rgb = [0x7C, 0x54, 0x44];
const LEATHER_D: Rgb = [0x5E, 0x42, 0x40];
const CANVAS: Rgb = [0xC8, 0xB0, 0x86];
const TROUSER_BROWN: Rgb = [0x74, 0x5C, 0x4C];
const TROUSER_SLATE: Rgb = [0x5C, 0x5C, 0x78];
const GOLD: Rgb = [0xE6, 0xBC, 0x5A];
const WHITE: Rgb = [0xF2, 0xEC, 0xE0];

fn outfit(job: Job) -> Outfit {
    let base = Outfit {
        tunic: LINEN,
        trim: dusk(LINEN, 2),
        apron: None,
        stripes: None,
        trousers: TROUSER_BROWN,
        belt: LEATHER,
        rolled: false,
        robe: false,
        hat: Hat::None,
        back: Back::None,
    };
    match job {
        Job::Wanderer => base,
        Job::Grower => Outfit {
            tunic: [0x7C, 0x9C, 0x5E],
            trim: [0x5E, 0x7A, 0x4E],
            trousers: [0x8C, 0x70, 0x52],
            hat: Hat::Straw([0x7A, 0x9E, 0x5A]),
            ..base
        },
        Job::Angler => Outfit {
            tunic: [0x5E, 0x78, 0xAA],
            trim: [0x4A, 0x5E, 0x8C],
            apron: Some([0xE2, 0xB8, 0x4E]),
            trousers: TROUSER_SLATE,
            hat: Hat::Knit([0x48, 0x94, 0x96]),
            ..base
        },
        Job::Smokehand => Outfit {
            tunic: [0x96, 0x52, 0x48],
            trim: [0x74, 0x40, 0x42],
            apron: Some(WHITE),
            stripes: Some([0xC8, 0x4A, 0x50]),
            rolled: true,
            hat: Hat::Band([0xC8, 0x4A, 0x50]),
            ..base
        },
        Job::Cook => Outfit {
            tunic: [0xE6, 0xDA, 0xC4],
            trim: [0xC0, 0xAE, 0x96],
            apron: Some(WHITE),
            trousers: TROUSER_SLATE,
            rolled: true,
            hat: Hat::Toque,
            ..base
        },
        Job::Smelter => Outfit {
            tunic: [0x5E, 0x58, 0x6E],
            trim: [0x48, 0x44, 0x5C],
            apron: Some(LEATHER),
            rolled: true,
            hat: Hat::Bandana([0xE0, 0x7A, 0x44]),
            back: Back::Soot,
            ..base
        },
        Job::Armourer => Outfit {
            tunic: [0x64, 0x6E, 0x8C],
            trim: [0x4C, 0x54, 0x72],
            apron: Some(LEATHER_D),
            trousers: TROUSER_SLATE,
            rolled: true,
            hat: Hat::Goggles,
            ..base
        },
        Job::Toolwright => Outfit {
            tunic: [0xB4, 0x6E, 0x46],
            trim: [0x8E, 0x56, 0x40],
            apron: Some(LEATHER),
            rolled: true,
            hat: Hat::Flat([0x6E, 0x58, 0x4E]),
            ..base
        },
        Job::Bladewright => Outfit {
            tunic: [0x54, 0x68, 0x96],
            trim: [0x40, 0x4E, 0x76],
            trousers: [0x6A, 0x5A, 0x6C],
            belt: LEATHER_D,
            hat: Hat::Bandana([0x9C, 0x3E, 0x4A]),
            ..base
        },
        Job::Carpenter => Outfit {
            tunic: [0xC8, 0x96, 0x46],
            trim: [0xA0, 0x74, 0x3A],
            apron: Some(CANVAS),
            hat: Hat::Flat([0x8A, 0x6A, 0x42]),
            back: Back::Pencil,
            ..base
        },
        Job::Mason => Outfit {
            tunic: [0x96, 0x94, 0xA2],
            trim: [0x74, 0x72, 0x86],
            apron: Some([0xB4, 0xAE, 0xA4]),
            trousers: TROUSER_SLATE,
            rolled: true,
            hat: Hat::Skull([0x82, 0x7E, 0x8C]),
            ..base
        },
        Job::Weaver => Outfit {
            tunic: [0xC8, 0x78, 0x8C],
            trim: [0xA2, 0x5C, 0x76],
            trousers: [0x7A, 0x5C, 0x70],
            hat: Hat::Scarf([0x8E, 0x5E, 0x96]),
            back: Back::Shawl([0x8E, 0x5E, 0x96]),
            ..base
        },
        Job::Fletcher => Outfit {
            tunic: [0x46, 0x78, 0x5A],
            trim: [0x36, 0x5E, 0x4C],
            belt: LEATHER_D,
            hat: Hat::Feather([0x3A, 0x64, 0x4E], [0xD2, 0x5C, 0x56]),
            back: Back::Quiver,
            ..base
        },
        Job::Lorekeeper => Outfit {
            tunic: [0x78, 0x46, 0x6E],
            trim: GOLD,
            robe: true,
            belt: [0x5A, 0x36, 0x56],
            hat: Hat::Spectacles,
            ..base
        },
        Job::Wayfinder => Outfit {
            tunic: [0x3E, 0x52, 0x84],
            trim: [0xC8, 0x9C, 0x54],
            robe: true,
            belt: LEATHER,
            hat: Hat::Wide([0x36, 0x46, 0x70], [0xC8, 0x9C, 0x54]),
            back: Back::Satchel,
            ..base
        },
        Job::Hearthseer => Outfit {
            tunic: [0x62, 0x48, 0x96],
            trim: GOLD,
            robe: true,
            belt: GOLD,
            hat: Hat::Hood([0x52, 0x3C, 0x82], GOLD),
            ..base
        },
    }
}

/// A trade's tunic colour (for the change-of-clothes puff and the map).
pub fn tunic(job: Job) -> Rgb {
    outfit(job).tunic
}

/// The model key: trade and face index (into [`FACES`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct VillagerKey {
    pub job: Job,
    pub face: u8,
}

impl VillagerKey {
    /// Every model the game draws (16 trades by 8 faces), for meshing once at start.
    pub fn all() -> Vec<VillagerKey> {
        Job::ALL
            .into_iter()
            .flat_map(|job| (0..FACES.len() as u8).map(move |face| VillagerKey { job, face }))
            .collect()
    }
}

/// The joint pivots of the villager figure (model units).
pub fn pivots() -> [[f32; 3]; JOINTS] {
    let mut p = [[0.0f32, 6.0, 0.0]; JOINTS];
    p[HIPS] = [0.0, 6.0, 0.0];
    p[TORSO] = [0.0, 6.0, 0.0];
    p[HEAD] = [0.0, 13.0, 0.0];
    p[ARM_L] = [4.0, 12.0, 0.5];
    p[ARM_R] = [-4.0, 12.0, 0.5];
    p[LEG_L] = [1.0, 6.0, 0.0];
    p[LEG_R] = [-1.0, 6.0, 0.0];
    p
}

/// A villager figure.
pub fn rig(key: VillagerKey) -> Rig {
    let face = FACES[key.face as usize % FACES.len()];
    let o = outfit(key.job);
    let cloth = |c: Rgb, x: i16, y: i16, z: i16, salt: u32| -> Rgb {
        match speck(x, y, z, salt) % 9 {
            0 => dusk(c, 2),
            1 => light(c, 1),
            _ => c,
        }
    };

    // ---- Legs: boots, trousers (or the robe's skirt, split so each half swings with its leg) ----
    let leg = |x0: i16, outer: i16| {
        let mut c = Cells::default();
        c.fill([x0, 0, -1], [x0 + 1, 5, 0], |x, y, z| {
            Some(match y {
                0 => BOOT_D,
                1 => BOOT,
                2 if z == 0 => BOOT,
                _ => cloth(o.trousers, x, y, z, 0x11),
            })
        });
        // The tunic's skirt (y 4-5) or the robe (y 1-5) hangs a cell wider than the leg on the outside.
        let (bottom, col) = if o.robe { (1, o.tunic) } else { (4, o.tunic) };
        let (xa, xb) = if outer > x0 {
            (x0, outer)
        } else {
            (outer, x0 + 1)
        };
        c.fill([xa, bottom, -2], [xb, 5, 1], |x, y, z| {
            let hem = y == bottom;
            Some(if hem {
                o.trim
            } else {
                cloth(col, x, y, z, 0x21)
            })
        });
        if let Some(a) = o.apron {
            // The apron's lower half covers the front of the skirt.
            c.fill(
                [xa, if o.robe { 2 } else { 3 }, 2],
                [xb, 5, 2],
                |x, y, _| Some(apron_at(a, o.stripes, x, y)),
            );
        }
        c
    };
    let leg_l = leg(0, 2);
    let leg_r = leg(-2, -3);

    // ---- Torso ----
    let mut torso = Cells::default();
    torso.fill([-3, 6, -2], [2, 12, 1], |x, y, z| {
        Some(if y == 12 && (x == -1 || x == 0) && z == 1 {
            face.skin // the neck opening
        } else if y == 12 {
            o.trim
        } else {
            cloth(o.tunic, x, y, z, 0x31)
        })
    });
    // Belt with a buckle.
    torso.fill([-3, 7, -2], [2, 7, 1], |_, _, _| Some(o.belt));
    torso.set(-1, 7, 2, GOLD);
    torso.set(0, 7, 2, GOLD);
    if let Some(a) = o.apron {
        // Bib and straps: front panel from the belt up to the chest, straps over the shoulders.
        torso.fill([-2, 6, 2], [1, 10, 2], |x, y, _| {
            (y != 7).then(|| apron_at(a, o.stripes, x, y))
        });
        torso.fill([-2, 11, 2], [-2, 12, 2], |_, _, _| Some(dusk(a, 1)));
        torso.fill([1, 11, 2], [1, 12, 2], |_, _, _| Some(dusk(a, 1)));
        torso.solid([-2, 12, -2], [-2, 12, 1], dusk(a, 1));
        torso.solid([1, 12, -2], [1, 12, 1], dusk(a, 1));
        // Ties at the back.
        torso.set(-1, 7, -3, dusk(a, 2));
        torso.set(0, 7, -3, dusk(a, 2));
    }
    if o.robe {
        // A trim down the front opening and round the cuffs (on the arms below).
        torso.fill([-1, 8, 2], [0, 12, 2], |_, y, _| {
            Some(if y % 2 == 0 { o.trim } else { dusk(o.trim, 1) })
        });
    }
    match o.back {
        Back::Quiver => {
            // A leather tube slung from the right shoulder to the left hip, arrow fletchings out the top.
            for i in 0..7 {
                torso.solid([1 - i / 2, 6 + i, -3], [2 - i / 2, 6 + i, -3], LEATHER);
            }
            torso.set(-2, 13, -3, [0xEE, 0xE4, 0xD2]);
            torso.set(-1, 13, -3, [0xD2, 0x5C, 0x56]);
            torso.set(-2, 14, -3, [0xD2, 0x5C, 0x56]);
            // The strap across the chest.
            for i in 0..5 {
                torso.set(-2 + i, 12 - i, 2, LEATHER_D);
            }
        }
        Back::Satchel => {
            for i in 0..6 {
                torso.set(-3 + i, 12 - i, 2, LEATHER);
            }
            torso.solid([2, 6, -1], [3, 8, 1], LEATHER);
            torso.set(3, 7, 0, GOLD);
        }
        Back::Shawl(c) => {
            torso.fill([-3, 10, -3], [2, 12, 2], |x, y, z| {
                let edge = z == -3 || z == 2 || y == 12;
                (edge && !(z == 2 && y < 12 && (-1..=0).contains(&x)))
                    .then(|| cloth(c, x, y, z, 0x41))
            });
            torso.fill([-3, 9, -3], [2, 9, -3], |x, _, _| {
                (x % 2 == 0).then_some(dusk(c, 2))
            });
        }
        Back::Pencil | Back::Soot | Back::None => {}
    }
    if o.back == Back::Soot {
        for (x, y) in [(-2, 10), (1, 9), (2, 11), (-3, 8)] {
            torso.set(x, y, 2, dusk(o.tunic, 4));
        }
    }

    // ---- Arms ----
    let arm = |x0: i16, left: bool| {
        let mut c = Cells::default();
        let sleeve_to = if o.rolled { 9 } else { 7 };
        c.fill([x0, 5, -1], [x0 + 1, 12, 0], |x, y, z| {
            Some(if y >= sleeve_to {
                if y == sleeve_to && !o.rolled {
                    o.trim
                } else if y == sleeve_to && o.rolled {
                    light(o.tunic, 2) // the rolled cuff
                } else {
                    cloth(o.tunic, x, y, z, 0x51)
                }
            } else {
                face.skin
            })
        });
        if o.robe {
            // Wide sleeves: one more cell round the forearm.
            let out = if left { x0 + 2 } else { x0 - 1 };
            c.fill([out, 7, -1], [out, 10, 0], |_, y, _| {
                Some(if y == 7 { o.trim } else { o.tunic })
            });
            c.fill([x0, 7, 1], [x0 + 1, 10, 1], |_, y, _| {
                Some(if y == 7 { o.trim } else { o.tunic })
            });
        }
        // Fingers a shade darker at the bottom.
        c.solid([x0, 5, -1], [x0 + 1, 5, 0], dusk(face.skin, 1));
        c
    };
    let mut arm_l = arm(3, true);
    let arm_r = arm(-5, false);
    if matches!(o.back, Back::Quiver) {
        // A leather bracer on the bow arm.
        arm_l.solid([3, 6, -1], [4, 7, 0], LEATHER_D);
    }

    // ---- Head ----
    let mut head = Cells::default();
    let skin_d = dusk(face.skin, 1);
    head.fill([-3, 13, -3], [2, 18, 2], |_, _, _| Some(face.skin));
    // Eyes: a dark iris with a pale glint on the inner corner, brows of the hair colour above.
    for x in [-2i16, 1] {
        head.set(x, 15, 2, EYE);
        head.set(x, 16, 2, dusk(face.hair, 1));
    }
    head.set(-3, 15, 2, EYE_GLINT);
    head.set(2, 15, 2, EYE_GLINT);
    // A small round nose (two cells wide, one out) and rosy cheeks.
    head.set(-1, 14, 3, light(skin_d, 0));
    head.set(0, 14, 3, light(skin_d, 0));
    head.set(-1, 15, 3, face.skin);
    head.set(0, 15, 3, face.skin);
    head.set(-3, 14, 2, [0xE0, 0x94, 0x8A]);
    head.set(2, 14, 2, [0xE0, 0x94, 0x8A]);
    // Mouth.
    head.set(-1, 13, 2, dusk(face.skin, 3));
    head.set(0, 13, 2, dusk(face.skin, 3));
    // Ears.
    head.set(-4, 15, -1, skin_d);
    head.set(3, 15, -1, skin_d);
    // Hair.
    let hc = face.hair;
    let hair = |x: i16, y: i16, z: i16| match speck(x, y, z, 0x61) % 5 {
        0 => light(hc, 1),
        1 => dusk(hc, 1),
        _ => hc,
    };
    match face.style {
        Hair::Short => {
            head.fill([-3, 18, -3], [2, 18, 2], |x, y, z| Some(hair(x, y, z)));
            head.fill([-3, 14, -3], [2, 17, -3], |x, y, z| Some(hair(x, y, z)));
            head.fill([-3, 16, -2], [-3, 17, 1], |x, y, z| Some(hair(x, y, z)));
            head.fill([2, 16, -2], [2, 17, 1], |x, y, z| Some(hair(x, y, z)));
            head.fill([-3, 19, -2], [2, 19, 0], |x, y, z| {
                (speck(x, y, z, 7) % 3 != 0).then(|| hair(x, y, z))
            });
            // A side parting fringe.
            head.fill([-3, 17, 2], [0, 17, 2], |x, y, z| Some(hair(x, y, z)));
        }
        Hair::Tail => {
            head.fill([-3, 18, -3], [2, 18, 2], |x, y, z| Some(hair(x, y, z)));
            head.fill([-3, 13, -3], [2, 17, -3], |x, y, z| Some(hair(x, y, z)));
            head.fill([-3, 14, -2], [-3, 17, 1], |x, y, z| Some(hair(x, y, z)));
            head.fill([2, 14, -2], [2, 17, 1], |x, y, z| Some(hair(x, y, z)));
            head.fill([-3, 17, 2], [2, 17, 2], |x, y, z| {
                (x != -1).then(|| hair(x, y, z))
            });
            // The tail: a tie, then down the back to the shoulders.
            head.solid([-1, 15, -4], [0, 16, -4], dusk(hc, 3));
            head.fill([-1, 10, -4], [0, 14, -4], |x, y, z| Some(hair(x, y, z)));
        }
        Hair::Crown => {
            head.fill([-3, 14, -3], [2, 16, -3], |x, y, z| Some(hair(x, y, z)));
            head.fill([-3, 15, -2], [-3, 16, 0], |x, y, z| Some(hair(x, y, z)));
            head.fill([2, 15, -2], [2, 16, 0], |x, y, z| Some(hair(x, y, z)));
            // The bald top a touch lighter, catching the light.
            head.solid([-2, 18, -2], [1, 18, 1], light(face.skin, 1));
        }
        Hair::Curls => {
            head.fill([-3, 17, -3], [2, 18, 2], |x, y, z| Some(hair(x, y, z)));
            head.fill([-3, 14, -3], [2, 16, -3], |x, y, z| Some(hair(x, y, z)));
            head.fill([-3, 15, -2], [-3, 16, 1], |x, y, z| Some(hair(x, y, z)));
            head.fill([2, 15, -2], [2, 16, 1], |x, y, z| Some(hair(x, y, z)));
            // Curls stand out of the top and sides in a grid-snapped scatter.
            head.fill([-4, 15, -4], [3, 19, 3], |x, y, z| {
                let outside = x == -4 || x == 3 || z == -4 || z == 3 || y == 19;
                let face_side = z == 3 && y < 18;
                (outside && !face_side && speck(x, y, z, 0x71) % 3 == 0).then(|| hair(x, y, z))
            });
            head.fill([-3, 17, 2], [2, 17, 2], |x, y, z| {
                (x % 2 == 0).then(|| hair(x, y, z))
            });
        }
    }
    if face.beard {
        // Over the jaw and chin, round the mouth, down onto the chest by one.
        head.fill([-3, 12, 2], [2, 14, 3], |x, y, z| {
            let mouth = y == 13 && z == 2 && (x == -1 || x == 0);
            let nose = y == 14 && (x == -1 || x == 0);
            let cheek = y == 14 && z == 3 && (x == -3 || x == 2);
            (!mouth && !nose && !cheek && !(z == 3 && y == 14)).then(|| hair(x, y, z))
        });
        head.fill([-3, 13, -2], [-3, 14, 1], |x, y, z| Some(hair(x, y, z)));
        head.fill([2, 13, -2], [2, 14, 1], |x, y, z| Some(hair(x, y, z)));
        head.solid([-1, 13, 3], [0, 13, 3], dusk(hc, 1)); // moustache
    }
    if o.back == Back::Pencil {
        head.solid([3, 16, 0], [3, 16, 1], [0xE8, 0xC4, 0x4C]);
        head.set(3, 16, 2, [0x6A, 0x5E, 0x6E]);
    }
    hat(&mut head, o.hat, face);

    Rig {
        parts: vec![
            torso.part(TORSO),
            head.part(HEAD),
            arm_l.part(ARM_L),
            arm_r.part(ARM_R),
            leg_l.part(LEG_L),
            leg_r.part(LEG_R),
        ],
        pivots: pivots(),
        scale: 0.1,
    }
}

/// An apron cell: plain, or striped down its length.
fn apron_at(a: Rgb, stripes: Option<Rgb>, x: i16, y: i16) -> Rgb {
    match stripes {
        Some(s) if x.rem_euclid(2) == 0 => s,
        _ if speck(x, y, 0, 0x81) % 7 == 0 => dusk(a, 1),
        _ => a,
    }
}

/// Draws the headwear over the head and hair.
fn hat(h: &mut Cells, hat: Hat, face: Face) {
    if !matches!(
        hat,
        Hat::None | Hat::Spectacles | Hat::Band(_) | Hat::Goggles
    ) {
        // Hair the hat covers (curls poking out of the crown) goes, so nothing shows through the hat's shell.
        h.0.retain(|&(x, y, z), _| !(y >= 17 && (x < -3 || x > 2 || z < -3 || z > 2 || y > 18)));
    }
    match hat {
        Hat::None => {}
        Hat::Straw(band) => {
            const STRAW: Rgb = [0xE6, 0xC8, 0x7C];
            const STRAW_D: Rgb = [0xC4, 0xA2, 0x5E];
            h.fill([-6, 18, -6], [5, 18, 5], |x, _, z| {
                let edge = x == -6 || x == 5 || z == -6 || z == 5;
                let corner = (x == -6 || x == 5) && (z == -6 || z == 5);
                (!corner).then_some(if edge || (x + z) % 3 == 0 {
                    STRAW_D
                } else {
                    STRAW
                })
            });
            h.fill([-3, 19, -3], [2, 20, 2], |x, y, z| {
                Some(if y == 19 {
                    band
                } else if (x + z) % 2 == 0 {
                    STRAW
                } else {
                    STRAW_D
                })
            });
            h.solid([-2, 21, -2], [1, 21, 1], STRAW);
        }
        Hat::Knit(c) => {
            h.fill([-3, 17, -3], [2, 19, 2], |x, y, z| {
                let shell = x == -3 || x == 2 || z == -3 || z == 2 || y == 19;
                shell.then_some(if y == 17 {
                    dusk(c, 2)
                } else if (x + y) % 2 == 0 {
                    light(c, 1)
                } else {
                    c
                })
            });
            h.solid([-4, 17, -4], [3, 17, 3], dusk(c, 2));
            h.fill([-4, 17, -3], [3, 17, 2], |_, _, _| None);
            h.solid([-1, 20, -1], [0, 21, 0], light(c, 4));
        }
        Hat::Band(c) => {
            h.fill([-4, 17, -4], [3, 17, 3], |x, _, z| {
                (x == -4 || x == 3 || z == -4 || z == 3).then_some(c)
            });
            h.solid([-1, 16, -5], [0, 17, -5], dusk(c, 2));
        }
        Hat::Goggles => {
            h.fill([-4, 17, -4], [3, 17, 3], |x, _, z| {
                (x == -4 || x == 3 || z == -4 || z == 3).then_some(LEATHER_D)
            });
            for x in [-3i16, 1] {
                h.solid([x, 17, 3], [x + 1, 18, 3], [0x8C, 0x7A, 0x6A]);
                h.set(x, 17, 4, [0xF2, 0xAE, 0x48]);
                h.set(x + 1, 17, 4, [0xF6, 0xC8, 0x70]);
            }
        }
        Hat::Flat(c) => {
            h.fill([-4, 18, -4], [3, 19, 3], |x, y, z| {
                (y == 19 || x == -4 || x == 3 || z == -4 || z == 3).then(|| {
                    if speck(x, y, z, 9) % 4 == 0 {
                        dusk(c, 1)
                    } else {
                        c
                    }
                })
            });
            h.solid([-3, 18, 4], [2, 18, 5], dusk(c, 1));
        }
        Hat::Bandana(c) => {
            h.fill([-4, 17, -4], [3, 19, 3], |x, y, z| {
                let shell = x == -4 || x == 3 || z == -4 || y == 19;
                let front = z == 3 && y >= 18;
                (shell || front).then(|| {
                    if speck(x, y, z, 5) % 5 == 0 {
                        light(c, 2)
                    } else {
                        c
                    }
                })
            });
            h.fill([-4, 17, 3], [3, 17, 3], |_, _, _| Some(dusk(c, 1)));
            h.solid([-1, 15, -5], [0, 17, -5], dusk(c, 1));
            h.set(-2, 14, -5, c);
            h.set(1, 14, -5, c);
        }
        Hat::Toque => {
            h.fill([-4, 18, -4], [3, 18, 3], |_, _, _| Some([0xDA, 0xD4, 0xCC]));
            h.fill([-3, 19, -3], [2, 22, 2], |x, y, z| {
                Some(if (x + z + y) % 3 == 0 {
                    [0xE6, 0xE0, 0xD8]
                } else {
                    WHITE
                })
            });
            h.fill([-4, 22, -4], [3, 23, 3], |x, _, z| {
                let corner = (x == -4 || x == 3) && (z == -4 || z == 3);
                (!corner).then_some(WHITE)
            });
        }
        Hat::Hood(c, trim) => {
            // The hood: a shell one cell out round the back, sides and top, the trim round the face opening.
            h.fill([-4, 12, -4], [3, 19, 3], |x, y, z| {
                let shell = x == -4 || x == 3 || z == -4 || y == 19;
                let rim = z == 3 && (x == -4 || x == 3 || y >= 18);
                if rim {
                    Some(trim)
                } else if shell {
                    Some(if speck(x, y, z, 0x91) % 6 == 0 {
                        dusk(c, 1)
                    } else {
                        c
                    })
                } else {
                    None
                }
            });
            // The point falls behind.
            h.solid([-1, 18, -5], [0, 19, -5], c);
            h.set(-1, 17, -6, dusk(c, 1));
            h.set(0, 17, -6, dusk(c, 1));
        }
        Hat::Spectacles => {
            const FRAME: Rgb = [0xC8, 0x9C, 0x54];
            const LENS: Rgb = [0xBC, 0xD4, 0xEC];
            for x in [-2i16, 1] {
                h.set(x, 15, 3, LENS);
                h.set(x, 16, 3, FRAME);
                h.set(x, 14, 3, FRAME);
            }
            h.set(-3, 15, 3, FRAME);
            h.set(2, 15, 3, FRAME);
            h.set(-1, 16, 3, FRAME);
            h.set(0, 16, 3, FRAME);
            h.solid([-4, 15, -2], [-4, 15, 2], FRAME);
            h.solid([3, 15, -2], [3, 15, 2], FRAME);
            let _ = face;
        }
        Hat::Scarf(c) => {
            h.fill([-4, 14, -4], [3, 19, 3], |x, y, z| {
                let shell = x == -4 || x == 3 || z == -4 || y == 19;
                let front_top = z == 3 && y >= 18;
                let over_face = z == 3 && y < 18;
                ((shell || front_top) && !over_face && !(y < 16 && z > 0)).then(|| {
                    if (x + y + z) % 4 == 0 {
                        light(c, 2)
                    } else {
                        c
                    }
                })
            });
            h.solid([-1, 12, -5], [0, 14, -5], dusk(c, 1));
        }
        Hat::Feather(c, f) => {
            h.fill([-4, 18, -4], [3, 19, 3], |x, y, z| {
                (y == 19 || x == -4 || x == 3 || z == -4 || z == 3).then_some(c)
            });
            // Peaked: rises toward the front.
            h.solid([-2, 20, -1], [1, 20, 3], c);
            h.solid([-1, 21, 1], [0, 21, 4], c);
            h.set(-1, 21, 5, dusk(c, 1));
            h.set(0, 21, 5, dusk(c, 1));
            // The feather out the left side, back and up.
            h.fill([4, 19, -3], [4, 23, -3], |_, y, _| {
                Some(if y == 23 { light(f, 3) } else { f })
            });
            h.set(4, 22, -4, f);
            h.set(4, 21, -4, dusk(f, 1));
        }
        Hat::Skull(c) => {
            h.fill([-4, 17, -4], [3, 19, 3], |x, y, z| {
                (y == 19 || x == -4 || x == 3 || z == -4 || (z == 3 && y >= 18)).then(|| {
                    if speck(x, y, z, 0xA1) % 4 == 0 {
                        light(c, 3)
                    } else {
                        c
                    }
                })
            });
            h.solid([-3, 18, 4], [2, 18, 4], dusk(c, 2));
        }
        Hat::Wide(c, band) => {
            h.fill([-7, 18, -7], [6, 18, 6], |x, _, z| {
                let corner = (x == -7 || x == 6) && (z == -7 || z == 6);
                (!corner).then_some(if x == -7 || x == 6 || z == -7 || z == 6 {
                    dusk(c, 1)
                } else {
                    c
                })
            });
            h.fill([-3, 19, -3], [2, 20, 2], |_, y, _| {
                Some(if y == 19 { band } else { c })
            });
            h.solid([-2, 21, -2], [1, 21, 1], c);
            h.fill([-2, 21, 0], [1, 21, 0], |_, _, _| Some(dusk(c, 2)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_trade_and_face_builds() {
        for key in VillagerKey::all() {
            let r = rig(key);
            assert_eq!(r.parts.len(), 6);
            for p in &r.parts {
                assert!(!p.cells.is_empty(), "{key:?} part {}", p.joint);
            }
            let h = r.height();
            assert!((1.85..=2.45).contains(&h), "{key:?} height {h}");
        }
    }

    #[test]
    fn no_colour_is_near_black() {
        for key in VillagerKey::all() {
            for p in rig(key).parts {
                for c in p.cells {
                    let sum: u32 = c.rgb.iter().map(|&v| v as u32).sum();
                    assert!(sum >= 120, "{key:?} {:?} {:?}", c.p, c.rgb);
                }
            }
        }
    }
}

/// A villager's head and shoulders seen from the front, as a small pixel picture for menus (the trade window's
/// portrait). Each pixel is the front-most cell of the rig at that spot, a touch darker the deeper it sits, so the
/// hat brim, nose and beard read. Rows run top to bottom, columns left to right as the viewer sees them.
#[derive(Clone, Debug, PartialEq)]
pub struct Portrait {
    pub w: usize,
    pub h: usize,
    pub px: Vec<Option<Rgb>>,
}

/// How many cell rows from the top of the figure the portrait shows.
const PORTRAIT_ROWS: i32 = 13;

pub fn portrait(key: VillagerKey) -> Portrait {
    let r = rig(key);
    let cells: Vec<([i32; 3], Rgb)> = r
        .parts
        .iter()
        .flat_map(|p| {
            p.cells
                .iter()
                .map(|c| ([c.p[0] as i32, c.p[1] as i32, c.p[2] as i32], c.rgb))
        })
        .collect();
    let top = cells.iter().map(|c| c.0[1]).max().unwrap_or(0);
    let low = top - PORTRAIT_ROWS + 1;
    let near: Vec<&([i32; 3], Rgb)> = cells.iter().filter(|c| c.0[1] >= low).collect();
    let (x0, x1) = near.iter().fold((i32::MAX, i32::MIN), |(a, b), c| {
        (a.min(c.0[0]), b.max(c.0[0]))
    });
    let w = (x1 - x0 + 1).max(1) as usize;
    let h = PORTRAIT_ROWS as usize;
    let mut best: Vec<Option<(i32, Rgb)>> = vec![None; w * h];
    for c in near {
        // The viewer faces the figure: the figure's left (+x) is on the viewer's right.
        let col = (c.0[0] - x0) as usize;
        let row = (top - c.0[1]) as usize;
        let slot = &mut best[row * w + col];
        if slot.is_none_or(|(z, _)| c.0[2] > z) {
            *slot = Some((c.0[2], c.1));
        }
    }
    let front = best.iter().flatten().map(|b| b.0).max().unwrap_or(0);
    let px = best
        .into_iter()
        .map(|b| b.map(|(z, rgb)| if front - z >= 2 { dusk(rgb, 1) } else { rgb }))
        .collect();
    Portrait { w, h, px }
}

#[cfg(test)]
mod portrait_tests {
    use super::*;

    #[test]
    fn a_portrait_is_mostly_filled_and_differs_by_trade() {
        let a = portrait(VillagerKey {
            job: Job::Toolwright,
            face: 0,
        });
        let b = portrait(VillagerKey {
            job: Job::Grower,
            face: 0,
        });
        let filled = a.px.iter().flatten().count();
        assert!(filled * 2 > a.px.len(), "{filled} of {}", a.px.len());
        assert_ne!(a, b, "the hat and collar change with the trade");
        let c = portrait(VillagerKey {
            job: Job::Toolwright,
            face: 3,
        });
        assert_ne!(a, c, "the face changes with the face");
    }
}
