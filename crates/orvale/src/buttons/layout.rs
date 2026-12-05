//! Where the button line stands: a paved pad just east of the spawn plaza, six buttons in a row along +x.
//!
//! Offsets are from spawn, as in `village`: `dx` east, `dz` south, `dy` up from the plaza ground (`dy` 0 is the
//! top block of the ground, so a player standing on the pad has feet at `dy` 1).
//!
//! Each button's slot is 3 blocks wide. Its plinth (solid blocks at `dy` 1, `dz` 1..=2) is on the north side,
//! with the animated model floating above it (see `look`). Its pressure plate is the 3 x 2 cells at `dz` 4..=5,
//! flush with the paving, south of a one-block gap. A player on the plates faces north, so the chain reads left
//! to right: General (nearest the plaza) first, Fishing last.

use terrane_core::block::Block as B;

/// West edge of the first slot.
pub const X0: i32 = 15;
/// Slot width and the step between slots (3 wide, 1 gap).
pub const SLOT_W: i32 = 3;
pub const STEP: i32 = 4;
/// The pad's paved rectangle, inclusive.
pub const PAD_X: (i32, i32) = (14, 38);
pub const PAD_Z: (i32, i32) = (0, 6);
/// Plate rows and plinth rows, inclusive.
pub const PLATE_Z: (i32, i32) = (4, 5);
pub const PLINTH_Z: (i32, i32) = (1, 2);

/// West edge of button `i`'s slot.
pub const fn slot_x(i: usize) -> i32 {
    X0 + STEP * i as i32
}

/// The button whose slot spans column `dx`, if any.
fn slot_at(dx: i32) -> Option<usize> {
    let rel = dx - X0;
    if rel < 0 || rel % STEP >= SLOT_W {
        return None;
    }
    let i = (rel / STEP) as usize;
    (i < super::BASE.len()).then_some(i)
}

/// Centre of button `i`'s model, as an offset from spawn (blocks, `y` from the plaza ground).
pub fn model_centre(i: usize) -> [f32; 3] {
    [
        slot_x(i) as f32 + 1.5,
        2.0,
        (PLINTH_Z.0 + PLINTH_Z.1 + 1) as f32 / 2.0,
    ]
}

/// Centre of button `i`'s plate top.
pub fn plate_centre(i: usize) -> [f32; 3] {
    [
        slot_x(i) as f32 + 1.5,
        1.0,
        (PLATE_Z.0 + PLATE_Z.1 + 1) as f32 / 2.0,
    ]
}

/// The plinth block for a skill: each in its own material.
fn plinth_block(i: usize) -> B {
    match super::Skill::ALL[i] {
        super::Skill::General => B::Marble,
        super::Skill::Farming => B::Thatch,
        super::Skill::Foraging => B::Trunk,
        super::Skill::Mining => B::DarkStone,
        super::Skill::Combat => B::Tile,
        super::Skill::Fishing => B::Birch,
    }
}

/// The pad's ground block at a column, or None off the pad. Plates are marked in the paving by a marble rim.
pub fn ground(dx: i32, dz: i32) -> Option<B> {
    if !(PAD_X.0..=PAD_X.1).contains(&dx) || !(PAD_Z.0..=PAD_Z.1).contains(&dz) {
        return None;
    }
    let edge = dx == PAD_X.0 || dx == PAD_X.1 || dz == PAD_Z.0 || dz == PAD_Z.1;
    if edge {
        return Some(B::Marble);
    }
    if slot_at(dx).is_some() && (PLATE_Z.0..=PLATE_Z.1).contains(&dz) {
        return Some(B::Stone);
    }
    Some(B::Cobble)
}

/// Solid blocks above the pad: the plinths.
pub fn block(dx: i32, dy: i32, dz: i32) -> Option<B> {
    if dy != 1 || !(PLINTH_Z.0..=PLINTH_Z.1).contains(&dz) {
        return None;
    }
    slot_at(dx).map(plinth_block)
}

/// The button whose plate the feet stand on. `feet` is an offset from spawn with `y` from the plaza ground.
/// The feet count from just above the plate's top (a jump off it stops the presses) to the paving under it.
pub fn standing(feet: [f32; 3]) -> Option<usize> {
    let [x, y, z] = feet;
    if !(0.9..=1.35).contains(&y) {
        return None;
    }
    let (cx, cz) = (x.floor() as i32, z.floor() as i32);
    if !(PLATE_Z.0..=PLATE_Z.1).contains(&cz) {
        return None;
    }
    slot_at(cx)
}

/// The box a button answers clicks in: its plate, the gap and the plinth with the model above it.
pub fn hit_box(i: usize) -> ([f32; 3], [f32; 3]) {
    let x = slot_x(i) as f32;
    (
        [x, 1.0, PLINTH_Z.0 as f32],
        [x + SLOT_W as f32, 5.6, (PLATE_Z.1 + 1) as f32],
    )
}

/// The button a ray hits first within `max` blocks, and the distance. `eye` is an offset from spawn.
pub fn aimed(eye: [f32; 3], dir: [f32; 3], max: f32) -> Option<(usize, f32)> {
    let mut best: Option<(usize, f32)> = None;
    for i in 0..super::BASE.len() {
        let (lo, hi) = hit_box(i);
        if let Some(t) = ray_box(eye, dir, lo, hi) {
            if t <= max && best.is_none_or(|(_, b)| t < b) {
                best = Some((i, t));
            }
        }
    }
    best
}

/// Slab test: the entry distance of a ray into an axis-aligned box, or None if it misses or the box is behind.
fn ray_box(o: [f32; 3], d: [f32; 3], lo: [f32; 3], hi: [f32; 3]) -> Option<f32> {
    let (mut t0, mut t1) = (0.0f32, f32::INFINITY);
    for a in 0..3 {
        if d[a].abs() < 1e-8 {
            if o[a] < lo[a] || o[a] > hi[a] {
                return None;
            }
            continue;
        }
        let inv = 1.0 / d[a];
        let (mut n, mut f) = ((lo[a] - o[a]) * inv, (hi[a] - o[a]) * inv);
        if n > f {
            std::mem::swap(&mut n, &mut f);
        }
        t0 = t0.max(n);
        t1 = t1.min(f);
        if t0 > t1 {
            return None;
        }
    }
    Some(t0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn six_slots_fit_on_the_pad() {
        for i in 0..6 {
            assert!(slot_x(i) > PAD_X.0 && slot_x(i) + SLOT_W - 1 < PAD_X.1);
            assert_eq!(slot_at(slot_x(i)), Some(i));
            assert_eq!(slot_at(slot_x(i) + 2), Some(i));
        }
        assert_eq!(slot_at(slot_x(0) + 3), None, "gap between slots");
        assert_eq!(slot_at(slot_x(5) + STEP), None, "no seventh slot");
    }

    #[test]
    fn standing_on_each_plate() {
        for i in 0..6 {
            let p = plate_centre(i);
            assert_eq!(standing([p[0], 1.0, p[2]]), Some(i));
            assert_eq!(standing([p[0], 2.5, p[2]]), None, "in the air");
        }
        assert_eq!(
            standing([slot_x(0) as f32 + 1.5, 1.0, 3.5]),
            None,
            "the gap row"
        );
        assert_eq!(
            standing([slot_x(0) as f32 + 3.5, 1.0, 1.5]),
            None,
            "between plates"
        );
    }

    #[test]
    fn looking_at_a_button_aims_it() {
        let c = model_centre(2);
        let eye = [c[0], 2.6, 9.0];
        let d = [0.0, -0.1, -1.0];
        assert_eq!(aimed(eye, d, 8.0).map(|a| a.0), Some(2));
        assert_eq!(aimed(eye, [0.0, 0.0, 1.0], 8.0), None, "looking away");
        assert_eq!(aimed(eye, d, 1.0), None, "out of reach");
    }

    #[test]
    fn plinths_stand_only_in_slots() {
        assert_eq!(block(slot_x(0), 1, 1), Some(B::Marble));
        assert_eq!(block(slot_x(0) + 3, 1, 1), None);
        assert_eq!(block(slot_x(0), 2, 1), None);
        assert_eq!(block(slot_x(0), 1, 4), None, "plates are flat");
    }
}
