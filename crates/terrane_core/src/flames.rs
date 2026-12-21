//! Flame points of props: where a prop burns (a candle's wick, later a torch or a campfire), so the app can throw a
//! flicker, embers and smoke there without knowing what the prop is.
//!
//! The game registers the table once, before the world is meshed (`register`), as (prop id, points) pairs. Points are
//! in block units from the prop's cell corner, as the prop is drawn with no placement. A prop with no entry has no
//! flames. Pure data, no dependencies, no graphics.
use std::sync::OnceLock;

static TABLE: OnceLock<Vec<Vec<[f32; 3]>>> = OnceLock::new();

/// Sets the table: each prop id's flame points. A second call changes nothing (the first table stays).
pub fn register(entries: Vec<(u32, Vec<[f32; 3]>)>) {
    let mut t: Vec<Vec<[f32; 3]>> = Vec::new();
    for (prop, points) in entries {
        let i = prop as usize;
        if t.len() <= i {
            t.resize(i + 1, Vec::new());
        }
        t[i] = points;
    }
    let _ = TABLE.set(t);
}

/// The flame points of prop `prop`: empty when it has none or nothing is registered.
#[inline]
pub fn of(prop: u32) -> &'static [[f32; 3]] {
    TABLE
        .get()
        .and_then(|t| t.get(prop as usize))
        .map_or(&[], |v| v.as_slice())
}

/// Whether any prop has flames, so a caller can skip its scan when none do.
pub fn any() -> bool {
    TABLE.get().is_some_and(|t| t.iter().any(|v| !v.is_empty()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_props_have_no_flames() {
        // The table is process-wide; this test only reads ids no game registers in core tests.
        assert!(of(u32::MAX).is_empty());
    }
}
