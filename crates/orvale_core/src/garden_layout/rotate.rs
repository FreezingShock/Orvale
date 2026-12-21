//! Turning a finished building (21 Dec 2026). Every building is written facing south (+z); a building with a facing
//! other than south is the same function read through a quarter turn: the offset is turned into the building's own
//! frame, and the direction-bearing blocks it returns (stairs, ladders, logs) are turned back into the world's.
use super::*;
use crate::fence_gates::Gate;
use crate::signs::Sign;
use crate::trapdoors::Trap;
use terrane_core::bed::Bed;
use terrane_core::door::Door;
use terrane_core::model::Dir;

/// Which way a building's front (its local +z) faces in the world.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Facing {
    South,
    East,
    North,
    West,
}

impl Facing {
    /// The world step of the building's local +z (its front).
    pub(super) const fn front(self) -> (i32, i32) {
        match self {
            Facing::South => (0, 1),
            Facing::East => (1, 0),
            Facing::North => (0, -1),
            Facing::West => (-1, 0),
        }
    }

    /// World offset -> offset in the building's own frame.
    pub(super) fn to_local(self, dx: i32, dz: i32) -> (i32, i32) {
        let (zx, zz) = self.front();
        (dx * zz - dz * zx, dx * zx + dz * zz)
    }

    /// Building's own frame -> world offset (the inverse of `to_local`).
    pub(super) const fn to_world(self, lx: i32, lz: i32) -> (i32, i32) {
        let (zx, zz) = self.front();
        (lx * zz + lz * zx, -lx * zx + lz * zz)
    }

    /// The world direction (as a step) of a local direction given as a step.
    fn turn_step(self, (lx, lz): (i32, i32)) -> (i32, i32) {
        self.to_world(lx, lz)
    }

    fn odd(self) -> bool {
        matches!(self, Facing::East | Facing::West)
    }
}

fn step_of(word: &str) -> Option<(i32, i32)> {
    Some(match word {
        "south" | "s" => (0, 1),
        "north" | "n" => (0, -1),
        "east" | "e" => (1, 0),
        "west" | "w" => (-1, 0),
        _ => return None,
    })
}

/// The block `name` (written for a south-facing building) as it stands in a building that faces `f`.
pub(super) fn turn_name(name: &'static str, f: Facing) -> &'static str {
    if f == Facing::South {
        return name;
    }
    thread_local! {
        static MEMO: std::cell::RefCell<std::collections::HashMap<(&'static str, u8), &'static str>> =
            std::cell::RefCell::new(std::collections::HashMap::new());
    }
    let key = (name, f as u8);
    if let Some(n) = MEMO.with(|m| m.borrow().get(&key).copied()) {
        return n;
    }
    let out: &'static str = match turned(name, f) {
        Some(s) => Box::leak(s.into_boxed_str()),
        None => name,
    };
    MEMO.with(|m| m.borrow_mut().insert(key, out));
    out
}

fn dir_of_step(s: (i32, i32)) -> Dir {
    match s {
        (1, 0) => Dir::East,
        (-1, 0) => Dir::West,
        (0, 1) => Dir::South,
        _ => Dir::North,
    }
}

fn turn_dir(d: Dir, f: Facing) -> Dir {
    let [x, z] = d.step();
    dir_of_step(f.turn_step((x, z)))
}

fn word(d: Dir) -> &'static str {
    match d {
        Dir::East => "east",
        Dir::West => "west",
        Dir::South => "south",
        Dir::North => "north",
    }
}

/// The turned name, if the block has a direction at all.
fn turned(name: &str, f: Facing) -> Option<String> {
    // Beams of every wood: `<log>_x` runs along x, `<log>_z` along z; a quarter turn swaps them.
    if f.odd() {
        for (_, x, z) in crate::blocks::AXIS_LOGS {
            if name == x {
                return Some(z.into());
            }
            if name == z {
                return Some(x.into());
            }
        }
    }
    match name {
        "chain_wall_e" => return Some(format!("chain_wall_{}", letter(f.turn_step((1, 0))))),
        "chain_wall_w" => return Some(format!("chain_wall_{}", letter(f.turn_step((-1, 0))))),
        "chain_wall_s" => return Some(format!("chain_wall_{}", letter(f.turn_step((0, 1))))),
        "chain_wall_n" => return Some(format!("chain_wall_{}", letter(f.turn_step((0, -1))))),
        "torch_wall_e" => return Some(format!("torch_wall_{}", letter(f.turn_step((1, 0))))),
        "torch_wall_w" => return Some(format!("torch_wall_{}", letter(f.turn_step((-1, 0))))),
        "torch_wall_s" => return Some(format!("torch_wall_{}", letter(f.turn_step((0, 1))))),
        "torch_wall_n" => return Some(format!("torch_wall_{}", letter(f.turn_step((0, -1))))),
        "lantern_wall_e" => return Some(format!("lantern_wall_{}", letter(f.turn_step((1, 0))))),
        "lantern_wall_w" => return Some(format!("lantern_wall_{}", letter(f.turn_step((-1, 0))))),
        "lantern_wall_s" => return Some(format!("lantern_wall_{}", letter(f.turn_step((0, 1))))),
        "lantern_wall_n" => return Some(format!("lantern_wall_{}", letter(f.turn_step((0, -1))))),
        "ladder" => return Some(ladder(f.turn_step((0, -1))).into()),
        "ladder_wall_e" => return Some(ladder(f.turn_step((1, 0))).into()),
        "ladder_wall_s" => return Some(ladder(f.turn_step((0, 1))).into()),
        "ladder_wall_w" => return Some(ladder(f.turn_step((-1, 0))).into()),
        _ => {}
    }
    // Stairs: `<material>_stair_<dir>` with an optional `_top`.
    let (stem, top) = match name.strip_suffix("_top") {
        Some(s) => (s, "_top"),
        None => (name, ""),
    };
    for d in Dir::ALL {
        if let Some(base) = stem.strip_suffix(&format!("_{}", word(d))) {
            if base.ends_with("_stair") {
                return Some(format!("{base}_{}{top}", word(turn_dir(d, f))));
            }
        }
    }
    // Doors: `<wood>_door` (shape 0) or `<wood>_door_<n>`.
    if let Some((wood, n)) = split_shape(name, "_door") {
        let d = Door::from_index(n)?;
        let t = Door::new(turn_dir(d.edge, f), turn_dir(d.toward, f))?;
        return Some(shaped(wood, "_door", t.index()));
    }
    // Trapdoors: `<wood>_trapdoor[_n]`, n = open * 8 + top * 4 + the side the hinge is on.
    if let Some((wood, n)) = split_shape(name, "_trapdoor") {
        let t = Trap::from_index(n);
        let t = Trap {
            side: turn_dir(t.side, f),
            ..t
        };
        return Some(shaped(wood, "_trapdoor", t.index()));
    }
    // Fence gates: `<wood>_fence_gate[_n]`. A shut gate only swaps its axis; an open one also moves its leaf side.
    if let Some((wood, n)) = split_shape(name, "_fence_gate") {
        let g = Gate::from_index(n);
        let t = if g.open {
            // The leaf stands at this edge of the cell; turn that edge.
            let edge = match (g.z_axis, g.side_low) {
                (true, true) => Dir::West,
                (true, false) => Dir::East,
                (false, true) => Dir::North,
                (false, false) => Dir::South,
            };
            let e = turn_dir(edge, f);
            Gate {
                open: true,
                z_axis: matches!(e, Dir::West | Dir::East),
                side_low: matches!(e, Dir::West | Dir::North),
            }
        } else {
            Gate {
                z_axis: g.z_axis != f.odd(),
                ..g
            }
        };
        return Some(shaped(wood, "_fence_gate", t.index()));
    }
    // Signs: `<wood>_sign[_n]`; the stored side (writing side for a standing sign, wall side for a wall sign) turns.
    if let Some((wood, n)) = split_shape(name, "_sign") {
        let sg = Sign::from_index(n);
        let t = Sign {
            side: turn_dir(sg.side, f),
            ..sg
        };
        return Some(shaped(wood, "_sign", t.index()));
    }
    // Beds: `<colour>_bed` or `<colour>_bed_<n>`; the head stays the head.
    if let Some((colour, n)) = split_shape(name, "_bed") {
        let b = Bed::from_index(n)?;
        let t = Bed {
            facing: turn_dir(b.facing, f),
            head: b.head,
        };
        return Some(shaped(colour, "_bed", t.index()));
    }
    // Storage and workstation blocks face south unless suffixed `_w`, `_n` or `_e`.
    for base in [
        "chest",
        "chest_open",
        "furnace",
        "furnace_lit",
        "barrel",
        "barrel_open",
        "compost_bin",
        "blast_furnace",
        "smoker",
        "cutting_board",
        "whetwheel",
        "lectern",
        "loom",
        "fletching_bench",
        "stone_saw",
        "map_table",
    ] {
        let local = if name == base {
            Dir::South
        } else if let Some(sfx) = name.strip_prefix(base).and_then(|r| r.strip_prefix('_')) {
            match sfx {
                "e" => Dir::East,
                "w" => Dir::West,
                "n" => Dir::North,
                _ => continue,
            }
        } else {
            continue;
        };
        return Some(match turn_dir(local, f) {
            Dir::South => base.to_string(),
            Dir::East => format!("{base}_e"),
            Dir::West => format!("{base}_w"),
            Dir::North => format!("{base}_n"),
        });
    }
    None
}

/// `wood_door_4` -> ("wood", 4); `wood_door` -> ("wood", 0).
fn split_shape<'a>(name: &'a str, kind: &str) -> Option<(&'a str, usize)> {
    if let Some(w) = name.strip_suffix(kind) {
        return Some((w, 0));
    }
    let i = name.rfind(kind)?;
    let n: usize = name[i + kind.len()..].strip_prefix('_')?.parse().ok()?;
    Some((&name[..i], n))
}

fn shaped(base: &str, kind: &str, n: usize) -> String {
    if n == 0 {
        format!("{base}{kind}")
    } else {
        format!("{base}{kind}_{n}")
    }
}

fn letter(s: (i32, i32)) -> &'static str {
    match s {
        (1, 0) => "e",
        (-1, 0) => "w",
        (0, 1) => "s",
        _ => "n",
    }
}

fn ladder(s: (i32, i32)) -> &'static str {
    match s {
        (0, -1) => "ladder",
        (1, 0) => "ladder_wall_e",
        (0, 1) => "ladder_wall_s",
        _ => "ladder_wall_w",
    }
}

/// A cell turned from a south-facing building into one facing `f`.
pub(super) fn turn_cell(c: Cell, f: Facing) -> Cell {
    match c {
        Cell::Block(n) => Cell::Block(turn_name(n, f)),
        other => other,
    }
}

/// Which way a building's front should turn: toward the nearest path, avenue or plaza, looking out from its levelled
/// site along the four axes (south on a tie). The result is written into `BUILDINGS`; the `facings` audit test checks it.
pub(super) fn find_facing(b: &Building) -> Facing {
    let mut best = (i32::MAX, Facing::South);
    for f in [Facing::South, Facing::East, Facing::North, Facing::West] {
        let (sx, sz) = f.front();
        let mut d = b.r as i32 + 2;
        while d < b.r as i32 + 48 {
            let (x, z) = (b.x + sx * d, b.z + sz * d);
            if column(x, z).is_none() {
                break;
            }
            if is_walkway(x, z) {
                if d < best.0 {
                    best = (d, f);
                }
                break;
            }
            d += 1;
        }
    }
    best.1
}

/// A site's front, found by its centre (a const lookup in `BUILDINGS`).
pub(super) const fn face_at(sx: i32, sz: i32) -> Facing {
    let mut i = 0;
    while i < BUILDINGS.len() {
        if BUILDINGS[i].x == sx && BUILDINGS[i].z == sz {
            return BUILDINGS[i].face;
        }
        i += 1;
    }
    Facing::South
}

/// The world column of the point (`lx`, `lz`) of the building's own frame, for the building centred at (`sx`, `sz`).
pub const fn world_col(sx: i32, sz: i32, lx: i32, lz: i32) -> [i32; 2] {
    let (wx, wz) = face_at(sx, sz).to_world(lx, lz);
    [sx + wx, sz + wz]
}

/// A step or direction of the building's own frame, turned into the world's.
pub const fn world_step(sx: i32, sz: i32, lx: i32, lz: i32) -> [i32; 2] {
    let (wx, wz) = face_at(sx, sz).to_world(lx, lz);
    [wx, wz]
}

#[cfg(test)]
mod tests {
    use super::super::buildings::{cell_for, ground_for, Kind, BUILDINGS};
    use super::*;
    use std::collections::{HashSet, VecDeque};

    const ALL: [Facing; 4] = [Facing::South, Facing::East, Facing::North, Facing::West];

    /// Each house's door, job block(s) and bed head, in the building's own frame (door cell inside the south door).
    fn homes(kind: Kind) -> Option<((i32, i32), Vec<(i32, i32)>, Vec<(i32, i32)>)> {
        use super::super::{fletcher as f, grower_homestead as g, study as s, weaver as w};
        Some(match kind {
            Kind::Study => (
                (0, 3),
                vec![(0, s::LECTERN_DZ)],
                vec![(s::BED_DX, s::BED_HEAD_DZ)],
            ),
            Kind::Weaver => ((0, 3), vec![w::LOOM], vec![w::BED_HEAD]),
            Kind::Fletcher => (
                (0, 3),
                vec![(f::BENCH[0], f::BENCH[1])],
                vec![(f::BED_HEAD[0], f::BED_HEAD[1])],
            ),
            Kind::GrowerHome => (
                (0, 4),
                g::BINS.iter().map(|p| (p[0], p[1])).collect(),
                g::BED_HEADS.iter().map(|p| (p[0], p[1])).collect(),
            ),
            Kind::Cookhouse => ((0, 2), vec![(-1, -2)], vec![(3, -1)]),
            _ => return None,
        })
    }

    /// Every building, turned each of the four ways, keeps its door open and its bed and job block reachable.
    #[test]
    fn every_site_turns_all_four_ways() {
        for b in BUILDINGS {
            let Some((door, jobs, beds)) = homes(b.kind) else {
                continue;
            };
            for f in ALL {
                let tag = format!("{:?} at ({}, {}) facing {f:?}", b.kind as u8, b.x, b.z);
                // Local (lx, lz) -> the world offset the layout reads, then its blocks.
                let at = |l: (i32, i32), dy: i32| {
                    let (wx, wz) = f.to_world(l.0, l.1);
                    cell_for(b, f, wx, dy, wz)
                };
                let floor = |l: (i32, i32)| {
                    let (wx, wz) = f.to_world(l.0, l.1);
                    ground_for(b, f, wx, wz)
                };
                // A door block is walked through (it opens); so are crops and open air.
                let clear = |c: Option<Cell>| match c {
                    None | Some(Cell::Air | Cell::Crop(..)) => true,
                    Some(Cell::Block(n)) => n.contains("door"),
                    _ => false,
                };
                let open = |l: (i32, i32)| {
                    floor(l).is_some_and(|c| c != Cell::Air && c != Cell::Block("water"))
                        && clear(at(l, 1))
                        && clear(at(l, 2))
                };
                assert!(open(door), "{tag}: door blocked");
                // Flood the floor from the door, inside the site's circle.
                let mut seen = HashSet::from([door]);
                let mut q = VecDeque::from([door]);
                while let Some((x, z)) = q.pop_front() {
                    for (sx, sz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        let n = (x + sx, z + sz);
                        if (n.0 * n.0 + n.1 * n.1) as f64 <= b.r * b.r
                            && !seen.contains(&n)
                            && open(n)
                        {
                            seen.insert(n);
                            q.push_back(n);
                        }
                    }
                }
                let beside = |l: (i32, i32)| {
                    [(1, 0), (-1, 0), (0, 1), (0, -1)]
                        .iter()
                        .any(|(sx, sz)| seen.contains(&(l.0 + sx, l.1 + sz)))
                };
                for j in &jobs {
                    assert!(
                        matches!(at(*j, 1), Some(Cell::Block(_))),
                        "{tag}: no job block at {j:?}"
                    );
                    assert!(beside(*j), "{tag}: job block {j:?} unreachable");
                }
                for h in &beds {
                    match at(*h, 1) {
                        Some(Cell::Block(n)) => {
                            assert!(n.contains("bed"), "{tag}: {n} at bed {h:?}")
                        }
                        other => panic!("{tag}: no bed at {h:?}: {other:?}"),
                    }
                    assert!(beside(*h), "{tag}: bed {h:?} unreachable");
                }
            }
        }
    }

    /// The villagers' worlds columns follow the same turn as the blocks.
    #[test]
    fn world_helpers_follow_the_facing() {
        for f in ALL {
            for (x, z) in [(3, -2), (-4, 5), (0, 0)] {
                let (wx, wz) = f.to_world(x, z);
                assert_eq!(f.to_local(wx, wz), (x, z));
            }
        }
    }
}
