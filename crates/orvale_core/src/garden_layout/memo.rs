//! A small per-thread memory of answers that depend only on (x, z). Building a chunk asks the same columns again for
//! every cell and for every chunk of a stack, and working one out costs several noise lookups.

use std::cell::RefCell;

/// Columns a side of the patch one table remembers: a chunk's 32 and its neighbours, at any level of detail (a coarse
/// chunk steps by a power of two, so its columns share fewer slots and simply hit less).
const SIDE: usize = 64;

/// One table: a slot per (x, z) modulo the patch, overwritten by the newest.
pub(super) struct Memo<T>(RefCell<Vec<Option<(i32, i32, T)>>>);

impl<T: Copy> Memo<T> {
    pub(super) const fn new() -> Self {
        Self(RefCell::new(Vec::new()))
    }

    /// The remembered answer for (`x`, `z`), or `make`'s, which may itself ask this table.
    pub(super) fn get(&self, x: i32, z: i32, make: impl FnOnce() -> T) -> T {
        // The low bits, mixed with the bits a coarse step leaves alone.
        let slot = |v: i32| (v ^ (v >> 6)) as usize % SIDE;
        let i = slot(x) + slot(z) * SIDE;
        if let Some(&Some((mx, mz, v))) = self.0.borrow().get(i) {
            if (mx, mz) == (x, z) {
                return v;
            }
        }
        let v = make();
        let mut table = self.0.borrow_mut();
        if table.is_empty() {
            table.resize_with(SIDE * SIDE, || None);
        }
        table[i] = Some((x, z, v));
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_that_share_a_slot_never_share_an_answer() {
        let memo = Memo::new();
        for round in 0..2 {
            for x in (-300..300).step_by(7) {
                for z in (-300..300).step_by(11) {
                    assert_eq!(memo.get(x, z, || (x, z)), (x, z), "round {round}");
                }
            }
        }
    }

    #[test]
    fn a_remembered_answer_is_not_worked_out_again() {
        let memo = Memo::new();
        assert_eq!(memo.get(3, -4, || 9), 9);
        assert_eq!(memo.get(3, -4, || unreachable!()), 9);
    }
}
