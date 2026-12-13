//! The game's arm moves: the sword combo, the air slam, the slide sweep, the crouch stab, the guard, and the swing of
//! each tool. The engine plays them (`terrane_core::moves`); this file says what each looks like and when it plays.
//! Nate's picks, 11 Dec 2026: a three-hit sword combo (slash, backhand, overhead finisher) linked by a press within
//! `COMBO_LINK` of a hit, never two starts closer than `INPUT_CAP`; M1 in the air slams once there are `SLAM_MIN_DROP`
//! blocks below; M1 in a slide sweeps low; M1 crouched stabs up; right-click with a sword guards. Tools do not combo,
//! but back-to-back swings alternate between two strokes so mining does not look looped. Visual only until creatures
//! exist: each move's hit window is where damage will land.
//!
//! Axes, third person: an arm's `swing` raises it forward, `spread` lifts it out to the side and `twist` turns it about
//! the vertical, positive toward the figure's left (across the body for the right arm). A torso twist that is
//! positive brings the right shoulder forward. `wrist` tips the held item from pointing out of the fist (0) toward
//! running along the arm (about 1.5), and `grip_roll` turns it about the forearm.
//!
//! Axes, first person: `view_pos` is right, up and forward in blocks; `view_rot` is pitch (positive tips the item's
//! top away from the eye), yaw (positive turns it left) and roll (positive lays its top over to the left), all about
//! the fist.

use terrane_core::moves::{joint, Beat, Ease, Key, Move, REST};
use terrane_core::registry::Tool;

/// The fewest seconds between the starts of two moves: the game-wide input cap (Nate, 4 Dec).
pub const INPUT_CAP: f32 = 0.25;
/// Seconds after a move ends in which another press still continues the combo.
pub const COMBO_LINK: f32 = 0.45;
/// Blocks of open air below the feet needed to start an air slam.
pub const SLAM_MIN_DROP: f32 = 2.0;
/// The downward speed a slam drives the body to, blocks per second.
pub const SLAM_SPEED: f32 = 26.0;
/// Seconds of hit-stop when a stroke connects (for when creatures exist) and when a slam lands.
pub const HIT_STOP: f32 = 0.05;

/// What the hand holds, as far as moves care.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// An empty hand, a block, a material or anything without its own swing.
    Hand,
    Sword,
    /// A spear: one long jab, whatever the stance.
    Spear,
    Pick,
    Axe,
    Shovel,
    Hoe,
}

impl Class {
    /// The class of a tool by its breaking class.
    pub const fn of_tool(tool: Tool) -> Class {
        match tool {
            Tool::Hand => Class::Hand,
            Tool::Pick => Class::Pick,
            Tool::Axe => Class::Axe,
            Tool::Shovel => Class::Shovel,
            Tool::Hoe => Class::Hoe,
        }
    }
}

/// How the body stands when the press comes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stance {
    Ground,
    /// Off the ground with at least `SLAM_MIN_DROP` blocks of air below.
    Air,
    Slide,
    Crouch,
}

/// The moves a press plays, by what is held and how the body stands. A sword has its own move per stance; anything
/// else swings its tool's stroke whatever the stance.
pub fn moves(class: Class, stance: Stance) -> &'static [Move] {
    match (class, stance) {
        (Class::Sword, Stance::Ground) => &SWORD_COMBO,
        (Class::Sword, Stance::Air) => &SLAM,
        (Class::Sword, Stance::Slide) => &SLIDE_SWEEP,
        (Class::Sword, Stance::Crouch) => &CROUCH_STAB,
        (Class::Spear, _) => &SPEAR_JAB,
        (Class::Pick, _) => &PICK,
        (Class::Axe, _) => &AXE,
        (Class::Shovel | Class::Hoe, _) => &SHOVEL,
        (Class::Hand, _) => &JAB,
    }
}

/// A set by its capture name (`combo`, `slam`, `sweep`, `stab`, `guard`, `pick`, `axe`, `shovel`, `jab`), with the
/// item a capture holds for it.
pub fn named(name: &str) -> Option<(&'static [Move], &'static str)> {
    Some(match name {
        "combo" => (&SWORD_COMBO, "iron_sword"),
        "slam" => (&SLAM, "iron_sword"),
        "sweep" => (&SLIDE_SWEEP, "iron_sword"),
        "stab" => (&CROUCH_STAB, "iron_sword"),
        "guard" => (&GUARD, "iron_sword"),
        "bow" => (&BOW_DRAW, "oak_bow"),
        "pick" => (&PICK, "iron_pickaxe"),
        "axe" => (&AXE, "iron_axe"),
        "shovel" => (&SHOVEL, "iron_shovel"),
        "jab" => (&JAB, "cobble"),
        "spear" => (&SPEAR_JAB, "iron_spear"),
        _ => return None,
    })
}

/// The stance for a press: in a slide, crouched, high enough in the air for a slam, or on the ground.
pub fn stance(on_ground: bool, sliding: bool, crouching: bool, air_below: f32) -> Stance {
    if sliding {
        Stance::Slide
    } else if !on_ground && air_below >= SLAM_MIN_DROP {
        Stance::Air
    } else if crouching {
        Stance::Crouch
    } else {
        Stance::Ground
    }
}

/// The guard: right-click with a sword raises the blade flat across the body and holds it there until the button is
/// let go.
pub static GUARD: [Move; 1] = [Move {
    seconds: 0.36,
    keys: &GUARD_KEYS,
    hit: (2.0, 2.0),
    chain_from: 2.0,
    hold_at: Some(0.5),
}];

/// Drawing a bow: right-click raises the bow out in front, held upright, and holds it there until the button is let
/// go; the release plays the rest of the move, the bow arm kicking up a little as the string snaps.
pub static BOW_DRAW: [Move; 1] = [Move {
    seconds: 0.42,
    keys: &BOW_DRAW_KEYS,
    hit: (2.0, 2.0),
    chain_from: 2.0,
    hold_at: Some(0.55),
}];

const fn key(at: f32, ease: Ease, beat: Beat) -> Key {
    Key { at, ease, beat }
}

const START: Key = key(0.0, Ease::Linear, REST);
const END: Key = key(1.0, Ease::Back, REST);
const END_SOFT: Key = key(1.0, Ease::Smooth, REST);

// ---- Sword combo ---------------------------------------------------------------------------------------------------

/// Hit 1: the blade cocks out to the right, then whips flat across to the left.
const SLASH_KEYS: [Key; 5] = [
    START,
    key(
        0.3,
        Ease::Out,
        Beat {
            arm: joint(1.5, 0.05, -1.15),
            elbow: 0.5,
            off: joint(0.5, 0.3, 0.0),
            torso: joint(0.0, 0.0, -0.45),
            head: joint(0.0, 0.0, 0.2),
            lean: 0.05,
            knees: 0.25,
            wrist: 1.0,
            view_pos: [0.42, 0.3, -0.02],
            view_rot: [0.15, -0.3, -1.1],
            ..REST
        },
    ),
    key(
        0.48,
        Ease::In,
        Beat {
            arm: joint(1.4, 0.0, 0.85),
            elbow: -0.15,
            off: joint(0.2, 0.4, 0.0),
            torso: joint(0.0, 0.0, 0.4),
            head: joint(0.0, 0.0, -0.15),
            lean: 0.12,
            knees: 0.35,
            wrist: 1.1,
            view_pos: [-0.2, 0.55, 0.15],
            view_rot: [0.3, 0.2, 0.95],
            ..REST
        },
    ),
    key(
        0.62,
        Ease::Out,
        Beat {
            arm: joint(1.3, 0.0, 1.0),
            elbow: -0.15,
            off: joint(0.2, 0.4, 0.0),
            torso: joint(0.0, 0.0, 0.48),
            head: joint(0.0, 0.0, -0.18),
            lean: 0.1,
            knees: 0.32,
            wrist: 1.1,
            view_pos: [-0.26, 0.5, 0.12],
            view_rot: [0.35, 0.25, 1.05],
            ..REST
        },
    ),
    END,
];

/// Hit 2: from the left, a backhand that sweeps the blade back across to the right.
const BACKHAND_KEYS: [Key; 5] = [
    START,
    key(
        0.26,
        Ease::Out,
        Beat {
            arm: joint(1.35, 0.0, 1.0),
            elbow: 0.6,
            off: joint(0.3, 0.35, 0.0),
            torso: joint(0.0, 0.0, 0.5),
            head: joint(0.0, 0.0, -0.2),
            lean: 0.05,
            knees: 0.3,
            wrist: 1.0,
            view_pos: [-0.2, 0.5, 0.0],
            view_rot: [0.3, 0.2, 0.95],
            ..REST
        },
    ),
    key(
        0.46,
        Ease::In,
        Beat {
            arm: joint(1.55, 0.1, -1.1),
            elbow: -0.15,
            off: joint(0.5, 0.2, 0.0),
            torso: joint(0.0, 0.0, -0.35),
            head: joint(0.0, 0.0, 0.15),
            lean: 0.1,
            knees: 0.35,
            wrist: 1.1,
            view_pos: [0.42, 0.36, 0.12],
            view_rot: [0.3, -0.2, -1.15],
            ..REST
        },
    ),
    key(
        0.6,
        Ease::Out,
        Beat {
            arm: joint(1.5, 0.12, -1.25),
            elbow: -0.15,
            off: joint(0.5, 0.2, 0.0),
            torso: joint(0.0, 0.0, -0.42),
            head: joint(0.0, 0.0, 0.18),
            lean: 0.08,
            knees: 0.32,
            wrist: 1.1,
            view_pos: [0.46, 0.32, 0.1],
            view_rot: [0.35, -0.25, -1.25],
            ..REST
        },
    ),
    END,
];

/// Hit 3, the finisher: both arms take the blade high over the head, the body rocks back, then the whole weight comes
/// down into a deep-kneed chop that holds a beat before it rises.
const OVERHEAD_KEYS: [Key; 5] = [
    START,
    key(
        0.36,
        Ease::Out,
        Beat {
            arm: joint(2.9, 0.1, -0.1),
            elbow: 0.5,
            off: joint(2.4, 0.2, 0.0),
            torso: joint(0.0, 0.0, -0.3),
            head: joint(-0.2, 0.0, 0.0),
            lean: -0.15,
            lift: 0.03,
            knees: 0.1,
            wrist: -0.6,
            view_pos: [-0.05, 0.9, -0.05],
            view_rot: [-0.3, 0.0, -0.1],
            ..REST
        },
    ),
    key(
        0.52,
        Ease::In,
        Beat {
            arm: joint(0.55, 0.0, 0.15),
            elbow: -0.1,
            off: joint(0.4, 0.3, 0.0),
            torso: joint(0.0, 0.0, 0.25),
            head: joint(0.2, 0.0, 0.0),
            lean: 0.35,
            lift: -0.06,
            knees: 0.7,
            wrist: 0.6,
            view_pos: [-0.08, -0.22, 0.3],
            view_rot: [1.35, 0.1, 0.2],
            ..REST
        },
    ),
    key(
        0.68,
        Ease::Out,
        Beat {
            arm: joint(0.5, 0.0, 0.15),
            elbow: -0.1,
            off: joint(0.35, 0.3, 0.0),
            torso: joint(0.0, 0.0, 0.22),
            head: joint(0.15, 0.0, 0.0),
            lean: 0.3,
            lift: -0.05,
            knees: 0.65,
            wrist: 0.65,
            view_pos: [-0.08, -0.24, 0.28],
            view_rot: [1.4, 0.1, 0.2],
            ..REST
        },
    ),
    END_SOFT,
];

/// The three-hit sword combo: slash, backhand, overhead.
pub static SWORD_COMBO: [Move; 3] = [
    Move {
        seconds: 0.36,
        keys: &SLASH_KEYS,
        hit: (0.3, 0.5),
        chain_from: 0.55,
        hold_at: None,
    },
    Move {
        seconds: 0.36,
        keys: &BACKHAND_KEYS,
        hit: (0.26, 0.48),
        chain_from: 0.55,
        hold_at: None,
    },
    Move {
        seconds: 0.52,
        keys: &OVERHEAD_KEYS,
        hit: (0.36, 0.56),
        chain_from: 0.8,
        hold_at: None,
    },
];

// ---- Air slam ------------------------------------------------------------------------------------------------------

/// Both hands take the blade overhead, then turn it point down under the body and hold there while the body drops;
/// on landing it drives into the ground, knees deep, and rises slowly.
const SLAM_KEYS: [Key; 6] = [
    START,
    key(
        0.22,
        Ease::Out,
        Beat {
            arm: joint(3.0, 0.15, 0.0),
            elbow: 0.9,
            off: joint(2.8, 0.15, 0.0),
            head: joint(-0.2, 0.0, 0.0),
            lean: -0.35,
            knees: 0.5,
            wrist: -0.3,
            view_pos: [-0.05, 0.35, -0.1],
            view_rot: [-1.0, 0.0, 0.0],
            ..REST
        },
    ),
    key(
        0.42,
        Ease::In,
        Beat {
            arm: joint(0.4, 0.0, 0.1),
            elbow: 0.0,
            off: joint(0.6, -0.3, 0.4),
            head: joint(0.25, 0.0, 0.0),
            lean: 0.5,
            knees: 0.8,
            wrist: 1.25,
            view_pos: [-0.15, 0.4, 0.25],
            view_rot: [2.0, 0.0, 0.0],
            ..REST
        },
    ),
    key(
        0.55,
        Ease::In,
        Beat {
            arm: joint(0.2, 0.0, 0.1),
            elbow: -0.1,
            off: joint(0.45, -0.3, 0.4),
            head: joint(0.3, 0.0, 0.0),
            lean: 0.6,
            lift: -0.12,
            knees: 1.0,
            wrist: 1.4,
            view_pos: [-0.15, 0.15, 0.35],
            view_rot: [2.3, 0.0, 0.0],
            ..REST
        },
    ),
    key(
        0.72,
        Ease::Out,
        Beat {
            arm: joint(0.22, 0.0, 0.1),
            elbow: -0.1,
            off: joint(0.45, -0.3, 0.4),
            head: joint(0.25, 0.0, 0.0),
            lean: 0.55,
            lift: -0.11,
            knees: 0.95,
            wrist: 1.4,
            view_pos: [-0.15, 0.14, 0.34],
            view_rot: [2.28, 0.0, 0.0],
            ..REST
        },
    ),
    END_SOFT,
];

/// The air slam. It holds at its dive (0.42) until the body lands; the game then releases it into the impact.
pub static SLAM: [Move; 1] = [Move {
    seconds: 0.7,
    keys: &SLAM_KEYS,
    hit: (0.42, 0.62),
    chain_from: 2.0,
    hold_at: Some(0.42),
}];

// ---- Slide sweep and crouch stab -----------------------------------------------------------------------------------

/// A low sweep from right to left at knee height; the slide's own pose keeps the legs.
const SWEEP_KEYS: [Key; 5] = [
    START,
    key(
        0.25,
        Ease::Out,
        Beat {
            arm: joint(0.9, 0.1, -1.3),
            elbow: 0.3,
            torso: joint(0.0, 0.0, -0.5),
            head: joint(0.0, 0.0, 0.2),
            lean: -0.1,
            wrist: 1.2,
            view_pos: [0.42, 0.15, 0.0],
            view_rot: [0.5, -0.3, -1.1],
            ..REST
        },
    ),
    key(
        0.5,
        Ease::In,
        Beat {
            arm: joint(0.9, 0.0, 1.1),
            elbow: -0.15,
            torso: joint(0.0, 0.0, 0.5),
            head: joint(0.0, 0.0, -0.2),
            lean: 0.05,
            wrist: 1.25,
            view_pos: [-0.25, 0.35, 0.18],
            view_rot: [0.6, 0.2, 1.0],
            ..REST
        },
    ),
    key(
        0.65,
        Ease::Out,
        Beat {
            arm: joint(0.85, 0.0, 1.2),
            elbow: -0.15,
            torso: joint(0.0, 0.0, 0.55),
            head: joint(0.0, 0.0, -0.22),
            lean: 0.05,
            wrist: 1.25,
            view_pos: [-0.3, 0.32, 0.16],
            view_rot: [0.62, 0.25, 1.1],
            ..REST
        },
    ),
    END,
];

pub static SLIDE_SWEEP: [Move; 1] = [Move {
    seconds: 0.42,
    keys: &SWEEP_KEYS,
    hit: (0.25, 0.52),
    chain_from: 2.0,
    hold_at: None,
}];

/// From a crouch: the blade draws back low, then thrusts forward and up.
const STAB_KEYS: [Key; 5] = [
    START,
    key(
        0.3,
        Ease::Out,
        Beat {
            arm: joint(0.3, 0.1, -0.2),
            elbow: 1.2,
            torso: joint(0.0, 0.0, -0.2),
            knees: 0.2,
            wrist: 0.4,
            view_pos: [0.05, -0.12, -0.18],
            view_rot: [0.9, 0.0, -0.2],
            ..REST
        },
    ),
    key(
        0.45,
        Ease::In,
        Beat {
            arm: joint(1.25, 0.0, 0.1),
            elbow: -0.15,
            torso: joint(0.0, 0.0, 0.2),
            lean: 0.15,
            wrist: 1.45,
            view_pos: [-0.1, 0.3, 0.4],
            view_rot: [1.0, 0.15, 0.0],
            ..REST
        },
    ),
    key(
        0.6,
        Ease::Out,
        Beat {
            arm: joint(1.28, 0.0, 0.1),
            elbow: -0.15,
            torso: joint(0.0, 0.0, 0.22),
            lean: 0.16,
            wrist: 1.45,
            view_pos: [-0.1, 0.31, 0.42],
            view_rot: [1.02, 0.15, 0.0],
            ..REST
        },
    ),
    END,
];

pub static CROUCH_STAB: [Move; 1] = [Move {
    seconds: 0.32,
    keys: &STAB_KEYS,
    hit: (0.3, 0.5),
    chain_from: 2.0,
    hold_at: None,
}];

/// The guard: the blade lies flat across the chest with the off hand under it.
const GUARD_KEYS: [Key; 3] = [
    START,
    key(
        0.5,
        Ease::Out,
        Beat {
            arm: joint(1.3, 0.0, 0.6),
            elbow: 0.9,
            off: joint(1.3, 0.0, -0.5),
            torso: joint(0.0, 0.0, 0.1),
            lean: -0.05,
            knees: 0.3,
            grip_roll: 1.5,
            view_pos: [-0.05, 0.55, 0.05],
            view_rot: [0.3, 0.0, 0.95],
            ..REST
        },
    ),
    END_SOFT,
];

/// The draw: the bow arm reaches out, the string arm comes back toward the cheek.
const BOW_DRAW_KEYS: [Key; 4] = [
    START,
    key(
        0.55,
        Ease::Out,
        Beat {
            arm: joint(1.45, 0.0, 0.0),
            elbow: -1.6,
            off: joint(1.2, 0.0, -0.4),
            torso: joint(0.0, 0.0, 0.08),
            lean: -0.03,
            wrist: 0.2,
            view_pos: [0.0, 0.08, -0.1],
            view_rot: [0.12, -0.9, 0.55],
            ..REST
        },
    ),
    key(
        0.75,
        Ease::Out,
        Beat {
            arm: joint(1.55, 0.0, 0.0),
            elbow: -1.6,
            off: joint(1.2, 0.0, -0.4),
            torso: joint(0.0, 0.0, 0.08),
            wrist: 0.2,
            view_pos: [0.0, 0.1, -0.12],
            view_rot: [0.12, -0.9, 0.55],
            ..REST
        },
    ),
    END_SOFT,
];

// ---- Tools ---------------------------------------------------------------------------------------------------------

/// A pick stroke: up over the shoulder, then down onto the point with the body behind it. `side` shifts the arc a
/// little so two strokes alternate.
const fn pick_keys(side: f32) -> [Key; 5] {
    [
        START,
        key(
            0.35,
            Ease::Out,
            Beat {
                arm: joint(2.4, 0.05, -0.1 + side),
                elbow: 0.9,
                torso: joint(0.0, 0.0, -0.2 + side),
                lean: -0.08,
                wrist: -0.2,
                view_pos: [0.02 + 0.1 * side, 0.2, 0.1],
                view_rot: [-0.6, 0.0, -0.1 + side],
                ..REST
            },
        ),
        key(
            0.5,
            Ease::In,
            Beat {
                arm: joint(0.7, 0.0, 0.1 + side),
                elbow: -0.05,
                torso: joint(0.0, 0.0, 0.15 + side),
                lean: 0.22,
                knees: 0.3,
                wrist: 0.3,
                view_pos: [-0.03 + 0.1 * side, -0.12, 0.22],
                view_rot: [0.95, 0.0, 0.1 + side],
                ..REST
            },
        ),
        key(
            0.62,
            Ease::Out,
            Beat {
                arm: joint(0.68, 0.0, 0.1 + side),
                elbow: -0.05,
                torso: joint(0.0, 0.0, 0.15 + side),
                lean: 0.2,
                knees: 0.28,
                wrist: 0.32,
                view_pos: [-0.03 + 0.1 * side, -0.13, 0.21],
                view_rot: [0.98, 0.0, 0.1 + side],
                ..REST
            },
        ),
        END,
    ]
}

const PICK_A: [Key; 5] = pick_keys(0.0);
const PICK_B: [Key; 5] = pick_keys(-0.12);

pub static PICK: [Move; 2] = [
    Move {
        seconds: 0.4,
        keys: &PICK_A,
        hit: (0.35, 0.52),
        chain_from: 0.6,
        hold_at: None,
    },
    Move {
        seconds: 0.4,
        keys: &PICK_B,
        hit: (0.35, 0.52),
        chain_from: 0.6,
        hold_at: None,
    },
];

/// An axe stroke: a diagonal chop from high right to low left, the torso turning through it.
const fn axe_keys(side: f32) -> [Key; 5] {
    [
        START,
        key(
            0.36,
            Ease::Out,
            Beat {
                arm: joint(2.0, 0.4, -0.7 + side),
                elbow: 0.7,
                torso: joint(0.0, 0.0, -0.45 + side),
                head: joint(0.0, 0.0, 0.15),
                wrist: 0.1,
                view_pos: [0.15, 0.2, 0.15],
                view_rot: [-0.4, -0.2, -0.7 + side],
                ..REST
            },
        ),
        key(
            0.5,
            Ease::In,
            Beat {
                arm: joint(0.8, 0.0, 0.5 + side),
                elbow: 0.0,
                torso: joint(0.0, 0.0, 0.35 + side),
                head: joint(0.0, 0.0, -0.1),
                lean: 0.18,
                knees: 0.3,
                wrist: 0.4,
                view_pos: [-0.2, -0.1, 0.22],
                view_rot: [0.9, 0.2, 0.6 + side],
                ..REST
            },
        ),
        key(
            0.62,
            Ease::Out,
            Beat {
                arm: joint(0.76, 0.0, 0.55 + side),
                elbow: 0.0,
                torso: joint(0.0, 0.0, 0.38 + side),
                head: joint(0.0, 0.0, -0.1),
                lean: 0.17,
                knees: 0.28,
                wrist: 0.42,
                view_pos: [-0.22, -0.11, 0.21],
                view_rot: [0.93, 0.21, 0.63 + side],
                ..REST
            },
        ),
        END,
    ]
}

const AXE_A: [Key; 5] = axe_keys(0.0);
const AXE_B: [Key; 5] = axe_keys(0.15);

pub static AXE: [Move; 2] = [
    Move {
        seconds: 0.42,
        keys: &AXE_A,
        hit: (0.36, 0.52),
        chain_from: 0.6,
        hold_at: None,
    },
    Move {
        seconds: 0.42,
        keys: &AXE_B,
        hit: (0.36, 0.52),
        chain_from: 0.6,
        hold_at: None,
    },
];

/// A shovel stroke: a short push down into the ground, then a scoop that lifts and tosses to the left.
const fn shovel_keys(side: f32) -> [Key; 5] {
    [
        START,
        key(
            0.3,
            Ease::Out,
            Beat {
                arm: joint(0.4, 0.0, side),
                elbow: 0.2,
                lean: 0.25,
                knees: 0.4,
                wrist: 0.9,
                view_pos: [0.0, -0.18, 0.18],
                view_rot: [1.1, 0.0, side],
                ..REST
            },
        ),
        key(
            0.5,
            Ease::In,
            Beat {
                arm: joint(0.25, 0.0, 0.1 + side),
                elbow: 0.0,
                lean: 0.3,
                knees: 0.45,
                wrist: 1.2,
                view_pos: [0.0, -0.25, 0.24],
                view_rot: [1.3, 0.0, side],
                ..REST
            },
        ),
        key(
            0.75,
            Ease::Out,
            Beat {
                arm: joint(1.6, 0.0, 0.5 + side),
                elbow: 0.4,
                torso: joint(0.0, 0.0, 0.3),
                lean: -0.05,
                wrist: 0.5,
                view_pos: [-0.15, 0.15, 0.1],
                view_rot: [0.2, 0.2, 0.6 + side],
                ..REST
            },
        ),
        END_SOFT,
    ]
}

const SHOVEL_A: [Key; 5] = shovel_keys(0.0);
const SHOVEL_B: [Key; 5] = shovel_keys(-0.1);

pub static SHOVEL: [Move; 2] = [
    Move {
        seconds: 0.4,
        keys: &SHOVEL_A,
        hit: (0.3, 0.5),
        chain_from: 0.7,
        hold_at: None,
    },
    Move {
        seconds: 0.4,
        keys: &SHOVEL_B,
        hit: (0.3, 0.5),
        chain_from: 0.7,
        hold_at: None,
    },
];

/// An empty-hand jab: the fist drives straight out with the shoulder behind it. The second turns into a hook.
const fn jab_keys(hook: f32) -> [Key; 5] {
    [
        START,
        key(
            0.25,
            Ease::Out,
            Beat {
                arm: joint(0.9, 0.1, -0.2 - hook),
                elbow: 1.3,
                torso: joint(0.0, 0.0, -0.2 - hook),
                knees: 0.15,
                view_pos: [0.06 + 0.1 * hook, -0.06, -0.1],
                view_rot: [0.3, 0.0, -hook],
                ..REST
            },
        ),
        key(
            0.42,
            Ease::In,
            Beat {
                arm: joint(1.55, 0.0, 0.15 + hook),
                elbow: -0.15,
                torso: joint(0.0, 0.0, 0.3 + hook),
                lean: 0.1,
                knees: 0.2,
                view_pos: [-0.1 - 0.15 * hook, 0.04, 0.25],
                view_rot: [0.15, 0.1 + hook, hook],
                ..REST
            },
        ),
        key(
            0.55,
            Ease::Out,
            Beat {
                arm: joint(1.5, 0.0, 0.18 + hook),
                elbow: -0.15,
                torso: joint(0.0, 0.0, 0.32 + hook),
                lean: 0.1,
                knees: 0.2,
                view_pos: [-0.1 - 0.15 * hook, 0.04, 0.24],
                view_rot: [0.15, 0.1 + hook, hook],
                ..REST
            },
        ),
        END,
    ]
}

const JAB_A: [Key; 5] = jab_keys(0.0);
const JAB_B: [Key; 5] = jab_keys(0.35);

pub static JAB: [Move; 2] = [
    Move {
        seconds: 0.3,
        keys: &JAB_A,
        hit: (0.25, 0.45),
        chain_from: 0.55,
        hold_at: None,
    },
    Move {
        seconds: 0.32,
        keys: &JAB_B,
        hit: (0.25, 0.45),
        chain_from: 0.55,
        hold_at: None,
    },
];

// ---- Spear jab -----------------------------------------------------------------------------------------------------

/// The spear's jab: the hand draws back along the shaft, then the whole spear drives straight out, tip first, and
/// comes back. On a figure the arm swings up level and the elbow straightens; in first person the spear slides
/// forward along its own length (`view_pos` z) with the tip held on the crosshair, so the reach reads.
const SPEAR_KEYS: [Key; 5] = [
    START,
    key(
        0.3,
        Ease::Out,
        Beat {
            arm: joint(0.85, 0.0, 0.15),
            elbow: 1.0,
            off: joint(0.4, 0.2, 0.0),
            torso: joint(0.0, 0.0, -0.18),
            lean: -0.05,
            knees: 0.25,
            wrist: 1.0,
            view_pos: [0.02, -0.04, -0.3],
            view_rot: [0.12, 0.0, 0.0],
            ..REST
        },
    ),
    key(
        0.48,
        Ease::In,
        Beat {
            arm: joint(1.4, 0.0, 0.05),
            elbow: -0.2,
            off: joint(0.55, 0.15, 0.0),
            torso: joint(0.0, 0.0, 0.2),
            lean: 0.18,
            knees: 0.3,
            wrist: 1.4,
            view_pos: [-0.02, 0.05, 0.7],
            view_rot: [-0.02, 0.0, 0.0],
            ..REST
        },
    ),
    key(
        0.62,
        Ease::Out,
        Beat {
            arm: joint(1.42, 0.0, 0.05),
            elbow: -0.2,
            off: joint(0.55, 0.15, 0.0),
            torso: joint(0.0, 0.0, 0.22),
            lean: 0.2,
            knees: 0.3,
            wrist: 1.42,
            view_pos: [-0.02, 0.05, 0.74],
            view_rot: [-0.02, 0.0, 0.0],
            ..REST
        },
    ),
    END,
];

/// One jab, then another a press later: a spear does not combo, but it stays quick.
pub static SPEAR_JAB: [Move; 1] = [Move {
    seconds: 0.42,
    keys: &SPEAR_KEYS,
    hit: (0.4, 0.62),
    chain_from: 0.7,
    hold_at: None,
}];

#[cfg(test)]
mod tests {
    use super::*;

    /// The app tells "is this set playing" by address. A `const` array gets a fresh copy per use (release builds
    /// differ), so the sets must be statics: two views of one set share an address.
    #[test]
    fn a_set_has_one_address() {
        for (name, set) in all() {
            let (a, b): (&[Move], &[Move]) = (set, set);
            assert!(std::ptr::eq(a.as_ptr(), b.as_ptr()), "{name}");
        }
        assert!(std::ptr::eq(SLAM.as_ptr(), (&SLAM[..]).as_ptr()));
        assert!(std::ptr::eq(GUARD.as_ptr(), (&GUARD[..]).as_ptr()));
    }

    fn all() -> Vec<(&'static str, &'static [Move])> {
        vec![
            ("combo", &SWORD_COMBO),
            ("slam", &SLAM),
            ("sweep", &SLIDE_SWEEP),
            ("stab", &CROUCH_STAB),
            ("guard", &GUARD),
            ("bow", &BOW_DRAW),
            ("pick", &PICK),
            ("axe", &AXE),
            ("shovel", &SHOVEL),
            ("jab", &JAB),
            ("spear", &SPEAR_JAB),
        ]
    }

    #[test]
    fn every_move_starts_and_ends_at_rest_with_ordered_keys() {
        for (name, set) in all() {
            for (i, m) in set.iter().enumerate() {
                assert_eq!(m.keys.first().unwrap().at, 0.0, "{name} {i}");
                assert_eq!(m.keys.last().unwrap().at, 1.0, "{name} {i}");
                assert_eq!(m.sample(0.0), REST, "{name} {i} starts at rest");
                assert_eq!(m.sample(1.0), REST, "{name} {i} ends at rest");
                assert!(
                    m.keys.windows(2).all(|w| w[0].at < w[1].at),
                    "{name} {i} keys in order"
                );
                assert!(m.seconds >= 0.2 && m.seconds <= 1.0, "{name} {i} length");
            }
        }
    }

    #[test]
    fn combo_strikes_fit_the_input_cap() {
        // A chained press starts the next hit no sooner than the cap, and the hit lands inside the move.
        for m in SWORD_COMBO {
            assert!(m.chain_from * m.seconds >= INPUT_CAP * 0.75);
            assert!(m.hit.0 < m.hit.1 && m.hit.1 <= 1.0);
        }
        assert!(COMBO_LINK > INPUT_CAP);
    }

    #[test]
    fn combo_alternates_sides() {
        // The slash ends to the left, the backhand to the right, and the overhead comes down in front.
        let end = |m: &Move| m.sample(m.hit.1).arm.twist;
        assert!(end(&SWORD_COMBO[0]) > 0.5);
        assert!(end(&SWORD_COMBO[1]) < -0.5);
        assert!(SWORD_COMBO[2].sample(0.36).arm.swing > 2.5);
        assert!(SWORD_COMBO[2].sample(0.56).arm.swing < 1.0);
    }

    #[test]
    fn stances_pick_their_moves() {
        assert_eq!(stance(true, false, false, 0.0), Stance::Ground);
        assert_eq!(stance(false, false, false, 1.0), Stance::Ground);
        assert_eq!(stance(false, false, false, 3.0), Stance::Air);
        assert_eq!(stance(true, true, true, 0.0), Stance::Slide);
        assert_eq!(stance(true, false, true, 0.0), Stance::Crouch);
        assert_eq!(moves(Class::Sword, Stance::Air).len(), 1);
        assert!(moves(Class::Sword, Stance::Air)[0].hold_at.is_some());
        assert_eq!(moves(Class::Pick, Stance::Air), &PICK);
        for n in [
            "combo", "slam", "sweep", "stab", "guard", "pick", "axe", "shovel", "jab",
        ] {
            let (set, item) = named(n).expect(n);
            assert!(!set.is_empty());
            assert!(
                crate::gameplay::creative::stack_for(&format!("orvale:{item}"), 1).is_some(),
                "{item}"
            );
        }
    }
}
