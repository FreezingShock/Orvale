//! Building audit: Nate's repeat complaints about Garden buildings, as tests (docs/world/BUILDING.md section 6).
//!
//! Each test names the mistake number it guards. A known offender goes in that test's `KNOWN` list with a reason, never
//! silently skipped; fix it and delete the line. Kept apart from `audit.rs` so several threads can edit both.
//!
//! Also holds `site_views`, the ignored helper behind `tools/snap_site.sh` (outside views that never sit in a tree).
use super::buildings::{Building, Kind, BUILDINGS};
use super::roof::inverted;
use super::trees::tree_cell;
use super::*;

const NO_NAME: &str = "";

fn kind_name(k: Kind) -> &'static str {
    match k {
        Kind::Windmill => "windmill",
        Kind::Barn => "barn",
        Kind::Silo => "silo",
        Kind::Shed => "shed",
        Kind::GreatBarn => "greatbarn",
        Kind::Well => "well",
        Kind::Study => "study",
        Kind::Cookhouse => "cookhouse",
        Kind::Weaver => "weaver",
        Kind::Fletcher => "fletcher",
        Kind::Market => "market",
        Kind::GrowerHome => "growerhome",
        Kind::Festival => "festival",
        Kind::Paddock => "paddock",
        Kind::Greenhouse => "greenhouse",
        Kind::Orchard => "orchard",
    }
}

/// Block name of a building cell, `NO_NAME` for nothing or air (hooks use their fallback).
fn name_at(x: i32, y: i32, z: i32) -> &'static str {
    match building_cell(x, y, z) {
        Some(Cell::Block(n)) => n,
        Some(Cell::Hook(h)) => h.fallback,
        _ => NO_NAME,
    }
}

/// Every non-empty building cell of one site: (x, y, z, name).
fn site_cells(b: &Building) -> Vec<(i32, i32, i32, &'static str)> {
    let y0 = ground_natural(b.x, b.z);
    let mut out = Vec::new();
    for x in b.x - 17..=b.x + 17 {
        for z in b.z - 17..=b.z + 17 {
            for y in y0 + 1..=y0 + 40 {
                let n = name_at(x, y, z);
                if n != NO_NAME {
                    out.push((x, y, z, n));
                }
            }
        }
    }
    out
}

fn is_stair(n: &str) -> bool {
    n.contains("_stair_") && !n.ends_with("_top")
}

fn is_plant(n: &str) -> bool {
    [
        "flower",
        "daisy",
        "poppy",
        "tulip",
        "marigold",
        "lavender",
        "bluebell",
        "aster",
        "foxglove",
        "rose",
        "sunflower",
    ]
    .iter()
    .any(|p| n.contains(p))
}

fn report(what: &str, bad: Vec<String>, known: &[&str]) {
    let bad: Vec<_> = bad
        .into_iter()
        .filter(|s| !known.iter().any(|k| s.starts_with(k)))
        .collect();
    let mut by_site: Vec<(String, usize)> = Vec::new();
    for s in &bad {
        let k = s.split(' ').next().unwrap_or("").to_string();
        match by_site.iter_mut().find(|e| e.0 == k) {
            Some(e) => e.1 += 1,
            None => by_site.push((k, 1)),
        }
    }
    assert!(
        bad.is_empty(),
        "{what}: {} problems (BUILDING.md section 6) by site {:?}, first: {:?}",
        bad.len(),
        by_site,
        &bad[..bad.len().min(4)]
    );
}

/// Mistake 1 and 2: a roof stair that has a stair-top under it must have the OPPOSITE-facing twin (a same-facing one
/// makes a sawtooth ceiling). Where the cell under a roof stair (dy >= 4) holds nothing at all, the ceiling has a hole.
#[test]
fn roof_undersides_exist_and_face_the_right_way() {
    const KNOWN: &[&str] = &[];
    let mut bad = Vec::new();
    for b in BUILDINGS {
        let y0 = ground_natural(b.x, b.z);
        for (x, y, z, n) in site_cells(b) {
            if !is_stair(n) || y - y0 < 4 {
                continue;
            }
            let below = name_at(x, y - 1, z);
            let tag = format!("{} at {x},{y},{z}", kind_name(b.kind));
            if below.ends_with("_top") && below.contains("_stair_") {
                if Some(below) != inverted(n) {
                    bad.push(format!("{} wrong twin {below} under {n}", tag));
                }
            } else if below == NO_NAME && !name_at(x, y - 2, z).is_empty() {
                // Open air above a floor is a room; a hole directly under a roof stair is only a gap when the
                // stair sits on the outside edge of a roof, so only report stairs that also have a stair above.
                if is_stair(name_at(x, y + 1, z)) || name_at(x, y + 1, z).contains("slab") {
                    bad.push(format!("{} no underside under {n}", tag));
                }
            }
        }
    }
    report("roof undersides", bad, KNOWN);
}

/// Mistake 4: a plant stands on a full block. A bottom slab or a stair under it leaves the flower hovering half a
/// block.
#[test]
fn plants_stand_on_full_blocks() {
    const KNOWN: &[&str] = &[];
    let mut bad = Vec::new();
    for b in BUILDINGS {
        for (x, y, z, n) in site_cells(b) {
            if !is_plant(n) {
                continue;
            }
            let below = name_at(x, y - 1, z);
            if (below.ends_with("_slab") || below.contains("_stair_")) && !below.ends_with("_top") {
                bad.push(format!(
                    "{} {n} on {below} at {x},{y},{z}",
                    kind_name(b.kind)
                ));
            }
        }
    }
    report("hovering plants", bad, KNOWN);
}

/// Mistake 5: a bottom slab with air under it and a full cube over it is a ceiling laid as a floor.
#[test]
fn ceilings_use_top_slabs() {
    const KNOWN: &[&str] = &[];
    let mut bad = Vec::new();
    for b in BUILDINGS {
        for (x, y, z, n) in site_cells(b) {
            if !n.ends_with("_slab") || name_at(x, y - 1, z) != NO_NAME {
                continue;
            }
            let above = name_at(x, y + 1, z);
            let full = above != NO_NAME
                && !above.contains("slab")
                && !above.contains("_stair_")
                && !is_plant(above);
            if full && (above.contains("plank") || above.contains("log")) {
                bad.push(format!(
                    "{} {n} under {above} at {x},{y},{z}",
                    kind_name(b.kind)
                ));
            }
        }
    }
    report("ceiling in bottom slabs", bad, KNOWN);
}

/// Mistake 6: clutter. Filler containers per site stay at 4 or fewer.
#[test]
fn no_filler_clutter() {
    const MAX: usize = 4;
    // Over the limit on 21 Dec 2026 (5 or 6 each); trim to the job pieces, then delete the line. (The paddock has none
    // of its own: its scan box counts the west barn's barrels.)
    const KNOWN: &[&str] = &["barn has", "cookhouse has", "growerhome has", "paddock has"];
    let mut bad = Vec::new();
    for b in BUILDINGS {
        let n = site_cells(b)
            .iter()
            .filter(|c| {
                ["barrel", "trough", "crate", "compost_bin"]
                    .iter()
                    .any(|f| c.3.contains(f))
            })
            .count();
        if n > MAX {
            bad.push(format!(
                "{} has {n} barrels/troughs/crates (max {MAX})",
                kind_name(b.kind)
            ));
        }
    }
    report("clutter", bad, KNOWN);
}

/// Mistake 7: no tree crown or trunk on the front door or the three blocks in front of it.
#[test]
fn doors_are_not_buried_in_trees() {
    const KNOWN: &[&str] = &[];
    let mut bad = Vec::new();
    for b in BUILDINGS {
        for (x, y, z, n) in site_cells(b) {
            if !n.contains("_door") || name_at(x, y - 1, z).contains("_door") {
                continue; // upper half or not a door; test the bottom half once
            }
            for ax in -3..=3 {
                for az in -3..=3 {
                    for ay in 0..=3 {
                        if building_cell(x + ax, y + ay, z + az).is_none()
                            && tree_cell(x + ax, y + ay, z + az).is_some()
                        {
                            bad.push(format!(
                                "{} door {x},{y},{z}: tree at +{ax},{ay},+{az}",
                                kind_name(b.kind)
                            ));
                        }
                    }
                }
            }
        }
    }
    bad.dedup_by(|a, b| a.split(": ").next() == b.split(": ").next());
    report("doors buried in trees", bad, KNOWN);
}

/// Mistake 8: site circles do not overlap each other (a neighbour's box must not eat the building).
#[test]
fn sites_do_not_overlap() {
    const KNOWN: &[&str] = &[];
    let mut bad = Vec::new();
    for (i, a) in BUILDINGS.iter().enumerate() {
        for c in &BUILDINGS[i + 1..] {
            let d = dist(a.x - c.x, a.z - c.z);
            if d < a.r + c.r {
                bad.push(format!(
                    "{} and {} at {},{}: {d:.1} apart, radii {}+{}",
                    kind_name(a.kind),
                    kind_name(c.kind),
                    a.x,
                    a.z,
                    a.r,
                    c.r
                ));
            }
        }
    }
    report("overlapping sites", bad, KNOWN);
}

/// `tools/snap_site.sh` helper: prints `tools/snap.sh` view lines for every site (or the kind named in `SITE`):
/// front, left, right and back approaches, an inside view and a look-up view. Each eye is checked to stand in open air
/// with a clear sight line, so no view sits in a tree crown or a wall. Run:
/// `SITE=weaver cargo test --release -p orvale_core site_views -- --ignored --nocapture`.
#[test]
#[ignore]
fn site_views() {
    let want = std::env::var("SITE").unwrap_or_default();
    let free =
        |x: i32, y: i32, z: i32| building_cell(x, y, z).is_none() && tree_cell(x, y, z).is_none();
    for (i, b) in BUILDINGS.iter().enumerate() {
        if !want.is_empty() && !kind_name(b.kind).contains(&want) {
            continue;
        }
        let gy = ground_natural(b.x, b.z);
        let (fx, fz) = b.face.front();
        let target = (b.x as f64, (gy + 4) as f64, b.z as f64);
        // Front, left, right, back as unit steps (x, z).
        let dirs = [
            ("front", (fx, fz)),
            ("left", (fz, -fx)),
            ("right", (-fz, fx)),
            ("back", (-fx, -fz)),
        ];
        for (label, (ux, uz)) in dirs {
            let mut found = None;
            'search: for extra in (6..=40).step_by(3) {
                for off in [0, 5, -5, 10, -10] {
                    let d = b.r + extra as f64;
                    let (ex, ez) = (
                        b.x + (ux as f64 * d).round() as i32 + uz * off,
                        b.z + (uz as f64 * d).round() as i32 + ux * off,
                    );
                    let Some(top) = ground_top(ex, ez) else {
                        continue;
                    };
                    let ey = top + 3;
                    // Standing room, then a sight line to just inside the site circle.
                    if !(top + 1..=top + 5).all(|y| free(ex, y, ez)) {
                        continue;
                    }
                    let steps = (d * 2.0) as i32;
                    let clear = (1..steps).all(|s| {
                        let t = s as f64 / steps as f64;
                        let px = ex as f64 + (target.0 - ex as f64) * t;
                        let pz = ez as f64 + (target.2 - ez as f64) * t;
                        let py = ey as f64 + (target.1 - ey as f64) * t;
                        if dist(px.round() as i32 - b.x, pz.round() as i32 - b.z) <= b.r + 0.5 {
                            return true;
                        }
                        let (qx, qy, qz) =
                            (px.round() as i32, py.round() as i32, pz.round() as i32);
                        free(qx, qy, qz) && ground_top(qx, qz).map_or(true, |g| g < qy)
                    });
                    if clear {
                        found = Some((ex, ey, ez));
                        break 'search;
                    }
                }
            }
            match found {
                Some((x, y, z)) => println!(
                    "VIEW {}{i}_{label} {x} {y} {z} at {} {} {}",
                    kind_name(b.kind),
                    target.0,
                    target.1,
                    target.2
                ),
                None => println!(
                    "# {}{i}_{label}: no clear spot within 40 blocks (buried in trees or terrain)",
                    kind_name(b.kind)
                ),
            }
        }
        // Inside: an open cell near the centre with two free blocks above the floor, looking at the front wall, and up.
        let spot = (-4..=4)
            .flat_map(|a| (-4..=4).map(move |c| (a, c)))
            .find(|&(a, c)| {
                let (x, z) = (b.x + a, b.z + c);
                name_at(x, gy, z) == NO_NAME
                    && (gy + 1..=gy + 3).all(|y| name_at(x, y, z).is_empty())
            });
        if let Some((a, c)) = spot {
            let (x, z) = (b.x + a, b.z + c);
            let ey = gy as f64 + 2.6;
            println!(
                "VIEW {}{i}_in {x} {ey} {z} at {} {ey} {}",
                kind_name(b.kind),
                x + fx * 8,
                z + fz * 8
            );
            println!(
                "VIEW {}{i}_up {x} {ey} {z} at {} {} {}",
                kind_name(b.kind),
                x + fx,
                gy + 9,
                z + fz
            );
        } else {
            println!(
                "# {}{i}_in: no open floor cell near the centre",
                kind_name(b.kind)
            );
        }
    }
}
