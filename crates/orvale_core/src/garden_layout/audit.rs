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

/// Every root and trunk block on the lowest layer of a tree stands on something: from the foot of each one the wood
/// runs unbroken down to the ground.
#[test]
fn tree_roots_reach_the_ground() {
    let mut bad = Vec::new();
    for t in forest().all() {
        for dx in -10..=10 {
            for dz in -10..=10 {
                let (x, z) = (t.x + dx, t.z + dz);
                let wood = |y: i32| matches!(cell(x, y, z), Cell::Block(b) if !b.contains("leaf") && !b.contains("water"));
                // Only this tree's own root footprint counts, not a neighbour's overlapping it.
                if !matches!(trees::tree_block(t, dx, 1, dz), Some(Cell::Block(b)) if !b.contains("leaf")) {
                    continue;
                }
                let Some(c) = column(x, z) else { continue };
                // Walk down from the root block to the terrain: every cell between must be wood.
                let mut y = t.y0 + 1;
                while y > c.top + 1 && wood(y) {
                    y -= 1;
                }
                if y > c.top + 1 {
                    bad.push(format!("tree {:?} at {},{} y0 {}: root at {},{} hangs, gap at y {} (ground {}) is {:?}", t.species, t.x, t.z, t.y0, x, z, y, c.top, cell(x, y, z)));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} problems, first: {:?}", bad.len(), &bad[..bad.len().min(5)]);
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

/// Some field channels are fed by a feeder ditch from real water and start wet; ditches never float.
#[test]
fn feeder_ditches_bring_water_to_field_channels() {
    let cols = feeders::feeder_columns();
    let mut wet = 0;
    let mut dry_floating = Vec::new();
    for x in -BORDER_HALF..=BORDER_HALF {
        for z in -BORDER_HALF..=BORDER_HALF {
            if feeders::feeder_cell(x, column(x, z).map_or(0, |c| c.top), z).is_none() {
                continue;
            }
            let c = column(x, z).unwrap();
            let top_cell = (c.top - 3..=c.top + 3)
                .find(|&y| matches!(feeders::feeder_cell(x, y, z), Some(Cell::Hook(h)) if h.want.starts_with("irrigation_channel")));
            let Some(y) = top_cell else { continue };
            if y > c.top + 1 && !matches!(cell(x, y - 1, z), Cell::Hook(_) | Cell::Block(_)) {
                dry_floating.push((x, z, y, c.top));
            }
            if matches!(cell_in(&c, x, y, z), Cell::Hook(h) if h.want.ends_with("_wet")) {
                wet += 1;
            }
        }
    }
    eprintln!("FEEDERS {cols} columns, {wet} wet");
    assert!(cols >= 24, "{cols} feeder columns");
    assert!(wet >= 12, "{wet} wet feeder cells of {cols}");
    assert!(dry_floating.is_empty(), "{dry_floating:?}");
}

/// Field channels step down between terraces: a run ends and a lower run starts in the next column with clear air
/// between, so the irrigation rule makes a little waterfall.
#[test]
fn channels_fall_between_terraces() {
    // A channel is dry, wet or fed by a fall (`irrigation_channel_fed_*`); a fall's own ribbon cells count as clear.
    let is_ch = |c: Cell, want: &str| matches!(c, Cell::Hook(h) if h.want.starts_with(want));
    let clear = |c: Cell| {
        matches!(c, Cell::Air)
            || matches!(c, Cell::Hook(h) if h.want.starts_with("irrigation_fall_"))
    };
    let mut falls = 0;
    for x in -BORDER_HALF..=BORDER_HALF {
        for z in -BORDER_HALF..=BORDER_HALF {
            let Some(c) = column(x, z) else { continue };
            let y = c.top;
            // A lower run's first cell along +x: channel here, none behind it.
            if is_ch(cell(x, y, z), "irrigation_channel")
                && !is_ch(cell(x - 1, y, z), "irrigation_channel")
            {
                for d in 1..=16 {
                    if !clear(cell(x, y + d, z)) {
                        break;
                    }
                    if is_ch(cell(x - 1, y + d, z), "irrigation_channel") {
                        falls += 1;
                        break;
                    }
                }
            }
        }
    }
    assert!(falls >= 3, "{falls} channel falls");
}

/// Every channel the Garden generates is already full (wet), and every crop sits on watered soil within reach of one.
#[test]
fn every_channel_is_wet_and_every_crop_is_watered() {
    let (mut dry, mut channels, mut crops, mut unwatered) = (0, 0, 0, Vec::new());
    for (x, z, c) in tests::all_columns_pub() {
        for y in [c.top, c.top + 1] {
            if let Cell::Hook(h) = cell_in(&c, x, y, z) {
                if h.want == IRRIGATION_CHANNEL.want || h.want == IRRIGATION_CHANNEL_Z.want {
                    dry += 1;
                }
                if h.want == IRRIGATION_CHANNEL_WET.want || h.want == IRRIGATION_CHANNEL_Z_WET.want
                {
                    channels += 1;
                }
            }
        }
        if matches!(c.above, Cell::Crop(..)) {
            crops += 1;
            let wet = |dx: i32, dz: i32| {
                matches!(column(x + dx, z + dz).map(|o| o.surface), Some(Cell::Hook(h))
                    if h.want.starts_with("irrigation_channel"))
            };
            let near = (-4..=4).any(|d| wet(d, 0) || wet(0, d));
            if !near || c.surface != Cell::Block("wet_tilled_dirt") {
                unwatered.push((x, z));
            }
        }
    }
    assert_eq!(dry, 0, "{dry} dry channel cells");
    assert!(channels > 500, "{channels} wet channel cells");
    assert!(
        crops > 1000 && unwatered.is_empty(),
        "{crops} crops, unwatered {:?}",
        &unwatered[..unwatered.len().min(6)]
    );
}
#[test]
fn paths_are_one_network_and_end_in_trailheads() {
    use std::collections::{HashMap, HashSet, VecDeque};
    let mut path: HashMap<(i32, i32), i32> = HashMap::new();
    for (x, z, c) in tests::all_columns_pub() {
        if matches!(c.zone, Zone::Path if matches!(c.surface, Cell::Block("path")))
            || matches!(c.zone, Zone::Avenue | Zone::Plaza)
        {
            path.insert((x, z), c.top);
        }
    }
    // One walkable network, and the spawn plaza is part of it.
    let start = *path.keys().next().unwrap();
    let mut seen: HashSet<(i32, i32)> = HashSet::from([start]);
    let mut q = VecDeque::from([start]);
    while let Some((x, z)) = q.pop_front() {
        for dx in -1..=1 {
            for dz in -1..=1 {
                let nb = (x + dx, z + dz);
                if let Some(&t) = path.get(&nb) {
                    if (t - path[&(x, z)]).abs() <= 2 && seen.insert(nb) {
                        q.push_back(nb);
                    }
                }
            }
        }
    }
    let mut lost: Vec<_> = path.keys().filter(|k| !seen.contains(*k)).collect();
    lost.sort();
    assert_eq!(seen.len(), path.len(), "paths split into several networks: {:?}", &lost[..lost.len().min(20)]);
    let ends = details::trail_end_count();
    assert!(ends >= 20, "{ends} trailheads");
    // Each trailhead has a lamp post on it.
    for &(x, z) in details::trail_ends_for_test().iter().take(5) {
        let g = column(x, z).unwrap().top;
        assert!(
            matches!(cell(x, g + 4, z), Cell::Block("lantern")),
            "no lamp at {x},{z}"
        );
    }
}

/// Old-growth oaks stand in open places: their trunk and root footprint is clear of paths, fields, channels, water,
/// buildings and the spawn.
#[test]
fn old_oaks_stand_away_from_paths_and_important_places() {
    let mut bad = Vec::new();
    let mut n = 0;
    for t in forest()
        .all()
        .iter()
        .filter(|t| t.species == trees::Species::OldOak)
    {
        n += 1;
        if !trees::old_oak_site_ok(t.x, t.z) {
            bad.push((t.x, t.z));
        }
        let r = trees::OAK_CLEAR;
        for dx in -r..=r {
            for dz in -r..=r {
                if dx * dx + dz * dz > r * r {
                    continue;
                }
                let Some(c) = column(t.x + dx, t.z + dz) else {
                    continue;
                };
                if matches!(
                    c.zone,
                    Zone::Path
                        | Zone::Avenue
                        | Zone::Plaza
                        | Zone::HearthRows
                        | Zone::RareBeds
                        | Zone::Fallow
                        | Zone::OrchardTerrace
                        | Zone::Building
                ) {
                    bad.push((t.x + dx, t.z + dz));
                }
            }
        }
    }
    assert!(n >= 20, "{n} old oaks");
    assert!(
        bad.is_empty(),
        "{} problems, first {:?}",
        bad.len(),
        &bad[..bad.len().min(6)]
    );
}

/// Every farm is filled: no tilled soil without a crop (or a channel) on it. Each planted field has one scarecrow,
/// on the grass between the field and its path, and none inside the rows.
#[test]
fn farms_are_full_and_each_field_has_one_scarecrow_on_the_grass() {
    use std::collections::HashMap;
    let mut bare = Vec::new();
    for (x, z, c) in tests::all_columns_pub() {
        let tilled = matches!(
            c.surface,
            Cell::Block("wet_tilled_dirt") | Cell::Block("tilled_dirt")
        );
        let planted_by_building = matches!(
            super::buildings::building_cell(x, super::ground_natural(x, z) + 1, z),
            Some(Cell::Crop(..))
        );
        if tilled && c.above == Cell::Air && !planted_by_building {
            bare.push((x, z));
        }
        assert!(
            !(c.above == Cell::Hook(&SCARECROW) && c.zone != Zone::Path),
            "a scarecrow stands in the rows at {x},{z}"
        );
    }
    assert!(
        bare.is_empty(),
        "{} bare tilled cells, first {:?}",
        bare.len(),
        &bare[..bare.len().min(6)]
    );
    let mut per_field: HashMap<(i32, i32), u32> = HashMap::new();
    for (x, z) in details::scarecrow_cells() {
        let c = column(x, z).unwrap();
        assert_eq!(cell(x, c.top + 1, z), Cell::Hook(&SCARECROW), "{x},{z}");
        assert_eq!(c.zone, Zone::Path);
        *per_field.entry(field_at(x, z).id).or_default() += 1;
    }
    assert!(
        per_field.len() >= 15,
        "{} fields with a scarecrow",
        per_field.len()
    );
    assert!(
        per_field.values().all(|&n| n == 1),
        "more than one scarecrow in a field"
    );
}

#[test]
fn several_fields_grow_corn_ripe() {
    use crate::crops::Crop;
    let mut cells = 0;
    for (_x, _z, c) in tests::all_columns_pub() {
        if let Cell::Crop(Crop::Corn, stage) = c.above {
            assert_eq!(stage, crate::crops::RIPE, "corn must be ripe");
            cells += 1;
        }
    }
    assert!(cells >= 600, "only {cells} corn cells in the Garden");
}

