//! Bed geometry and rules, with no block ids in it. A bed lies flat across two cells: the foot, where it was placed,
//! and the head, one cell further the way the player faced. Its whole state is that facing and which half a cell is:
//! 8 shapes. Both halves name each other, so a break of either takes the pair. Sleeping, the night and the respawn
//! point are the game's rules; this file only knows the shape, where a sleeper's eye lies and which cells to stand in.
//! Which blocks are beds, and which id carries which shape, is the game's table (`Bed::index` / `from_index`).
use crate::model::Dir;

/// The top of the mattress and blanket, in blocks: what the body stands on and the aim meets.
pub const HEIGHT: f32 = 9.0 / 16.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Bed {
    /// The way from the foot to the head (the way the player looked when placing it).
    pub facing: Dir,
    /// Whether this cell is the head half (the pillow end).
    pub head: bool,
}

fn dir_index(d: Dir) -> usize {
    Dir::ALL.iter().position(|&x| x == d).unwrap()
}

impl Bed {
    pub const COUNT: usize = 8;

    /// 0..8: the facing (in `Dir::ALL` order) times the half, foot first.
    pub fn index(self) -> usize {
        dir_index(self.facing) * 2 + self.head as usize
    }

    pub fn from_index(i: usize) -> Option<Bed> {
        Some(Bed {
            facing: *Dir::ALL.get(i / 2)?,
            head: i % 2 == 1,
        })
    }

    /// The offset in x and z from this half to the other one.
    pub fn to_other(self) -> [i32; 2] {
        let [x, z] = self.facing.step();
        if self.head {
            [-x, -z]
        } else {
            [x, z]
        }
    }

    /// The same bed's other half.
    pub fn other(self) -> Bed {
        Bed {
            head: !self.head,
            ..self
        }
    }

    /// The cell of the foot half, given this half's cell.
    pub fn foot_cell(self, cell: [i32; 3]) -> [i32; 3] {
        if self.head {
            let [dx, dz] = self.to_other();
            [cell[0] + dx, cell[1], cell[2] + dz]
        } else {
            cell
        }
    }

    /// The facing a new bed takes: the axis the player looks along most, away from them.
    pub fn placed(look: [f32; 3]) -> Dir {
        if look[0].abs() > look[2].abs() {
            if look[0] > 0.0 {
                Dir::East
            } else {
                Dir::West
            }
        } else if look[2] > 0.0 {
            Dir::South
        } else {
            Dir::North
        }
    }

    /// The box of one half in block units from the cell corner, `[min x, y, z, max x, y, z]`.
    pub fn bounds() -> [f32; 6] {
        [0.0, 0.0, 0.0, 1.0, HEIGHT, 1.0]
    }
}

/// Where a sleeper's eye lies on the bed whose foot is at `foot`: on the pillow, a little above the blanket, looking
/// down the bed toward the foot and a little up. Returns the eye and the yaw and pitch (yaw is `atan2(z, x)` of the
/// look, pitch up from level), in the convention the player's view uses.
pub fn rest_pose(foot: [i32; 3], facing: Dir) -> ([f32; 3], f32, f32) {
    let [fx, fz] = facing.step();
    // The head cell's middle, pushed toward the headboard so the eye sits on the pillow.
    let cx = foot[0] as f32 + 0.5 + fx as f32 * 1.22;
    let cz = foot[2] as f32 + 0.5 + fz as f32 * 1.22;
    let eye = [cx, foot[1] as f32 + HEIGHT + 0.24, cz];
    let yaw = (-fz as f32).atan2(-fx as f32);
    (eye, yaw, 0.21)
}

/// The cells beside a bed a waking sleeper may stand in, best first: the two long sides of the head, then of the foot,
/// then past the foot, then past the head, all level with the bed. The caller takes the first whose two cells are open
/// and whose floor holds them.
pub fn stand_cells(foot: [i32; 3], facing: Dir) -> Vec<[i32; 3]> {
    let [fx, fz] = facing.step();
    // The right-hand side of the bed, seen from the foot: a quarter turn of the facing.
    let (rx, rz) = (-fz, fx);
    let head = [foot[0] + fx, foot[1], foot[2] + fz];
    let at = |c: [i32; 3], dx: i32, dz: i32| [c[0] + dx, c[1], c[2] + dz];
    vec![
        at(head, rx, rz),
        at(head, -rx, -rz),
        at(foot, rx, rz),
        at(foot, -rx, -rz),
        at(foot, -fx, -fz),
        at(head, fx, fz),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eight_shapes_round_trip() {
        for i in 0..Bed::COUNT {
            assert_eq!(Bed::from_index(i).unwrap().index(), i);
        }
        assert!(Bed::from_index(8).is_none());
    }

    #[test]
    fn each_half_points_at_the_other() {
        for i in 0..Bed::COUNT {
            let b = Bed::from_index(i).unwrap();
            let [dx, dz] = b.to_other();
            let [bx, bz] = b.other().to_other();
            assert_eq!((dx + bx, dz + bz), (0, 0));
            assert_eq!(b.other().other(), b);
            // From either half, the foot cell is the same.
            let cell = [4, 7, -3];
            let other = [cell[0] + dx, cell[1], cell[2] + dz];
            assert_eq!(b.foot_cell(cell), b.other().foot_cell(other));
        }
    }

    #[test]
    fn a_bed_faces_away_from_the_player() {
        assert_eq!(Bed::placed([0.1, -0.5, 0.9]), Dir::South);
        assert_eq!(Bed::placed([-0.9, 0.0, 0.2]), Dir::West);
        let head = Bed {
            facing: Dir::South,
            head: false,
        }
        .to_other();
        assert_eq!(head, [0, 1]);
    }

    #[test]
    fn the_sleeper_looks_down_the_bed_from_the_pillow() {
        let (eye, yaw, pitch) = rest_pose([0, 10, 0], Dir::East);
        // The eye is over the head cell (x 1..2) and looks west, back toward the foot.
        assert!(eye[0] > 1.5 && eye[0] < 2.0, "{eye:?}");
        assert!((yaw.cos() + 1.0).abs() < 1e-5 && yaw.sin().abs() < 1e-5);
        assert!(eye[1] > 10.0 + HEIGHT && pitch > 0.0);
    }

    #[test]
    fn stand_cells_are_beside_the_bed_and_never_in_it() {
        for d in Dir::ALL {
            let foot = [0, 5, 0];
            let [fx, fz] = d.step();
            let head = [fx, 5, fz];
            let cells = stand_cells(foot, d);
            assert_eq!(cells.len(), 6);
            for c in cells {
                assert_ne!(c, foot);
                assert_ne!(c, head);
                let near = |b: [i32; 3]| (c[0] - b[0]).abs() + (c[2] - b[2]).abs() == 1;
                assert!(near(foot) || near(head), "{c:?}");
            }
        }
    }
}
