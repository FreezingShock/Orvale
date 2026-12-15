//! Where the job blocks are. The mesher notes every workstation block it meets (`ground::placed_more`), so the
//! village's own stations and any the player built are both known once their chunk has meshed. The app forgets a
//! cell when the block there breaks. Cheap to ask: one atomic read when there are none.
use super::jobs::job_for_block;
use super::Job;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use terrane_core::block::BlockId;

static CELLS: Mutex<Option<HashMap<[i32; 3], Job>>> = Mutex::new(None);
/// Bed heads: the cell of the pillow end and the step (x, z) from the foot to the head.
static BEDS: Mutex<Option<HashMap<[i32; 3], [i32; 2]>>> = Mutex::new(None);
static COUNT: AtomicUsize = AtomicUsize::new(0);

/// Notes `cell` when `block` is a workstation or a bed's head; forgets it when another block stands there now.
pub fn note(block: BlockId, cell: [i32; 3]) {
    if let Some(step) = bed_head(block) {
        BEDS.lock()
            .unwrap()
            .get_or_insert_with(HashMap::new)
            .insert(cell, step);
        return;
    }
    let job = crate::blocks::def(block).and_then(|d| job_for_block(d.name));
    if job.is_none() && COUNT.load(Ordering::Relaxed) == 0 {
        return;
    }
    let mut g = CELLS.lock().unwrap();
    let map = g.get_or_insert_with(HashMap::new);
    match job {
        Some(j) => {
            map.insert(cell, j);
        }
        None => {
            map.remove(&cell);
        }
    }
    COUNT.store(map.len(), Ordering::Relaxed);
}

/// The head step of a bed head block, or None for any other block.
fn bed_head(block: BlockId) -> Option<[i32; 2]> {
    let (_, b) = crate::beds::bed_of(block)?;
    b.head.then(|| b.facing.step())
}

/// The bed heads within `radius` blocks (horizontally) of `at`: cell and the step from foot to head.
pub fn beds_near(at: [f32; 3], radius: f32) -> Vec<([i32; 3], [i32; 2])> {
    let g = BEDS.lock().unwrap();
    let Some(map) = g.as_ref() else {
        return Vec::new();
    };
    map.iter()
        .filter(|(c, _)| {
            let (dx, dz) = (c[0] as f32 + 0.5 - at[0], c[2] as f32 + 0.5 - at[2]);
            dx * dx + dz * dz <= radius * radius
        })
        .map(|(c, d)| (*c, *d))
        .collect()
}

/// Whether `block` is any trade's workstation (a table built once, then one lookup).
pub fn is_station(block: BlockId) -> bool {
    static TABLE: std::sync::OnceLock<Vec<bool>> = std::sync::OnceLock::new();
    let t = TABLE.get_or_init(|| {
        crate::blocks::DEFS
            .iter()
            .map(|d| job_for_block(d.name).is_some())
            .collect()
    });
    t.get(block as usize).copied().unwrap_or(false) || bed_head(block).is_some()
}

/// Whether any job block is known.
pub fn any() -> bool {
    COUNT.load(Ordering::Relaxed) > 0
        || BEDS.lock().unwrap().as_ref().is_some_and(|b| !b.is_empty())
}

/// Forgets every cell in the cube of side `size` from `lo` (a chunk about to be noted again).
pub fn forget_box(lo: [i32; 3], size: i32) {
    let mut g = CELLS.lock().unwrap();
    if let Some(map) = g.as_mut() {
        map.retain(|c, _| (0..3).any(|i| c[i] < lo[i] || c[i] >= lo[i] + size));
        COUNT.store(map.len(), Ordering::Relaxed);
    }
    drop(g);
    if let Some(beds) = BEDS.lock().unwrap().as_mut() {
        beds.retain(|c, _| (0..3).any(|i| c[i] < lo[i] || c[i] >= lo[i] + size));
    }
}

/// Notes the job blocks of a freshly built chunk whose lowest corner is `lo`. A chunk with no job block in its palette
/// is skipped without reading a cell; one that had some and has none now (a broken block) is cleared.
pub fn note_chunk(lo: [i32; 3], chunk: &terrane_core::chunk::Chunk) {
    use terrane_core::chunk::idx;
    use terrane_core::CS;
    let cs = CS as i32;
    if !chunk.palette.iter().any(|&b| is_station(b)) {
        if any() {
            forget_box(lo, cs);
        }
        return;
    }
    forget_box(lo, cs);
    for ly in 0..CS {
        for lz in 0..CS {
            for lx in 0..CS {
                let b = chunk.get(idx(lx, ly, lz));
                if is_station(b) {
                    note(b, [lo[0] + lx as i32, lo[1] + ly as i32, lo[2] + lz as i32]);
                }
            }
        }
    }
}

/// Forgets `cell` (its block broke).
pub fn forget(cell: [i32; 3]) {
    if let Some(beds) = BEDS.lock().unwrap().as_mut() {
        beds.remove(&cell);
    }
    let mut g = CELLS.lock().unwrap();
    if let Some(map) = g.as_mut() {
        map.remove(&cell);
        COUNT.store(map.len(), Ordering::Relaxed);
    }
}

/// Forgets everything (a new world).
pub fn clear() {
    let mut g = CELLS.lock().unwrap();
    *g = None;
    *BEDS.lock().unwrap() = None;
    COUNT.store(0, Ordering::Relaxed);
}

/// The workstations within `radius` blocks (horizontally) of `at`, nearest first is not promised.
pub fn near(at: [f32; 3], radius: f32) -> Vec<([i32; 3], Job)> {
    if COUNT.load(Ordering::Relaxed) == 0 {
        return Vec::new();
    }
    let g = CELLS.lock().unwrap();
    let Some(map) = g.as_ref() else {
        return Vec::new();
    };
    map.iter()
        .filter(|(c, _)| {
            let (dx, dz) = (c[0] as f32 + 0.5 - at[0], c[2] as f32 + 0.5 - at[2]);
            dx * dx + dz * dz <= radius * radius
        })
        .map(|(c, j)| (*c, *j))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_and_forgets() {
        let loom = crate::blocks::REGISTRY.id_of("loom_w").unwrap();
        let stone = crate::blocks::REGISTRY.id_of("stone").unwrap();
        note(loom, [91000, 5, 91000]);
        assert!(near([91000.0, 5.0, 91000.0], 4.0).contains(&([91000, 5, 91000], Job::Weaver)));
        note(stone, [91000, 5, 91000]);
        assert!(!near([91000.0, 5.0, 91000.0], 4.0)
            .iter()
            .any(|(c, _)| *c == [91000, 5, 91000]));
        note(loom, [91002, 5, 91000]);
        forget([91002, 5, 91000]);
        assert!(near([91000.0, 5.0, 91000.0], 4.0).is_empty());
    }
}
