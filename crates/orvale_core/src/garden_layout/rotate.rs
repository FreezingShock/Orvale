//! Turning a finished building (21 Dec 2026). Every building is written facing south (+z); a building with a facing
//! other than south is the same function read through a quarter turn: the offset is turned into the building's own
//! frame, and the direction-bearing blocks it returns (stairs, ladders, logs) are turned back into the world's.
use super::*;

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
    fn front(self) -> (i32, i32) {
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
    pub(super) fn to_world(self, lx: i32, lz: i32) -> (i32, i32) {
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
    match name {
        "trunk_x" if f.odd() => return "trunk_z",
        "trunk_z" if f.odd() => return "trunk_x",
        "ladder" => return ladder(f.turn_step((0, -1))),
        "ladder_wall_e" => return ladder(f.turn_step((1, 0))),
        "ladder_wall_s" => return ladder(f.turn_step((0, 1))),
        "ladder_wall_w" => return ladder(f.turn_step((-1, 0))),
        _ => {}
    }
    // `..._north_top` is the upside-down stair: turn the direction, keep the top.
    if let Some(stem) = name.strip_suffix("_top") {
        for w in ["south", "north", "east", "west"] {
            if let Some(base) = stem.strip_suffix(&format!("_{w}")) {
                let s = f.turn_step(step_of(w).unwrap());
                return stair(&format!("{base}_top"), s);
            }
        }
    }
    if let Some(base) = name.strip_suffix("_south") {
        return stair(base, f.turn_step((0, 1)));
    }
    if let Some(base) = name.strip_suffix("_north") {
        return stair(base, f.turn_step((0, -1)));
    }
    if let Some(base) = name.strip_suffix("_east") {
        return stair(base, f.turn_step((1, 0)));
    }
    if let Some(base) = name.strip_suffix("_west") {
        return stair(base, f.turn_step((-1, 0)));
    }
    name
}

fn ladder(s: (i32, i32)) -> &'static str {
    match s {
        (0, -1) => "ladder",
        (1, 0) => "ladder_wall_e",
        (0, 1) => "ladder_wall_s",
        _ => "ladder_wall_w",
    }
}

fn stair(base: &str, s: (i32, i32)) -> &'static str {
    let dir = match s {
        (0, 1) => 0,
        (0, -1) => 1,
        (1, 0) => 2,
        _ => 3,
    };
    let (plain, top) = match base.strip_suffix("_top") {
        Some(b) => (b, true),
        None => (base, false),
    };
    const T: [[&str; 4]; 2] = [
        [
            "thatch_stair_south",
            "thatch_stair_north",
            "thatch_stair_east",
            "thatch_stair_west",
        ],
        [
            "thatch_stair_south_top",
            "thatch_stair_north_top",
            "thatch_stair_east_top",
            "thatch_stair_west_top",
        ],
    ];
    const P: [[&str; 4]; 2] = [
        [
            "plank_stair_south",
            "plank_stair_north",
            "plank_stair_east",
            "plank_stair_west",
        ],
        [
            "plank_stair_south_top",
            "plank_stair_north_top",
            "plank_stair_east_top",
            "plank_stair_west_top",
        ],
    ];
    const SP: [[&str; 4]; 2] = [
        [
            "spruce_plank_stair_south",
            "spruce_plank_stair_north",
            "spruce_plank_stair_east",
            "spruce_plank_stair_west",
        ],
        [
            "spruce_plank_stair_south_top",
            "spruce_plank_stair_north_top",
            "spruce_plank_stair_east_top",
            "spruce_plank_stair_west_top",
        ],
    ];
    let t = top as usize;
    match plain {
        "thatch_stair" => T[t][dir],
        "plank_stair" => P[t][dir],
        "spruce_plank_stair" => SP[t][dir],
        _ => unreachable!("turn_name: no turned form of {base}"),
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
