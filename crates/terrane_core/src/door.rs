//! Door geometry and rules, with no block ids in it. A door is a thin slab hung on one edge of a cell. Its whole state is
//! the slab's `edge` and the way its handle end points (`toward`, perpendicular to the edge): 8 shapes. Open and closed
//! are the same 8 shapes, because a door swings 90 degrees about its hinge corner and the only other place it can lie
//! inside the cell is the swapped shape. So `toggle` is a pure swap that undoes itself: it cannot desync however fast
//! it is spammed. The two halves of a door share a shape; a cell is the top half when the cell below is a door too.
//! Which blocks are doors, and which id carries which shape, is the game's table (`Door::index` / `from_index`).
use crate::model::Dir;

/// Slab thickness in blocks.
pub const THICK: f32 = 4.0 / 16.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Door {
    /// The cell edge the slab lies against.
    pub edge: Dir,
    /// The end of the slab that holds the handle (the hinge is the opposite end). Perpendicular to `edge`.
    pub toward: Dir,
}

fn dir_index(d: Dir) -> usize {
    Dir::ALL.iter().position(|&x| x == d).unwrap()
}

fn perpendicular(a: Dir, b: Dir) -> bool {
    let (p, q) = (a.step(), b.step());
    p[0] * q[0] + p[1] * q[1] == 0
}

impl Door {
    pub const COUNT: usize = 8;

    pub fn new(edge: Dir, toward: Dir) -> Option<Door> {
        perpendicular(edge, toward).then_some(Door { edge, toward })
    }

    /// 0..8: the edge (4) times which of its two ends holds the handle.
    pub fn index(self) -> usize {
        let a = dir_index(self.edge);
        let b = Dir::ALL
            .iter()
            .filter(|&&d| perpendicular(self.edge, d))
            .position(|&d| d == self.toward)
            .unwrap();
        a * 2 + b
    }

    pub fn from_index(i: usize) -> Option<Door> {
        let edge = *Dir::ALL.get(i / 2)?;
        let toward = *Dir::ALL
            .iter()
            .filter(|&&d| perpendicular(edge, d))
            .nth(i % 2)?;
        Some(Door { edge, toward })
    }

    /// Swing about the hinge: the slab moves to the hinge's side edge and the handle end points the way the slab lay.
    pub fn toggled(self) -> Door {
        Door {
            edge: self.toward.opposite(),
            toward: self.edge.opposite(),
        }
    }

    /// The slab's box in block units from the cell corner, `[min x, y, z, max x, y, z]`, full height of one half.
    pub fn bounds(self) -> [f32; 6] {
        let [x, z] = self.edge.step();
        let (lo, hi) = (0.0, 1.0);
        let t = THICK;
        let (x0, x1) = match x {
            1 => (1.0 - t, hi),
            -1 => (lo, t),
            _ => (lo, hi),
        };
        let (z0, z1) = match z {
            1 => (1.0 - t, hi),
            -1 => (lo, t),
            _ => (lo, hi),
        };
        [x0, 0.0, z0, x1, 1.0, z1]
    }

    /// The shapes of the neighbour that pairs with this one as a double door, as (cell offset in x and z, its shape),
    /// one entry for each reading of this door as closed. The caller toggles a neighbour only when its block is a
    /// door of exactly that shape, so both leaves are in the same phase.
    pub fn partners(self) -> [([i32; 2], Door); 2] {
        let pair = |closed: Door| {
            (
                closed.toward.step(),
                Door {
                    edge: closed.edge,
                    toward: closed.toward.opposite(),
                },
            )
        };
        let a = pair(self);
        let t = self.toggled();
        let (off, mate) = pair(t);
        // The neighbour is seen in the same phase as this door, so its shape is the mate's swing.
        [a, (off, mate.toggled())]
    }

    /// The shape a new door takes: it lies on the edge facing back toward the player and hangs from the side the
    /// aim is nearer to. `look` is the player's look (x, z used); `frac` is where on the cell's edge the click fell
    /// along the right-hand axis, 0 to 1 (use 0.5 when unknown). A closed door of the same edge beside it that has
    /// its handle toward the new cell makes the new door its mirror, so the pair meets in the middle.
    pub fn placed(look: [f32; 3], frac: f32, neighbour_toward: impl Fn(Dir) -> bool) -> Door {
        let edge = if look[0].abs() > look[2].abs() {
            if look[0] > 0.0 {
                Dir::West
            } else {
                Dir::East
            }
        } else if look[2] > 0.0 {
            Dir::North
        } else {
            Dir::South
        };
        let ends: Vec<Dir> = Dir::ALL
            .iter()
            .copied()
            .filter(|&d| perpendicular(edge, d))
            .collect();
        // A door beside this cell whose handle points here: take the end that points at it, so ours points back.
        for &e in &ends {
            if neighbour_toward(e) {
                return Door { edge, toward: e };
            }
        }
        // Hinge on the side the aim is nearer: handle toward the far end.
        let right = ends[0];
        let toward = if frac < 0.5 { right } else { right.opposite() };
        Door { edge, toward }
    }
}

/// Whether two cell-relative boxes overlap, so a door closing onto the player can be let through.
pub fn overlaps(a: [f32; 6], b: [f32; 6]) -> bool {
    (0..3).all(|i| a[i] < b[i + 3] && b[i] < a[i + 3])
}

/// A door whose slab overlaps the player's box (in the same cell frame) is not solid to them, so a door that shuts on
/// the player never traps or shoves them: they walk out through it and it is solid again once they have left.
pub fn solid_to(player: [f32; 6], door: Door) -> bool {
    !overlaps(player, door.bounds())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eight_shapes_round_trip() {
        let all: Vec<Door> = (0..8).map(|i| Door::from_index(i).unwrap()).collect();
        for (i, d) in all.iter().enumerate() {
            assert_eq!(d.index(), i);
            assert!(perpendicular(d.edge, d.toward));
        }
        assert_eq!(
            all.iter().collect::<std::collections::HashSet<_>>().len(),
            8
        );
    }

    #[test]
    fn toggling_is_a_swap_that_undoes_itself() {
        for i in 0..8 {
            let d = Door::from_index(i).unwrap();
            assert_ne!(d.toggled(), d);
            assert_eq!(d.toggled().toggled(), d);
        }
    }

    #[test]
    fn the_hinge_corner_stays_put() {
        // Closed on the north edge, handle east: the hinge is the north-west corner. Open: west edge, handle south.
        let d = Door::new(Dir::North, Dir::East).unwrap();
        assert_eq!(d.toggled(), Door::new(Dir::West, Dir::South).unwrap());
    }

    #[test]
    fn double_doors_pair_and_mirror() {
        let left = Door::new(Dir::North, Dir::East).unwrap();
        // Closed: the partner is the cell to the east, mirrored.
        let [(off, mate), _] = left.partners();
        assert_eq!(off, [1, 0]);
        assert_eq!(mate, Door::new(Dir::North, Dir::West).unwrap());
        // The mate sees us the same way, so pairing is symmetric in both phases.
        for d in (0..8).map(|i| Door::from_index(i).unwrap()) {
            for (off, m) in d.partners() {
                let back = m.partners();
                assert!(
                    back.iter()
                        .any(|(o, x)| *x == d && *o == [-off[0], -off[1]]),
                    "{d:?}"
                );
            }
        }
    }

    #[test]
    fn a_door_that_shuts_on_the_player_lets_them_out() {
        let d = Door::new(Dir::North, Dir::East).unwrap();
        let inside = [0.4, 0.0, 0.05, 0.6, 1.8, 0.25];
        assert!(!solid_to(inside, d));
        assert!(solid_to([0.4, 0.0, 0.5, 0.6, 1.8, 0.7], d));
    }

    #[test]
    fn placing_picks_the_edge_facing_the_player_and_mirrors_a_neighbour() {
        let d = Door::placed([0.0, 0.0, 1.0], 0.2, |_| false);
        assert_eq!(d.edge, Dir::North);
        let m = Door::placed([0.0, 0.0, 1.0], 0.2, |e| e == Dir::East);
        assert_eq!(m.toward, Dir::East);
    }
}
