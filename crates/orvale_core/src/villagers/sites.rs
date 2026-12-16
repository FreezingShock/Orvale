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
/// Crop blocks (cell and whether ripe) and barrels, for the Growers (`crops_near`, `barrels_near`).
static CROPS: Mutex<Option<HashMap<[i32; 3], bool>>> = Mutex::new(None);
static BARRELS: Mutex<Option<std::collections::HashSet<[i32; 3]>>> = Mutex::new(None);
/// Gaps in a crop row: a bare tillable or tilled cell with air above and crops on two or more sides, in the same chunk.
static GAPS: Mutex<Option<std::collections::HashSet<[i32; 3]>>> = Mutex::new(None);
static FIELD_COUNT: AtomicUsize = AtomicUsize::new(0);

/// Whether `block` is a crop (any stage) or a barrel: what the Growers read.
fn is_field_block(block: BlockId) -> bool {
    crate::farming::crop_stage(block).is_some() || crate::barrel::is_barrel(block)
}

fn note_field(block: BlockId, cell: [i32; 3]) {
    if let Some(stage) = crate::farming::crop_stage(block) {
        CROPS
            .lock()
            .unwrap()
            .get_or_insert_with(HashMap::new)
            .insert(cell, stage >= crate::crops::RIPE);
    } else if crate::barrel::is_barrel(block) {
        BARRELS
            .lock()
            .unwrap()
            .get_or_insert_with(Default::default)
            .insert(cell);
    }
    FIELD_COUNT.fetch_add(1, Ordering::Relaxed);
}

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
    let outside = |c: &[i32; 3]| (0..3).any(|i| c[i] < lo[i] || c[i] >= lo[i] + size);
    let mut left = 0;
    if let Some(m) = CROPS.lock().unwrap().as_mut() {
        m.retain(|c, _| outside(c));
        left += m.len();
    }
    if let Some(m) = BARRELS.lock().unwrap().as_mut() {
        m.retain(outside);
        left += m.len();
    }
    if let Some(m) = GAPS.lock().unwrap().as_mut() {
        m.retain(outside);
    }
    FIELD_COUNT.store(left, Ordering::Relaxed);
}

/// Notes the job blocks of a freshly built chunk whose lowest corner is `lo`. A chunk with no job block in its palette
/// is skipped without reading a cell; one that had some and has none now (a broken block) is cleared.
pub fn note_chunk(lo: [i32; 3], chunk: &terrane_core::chunk::Chunk) {
    use terrane_core::chunk::idx;
    use terrane_core::CS;
    let cs = CS as i32;
    let interesting: Vec<BlockId> = chunk
        .palette
        .iter()
        .copied()
        .filter(|&b| is_station(b) || is_field_block(b))
        .collect();
    if interesting.is_empty() {
        if any() || FIELD_COUNT.load(Ordering::Relaxed) > 0 {
            forget_box(lo, cs);
        }
        return;
    }
    forget_box(lo, cs);
    for ly in 0..CS {
        for lz in 0..CS {
            for lx in 0..CS {
                let b = chunk.get(idx(lx, ly, lz));
                if !interesting.contains(&b) {
                    continue;
                }
                let cell = [lo[0] + lx as i32, lo[1] + ly as i32, lo[2] + lz as i32];
                // A barrel is both: the Angler's job block and the Growers' store.
                if is_station(b) {
                    note(b, cell);
                }
                if is_field_block(b) {
                    note_field(b, cell);
                }
            }
        }
    }
    note_gaps(lo, chunk);
}

/// Finds the gaps of a crop row in `chunk`: the cells beside crops where a crop is missing. A chunk with no crop
/// has none.
fn note_gaps(lo: [i32; 3], chunk: &terrane_core::chunk::Chunk) {
    use terrane_core::chunk::idx;
    use terrane_core::CS;
    let crops: Vec<[i32; 3]> = CROPS
        .lock()
        .unwrap()
        .as_ref()
        .map(|m| {
            m.keys()
                .copied()
                .filter(|c| (0..3).all(|i| c[i] >= lo[i] && c[i] < lo[i] + CS as i32))
                .collect()
        })
        .unwrap_or_default();
    if crops.is_empty() {
        return;
    }
    let local = |c: [i32; 3]| {
        let l = [c[0] - lo[0], c[1] - lo[1], c[2] - lo[2]];
        (0..3)
            .all(|i| l[i] >= 0 && l[i] < CS as i32)
            .then(|| [l[0] as usize, l[1] as usize, l[2] as usize])
    };
    let mut found = Vec::new();
    for c in &crops {
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let n = [c[0] + dx, c[1], c[2] + dz];
            if crops.contains(&n) || found.contains(&n) {
                continue;
            }
            let (Some(l), Some(g)) = (local(n), local([n[0], n[1] - 1, n[2]])) else {
                continue;
            };
            if chunk.get(idx(l[0], l[1], l[2])) != terrane_core::block::AIR {
                continue;
            }
            let ground = chunk.get(idx(g[0], g[1], g[2]));
            let ok = crate::farming::is_tilled(ground)
                || crate::blocks::def(ground).is_some_and(|d| crate::farming::tillable(d.name));
            let sides = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .filter(|(ax, az)| crops.contains(&[n[0] + ax, n[1], n[2] + az]))
                .count();
            if ok && sides >= 2 {
                found.push(n);
            }
        }
    }
    if !found.is_empty() {
        GAPS.lock()
            .unwrap()
            .get_or_insert_with(Default::default)
            .extend(found);
        FIELD_COUNT.fetch_add(1, Ordering::Relaxed);
    }
}

/// Forgets `cell` (its block broke).
pub fn forget(cell: [i32; 3]) {
    if FIELD_COUNT.load(Ordering::Relaxed) > 0 {
        if let Some(m) = CROPS.lock().unwrap().as_mut() {
            m.remove(&cell);
        }
        if let Some(m) = BARRELS.lock().unwrap().as_mut() {
            m.remove(&cell);
        }
        if let Some(m) = GAPS.lock().unwrap().as_mut() {
            m.remove(&cell);
        }
    }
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
    *CROPS.lock().unwrap() = None;
    *GAPS.lock().unwrap() = None;
    *BARRELS.lock().unwrap() = None;
    FIELD_COUNT.store(0, Ordering::Relaxed);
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

/// The crop blocks within `radius` blocks (horizontally) of `at`, each with whether it is ripe.
pub fn crops_near(at: [f32; 3], radius: f32) -> Vec<([i32; 3], bool)> {
    if FIELD_COUNT.load(Ordering::Relaxed) == 0 {
        return Vec::new();
    }
    let g = CROPS.lock().unwrap();
    g.as_ref()
        .map(|m| {
            m.iter()
                .filter(|(c, _)| within(c, at, radius))
                .map(|(c, r)| (*c, *r))
                .collect()
        })
        .unwrap_or_default()
}

/// The gaps in crop rows within `radius` blocks (horizontally) of `at`: where a Grower tills and replants.
pub fn gaps_near(at: [f32; 3], radius: f32) -> Vec<[i32; 3]> {
    if FIELD_COUNT.load(Ordering::Relaxed) == 0 {
        return Vec::new();
    }
    let g = GAPS.lock().unwrap();
    g.as_ref()
        .map(|m| {
            m.iter()
                .filter(|c| within(c, at, radius))
                .copied()
                .collect()
        })
        .unwrap_or_default()
}

/// The barrels within `radius` blocks (horizontally) of `at`.
pub fn barrels_near(at: [f32; 3], radius: f32) -> Vec<[i32; 3]> {
    if FIELD_COUNT.load(Ordering::Relaxed) == 0 {
        return Vec::new();
    }
    let g = BARRELS.lock().unwrap();
    g.as_ref()
        .map(|m| {
            m.iter()
                .filter(|c| within(c, at, radius))
                .copied()
                .collect()
        })
        .unwrap_or_default()
}

fn within(c: &[i32; 3], at: [f32; 3], radius: f32) -> bool {
    let (dx, dz) = (c[0] as f32 + 0.5 - at[0], c[2] as f32 + 0.5 - at[2]);
    dx * dx + dz * dz <= radius * radius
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

    #[test]
    fn a_built_chunk_notes_its_crops_barrels_and_gaps() {
        use terrane_core::chunk::{idx, Chunk};
        let air = terrane_core::block::AIR;
        let barrel = crate::blocks::REGISTRY.id_of("barrel_e").unwrap();
        let wheat = crate::farming::crop_block(crate::crops::Crop::Wheat, 7).unwrap();
        let wet = crate::farming::tilled_for(true);
        let mut c = Chunk::uniform(air);
        c.set(idx(2, 5, 2), barrel);
        for x in [6, 8] {
            c.set(idx(x, 4, 2), wet);
            c.set(idx(x, 5, 2), wheat);
        }
        // A tilled but bare cell between the two crops: a gap.
        c.set(idx(7, 4, 2), wet);
        let lo = [96000, 0, 96000];
        note_chunk(lo, &c);
        let at = [96000.0, 5.0, 96000.0];
        assert_eq!(barrels_near(at, 40.0), vec![[96002, 5, 96002]]);
        assert_eq!(crops_near(at, 40.0).len(), 2);
        assert_eq!(gaps_near(at, 40.0), vec![[96007, 5, 96002]]);
    }
}
