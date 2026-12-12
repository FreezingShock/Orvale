//! Where herds live: a pure function of the seed and a cell of the world, so the same hillside has the same flock
//! whichever way the player walks up to it, and no spawn depends on load order or on the save.
//!
//! The world is cut into `CELL` x `CELL` block cells. A cell holds a herd slot or not (`slot`), the slot has a spot
//! in the cell and a size, and each member has its own offset from the spot and its own fleece. Whether the slot
//! is used (grassy biome, dry ground, away from the plaza) is decided by the caller, which can read the world.

use super::Fleece;

/// Edge of a herd cell, in blocks.
pub const CELL: i32 = 32;
/// Percent of cells that hold a herd slot.
pub const SLOT_PERCENT: u32 = 34;
/// Herd size: from this many ...
pub const HERD_MIN: u8 = 2;
/// ... to this many.
pub const HERD_MAX: u8 = 4;
/// Members stand within this many blocks of the herd's spot.
pub const SPREAD: f32 = 3.5;

/// A herd slot: its cell, its spot in the world (block x, z), how many sheep it has, and a salt for its members.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slot {
    pub cell: (i32, i32),
    pub at: [i32; 2],
    pub size: u8,
    pub salt: u64,
}

/// A 64-bit mix (splitmix64's finaliser).
pub fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn cell_hash(seed: u64, cell: (i32, i32), salt: u64) -> u64 {
    mix(seed ^ mix((cell.0 as u32 as u64) << 32 | cell.1 as u32 as u64) ^ salt)
}

/// The herd cell holding block column (x, z).
pub fn cell_of(x: f32, z: f32) -> (i32, i32) {
    (
        (x.floor() as i32).div_euclid(CELL),
        (z.floor() as i32).div_euclid(CELL),
    )
}

/// The herd slot of `cell`, if it has one.
pub fn slot(seed: u64, cell: (i32, i32)) -> Option<Slot> {
    let h = cell_hash(seed, cell, 0x5EE9_F10C);
    if (h % 100) as u32 >= SLOT_PERCENT {
        return None;
    }
    // Keep the spot off the cell's edges so a herd's spread stays in its own cell.
    let margin = SPREAD.ceil() as i32 + 1;
    let room = (CELL - 2 * margin) as u64;
    let x = cell.0 * CELL + margin + ((h >> 8) % room) as i32;
    let z = cell.1 * CELL + margin + ((h >> 24) % room) as i32;
    let size = HERD_MIN + ((h >> 40) % u64::from(HERD_MAX - HERD_MIN + 1)) as u8;
    Some(Slot {
        cell,
        at: [x, z],
        size,
        salt: h,
    })
}

/// Member `i`'s offset from the herd spot, in blocks.
pub fn offset(slot: &Slot, i: u8) -> [f32; 2] {
    let h = mix(slot.salt ^ (u64::from(i) + 1).wrapping_mul(0xA24B_AED4_963E_E407));
    let a = (h % 6283) as f32 / 1000.0;
    let r = 1.0 + ((h >> 16) % 1000) as f32 / 1000.0 * (SPREAD - 1.0);
    [a.cos() * r, a.sin() * r]
}

/// Member `i`'s fleece: mostly cream, then grey and brown, and a rare dusk-blue one.
pub fn fleece(slot: &Slot, i: u8) -> Fleece {
    let h = mix(slot.salt ^ 0xF1EE_CE00 ^ u64::from(i));
    match h % 100 {
        0..=59 => Fleece::Cream,
        60..=77 => Fleece::Grey,
        78..=94 => Fleece::Brown,
        _ => Fleece::Dusk,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slots_are_the_same_every_time_and_stay_in_their_cell() {
        let mut found = 0;
        for cx in -20..20 {
            for cz in -20..20 {
                let a = slot(7, (cx, cz));
                assert_eq!(a, slot(7, (cx, cz)));
                if let Some(s) = a {
                    found += 1;
                    assert_eq!(cell_of(s.at[0] as f32, s.at[1] as f32), (cx, cz));
                    assert!((HERD_MIN..=HERD_MAX).contains(&s.size));
                    for i in 0..s.size {
                        let o = offset(&s, i);
                        let x = s.at[0] as f32 + o[0];
                        let z = s.at[1] as f32 + o[1];
                        assert_eq!(cell_of(x, z), (cx, cz), "member {i} left its cell");
                    }
                }
            }
        }
        // About a third of the cells hold a herd.
        assert!(
            (1600 * 25 / 100..1600 * 43 / 100).contains(&found),
            "{found}"
        );
    }

    #[test]
    fn other_seeds_put_herds_elsewhere() {
        let a: Vec<_> = (0..64).map(|i| slot(7, (i, 0)).is_some()).collect();
        let b: Vec<_> = (0..64).map(|i| slot(2026, (i, 0)).is_some()).collect();
        assert_ne!(a, b);
    }

    #[test]
    fn most_fleeces_are_cream_and_dusk_is_rare() {
        let mut n = [0u32; 4];
        for cx in 0..60 {
            for cz in 0..60 {
                let s = Slot {
                    cell: (cx, cz),
                    at: [0, 0],
                    size: 4,
                    salt: mix(cx as u64 * 977 + cz as u64),
                };
                for i in 0..4 {
                    n[fleece(&s, i) as usize] += 1;
                }
            }
        }
        assert!(n[Fleece::Cream as usize] > n[Fleece::Grey as usize] * 2);
        assert!(n[Fleece::Dusk as usize] * 10 < n[Fleece::Cream as usize]);
        assert!(n[Fleece::Dusk as usize] > 0);
    }
}
