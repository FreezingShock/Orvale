//! Companion models: twelve small critters in the Orvale item style, built from fine voxels on the talisman forge's
//! grid (`talisman_forge::Build`, 1/16 of a block a voxel) with its four-tone shading, so a companion sits beside the
//! talismans and the equipment as one set.
//!
//! Every critter faces the front (+z) with its body behind it, so the item view's three-quarter turn shows its face
//! and one side. Faces are painted onto the frontmost voxel of the head (`front`), so eyes and noses always sit on the
//! surface whatever the head's curve. Shade is blue-purple, never black. Glow voxels (the fox's tail tip, the owl's
//! eyes, the mole's lamp, the drake's eyes) are drawn unlit and the icon baker spills their colour into a halo.

use crate::gameplay::companion::{self, Critter};
use crate::item_look::{Form, Look, Piece};
use crate::talisman_forge::{
    hash, ramp_of, Build, Fill, Ramp, BONE, EMBER_GLOW, FLAME_GLOW, GOLD, LEAF, RED,
};
use crate::theme::Rgb;

/// Eyes and the darkest marks: deep blue-purple, never black.
const EYE: Rgb = [0x2A, 0x24, 0x48];
/// A bright point in an eye.
const GLINT: Rgb = [0xF4, 0xF0, 0xFF];
const NOSE_PINK: Rgb = [0xE0, 0x7A, 0x8A];
const BEAK: Rgb = [0xF0, 0xA8, 0x3C];

fn r(c: Rgb) -> Fill {
    Fill::Ramp(ramp_of(c))
}

/// Fills a box between two corners in any order (a mirrored corner can come out lower than its partner).
fn cube(b: &mut Build, a: [i32; 3], c: [i32; 3], f: Fill) {
    b.cube(
        [a[0].min(c[0]), a[1].min(c[1]), a[2].min(c[2])],
        [a[0].max(c[0]), a[1].max(c[1]), a[2].max(c[2])],
        f,
    );
}

/// Paints the frontmost voxel at column `(x, y)`, if any.
fn front(b: &mut Build, x: i32, y: i32, f: Fill) {
    if let Some(z) = (-12..=12).rev().find(|&z| b.has([x, y, z])) {
        b.put([x, y, z], f);
    }
}

/// Puts a voxel one step in front of the frontmost one at `(x, y)` (a nose, a beak).
fn ahead(b: &mut Build, x: i32, y: i32, f: Fill) {
    if let Some(z) = (-12..=12).rev().find(|&z| b.has([x, y, z])) {
        b.put([x, y, z + 1], f);
    }
}

/// Paints the topmost voxel at column `(x, z)`, if any.
fn top(b: &mut Build, x: i32, z: i32, f: Fill) {
    if let Some(y) = (-12..=12).rev().find(|&y| b.has([x, y, z])) {
        b.put([x, y, z], f);
    }
}

/// Paints the outermost voxel on the right side (+x) at `(y, z)`, and its mirror on the left.
fn sides(b: &mut Build, y: i32, z: i32, f: Fill) {
    if let Some(x) = (0..=12).rev().find(|&x| b.has([x, y, z])) {
        b.put([x, y, z], f);
    }
    if let Some(x) = (-12..=0).find(|&x| b.has([x, y, z])) {
        b.put([x, y, z], f);
    }
}

/// Two eyes at `±dx`, row `y`, painted on the face.
fn eyes(b: &mut Build, dx: i32, y: i32, f: Fill) {
    for x in [-dx, dx] {
        front(b, x, y, f);
    }
}

/// Two tall eyes (rows `y` and `y + 1`), which read at icon size on a big head.
fn tall_eyes(b: &mut Build, dx: i32, y: i32, f: Fill) {
    eyes(b, dx, y, f);
    eyes(b, dx, y + 1, f);
}

/// The Hearth Cat: a ginger tabby sitting up, cream chest and paws, a striped brow and a tail curled round its side.
pub fn cat() -> Vec<Piece> {
    let mut b = Build::default();
    let ginger = r([0xF0, 0x9A, 0x4C]);
    let stripe = r([0xB8, 0x5E, 0x2E]);
    let cream = r([0xF6, 0xE6, 0xC8]);
    b.blob([0.0, -1.5, -1.0], [3.2, 3.8, 3.4], ginger);
    b.blob([0.0, -1.5, 1.4], [2.0, 2.8, 1.4], cream);
    b.blob([0.0, 4.2, 0.6], [4.0, 3.2, 3.2], ginger);
    // Ears, with pink inside.
    for s in [-1, 1] {
        cube(&mut b, [2 * s, 7, -1], [3 * s, 7, 1], ginger);
        b.put([2 * s, 8, 0], ginger);
        b.put([3 * s, 8, -1], ginger);
        b.put([2 * s, 7, 2], Fill::Flat(NOSE_PINK));
    }
    // Brow stripes and side stripes.
    for x in [-1, 1] {
        top(&mut b, x, 1, stripe);
        top(&mut b, x, 0, stripe);
    }
    top(&mut b, 0, -1, stripe);
    for y in [-3, -1, 1] {
        sides(&mut b, y, -2, stripe);
    }
    // Face: eyes, a pink nose and a cream muzzle.
    tall_eyes(&mut b, 2, 4, Fill::Flat(EYE));
    for x in -1..=1 {
        front(&mut b, x, 3, cream);
        front(&mut b, x, 2, cream);
    }
    ahead(&mut b, 0, 3, Fill::Flat(NOSE_PINK));
    // Front paws.
    for s in [-1, 1] {
        cube(&mut b, [s, -5, 2], [2 * s, -5, 3], cream);
    }
    // The tail: up the right side from the back, tip cream.
    for (y, z) in [(-4, -4), (-4, -3), (-3, -2), (-2, -1), (-1, 0), (0, 1)] {
        b.put([4, y, z], ginger);
        b.put([5, y, z], ginger);
    }
    b.put([4, 1, 1], cream);
    b.put([5, 1, 2], cream);
    b.finish()
}

/// The Cairn Owl: a snowy owl on a stone perch, gold eyes that glow, ear tufts, folded wings and a gold-trimmed perch.
pub fn owl() -> Vec<Piece> {
    let mut b = Build::default();
    let snow = r([0xEC, 0xE6, 0xDA]);
    let fleck = r([0x9C, 0x92, 0x8A]);
    let wing = r([0xC4, 0xBA, 0xAE]);
    b.blob([0.0, 0.5, 0.0], [3.6, 5.0, 3.2], snow);
    // Folded wings down the sides, flecked.
    for s in [-1.0f32, 1.0] {
        b.blob([3.0 * s, -0.5, -0.8], [1.2, 3.6, 2.6], wing);
    }
    for (y, z) in [(-2, -1), (0, -2), (1, 0), (-3, 1), (2, -1)] {
        sides(&mut b, y, z, fleck);
    }
    // Chest flecks.
    for (x, y) in [(-1, -1), (1, -2), (0, -3), (-2, -3), (2, 0)] {
        front(&mut b, x, y, fleck);
    }
    // Ear tufts.
    for s in [-1, 1] {
        b.put([2 * s, 5, 0], snow);
        b.put([2 * s, 6, 0], snow);
        b.put([3 * s, 6, 0], fleck);
    }
    // Big eyes: gold glow rings with a dark pupil, and an amber beak between them.
    for s in [-1, 1] {
        for (x, y) in [(s, 3), (2 * s, 3), (s, 2), (2 * s, 2)] {
            front(&mut b, x, y, Fill::Glow([0xFF, 0xC8, 0x4A]));
        }
        front(&mut b, s, 3, Fill::Flat(EYE));
    }
    ahead(&mut b, 0, 1, Fill::Flat(BEAK));
    // Talons tucked under the body. No perch: the owl floats at your shoulder, so a stone under it read as a trophy.
    for x in [-1, 1] {
        b.put([x, -5, 1], Fill::Flat(BEAK));
        b.put([x, -5, 2], Fill::Flat(BEAK));
    }
    b.finish()
}

/// The Ember Fox: sitting up, white chest and muzzle, tall dark-tipped ears, and a bushy tail whose tip glows like a coal.
pub fn fox() -> Vec<Piece> {
    let mut b = Build::default();
    let fur = r([0xE8, 0x6A, 0x2C]);
    let white = r([0xF6, 0xEE, 0xE0]);
    let dark = r([0x5A, 0x3A, 0x48]);
    b.blob([0.0, -1.5, -1.0], [3.2, 4.0, 3.4], fur);
    b.blob([0.0, -1.0, 1.4], [2.0, 3.0, 1.4], white);
    b.blob([0.0, 4.0, 0.6], [3.6, 2.8, 2.8], fur);
    // A white muzzle and cheeks, a short snout and a dark nose.
    for x in -2..=2 {
        front(&mut b, x, 2, white);
    }
    for x in [-3, 3, -1, 0, 1] {
        front(&mut b, x, 3, white);
    }
    ahead(&mut b, 0, 3, white);
    ahead(&mut b, 0, 3, Fill::Flat(EYE));
    tall_eyes(&mut b, 2, 4, Fill::Flat(EYE));
    // Tall ears with dark tips.
    for s in [-1, 1] {
        cube(&mut b, [2 * s, 6, 0], [3 * s, 7, 0], fur);
        b.put([2 * s, 8, 0], dark);
        b.put([2 * s, 6, 1], fur);
    }
    // Dark socks.
    for s in [-1, 1] {
        cube(&mut b, [s, -6, 1], [2 * s, -5, 2], dark);
    }
    // The tail: a fat curl along the right side towards the front, its tip white then glowing.
    b.blob([4.0, -4.0, -0.5], [1.8, 1.6, 3.6], fur);
    for z in 2..=3 {
        b.put([4, -4, z], white);
        b.put([5, -4, z], white);
    }
    b.put([4, -4, 4], Fill::Glow(EMBER_GLOW));
    b.put([4, -3, 4], Fill::Glow(EMBER_GLOW));
    b.put([5, -4, 4], Fill::Glow(FLAME_GLOW));
    b.finish()
}

/// The Moss Tortoise: a domed plated shell with moss, grass and a flower growing on top, a pale rim, stubby legs and a
/// head poking out at the front.
pub fn tortoise() -> Vec<Piece> {
    let mut b = Build::default();
    let shell = r([0x8A, 0x6E, 0x48]);
    let plate = r([0x6A, 0x50, 0x3A]);
    let rim = r([0xC8, 0xB0, 0x7C]);
    let skin = r([0xA8, 0xA6, 0x70]);
    let moss = Fill::Ramp(LEAF);
    // Legs first, so the shell covers their tops.
    for (x, z) in [(-3, 2), (3, 2), (-3, -3), (3, -3)] {
        cube(&mut b, [x, -4, z], [x, -2, z + 1], skin);
    }
    b.blob([0.0, -1.0, 4.6], [1.6, 1.5, 2.0], skin);
    b.blob([0.0, 0.0, -0.5], [4.6, 3.0, 4.8], shell);
    // Cut the shell's underside flat and give it a pale rim: every lowest-row voxel on its outline.
    for x in -6..=6 {
        for z in -6..=6 {
            b.cut([x, -3, z]);
        }
    }
    // The cut took the middle of each leg; put the legs back, so the feet join the shell.
    for (x, z) in [(-3, 2), (3, 2), (-3, -3), (3, -3)] {
        cube(&mut b, [x, -4, z], [x, -3, z + 1], skin);
    }
    for x in -6i32..=6 {
        for z in -6i32..=6 {
            let open = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|(dx, dz)| !b.has([x + dx, -2, z + dz]));
            if b.has([x, -2, z]) && open {
                b.put([x, -2, z], rim);
            }
        }
    }
    // Plate lines on the dome.
    for z in [-3i32, 0, 3] {
        for x in -4i32..=4 {
            if (x + z).rem_euclid(3) == 0 {
                top(&mut b, x, z, plate);
            }
        }
    }
    // Moss, grass and a flower on top.
    for (x, z) in [(-1, 0), (0, 0), (1, -1), (0, -1), (-1, -2), (2, 1)] {
        top(&mut b, x, z, moss);
    }
    for (x, z) in [(-1, 0), (1, -1), (2, 1)] {
        if let Some(y) = (-6..=8).rev().find(|&y| b.has([x, y, z])) {
            b.put([x, y + 1, z], moss);
        }
    }
    if let Some(y) = (-6..=8).rev().find(|&y| b.has([0, y, -1])) {
        b.put([0, y + 1, -1], moss);
        b.put([0, y + 2, -1], Fill::Flat([0xF0, 0x8C, 0xB4]));
    }
    // Face.
    eyes(&mut b, 1, 0, Fill::Flat(EYE));
    front(&mut b, 0, -1, r([0x8C, 0x8A, 0x5A]));
    b.finish()
}

/// The Burrow Hedgehog: a round back of quills with pale tips, a tan face cone with a dark nose, and little feet.
pub fn hedgehog() -> Vec<Piece> {
    let mut b = Build::default();
    let quill = r([0x6E, 0x50, 0x3E]);
    let tip = r([0xD8, 0xC4, 0xA8]);
    let tan = r([0xDC, 0xBC, 0x90]);
    // Feet two voxels tall, so they reach the round body rather than float under it.
    for (x, z) in [(-2, 2), (2, 2), (-2, -2), (2, -2)] {
        cube(&mut b, [x, -4, z], [x, -3, z], tan);
    }
    b.blob([0.0, 0.0, -0.8], [4.0, 3.2, 4.2], quill);
    // Quills sticking out from the back and top.
    let cells: Vec<[i32; 3]> = (-5..=5)
        .flat_map(|x| (-1..=5).flat_map(move |y| (-6..=3).map(move |z| [x, y, z])))
        .collect();
    for [x, y, z] in cells {
        if b.has([x, y, z]) && !b.has([x, y + 1, z]) && hash(x, y, z, 7) > 0.25 {
            b.put([x, y + 1, z], quill);
            if hash(x, y, z, 11) > 0.5 {
                b.put([x, y + 2, z], tip);
            }
        }
        if b.has([x, y, z]) && !b.has([x, y, z - 1]) && z < -2 && hash(x, y, z, 5) > 0.5 {
            b.put([x, y, z - 1], tip);
        }
    }
    // The face: a tan cone at the front.
    b.blob([0.0, -0.8, 3.0], [2.4, 2.0, 1.8], tan);
    for x in -1..=1 {
        ahead(&mut b, x, -1, tan);
    }
    ahead(&mut b, 0, -1, Fill::Flat(EYE));
    eyes(&mut b, 1, 0, Fill::Flat(EYE));
    // Rosy cheeks.
    for x in [-2, 2] {
        front(&mut b, x, -1, Fill::Flat([0xF0, 0xA0, 0x98]));
    }
    b.finish()
}

/// The Deep Mole: a round velvet body, a pink star nose, big pink digging paws with pale claws, and a miner's band with
/// a glowing lamp.
pub fn mole() -> Vec<Piece> {
    let mut b = Build::default();
    let velvet = r([0x5C, 0x4E, 0x72]);
    let pink = r([0xF0, 0x9A, 0xA8]);
    b.blob([0.0, 0.0, -0.5], [4.0, 3.6, 4.4], velvet);
    // The star nose.
    for (x, y) in [(0, 0), (-1, 0), (1, 0), (0, 1), (0, -1)] {
        ahead(&mut b, x, y, pink);
    }
    ahead(&mut b, 0, 0, pink);
    // Tiny eyes.
    eyes(&mut b, 2, 1, Fill::Flat(EYE));
    // Digging paws out to the sides at the front, with claws.
    for s in [-1, 1] {
        cube(&mut b, [3 * s, -2, 1], [5 * s, -1, 3], pink);
        for z in [1, 2, 3] {
            b.put([6 * s, -2, z], Fill::Ramp(BONE));
        }
    }
    // The miner's band round the head and its lamp.
    for x in -4..=4 {
        for z in -5..=5 {
            if b.has([x, 2, z]) && !b.has([x, 3, z]) || x.abs() >= 3 && b.has([x, 2, z]) {
                b.put([x, 2, z], Fill::Ramp(GOLD));
            }
        }
    }
    for z in -5..=5 {
        if let Some(x) = (0..=6).rev().find(|&x| b.has([x, 2, z])) {
            b.put([x, 2, z], Fill::Ramp(GOLD));
            b.put([-x, 2, z], Fill::Ramp(GOLD));
        }
    }
    front(&mut b, 0, 2, Fill::Ramp(GOLD));
    ahead(&mut b, 0, 2, Fill::Glow([0xFF, 0xE8, 0x9A]));
    // Feet behind.
    for s in [-1, 1] {
        cube(&mut b, [2 * s, -4, -2], [2 * s, -3, -2], pink);
    }
    b.finish()
}

/// The Meadow Bee: a fuzzy gold body with deep stripes, a dark head with antennae, pale wings and a stinger.
pub fn bee() -> Vec<Piece> {
    let mut b = Build::default();
    let gold = r([0xF6, 0xC8, 0x3A]);
    let band = r([0x46, 0x3A, 0x5A]);
    let wing = Fill::Flat([0xDC, 0xF0, 0xFF]);
    b.blob([0.0, 0.0, -0.5], [3.2, 2.8, 4.2], gold);
    // Stripes round the body.
    let cells: Vec<[i32; 3]> = (-4..=4)
        .flat_map(|x| (-4..=4).flat_map(move |y| [-3, 0].map(move |z| [x, y, z])))
        .collect();
    for at in cells {
        if b.has(at) {
            b.put(at, band);
        }
    }
    // The head.
    b.blob([0.0, 0.3, 4.0], [2.2, 2.0, 1.6], band);
    for x in [-1, 1] {
        front(&mut b, x, 1, Fill::Flat(GLINT));
        b.put([x, 3, 4], band);
        b.put([x * 2, 4, 5], band);
    }
    // Wings: two pale ovals above the back.
    for s in [-1, 1] {
        for (x, z) in [
            (1, 0),
            (2, 0),
            (3, 0),
            (1, -1),
            (2, -1),
            (3, -1),
            (2, 1),
            (2, -2),
            (4, -1),
        ] {
            b.put([x * s, 3, z], wing);
        }
        b.put([2 * s, 4, -1], wing);
        b.put([3 * s, 4, -1], wing);
    }
    // Stinger.
    b.put([0, -1, -5], band);
    b.put([0, -1, -6], band);
    b.finish()
}

/// The Harvest Hen: a golden-brown body, a darker wing, a red comb and wattle, an amber beak and legs, and tail
/// feathers up at the back.
pub fn hen() -> Vec<Piece> {
    let mut b = Build::default();
    let feather = r([0xD8, 0x9A, 0x50]);
    let dark = r([0x9A, 0x60, 0x38]);
    let red = Fill::Ramp(RED);
    for s in [-1, 1] {
        cube(&mut b, [s, -6, 0], [s, -4, 0], Fill::Flat(BEAK));
        b.put([s, -6, 1], Fill::Flat(BEAK));
    }
    b.blob([0.0, -0.5, -0.8], [3.4, 3.2, 4.0], feather);
    b.blob([0.0, 3.6, 2.0], [2.0, 2.2, 2.0], feather);
    for s in [-1.0f32, 1.0] {
        b.blob([3.0 * s, -0.5, -1.0], [0.8, 2.0, 2.6], dark);
    }
    // Tail feathers fanned up at the back.
    for (x, y, z) in [
        (0, 2, -4),
        (0, 3, -5),
        (0, 4, -5),
        (-1, 3, -4),
        (1, 3, -4),
        (0, 1, -5),
    ] {
        b.put([x, y, z], dark);
    }
    // Comb, beak, wattle and eyes.
    for (y, z) in [(6, 1), (6, 2), (7, 2), (6, 3), (7, 0)] {
        b.put([0, y, z], red);
    }
    ahead(&mut b, 0, 4, Fill::Flat(BEAK));
    ahead(&mut b, 0, 3, red);
    eyes(&mut b, 1, 5, Fill::Flat(EYE));
    b.finish()
}

/// The Pond Frog: a wide green body with a pale belly, bulging eyes on top, folded back legs, and a lily pad under it
/// with a pink flower.
pub fn frog() -> Vec<Piece> {
    let mut b = Build::default();
    let green = r([0x6A, 0xB8, 0x4A]);
    let belly = r([0xD8, 0xE8, 0xA0]);
    let pad = r([0x3E, 0x8A, 0x58]);
    // The lily pad, with a notch.
    for x in -6i32..=6 {
        for z in -6i32..=6 {
            let d = ((x * x + z * z) as f32).sqrt();
            if d <= 6.2 && !(x == 0 && z > 2) {
                b.put([x, -4, z], pad);
            }
        }
    }
    for (x, y, z) in [
        (-4, -3, 3),
        (-4, -2, 3),
        (-5, -3, 3),
        (-4, -3, 4),
        (-3, -3, 3),
    ] {
        b.put([x, y, z], Fill::Flat([0xF4, 0x9C, 0xC4]));
    }
    b.put([-4, -2, 3], Fill::Flat([0xFF, 0xE0, 0x7A]));
    b.blob([0.0, -1.2, 0.0], [3.8, 2.4, 3.4], green);
    b.blob([0.0, -1.6, 1.6], [2.6, 1.4, 1.8], belly);
    // Bulging eyes with dark pupils.
    for s in [-1.0f32, 1.0] {
        b.blob([2.0 * s, 1.4, 1.6], [1.3, 1.3, 1.3], green);
    }
    for s in [-2, 2] {
        front(&mut b, s, 1, Fill::Flat(EYE));
        front(&mut b, s, 2, Fill::Flat(GLINT));
    }
    // A wide smile.
    for x in -2..=2 {
        front(&mut b, x, -1, r([0x3A, 0x6E, 0x3A]));
    }
    // Folded back legs and little front feet.
    for s in [-1.0f32, 1.0] {
        b.blob([4.0 * s, -2.2, -1.5], [1.3, 1.1, 2.4], green);
    }
    for s in [-1, 1] {
        cube(&mut b, [2 * s, -3, 3], [3 * s, -3, 4], green);
    }
    b.finish()
}

/// The River Otter: sitting up with a cream face, small round ears and whisker dots, holding a pearl in its paws.
pub fn otter() -> Vec<Piece> {
    let mut b = Build::default();
    let fur = r([0x8A, 0x5E, 0x3E]);
    let cream = r([0xE8, 0xD2, 0xB0]);
    b.blob([0.0, -1.0, -0.5], [3.0, 4.4, 2.8], fur);
    b.blob([0.0, -1.0, 1.4], [2.0, 3.2, 1.2], cream);
    b.blob([0.0, 4.2, 0.5], [2.8, 2.2, 2.4], fur);
    // A cream muzzle and face.
    for x in -1..=1 {
        front(&mut b, x, 4, cream);
        front(&mut b, x, 3, cream);
        ahead(&mut b, x, 3, cream);
    }
    ahead(&mut b, 0, 4, Fill::Flat(EYE));
    tall_eyes(&mut b, 2, 5, Fill::Flat(EYE));
    // Whisker dots.
    for x in [-2, 2] {
        front(&mut b, x, 3, r([0xB8, 0xA0, 0x84]));
    }
    // Round ears.
    for s in [-1, 1] {
        b.put([3 * s, 6, 0], fur);
        b.put([2 * s, 6, 0], fur);
    }
    // Paws holding a pearl at the chest.
    let pearl = Fill::Ramp(ramp_of([0xE6, 0xEE, 0xF6]));
    b.blob([0.0, 0.0, 3.2], [1.2, 1.2, 1.2], pearl);
    b.put([0, 1, 4], Fill::Glow([0xF8, 0xFC, 0xFF]));
    for s in [-1, 1] {
        cube(&mut b, [2 * s, -1, 2], [2 * s, 0, 3], fur);
    }
    // Feet and the flat tail behind.
    for s in [-1, 1] {
        cube(&mut b, [s, -6, 1], [2 * s, -6, 2], fur);
    }
    cube(&mut b, [-1, -5, -5], [1, -5, -3], fur);
    b.finish()
}

/// The Ridge Wolf: a slate-grey wolf sitting up, pale chest and muzzle, pointed ears, amber eyes and a tail down its
/// side.
pub fn wolf() -> Vec<Piece> {
    let mut b = Build::default();
    let fur = r([0x74, 0x7C, 0x9C]);
    let pale = r([0xE6, 0xEA, 0xF2]);
    let dark = r([0x44, 0x46, 0x64]);
    b.blob([0.0, -1.5, -1.0], [3.6, 4.4, 3.6], fur);
    b.blob([0.0, -1.0, 1.6], [2.2, 3.4, 1.4], pale);
    b.blob([0.0, 4.2, 0.6], [3.6, 3.0, 2.8], fur);
    // A pale muzzle, a longer snout than the fox's and a dark nose.
    for x in -2..=2 {
        front(&mut b, x, 2, pale);
        front(&mut b, x, 3, pale);
    }
    for x in -1..=1 {
        ahead(&mut b, x, 3, pale);
        ahead(&mut b, x, 2, pale);
    }
    ahead(&mut b, 0, 3, Fill::Flat(EYE));
    // A dark mask round amber eyes.
    for x in [-3, -1, 1, 3] {
        front(&mut b, x, 5, dark);
    }
    tall_eyes(&mut b, 2, 4, Fill::Glow([0xF6, 0xB8, 0x3E]));
    for x in [-2, 2] {
        front(&mut b, x, 4, Fill::Flat(EYE));
    }
    // Dark brow and back.
    for x in -2..=2 {
        top(&mut b, x, -1, dark);
    }
    top(&mut b, 0, -2, dark);
    // Pointed ears.
    for s in [-1, 1] {
        cube(&mut b, [2 * s, 7, 0], [3 * s, 7, 0], fur);
        b.put([3 * s, 8, 0], dark);
        b.put([2 * s, 7, 1], pale);
    }
    // Paws.
    for s in [-1, 1] {
        cube(&mut b, [s, -6, 2], [2 * s, -6, 3], pale);
    }
    // The tail down the right side.
    for (y, z) in [(-1, -4), (-2, -4), (-3, -3), (-4, -2), (-5, -1), (-5, 0)] {
        b.put([4, y, z], fur);
        b.put([5, y, z], fur);
    }
    b.put([5, -5, 1], pale);
    b.put([4, -5, 1], pale);
    b.finish()
}

/// The Ember Drake: a red whelp with a gold belly, bone horns, folded wings with bone ribs, glowing eyes and a tail
/// curled round its feet.
pub fn drake() -> Vec<Piece> {
    let mut b = Build::default();
    let scale = r([0xD8, 0x4A, 0x32]);
    let deep = r([0x8E, 0x2E, 0x3A]);
    let belly = Fill::Ramp(GOLD);
    let bone = Fill::Ramp(BONE);
    b.blob([0.0, -1.0, -1.0], [3.4, 3.6, 3.8], scale);
    b.blob([0.0, -1.2, 1.6], [2.0, 2.8, 1.4], belly);
    b.blob([0.0, 4.0, 1.5], [2.6, 2.2, 2.6], scale);
    // Snout and nostrils.
    for x in -1..=1 {
        ahead(&mut b, x, 3, scale);
        ahead(&mut b, x, 4, scale);
    }
    for x in [-1, 1] {
        front(&mut b, x, 4, deep);
    }
    tall_eyes(&mut b, 2, 4, Fill::Glow(FLAME_GLOW));
    // Horns sweeping back.
    for s in [-1, 1] {
        b.put([2 * s, 6, 1], bone);
        b.put([2 * s, 7, 0], bone);
        b.put([2 * s, 7, -1], bone);
    }
    // Back ridge.
    for z in -4..=0 {
        top(&mut b, 0, z, deep);
    }
    // Folded wings: membranes up the sides with bone ribs along the top edge.
    for s in [-1, 1] {
        for y in 0..=4 {
            for z in -4..=(-1 + y / 2) {
                if y + (z + 4) <= 7 {
                    b.put([4 * s, y, z], deep);
                }
            }
        }
        for (y, z) in [(5, -4), (4, -3), (5, -3), (3, -1), (2, 0)] {
            b.put([4 * s, y, z], bone);
        }
    }
    // Feet with claws and the tail curling round the front.
    for s in [-1, 1] {
        cube(&mut b, [s, -5, 1], [2 * s, -5, 2], scale);
        b.put([2 * s, -5, 3], bone);
    }
    for (x, z) in [(3, -4), (4, -3), (4, -2), (4, -1), (4, 0), (3, 1), (3, 2)] {
        b.put([x, -4, z], scale);
    }
    b.put([3, -4, 3], deep);
    b.finish()
}

/// A companion's model by its item key.
pub fn look(key: &str) -> Option<Look> {
    let c = companion::of(key)?;
    let pieces = match c.critter {
        Critter::Cat => cat(),
        Critter::Owl => owl(),
        Critter::Fox => fox(),
        Critter::Tortoise => tortoise(),
        Critter::Hedgehog => hedgehog(),
        Critter::Mole => mole(),
        Critter::Bee => bee(),
        Critter::Hen => hen(),
        Critter::Frog => frog(),
        Critter::Otter => otter(),
        Critter::Wolf => wolf(),
        Critter::Drake => drake(),
    };
    Some(Look {
        pieces,
        form: Form::Small,
        glow: c.rarity.colour(),
    })
}

/// The ramp of a critter's main coat, for the page's accents.
pub fn coat(c: Critter) -> Ramp {
    ramp_of(match c {
        Critter::Cat => [0xF0, 0x9A, 0x4C],
        Critter::Owl => [0xEC, 0xE6, 0xDA],
        Critter::Fox => [0xE8, 0x6A, 0x2C],
        Critter::Tortoise => [0x8A, 0x6E, 0x48],
        Critter::Hedgehog => [0x6E, 0x50, 0x3E],
        Critter::Mole => [0x5C, 0x4E, 0x72],
        Critter::Bee => [0xF6, 0xC8, 0x3A],
        Critter::Hen => [0xD8, 0x9A, 0x50],
        Critter::Frog => [0x6A, 0xB8, 0x4A],
        Critter::Otter => [0x8A, 0x5E, 0x3E],
        Critter::Wolf => [0x74, 0x7C, 0x9C],
        Critter::Drake => [0xD8, 0x4A, 0x32],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_companion_has_a_model_inside_one_unit() {
        for c in companion::ALL {
            let look = look(c.key).unwrap_or_else(|| panic!("{} has no model", c.key));
            assert!(look.pieces.len() > 80, "{} is too sparse", c.key);
            let (lo, hi) = crate::item_look::bounds(&look.pieces);
            for i in 0..3 {
                assert!(hi[i] - lo[i] <= 1.2, "{} is too big on axis {i}", c.key);
            }
        }
    }

    #[test]
    fn models_are_the_same_every_time() {
        for c in companion::ALL {
            assert_eq!(look(c.key).unwrap().pieces, look(c.key).unwrap().pieces);
        }
    }
}
