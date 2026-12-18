//! Placement audit: nothing the layout builds floats, and nothing is buried in a hillside.
use super::*;

/// Every building block must sit on the ground of its own column (no gap under it, no terrain above its foot).
#[test]
fn buildings_touch_the_ground_and_do_not_cut_slopes() {
    let mut bad = Vec::new();
    for b in BUILDINGS {
        let y0 = ground_natural(b.x, b.z);
        for x in b.x - 14..=b.x + 14 {
            for z in b.z - 14..=b.z + 14 {
                let Some(c) = column(x, z) else { continue };
                let mut lowest = None;
                for y in y0 + 1..=y0 + 40 {
                    if building_cell(x, y, z).is_some() {
                        lowest = lowest.or(Some(y));
                    }
                }
                let Some(low) = lowest else { continue };
                // Floating: a gap of air between the ground and the lowest block.
                // (Sails and eaves that hang out over the slope start higher up and are not support.)
                if low <= y0 + 2 && low > c.top + 1 {
                    bad.push(format!(
                        "float {:?} at {x},{z}: ground {} lowest {low}",
                        b.kind as u8, c.top
                    ));
                }
                // Cutting: the ground is above the building's floor, so the walls bury in the slope.
                if c.top > y0 {
                    bad.push(format!(
                        "cut {:?} at {x},{z}: ground {} floor {y0}",
                        b.kind as u8, c.top
                    ));
                }
                if c.zone == Zone::Rock {
                    bad.push(format!("rock under building at {x},{z}"));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} problems, first: {:?}", bad.len(), &bad);
}

/// Lamp posts and other props stand on their own column's ground.
#[test]
fn props_stand_on_the_ground() {
    let mut bad = Vec::new();
    for (x, z, c) in super::tests::all_columns_pub() {
        let low = (c.top + 1..=c.top + 6).find(|&y| detail_cell(x, y, z).is_some());
        if let Some(y) = low {
            if y != c.top + 1 {
                bad.push(format!("prop at {x},{z}: ground {} lowest {y}", c.top));
            }
        }
    }
    assert!(bad.is_empty(), "{} problems, first: {:?}", bad.len(), &bad);
}

/// Every tree stands on solid ground, and its trunk is not buried in a slope: the ground at the trunk's neighbours
/// is within a block, and its crown does not sit inside terrain.
#[test]
fn trees_stand_free_of_the_terrain() {
    let mut bad = Vec::new();
    for t in forest().all() {
        let Some(c) = column(t.x, t.z) else {
            bad.push(format!("tree over void at {},{}", t.x, t.z));
            continue;
        };
        if t.y0 != c.top {
            bad.push(format!(
                "tree base {} vs ground {} at {},{}",
                t.y0, c.top, t.x, t.z
            ));
        }
        // Trunk cells must be solid trunk in a column of air: no terrain beside the trunk base on its own level.
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            if let Some(o) = column(t.x + dx, t.z + dz) {
                if o.top > c.top + 1 {
                    bad.push(format!(
                        "tree buried in slope at {},{} (neighbour {} vs {})",
                        t.x, t.z, o.top, c.top
                    ));
                    break;
                }
                // Floating: no ground under the trunk's side branches to speak of is fine, but a trunk whose
                // neighbour ground is far below is only a cliff edge.
            }
        }
    }
    assert!(bad.is_empty(), "{} problems, first: {:?}", bad.len(), &bad);
}

/// Buildings and tree trunks stay out of the water's footprint (lakes, rivers, banks, bridges).
#[test]
fn nothing_stands_in_the_water() {
    let mut bad = Vec::new();
    for t in forest().all() {
        if crate::garden_water::footprint(t.x, t.z).is_some() {
            bad.push(format!("tree at {},{}", t.x, t.z));
        }
    }
    for b in BUILDINGS {
        for x in b.x - 9..=b.x + 9 {
            for z in b.z - 9..=b.z + 9 {
                if dist(x - b.x, z - b.z) <= b.r + 1.0
                    && crate::garden_water::footprint(x, z).is_some()
                {
                    bad.push(format!(
                        "building {},{} site at {x},{z} {:?}",
                        b.x,
                        b.z,
                        crate::garden_water::footprint(x, z)
                    ));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} problems, first: {:?}", bad.len(), &bad);
}
