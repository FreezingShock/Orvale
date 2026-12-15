//! Orvale's dwarves: the player's figure, built from fine voxels (a tenth of a block) in the Orvale look's
//! flat colours. Each kind is a `terrane_core::anim::Rig`, so the engine's procedural animation moves it.
//!
//! Proportions: about 1.5 blocks tall, a big head and beard, broad shoulders, short sturdy legs. Model units are
//! voxels; +y up, +z forward, +x to the dwarf's left, feet on y = 0.

use std::collections::BTreeMap;
use terrane_core::anim::{
    Cell, Part, Rig, ARM_L, ARM_R, FORE_L, FORE_R, HEAD, HIPS, JOINTS, LEG_L, LEG_R, LIDS, SHIN_L,
    SHIN_R, TORSO,
};

pub type Rgb = [u8; 3];

/// The dwarves there are to play.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// Delver: iron helm with a lamp, auburn beard, slate tunic.
    Delver,
    /// Forgewright: bald, braided red beard, leather apron, bare forearms.
    Forgewright,
    /// Warden: moss hood and cloak, fair braided beard.
    Warden,
    /// Elder: plum robe with gold trim, a long grey beard and a tall hat.
    Elder,
    /// Tidewalker: teal oilskin hood, a salt-bleached braid, a creel on the back and a net at the hip.
    Tidewalker,
}

impl Kind {
    pub const ALL: [Kind; 5] = [
        Kind::Delver,
        Kind::Forgewright,
        Kind::Warden,
        Kind::Elder,
        Kind::Tidewalker,
    ];

    /// The colour of this dwarf's hands, for a fist closed on a held tool (the Forgewright wears heavy gloves).
    pub fn hand_rgb(self) -> Rgb {
        match self {
            Kind::Delver => [0xE2, 0xAA, 0x86],
            Kind::Forgewright => [0x4A, 0x3A, 0x34],
            Kind::Warden => [0xE6, 0xB4, 0x90],
            Kind::Elder => [0xE0, 0xAC, 0x90],
            Kind::Tidewalker => [0xD6, 0xA0, 0x7E],
        }
    }

    /// The colour of this dwarf's face (for the eyelids).
    pub fn skin_rgb(self) -> Rgb {
        match self {
            Kind::Delver => [0xE2, 0xAA, 0x86],
            Kind::Forgewright => [0xD8, 0x9A, 0x76],
            Kind::Warden => [0xE6, 0xB4, 0x90],
            Kind::Elder => [0xE0, 0xAC, 0x90],
            Kind::Tidewalker => [0xD6, 0xA0, 0x7E],
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Kind::Delver => "Delver",
            Kind::Forgewright => "Forgewright",
            Kind::Warden => "Warden",
            Kind::Elder => "Elder",
            Kind::Tidewalker => "Tidewalker",
        }
    }

    /// The next kind, wrapping (for a character picker).
    pub fn next(self) -> Kind {
        let i = Kind::ALL.iter().position(|&k| k == self).unwrap_or(0);
        Kind::ALL[(i + 1) % Kind::ALL.len()]
    }
}

/// Colours of one dwarf.
struct Look {
    skin: Rgb,
    beard: Rgb,
    beard_dark: Rgb,
    tunic: Rgb,
    tunic_dark: Rgb,
    trousers: Rgb,
    boots: Rgb,
    boots_light: Rgb,
    belt: Rgb,
    buckle: Rgb,
}

/// The sole of a boot: shade is blue-purple in this look.
const SOLE: Rgb = [0x34, 0x2C, 0x4A];
/// The three stones of the cairn mark, bottom to top, worn on each shoulder.
const CAIRN: [Rgb; 3] = [[0xB9, 0xB3, 0xC4], [0xE6, 0xB4, 0x55], [0xF7, 0xD8, 0x9A]];
const EYE: Rgb = [0x2A, 0x24, 0x3A]; // blue-purple, never black
const NOSE: Rgb = [0xD4, 0x88, 0x6E];
const CHEEK: Rgb = [0xE6, 0x9C, 0x82];

/// Joint pivots, shared by every kind (model units).
pub const PIVOTS: [[f32; 3]; JOINTS] = {
    let mut p = [[0.0; 3]; JOINTS];
    p[HIPS] = [0.0, 4.0, 0.5];
    p[TORSO] = [0.0, 5.0, 0.5];
    p[HEAD] = [0.0, 9.0, 0.5];
    p[ARM_L] = [5.5, 8.5, 0.5];
    p[ARM_R] = [-5.5, 8.5, 0.5];
    p[LEG_L] = [2.0, 4.0, 0.5];
    p[LEG_R] = [-2.0, 4.0, 0.5];
    p[FORE_L] = [5.5, 6.0, 0.5];
    p[FORE_R] = [-5.5, 6.0, 0.5];
    p[SHIN_L] = [2.0, 2.0, 0.5];
    p[SHIN_R] = [-2.0, 2.0, 0.5];
    p[LIDS] = [0.0, 11.0, 3.0];
    p
};

/// Voxels of one part while it is being built. Later paint replaces earlier paint in the same cell.
#[derive(Default)]
struct Paint(BTreeMap<(i16, i16, i16), Rgb>);

impl Paint {
    /// Fill the box from `a` to `b`, both corners included.
    fn fill(&mut self, a: [i16; 3], b: [i16; 3], rgb: Rgb) {
        for x in a[0].min(b[0])..=a[0].max(b[0]) {
            for y in a[1].min(b[1])..=a[1].max(b[1]) {
                for z in a[2].min(b[2])..=a[2].max(b[2]) {
                    self.0.insert((x, y, z), rgb);
                }
            }
        }
    }
    fn set(&mut self, x: i16, y: i16, z: i16, rgb: Rgb) {
        self.0.insert((x, y, z), rgb);
    }
    fn clear(&mut self, x: i16, y: i16, z: i16) {
        self.0.remove(&(x, y, z));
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

/// Strands: alternate two colours by column, so a beard reads as hair without a texture.
fn strand(x: i16, y: i16, a: Rgb, b: Rgb) -> Rgb {
    if (x + y / 3).rem_euclid(2) == 0 {
        a
    } else {
        b
    }
}

/// The dwarf with elbows, knees and eyelids: the rig the third-person figure wears.
pub fn dwarf(kind: Kind) -> Rig {
    articulate(dwarf_base(kind), kind)
}

/// Split a finished rig at the elbows and knees (forearm cells at y <= 5 go to the forearm joint, shin cells at
/// y <= 1 to the shin joint) and add the eyelids. Works on armoured rigs too, so armour bends with the body.
pub fn articulate(mut rig: Rig, kind: Kind) -> Rig {
    for (upper, lower, top) in [
        (ARM_L, FORE_L, 5),
        (ARM_R, FORE_R, 5),
        (LEG_L, SHIN_L, 1),
        (LEG_R, SHIN_R, 1),
    ] {
        let mut low = Vec::new();
        for part in rig.parts.iter_mut().filter(|p| p.joint == upper) {
            let (down, up): (Vec<Cell>, Vec<Cell>) = part.cells.iter().partition(|c| c.p[1] <= top);
            part.cells = up;
            low.extend(down);
        }
        rig.parts.push(Part {
            joint: lower,
            cells: low,
        });
    }
    // Lids rest hidden in the face (same colour as the skin they overlap) and drop into the eye sockets to blink.
    let skin = kind.skin_rgb();
    rig.parts.push(Part {
        joint: LIDS,
        cells: [-2i16, 1]
            .iter()
            .map(|&x| Cell {
                p: [x, 12, 3],
                rgb: skin,
            })
            .collect(),
    });
    rig
}

/// The rig for one kind of dwarf, in one piece at each arm and leg (the first-person hand uses it).
pub fn dwarf_base(kind: Kind) -> Rig {
    let look = match kind {
        Kind::Delver => Look {
            skin: [0xE2, 0xAA, 0x86],
            beard: [0xA8, 0x4E, 0x2C],
            beard_dark: [0x8A, 0x3C, 0x24],
            tunic: [0x4F, 0x5D, 0x8A],
            tunic_dark: [0x40, 0x4B, 0x74],
            trousers: [0x5E, 0x4C, 0x44],
            boots: [0x4A, 0x36, 0x30],
            boots_light: [0x6A, 0x50, 0x44],
            belt: [0x6A, 0x44, 0x2A],
            buckle: [0xF7, 0xB4, 0x5A],
        },
        Kind::Forgewright => Look {
            skin: [0xD8, 0x9A, 0x76],
            beard: [0xD0, 0x5E, 0x2A],
            beard_dark: [0xAE, 0x48, 0x22],
            tunic: [0xC2, 0x76, 0x3E],
            tunic_dark: [0xA6, 0x60, 0x32],
            trousers: [0x52, 0x46, 0x4E],
            boots: [0x44, 0x34, 0x36],
            boots_light: [0x64, 0x4C, 0x4A],
            belt: [0x3E, 0x34, 0x3E],
            buckle: [0xB9, 0xB3, 0xC4],
        },
        Kind::Warden => Look {
            skin: [0xE6, 0xB4, 0x90],
            beard: [0xE0, 0xC0, 0x72],
            beard_dark: [0xC6, 0xA2, 0x58],
            tunic: [0x72, 0x84, 0x4C],
            tunic_dark: [0x5E, 0x6E, 0x3E],
            trousers: [0x6E, 0x52, 0x3A],
            boots: [0x4E, 0x3A, 0x2E],
            boots_light: [0x72, 0x58, 0x44],
            belt: [0x5A, 0x3E, 0x2A],
            buckle: [0xB9, 0xB3, 0xC4],
        },
        Kind::Elder => Look {
            skin: [0xE0, 0xAC, 0x90],
            beard: [0xE4, 0xE0, 0xE8],
            beard_dark: [0xC4, 0xBE, 0xCE],
            tunic: [0x6C, 0x4E, 0x82],
            tunic_dark: [0x58, 0x3E, 0x6C],
            trousers: [0x6C, 0x4E, 0x82],
            boots: [0x4A, 0x3A, 0x48],
            boots_light: [0x6E, 0x58, 0x6A],
            belt: [0xE6, 0xB4, 0x55],
            buckle: [0xFB, 0xD5, 0x8A],
        },
        Kind::Tidewalker => Look {
            skin: [0xD6, 0xA0, 0x7E],
            beard: [0xE8, 0xE2, 0xCE],
            beard_dark: [0xC9, 0xC0, 0xA6],
            tunic: [0x3E, 0x8C, 0x8A],
            tunic_dark: [0x2F, 0x72, 0x74],
            trousers: [0x5A, 0x62, 0x6E],
            boots: [0x3C, 0x48, 0x50],
            boots_light: [0x5C, 0x6C, 0x72],
            belt: [0x8A, 0x6A, 0x44],
            buckle: [0xF2, 0xC9, 0x6A],
        },
    };
    let l = &look;

    // Legs: 3 wide, 4 tall, 3 deep, with boots and a toe that sticks out in front.
    let leg = |x0: i16| {
        let mut p = Paint::default();
        p.fill([x0, 2, -1], [x0 + 2, 3, 1], l.trousers);
        p.fill([x0, 0, -1], [x0 + 2, 1, 1], l.boots);
        p.fill([x0, 0, 2], [x0 + 2, 0, 2], l.boots);
        // A sole in shade (blue-purple, never black) and a lighter turned-down cuff at the top of the boot.
        p.fill([x0, 0, -1], [x0 + 2, 0, 2], SOLE);
        p.fill([x0, 1, -1], [x0 + 2, 1, 1], l.boots_light);
        p
    };
    let mut leg_l = leg(1);
    let mut leg_r = leg(-3);

    // Hips: the belt.
    let mut hips = Paint::default();
    hips.fill([-4, 4, -2], [3, 4, 2], l.belt);
    hips.fill([-1, 4, 3], [0, 4, 3], l.buckle);

    // Torso: broad, 8 wide, 4 tall above the belt, 5 deep, with a darker yoke at the shoulders.
    let mut torso = Paint::default();
    torso.fill([-4, 5, -2], [3, 8, 2], l.tunic);
    torso.fill([-4, 8, -2], [3, 8, 2], l.tunic_dark);
    for y in 5..=7 {
        torso.set(-4, y, -2, l.tunic_dark);
        torso.set(3, y, -2, l.tunic_dark);
    }

    // Arms: 3 thick, sleeves to the wrist, then a fist.
    let arm = |x0: i16| {
        let mut p = Paint::default();
        p.fill([x0, 6, -1], [x0 + 2, 8, 1], l.tunic_dark);
        p.fill([x0, 5, -1], [x0 + 2, 5, 1], l.tunic);
        p.fill([x0, 4, -1], [x0 + 2, 4, 1], l.skin);
        p
    };
    let mut arm_l = arm(4);
    let mut arm_r = arm(-7);
    // The cairn mark on each shoulder's outer face: a wide stone, a middle one, a small top one.
    for (a, x) in [(&mut arm_l, 6i16), (&mut arm_r, -7)] {
        a.set(x, 6, 0, CAIRN[0]);
        a.set(x, 6, -1, CAIRN[0]);
        a.set(x, 6, 1, CAIRN[0]);
        a.set(x, 7, 0, CAIRN[1]);
        a.set(x, 7, 1, CAIRN[1]);
        a.set(x, 8, 0, CAIRN[2]);
    }

    // Head: 6 wide, 5 tall, 6 deep. Face on the front (z = 3), then a big nose and beard in front of it.
    let mut head = Paint::default();
    head.fill([-3, 9, -2], [2, 13, 3], l.skin);
    // Hair at the back and sides.
    head.fill([-3, 10, -2], [2, 13, -2], l.beard_dark);
    head.fill([-3, 11, -1], [-3, 13, 1], l.beard_dark);
    head.fill([2, 11, -1], [2, 13, 1], l.beard_dark);
    // Eyes with brows over them.
    // Eyes sit one voxel deep in their sockets, so a lid can close over them.
    head.clear(-2, 11, 3);
    head.clear(1, 11, 3);
    head.set(-2, 11, 2, EYE);
    head.set(1, 11, 2, EYE);
    head.fill([-3, 12, 4], [-1, 12, 4], l.beard);
    head.fill([0, 12, 4], [2, 12, 4], l.beard);
    head.set(-3, 10, 3, CHEEK);
    head.set(2, 10, 3, CHEEK);
    // Nose.
    head.fill([-1, 10, 4], [0, 11, 4], NOSE);
    head.set(-1, 10, 5, NOSE);
    head.set(0, 10, 5, NOSE);
    // Moustache and beard: two layers in front, falling over the chest.
    head.fill([-3, 9, 4], [2, 9, 4], l.beard);
    for x in -3..=2 {
        head.set(x, 9, 4, strand(x, 9, l.beard, l.beard_dark));
        for y in 6..=8 {
            let edge = (x == -3 || x == 2) && y == 6;
            if !edge {
                head.set(x, y, 4, strand(x, y, l.beard, l.beard_dark));
            }
        }
    }
    head.fill([-2, 8, 5], [1, 9, 5], l.beard);
    head.fill([-1, 10, 6], [0, 10, 6], l.beard_dark); // moustache tips under the nose
    head.set(-2, 10, 5, l.beard);
    head.set(1, 10, 5, l.beard);

    match kind {
        Kind::Delver => {
            // Iron helm with a rim and a lamp on the front.
            let iron = [0x9A, 0x9C, 0xB0];
            let iron_dark = [0x76, 0x78, 0x92];
            head.fill([-3, 13, -2], [2, 14, 3], iron);
            head.fill([-2, 15, -1], [1, 15, 2], iron);
            head.fill([-4, 13, -3], [3, 13, 4], iron_dark);
            head.fill([-1, 14, 4], [0, 14, 4], [0xFB, 0xD5, 0x8A]);
            head.fill([-1, 14, 5], [0, 14, 5], [0xFD, 0xFC, 0xC1]);
            // A pickaxe hangs from the belt (left side).
            hips.fill([4, 2, -1], [4, 4, -1], [0x7A, 0x52, 0x34]);
            hips.fill([4, 2, -3], [4, 2, 1], iron);
            // Leather shoulder strap.
            for y in 5..=8 {
                torso.set(-3 + (y - 5), y, 3, l.belt);
            }
            // A ridge along the helm, and a rivet at each side of the rim.
            head.fill([-1, 16, -1], [0, 16, 1], iron_dark);
            head.set(-4, 13, 0, l.buckle);
            head.set(3, 13, 0, l.buckle);
            // Backpack with a bedroll across the top, strapped on with gold buckles.
            let pack = [0x7A, 0x52, 0x34];
            let pack_dark = [0x5E, 0x40, 0x38];
            let roll = [0x8A, 0x66, 0xA8];
            torso.fill([-3, 4, -4], [2, 7, -3], pack);
            torso.fill([-3, 4, -4], [2, 4, -4], pack_dark);
            torso.fill([-4, 8, -5], [3, 9, -3], roll);
            torso.fill([-4, 8, -5], [3, 8, -5], [0x6E, 0x50, 0x8A]);
            for x in [-3i16, 2] {
                torso.fill([x, 8, -5], [x, 9, -5], l.buckle);
            }
            torso.set(-1, 5, -5, l.buckle);
            torso.set(0, 5, -5, l.buckle);
            // Iron caps on the shoulders and leather bracers at the wrists.
            for (a, x0) in [(&mut arm_l, 4i16), (&mut arm_r, -7)] {
                a.fill([x0, 9, -1], [x0 + 2, 9, 1], iron_dark);
                a.fill([x0, 5, -1], [x0 + 2, 5, 1], l.belt);
                a.fill([x0, 5, 1], [x0 + 2, 5, 1], l.buckle);
            }
            // A pouch on the belt, in front.
            hips.fill([2, 2, 3], [3, 3, 3], pack);
            hips.fill([2, 3, 3], [3, 3, 3], pack_dark);
        }
        Kind::Forgewright => {
            // Bald crown, side hair only, and two braids hanging from the beard.
            head.fill([-3, 13, -1], [2, 13, 2], l.skin);
            head.fill([-2, 14, 0], [1, 14, 1], l.skin);
            for side in [-2i16, 1] {
                for y in 3..=5 {
                    head.set(side, y, 4, strand(side, y, l.beard_dark, l.beard));
                }
                head.set(side, 3, 4, l.buckle); // a ring on each braid
            }
            // Leather apron over the front, from chest to knee.
            let apron = [0x6E, 0x48, 0x2E];
            torso.fill([-3, 5, 3], [2, 8, 3], apron);
            hips.fill([-3, 2, 3], [2, 3, 3], apron);
            hips.fill([-3, 4, 3], [2, 4, 3], apron);
            // Bare forearms with heavy gloves.
            for (a, x0) in [(&mut arm_l, 4i16), (&mut arm_r, -7)] {
                a.fill([x0, 5, -1], [x0 + 2, 6, 1], l.skin);
                a.fill([x0, 4, -1], [x0 + 2, 4, 1], [0x4A, 0x3A, 0x34]);
            }
        }
        Kind::Warden => {
            // Hood over the top, back and sides, leaving the face open, with a point at the back.
            let hood = [0x4E, 0x6B, 0x45];
            let hood_dark = [0x40, 0x58, 0x3A];
            head.fill([-4, 10, -3], [3, 14, 2], hood);
            head.fill([-3, 14, -3], [2, 14, 3], hood);
            head.fill([-4, 10, 3], [-4, 14, 3], hood_dark);
            head.fill([3, 10, 3], [3, 14, 3], hood_dark);
            head.fill([-3, 14, 3], [2, 14, 3], hood_dark);
            head.fill([-1, 13, -4], [0, 15, -4], hood);
            // Fair braids at the sides of the beard.
            for side in [-3i16, 2] {
                for y in 4..=6 {
                    head.set(side, y, 4, strand(side, y, l.beard_dark, l.beard));
                }
            }
            // Cloak down the back, and a clasp at the throat.
            torso.fill([-4, 3, -3], [3, 8, -3], hood);
            torso.fill([-4, 8, -2], [3, 8, 2], hood);
            torso.set(-1, 8, 3, l.buckle);
            torso.set(0, 8, 3, l.buckle);
            // A quiver strap.
            for y in 5..=8 {
                torso.set(2 - (y - 5), y, 3, l.belt);
            }
        }
        Kind::Elder => {
            // Long beard down to the belt, a tall pointed hat, and gold trim on the robe.
            for x in -3..=2 {
                for y in 4..=6 {
                    let edge = (x == -3 || x == 2) && y < 6;
                    if !edge {
                        head.set(x, y, 4, strand(x, y, l.beard, l.beard_dark));
                    }
                }
            }
            head.fill([-1, 3, 4], [0, 3, 4], l.beard_dark);
            let hat = [0x58, 0x3E, 0x6C];
            let trim = [0xE6, 0xB4, 0x55];
            head.fill([-4, 13, -3], [3, 13, 4], hat);
            head.fill([-3, 14, -2], [2, 15, 3], hat);
            head.fill([-2, 16, -1], [1, 17, 2], hat);
            head.fill([-1, 18, 0], [0, 19, 1], hat);
            head.set(0, 20, 0, hat);
            head.fill([-4, 13, 4], [3, 13, 4], trim);
            head.fill([-3, 14, 3], [2, 14, 3], trim);
            // Robe: trim down the front and at the hem, and a robe skirt over the legs.
            torso.fill([-1, 5, 3], [0, 8, 3], trim);
            for (lp, x0) in [(&mut leg_l, 1i16), (&mut leg_r, -3)] {
                lp.fill([x0, 2, -1], [x0 + 2, 3, 1], l.tunic);
                lp.fill([x0, 2, 2], [x0 + 2, 2, 2], trim);
            }
            for (a, x0) in [(&mut arm_l, 4i16), (&mut arm_r, -7)] {
                a.fill([x0, 5, -1], [x0 + 2, 5, 1], trim);
            }
            // Bushy white brows.
            head.fill([-3, 12, 4], [-1, 12, 4], l.beard);
            head.fill([0, 12, 4], [2, 12, 4], l.beard);
            head.set(-3, 12, 5, l.beard_dark);
            head.set(2, 12, 5, l.beard_dark);
        }
        Kind::Tidewalker => {
            // Oilskin hood with a brim to shed spray, over a short salt-bleached beard with one long braid.
            let hood = [0x2F, 0x72, 0x74];
            let hood_light = [0x4C, 0xA6, 0xA0];
            head.fill([-4, 10, -3], [3, 14, 2], hood);
            head.fill([-3, 14, -3], [2, 14, 3], hood_light);
            head.fill([-4, 13, 3], [3, 13, 5], hood);
            head.fill([-3, 13, 4], [2, 13, 5], hood_light);
            head.fill([-4, 10, 3], [-4, 12, 3], hood);
            head.fill([3, 10, 3], [3, 12, 3], hood);
            // A shell charm pinned at the brim.
            head.set(0, 13, 6, [0xF7, 0xD8, 0x9A]);
            // One long braid down the front, tied with a gold ring and a fish-bone tip.
            for y in 2..=6 {
                head.set(1, y, 5, strand(1, y, l.beard, l.beard_dark));
            }
            head.set(1, 4, 6, l.buckle);
            head.set(1, 2, 5, [0xF7, 0xD8, 0x9A]);
            // Oilskin cape across the shoulders and a wicker creel on the back with a rolled net on top.
            torso.fill([-4, 7, -3], [3, 8, 3], hood);
            torso.fill([-4, 8, -3], [3, 8, 3], hood_light);
            let wicker = [0xB8, 0x8C, 0x54];
            let wicker_dark = [0x94, 0x6C, 0x40];
            torso.fill([-3, 3, -4], [2, 7, -3], wicker);
            for y in (3..=7).step_by(2) {
                torso.fill([-3, y, -4], [2, y, -4], wicker_dark);
            }
            torso.fill([-3, 8, -5], [2, 9, -4], [0xD8, 0xD0, 0xB4]);
            torso.fill([-3, 9, -5], [2, 9, -5], [0xB6, 0xAC, 0x90]);
            // A coiled line and a hook at the belt, on the left.
            hips.fill([4, 2, -1], [4, 4, 1], [0xD8, 0xD0, 0xB4]);
            hips.set(4, 1, 0, l.buckle);
            // Wading boots folded to the knee.
            for (lp, x0) in [(&mut leg_l, 1i16), (&mut leg_r, -3)] {
                lp.fill([x0, 2, -1], [x0 + 2, 3, 1], l.boots);
            }
        }
    }

    // The beard hangs below the head's pivot over the chest; the chest's front face sits behind it.
    for x in -3..=2 {
        torso.clear(x, 8, 3);
    }

    Rig {
        parts: vec![
            hips.part(HIPS),
            torso.part(TORSO),
            head.part(HEAD),
            arm_l.part(ARM_L),
            arm_r.part(ARM_R),
            leg_l.part(LEG_L),
            leg_r.part(LEG_R),
        ],
        pivots: PIVOTS,
        scale: 0.1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terrane_core::anim::{EAR_L, EAR_R, TAIL};

    #[test]
    fn every_dwarf_is_about_a_block_and_a_half_tall_and_has_every_part() {
        for k in Kind::ALL {
            let r = dwarf(k);
            let h = r.height();
            assert!((1.4..=2.2).contains(&h), "{} is {h} blocks tall", k.name());
            // The tail and ears are the animals' joints; a dwarf has neither.
            for j in (0..JOINTS).filter(|j| ![TAIL, EAR_L, EAR_R].contains(j)) {
                assert!(
                    r.parts.iter().any(|p| p.joint == j && !p.cells.is_empty()),
                    "{} has no part {j}",
                    k.name()
                );
            }
        }
    }

    #[test]
    fn no_dwarf_uses_black() {
        for k in Kind::ALL {
            for p in dwarf(k).parts {
                for c in p.cells {
                    let [r, g, b] = c.rgb;
                    assert!(
                        r as u32 + g as u32 + b as u32 > 60,
                        "{} has a near-black voxel",
                        k.name()
                    );
                }
            }
        }
    }

    #[test]
    fn kinds_cycle() {
        let mut k = Kind::Delver;
        for _ in 0..Kind::ALL.len() {
            k = k.next();
        }
        assert_eq!(k, Kind::Delver);
    }
}
