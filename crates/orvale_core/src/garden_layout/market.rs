//! The plaza market stall (21 Dec 2026): a timber stall with a striped wool awning by the avenue, its
//! counter facing the portal. The keeper stands behind the counter and buys crops for Hearth Marks and sells seeds and a
//! little decor (`villagers::trade::STALL`, `garden::Role::Stall`). Everything is a pure function of the offset in the
//! stall's own frame (`dx` across the front, `dz` toward the customer, `dy` above the floor), built facing south like
//! the rest of the Garden and turned by the site's facing (`buildings.rs`). The site's origin comes from the Garden
//! site plan (`docs/game/GARDEN_SITE_PLAN.md`); only `X`, `Z` and the site's `Facing` move when the plan does.
use super::Cell;

/// The site's centre in the world.
pub const X: i32 = -14;
pub const Z: i32 = 170;
/// The site's radius: the awning (3 either side), the apron in front and the back shelf, plus one.
pub const R: f64 = 6.0;
/// Where the keeper stands, behind the counter (own frame).
pub const KEEPER: (i32, i32) = (0, -1);
/// The counter's row (own frame): customers stand at `dz` 2.
pub const COUNTER_DZ: i32 = 1;

fn b(name: &'static str) -> Option<Cell> {
    Some(Cell::Block(name))
}

/// The floor: planks under the awning, a cobbled apron in front of the counter, packed earth round them.
pub(super) fn ground(dx: i32, dz: i32) -> Cell {
    Cell::Block(if dx.abs() <= 3 && (-2..=1).contains(&dz) {
        "plank"
    } else if dx.abs() <= 3 && (2..=4).contains(&dz) {
        "cobble"
    } else {
        "path"
    })
}

/// The awning stripe over column `dx`: red and white, alternating.
fn stripe(dx: i32) -> &'static str {
    if dx.rem_euclid(2) == 0 {
        "red_wool"
    } else {
        "white_wool"
    }
}

pub(super) fn cell(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    let ax = dx.abs();
    if ax > 4 || !(-3..=4).contains(&dz) {
        return None;
    }
    // ---- Four corner posts of spruce log, the front pair a block in front of the counter.
    if ax == 3 && (dz == -2 || dz == 2) && (1..=3).contains(&dy) {
        return b("spruce_log");
    }
    // ---- The awning: striped wool over the whole floor, its front edge a course of plank stairs (low step out).
    if dy == 4 && ax <= 3 && (-2..=2).contains(&dz) {
        return b(stripe(dx));
    }
    if dy == 4 && ax <= 3 && dz == 3 {
        return b("spruce_plank_stair_south");
    }
    // A back rail of plank slabs on the awning so it reads as a lean-to roof, with the stripes left showing in front.
    if dy == 5 && ax <= 3 && dz == -2 {
        return b("spruce_plank_slab");
    }
    // ---- The counter: a plank row with a stone-brick foot, and the goods on top.
    if dz == COUNTER_DZ && ax <= 3 {
        return match dy {
            1 => b(if ax == 3 { "spruce_plank" } else { "plank" }),
            2 => match dx {
                -2 => b("hay_bale"),
                -1 => b("potted_lavender"),
                1 => b("potted_poppy"),
                2 => b("barley_bale"),
                _ => None,
            },
            _ => None,
        };
    }
    // ---- The back shelf: a low plank wall with a lantern at each end, and a bale each side of the keeper.
    if dz == -2 && ax <= 2 {
        return match dy {
            1 | 2 => b(if ax == 2 { "hay_bale" } else { "spruce_plank" }),
            3 if ax == 2 => b("lantern"),
            _ => None,
        };
    }
    // A hanging lantern from the awning over each end of the counter.
    if dy == 3 && dz == 0 && ax == 2 {
        return b("lantern_hanging");
    }
    // A planter on each front post's foot: a full plank block under a potted flower (never a bare flower on a plank).
    if ax == 3 && dz == 3 {
        return match dy {
            1 => b("plank"),
            2 => b(if dx > 0 { "potted_poppy" } else { "potted_buttercup" }),
            _ => None,
        };
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_keeper_has_room_and_the_counter_is_in_front() {
        for dy in 1..=3 {
            assert_eq!(cell(KEEPER.0, dy, KEEPER.1), None, "keeper cell dy {dy}");
        }
        assert_eq!(cell(0, 1, COUNTER_DZ), Some(Cell::Block("plank")));
        // Customers' cell in front of the counter is open to the awning.
        for dy in 1..=3 {
            assert_eq!(cell(0, dy, COUNTER_DZ + 1), None);
        }
        assert_eq!(cell(0, 4, 0), Some(Cell::Block("red_wool")));
        assert!(matches!(ground(0, 3), Cell::Block("cobble")));
    }
}
