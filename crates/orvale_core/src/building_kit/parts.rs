//! Small parts that every house reuses: a window, a door frame, a chimney, a dormer. Each is a pure function of local
//! coordinates, so a house picks where the part goes and the part decides what is in each cell. Local axes: `lx`
//! runs along the wall, `ly` up from the part's base, `depth` outward from the wall face (0 = the wall's own cell).
use super::Piece;
use terrane_core::model::Dir;

/// A window `w` wide and `h` tall, its lower-left cell at (0, 0): glass panes, a sloping stair sill one below
/// (`ly == -1`) and a lintel block one above (`ly == h`). Walls elsewhere stay as the building left them. `out` is
/// the side the wall faces.
pub fn window(
    lx: i32,
    ly: i32,
    w: i32,
    h: i32,
    out: Dir,
    sill_base: &'static str,
    lintel: &'static str,
) -> Option<Piece> {
    if !(0..w).contains(&lx) {
        return None;
    }
    if (0..h).contains(&ly) {
        return Some(Piece::Block("glass_pane"));
    }
    if ly == -1 {
        // A bottom stair whose low step faces out is a sloping ledge, not a plank in the wall.
        return Some(Piece::Stair {
            base: sill_base,
            facing: out,
            top: false,
        });
    }
    (ly == h).then_some(Piece::Block(lintel))
}

/// What a full window set adds around the glass (see [`window_set`]).
#[derive(Clone, Copy, Debug)]
pub struct WindowStyle {
    /// Stair material of the sloping sill (`blocks::STAIR_BASES`).
    pub sill_base: &'static str,
    /// The lintel block above the glass.
    pub lintel: &'static str,
    /// A frame block on each side of the glass (and the lintel across it), such as a log post.
    pub frame: Option<&'static str>,
    /// Plank base of open trapdoor shutters hung outside beside the glass (`blocks::TRAPDOORS` key, e.g. `"plank"`).
    pub shutters: Option<&'static str>,
    /// A flower box outside under the glass: a full plank block with this potted plant on it (`"potted_poppy"`).
    pub pot: Option<&'static str>,
}

/// The open trapdoor of plank base `base` hinged on the `side` of its cell (bottom half).
fn shutter(base: &str, side: Dir) -> Option<&'static str> {
    let row = crate::blocks::TRAPDOORS.iter().find(|(b, _)| *b == base)?;
    Some(
        row.1[crate::trapdoors::Trap {
            open: true,
            top: false,
            side,
        }
        .index()],
    )
}

/// A whole window in one part: glass, frame, sloping sill, lintel, and optionally shutters and a flower box. `lx` runs
/// along the wall from the glass's left edge, `ly` up from its bottom row, and `ld` out from the wall: 0 is the wall
/// plane, 1 the cell just outside it. `out` is the side the wall faces, so the same call builds the window in every
/// facing (a trapdoor's hinge is always the wall side, `out.opposite()`). The parts outside the wall (`ld == 1`) are
/// off by default because each must stand on something; the audit in `garden_layout` still insists the lowest block of
/// every column touches the ground, so use them where a plinth or a porch gives them a column.
pub fn window_set(
    lx: i32,
    ly: i32,
    ld: i32,
    w: i32,
    h: i32,
    out: Dir,
    st: &WindowStyle,
) -> Option<Piece> {
    match ld {
        0 => {
            if let Some(frame) = st.frame {
                if (lx == -1 || lx == w) && (0..h).contains(&ly) {
                    return Some(Piece::Block(frame));
                }
                if (-1..=w).contains(&lx) && ly == h {
                    return Some(Piece::Block(frame));
                }
            }
            window(lx, ly, w, h, out, st.sill_base, st.lintel)
        }
        1 => {
            if (lx == -1 || lx == w) && (0..h).contains(&ly) {
                return shutter(st.shutters?, out.opposite()).map(Piece::Block);
            }
            if (0..w).contains(&lx) {
                if ly == -1 && st.pot.is_some() {
                    return Some(Piece::Block("plank"));
                }
                if ly == 0 {
                    return st.pot.map(Piece::Block);
                }
            }
            None
        }
        _ => None,
    }
}

/// The door block of a wood (`oak`, `spruce`, `dark_oak`, `birch`) for the shape `0..8` (BUILDING.md section 2).
pub fn door_name(wood: &str, shape: u8) -> Option<&'static str> {
    macro_rules! doors {
        ($($w:literal),*) => {
            match (wood, shape) {
                $(
                    ($w, 0) => concat!($w, "_door"),
                    ($w, 1) => concat!($w, "_door_1"),
                    ($w, 2) => concat!($w, "_door_2"),
                    ($w, 3) => concat!($w, "_door_3"),
                    ($w, 4) => concat!($w, "_door_4"),
                    ($w, 5) => concat!($w, "_door_5"),
                    ($w, 6) => concat!($w, "_door_6"),
                    ($w, 7) => concat!($w, "_door_7"),
                )*
                _ => return None,
            }
        };
    }
    Some(doors!("oak", "spruce", "dark_oak", "birch"))
}

/// Door shape for a slab lying against the wall's outer face: edge * 2 (E, W, S, N), the handle on the first side.
pub fn door_shape(out: Dir) -> u8 {
    match out {
        Dir::East => 0,
        Dir::West => 2,
        Dir::South => 4,
        Dir::North => 6,
    }
}

/// A one-wide door frame: the door in the two cells at `lx == 0`, a post on each side, a lintel across the top at
/// `ly == 2`. `out` is the side the wall faces (a front door in a south wall has `out == South`).
pub fn door_frame(
    lx: i32,
    ly: i32,
    out: Dir,
    wood: &str,
    post: &'static str,
    lintel: &'static str,
) -> Option<Piece> {
    match (lx, ly) {
        (0, 0 | 1) => door_name(wood, door_shape(out)).map(Piece::Block),
        (0, 2) => Some(Piece::Block(lintel)),
        (-1 | 1, 0..=2) => Some(Piece::Block(post)),
        _ => None,
    }
}

/// The furnace block (lit) whose mouth faces `mouth`: the hearth of a chimney.
pub fn hearth_name(mouth: Dir) -> &'static str {
    match mouth {
        Dir::South => "furnace_lit",
        Dir::West => "furnace_lit_w",
        Dir::North => "furnace_lit_n",
        Dir::East => "furnace_lit_e",
    }
}

/// A chimney stack on one column, from `base_dy` (the hearth, if any) to `top_dy` (a stone slab cap). The stack is
/// stone brick with the odd mossy block, so it never reads as one flat grey. Run it through the roof ridge or gable
/// wall; the cells it takes are the building's to clear. `hx`, `hy`, `hz` are the column's offsets (they seed the
/// weathering).
pub fn chimney(
    hx: i32,
    hy: i32,
    hz: i32,
    base_dy: i32,
    top_dy: i32,
    hearth: Option<Dir>,
) -> Option<Piece> {
    if hy < base_dy || hy > top_dy {
        return None;
    }
    if hy == top_dy {
        return Some(Piece::Block("stone_brick_slab"));
    }
    if hy == base_dy {
        if let Some(mouth) = hearth {
            return Some(Piece::Block(hearth_name(mouth)));
        }
    }
    Some(Piece::Block(match super::mix(hx, hy, hz) {
        0..=79 => "stone_brick",
        _ => "mossy_stone_brick",
    }))
}

/// A three-wide dormer standing on a roof slope: `lx` -1..=1 across, `ly` 0 the face (glass in the middle, wall
/// block either side), `ly` 1 a stair cap whose low step faces `out`, and `depth` -1 at `ly` 0 a niche of air cut
/// behind the face so the window opens into the room. The caller places the face on a roof cell.
pub fn dormer(
    lx: i32,
    ly: i32,
    depth: i32,
    out: Dir,
    wall: &'static str,
    cap: &'static str,
) -> Option<Piece> {
    if !(-1..=1).contains(&lx) {
        return None;
    }
    match (depth, ly) {
        (0, 0) => Some(Piece::Block(if lx == 0 { "glass" } else { wall })),
        (0, 1) => Some(Piece::Stair {
            base: cap,
            facing: out,
            top: false,
        }),
        (-1, 0) => Some(Piece::Air),
        _ => None,
    }
}
