//! Where the button line stands: a paved pad just east of the spawn plaza, six buttons in a row along +x.
//!
//! Offsets are from spawn, as in `village`: `dx` east, `dz` south, `dy` up from the plaza ground (`dy` 0 is the
//! top block of the ground, so a player standing on the pad has feet at `dy` 1).
//!
//! Each button is one "shrine", 3 blocks wide: a 3 x 3 dais (the pressure plate) at `dz` 2..=4, two posts at its
//! back corners holding a lintel, and the animated model floating over the dais, above a standing player's head
//! (see `look`). The dais is drawn as fine voxels over stone paving, so nothing here is a solid block. A walkway
//! runs along `dz` 5. A player on the daises faces north, so the chain reads left to right: General (nearest the
//! plaza) first, Fishing last.

use terrane_core::block::Block as B;

/// West edge of the first slot.
/// Whether the button pad is in the world. Parked (Nathan, 13 Dec 2026): the pad is off until the buttons come back
/// as part of gameplay. Off, the pad draws nothing, paves nothing and answers no clicks or steps; the code stays so it
/// can return by flipping this one flag.
pub const ENABLED: bool = false;

pub const X0: i32 = 15;
/// Slot width and the step between slots (3 wide, 1 gap).
pub const SLOT_W: i32 = 3;
pub const STEP: i32 = 4;
/// The pad's paved rectangle, inclusive.
pub const PAD_X: (i32, i32) = (14, 38);
pub const PAD_Z: (i32, i32) = (0, 6);
/// The dais (plate) rows, inclusive.
pub const PLATE_Z: (i32, i32) = (2, 4);
/// Height of the model's base over the plaza ground: a standing player's head (feet at 1, 1.8 tall) clears it.
pub const MODEL_Y: f32 = 3.05;
/// Height of the lintel's underside over the plaza ground.
pub const LINTEL_Y: f32 = 5.9;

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

/// Centre of button `i`'s model base, as an offset from spawn (blocks, `y` from the plaza ground). It floats
/// straight over the dais.
pub fn model_centre(i: usize) -> [f32; 3] {
    let p = plate_centre(i);
    [p[0], MODEL_Y, p[2]]
}

/// Centre of button `i`'s plate top.
pub fn plate_centre(i: usize) -> [f32; 3] {
    [
        slot_x(i) as f32 + 1.5,
        1.0,
        (PLATE_Z.0 + PLATE_Z.1 + 1) as f32 / 2.0,
    ]
}

/// The pad's ground block at a column, or None off the pad. Plates are marked in the paving by a marble rim.
pub fn ground(dx: i32, dz: i32) -> Option<B> {
    if !ENABLED || !(PAD_X.0..=PAD_X.1).contains(&dx) || !(PAD_Z.0..=PAD_Z.1).contains(&dz) {
        return None;
    }
    // The rim reads as the plaza's own edging: solid marble at the far end, and on the long sides marble in
    // two-block dashes between cobble, so the pad is a paved avenue off the square and not a boxed strip.
    let long_side = dz == PAD_Z.0 || dz == PAD_Z.1;
    if dx == PAD_X.1 || (long_side && (dx / 2) % 2 == 0) {
        return Some(B::Marble);
    }
    if dx == PAD_X.0 || long_side {
        return Some(B::Cobble);
    }
    if slot_at(dx).is_some() && (PLATE_Z.0..=PLATE_Z.1).contains(&dz) {
        return Some(B::Stone);
    }
    Some(B::Cobble)
}

/// The button whose plate the feet stand on. `feet` is an offset from spawn with `y` from the plaza ground.
/// The feet count from just above the plate's top (a jump off it stops the presses) to the paving under it.
pub fn standing(feet: [f32; 3]) -> Option<usize> {
    let [x, y, z] = feet;
    if !ENABLED || !(0.9..=1.35).contains(&y) {
        return None;
    }
    let (cx, cz) = (x.floor() as i32, z.floor() as i32);
    if !(PLATE_Z.0..=PLATE_Z.1).contains(&cz) {
        return None;
    }
    slot_at(cx)
}

/// The box a button answers clicks in: the whole shrine, dais to lintel.
pub fn hit_box(i: usize) -> ([f32; 3], [f32; 3]) {
    let x = slot_x(i) as f32;
    (
        [x, 1.0, PLATE_Z.0 as f32],
        [x + SLOT_W as f32, LINTEL_Y + 0.4, (PLATE_Z.1 + 1) as f32],
    )
}

/// The button a ray hits first within `max` blocks, and the distance. `eye` is an offset from spawn.
pub fn aimed(eye: [f32; 3], dir: [f32; 3], max: f32) -> Option<(usize, f32)> {
    if !ENABLED {
        return None;
    }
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
        if !ENABLED {
            return; // the pad is parked
        }
        for i in 0..6 {
            let p = plate_centre(i);
            assert_eq!(standing([p[0], 1.0, p[2]]), Some(i));
            assert_eq!(standing([p[0], 2.5, p[2]]), None, "in the air");
        }
        assert_eq!(
            standing([slot_x(0) as f32 + 1.5, 1.0, 5.5]),
            None,
            "the walkway"
        );
        assert_eq!(
            standing([slot_x(0) as f32 + 3.5, 1.0, 1.5]),
            None,
            "between plates"
        );
    }

    #[test]
    fn looking_at_a_button_aims_it() {
        if !ENABLED {
            return; // the pad is parked
        }
        let c = model_centre(2);
        let eye = [c[0], 2.6, 9.0];
        let d = [0.0, -0.1, -1.0];
        assert_eq!(aimed(eye, d, 8.0).map(|a| a.0), Some(2));
        assert_eq!(aimed(eye, [0.0, 0.0, 1.0], 8.0), None, "looking away");
        assert_eq!(aimed(eye, d, 1.0), None, "out of reach");
    }

    #[test]
    fn the_model_floats_over_the_dais_and_clears_a_head() {
        for i in 0..6 {
            let (m, p) = (model_centre(i), plate_centre(i));
            assert_eq!((m[0], m[2]), (p[0], p[2]), "straight over the plate");
            // Feet at 1, a 1.8 tall player: the model's lowest point (bob and squash included) stays above.
            let low = m[1] + super::super::look::LOWEST_LIFT;
            assert!(low > 1.0 + 1.8 + 0.1, "model bottom {low}");
            let top = m[1] + 2.0 * super::super::look::SCALE + 0.3;
            assert!(top < LINTEL_Y, "model top {top} under the lintel");
        }
    }

    #[test]
    fn the_pad_has_no_solid_blocks_in_the_way() {
        if !ENABLED {
            return; // the pad is parked
        }
        for i in 0..6 {
            let x = slot_x(i);
            for dz in PLATE_Z.0..=PLATE_Z.1 {
                assert_eq!(ground(x + 1, dz), Some(B::Stone), "dais cells are stone");
            }
            assert_eq!(ground(x + 1, 5), Some(B::Cobble), "walkway");
        }
    }
}
