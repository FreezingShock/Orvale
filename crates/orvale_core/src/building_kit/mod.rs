//! The shared kit of building parts (docs/world/BUILDING.md section 11): a gable roof with its undersides built in,
//! windows, door frames, chimneys and dormers. The kit is geometry only. It answers "what piece stands in this cell"
//! with a [`Piece`] (a block name, a stair with a facing, a door, air) and knows nothing about block ids or world
//! cells, so the Garden turns a piece into a `garden_layout::Cell` (`garden_layout::kit::cell`) and the home-world
//! village turns the same piece into a `BlockId`. A fix to a roof or a window lands here once.
//!
//! Every part is a pure function of integer offsets, so every machine builds the same house. Parts that face a way
//! take a `terrane_core::model::Dir`, and the tests run each one in all four facings.
pub mod gable;
pub mod parts;

pub use gable::{Gable, Ridge};
use terrane_core::model::Dir;

/// What a part puts in one cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    /// Carve air (a niche, a doorway).
    Air,
    /// A plain registry block by name.
    Block(&'static str),
    /// A stair of material `base` (a name in `blocks::STAIR_BASES`). `facing` is the side of its low front step;
    /// `top` is upside down (its full slab hangs in the top half).
    Stair {
        base: &'static str,
        facing: Dir,
        top: bool,
    },
}

impl Piece {
    /// The registry block name of this piece, or `None` for air (or a stair material that has no stair block).
    pub fn name(self) -> Option<&'static str> {
        match self {
            Piece::Air => None,
            Piece::Block(n) => Some(n),
            Piece::Stair { base, facing, top } => crate::stairs::stair_name(base, facing, top),
        }
    }
}

/// A stable hash of a cell in 0..100 (weathering and variation).
pub fn mix(x: i32, y: i32, z: i32) -> i32 {
    (x.wrapping_mul(73_856_093) ^ y.wrapping_mul(83_492_791) ^ z.wrapping_mul(19_349_663))
        .rem_euclid(100)
}

/// The lower-case name of a side.
pub(crate) fn dir_name(d: Dir) -> &'static str {
    match d {
        Dir::East => "east",
        Dir::West => "west",
        Dir::South => "south",
        Dir::North => "north",
    }
}

#[cfg(test)]
mod tests;
