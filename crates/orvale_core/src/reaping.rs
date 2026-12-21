//! Reap (`stats::Stat::Reap`): breaking a ripe crop also cuts the ripe crops joined to it. The search spreads ring by
//! ring: the 8 cells round the broken crop first, then the 8 round each of those, through ripe crops only, until the
//! player's Reap runs out. Pure logic; the world thread does the breaking.
//!
//! Not to be confused with a Grower villager cutting a crop, which the app also calls a reap (`Cmd::Reap`).

use std::collections::HashSet;

/// Reap points that buy one extra crop.
pub const PER_CROP: f32 = 10.0;
/// The most extra crops one break can take, whatever the stat. Keeps a huge Reap from stalling a frame.
pub const MAX_EXTRA: u32 = 512;

/// Extra crops for a Reap total: one per whole `PER_CROP`, and the remainder is the chance of one more (15 = one
/// crop, half the time a second). `roll` is a fresh number in [0, 1).
pub fn extra_crops(reap: f32, roll: f32) -> u32 {
    let n = (reap / PER_CROP).max(0.0);
    let whole = n.floor();
    let chance = if roll < n - whole { 1.0 } else { 0.0 };
    ((whole + chance) as u32).min(MAX_EXTRA)
}

/// Up to `extra` ripe cells joined to `origin` on its own level, nearest ring first, each with its ring number
/// (1 = one of the 8 round the origin). `origin` is never returned. `ripe` answers for one cell.
pub fn spread(
    origin: [i32; 3],
    extra: u32,
    mut ripe: impl FnMut([i32; 3]) -> bool,
) -> Vec<([i32; 3], u32)> {
    let extra = extra.min(MAX_EXTRA) as usize;
    let mut out: Vec<([i32; 3], u32)> = Vec::new();
    if extra == 0 {
        return out;
    }
    let mut seen = HashSet::from([origin]);
    // `out` doubles as the breadth-first queue: cells are expanded in the order they were found.
    let (mut at, mut ring, mut next) = (origin, 0, 0);
    loop {
        for (dx, dz) in AROUND {
            let n = [at[0] + dx, at[1], at[2] + dz];
            if seen.insert(n) && ripe(n) {
                out.push((n, ring + 1));
                if out.len() == extra {
                    return out;
                }
            }
        }
        let Some(&(cell, r)) = out.get(next) else {
            return out;
        };
        (at, ring, next) = (cell, r, next + 1);
    }
}

/// The 8 neighbours, the four that share an edge before the corners.
const AROUND: [(i32, i32); 8] = [
    (1, 0),
    (-1, 0),
    (0, 1),
    (0, -1),
    (1, 1),
    (1, -1),
    (-1, 1),
    (-1, -1),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ten_reap_is_one_crop_and_the_rest_is_a_chance() {
        assert_eq!(extra_crops(0.0, 0.0), 0);
        assert_eq!(extra_crops(10.0, 0.99), 1);
        assert_eq!(extra_crops(15.0, 0.49), 2);
        assert_eq!(extra_crops(15.0, 0.51), 1);
        assert_eq!(extra_crops(1.0e9, 0.0), MAX_EXTRA);
    }

    #[test]
    fn a_new_player_reaps_one_extra_crop() {
        let base = crate::stats::Stat::Reap.base();
        assert_eq!(extra_crops(base, 0.99), 1);
    }

    #[test]
    fn the_search_takes_the_first_ring_before_the_second() {
        let got = spread([0, 5, 0], 24, |_| true);
        assert_eq!(got.len(), 24);
        assert!(got[..8].iter().all(|&(_, r)| r == 1));
        assert!(got[8..].iter().all(|&(_, r)| r == 2));
        assert!(got.iter().all(|&(c, r)| {
            c[1] == 5 && c[0].abs().max(c[2].abs()) == r as i32 && c != [0, 5, 0]
        }));
    }

    #[test]
    fn it_only_spreads_through_ripe_crops() {
        // A row along +x with a gap at x = 3: the two before the gap are cut, the ones past it are not.
        let got = spread([0, 0, 0], 100, |c| c[2] == 0 && c[0] > 0 && c[0] != 3);
        assert_eq!(got, vec![([1, 0, 0], 1), ([2, 0, 0], 2)]);
        assert!(spread([0, 0, 0], 100, |_| false).is_empty());
        assert!(spread([0, 0, 0], 0, |_| true).is_empty());
    }

    #[test]
    fn diagonals_count_as_joined() {
        let got = spread([0, 0, 0], 10, |c| c[0] == c[2] && (1..=3).contains(&c[0]));
        assert_eq!(got.len(), 3);
        assert_eq!(got[2], ([3, 0, 3], 3));
    }
}
