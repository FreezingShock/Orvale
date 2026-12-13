//! The hostiles' models and poses: the zombie, the skeleton, and the arrow. Fine voxels on the engine's two-legged
//! joint layout, colours from a flat palette with a grid-snapped speckle, shade blue-purple, never black.
//!
//! Model space as in `look`: +y up, +z forward (the face), +x the creature's left, one unit a tenth of a block, feet on
//! y = 0. A cell at p fills p to p + 1, so a part from -3 to 2 inclusive is centred on 0.
//!
//! The zombie is a Delver lost to the deep: a faded blue tunic over moss-grey skin, torn trousers, ember eyes. The
//! skeleton is bone-cream with pale teal sockets, and carries a bow in its left hand, strung across the arm so that
//! raising the arm forward holds the bow upright.

use super::look::{fall, Gait};
use terrane_core::anim::{
    Cell, Joint, Part, Pose, Rig, ARM_L, ARM_R, HEAD, HIPS, JOINTS, LEG_L, LEG_R, TORSO,
};

fn push(cells: &mut Vec<Cell>, x: i16, y: i16, z: i16, rgb: [u8; 3]) {
    cells.push(Cell { p: [x, y, z], rgb });
}

/// A small hash of a voxel position and a salt (same as `look`'s speckle, kept local).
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

/// Fills the box from `lo` to `hi` (inclusive) with `paint(x, y, z)`; None leaves a hole.
fn fill(
    cells: &mut Vec<Cell>,
    lo: [i16; 3],
    hi: [i16; 3],
    mut paint: impl FnMut(i16, i16, i16) -> Option<[u8; 3]>,
) {
    for x in lo[0]..=hi[0] {
        for y in lo[1]..=hi[1] {
            for z in lo[2]..=hi[2] {
                if let Some(rgb) = paint(x, y, z) {
                    push(cells, x, y, z, rgb);
                }
            }
        }
    }
}

// ---- Zombie ----

const MOSS: [u8; 3] = [0x86, 0x9E, 0x76];
const MOSS_LIGHT: [u8; 3] = [0x9C, 0xB2, 0x86];
const MOSS_SHADE: [u8; 3] = [0x5E, 0x6E, 0x6A];
const TUNIC: [u8; 3] = [0x56, 0x64, 0x8C];
const TUNIC_DARK: [u8; 3] = [0x45, 0x4E, 0x74];
const TUNIC_WORN: [u8; 3] = [0x6E, 0x7A, 0x9C];
const BELT: [u8; 3] = [0x74, 0x54, 0x40];
const BUCKLE: [u8; 3] = [0xC8, 0xA0, 0x5A];
const TROUSER: [u8; 3] = [0x6C, 0x58, 0x4C];
const TROUSER_DARK: [u8; 3] = [0x58, 0x48, 0x44];
const TROUSER_SHADE: [u8; 3] = [0x4C, 0x40, 0x46];
const BOOT: [u8; 3] = [0x4C, 0x42, 0x56];
const HAIR: [u8; 3] = [0x4E, 0x46, 0x50];
const MOUTH: [u8; 3] = [0x48, 0x3C, 0x50];
/// The ember eyes glow (drawn unshaded).
pub const EMBER_EYE: [u8; 3] = [0xF4, 0xA0, 0x4C];

fn moss(x: i16, y: i16, z: i16) -> [u8; 3] {
    match speck(x, y, z, 0x2011) % 7 {
        0 => MOSS_LIGHT,
        1 => MOSS_SHADE,
        _ => MOSS,
    }
}

/// A zombie, 1.9 blocks tall.
pub fn zombie() -> Rig {
    // Legs: torn trousers (skin shows through the right shin), boots.
    // The right leg is a shade darker, so the two read apart.
    let leg = |x0: i16, torn: bool| {
        let mut c = Vec::new();
        fill(&mut c, [x0, 0, -1], [x0 + 1, 6, 0], |x, y, z| {
            let (main, dark) = if torn {
                (TROUSER_DARK, TROUSER_SHADE)
            } else {
                (TROUSER, TROUSER_DARK)
            };
            Some(match y {
                0 => BOOT,
                1 if z == 0 => BOOT,
                2 | 3 if torn && (x + z) % 2 == 0 => moss(x, y, z),
                _ if speck(x, y, z, 0x7A) % 5 == 0 => dark,
                _ => main,
            })
        });
        c
    };
    // Torso: the tunic, a belt, a rip on the left side showing skin, and a ragged hem.
    let mut torso = Vec::new();
    fill(&mut torso, [-3, 7, -2], [2, 13, 1], |x, y, z| {
        let edge = x == -3 || x == 2 || z == -2 || z == 1;
        if y == 7 && edge && speck(x, y, z, 0x41) % 3 == 0 {
            return None; // ragged hem
        }
        Some(if y == 8 {
            if z == 1 && (x == 0 || x == -1) {
                BUCKLE
            } else {
                BELT
            }
        } else if x == 2 && (10..=11).contains(&y) && z >= -1 {
            moss(x, y, z) // the rip
        } else if y == 13 && (x == -1 || x == 0) && z == 1 {
            moss(x, y, z) // the neck opening
        } else {
            match speck(x, y, z, 0x99) % 8 {
                0 => TUNIC_WORN,
                1 | 2 => TUNIC_DARK,
                _ => TUNIC,
            }
        })
    });
    // Head: moss-grey skin, matted hair on top and the back, a slack mouth, ember eyes.
    let mut head = Vec::new();
    fill(&mut head, [-3, 14, -3], [2, 18, 2], |x, y, z| {
        let front = z == 2;
        Some(
            if y == 18 || (z == -3 && y >= 15) || ((x == -3 || x == 2) && y >= 17) {
                HAIR
            } else if front && y == 16 && (x == -2 || x == 1) {
                EMBER_EYE
            } else if front && y == 16 && (x == -1 || x == 0) {
                MOSS_SHADE // brow over the nose
            } else if front && y == 14 && (-2..=1).contains(&x) {
                MOUTH
            } else {
                moss(x, y, z)
            },
        )
    });
    // Arms: tunic sleeves, ripped short on the right, skin below.
    let arm = |x0: i16, short: bool| {
        let mut c = Vec::new();
        fill(&mut c, [x0, 6, -1], [x0 + 1, 13, 0], |x, y, z| {
            let sleeve_to = if short { 12 } else { 10 };
            Some(if y >= sleeve_to {
                if speck(x, y, z, 0x31) % 4 == 0 {
                    TUNIC_DARK
                } else {
                    TUNIC
                }
            } else {
                moss(x, y, z)
            })
        });
        c
    };
    let parts = vec![
        Part {
            joint: TORSO,
            cells: torso,
        },
        Part {
            joint: HEAD,
            cells: head,
        },
        Part {
            joint: ARM_L,
            cells: arm(3, false),
        },
        Part {
            joint: ARM_R,
            cells: arm(-5, true),
        },
        Part {
            joint: LEG_L,
            cells: leg(0, false),
        },
        Part {
            joint: LEG_R,
            cells: leg(-2, true),
        },
    ];
    Rig {
        parts,
        pivots: humanoid_pivots(),
        scale: 0.1,
    }
}

fn humanoid_pivots() -> [[f32; 3]; JOINTS] {
    let mut p = [[0.0f32, 7.0, 0.0]; JOINTS];
    p[HIPS] = [0.0, 7.0, 0.0];
    p[TORSO] = [0.0, 7.0, 0.0];
    p[HEAD] = [0.0, 14.0, 0.0];
    p[ARM_L] = [4.0, 13.0, 0.0];
    p[ARM_R] = [-4.0, 13.0, 0.0];
    p[LEG_L] = [1.0, 7.0, 0.0];
    p[LEG_R] = [-1.0, 7.0, 0.0];
    p
}

// ---- Skeleton ----

const BONE: [u8; 3] = [0xE8, 0xE0, 0xCE];
const BONE_LIGHT: [u8; 3] = [0xF6, 0xF0, 0xE2];
const BONE_SHADE: [u8; 3] = [0xC4, 0xBA, 0xB4];
const GAP: [u8; 3] = [0x5E, 0x56, 0x72];
/// The skeleton's bow is the same item the player holds: its colours come from the bow table.
const BOW: [u8; 3] = crate::bow::OAK_BOW.look.wood;
const BOW_DARK: [u8; 3] = crate::bow::OAK_BOW.look.wood_dark;
const STRING: [u8; 3] = [0xD8, 0xD2, 0xC4];
/// The sockets glow pale teal (drawn unshaded).
pub const SOCKET_GLOW: [u8; 3] = [0x9E, 0xE6, 0xDE];

fn bone(x: i16, y: i16, z: i16) -> [u8; 3] {
    match speck(x, y, z, 0x0B0E) % 6 {
        0 => BONE_LIGHT,
        1 => BONE_SHADE,
        _ => BONE,
    }
}

/// A skeleton's bow string and nocked arrow, in its rig's cells (drawn with the left arm's joint): the string runs
/// from the tips (row 6, z = +-5) to the nock, which comes back toward the shoulder (+y) as `pull` goes 0 to 1, as the
/// player's does through the same stages. With `nocked` an arrow lies from the nock forward past the bow, its head
/// at the belly. The rig itself has no string, so the draw is always this one.
pub fn skeleton_string(pull: f32, nocked: bool) -> Vec<crate::item_look::Piece> {
    let pull = pull.clamp(0.0, 1.0);
    let nock = 6.0 + 4.5 * pull;
    let cell = |at: [f32; 3], rgb: [u8; 3], w: f32| crate::item_look::Piece {
        min: [at[0] + 0.5 - w, at[1], at[2] + 0.5 - w],
        max: [at[0] + 0.5 + w, at[1] + 1.0, at[2] + 0.5 + w],
        rgb,
        glow: false,
    };
    let mut out = Vec::new();
    for side in [-1.0_f32, 1.0] {
        for i in 0..=8 {
            let t = i as f32 / 8.0;
            let z = side * 4.5 * (1.0 - t);
            let y = 6.0 + (nock - 6.0) * t;
            out.push(cell([4.0, y.floor(), z.floor()], STRING, 0.3));
        }
    }
    if nocked {
        // Shaft from the nock down past the belly (y = 3), the head one cell beyond, fletching at the nock.
        let mut y = nock;
        while y > 2.0 {
            out.push(cell(
                [4.0, y.floor(), 0.0],
                crate::bow::OAK_BOW.look.wood,
                0.3,
            ));
            y -= 1.0;
        }
        out.push(cell([4.0, 1.0, 0.0], crate::bow::FLINT_ARROW.head, 0.3));
        out.push(cell(
            [4.0, nock.floor() - 1.0, 0.0],
            [0xD8, 0x5E, 0x50],
            0.4,
        ));
    }
    out
}

/// A skeleton, about 1.95 blocks tall, with its bow.
pub fn skeleton() -> Rig {
    // Legs: one voxel thin, with a knee knob and a foot.
    let leg = |x0: i16| {
        let mut c = Vec::new();
        fill(&mut c, [x0, 0, -1], [x0, 6, 0], |x, y, z| {
            (z == 0 || y == 0 || y == 3).then(|| bone(x, y, z))
        });
        push(&mut c, x0, 0, 1, BONE_SHADE); // toes
        c
    };
    // Torso: pelvis, a spine, and ribs with dark gaps between them, shoulders on top.
    let mut torso = Vec::new();
    fill(&mut torso, [-3, 7, -1], [2, 14, 1], |x, y, z| {
        let spine = (x == -1 || x == 0) && z == -1;
        let pelvis = y == 7 && z >= 0;
        let ribs = (9..=13).contains(&y) && y % 2 == 1 && z >= 0;
        let shoulders = y == 14;
        if spine || pelvis || ribs || shoulders {
            Some(bone(x, y, z))
        } else if (9..=13).contains(&y) && z == 0 && (x == -1 || x == 0) {
            Some(GAP)
        } else {
            None
        }
    });
    // Skull: 6 wide, deep sockets that glow, a nose hole, a row of teeth.
    let mut head = Vec::new();
    fill(&mut head, [-3, 15, -3], [2, 19, 2], |x, y, z| {
        let front = z == 2;
        Some(if front && y == 17 && (x == -2 || x == 1) {
            SOCKET_GLOW
        } else if front && y == 17 && (x == -3 || x == 2) {
            BONE_SHADE
        } else if front && y == 16 && (x == -1 || x == 0) {
            GAP
        } else if front && y == 15 && x % 2 == 0 {
            GAP
        } else {
            bone(x, y, z)
        })
    });
    // Arms: thin bones, a hand. The bow hangs from the left hand along z (front to back), bellied away from the arm
    // (local -y), with its string on the arm's side.
    let arm = |x0: i16| {
        let mut c = Vec::new();
        fill(&mut c, [x0, 7, 0], [x0, 13, 0], |x, y, z| {
            Some(bone(x, y, z))
        });
        push(&mut c, x0, 6, 0, BONE_SHADE); // hand
        c
    };
    let mut left = arm(4);
    for z in -5i16..=5 {
        let belly = match z.abs() {
            0 | 1 => 2,
            2 | 3 => 1,
            _ => 0,
        };
        let y = 6 - belly;
        push(
            &mut left,
            4,
            y,
            z,
            if z.abs() == 5 { BOW_DARK } else { BOW },
        );
    }
    let parts = vec![
        Part {
            joint: TORSO,
            cells: torso,
        },
        Part {
            joint: HEAD,
            cells: head,
        },
        Part {
            joint: ARM_L,
            cells: left,
        },
        Part {
            joint: ARM_R,
            cells: arm(-5),
        },
        Part {
            joint: LEG_L,
            cells: leg(1),
        },
        Part {
            joint: LEG_R,
            cells: leg(-2),
        },
    ];
    let mut pivots = humanoid_pivots();
    pivots[HEAD] = [0.0, 15.0, 0.0];
    pivots[ARM_L] = [4.5, 13.5, 0.5];
    pivots[ARM_R] = [-4.5, 13.5, 0.5];
    pivots[LEG_L] = [1.5, 7.0, 0.0];
    pivots[LEG_R] = [-1.5, 7.0, 0.0];
    Rig {
        parts,
        pivots,
        scale: 0.1,
    }
}

// ---- Arrow ----

const SHAFT: [u8; 3] = [0xA0, 0x80, 0x5C];
const TIP: [u8; 3] = [0x9A, 0x96, 0xA8];
const FLETCH: [u8; 3] = [0xD8, 0x5E, 0x50];
const FLETCH_LIGHT: [u8; 3] = [0xEE, 0xE2, 0xCC];

/// An arrow, 0.9 blocks long, pointing along +z, centred on the origin.
pub fn arrow() -> Rig {
    let mut c = Vec::new();
    for z in -4i16..=3 {
        push(&mut c, 0, 0, z, SHAFT);
    }
    push(&mut c, 0, 0, 4, TIP);
    for (x, y) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        push(&mut c, x, y, 3, TIP);
    }
    for (x, y) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        push(&mut c, x, y, -4, FLETCH);
        push(&mut c, x, y, -3, FLETCH_LIGHT);
    }
    Rig {
        parts: vec![Part {
            joint: HIPS,
            cells: c,
        }],
        pivots: [[0.0; 3]; JOINTS],
        scale: 0.1,
    }
}

/// The pose that points an arrow along unit `dir`: its facing and its pitch (the pose's lean).
pub fn arrow_pose(dir: [f32; 3]) -> Pose {
    let flat = (dir[0] * dir[0] + dir[2] * dir[2]).sqrt();
    Pose {
        facing: dir[2].atan2(dir[0]),
        // A positive lean tips the front (+z) down.
        lean: -dir[1].atan2(flat),
        ..Pose::default()
    }
}

/// A zombie's pose: arms out in front, a shambling stride, the arms thrown up and down in a swing, and a fall
/// backward when it dies.
pub fn zombie_pose(facing: f32, g: &Gait) -> Pose {
    let mut p = Pose {
        facing,
        ..Pose::default()
    };
    let stride = (g.speed / g.walk.max(0.1)).clamp(0.0, 2.2);
    let amp = 0.5 * stride.min(1.4);
    let s = g.phase.sin() * amp;
    let mut j = [Joint::default(); JOINTS];
    // A shamble: the right leg drags (shorter, lower stride, a heavy footfall), the body leans into the hunt.
    j[LEG_L].swing = s;
    j[LEG_R].swing = -s * 0.7;
    j[LEG_R].raise = -0.2 * stride.min(1.0);
    let hunt_lean = if g.alert { 0.1 * stride.min(1.0) } else { 0.0 };
    // Arms reach forward, a little apart, swaying out of step.
    let reach = if g.alert { 1.45 } else { 1.2 };
    let sway = (g.time * 2.3).sin() * 0.06 + s * 0.15;
    j[ARM_L].swing = reach + sway;
    j[ARM_R].swing = reach - sway;
    let mut slam = 0.0f32;
    j[ARM_L].spread = -0.12;
    j[ARM_R].spread = -0.12;
    if g.strike > 0.0 {
        // Up over the head, then down onto the target.
        let up = if g.strike < 0.6 {
            g.strike / 0.6
        } else {
            1.0 - (g.strike - 0.6) / 0.4 * 1.6
        };
        j[ARM_L].swing = reach + up * 0.9;
        j[ARM_R].swing = reach + up * 0.9;
        j[TORSO].swing = -0.12 * up;
        // The blow throws the whole body forward as the arms come down.
        slam = ((g.strike - 0.6) / 0.4).clamp(0.0, 1.0);
    }
    // The head lolls to one side and bobs.
    j[HEAD].spread = 0.0;
    j[HEAD].twist = (g.time * 0.9).sin() * 0.15;
    j[HEAD].swing = -0.1 + (g.phase * 2.0).sin() * 0.04 * stride.min(1.0);
    p.joints = j;
    p.bank = 0.06;
    p.lift = (g.phase * 2.0).sin().abs() * 0.03 * stride.min(1.0);
    let down = fall(g.dying);
    // Dying: it falls straight back, the arms flung up and out.
    p.lean = hunt_lean + slam * 0.3 - down * std::f32::consts::FRAC_PI_2;
    for a in [ARM_L, ARM_R] {
        p.joints[a].swing += down * 1.1;
        p.joints[a].spread -= down * 0.5;
    }
    p
}

/// A skeleton's pose: loose arms when it wanders; with a target, the bow arm held out and the string arm pulled back
/// as it draws.
pub fn skeleton_pose(facing: f32, g: &Gait) -> Pose {
    let mut p = Pose {
        facing,
        ..Pose::default()
    };
    let stride = (g.speed / g.walk.max(0.1)).clamp(0.0, 2.0);
    let amp = 0.55 * stride.min(1.2);
    let s = g.phase.sin() * amp;
    let mut j = [Joint::default(); JOINTS];
    j[LEG_L].swing = s;
    j[LEG_R].swing = -s;
    if g.alert {
        // Bow arm straight out; the string arm comes up with it and pulls back as the bow is drawn.
        j[ARM_L].swing = 1.55;
        j[ARM_L].spread = -0.25;
        j[ARM_R].swing = 1.35 + 0.15 * g.draw;
        j[ARM_R].spread = -0.55 - 0.35 * g.draw;
        j[TORSO].twist = 0.25;
        j[HEAD].twist = -0.25;
        // The release: the bow arm kicks up, the string hand snaps back and the shoulders rock.
        j[ARM_L].swing += 0.3 * g.shot;
        j[ARM_R].swing -= 0.6 * g.shot;
        j[ARM_R].spread -= 0.4 * g.shot;
        p.lean = -0.08 * g.shot;
    } else {
        j[ARM_L].swing = -s * 0.8;
        j[ARM_R].swing = s * 0.8;
        j[HEAD].twist = (g.time * 0.6).sin() * 0.2;
    }
    j[HEAD].swing = (g.time * 1.3).sin() * 0.03;
    p.joints = j;
    p.lift = (g.phase * 2.0).sin().abs() * 0.02 * stride.min(1.0);
    // It falls apart into a heap: down onto its side, the skull lolling off, the limbs loose.
    let down = fall(g.dying);
    p.bank = down * std::f32::consts::FRAC_PI_2;
    p.joints[HEAD].twist += down * 0.7;
    p.joints[HEAD].spread += down * 0.3;
    p.joints[ARM_L].spread -= down * 0.6;
    p.joints[ARM_R].spread -= down * 0.4;
    p.joints[LEG_L].swing += down * 0.4;
    p.joints[LEG_R].swing -= down * 0.3;
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    fn joints(r: &Rig) -> Vec<usize> {
        r.parts.iter().map(|p| p.joint).collect()
    }

    #[test]
    fn hostiles_have_every_limb_and_the_right_height() {
        for (r, lo, hi) in [(zombie(), 1.85, 1.95), (skeleton(), 1.9, 2.0)] {
            for j in [TORSO, HEAD, ARM_L, ARM_R, LEG_L, LEG_R] {
                assert!(joints(&r).contains(&j), "missing joint {j}");
            }
            let h = r.height();
            assert!((lo..=hi).contains(&h), "height {h}");
            for c in r.parts.iter().flat_map(|p| &p.cells) {
                assert!(
                    c.rgb.iter().map(|&v| v as u32).sum::<u32>() > 90,
                    "{:?}",
                    c.rgb
                );
            }
        }
    }

    #[test]
    fn faces_look_forward() {
        // The eyes sit on the front face (+z) of the head.
        let z = zombie();
        let head = z.parts.iter().find(|p| p.joint == HEAD).unwrap();
        let eyes: Vec<_> = head.cells.iter().filter(|c| c.rgb == EMBER_EYE).collect();
        assert_eq!(eyes.len(), 2);
        let front = head.cells.iter().map(|c| c.p[2]).max().unwrap();
        assert!(eyes.iter().all(|c| c.p[2] == front));
    }

    #[test]
    fn an_arrow_pose_points_along_its_flight() {
        let p = arrow_pose([0.0, 0.0, 1.0]);
        assert!((p.facing - std::f32::consts::FRAC_PI_2).abs() < 1e-5);
        assert!(p.lean.abs() < 1e-5);
        // Rising: the front tips up (negative lean).
        let up = arrow_pose([0.7, 0.7, 0.0]);
        assert!(up.lean < -0.7);
    }

    #[test]
    fn a_drawing_skeleton_raises_its_bow_arm() {
        let g = Gait {
            walk: 1.0,
            alert: true,
            draw: 1.0,
            ..Gait::default()
        };
        let p = skeleton_pose(0.0, &g);
        assert!(p.joints[ARM_L].swing > 1.4);
        let z = zombie_pose(
            0.0,
            &Gait {
                walk: 1.0,
                strike: 0.6,
                ..Gait::default()
            },
        );
        assert!(z.joints[ARM_L].swing > 2.0);
    }
}
