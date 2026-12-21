//! `Gable`: a pitched roof of stairs over a rectangle of wall, with a ridge, an overhang and the upside-down stairs
//! under every step already built in (BUILDING.md section 3, mistakes 1 and 2).
//!
//! Frame of reference: the walls stand on the footprint `x0..=x1` by `z0..=z1` (inclusive offsets from the site
//! centre). The first roof row, the eave, is at `eave_dy`, the cell just above the wall top. The roof rises one block
//! for every block in from the outer edge, so a 45 degree slope reads as stairs. The ridge runs along `ridge`; the
//! slope is across it.
//!
//! The roof answers [`Gable::at`] for the cells that are roof or under it; **walls win**: a building asks its own wall
//! first and falls back to the gable (`wall(..).or_else(|| gable.at(..))`). [`Gable::gable_end`] says which cells of
//! the two end walls fill the triangle under the roof, so a building does not hand-write its gable wall.
use super::{dir_name, Piece};
use terrane_core::model::Dir;

/// The way the ridge runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ridge {
    /// Ridge along x; the slopes face north and south.
    AlongX,
    /// Ridge along z; the slopes face east and west.
    AlongZ,
}

/// A gable roof. Build one as a `const` next to the building and call [`Gable::at`] from its cell function.
#[derive(Clone, Copy, Debug)]
pub struct Gable {
    /// The wall footprint, inclusive: `[x0, x1, z0, z1]`.
    pub footprint: [i32; 4],
    pub ridge: Ridge,
    /// The dy of the eave row (one above the wall top).
    pub eave_dy: i32,
    /// Blocks the roof overhangs the long walls (the eaves). 1 on a house, 2 only on a large hall.
    pub eave_over: i32,
    /// Blocks the roof overhangs the gable ends.
    pub end_over: i32,
    /// Stair material of the slope (a `blocks::STAIR_BASES` name), e.g. `"thatch"`.
    pub roof: &'static str,
    /// Stair material of the outermost row (the drip edge), e.g. a dark `"spruce_plank"` under thatch. Same as
    /// `roof` for no contrast.
    pub drip: &'static str,
    /// The block along the ridge (odd widths only; an even width meets in a peak of two stairs).
    pub ridge_block: &'static str,
}

impl Gable {
    /// `(a, e, a0, a1, e0, e1)`: the position across and along the ridge, and the footprint's span on each axis.
    fn frame(&self, dx: i32, dz: i32) -> (i32, i32, i32, i32, i32, i32) {
        let [x0, x1, z0, z1] = self.footprint;
        match self.ridge {
            Ridge::AlongX => (dz, dx, z0, z1, x0, x1),
            Ridge::AlongZ => (dx, dz, x0, x1, z0, z1),
        }
    }

    /// Rows in from the outer edge (0 at the drip edge) of the column across the ridge at `a`, or `None` outside.
    fn rows_in(&self, a: i32, a0: i32, a1: i32) -> Option<i32> {
        let (lo, hi) = (a0 - self.eave_over, a1 + self.eave_over);
        (lo..=hi).contains(&a).then(|| (a - lo).min(hi - a))
    }

    /// Which way the low step of the stair at across-position `a` faces (toward the nearer eave).
    fn low_side(&self, a: i32, a0: i32, a1: i32) -> Dir {
        let near_start = a - a0 <= a1 - a;
        match (self.ridge, near_start) {
            (Ridge::AlongX, true) => Dir::North,
            (Ridge::AlongX, false) => Dir::South,
            (Ridge::AlongZ, true) => Dir::West,
            (Ridge::AlongZ, false) => Dir::East,
        }
    }

    fn along_reach(&self, e: i32, e0: i32, e1: i32) -> bool {
        (e0 - self.end_over..=e1 + self.end_over).contains(&e)
    }

    /// The dy of the roof surface over the column (dx, dz), or `None` outside the roof.
    pub fn roof_dy(&self, dx: i32, dz: i32) -> Option<i32> {
        let (a, e, a0, a1, e0, e1) = self.frame(dx, dz);
        if !self.along_reach(e, e0, e1) {
            return None;
        }
        self.rows_in(a, a0, a1).map(|t| self.eave_dy + t)
    }

    /// The highest roof cell's dy (the ridge).
    pub fn peak_dy(&self) -> i32 {
        let [x0, x1, z0, z1] = self.footprint;
        let w = match self.ridge {
            Ridge::AlongX => z1 - z0 + 1,
            Ridge::AlongZ => x1 - x0 + 1,
        } + 2 * self.eave_over;
        self.eave_dy + (w - 1) / 2
    }

    /// The cell box that holds the roof and its eaves: `[x0, x1, z0, z1]`, for a site radius that stays honest.
    pub fn reach(&self) -> [i32; 4] {
        let [x0, x1, z0, z1] = self.footprint;
        let (eo, no) = (self.eave_over, self.end_over);
        match self.ridge {
            Ridge::AlongX => [x0 - no, x1 + no, z0 - eo, z1 + eo],
            Ridge::AlongZ => [x0 - eo, x1 + eo, z0 - no, z1 + no],
        }
    }

    /// The roof piece, or the upside-down twin under it, at this cell. `None` where the roof has nothing.
    ///
    /// Each stair above the drip edge has the opposite-facing `_top` twin in the cell below, over the gable overhang
    /// too, so the roof reads full from inside and below. The drip edge has none, so the eaves stay one course thick.
    /// Where the ridge sticks out past an end wall, a bracket stands under it ([`Gable::bracket_at`]).
    pub fn at(&self, dx: i32, dy: i32, dz: i32) -> Option<Piece> {
        let (a, e, a0, a1, e0, e1) = self.frame(dx, dz);
        if !self.along_reach(e, e0, e1) {
            return None;
        }
        let t = self.rows_in(a, a0, a1)?;
        let top = self.eave_dy + t;
        let width = a1 - a0 + 1 + 2 * self.eave_over;
        let ridge_row = width % 2 == 1 && t == (width - 1) / 2;
        if dy == top {
            if ridge_row {
                return Some(Piece::Block(self.ridge_block));
            }
            return Some(Piece::Stair {
                base: if t == 0 { self.drip } else { self.roof },
                facing: self.low_side(a, a0, a1),
                top: false,
            });
        }
        if dy + 1 == top && !ridge_row && t >= 1 {
            return Some(Piece::Stair {
                base: self.roof,
                facing: self.low_side(a, a0, a1).opposite(),
                top: true,
            });
        }
        self.bracket_at(dx, dy, dz)
    }

    /// The upside-down stair under the ridge beam's overhanging end, its back against the gable wall, so the beam
    /// does not read as floating (Nate, 21 Dec). One at each end, in the first cell out from the wall. `None` anywhere
    /// else, and for a roof with no ridge row (an even width) or no gable overhang.
    pub fn bracket_at(&self, dx: i32, dy: i32, dz: i32) -> Option<Piece> {
        let (a, e, a0, a1, e0, e1) = self.frame(dx, dz);
        let width = a1 - a0 + 1 + 2 * self.eave_over;
        let under_ridge = width % 2 == 1
            && self.rows_in(a, a0, a1) == Some((width - 1) / 2)
            && dy + 1 == self.peak_dy();
        if !under_ridge || self.end_over < 1 || (e != e0 - 1 && e != e1 + 1) {
            return None;
        }
        let out = match self.ridge {
            Ridge::AlongX => Dir::East,
            Ridge::AlongZ => Dir::South,
        };
        Some(self.bracket(if e > e1 { out } else { out.opposite() }))
    }

    /// The bracket stair for a gable end that faces `out`, for a building that draws its own beam end.
    pub fn bracket(&self, out: Dir) -> Piece {
        Piece::Stair {
            base: self.drip,
            facing: out,
            top: true,
        }
    }

    /// True for a cell of an end wall (the walls the ridge points at) that fills the triangle under the roof.
    /// Place your gable wall material there. Cells at and below the wall top (`dy < eave_dy`) are the wall's own.
    pub fn gable_end(&self, dx: i32, dy: i32, dz: i32) -> bool {
        let (a, e, a0, a1, e0, e1) = self.frame(dx, dz);
        if e != e0 && e != e1 {
            return false;
        }
        let Some(t) = self.rows_in(a, a0, a1) else {
            return false;
        };
        if a < a0 || a > a1 || dy < self.eave_dy {
            return false;
        }
        let width = a1 - a0 + 1 + 2 * self.eave_over;
        let ridge_row = width % 2 == 1 && t == (width - 1) / 2;
        let top = self.eave_dy + t;
        dy < if ridge_row { top } else { top - 1 }
    }

    /// A name for the stair row's facing in tests and logs.
    pub fn describe(&self) -> String {
        format!(
            "{} gable, footprint {:?}, eave dy {}, {} {} overhang, {}",
            dir_name(self.low_side(self.footprint[0], self.footprint[0], self.footprint[1])),
            self.footprint,
            self.eave_dy,
            self.eave_over,
            self.end_over,
            self.roof
        )
    }
}
