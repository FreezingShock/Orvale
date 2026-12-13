//! The swords' abilities and edge effects, as data for the engine's move player (`terrane_core::moves`) and particle
//! system (`terrane_core::particles`). The app plays them; this file says what each looks like, costs and does.
//!
//! The three top swords each have an ability on the ability key (default X): Glow Steel's Arclight Cleave throws a
//! crescent of lightning down the line of sight, Rime's Frostfall plants the blade and bursts rings of ice from the
//! ground, and Verdant's Wildstep dashes forward through a stream of leaves and ends in a rising cut. Every sword with
//! a glowing edge (tiers 4 to 8) sheds sparks in its glow colour along each stroke.
//!
//! Visual only until creatures exist: each ability has its damage, reach and hit window, ready for the hit code.

use crate::item_forge::SWATCHES;
use terrane_core::moves::{joint, Beat, Ease, Key, Move, REST};
use terrane_core::particles::{Anchor, Burst, Cue, Curve, Shape, BURST};

/// A dash the body makes during an ability: from share `from` to `to` of the move, at `speed` blocks a second along
/// the level facing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dash {
    pub from: f32,
    pub to: f32,
    pub speed: f32,
}

/// One sword ability.
#[derive(Clone, Copy, Debug)]
pub struct Ability {
    /// The sword's item key.
    pub item: &'static str,
    pub name: &'static str,
    /// The ability's icon in the tooltip title row: a glyph code from `glyphs.rs` (the tooltip draws it gold).
    pub icon: &'static str,
    /// What it does, for the tooltip, with chat colour tags (`chat_palette`): `&b` block counts, `&a` durations,
    /// `&e` percentages, element words in their colour, `&d` effects, then `&7` back to grey. Never `&f` (white).
    /// The tooltip still colours stat words itself.
    pub text: &'static str,
    /// Mana spent (mana is Intelligence).
    pub mana: u32,
    pub cooldown: f32,
    /// Ability damage, for the tooltip and for the hit code once creatures exist.
    pub damage: u32,
    /// How far it reaches, in blocks (the crescent's run, the rings' radius, the dash's length).
    pub reach: f32,
    /// The move the arm plays (one move).
    pub moves: &'static [Move],
    /// The particle bursts along that move.
    pub cues: &'static [Cue],
    pub dash: Option<Dash>,
    /// Shake of the camera when it lands, 0 to 1, and the share of the move at which it does.
    pub kick: (f32, f32),
    /// Its capture name: `ability_<capture>`.
    pub capture: &'static str,
}

/// The abilities, lowest tier first.
pub const ABILITIES: [Ability; 3] = [CLEAVE, FROSTFALL, WILDSTEP];

/// The ability of the sword with item key `item`.
pub fn of(item: &str) -> Option<&'static Ability> {
    ABILITIES.iter().find(|a| a.item == item)
}

/// An ability by its capture name (`cleave`, `frostfall`, `wildstep`).
pub fn named(name: &str) -> Option<&'static Ability> {
    ABILITIES.iter().find(|a| a.capture == name)
}

/// The trigger tag beside an ability's name in the tooltip: the rebindable "Sword ability" key (X by default). Right
/// click stays the guard.
pub const TRIGGER: &str = "ABILITY KEY";

/// The glow colour of a sword's edge (tiers 4 to 8 glow; lower tiers have none).
pub fn edge_glow(item: &str) -> Option<[u8; 3]> {
    let def = crate::gameplay::data::item(item)?;
    SWATCHES.get((def.tier as usize).checked_sub(1)?)?.glow
}

/// The sparks a glowing edge sheds through each stroke's hit window, streamed along the blade back from the tip and
/// tinted in the edge's glow (`Burst::emit_count` with a tint). About 70 a second.
pub const EDGE_RATE: f32 = 70.0;
pub const EDGE: Burst = Burst {
    count: 1,
    shape: Shape::Line { length: 0.55 },
    speed: [0.3, 1.2],
    push: [0.0, 0.5, 0.0],
    jitter: 0.6,
    life: [0.22, 0.4],
    size: [0.035, 0.055],
    fade: Some([0xFD, 0xFC, 0xC1]),
    gravity: 4.0,
    drag: 3.0,
    glow: true,
    streak: 0.03,
    ..BURST
};

/// The ring a glowing sword throws when an air slam lands, tinted in its glow.
pub const SLAM_RING: Burst = Burst {
    count: 28,
    shape: Shape::Ring { radius: 0.5 },
    speed: [5.0, 7.0],
    push: [0.0, 1.2, 0.0],
    life: [0.35, 0.5],
    size: [0.05, 0.08],
    gravity: 5.0,
    drag: 4.0,
    glow: true,
    streak: 0.03,
    ..BURST
};

const fn key(at: f32, ease: Ease, beat: Beat) -> Key {
    Key { at, ease, beat }
}
const START: Key = key(0.0, Ease::Linear, REST);
const END_SOFT: Key = key(1.0, Ease::Smooth, REST);

// ---- Glow Steel: Arclight Cleave -----------------------------------------------------------------------------------

const LIME: [u8; 3] = [0xDF, 0xFF, 0x6A];
const LIME_HOT: [u8; 3] = [0xF6, 0xFF, 0xC8];
const LIME_DEEP: [u8; 3] = [0x9C, 0xC8, 0x3A];
const GUNMETAL: [u8; 3] = [0x5A, 0x62, 0x86];

/// The body coils far round to the right with the blade low behind, then unwinds into one wide flat cut to the left
/// that carries the weight onto the front foot.
const CLEAVE_KEYS: [Key; 5] = [
    START,
    key(
        0.36,
        Ease::Out,
        Beat {
            arm: joint(1.1, 0.35, -1.6),
            elbow: 0.45,
            off: joint(0.9, 0.5, 0.4),
            torso: joint(0.0, 0.0, -0.75),
            head: joint(0.0, 0.0, 0.35),
            lean: -0.05,
            knees: 0.45,
            wrist: 1.2,
            grip_roll: 1.2,
            view_pos: [0.5, 0.05, -0.1],
            view_rot: [0.3, -0.5, -1.3],
            ..REST
        },
    ),
    key(
        0.5,
        Ease::In,
        Beat {
            arm: joint(1.45, 0.0, 1.15),
            elbow: -0.2,
            off: joint(0.3, 0.6, 0.0),
            torso: joint(0.0, 0.0, 0.65),
            head: joint(0.0, 0.0, -0.25),
            lean: 0.22,
            knees: 0.5,
            wrist: 1.4,
            grip_roll: 1.4,
            view_pos: [-0.35, 0.45, 0.25],
            view_rot: [0.25, 0.35, 1.25],
            ..REST
        },
    ),
    key(
        0.7,
        Ease::Out,
        Beat {
            arm: joint(1.35, 0.0, 1.3),
            elbow: -0.2,
            off: joint(0.3, 0.6, 0.0),
            torso: joint(0.0, 0.0, 0.72),
            head: joint(0.0, 0.0, -0.3),
            lean: 0.2,
            knees: 0.45,
            wrist: 1.4,
            grip_roll: 1.4,
            view_pos: [-0.4, 0.42, 0.22],
            view_rot: [0.3, 0.4, 1.3],
            ..REST
        },
    ),
    END_SOFT,
];

static CLEAVE_MOVE: [Move; 1] = [Move {
    seconds: 0.62,
    keys: &CLEAVE_KEYS,
    hit: (0.4, 0.55),
    chain_from: 2.0,
    hold_at: None,
}];

/// The crescent: an arc of lightning at chest height, tipped 25 degrees like the cut that threw it, that flies 16
/// blocks a second down the line of sight in three layers (white-hot core, lime body, dull sparks that drop), and
/// crackles where it passes.
const CRESCENT: Burst = Burst {
    count: 54,
    shape: Shape::Face {
        radius: 1.1,
        from: -1.2,
        to: 1.2,
        tilt: 0.45,
    },
    speed: [0.2, 0.6],
    push: [0.0, 0.0, 16.0],
    life: [0.55, 0.62],
    size: [0.1, 0.14],
    colors: &[LIME_HOT, LIME, LIME],
    fade: Some(LIME_DEEP),
    drag: 0.6,
    glow: true,
    streak: 0.012,
    curve: Curve::Hold,
    ..BURST
};
const CRESCENT_HALO: Burst = Burst {
    count: 34,
    shape: Shape::Face {
        radius: 0.92,
        from: -1.1,
        to: 1.1,
        tilt: 0.45,
    },
    speed: [0.4, 1.4],
    push: [0.0, 0.0, 15.0],
    jitter: 0.8,
    life: [0.45, 0.6],
    size: [0.04, 0.06],
    colors: &[LIME, LIME_DEEP],
    drag: 0.8,
    glow: true,
    streak: 0.01,
    ..BURST
};
const CRESCENT_DROPS: Burst = Burst {
    count: 18,
    shape: Shape::Face {
        radius: 1.3,
        from: -1.1,
        to: 1.1,
        tilt: 0.45,
    },
    speed: [0.5, 1.5],
    push: [0.0, 0.5, 12.0],
    jitter: 1.0,
    life: [0.5, 0.75],
    size: [0.05, 0.07],
    colors: &[GUNMETAL, LIME_DEEP],
    gravity: 9.0,
    drag: 1.2,
    ..BURST
};
/// Branching crackles along the crescent's path: small bursts that wait for the arc to reach them.
const fn crackle(delay: f32) -> Burst {
    Burst {
        count: 9,
        shape: Shape::Point,
        speed: [2.0, 4.5],
        life: [0.14, 0.24],
        size: [0.035, 0.05],
        colors: &[LIME_HOT, LIME],
        drag: 5.0,
        glow: true,
        streak: 0.03,
        delay: [delay, delay + 0.02],
        ..BURST
    }
}
/// The flash on the blade as the cut starts.
const CLEAVE_FLASH: Burst = Burst {
    count: 16,
    shape: Shape::Ball { radius: 0.15 },
    speed: [2.5, 5.0],
    life: [0.15, 0.25],
    size: [0.04, 0.06],
    colors: &[LIME_HOT, LIME],
    drag: 6.0,
    glow: true,
    streak: 0.025,
    ..BURST
};
const CLEAVE_CUES: [Cue; 10] = [
    Cue::stream(0.3, 0.46, 90.0, Anchor::Tip, [0.0; 3], CLEAVE_FLASH),
    Cue::once(0.44, Anchor::Tip, [0.0; 3], CLEAVE_FLASH),
    Cue::once(0.46, Anchor::Chest, [0.0, -0.5, 0.5], CRESCENT),
    Cue::once(0.46, Anchor::Chest, [0.0, -0.5, 0.45], CRESCENT_HALO),
    Cue::once(0.46, Anchor::Chest, [0.0, -0.5, 0.45], CRESCENT_DROPS),
    Cue::once(0.47, Anchor::Chest, [0.9, 0.2, 2.5], crackle(0.1)),
    Cue::once(0.47, Anchor::Chest, [-0.8, 0.0, 4.3], crackle(0.2)),
    Cue::once(0.47, Anchor::Chest, [0.6, 0.3, 6.1], crackle(0.31)),
    Cue::once(0.47, Anchor::Chest, [-0.5, 0.1, 7.9], crackle(0.42)),
    Cue::once(0.47, Anchor::Chest, [0.0, 0.2, 9.0], crackle(0.5)),
];

pub const CLEAVE: Ability = Ability {
    item: "orvale:glow_steel_sword",
    name: "Arclight Cleave",
    icon: "E029",
    text: "Cleave the air and throw a crescent of &elightning &b9 blocks &7ahead that strikes &6everything &7it passes through.",
    mana: 40,
    cooldown: 5.0,
    damage: 180,
    reach: 9.0,
    moves: &CLEAVE_MOVE,
    cues: &CLEAVE_CUES,
    dash: None,
    kick: (0.18, 0.46),
    capture: "cleave",
};

// ---- Rime: Frostfall -----------------------------------------------------------------------------------------------

const ICE: [u8; 3] = [0xA8, 0xD4, 0xEA];
const ICE_LIGHT: [u8; 3] = [0xD6, 0xF0, 0xFA];
const ICE_DEEP: [u8; 3] = [0x7A, 0xA8, 0xCC];
const ICE_GLOW: [u8; 3] = [0x9F, 0xF4, 0xFF];
const FROST: [u8; 3] = [0xEE, 0xF8, 0xFF];
/// Mist fades to the blue-purple shade of the look, never to grey.
const MIST_SHADE: [u8; 3] = [0x8E, 0x9A, 0xC8];

/// Both hands lift the blade high, point down; the body rises on its toes, then drops into a deep kneel and drives the
/// blade into the ground before the feet, and holds it there while the ice comes up.
const FROSTFALL_KEYS: [Key; 6] = [
    START,
    key(
        0.3,
        Ease::Out,
        Beat {
            arm: joint(3.0, 0.1, 0.05),
            elbow: 0.8,
            off: joint(2.9, 0.1, 0.0),
            head: joint(-0.3, 0.0, 0.0),
            lean: -0.25,
            lift: 0.08,
            knees: 0.05,
            wrist: -0.5,
            view_pos: [-0.08, 0.6, -0.1],
            view_rot: [-1.1, 0.0, 0.0],
            ..REST
        },
    ),
    key(
        0.44,
        Ease::In,
        Beat {
            arm: joint(0.55, 0.0, 0.1),
            elbow: -0.05,
            off: joint(0.7, -0.25, 0.4),
            head: joint(0.3, 0.0, 0.0),
            lean: 0.55,
            lift: -0.14,
            knees: 1.0,
            wrist: 1.35,
            view_pos: [-0.15, 0.05, 0.38],
            view_rot: [2.2, 0.0, 0.0],
            ..REST
        },
    ),
    key(
        0.7,
        Ease::Linear,
        Beat {
            arm: joint(0.5, 0.0, 0.1),
            elbow: -0.05,
            off: joint(0.65, -0.25, 0.4),
            head: joint(0.25, 0.0, 0.0),
            lean: 0.5,
            lift: -0.13,
            knees: 0.95,
            wrist: 1.4,
            view_pos: [-0.15, 0.04, 0.37],
            view_rot: [2.25, 0.0, 0.0],
            ..REST
        },
    ),
    key(
        0.82,
        Ease::Out,
        Beat {
            arm: joint(0.9, 0.0, 0.1),
            elbow: 0.2,
            off: joint(0.5, -0.1, 0.2),
            lean: 0.2,
            knees: 0.5,
            wrist: 1.0,
            view_pos: [-0.1, 0.1, 0.2],
            view_rot: [1.2, 0.0, 0.0],
            ..REST
        },
    ),
    END_SOFT,
];

static FROSTFALL_MOVE: [Move; 1] = [Move {
    seconds: 0.95,
    keys: &FROSTFALL_KEYS,
    hit: (0.44, 0.62),
    chain_from: 2.0,
    hold_at: None,
}];

/// A ring of ice spikes that burst up out of the ground at `radius` after `delay` seconds, stand a moment and sink
/// away: tall slivers (stretched, so they keep their shape as they stop), lit like ice, leaning out from the centre.
const fn shards(radius: f32, count: u16, delay: f32) -> Burst {
    Burst {
        count,
        shape: Shape::Ring { radius },
        speed: [0.3, 0.9],
        push: [0.0, 7.0, 0.0],
        jitter: 0.6,
        life: [0.55, 0.75],
        size: [0.11, 0.17],
        colors: &[ICE, ICE_LIGHT, ICE_DEEP, ICE],
        gravity: 2.0,
        drag: 7.5,
        stretch: 0.42,
        curve: Curve::Shrink,
        delay: [delay, delay + 0.04],
        ..BURST
    }
}
/// Glowing frost glints that ride up with each ring.
const fn glints(radius: f32, delay: f32) -> Burst {
    Burst {
        count: 14,
        shape: Shape::Ring { radius },
        speed: [0.2, 0.8],
        push: [0.0, 4.0, 0.0],
        jitter: 1.4,
        life: [0.5, 0.9],
        size: [0.05, 0.07],
        colors: &[ICE_GLOW, FROST],
        gravity: 3.0,
        drag: 1.5,
        glow: true,
        delay: [delay, delay + 0.05],
        ..BURST
    }
}
/// The burst where the point goes in.
const FROST_IMPACT: Burst = Burst {
    count: 22,
    shape: Shape::Point,
    speed: [3.0, 6.0],
    push: [0.0, 3.0, 0.0],
    life: [0.25, 0.4],
    size: [0.05, 0.08],
    colors: &[FROST, ICE_GLOW],
    gravity: 10.0,
    drag: 3.0,
    glow: true,
    streak: 0.03,
    ..BURST
};
/// Cold mist rolling out low over the ground.
const MIST: Burst = Burst {
    count: 44,
    shape: Shape::Disc { radius: 3.6 },
    speed: [0.3, 0.7],
    push: [0.0, 0.1, 0.0],
    jitter: 0.4,
    life: [0.9, 1.4],
    size: [0.22, 0.34],
    colors: &[FROST, ICE_LIGHT],
    fade: Some(MIST_SHADE),
    gravity: -0.1,
    drag: 1.4,
    curve: Curve::Puff,
    opacity: 0.4,
    delay: [0.05, 0.25],
    ..BURST
};
/// Snow that drifts down afterwards over the rings.
const SNOW: Burst = Burst {
    count: 30,
    shape: Shape::Disc { radius: 3.8 },
    speed: [0.1, 0.3],
    push: [0.0, -0.4, 0.0],
    jitter: 0.3,
    life: [1.2, 1.8],
    size: [0.04, 0.06],
    colors: &[FROST],
    gravity: 0.5,
    drag: 1.8,
    glow: true,
    curve: Curve::Hold,
    delay: [0.15, 0.6],
    ..BURST
};
const FROSTFALL_CUES: [Cue; 10] = [
    Cue::stream(0.1, 0.42, 40.0, Anchor::Tip, [0.0; 3], glints(0.05, 0.0)),
    Cue::once(0.45, Anchor::Feet, [0.0, 0.05, 0.9], FROST_IMPACT),
    Cue::once(0.45, Anchor::Feet, [0.0, -0.3, 0.0], shards(1.3, 16, 0.0)),
    Cue::once(0.45, Anchor::Feet, [0.0, -0.3, 0.0], shards(2.5, 26, 0.1)),
    Cue::once(0.45, Anchor::Feet, [0.0, -0.3, 0.0], shards(3.7, 36, 0.2)),
    Cue::once(0.45, Anchor::Feet, [0.0, 0.1, 0.0], glints(1.3, 0.0)),
    Cue::once(0.45, Anchor::Feet, [0.0, 0.1, 0.0], glints(2.5, 0.1)),
    Cue::once(0.45, Anchor::Feet, [0.0, 0.1, 0.0], glints(3.7, 0.2)),
    Cue::once(0.47, Anchor::Feet, [0.0, 0.15, 0.0], MIST),
    Cue::once(0.5, Anchor::Feet, [0.0, 3.0, 0.0], SNOW),
];

pub const FROSTFALL: Ability = Ability {
    item: "orvale:rime_sword",
    name: "Frostfall",
    icon: "E006",
    text: "Drive the blade into the ground: &bthree rings of ice &7burst up within &b4 blocks&7, striking everything they reach and &dslowing &7it by &e40% &7for &a3s&7.",
    mana: 70,
    cooldown: 8.0,
    damage: 240,
    reach: 4.0,
    moves: &FROSTFALL_MOVE,
    cues: &FROSTFALL_CUES,
    dash: None,
    kick: (0.5, 0.45),
    capture: "frostfall",
};

// ---- Verdant: Wildstep ---------------------------------------------------------------------------------------------

const MINT: [u8; 3] = [0x7C, 0xFF, 0xB0];
const MINT_PALE: [u8; 3] = [0xC8, 0xFF, 0xDC];
const LEAF: [u8; 3] = [0x3F, 0x80, 0x50];
const LEAF_LIGHT: [u8; 3] = [0x6F, 0xB0, 0x70];
const LEAF_DEEP: [u8; 3] = [0x1F, 0x50, 0x34];
const GOLD: [u8; 3] = [0xF7, 0xD2, 0x7A];

/// A low, coiled crouch with the blade trailing back, a lunge that carries the body forward, then a rising cut from
/// low left to high right as it stops.
const WILDSTEP_KEYS: [Key; 6] = [
    START,
    key(
        0.14,
        Ease::Out,
        Beat {
            arm: joint(0.2, 0.3, -0.6),
            elbow: 0.6,
            off: joint(1.0, 0.2, -0.3),
            torso: joint(0.0, 0.0, -0.3),
            lean: 0.45,
            knees: 0.8,
            wrist: 1.0,
            view_pos: [0.35, -0.15, -0.2],
            view_rot: [0.9, -0.2, -0.6],
            ..REST
        },
    ),
    key(
        0.42,
        Ease::Linear,
        Beat {
            arm: joint(-0.2, 0.25, -0.4),
            elbow: 0.2,
            off: joint(1.3, 0.3, -0.2),
            torso: joint(0.0, 0.0, -0.35),
            lean: 0.6,
            knees: 0.6,
            wrist: 1.3,
            view_pos: [0.38, -0.2, -0.25],
            view_rot: [1.1, -0.2, -0.7],
            ..REST
        },
    ),
    key(
        0.6,
        Ease::In,
        Beat {
            arm: joint(2.4, 0.2, 0.5),
            elbow: -0.15,
            off: joint(0.4, 0.4, 0.0),
            torso: joint(0.0, 0.0, 0.45),
            head: joint(-0.15, 0.0, -0.1),
            lean: 0.0,
            lift: 0.04,
            knees: 0.25,
            wrist: 1.3,
            view_pos: [-0.2, 0.75, 0.15],
            view_rot: [-0.3, 0.3, 0.9],
            ..REST
        },
    ),
    key(
        0.74,
        Ease::Out,
        Beat {
            arm: joint(2.55, 0.25, 0.6),
            elbow: -0.15,
            off: joint(0.4, 0.4, 0.0),
            torso: joint(0.0, 0.0, 0.5),
            head: joint(-0.18, 0.0, -0.12),
            lift: 0.03,
            knees: 0.2,
            wrist: 1.3,
            view_pos: [-0.24, 0.8, 0.12],
            view_rot: [-0.35, 0.35, 0.95],
            ..REST
        },
    ),
    END_SOFT,
];

static WILDSTEP_MOVE: [Move; 1] = [Move {
    seconds: 0.72,
    keys: &WILDSTEP_KEYS,
    hit: (0.46, 0.64),
    chain_from: 2.0,
    hold_at: None,
}];

/// Leaves kicked up where the dash starts.
const WILD_PUFF: Burst = Burst {
    count: 18,
    shape: Shape::Disc { radius: 0.6 },
    speed: [1.0, 2.5],
    push: [0.0, 0.5, -1.5],
    jitter: 0.6,
    life: [0.6, 0.9],
    size: [0.08, 0.12],
    colors: &[LEAF, LEAF_LIGHT, LEAF_DEEP],
    gravity: 2.5,
    drag: 2.2,
    ..BURST
};
/// The stream behind the dash: mint motes that hang in the air, and leaves that tumble down.
const WILD_MOTES: Burst = Burst {
    count: 1,
    shape: Shape::Ball { radius: 0.45 },
    speed: [0.1, 0.5],
    push: [0.0, 0.3, -1.0],
    life: [0.45, 0.8],
    size: [0.05, 0.08],
    colors: &[MINT, MINT_PALE],
    gravity: -0.3,
    drag: 2.5,
    glow: true,
    curve: Curve::Puff,
    ..BURST
};
/// Speed lines: pale streaks left hanging behind the body for a moment.
const WILD_LINES: Burst = Burst {
    count: 1,
    shape: Shape::Ball { radius: 0.55 },
    speed: [0.0, 0.2],
    push: [0.0, 0.0, -9.0],
    life: [0.14, 0.22],
    size: [0.03, 0.045],
    colors: &[MINT_PALE, MINT],
    drag: 10.0,
    glow: true,
    streak: 0.05,
    curve: Curve::Hold,
    ..BURST
};
const WILD_LEAVES: Burst = Burst {
    count: 1,
    shape: Shape::Ball { radius: 0.5 },
    speed: [0.3, 1.0],
    push: [0.0, 0.8, -2.0],
    jitter: 0.5,
    life: [0.7, 1.1],
    size: [0.08, 0.11],
    colors: &[LEAF, LEAF_LIGHT, LEAF_DEEP],
    gravity: 2.2,
    drag: 2.6,
    curve: Curve::Hold,
    ..BURST
};
/// The rising cut: a short crescent of mint light from low left to high right that flies on a few blocks, and a bloom
/// of gold and mint petals.
const WILD_CUT: Burst = Burst {
    count: 34,
    shape: Shape::Arc {
        radius: 1.1,
        from: -1.3,
        to: 1.3,
        tilt: -0.9,
    },
    speed: [0.4, 1.2],
    push: [0.0, 0.8, 7.0],
    life: [0.24, 0.32],
    size: [0.05, 0.075],
    colors: &[MINT_PALE, MINT, MINT],
    fade: Some(LEAF_LIGHT),
    drag: 3.0,
    glow: true,
    streak: 0.012,
    curve: Curve::Hold,
    delay: [0.0, 0.06],
    ..BURST
};
const BLOOM: Burst = Burst {
    count: 24,
    shape: Shape::Ring { radius: 0.4 },
    speed: [2.5, 4.0],
    push: [0.0, 2.0, 0.0],
    jitter: 0.8,
    life: [0.7, 1.0],
    size: [0.07, 0.1],
    colors: &[MINT, GOLD, MINT_PALE, LEAF_LIGHT],
    gravity: 3.0,
    drag: 2.4,
    curve: Curve::Hold,
    ..BURST
};
const WILDSTEP_CUES: [Cue; 7] = [
    Cue::once(0.13, Anchor::Feet, [0.0; 3], WILD_PUFF),
    Cue::stream(
        0.14,
        0.42,
        160.0,
        Anchor::Chest,
        [0.0, 0.0, 0.0],
        WILD_LINES,
    ),
    Cue::stream(
        0.14,
        0.44,
        220.0,
        Anchor::Chest,
        [0.0, -0.1, 0.0],
        WILD_MOTES,
    ),
    Cue::stream(
        0.14,
        0.44,
        120.0,
        Anchor::Chest,
        [0.0, -0.3, 0.0],
        WILD_LEAVES,
    ),
    Cue::stream(0.46, 0.62, 80.0, Anchor::Tip, [0.0; 3], EDGE_MINT),
    Cue::once(0.5, Anchor::Chest, [0.0, 0.2, 0.6], WILD_CUT),
    Cue::once(0.52, Anchor::Feet, [0.0, 0.3, 0.8], BLOOM),
];
const EDGE_MINT: Burst = Burst {
    colors: &[MINT, MINT_PALE],
    ..EDGE
};

pub const WILDSTEP: Ability = Ability {
    item: "orvale:verdant_sword",
    name: "Wildstep",
    icon: "E022",
    text: "Dash &b6 blocks &7forward on the &2wind &7and finish with a &crising cut &7that strikes everything in your path. The dash passes &dthrough enemies&7.",
    mana: 50,
    cooldown: 6.0,
    damage: 150,
    reach: 6.0,
    moves: &WILDSTEP_MOVE,
    cues: &WILDSTEP_CUES,
    dash: Some(Dash {
        from: 0.14,
        to: 0.42,
        speed: 30.0,
    }),
    kick: (0.15, 0.5),
    capture: "wildstep",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_three_top_swords_have_abilities() {
        for key in [
            "orvale:glow_steel_sword",
            "orvale:rime_sword",
            "orvale:verdant_sword",
        ] {
            let a = of(key).expect(key);
            assert!(
                crate::gameplay::data::item(key).is_some(),
                "{key} is an item"
            );
            assert!(a.cooldown >= 3.0 && a.mana > 0 && a.damage > 0);
            assert_eq!(a.moves.len(), 1);
        }
        assert!(of("orvale:iron_sword").is_none());
    }

    #[test]
    fn cues_sit_inside_their_moves() {
        for a in ABILITIES {
            for c in a.cues {
                assert!((0.0..=1.0).contains(&c.at) && c.until >= c.at && c.until <= 1.0);
                assert!(c.until == c.at || c.rate > 0.0, "a stream has a rate");
            }
            if let Some(d) = a.dash {
                assert!(d.from < d.to && d.to < 1.0);
                // The dash covers about the reach the tooltip gives.
                let blocks = (d.to - d.from) * a.moves[0].seconds * d.speed;
                assert!((blocks - a.reach).abs() < 0.5, "{} dashes {blocks}", a.name);
            }
        }
    }

    #[test]
    fn glowing_tiers_have_an_edge_colour() {
        assert!(edge_glow("orvale:iron_sword").is_none());
        assert_eq!(edge_glow("orvale:sunbrass_sword"), Some([0xFF, 0xB3, 0x47]));
        assert_eq!(edge_glow("orvale:verdant_sword"), Some(MINT));
    }

    #[test]
    fn capture_names_find_each_ability() {
        for a in ABILITIES {
            assert_eq!(named(a.capture).map(|b| b.name), Some(a.name));
        }
    }

    #[test]
    fn icons_are_real_glyphs_and_text_never_goes_white() {
        for a in ABILITIES {
            assert!(
                crate::glyphs::GLYPHS.iter().any(|(c, _, _)| *c == a.icon),
                "{} icon {}",
                a.name,
                a.icon
            );
            assert!(!a.text.contains("&f"), "{} uses white", a.name);
            assert!(a.text.contains("&7"), "{} returns to grey", a.name);
        }
    }
}
