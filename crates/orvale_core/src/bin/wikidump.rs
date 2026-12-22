//! What the website's biome and creature pages are made from, as JSON on stdout:
//! `cargo run --release -p orvale_core --bin wikidump > wiki.json` (`tools/site/update.sh` runs it).
//!
//! Nothing here is written by hand for the wiki. Biomes are measured: it generates real ground in a few worlds and
//! counts what stands on it, so a biome that no longer generates comes out with no land and the website drops its page.
//! Creatures, fish, weather and drops are read from the tables the game itself uses.
use orvale_core::ambient_life::{self, biome_fit};
use orvale_core::block_info::display_name;
use orvale_core::creatures::{self, drops, livestock, spawn, Fleece, Kind};
use orvale_core::gameplay::bestiary;
use orvale_core::placement::place;
use orvale_core::{biome_names, blocks::DEFS, fishing, glyphs, ground, seasons, village};
use std::collections::BTreeMap;
use std::sync::Arc;
use terrane_core::chunk::idx;
use terrane_core::terrain::Biome;
use terrane_core::tree::{self, Species};
use terrane_core::{gen::Generator, plan::WorldPlan, ChunkPos, CS};

/// The worlds surveyed, and how: every `STEP`th chunk column within `REACH` chunks of the spawn.
const SEEDS: [u64; 4] = [7, 2026, 1, 42];
const REACH: i32 = 48;
const STEP: usize = 4;
/// How far past its radius a landmark (the village, a ruin) is left out of the count: it is built, not grown.
const BUILT: f32 = 60.0;
/// How far under and over the ground blocks are counted.
const UNDER: i32 = 24;
const OVER: i32 = 24;

const BIOMES: [Biome; 14] = [
    Biome::Meadow,
    Biome::Forest,
    Biome::MapleSpruce,
    Biome::Cherry,
    Biome::PineForest,
    Biome::OldGrowth,
    Biome::Autumn,
    Biome::Highland,
    Biome::Snow,
    Biome::Steppe,
    Biome::Desert,
    Biome::Marsh,
    Biome::Beach,
    Biome::Ocean,
];

/// Counts by block or plant name, with the item key that goes with it.
type Count = BTreeMap<String, (String, f64)>;

#[derive(Default)]
struct Tally {
    columns: u64,
    heights: Vec<i32>,
    /// Blocks from the spawn to the nearest column, one entry a world that has the biome.
    nearest: Vec<f64>,
    planted: u64,
    top: Count,
    under: Count,
    over: Count,
    plants: Count,
    trees: BTreeMap<&'static str, f64>,
}

fn s(t: &str) -> String {
    format!("\"{}\"", t.replace('\\', "\\\\").replace('"', "\\\""))
}

fn hex(c: [u8; 3]) -> String {
    format!("\"#{:02X}{:02X}{:02X}\"", c[0], c[1], c[2])
}

fn n(v: f64) -> String {
    format!("{}", (v * 1000.0).round() / 1000.0)
}

fn arr(v: impl IntoIterator<Item = String>) -> String {
    format!("[{}]", v.into_iter().collect::<Vec<_>>().join(","))
}

/// Adds one block to a count, under the name the player reads.
fn add(to: &mut Count, id: usize, by: f64) {
    let Some(def) = DEFS.get(id) else { return };
    let key = orvale_core::variants::family_key(def.name);
    to.entry(display_name(def.name))
        .or_insert_with(|| (format!("orvale:{key}"), 0.0))
        .1 += by;
}

/// The count as `[name, item key, share]`, largest first, without what is under half a percent.
fn shares(c: &Count, whole: f64) -> String {
    let mut v: Vec<_> = c.iter().filter(|(_, x)| x.1 / whole >= 0.005).collect();
    v.sort_by(|a, b| b.1 .1.total_cmp(&a.1 .1));
    arr(v
        .iter()
        .map(|(name, (key, x))| format!("[{},{},{}]", s(name), s(key), n(x / whole))))
}

fn species_name(sp: Species) -> &'static str {
    match sp {
        Species::Spruce => "Spruce",
        Species::Oak => "Oak",
        Species::Birch => "Birch",
        Species::Maple => "Maple",
        Species::Acacia => "Acacia",
        Species::Willow => "Willow",
        Species::Palm => "Palm",
        Species::Bush => "Bush",
        Species::Sapling => "Young tree",
        Species::GiantSpruce => "Giant Spruce",
        Species::Cherry => "Cherry",
    }
}

/// Every world's count, added together (one thread a world).
fn survey() -> BTreeMap<u8, Tally> {
    ground::mark_prop_blocks();
    let worlds: Vec<_> = std::thread::scope(|scope| {
        let runs = SEEDS.map(|seed| scope.spawn(move || survey_world(seed)));
        runs.into_iter()
            .map(|r| r.join().expect("a world failed to generate"))
            .collect()
    });
    let mut all: BTreeMap<u8, Tally> = BTreeMap::new();
    for (b, w) in worlds.into_iter().flatten() {
        let t = all.entry(b).or_default();
        t.columns += w.columns;
        t.planted += w.planted;
        t.heights.extend(w.heights);
        t.nearest.extend(w.nearest);
        for (to, from) in [
            (&mut t.top, w.top),
            (&mut t.under, w.under),
            (&mut t.over, w.over),
            (&mut t.plants, w.plants),
        ] {
            for (name, (key, x)) in from {
                to.entry(name).or_insert_with(|| (key, 0.0)).1 += x;
            }
        }
        for (name, x) in w.trees {
            *t.trees.entry(name).or_default() += x;
        }
    }
    all
}

fn survey_world(seed: u64) -> BTreeMap<u8, Tally> {
    let mut all: BTreeMap<u8, Tally> = BTreeMap::new();
    let cs = CS as i32;
    let plan = Arc::new(WorldPlan::with_spawn(seed, &village::SPAWN));
    let gen = Generator::new(plan.clone());
    let mut nearest: BTreeMap<u8, f64> = BTreeMap::new();
    for cz in (-REACH..=REACH).step_by(STEP) {
        for cx in (-REACH..=REACH).step_by(STEP) {
            let cols = gen.columns(0, cx, cz);
            let low = cols.iter().map(|c| c.height).min().unwrap_or(0) - UNDER;
            let high = cols.iter().map(|c| c.height).max().unwrap_or(0) + OVER;
            let first = low.div_euclid(cs);
            let stack: Vec<_> = (first..=high.div_euclid(cs))
                .map(|cy| gen.generate(ChunkPos::new(0, cx, cy, cz)))
                .collect();
            for (i, c) in cols.iter().enumerate() {
                let (lx, lz) = (i % CS, i / CS);
                let (x, z) = (cx * cs + lx as i32, cz * cs + lz as i32);
                if plan
                    .landmarks
                    .iter()
                    .any(|l| ((x - l.x) as f32).hypot((z - l.z) as f32) < l.radius + BUILT)
                {
                    continue;
                }
                let away = f64::from(x).hypot(f64::from(z));
                let near = nearest.entry(c.biome as u8).or_insert(f64::MAX);
                *near = near.min(away);
                let t = all.entry(c.biome as u8).or_default();
                t.columns += 1;
                t.heights.push(c.height);
                let at = |y: i32| {
                    let k = (y.div_euclid(cs) - first) as usize;
                    stack[k].get(idx(lx, y.rem_euclid(cs) as usize, lz)) as usize
                };
                add(&mut t.top, at(c.height), 1.0);
                for y in c.height - UNDER..c.height {
                    add(&mut t.under, at(y), 1.0);
                }
                for y in c.height + 1..=c.height + OVER {
                    // Air and water are not things that stand on the ground.
                    let id = at(y);
                    if DEFS
                        .get(id)
                        .is_some_and(|d| d.name != "air" && !d.name.contains("water"))
                    {
                        add(&mut t.over, id, 1.0);
                    }
                }
                if let Some(id) =
                    place(seed, &plan, x, z, c).and_then(|p| ground::plant_block(p.name))
                {
                    t.planted += 1;
                    add(&mut t.plants, id as usize, 1.0);
                }
                // The trees the ground would grow here, over an even spread of the roll that picks them.
                let dry = if c.biome == Biome::Beach {
                    c.height >= c.water
                } else {
                    c.height > c.water + 2
                };
                if dry && c.tree_density > 0.0 && i % 16 == 0 {
                    for r in 0..20 {
                        let sp = tree::choose(c.biome, c.height, (r as f32 + 0.5) / 20.0);
                        *t.trees.entry(species_name(sp)).or_default() += f64::from(c.tree_density);
                    }
                }
            }
        }
    }
    for (b, d) in nearest {
        if let Some(t) = all.get_mut(&b) {
            t.nearest.push(d);
        }
    }
    all
}

/// The share of herds of each kind in a biome, over the slots of a real world.
fn herds(b: Biome) -> String {
    if !creatures::grassy(b) {
        return "[]".into();
    }
    let mut count: BTreeMap<&str, f64> = BTreeMap::new();
    let mut whole = 0.0;
    for x in -150..150 {
        for z in -150..150 {
            if let Some(slot) = spawn::slot(SEEDS[0], (x, z)) {
                *count
                    .entry(creatures::species(&slot, b).name())
                    .or_default() += 1.0;
                whole += 1.0;
            }
        }
    }
    let mut v: Vec<_> = count.into_iter().collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1));
    arr(v
        .iter()
        .map(|(k, c)| format!("[{},{}]", s(k), n(c / whole))))
}

/// Small life that suits a biome, best suited first.
fn small_life(b: Biome) -> String {
    use ambient_life::Kind as Small;
    arr([
        (Small::Bird, "Birds"),
        (Small::Butterfly, "Butterflies"),
        (Small::Firefly, "Fireflies"),
    ]
    .iter()
    .filter(|(k, _)| biome_fit(*k, b) > 0.0)
    .map(|(_, name)| s(name)))
}

fn biomes() -> String {
    let all = survey();
    let land: u64 = all
        .iter()
        .filter(|(b, _)| **b != Biome::Ocean as u8)
        .map(|(_, t)| t.columns)
        .sum();
    let none = Tally::default();
    arr(BIOMES.iter().map(|&b| {
        let t = all.get(&(b as u8)).unwrap_or(&none);
        let mut h = t.heights.clone();
        h.sort_unstable();
        let pct = |p: usize| h.get(h.len() * p / 100).copied().unwrap_or(0);
        let mut near = t.nearest.clone();
        near.sort_by(f64::total_cmp);
        let columns = (t.columns as f64).max(1.0);
        let trees: f64 = t.trees.values().sum();
        let mut wood: Vec<_> = t.trees.iter().collect();
        wood.sort_by(|a, b| b.1.total_cmp(a.1));
        let over: f64 = t.over.values().map(|x| x.1).sum();
        let pool = fishing::pool(b);
        let bites: u32 = pool.iter().map(|x| x.1).sum();
        let local = seasons::weather_local(b);
        format!(
            "{{\"key\":\"{b:?}\",\"name\":{},\"hex\":{},\"land\":{},\"worlds\":{},\"near\":{},\"low\":{},\"high\":{},\
             \"plantCover\":{},\"top\":{},\"under\":{},\"over\":{},\"plants\":{},\"trees\":{},\"fish\":{},\"pearl\":{},\
             \"herds\":{},\"small\":{},\"wet\":{},\"snow\":\"{}\",\"spawn\":{}}}",
            s(biome_names::name(b)),
            hex(biome_names::color(b)),
            n(if b == Biome::Ocean { 0.0 } else { t.columns as f64 / land.max(1) as f64 }),
            near.len(),
            near.get(near.len() / 2).copied().unwrap_or(0.0).round(),
            pct(5),
            pct(95),
            n(t.planted as f64 / columns),
            shares(&t.top, columns),
            shares(&t.under, columns * f64::from(UNDER)),
            shares(&t.over, over.max(1.0)),
            shares(&t.plants, t.planted.max(1) as f64),
            arr(wood
                .iter()
                .filter(|(_, x)| **x / trees >= 0.005)
                .map(|(k, x)| format!("[{},{}]", s(k), n(*x / trees)))),
            arr(pool.iter().map(|&(i, w)| format!(
                "[{},{},{}]",
                s(fishing::FISH[i].name),
                s(fishing::FISH[i].raw),
                n(f64::from(w) / f64::from(bites))
            ))),
            n(f64::from(fishing::pearl_chance(b, 0.0))),
            herds(b),
            small_life(b),
            n(f64::from(local.wet)),
            match (local.never_snow, local.always_snow) {
                (true, _) => "never",
                (_, true) => "always",
                _ => "winter",
            },
            terrane_core::terrain::is_spawn_biome(b),
        )
    }))
}

fn creature(e: &bestiary::Entry) -> String {
    let (k, d) = (e.kind, e.kind.def());
    let fleeces = if k == Kind::Sheep {
        let mut c: BTreeMap<String, f64> = BTreeMap::new();
        for i in 0..20_000 {
            if let Some(slot) = spawn::slot(SEEDS[0], (i, 0)) {
                for m in 0..slot.size {
                    *c.entry(format!("{:?}", spawn::fleece(&slot, m)))
                        .or_default() += 1.0;
                }
            }
        }
        let whole: f64 = c.values().sum();
        arr(Fleece::ALL.iter().map(|f| {
            let name = format!("{f:?}");
            let share = c.get(&name).copied().unwrap_or(0.0) / whole;
            format!("[{},{}]", s(&name), n(share))
        }))
    } else {
        "[]".into()
    };
    let farm = livestock::of(k).map_or("null".into(), |l| {
        let gives = match l.produce {
            livestock::Produce::Nothing => "null".into(),
            livestock::Produce::Fleece => "\"fleece\"".into(),
            livestock::Produce::Item { key, .. } => s(key),
        };
        format!(
            "{{\"feed\":{},\"gives\":{gives},\"every\":{}}}",
            s(l.feed),
            l.full_for
        )
    });
    format!(
        "{{\"key\":\"{}\",\"name\":{},\"family\":{},\"glyph\":{},\"hex\":{},\"blurb\":{},\"hostile\":{},\"health\":{},\
         \"walk\":{},\"run\":{},\"xp\":{},\"skittish\":{},\"height\":{},\"damage\":{},\"cap\":{},\"drops\":{},\
         \"fleeces\":{fleeces},\"farm\":{farm}}}",
        d.name.to_lowercase(),
        s(d.name),
        s(e.family.name()),
        s(glyphs::bestiary_code(e.sprite).unwrap_or("")),
        hex(e.colour.rgb()),
        s(e.blurb),
        k.hostile(),
        d.health,
        n(f64::from(d.walk)),
        n(f64::from(d.run)),
        d.xp,
        d.skittish,
        n(f64::from(d.height)),
        match k {
            Kind::Zombie => creatures::ZOMBIE_HIT,
            Kind::Skeleton => creatures::ARROW_DAMAGE,
            _ => 0.0,
        },
        match k {
            Kind::Zombie => creatures::ZOMBIE_CAP,
            Kind::Skeleton => creatures::SKELETON_CAP,
            _ => creatures::cap_of(k),
        },
        arr(drops::listed(k).iter().map(|r| format!(
            "[{},{},{},{},{},{}]",
            s(r.item),
            r.min,
            r.max,
            n(f64::from(r.chance)),
            r.when.min_level,
            hex(drops::chance_rarity(r.chance).colour())
        ))),
    )
}

fn main() {
    let climate = seasons::climate();
    let cs = |v: &[f32]| arr(v.iter().map(|x| n(f64::from(*x))));
    println!(
        "{{\"seeds\":{SEEDS:?},\"reach\":{},\"biomes\":{},\n\"creatures\":{},\n\"climate\":{},\"cold\":{},\"seasons\":{},\
         \"tiers\":{:?},\"milestones\":{},\"herd\":[{},{}],\"clear\":{}}}",
        REACH * CS as i32,
        biomes(),
        arr(bestiary::ENTRIES.iter().map(creature)),
        arr(climate.chances.iter().map(|c| cs(c))),
        cs(&climate.cold),
        arr(seasons::NAMES.iter().map(|x| s(x))),
        bestiary::TIER_KILLS,
        bestiary::MILESTONES,
        spawn::HERD_MIN,
        spawn::HERD_MAX,
        creatures::HOSTILE_CLEAR,
    );
}
