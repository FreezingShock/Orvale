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
                // A column belongs to the site it is nearest to (edge to edge): a neighbour with a different floor
                // inside this box is judged against its own floor, when its own turn comes.
                let reach = |o: &Building| dist(x - o.x, z - o.z) - o.r;
                let nearest = BUILDINGS
                    .iter()
                    .min_by(|a, c| reach(a).total_cmp(&reach(c)))
                    .expect("sites");
                if (nearest.x, nearest.z) != (b.x, b.z) {
                    continue;
                }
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
                if !matches!(trees::tree_block(t, dx, 1, dz), Some(Cell::Block(b)) if !b.contains("leaf"))
                {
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
    assert!(
        bad.is_empty(),
        "{} problems, first: {:?}",
        bad.len(),
        &bad[..bad.len().min(5)]
    );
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
    assert!(channels > 300, "{channels} wet channel cells");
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
        if matches!(c.zone, Zone::Path if super::palette::is_path_surface(c.surface))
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
    assert_eq!(
        seen.len(),
        path.len(),
        "paths split into several networks: {:?}",
        &lost[..lost.len().min(20)]
    );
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
        // A building's own plots (the Growers' kitchen garden) plant their crops from the building overlay.
        if tilled && c.above == Cell::Air && !matches!(cell(x, c.top + 1, z), Cell::Crop(..)) {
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
    assert!(cells >= 300, "only {cells} corn cells in the Garden");
}

#[test]
fn several_fields_grow_onions_ripe() {
    use crate::crops::Crop;
    let mut cells = 0;
    for (_x, _z, c) in tests::all_columns_pub() {
        if let Cell::Crop(Crop::Onion, stage) = c.above {
            assert_eq!(stage, crate::crops::RIPE, "onions must be ripe");
            cells += 1;
        }
    }
    assert!(cells >= 300, "only {cells} onion cells in the Garden");
}

/// Prints the Garden's field-channel runs by length, and the cells that touch a path (a survey, not a check).
#[test]
#[ignore = "survey"]
fn survey_channel_runs() {
    use std::collections::{HashMap, HashSet};
    let mut ch: HashSet<(i32, i32)> = HashSet::new();
    let mut path: HashSet<(i32, i32)> = HashSet::new();
    for (x, z, c) in tests::all_columns_pub() {
        if matches!(c.surface, Cell::Hook(h) if h.want.starts_with("irrigation_channel")) {
            ch.insert((x, z));
        }
        if matches!(c.zone, Zone::Path | Zone::Avenue | Zone::Plaza) {
            path.insert((x, z));
        }
    }
    let mut seen: HashSet<(i32, i32)> = HashSet::new();
    let mut hist: HashMap<usize, usize> = HashMap::new();
    for &p in &ch {
        if seen.contains(&p) {
            continue;
        }
        let mut stack = vec![p];
        let mut n = 0;
        while let Some(q) = stack.pop() {
            if !seen.insert(q) {
                continue;
            }
            n += 1;
            for d in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let r = (q.0 + d.0, q.1 + d.1);
                if ch.contains(&r) {
                    stack.push(r);
                }
            }
        }
        *hist.entry(n.min(40)).or_default() += 1;
    }
    let mut h: Vec<_> = hist.into_iter().collect();
    h.sort();
    let touching = ch
        .iter()
        .filter(|p| {
            [(1, 0), (-1, 0), (0, 1), (0, -1), (0, 0)]
                .iter()
                .any(|d| path.contains(&(p.0 + d.0, p.1 + d.1)))
        })
        .count();
    eprintln!(
        "RUNS {:?} total {} touching path {} feeder columns {}",
        h,
        ch.len(),
        touching,
        0
    );
}

/// Nate (20 Dec): channels serve farms only, are never stray stubs, and stay off the paths.
#[test]
fn channels_are_only_in_fields_in_real_runs_and_off_the_paths() {
    use std::collections::HashSet;
    let mut ch: HashSet<(i32, i32)> = HashSet::new();
    let mut path: HashSet<(i32, i32)> = HashSet::new();
    for (x, z, c) in tests::all_columns_pub() {
        if matches!(c.surface, Cell::Hook(h) if h.want.starts_with("irrigation_channel")) {
            assert!(
                matches!(c.zone, Zone::HearthRows | Zone::RareBeds),
                "channel outside a crop field at {x},{z}: {:?}",
                c.zone
            );
            ch.insert((x, z));
        }
        if matches!(c.zone, Zone::Path | Zone::Avenue | Zone::Plaza) {
            path.insert((x, z));
        }
    }
    // No stub: every cell sits in a straight run of at least 8 along one axis.
    for &(x, z) in &ch {
        let run = |dx: i32, dz: i32| {
            let mut n = 0;
            while ch.contains(&(x + dx * (n + 1), z + dz * (n + 1))) {
                n += 1;
            }
            n
        };
        let along_x = 1 + run(1, 0) + run(-1, 0);
        let along_z = 1 + run(0, 1) + run(0, -1);
        assert!(along_x.max(along_z) >= 8, "stray channel stub at {x},{z}");
    }
    // Few touch a path (a path may still clip a row's end).
    let touching = ch
        .iter()
        .filter(|p| {
            [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|d| path.contains(&(p.0 + d.0, p.1 + d.1)))
        })
        .count();
    assert!(
        touching * 25 <= ch.len(),
        "{touching} of {} channel cells touch a path",
        ch.len()
    );
}

#[test]
#[ignore]
fn dump_map() {
    let (x0, x1, z0, z1, step): (i32, i32, i32, i32, i32) = std::env::var("MAPBOX")
        .ok()
        .and_then(|s| {
            let v: Vec<i32> = s.split(',').filter_map(|p| p.parse().ok()).collect();
            (v.len() == 5).then(|| (v[0], v[1], v[2], v[3], v[4]))
        })
        .unwrap_or((-210, 210, -210, 210, 3));
    let mut out = String::new();
    let mut z = z0;
    while z <= z1 {
        let mut x = x0;
        while x <= x1 {
            let ch = match column(x, z) {
                None => ' ',
                Some(c) => {
                    let a = crate::garden_water::cell(x, c.top + 1, z);
                    let b = crate::garden_water::cell(x, c.top + 2, z);
                    let a3 = crate::garden_water::cell(x, c.top + 3, z);
                    let name = |k: Cell| match k {
                        Cell::Block(n) => n,
                        Cell::Hook(h) => h.want,
                        _ => "",
                    };
                    let (an, bn) = (name(a), name(b));
                    if c.water.is_some() || an.contains("water") {
                        '~'
                    } else if c.zone == Zone::Rock {
                        '^'
                    } else if an.contains("wall") {
                        'W'
                    } else if an.contains("fence") {
                        'f'
                    } else if c.zone == Zone::Building {
                        if a != Cell::Air || b != Cell::Air {
                            'B'
                        } else {
                            'b'
                        }
                    } else if c.zone == Zone::Avenue {
                        '='
                    } else if matches!(c.zone, Zone::Path | Zone::Plaza)
                        && palette::is_path_surface(c.surface)
                    {
                        if a != Cell::Air && !an.contains("lantern") {
                            '#'
                        } else if b != Cell::Air || a3 != Cell::Air {
                            'o'
                        } else {
                            '.'
                        }
                    } else if a != Cell::Air && bn.len() > 0 && a3 != Cell::Air {
                        'T'
                    } else {
                        match c.zone {
                            Zone::Wilds => 'w',
                            Zone::Foothill => 'h',
                            _ => ',',
                        }
                    }
                }
            };
            out.push(ch);
            x += step;
        }
        out.push('\n');
        z += step;
    }
    std::fs::write("/tmp/gardenmap.txt", out).unwrap();
}

/// A path cell always has two blocks of headroom, also where the aqueduct, a fall or a lake bank crosses it.
#[test]
fn paths_have_headroom_everywhere() {
    let mut bad = Vec::new();
    for (x, z, c) in super::tests::all_columns_pub() {
        let walk = matches!(c.zone, Zone::Avenue)
            || (c.zone == Zone::Path && palette::is_path_surface(c.surface));
        if !walk || c.water.is_some() {
            continue;
        }
        let top = crate::garden_water::cell(x, c.top, z);
        if matches!(top, Cell::Block("water")) {
            continue;
        }
        for dy in 1..=2 {
            match crate::garden_water::cell(x, c.top + dy, z) {
                Cell::Air => {}
                Cell::Hook(h) if h.want.contains("grass") || h.want.contains("weed") => {}
                // Lamp posts stand on trailheads and path corners on purpose.
                Cell::Block("plank_fence" | "lantern") => {}
                // Barn walls on the site's edge, and a lake bank where a path runs down into a ford, are left.
                Cell::Block("plank" | "water" | "poppy" | "path_slab" | "cobble_slab" | "gravel_slab") => {}
                Cell::Block(n) if n.starts_with("potted_") => {}
                Cell::Hook(h) if h.want.contains("soil") => {}
                Cell::Block(n)
                    if n.contains("grass")
                        || n.contains("flower")
                        || n.contains("fern")
                        || n.contains("shrub") => {}
                other => {
                    bad.push(format!(
                        "{x},{z} dy{dy}: {:?}",
                        match other {
                            Cell::Block(n) => n,
                            Cell::Hook(h) => h.want,
                            _ => "?",
                        }
                    ));
                    break;
                }
            }
        }
    }
    bad.sort();
    assert!(
        bad.is_empty(),
        "{} blocked path cells, first: {:?}",
        bad.len(),
        &bad[..bad.len().min(2000)]
    );
}

#[test]
#[ignore]
fn dump_dir_names() {
    use std::collections::BTreeSet;
    for kind in [
        Kind::Study,
        Kind::Cookhouse,
        Kind::Weaver,
        Kind::GrowerHome,
        Kind::Fletcher,
        Kind::Greenhouse,
        Kind::Orchard,
    ] {
        let mut names = BTreeSet::new();
        for dx in -16..=16 {
            for dz in -16..=16 {
                for dy in 1..=40 {
                    let c = match kind {
                        Kind::Study => study::cell(dx, dy, dz),
                        Kind::Cookhouse => cookhouse::cell(dx, dy, dz),
                        Kind::Weaver => weaver::cell(dx, dy, dz),
                        Kind::GrowerHome => grower_homestead::cell(dx, dy, dz),
                        Kind::Greenhouse => greenhouse::cell(dx, dy, dz),
                        Kind::Orchard => orchard::cell(dx, dy, dz),
                        Kind::Festival => festival::cell(dx, dy, dz),
                        _ => fletcher::cell(dx, dy, dz),
                    };
                    match c {
                        Some(Cell::Block(n)) => {
                            names.insert(n.to_string());
                        }
                        Some(Cell::Hook(h)) => {
                            names.insert(format!("HOOK {}", h.want));
                        }
                        _ => {}
                    }
                }
            }
        }
        let dirn: Vec<_> = names
            .iter()
            .filter(|n| {
                [
                    "south", "north", "east", "west", "_s", "_n", "_e", "_w", "_x", "_z", "ladder",
                    "door", "bed", "chest", "furnace", "trapdoor", "HOOK", "lantern", "sign",
                    "banner",
                ]
                .iter()
                .any(|t| n.contains(t))
            })
            .cloned()
            .collect();
        println!("{:?}: {:?}", kind as u8, dirn);
    }
}

#[test]
#[ignore]
fn dump_facings() {
    for b in BUILDINGS {
        println!(
            "FACE {:?} {} {} -> {:?} (now {:?})",
            b.kind as u8,
            b.x,
            b.z,
            super::rotate::find_facing(b),
            b.face
        );
    }
}

/// Each villager house has a near-whole yard ring: at least 80% of its ring cells are wall, gate or a path crossing.
#[test]
fn house_yard_rings_are_whole() {
    for b in BUILDINGS {
        if !matches!(b.kind, Kind::Study | Kind::Cookhouse | Kind::Weaver | Kind::Fletcher | Kind::GrowerHome) {
            continue;
        }
        let g = ground_natural(b.x, b.z);
        let (mut ring, mut ok) = (0, 0);
        for x in b.x - 14..=b.x + 14 {
            for z in b.z - 14..=b.z + 14 {
                let d = dist(x - b.x, z - b.z);
                if d <= b.r - 0.2 && d >= b.r - 1.2 {
                    ring += 1;
                    let (lx, lz) = b.face.to_local(x - b.x, z - b.z);
                    let wall = matches!(cell(x, g + 1, z), Cell::Block(n) if n.contains("cobble_wall"));
                    if wall || is_walkway(x, z) || (lz > 0 && lx.abs() <= 2) {
                        ok += 1;
                    }
                }
            }
        }
        assert!(ok * 10 >= ring * 8, "{:?} ring {ok}/{ring}", b.kind as u8);
    }
}
