//! Read-only audit of the spawn village as generated (run with `cargo test --release -p orvale_core --test village_audit
//! -- --ignored --nocapture`): glass panes beside doors, blocks sitting on functional blocks, unsupported furniture,
//! floating blocks, and how the ground under the village compares with the ground round it. It prints findings; it
//! asserts nothing, so a content thread reads the list and decides.
use std::{collections::BTreeMap, sync::Arc};
use terrane_core::{block::BlockId, gen::Generator, plan::WorldPlan, ChunkPos, CS};

fn name(id: BlockId) -> &'static str {
    orvale_core::blocks::DEFS
        .get(id as usize)
        .map(|d| d.name)
        .unwrap_or("?")
}
fn is_air(id: BlockId) -> bool {
    id == 0
}
fn n_is_banner(id: BlockId) -> bool {
    name(id).contains("banner")
}
fn kind(id: BlockId) -> &'static str {
    let n = name(id);
    for k in [
        "chest",
        "table",
        "anvil",
        "furnace",
        "barrel",
        "bed",
        "banner",
        "sign",
        "lectern",
        "loom",
        "composter",
        "compost_bin",
        "whetwheel",
        "fletching",
        "stone_saw",
        "map_table",
        "forge",
        "smoker",
        "brewing",
    ] {
        if n.contains(k) {
            return "functional";
        }
    }
    if n.contains("trapdoor") {
        return "trapdoor";
    }
    if n.contains("door") && !n.contains("trap") {
        return "door";
    }
    if n.contains("lantern") {
        return if n == "lantern" {
            "lantern_floor"
        } else {
            "lantern_other"
        };
    }
    if orvale_core::panes::is_pane(id) || n.contains("glass") {
        return "glass";
    }
    "other"
}

#[test]
#[ignore]
fn audit_the_village() {
    // One seed per spawn biome, among the first 120 seeds.
    let mut picks: BTreeMap<String, u64> = BTreeMap::new();
    for seed in 0u64..120 {
        let b = format!("{:?}", terrane_core::terrain::spawn_biome(seed));
        picks.entry(b).or_insert(seed);
    }
    picks.insert("seed482".into(), 482);
    let mut union: BTreeMap<String, BTreeMap<String, Vec<String>>> = BTreeMap::new();
    for (label, seed) in picks {
        let plan = Arc::new(WorldPlan::with_spawn(seed, &orvale_core::village::SPAWN));
        let lm = plan.landmarks[0].clone();
        let g = Generator::new(plan.clone());
        let (r, y0, y1) = (80i32, lm.ground as i32 - 4, lm.ground as i32 + 26);
        let (w, h) = ((2 * r + 1) as usize, (y1 - y0 + 1) as usize);
        let mut grid = vec![0 as BlockId; w * h * w];
        let at = |x: i32, y: i32, z: i32| {
            (((y - y0) as usize) * w + (z - (lm.z - r)) as usize) * w + (x - (lm.x - r)) as usize
        };
        let cs = CS as i32;
        for cz in (lm.z - r).div_euclid(cs)..=(lm.z + r).div_euclid(cs) {
            for cy in y0.div_euclid(cs)..=y1.div_euclid(cs) {
                for cx in (lm.x - r).div_euclid(cs)..=(lm.x + r).div_euclid(cs) {
                    let ch = g.generate_exact(ChunkPos::new(0, cx, cy, cz));
                    for k in 0..cs {
                        for j in 0..cs {
                            for i in 0..cs {
                                let (x, y, z) = (cx * cs + i, cy * cs + j, cz * cs + k);
                                if (lm.x - r..=lm.x + r).contains(&x)
                                    && (y0..=y1).contains(&y)
                                    && (lm.z - r..=lm.z + r).contains(&z)
                                {
                                    grid[at(x, y, z)] = ch.get(terrane_core::chunk::idx(
                                        i as usize, j as usize, k as usize,
                                    ));
                                }
                            }
                        }
                    }
                }
            }
        }
        let get = |x: i32, y: i32, z: i32| -> BlockId {
            if x < lm.x - r || x > lm.x + r || z < lm.z - r || z > lm.z + r || y < y0 || y > y1 {
                0
            } else {
                grid[at(x, y, z)]
            }
        };
        let mut found: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        let mut add = |k: &'static str, s: String| found.entry(k).or_default().push(s);
        for z in lm.z - r..=lm.z + r {
            for y in y0..=y1 {
                for x in lm.x - r..=lm.x + r {
                    let b = get(x, y, z);
                    if is_air(b) {
                        continue;
                    }
                    let rel = format!("({}, {}, {})", x - lm.x, y - lm.ground as i32, z - lm.z);
                    let k = kind(b);
                    if k == "door" {
                        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                            if kind(get(x + dx, y, z + dz)) == "glass" {
                                add(
                                    "pane beside a door",
                                    format!(
                                        "{rel} door, {} at offset ({dx}, {dz})",
                                        name(get(x + dx, y, z + dz))
                                    ),
                                );
                            }
                        }
                        let above = get(x, y + 1, z);
                        if !is_air(above) && kind(above) != "door" {
                            add(
                                "block above a door's top half",
                                format!("{rel}: {}", name(above)),
                            );
                        }
                    }
                    if k == "functional" || k == "lantern_floor" || k == "trapdoor" && false {
                        let above = get(x, y + 1, z);
                        // Beds and tall models may extend; only flag solid-ish things.
                        if !is_air(above) && kind(above) != "functional" {
                            add(
                                "block on top of a functional block",
                                format!("{rel} {} under {}", name(b), name(above)),
                            );
                        }
                        let below = get(x, y - 1, z);
                        if is_air(below) && !n_is_banner(b) {
                            add(
                                "functional block with air below",
                                format!("{rel} {}", name(b)),
                            );
                        }
                    }
                    if k == "other" && !terrane_core::block::is_leaf(b) {
                        let nb = [
                            (1, 0, 0),
                            (-1, 0, 0),
                            (0, 1, 0),
                            (0, -1, 0),
                            (0, 0, 1),
                            (0, 0, -1),
                        ];
                        if nb
                            .iter()
                            .all(|&(a, bb, c)| is_air(get(x + a, y + bb, z + c)))
                        {
                            add(
                                "floating block (no neighbour)",
                                format!("{rel} {}", name(b)),
                            );
                        }
                    }
                }
            }
        }
        println!(
            "=== {label} seed {seed} plaza ({}, {}) ground {} biome {:?}",
            lm.x, lm.z, lm.ground, plan.spawn_biome
        );
        for (k, v) in &found {
            println!("  {k}: {}", v.len());
            for e in v {
                union
                    .entry(k.to_string())
                    .or_default()
                    .entry(e.clone())
                    .or_default()
                    .push(label.clone());
            }
        }
        if found.is_empty() {
            println!("  no findings");
        }
        // Surface blocks: inside the village (rim 0..50) against the ring round it (rim 70..110), from the top solid block.
        let top = |x: i32, z: i32| -> Option<BlockId> {
            (y0..=y1)
                .rev()
                .map(|y| get(x, y, z))
                .find(|&b| !is_air(b) && !terrane_core::block::is_leaf(b))
        };
        let (mut inner, mut outer): (BTreeMap<&str, u32>, BTreeMap<&str, u32>) = Default::default();
        for z in lm.z - r..=lm.z + r {
            for x in lm.x - r..=lm.x + r {
                let d = (((x - lm.x).pow(2) + (z - lm.z).pow(2)) as f32).sqrt();
                if let Some(b) = top(x, z) {
                    if d < 45.0 {
                        *inner.entry(name(b)).or_default() += 1;
                    } else if d > 52.0 {
                        *outer.entry(name(b)).or_default() += 1;
                    }
                }
            }
        }
        let fmt = |m: &BTreeMap<&str, u32>| {
            let mut v: Vec<_> = m.iter().collect();
            v.sort_by_key(|e| std::cmp::Reverse(*e.1));
            v.iter()
                .take(5)
                .map(|(n, c)| format!("{n} {c}"))
                .collect::<Vec<_>>()
                .join(", ")
        };
        // Leaves and logs: the village's own trees against the wood round it.
        let (mut li, mut lo): (BTreeMap<&str, u32>, BTreeMap<&str, u32>) = Default::default();
        for z in lm.z - r..=lm.z + r {
            for y in y0..=y1 {
                for x in lm.x - r..=lm.x + r {
                    let b = get(x, y, z);
                    if is_air(b) || !terrane_core::block::is_leaf(b) {
                        continue;
                    }
                    let d = (((x - lm.x).pow(2) + (z - lm.z).pow(2)) as f32).sqrt();
                    if d < 45.0 {
                        *li.entry(name(b)).or_default() += 1;
                    } else if d > 52.0 {
                        *lo.entry(name(b)).or_default() += 1;
                    }
                }
            }
        }
        println!("  leaves in the village: {}", fmt(&li));
        println!("  leaves round it:       {}", fmt(&lo));
        println!("  ground in the village: {}", fmt(&inner));
        println!("  ground round it:       {}", fmt(&outer));
    }
    println!("\n##### UNION OF FINDINGS (entry: seeds it appears in)");
    for (k, m) in &union {
        println!("## {k}");
        for (e, seeds) in m {
            println!("  {e}  [{}]", seeds.join(","));
        }
    }
}
