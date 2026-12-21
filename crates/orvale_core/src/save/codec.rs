//! The text format of a player save, its checksum, and its version rules.
//!
//! A save is plain text, so a person can read it, and each line names one thing, so a new item, stat or field can
//! be added without breaking an old save. The file starts with three header lines, then the body:
//!
//! ```text
//! ORVALE-SAVE 1        format version (the number after the name)
//! crc 1f2e3d4c         CRC-32 of every byte after this line, in hex
//! saved 1765000000     when it was written, Unix seconds
//! seed 2026            ...then the body, one fact per line, ending with `end`
//! ```
//!
//! Body lines (every key is a stable name; `-` means none):
//!
//! - `seed <n>`, `mode <key>`, `slots <n>`
//! - `eye <x> <y> <z>`, `look <yaw> <pitch>`, `flying <0|1>`: where the player is (absent: spawn view)
//! - `bag <slot> material <key> <count>` or `bag <slot> gear <item> <prefix|->`
//! - `hotbar <key 0-8> <bag slot|->`, `selected <key 0-8>`
//! - `equip tool <action> <item> <prefix|->`, `equip armour <cloak|vest|boots> ...`, `equip accessory <0|1> ...`
//! - `talisman <item> <prefix|->` (one per talisman in the Talismans bag), `talisman_room <n>` (its capacity)
//! - `sack <key> <count>` (one per material stored in the Sack of Sacks; the sack is the material's own, `gameplay/sack.rs`)
//! - Gear lines (`bag`, `equip`, `drop`) may end in one more word, the enchants: `orvale:keenedge*5,orvale:siphon*2`
//! - `enchanting <xp>`: the Enchanting skill's XP, a whole number
//! - `player_xp <xp>`: the player's XP total (`gameplay/xp.rs`)
//! - `hearth_emblem <n>` (the emblem worn), `hearth_find <kind> <key>` (a first-time find: biome, craft, catch or slay; spaces in the key are `~`)
//! - `companion <item> <prefix|->` (one per companion in the pen), `companion_room <n>`, `companion_xp <item> <xp>`,
//!   `companion_active <item>` (after the companions, so the one at your side is already in the pen)
//! - `bestiary <creature> <kills> <deaths>`: the Bestiary's counts, one line per creature met (`gameplay/bestiary.rs`)
//! - `qtrack <quest key>`: a quest pinned to the sidebar (`hub/quests.rs`), one line each (older builds skip it)
//! - `meal <food key> <seconds left>`: a food still running (`food.rs`), one line each (older builds skip it)
//! - `race <kind>` and `character <name>`: the character's body and its name (older builds skip both)
//! - `xp <stat key> <milli-XP>` (v4: a whole number, 1 XP = 1000; v3 and older wrote decimal XP), `press <action key> <count>`, `streak <count>`
//! - `grid <cell 0-3> <material key|-> <count>`: what the crafting cell really holds (v6; before, a cell was a copy of a
//!   kind and the line is dropped on upgrade)
//!
//! Reading is forgiving on purpose: an unknown first word is skipped (a newer minor line), a missing line takes its
//! default, and an item this build does not have is dropped and named in the notes. Only a bad header, a bad
//! checksum, or a missing `seed` or `end` makes the whole file unreadable.
//!
//! Changing the format: bump `VERSION`, add one step to `MIGRATIONS` that rewrites the old lines into the new
//! ones, and never edit a step that has shipped. Old files then load through the chain.
use super::{GroundDrop, Pose, Snapshot};
use crate::gameplay::{
    action::Action,
    data,
    inventory::{Hotbar, Inventory, Stack, DEFAULT_SLOTS, HOTBAR_SIZE, STACK_LIMIT},
    item::{Armour, Gear, Trinket},
    profile::Profile,
};
use crate::mode::GameMode;
use std::collections::BTreeSet;
use std::fmt::Write as _;

pub const MAGIC: &str = "ORVALE-SAVE";
/// The version this build writes. Files with a higher number are refused (and never overwritten).
pub const VERSION: u32 = 6;

/// One migration step: rewrites the body lines from one version to the next.
pub type Step = fn(&mut Vec<String>);

/// `MIGRATIONS[v - 1]` takes version `v` to `v + 1`. Its length must stay `VERSION - 1` (a test checks it).
pub const MIGRATIONS: &[Step] = &[
    to_canonical_keys,
    to_trinkets,
    to_milli_xp,
    to_collections,
    to_real_grid,
];

/// Milli-XP per XP. Stat XP is stored as a whole number of thousandths, so a save holds no float and reads back the same.
pub use crate::gameplay::profile::XP_SCALE;

/// Version 2 to 3: the armour and trinket slots change. The cloak leaves armour for its trinket slot, and the four
/// armour pieces are now helmet, chestplate, leggings and boots. Only the `equip armour cloak` line changes here.
/// The loader places each piece by its item, so an `equip accessory N` line from an old save still finds its slot.
// Takes a `Vec` like every step; the lint does not apply.
#[allow(clippy::ptr_arg)]
fn to_trinkets(lines: &mut Vec<String>) {
    for line in lines.iter_mut() {
        if line.starts_with("equip armour cloak ") {
            *line = line.replacen("equip armour cloak ", "equip accessory cloak ", 1);
        }
    }
}

/// Version 3 to 4: stat XP is stored in milli-XP (a whole number, 1 XP = 1000) instead of a decimal. Every `xp` line in a
/// version 3 body is XP, so every value is rounded to the nearest milli-XP. A value that is not a number is left for
/// the reader to skip and name, as before.
#[allow(clippy::ptr_arg)]
fn to_milli_xp(lines: &mut Vec<String>) {
    for line in lines.iter_mut() {
        let t = tokens(line.as_str());
        if let ["xp", key, value] = t.as_slice() {
            if let Ok(v) = value.parse::<f64>() {
                if v.is_finite() && v >= 0.0 {
                    *line = format!("xp {key} {}", (v * XP_SCALE).round() as u64);
                }
            }
        }
    }
}

/// Version 5 to 6: the crafting grid holds real items. Before, a cell only named a kind and a count and the bag kept
/// the materials, so a version 5 `grid` line is a copy. Keeping it would put those items in the grid on top of the
/// bag's own, so the lines are dropped and the bag stays as it was.
#[allow(clippy::ptr_arg)]
fn to_real_grid(lines: &mut Vec<String>) {
    lines.retain(|l| !l.starts_with("grid "));
}

/// Version 4 to 5: the Collections store. Its counts were the bag's stacks until now, so each material's bag total
/// becomes its starting count (lifetime counts can only grow from here). Tiers are claimed on load (see `settle`).
#[allow(clippy::ptr_arg)]
fn to_collections(lines: &mut Vec<String>) {
    let mut totals: std::collections::BTreeMap<String, u32> = std::collections::BTreeMap::new();
    for line in lines.iter() {
        if let ["bag", _, "material", key, count] = tokens(line.as_str()).as_slice() {
            if let Ok(n) = count.parse::<u32>() {
                let t = totals.entry((*key).to_owned()).or_insert(0);
                *t = t.saturating_add(n);
            }
        }
    }
    let at = lines
        .iter()
        .rposition(|l| l == "end")
        .unwrap_or(lines.len());
    for (i, (key, n)) in totals.into_iter().enumerate() {
        lines.insert(at + i, format!("collect {key} {n} 0"));
    }
}

/// Version 1 to 2: the content keys (materials, gear, prefixes) gain the `orvale:` namespace. Only the key fields of
/// `bag ... material`, `bag ... gear`, `equip` and `grid` change, and a `-` (none) stays as it is. Reading accepts both
/// forms, so a file that skipped this step would still load.
// `Step` takes a `Vec` (a later step may push a line), so this must too: the lint does not apply.
#[allow(clippy::ptr_arg)]
fn to_canonical_keys(lines: &mut Vec<String>) {
    for line in lines.iter_mut() {
        let fields: &[usize] = {
            let t = tokens(line.as_str());
            match (t.first().copied(), t.get(2).copied()) {
                (Some("bag"), Some("material")) => &[3],
                (Some("bag"), Some("gear")) => &[3, 4],
                (Some("equip"), _) => &[3, 4],
                (Some("grid"), _) => &[2],
                _ => continue,
            }
        };
        let mut t: Vec<String> = tokens(line.as_str())
            .iter()
            .map(|w| (*w).to_owned())
            .collect();
        for &i in fields {
            if let Some(key) = t.get_mut(i) {
                if key != NONE && !key.starts_with("orvale:") {
                    *key = format!("orvale:{key}");
                }
            }
        }
        *line = t.join(" ");
    }
}

/// Keys that were renamed: the old key, then the key it became. Reading maps the old one to the new.
/// Redstone was renamed Redspark (7 Dec): saves naming `orvale:redstone_dust` read as `orvale:redspark_dust`.
/// Olive grass was retired on 8 Dec 2026: saves naming it read as the grass block (the same list as
/// `ids::RETIRED_BLOCKS`, kept here for the bag and drops).
const ALIASES: &[(&str, &str)] = &[
    ("redstone_dust", "redspark_dust"),
    ("olive_grass", "grass"),
    ("olive_light", "grass"),
    ("olive_grass_slab", "grass_slab"),
    ("olive_grass_slab_top", "grass_slab_top"),
];

/// Most bag slots a save may name, so a damaged header cannot ask for a huge bag.
const MAX_SLOTS: usize = 512;
/// Most ground drops a save keeps: the newest, when the world had more. Also the most a file may name.
pub const MAX_DROPS: usize = 64;

const NONE: &str = "-";

#[derive(Debug, PartialEq, Eq)]
pub enum DecodeError {
    /// Not readable: the text says why.
    Corrupt(String),
    /// Written by a newer Orvale, with this format version.
    Newer(u32),
}

/// A save that read back, with what was recovered on the way.
#[derive(Debug, PartialEq)]
pub struct Decoded {
    pub snapshot: Snapshot,
    pub saved_at: u64,
    /// Whether the save holds its own button ledger (`button` lines). Saves from before #285 do not, and their
    /// ledger lives in the old `buttons/<seed>.txt` file instead.
    pub ledger_saved: bool,
    /// Plain-language notes for the player (for example, items this build no longer has). Empty when all was well.
    pub notes: Vec<String>,
}

fn corrupt(why: &str) -> DecodeError {
    DecodeError::Corrupt(why.to_owned())
}

/// Writes a whole save file for `snapshot`, stamped with `saved_at` (Unix seconds).
pub fn encode(snapshot: &Snapshot, saved_at: u64) -> Vec<u8> {
    let content = format!("saved {saved_at}\n{}", encode_body(snapshot));
    format!(
        "{MAGIC} {VERSION}\ncrc {:08x}\n{content}",
        crc32(content.as_bytes())
    )
    .into_bytes()
}

/// The body lines of a save, without the header. Two equal bodies mean the same player state.
pub fn encode_body(s: &Snapshot) -> String {
    let mut o = String::new();
    let _ = writeln!(o, "seed {}", s.seed);
    let _ = writeln!(o, "mode {}", s.mode.key());
    if let Some(p) = s.pose {
        let _ = writeln!(o, "eye {} {} {}", p.eye[0], p.eye[1], p.eye[2]);
        let _ = writeln!(o, "look {} {}", p.yaw, p.pitch);
        let _ = writeln!(o, "flying {}", u8::from(p.flying));
    }
    let bag = s.profile.inventory.slots();
    let _ = writeln!(o, "slots {}", bag.len());
    for (i, stack) in bag.iter().enumerate() {
        match stack {
            Some(Stack::Material { key, count }) => {
                let _ = writeln!(o, "bag {i} material {key} {count}");
            }
            Some(Stack::Gear(gear)) => {
                let _ = writeln!(o, "bag {i} gear {} {}", gear.item, gear_tail(gear));
            }
            None => {}
        }
    }
    let hotbar = &s.profile.hotbar;
    for key in 0..HOTBAR_SIZE {
        let slot = hotbar
            .binding(key)
            .map_or(NONE.to_owned(), |slot| slot.to_string());
        let _ = writeln!(o, "hotbar {key} {slot}");
    }
    let _ = writeln!(o, "selected {}", hotbar.selected());
    let eq = &s.profile.equipment;
    for (action, gear) in Action::ALL.iter().zip(&eq.tools) {
        write_gear(&mut o, "tool", action.key(), gear.as_ref());
    }
    for (armour, gear) in Armour::ALL.iter().zip(&eq.armour) {
        write_gear(&mut o, "armour", armour_key(*armour), gear.as_ref());
    }
    for (trinket, gear) in Trinket::ALL.iter().zip(&eq.accessories) {
        write_gear(&mut o, "accessory", trinket.key(), gear.as_ref());
    }
    // The Talismans bag. Older builds skip the unknown first word, so no version bump.
    let bag = &s.profile.talismans;
    let _ = writeln!(o, "talisman_room {}", bag.capacity());
    for gear in bag.items() {
        let _ = writeln!(o, "talisman {} {}", gear.item, gear_tail(gear));
    }
    // The sacks' contents. Older builds skip the unknown first word, so no version bump.
    for (key, count) in s.profile.sacks.items() {
        let _ = writeln!(o, "sack {key} {count}");
    }
    // The Enchanting skill. Older builds skip the unknown first word, so no version bump.
    if s.profile.enchanting.xp != 0 {
        let _ = writeln!(o, "enchanting {}", s.profile.enchanting.xp);
    }
    if s.profile.xp.total != 0 {
        let _ = writeln!(o, "player_xp {}", s.profile.xp.total);
    }
    // A read-only peek for the launcher, which cannot compute levels: the seven skill levels (HubSkill::ALL order),
    // then the Hearth Level and its fill in thousandths. Never read back. Older builds skip the unknown first word.
    {
        use crate::hub::{hearth_level, skills};
        let levels: Vec<String> = skills::HubSkill::ALL
            .iter()
            .map(|&k| skills::level(&s.profile, k).to_string())
            .collect();
        let h = hearth_level(&s.profile);
        let _ = writeln!(
            o,
            "peek {} {} {}",
            levels.join(","),
            h.level,
            (h.fill().clamp(0.0, 1.0) * 1000.0) as u32
        );
    }
    // Hearth Level's first-time finds (the level itself is derived). Older builds skip the unknown first word.
    for (kind, key) in s.profile.hearth.finds() {
        let _ = writeln!(o, "hearth_find {} {}", kind.word(), key.replace(' ', "~"));
    }
    if let Some(i) = s.profile.hearth.emblem {
        let _ = writeln!(o, "hearth_emblem {i}");
    }
    // The Companions pen, each companion's XP (kept by key, in or out of the pen) and the one at your side.
    let pen = &s.profile.companions;
    let _ = writeln!(o, "companion_room {}", pen.capacity());
    for gear in pen.items() {
        let _ = writeln!(o, "companion {} {}", gear.item, gear_tail(gear));
    }
    for (key, xp) in pen.all_xp() {
        if *xp > 0 {
            let _ = writeln!(o, "companion_xp {key} {xp}");
        }
    }
    if let Some(key) = pen.active_key() {
        let _ = writeln!(o, "companion_active {key}");
    }
    if pen.show != crate::gameplay::companion::Show::default() {
        let _ = writeln!(o, "companion_show {}", pen.show.words().join(" "));
    }
    if let Some(race) = s.profile.race {
        let _ = writeln!(o, "race {}", race.name().to_ascii_lowercase());
    }
    if !s.profile.name.is_empty() {
        let _ = writeln!(o, "character {}", s.profile.name.replace('\n', " "));
    }
    // The Bestiary. Older builds skip the unknown first word, so no version bump.
    for (kind, kills, deaths) in s.profile.bestiary.entries() {
        let _ = writeln!(
            o,
            "bestiary {} {kills} {deaths}",
            kind.name().to_ascii_lowercase()
        );
    }
    // Foods still running. Older builds skip the unknown first word, so no version bump.
    for a in s.profile.meals.active() {
        let _ = writeln!(o, "meal {} {:.1}", a.key, a.left);
    }
    // Pinned quests. Older builds skip the unknown first word, so no version bump.
    if s.profile.guide != 0 || s.profile.guide_paid != 0 {
        let _ = writeln!(o, "guide {} {}", s.profile.guide, s.profile.guide_paid);
    }
    for k in &s.profile.quest_tracks {
        let _ = writeln!(o, "qtrack {k}");
    }
    for (i, milli) in s.profile.xp_milli_by_index().iter().enumerate() {
        if *milli != 0 {
            if let Some(stat) = data::STATS.get(i) {
                let _ = writeln!(o, "xp {} {milli}", stat.key);
            }
        }
    }
    let counts = s.profile.press_counts();
    for action in Action::ALL {
        let _ = writeln!(o, "press {} {}", action.key(), counts[action.index()]);
    }
    let _ = writeln!(o, "streak {}", s.profile.streak().count());
    for (i, cell) in s.grid.iter().enumerate() {
        match cell {
            Some((key, n)) => {
                let _ = writeln!(o, "grid {i} {key} {n}");
            }
            None => {
                let _ = writeln!(o, "grid {i} {NONE}");
            }
        }
    }
    // Ground drops: `drop <x> <y> <z> material <key> <count>` or `drop <x> <y> <z> gear <item> <prefix|->`, newest last.
    let kept = s.drops.len().saturating_sub(MAX_DROPS);
    for drop in &s.drops[kept..] {
        let [x, y, z] = drop.at;
        match &drop.stack {
            Stack::Material { key, count } => {
                let _ = writeln!(o, "drop {x} {y} {z} material {key} {count}");
            }
            Stack::Gear(gear) => {
                let _ = writeln!(o, "drop {x} {y} {z} gear {} {}", gear.item, gear_tail(gear));
            }
        }
    }
    // Button lines: `button stat.grain=4`. Older versions skip the unknown first word, so no version bump.
    for line in crate::buttons::save::to_text(&s.profile.buttons).lines() {
        let _ = writeln!(o, "button {line}");
    }
    for (key, count, tier) in s.profile.collections.items() {
        let _ = writeln!(o, "collect {key} {count} {tier}");
    }
    for key in s.profile.collections.recipes() {
        let _ = writeln!(o, "unlock recipe {key}");
    }
    for key in s.profile.collections.favourites() {
        let _ = writeln!(o, "favourite {key}");
    }
    for key in s.profile.collections.buffs() {
        let _ = writeln!(o, "unlock buff {key}");
    }
    o.push_str("end\n");
    o
}

fn write_gear(o: &mut String, group: &str, name: &str, gear: Option<&Gear>) {
    if let Some(gear) = gear {
        let _ = writeln!(o, "equip {group} {name} {} {}", gear.item, gear_tail(gear));
    }
}

/// The fields after a gear line's item key: its prefix (or `-`), then its enchants when it has any, as one word:
/// `orvale:keenedge*5,orvale:siphon*2`. Older builds see a line with one word too many and drop it.
fn gear_tail(gear: &Gear) -> String {
    let prefix = gear.prefix.unwrap_or(NONE);
    if gear.enchants.is_empty() {
        return prefix.to_string();
    }
    let list: Vec<String> = gear
        .enchants
        .iter()
        .map(|e| format!("{}*{}", e.key, e.level))
        .collect();
    format!("{prefix} {}", list.join(","))
}

fn armour_key(armour: Armour) -> &'static str {
    match armour {
        Armour::Helmet => "helmet",
        Armour::Chestplate => "chestplate",
        Armour::Leggings => "leggings",
        Armour::Boots => "boots",
    }
}

/// Reads a whole save file: header, checksum, migrations, then the body.
pub fn decode(bytes: &[u8]) -> Result<Decoded, DecodeError> {
    let text = std::str::from_utf8(bytes).map_err(|_| corrupt("the file is not text"))?;
    let (head, rest) = text
        .split_once('\n')
        .ok_or_else(|| corrupt("the file is empty or cut short"))?;
    let version = head
        .strip_prefix(MAGIC)
        .and_then(|v| v.trim().parse::<u32>().ok())
        .filter(|v| *v >= 1)
        .ok_or_else(|| corrupt("it is not an Orvale save"))?;
    if version > VERSION {
        return Err(DecodeError::Newer(version));
    }
    let (crc_line, content) = rest
        .split_once('\n')
        .ok_or_else(|| corrupt("the file is cut short"))?;
    let stored = crc_line
        .strip_prefix("crc ")
        .and_then(|h| u32::from_str_radix(h.trim(), 16).ok())
        .ok_or_else(|| corrupt("the checksum line is missing"))?;
    if crc32(content.as_bytes()) != stored {
        return Err(corrupt(
            "the checksum does not match, so the file was damaged or cut short",
        ));
    }
    let mut lines: Vec<String> = content.lines().map(str::to_owned).collect();
    upgrade(&mut lines, version, MIGRATIONS);
    read_body(&lines)
}

/// Runs the migration steps that take a file from `from` up to the current version.
pub fn upgrade(lines: &mut Vec<String>, from: u32, steps: &[Step]) {
    for step in steps.iter().skip(from.max(1) as usize - 1) {
        step(lines);
    }
}

/// CRC-32 (the zip and PNG polynomial). Catches a flipped bit or a cut-short file.
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

fn tokens(line: &str) -> Vec<&str> {
    line.split_whitespace().collect()
}

/// A position from three text values, when all three are finite numbers.
fn point(v: [&str; 3]) -> Option<[f32; 3]> {
    let [x, y, z] = v.map(|t| t.parse::<f32>().ok().and_then(finite));
    Some([x?, y?, z?])
}

fn finite(v: f32) -> Option<f32> {
    v.is_finite().then_some(v)
}

/// The item key a file names, after any rename. A canonical `orvale:` id names the same key as the bare one, so
/// a file written either way reads the same. `None` when this build has no such key.
/// The static key of a stack a save names: a material (`orvale:oak_log`) or a block item (`cobble`, `grass_tuft`).
/// `None` for a key this build does not have. Air and water are not items, so they are `None` too.
pub(crate) fn stack_key(key: &str) -> Option<&'static str> {
    data::material(resolve(key)).map(|def| def.key).or_else(|| {
        crate::gameplay::inventory::item_block(resolve(key))
            .and_then(crate::blocks::def)
            .map(|block| block.name)
    })
}

/// The Collections key a `collect` line names, after any rename. A renamed material keeps its `orvale:` prefix, and a
/// block item (such as `cobble`) keeps no prefix.
fn collect_key(key: &str) -> String {
    let bare = key.strip_prefix("orvale:").unwrap_or(key);
    let new = resolve(bare);
    match (new == bare, key.starts_with("orvale:")) {
        (true, _) => key.to_owned(),
        (false, true) => format!("orvale:{new}"),
        (false, false) => new.to_owned(),
    }
}

fn resolve(key: &str) -> &str {
    let key = key.strip_prefix("orvale:").unwrap_or(key);
    ALIASES
        .iter()
        .find(|(old, _)| *old == key)
        .map_or(key, |(_, new)| new)
}

/// Everything read from the body, filled in line by line.
struct Reader {
    seed: Option<u64>,
    saved_at: Option<u64>,
    mode: GameMode,
    eye: Option<[f32; 3]>,
    look: Option<(f32, f32)>,
    flying: bool,
    profile: Profile,
    hotbar_seen: bool,
    xp: Vec<f64>,
    press: [u32; 6],
    streak: u32,
    grid: [Option<(&'static str, u32)>; 4],
    drops: Vec<GroundDrop>,
    /// Keys this build does not have, to name in the notes.
    dropped: BTreeSet<String>,
    /// Known lines whose values would not parse.
    bad_lines: usize,
    unknown_mode: Option<String>,
    /// The `button` lines, joined, for `buttons::save::from_text`.
    buttons: String,
}

fn read_body(lines: &[String]) -> Result<Decoded, DecodeError> {
    if lines.last().map(String::as_str) != Some("end") {
        return Err(corrupt("the save ends early"));
    }
    // The bag size comes first, because the bag lines need it. Never smaller than a new player's bag.
    let bag = lines
        .iter()
        .find_map(|l| match tokens(l).as_slice() {
            ["slots", n] => n.parse::<usize>().ok(),
            _ => None,
        })
        .unwrap_or(DEFAULT_SLOTS)
        .clamp(DEFAULT_SLOTS, MAX_SLOTS);
    let mut profile = Profile::new();
    profile.inventory = Inventory::new(bag);
    profile.hotbar = Hotbar::default();
    let mut r = Reader {
        seed: None,
        saved_at: None,
        mode: GameMode::default(),
        eye: None,
        look: None,
        flying: false,
        profile,
        hotbar_seen: false,
        xp: vec![0.0; data::STATS.len()],
        press: [0; 6],
        streak: 0,
        grid: [None; 4],
        drops: Vec::new(),
        dropped: BTreeSet::new(),
        bad_lines: 0,
        unknown_mode: None,
        buttons: String::new(),
    };
    for line in lines {
        if !r.line(&tokens(line), bag) {
            r.bad_lines += 1;
        }
    }
    let seed = r.seed.ok_or_else(|| corrupt("it names no world"))?;
    if !r.hotbar_seen {
        // A save with no hotbar lines predates them: bind the keys as a new player's are.
        for key in 0..HOTBAR_SIZE {
            r.profile.hotbar.bind(key, key);
        }
    }
    r.profile.restore_progress(&r.xp, r.press, r.streak);
    r.profile.buttons = crate::buttons::save::from_text(&r.buttons);
    let pose = r.eye.zip(r.look).map(|(eye, (yaw, pitch))| Pose {
        eye,
        yaw,
        pitch,
        flying: r.flying,
    });
    if r.drops.len() > MAX_DROPS {
        r.drops.drain(..r.drops.len() - MAX_DROPS);
    }
    let mut notes = Vec::new();
    if !r.dropped.is_empty() {
        let names: Vec<&str> = r.dropped.iter().map(String::as_str).collect();
        notes.push(format!(
            "Some saved things are not in this version of Orvale, so they were removed: {}.",
            names.join(", ")
        ));
    }
    if let Some(mode) = &r.unknown_mode {
        notes.push(format!(
            "The game mode \"{mode}\" is not known, so Survival was used."
        ));
    }
    if r.bad_lines > 0 {
        notes.push(format!(
            "{} line(s) of the save could not be read and were skipped.",
            r.bad_lines
        ));
    }
    // Tiers the counts reach but the save does not record (a save from before the store) are claimed here.
    r.profile.collections.settle();
    let ledger_saved = lines.iter().any(|l| l.starts_with("button "));
    Ok(Decoded {
        ledger_saved,
        snapshot: Snapshot {
            seed,
            mode: r.mode,
            pose,
            profile: r.profile,
            grid: r.grid,
            drops: r.drops,
        },
        saved_at: r.saved_at.unwrap_or(0),
        notes,
    })
}

impl Reader {
    /// Applies one body line. False when the line is one this version knows but its values do not parse.
    /// Unknown first words are skipped and count as read.
    fn line(&mut self, t: &[&str], bag: usize) -> bool {
        match t {
            [] | ["end"] | ["slots", _] => true,
            ["saved", at] => self.set(at.parse().ok(), |r, v| r.saved_at = Some(v)),
            ["seed", v] => self.set(v.parse().ok(), |r, v| r.seed = Some(v)),
            ["mode", key] => {
                match GameMode::from_key(key) {
                    Some(mode) => self.mode = mode,
                    None => self.unknown_mode = Some((*key).to_owned()),
                }
                true
            }
            ["eye", x, y, z] => {
                let eye = [x.parse(), y.parse(), z.parse()];
                match eye {
                    [Ok(x), Ok(y), Ok(z)] => {
                        let v = [finite(x), finite(y), finite(z)];
                        if let [Some(x), Some(y), Some(z)] = v {
                            self.eye = Some([x, y, z]);
                            true
                        } else {
                            false
                        }
                    }
                    _ => false,
                }
            }
            ["look", yaw, pitch] => match (yaw.parse::<f32>(), pitch.parse::<f32>()) {
                (Ok(yaw), Ok(pitch)) => match (finite(yaw), finite(pitch)) {
                    (Some(yaw), Some(pitch)) => {
                        self.look = Some((yaw, pitch));
                        true
                    }
                    _ => false,
                },
                _ => false,
            },
            ["flying", v] => {
                self.flying = *v == "1";
                true
            }
            ["bag", slot, "material", key, count] => self.bag_material(slot, key, count, bag),
            ["bag", slot, "gear", item, prefix, rest @ ..] if rest.len() <= 1 => {
                self.bag_gear(slot, item, prefix, rest.first().copied(), bag)
            }
            ["hotbar", key, slot] => {
                self.hotbar_seen = true;
                match (key.parse::<usize>(), slot.parse::<usize>()) {
                    (Ok(key), Ok(slot)) => self.profile.hotbar.bind(key, slot),
                    (Ok(_), Err(_)) if *slot == NONE => true,
                    _ => false,
                }
            }
            ["selected", key] => self.set(key.parse().ok(), |r, k| {
                r.profile.hotbar.select(k);
            }),
            ["equip", group, name, item, prefix, rest @ ..] if rest.len() <= 1 => {
                self.equip(group, name, item, prefix, rest.first().copied())
            }
            ["xp", key, xp] => match (data::stat_index(resolve(key)), xp.parse::<u64>()) {
                (Some(i), Ok(milli)) => {
                    self.xp[i] = milli as f64 / XP_SCALE;
                    true
                }
                (None, _) => {
                    self.dropped.insert((*key).to_owned());
                    true
                }
                _ => false,
            },
            ["press", key, n] => match (
                Action::ALL.iter().find(|a| a.key() == *key),
                n.parse::<u32>(),
            ) {
                (Some(action), Ok(n)) => {
                    self.press[action.index()] = n;
                    true
                }
                (None, _) => true,
                _ => false,
            },
            ["button", kv] => {
                self.buttons.push_str(kv);
                self.buttons.push('\n');
                true
            }
            ["collect", key, n, t] => match (n.parse::<u32>(), t.parse::<u32>()) {
                (Ok(n), Ok(t)) => {
                    self.profile.collections.restore(&collect_key(key), n, t);
                    true
                }
                _ => false,
            },
            ["unlock", "recipe", key] => {
                self.profile.collections.unlock_recipe(key);
                true
            }
            ["talisman", item, prefix] => {
                match self.gear(item, prefix, None) {
                    Some(gear) if crate::gameplay::talisman::is_talisman(&gear) => {
                        self.profile.talismans.restore(gear)
                    }
                    // Not a talisman in this build: keep it in the Pack rather than lose it.
                    Some(gear) => self.to_bag(gear),
                    None => {
                        self.dropped.insert((*item).to_owned());
                    }
                }
                true
            }
            ["enchanting", xp] => self.set(xp.parse().ok(), |r, xp: u64| {
                r.profile.enchanting.xp = xp;
            }),
            ["player_xp", xp] => self.set(xp.parse().ok(), |r, xp: u64| {
                r.profile.xp.total = xp;
            }),
            ["sack", key, n] => match n.parse::<u32>() {
                Ok(n) => {
                    // A material no sack takes in this build is dropped, as an unknown item is.
                    if !self.profile.sacks.restore(&collect_key(key), n) {
                        self.dropped.insert((*key).to_owned());
                    }
                    true
                }
                Err(_) => false,
            },
            ["talisman_room", n] => self.set(n.parse().ok(), |r, n: usize| {
                r.profile.talismans.set_capacity(n)
            }),
            ["companion", item, prefix] => {
                match self.gear(item, prefix, None) {
                    Some(gear) if crate::gameplay::companion::is_companion(&gear) => {
                        self.profile.companions.restore(gear)
                    }
                    // Not a companion in this build: keep it in the Pack rather than lose it.
                    Some(gear) => self.to_bag(gear),
                    None => {
                        self.dropped.insert((*item).to_owned());
                    }
                }
                true
            }
            ["hearth_emblem", n] => self.set(n.parse().ok(), |r, n: usize| {
                r.profile.hearth.emblem = Some(n)
            }),
            ["hearth_find", kind, key] => match crate::gameplay::hearth::Find::from_word(kind) {
                Some(kind) => {
                    self.profile.hearth.record(kind, &key.replace('~', " "));
                    true
                }
                None => false,
            },
            ["companion_room", n] => self.set(n.parse().ok(), |r, n: usize| {
                r.profile.companions.set_capacity(n)
            }),
            ["companion_xp", item, xp] => self.set(xp.parse().ok(), |r, xp: u64| {
                r.profile.companions.set_xp(item, xp)
            }),
            ["race", name] => {
                self.profile.race = crate::character::Kind::ALL
                    .into_iter()
                    .find(|k| k.name().eq_ignore_ascii_case(name));
                true
            }
            ["character", words @ ..] => {
                self.profile.name = words.join(" ");
                true
            }
            ["bestiary", creature, kills, deaths] => {
                match (
                    crate::creatures::Kind::from_name(creature),
                    kills.parse::<u32>(),
                    deaths.parse::<u32>(),
                ) {
                    (Some(kind), Ok(k), Ok(d)) => {
                        self.profile.bestiary.set(kind, k, d);
                        true
                    }
                    // A creature this build does not have: drop the line.
                    (None, Ok(_), Ok(_)) => true,
                    _ => false,
                }
            }
            ["guide", flags, paid] => {
                self.profile.guide = flags.parse().unwrap_or(0);
                self.profile.guide_paid = paid.parse().unwrap_or(0);
                true
            }
            ["qtrack", key] => {
                // A quest this build does not have is dropped.
                if crate::hub::quests::known_key(key) {
                    crate::hub::quests::track(&mut self.profile, key);
                }
                true
            }
            ["meal", key, left] => match left.parse::<f32>() {
                Ok(left) => {
                    self.profile.meals.restore(key, left);
                    true
                }
                Err(_) => false,
            },
            ["companion_active", item] => {
                self.profile.companions.set_active(item);
                true
            }
            ["companion_show", words @ ..] => {
                self.profile.companions.show = crate::gameplay::companion::Show::from_words(words);
                true
            }
            ["favourite", key] => {
                if !self.profile.collections.is_favourite(key) {
                    self.profile.collections.toggle_favourite(key);
                }
                true
            }
            ["unlock", "buff", key] => {
                self.profile.collections.unlock_buff(key);
                true
            }
            ["streak", n] => self.set(n.parse().ok(), |r, n| r.streak = n),
            ["grid", cell, key, rest @ ..] => {
                let count = match rest {
                    [] => Some(1),
                    [n] => n
                        .parse::<u32>()
                        .ok()
                        .filter(|n| (1..=STACK_LIMIT).contains(n)),
                    _ => None,
                };
                match (cell.parse::<usize>(), count) {
                    (Ok(i), Some(n)) if i < self.grid.len() => {
                        if *key == NONE {
                            self.grid[i] = None;
                        } else {
                            match stack_key(key) {
                                Some(name) => self.grid[i] = Some((name, n)),
                                None => {
                                    self.dropped.insert((*key).to_owned());
                                }
                            }
                        }
                        true
                    }
                    _ => false,
                }
            }
            ["drop", x, y, z, "material", key, count] => {
                match (point([*x, *y, *z]), count.parse::<u32>()) {
                    (Some(at), Ok(count)) if count > 0 => {
                        match data::material(resolve(key)) {
                            Some(def) => self.drops.push(GroundDrop {
                                stack: Stack::Material {
                                    key: def.key,
                                    count: count
                                        .min(crate::gameplay::inventory::stack_limit(def.key)),
                                },
                                at,
                            }),
                            None => {
                                self.dropped.insert((*key).to_owned());
                            }
                        }
                        true
                    }
                    _ => false,
                }
            }
            ["drop", x, y, z, "gear", item, prefix, rest @ ..] if rest.len() <= 1 => {
                match point([*x, *y, *z]) {
                    Some(at) => {
                        match self.gear(item, prefix, rest.first().copied()) {
                            Some(gear) => self.drops.push(GroundDrop {
                                stack: Stack::Gear(gear),
                                at,
                            }),
                            None => {
                                self.dropped.insert((*item).to_owned());
                            }
                        }
                        true
                    }
                    None => false,
                }
            }
            // A word this version does not know: a line from a newer minor change. Skip it.
            _ => true,
        }
    }

    /// Runs `apply` when the value parsed. Returns false when it did not.
    fn set<T>(&mut self, value: Option<T>, apply: impl FnOnce(&mut Self, T)) -> bool {
        match value {
            Some(v) => {
                apply(self, v);
                true
            }
            None => false,
        }
    }

    fn bag_material(&mut self, slot: &str, key: &str, count: &str, bag: usize) -> bool {
        let (Ok(slot), Ok(count)) = (slot.parse::<usize>(), count.parse::<u32>()) else {
            return false;
        };
        if slot >= bag || count == 0 {
            return false;
        }
        match stack_key(key) {
            Some(name) => {
                let stack = Stack::Material {
                    key: name,
                    count: count.min(crate::gameplay::inventory::stack_limit(name)),
                };
                self.profile.inventory.set_slot(slot, Some(stack));
            }
            None => {
                self.dropped.insert(key.to_owned());
            }
        }
        true
    }

    fn bag_gear(
        &mut self,
        slot: &str,
        item: &str,
        prefix: &str,
        enchants: Option<&str>,
        bag: usize,
    ) -> bool {
        let Ok(slot) = slot.parse::<usize>() else {
            return false;
        };
        if slot >= bag {
            return false;
        }
        match self.gear(item, prefix, enchants) {
            Some(gear) => self
                .profile
                .inventory
                .set_slot(slot, Some(Stack::Gear(gear))),
            None => {
                self.dropped.insert(item.to_owned());
            }
        }
        true
    }

    fn equip(
        &mut self,
        group: &str,
        name: &str,
        item: &str,
        prefix: &str,
        enchants: Option<&str>,
    ) -> bool {
        let Some(gear) = self.gear(item, prefix, enchants) else {
            // The item itself is gone from this build: nothing to wear, which is not a damaged line.
            self.dropped.insert(item.to_owned());
            return true;
        };
        if group == "tool" {
            let target = Action::ALL
                .iter()
                .position(|a| a.key() == name)
                .map(|i| &mut self.profile.equipment.tools[i]);
            return match target {
                Some(slot) => {
                    *slot = Some(gear);
                    true
                }
                None => false,
            };
        }
        // Armour and trinkets go where their item says. A piece that cannot be worn (two claim one slot) goes to
        // the bag, so no saved item is lost on load.
        let spare = gear.clone();
        let Ok(displaced) = self.profile.equipment.place(gear) else {
            self.to_bag(spare);
            return true;
        };
        if let Some(old) = displaced {
            self.to_bag(old);
        }
        true
    }

    /// Puts a piece the loader could not wear into the first free bag slot.
    fn to_bag(&mut self, gear: Gear) {
        if self.profile.inventory.add_gear(gear.clone()).is_err() {
            self.dropped.insert(gear.item.to_owned());
        }
    }

    /// A gear piece from its item and prefix keys and its enchant word. `None` when the item is not in this build. An
    /// unknown prefix or enchant drops only itself, and is named in the notes.
    fn gear(&mut self, item: &str, prefix: &str, enchants: Option<&str>) -> Option<Gear> {
        let def = data::item(resolve(item))?;
        let prefix = if prefix == NONE {
            None
        } else {
            match data::prefix(resolve(prefix)) {
                Some(p) => Some(p.key),
                None => {
                    self.dropped.insert(prefix.to_owned());
                    None
                }
            }
        };
        let mut list = Vec::new();
        for word in enchants.unwrap_or("").split(',').filter(|w| !w.is_empty()) {
            let parsed = word.rsplit_once('*').and_then(|(key, level)| {
                let d = crate::gameplay::enchant::def(key)?;
                let level = level.parse::<u8>().ok()?.clamp(1, d.peak());
                Some(crate::gameplay::enchant::Enchantment { key: d.key, level })
            });
            match parsed {
                Some(e)
                    if !list
                        .iter()
                        .any(|x: &crate::gameplay::enchant::Enchantment| x.key == e.key) =>
                {
                    list.push(e)
                }
                Some(_) => {}
                None => {
                    self.dropped.insert(word.to_owned());
                }
            }
        }
        let mut gear = Gear {
            item: def.key,
            prefix,
            enchants: list,
        };
        crate::gameplay::enchant::sort(&mut gear);
        Some(gear)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::gameplay::profile::Profile;

    /// A rich player: bag, hotbar, gear, XP, presses, a streak, a crafting grid, a pose and a game mode.
    pub fn sample() -> Snapshot {
        let mut profile = Profile::new();
        profile
            .inventory
            .add_material("orvale:oak_log", 64)
            .unwrap();
        profile.inventory.add_material("orvale:sap", 5).unwrap();
        let axe = Gear {
            item: "orvale:oak_axe",
            prefix: Some("orvale:swift"),
            enchants: Vec::new(),
        };
        profile.inventory.add_gear(axe.clone()).unwrap();
        profile.hotbar.bind(0, 0);
        profile.hotbar.bind(3, 27 - 1);
        profile.hotbar.select(3);
        profile.equipment.tools[Action::Chop.index()] = Some(axe);
        let mut xp = vec![0.0; data::STATS.len()];
        xp[0] = 123.5;
        xp[2] = 0.25;
        profile.restore_progress(&xp, [7, 1, 0, 0, 0, 2], 4);
        profile.buttons = crate::buttons::Ledger {
            stats: [40, 3, 1, 0, 0, 0],
            skill_xp: [90, 12, 3, 0, 0, 0],
            presses: [90, 6, 1, 0, 0, 0],
        };
        Snapshot {
            seed: 2026,
            mode: GameMode::ALL[1],
            pose: Some(Pose {
                eye: [10.5, 64.0, -3.25],
                yaw: 1.2,
                pitch: -0.3,
                flying: true,
            }),
            profile,
            grid: [
                Some(("orvale:oak_log", 8)),
                Some(("orvale:sap", 2)),
                None,
                None,
            ],
            drops: Vec::new(),
        }
    }

    #[test]
    fn block_stacks_in_the_bag_survive_a_save() {
        // A block item (cobble, grass tuft) is a bag stack like any material. It must come back from a save.
        let mut s = sample();
        s.profile.inventory.set_slot(
            30,
            Some(Stack::Material {
                key: "cobble",
                count: 12,
            }),
        );
        s.profile.inventory.set_slot(
            31,
            Some(Stack::Material {
                key: "grass_tuft",
                count: 7,
            }),
        );
        let read = decode(&encode(&s, 0)).expect("a fresh save reads back");
        let bag = read.snapshot.profile.inventory.slots();
        assert_eq!(
            bag[30],
            s.profile.inventory.get(30).cloned(),
            "a cobble stack was dropped on load"
        );
        assert_eq!(
            bag[31],
            s.profile.inventory.get(31).cloned(),
            "a grass tuft stack was dropped on load"
        );
    }

    #[test]
    fn the_race_and_name_survive_a_save() {
        let mut s = sample();
        s.profile.race = Some(crate::character::Kind::Tidewalker);
        s.profile.name = "Mara of the Reeds".to_string();
        let read = decode(&encode(&s, 0)).expect("a fresh save reads back");
        assert_eq!(read.snapshot.profile.race, s.profile.race);
        assert_eq!(read.snapshot.profile.name, "Mara of the Reeds");
    }

    #[test]
    fn active_foods_survive_a_save() {
        let mut s = sample();
        s.profile.meals.eat("orvale:cooked_cod").unwrap();
        s.profile.meals.eat("orvale:cherry").unwrap();
        s.profile.meals.tick(100.0);
        let read = decode(&encode(&s, 0)).expect("decodes");
        let m = &read.snapshot.profile.meals;
        assert_eq!(m.active().len(), 2);
        assert_eq!(m.active()[0].key, "orvale:cooked_cod");
        assert!((m.active()[0].left - 1100.0).abs() < 0.2);
        assert!((m.active()[1].left - 200.0).abs() < 0.2);
    }

    #[test]
    fn the_bestiary_survives_a_save() {
        use crate::creatures::Kind;
        let mut s = sample();
        s.profile.bestiary.set(Kind::Zombie, 61, 3);
        s.profile.bestiary.set(Kind::Fox, 0, 1);
        let text = String::from_utf8(encode(&s, 0)).unwrap();
        assert!(text.contains("bestiary zombie 61 3"));
        let read = decode(&encode(&s, 0)).expect("a fresh save reads back");
        assert_eq!(read.snapshot.profile.bestiary, s.profile.bestiary);
        assert_eq!(read.snapshot.profile.bestiary.tier(Kind::Zombie), 4);
    }

    /// Wraps a body in a valid header, so a test can check the body rules alone.
    fn frame(body: &str) -> Vec<u8> {
        frame_at(VERSION, body)
    }

    /// Wraps a body in a valid header of any version, for the migration tests.
    fn frame_at(version: u32, body: &str) -> Vec<u8> {
        let content = format!("saved 1\n{body}");
        format!(
            "{MAGIC} {version}\ncrc {:08x}\n{content}",
            crc32(content.as_bytes())
        )
        .into_bytes()
    }

    #[test]
    fn a_version_one_save_with_bare_keys_loads_and_is_written_canonical() {
        // The format a player's save had before the rename: bare keys, version 1. It must load, and a save
        // written from it must name every content key with the namespace.
        let old =
            "seed 7\nmode survival\nslots 2\nbag 0 material oak_log 12\nbag 1 gear oak_axe swift\n\
                   equip tool chop oak_axe -\ngrid 0 sap 2\ngrid 1 -\nend\n";
        let bytes = frame_at(1, old);
        let read = decode(&bytes).expect("a version 1 save reads");
        let bag = read.snapshot.profile.inventory.slots();
        assert_eq!(
            bag[0],
            Some(Stack::Material {
                key: "orvale:oak_log",
                count: 12
            }),
            "the bare key reads as the canonical one"
        );
        assert!(matches!(&bag[1], Some(Stack::Gear(g)) if g.item == "orvale:oak_axe"));
        assert_eq!(
            read.snapshot.grid[0], None,
            "an old grid line was a copy of the bag, so the upgrade drops it"
        );
        let again = decode(&encode(&read.snapshot, 1)).expect("the rewritten save reads");
        assert_eq!(
            again.snapshot, read.snapshot,
            "a round trip keeps everything"
        );
        let text = String::from_utf8(encode(&read.snapshot, 1)).unwrap();
        assert!(text.contains("bag 0 material orvale:oak_log 12"), "{text}");
        assert!(!text.contains("grid 0 orvale:sap"), "{text}");
    }

    #[test]
    fn the_version_one_to_two_step_only_touches_key_fields() {
        let mut lines: Vec<String> = [
            "bag 3 material sap 4",
            "bag 4 gear oak_axe -",
            "equip accessory 0 seedling_charm keen",
            "grid 2 -",
            "press chop 7",
            "xp grain 1.5",
        ]
        .map(str::to_owned)
        .to_vec();
        upgrade(&mut lines, 1, MIGRATIONS);
        assert_eq!(
            lines,
            [
                "bag 3 material orvale:sap 4",
                "bag 4 gear orvale:oak_axe -",
                "equip accessory 0 orvale:seedling_charm orvale:keen",
                "press chop 7",
                "xp grain 1500",
                "collect orvale:sap 4 0",
            ]
        );
    }

    #[test]
    fn round_trip_gives_back_the_same_player() {
        let s = sample();
        let bytes = encode(&s, 1_765_000_000);
        let back = decode(&bytes).expect("reads back");
        assert_eq!(back.snapshot, s);
        assert_eq!(back.saved_at, 1_765_000_000);
        assert!(back.notes.is_empty());
    }

    #[test]
    fn hearth_finds_round_trip_with_spaces_and_colons() {
        use crate::gameplay::hearth::Find;
        let mut s = sample();
        s.profile.hearth.record(Find::Biome, "Pine Forest");
        s.profile.hearth.record(Find::Craft, "orvale:iron_pick");
        let read = decode(&encode(&s, 0)).expect("reads back");
        let h = &read.snapshot.profile.hearth;
        assert!(h.has(Find::Biome, "Pine Forest") && h.has(Find::Craft, "orvale:iron_pick"));
        assert_eq!(h.count(Find::Biome), 1);
        let mut s = sample();
        s.profile.hearth.emblem = Some(3);
        let read = decode(&encode(&s, 0)).expect("reads back");
        assert_eq!(read.snapshot.profile.hearth.emblem, Some(3));
    }

    #[test]
    fn the_companions_pen_round_trips_with_xp_and_the_one_at_your_side() {
        let mut s = sample();
        s.profile.companions.set_capacity(9);
        for key in ["orvale:hearth_cat", "orvale:ridge_wolf", "orvale:ember_fox"] {
            s.profile.companions.insert(Gear::new(key)).unwrap();
        }
        s.profile.companions.set_active("orvale:ember_fox");
        s.profile.companions.set_xp("orvale:ember_fox", 1234);
        // XP of a companion that is out of the pen is kept too.
        s.profile.companions.set_xp("orvale:deep_mole", 77);
        s.profile.companions.show.visible = false;
        s.profile.companions.show.small = true;
        let back = decode(&encode(&s, 1)).expect("reads back");
        let pen = &back.snapshot.profile.companions;
        assert_eq!(pen.capacity(), 9);
        let keys: Vec<&str> = pen.items().iter().map(|g| g.item).collect();
        assert_eq!(
            keys,
            ["orvale:ridge_wolf", "orvale:ember_fox", "orvale:hearth_cat"]
        );
        assert_eq!(pen.active_key(), Some("orvale:ember_fox"));
        assert_eq!(pen.xp_of("orvale:ember_fox"), 1234);
        assert_eq!(pen.xp_of("orvale:deep_mole"), 77);
        assert!(!pen.show.visible && pen.show.small && pen.show.right && pen.show.bob);
        assert!(back.notes.is_empty());
    }

    #[test]
    fn the_talismans_bag_round_trips_sorted_with_its_capacity() {
        let mut s = sample();
        s.profile.talismans.set_capacity(15);
        for key in [
            "orvale:ember_shard",
            "orvale:moon_fang",
            "orvale:cairn_totem",
        ] {
            s.profile.talismans.insert(Gear::new(key)).unwrap();
        }
        let back = decode(&encode(&s, 1)).expect("reads back");
        let bag = &back.snapshot.profile.talismans;
        assert_eq!(bag.capacity(), 15);
        let keys: Vec<&str> = bag.items().iter().map(|g| g.item).collect();
        assert_eq!(
            keys,
            [
                "orvale:moon_fang",
                "orvale:cairn_totem",
                "orvale:ember_shard"
            ]
        );
        assert!(back.notes.is_empty());
    }

    #[test]
    fn a_grid_line_without_a_count_reads_as_one() {
        // Saves from before the counts wrote `grid <cell> <key>`: the count defaults to 1 on a current frame.
        let body = "seed 7\ngrid 0 oak_log\nend\n";
        let back = decode(&frame(body)).expect("reads back");
        assert_eq!(back.snapshot.grid[0], Some(("orvale:oak_log", 1)));
        assert_eq!(back.snapshot.grid[1], None);
    }

    #[test]
    fn a_version_five_grid_was_a_copy_so_it_loads_empty_and_the_bag_is_kept() {
        let body =
            "seed 7\nslots 4\nbag 0 material orvale:oak_log 12\ngrid 0 orvale:oak_log 12\nend\n";
        let back = decode(&frame_at(5, body)).expect("reads");
        assert_eq!(back.snapshot.grid, [None; 4]);
        assert_eq!(back.snapshot.profile.inventory.count("orvale:oak_log"), 12);
    }

    #[test]
    fn the_sacks_round_trip_and_an_unknown_material_is_named() {
        let mut s = sample();
        s.profile.sacks.restore("cobble", 128);
        s.profile.sacks.restore("poppy", 7);
        let back = decode(&encode(&s, 1)).expect("reads back");
        assert_eq!(back.snapshot.profile.sacks, s.profile.sacks);
        assert!(back.notes.is_empty());
        let text = String::from_utf8(encode(&s, 1)).unwrap_or_default();
        assert!(text.contains("sack cobble 128"));
    }

    #[test]
    fn pinned_quests_round_trip() {
        let mut s = sample();
        crate::hub::quests::track(&mut s.profile, "kindling");
        crate::hub::quests::track(&mut s.profile, "garden_far_plots");
        let back = decode(&encode(&s, 1)).expect("reads back");
        assert_eq!(
            back.snapshot.profile.quest_tracks,
            ["kindling", "garden_far_plots"]
        );
    }

    #[test]
    fn real_grid_stacks_round_trip_up_to_a_full_stack() {
        let mut s = sample();
        s.grid = [
            Some(("orvale:oak_log", STACK_LIMIT)),
            None,
            Some(("orvale:sap", 3)),
            None,
        ];
        let back = decode(&encode(&s, 1)).expect("reads back");
        assert_eq!(back.snapshot.grid, s.grid);
    }

    #[test]
    fn the_body_is_the_same_every_time() {
        let s = sample();
        assert_eq!(encode_body(&s), encode_body(&s.clone()));
    }

    #[test]
    fn a_flipped_byte_is_caught_by_the_checksum() {
        let mut bytes = encode(&sample(), 1);
        let at = bytes.len() - 20;
        bytes[at] ^= 0x01;
        assert!(matches!(decode(&bytes), Err(DecodeError::Corrupt(_))));
    }

    #[test]
    fn a_cut_short_file_is_refused() {
        let bytes = encode(&sample(), 1);
        for cut in [0, 5, 30, bytes.len() / 2, bytes.len() - 4] {
            assert!(decode(&bytes[..cut]).is_err(), "cut at {cut} should fail");
        }
    }

    #[test]
    fn a_newer_version_is_refused_not_misread() {
        let text = String::from_utf8(encode(&sample(), 1)).unwrap();
        let next = VERSION + 1;
        let newer = text.replacen(&format!("{MAGIC} {VERSION}"), &format!("{MAGIC} {next}"), 1);
        assert_eq!(decode(newer.as_bytes()), Err(DecodeError::Newer(next)));
    }

    #[test]
    fn a_file_that_is_not_a_save_is_refused() {
        assert!(decode(b"hello there\n").is_err());
        assert!(decode(&[0xff, 0xfe, 0x00]).is_err());
    }

    #[test]
    fn a_save_with_no_world_is_refused() {
        assert!(decode(&frame("mode survival\nend\n")).is_err());
    }

    #[test]
    fn a_save_that_ends_early_is_refused_even_with_a_good_checksum() {
        assert!(decode(&frame("seed 7\nmode survival\n")).is_err());
    }

    #[test]
    fn missing_lines_take_their_defaults() {
        // A save with only a seed: no pose, no hotbar lines, nothing in the bag.
        let back = decode(&frame("seed 7\nend\n")).unwrap();
        assert_eq!(back.snapshot.seed, 7);
        assert_eq!(back.snapshot.pose, None);
        assert_eq!(back.snapshot.mode, GameMode::default());
        assert_eq!(back.snapshot.profile.inventory.slots().len(), DEFAULT_SLOTS);
        assert_eq!(back.snapshot.profile.hotbar.binding(4), Some(4));
    }

    #[test]
    fn button_stats_round_trip_and_old_saves_start_at_zero() {
        // Round trip: the sample carries button stats, XP and presses.
        let s = sample();
        assert_ne!(s.profile.buttons, crate::buttons::Ledger::default());
        let back = decode(&encode(&s, 1)).unwrap();
        assert_eq!(back.snapshot.profile.buttons, s.profile.buttons);
        assert!(back.notes.is_empty());
        // A save written before button lines existed loads with a fresh ledger and no damage notes.
        let old = decode(&frame("seed 7\nmode survival\nend\n")).unwrap();
        assert_eq!(
            old.snapshot.profile.buttons,
            crate::buttons::Ledger::default()
        );
        assert!(old.notes.is_empty());
        // A damaged button line is skipped without losing the rest.
        let odd = decode(&frame(
            "seed 7\nbutton stat.grain=4\nbutton stat.knot=x\nend\n",
        ))
        .unwrap();
        assert_eq!(odd.snapshot.profile.buttons.stats[1], 4);
        assert_eq!(odd.snapshot.profile.buttons.stats[2], 0);
    }

    #[test]
    fn unknown_lines_are_skipped_and_do_not_count_as_damage() {
        let back = decode(&frame("seed 7\nfuture_thing 1 2 3\nend\n")).unwrap();
        assert_eq!(back.snapshot.seed, 7);
        assert!(back.notes.is_empty());
    }

    #[test]
    fn ground_drops_round_trip_in_order() {
        let mut s = sample();
        s.drops = vec![
            GroundDrop {
                stack: Stack::Material {
                    key: "orvale:oak_log",
                    count: 3,
                },
                at: [4.5, 47.0, -2.25],
            },
            GroundDrop {
                stack: Stack::Gear(Gear {
                    item: "orvale:oak_axe",
                    prefix: Some("orvale:swift"),
                    enchants: Vec::new(),
                }),
                at: [0.0, 48.0, 0.0],
            },
        ];
        let back = decode(&encode(&s, 9)).expect("reads back");
        assert_eq!(back.snapshot.drops, s.drops);
        assert!(back.notes.is_empty());
    }

    #[test]
    fn only_the_newest_64_ground_drops_are_written() {
        let mut s = sample();
        s.drops = (0..70)
            .map(|i| GroundDrop {
                stack: Stack::Material {
                    key: "orvale:oak_log",
                    count: 1,
                },
                at: [i as f32, 47.0, 0.0],
            })
            .collect();
        let back = decode(&encode(&s, 9)).expect("reads back");
        assert_eq!(back.snapshot.drops.len(), MAX_DROPS);
        assert_eq!(back.snapshot.drops[0].at[0], 6.0);
        assert_eq!(back.snapshot.drops[MAX_DROPS - 1].at[0], 69.0);
    }

    #[test]
    fn a_ground_drop_of_an_unknown_item_is_skipped_and_named() {
        let back = decode(&frame(
            "seed 7\nslots 27\ndrop 1 47 2 material moon_dust 4\ndrop 3 47 4 material oak_log 2\ndrop 5 47 6 gear dragon_sword -\nend\n",
        ))
        .unwrap();
        assert_eq!(
            back.snapshot.drops,
            vec![GroundDrop {
                stack: Stack::Material {
                    key: "orvale:oak_log",
                    count: 2
                },
                at: [3.0, 47.0, 4.0],
            }]
        );
        assert_eq!(back.notes.len(), 1);
        assert!(back.notes[0].contains("moon_dust"));
        assert!(back.notes[0].contains("dragon_sword"));
    }

    #[test]
    fn a_ground_drop_with_a_bad_position_is_a_damaged_line() {
        let back = decode(&frame("seed 7\ndrop x 47 2 material oak_log 2\nend\n")).unwrap();
        assert!(back.snapshot.drops.is_empty());
        assert_eq!(back.notes.len(), 1);
    }

    #[test]
    fn an_item_this_build_lacks_is_dropped_and_named() {
        let back = decode(&frame(
            "seed 7\nslots 27\nbag 0 material moon_dust 9\nbag 1 gear dragon_sword -\nbag 2 material oak_log 3\nend\n",
        ))
        .unwrap();
        let bag = back.snapshot.profile.inventory.slots();
        assert_eq!(bag[0], None);
        assert_eq!(bag[1], None);
        assert_eq!(
            bag[2],
            Some(Stack::Material {
                key: "orvale:oak_log",
                count: 3
            })
        );
        assert_eq!(back.notes.len(), 1);
        assert!(back.notes[0].contains("moon_dust"));
        assert!(back.notes[0].contains("dragon_sword"));
    }

    #[test]
    fn an_unknown_prefix_keeps_the_gear_and_drops_only_the_prefix() {
        let back = decode(&frame(
            "seed 7\nbag 0 gear oak_axe mythic\nequip tool chop oak_axe mythic\nend\n",
        ))
        .unwrap();
        let Some(Stack::Gear(g)) = back.snapshot.profile.inventory.get(0) else {
            panic!("the axe should stay");
        };
        assert_eq!(g.item, "orvale:oak_axe");
        assert_eq!(g.prefix, None);
        assert!(back.notes[0].contains("mythic"));
    }

    #[test]
    fn xp_is_stored_in_milli_xp_and_migrates_from_v3() {
        let stat = data::STATS[0].key;
        let mut lines = vec![format!("xp {stat} 1.2346"), format!("xp {stat} 0.1")];
        upgrade(&mut lines, 3, MIGRATIONS);
        assert_eq!(lines, [format!("xp {stat} 1235"), format!("xp {stat} 100")]);
    }

    #[test]
    fn xp_writes_whole_milli_xp_and_reads_back() {
        let mut snap = sample();
        snap.profile.restore_progress(
            &data::STATS.iter().map(|_| 0.125).collect::<Vec<f64>>(),
            [0; 6],
            0,
        );
        let body = encode_body(&snap);
        assert!(body.contains(&format!("xp {} 125\n", data::STATS[0].key)));
        let back = decode(&frame(&body)).unwrap();
        assert_eq!(back.snapshot.profile.xp(data::STATS[0].key), 0.125);
    }

    #[test]
    fn collections_round_trip_with_their_tiers_and_unlocks() {
        let mut snap = sample();
        snap.profile.collections.restore("orvale:oak_log", 1234, 5);
        snap.profile.collections.unlock_recipe("wood_plank");
        snap.profile.collections.unlock_buff("keen_eye");
        snap.profile
            .collections
            .toggle_favourite("orvale:iron_ingot");
        let back = decode(&frame(&encode_body(&snap))).unwrap();
        assert_eq!(back.snapshot.profile.collections, snap.profile.collections);
        assert!(back
            .snapshot
            .profile
            .collections
            .is_favourite("orvale:iron_ingot"));
        assert_eq!(
            back.snapshot
                .profile
                .collections
                .claimed_tier("orvale:oak_log"),
            5
        );
        assert!(back
            .snapshot
            .profile
            .collections
            .recipe_unlocked("wood_plank"));
    }

    #[test]
    fn a_save_without_button_lines_says_its_ledger_is_elsewhere() {
        let old = decode(&frame("seed 7\nstreak 2\nend\n")).unwrap();
        assert!(!old.ledger_saved);
        let new = decode(&encode(&sample(), 1)).unwrap();
        assert!(new.ledger_saved);
    }

    #[test]
    fn a_bad_value_skips_that_line_and_says_so() {
        let stat = data::STATS[0].key;
        let body = format!("seed 7\nxp {stat} lots\nstreak 2\nend\n");
        let back = decode(&frame(&body)).unwrap();
        assert_eq!(back.snapshot.profile.streak().count(), 2);
        assert!(back.notes.iter().any(|n| n.contains("1 line")));
    }

    #[test]
    fn a_renamed_redstone_key_loads_its_bag_items_and_collection_counts() {
        let old = decode(&frame(
            "seed 7\nbag 4 material orvale:redstone_dust 5\ncollect orvale:redstone_dust 60 2\nend\n",
        ))
        .unwrap();
        assert_eq!(
            old.snapshot.profile.inventory.get(4),
            Some(&Stack::Material {
                key: "orvale:redspark_dust",
                count: 5
            })
        );
        assert_eq!(
            old.snapshot
                .profile
                .collections
                .count("orvale:redspark_dust"),
            60
        );
        assert_eq!(
            old.snapshot
                .profile
                .collections
                .claimed_tier("orvale:redspark_dust"),
            2
        );
        assert_eq!(
            old.snapshot
                .profile
                .collections
                .count("orvale:redstone_dust"),
            0
        );
    }

    #[test]
    fn a_canonical_orvale_id_reads_the_same_as_the_bare_key() {
        let bare = decode(&frame("seed 7\nbag 4 material oak_log 5\nend\n")).unwrap();
        let canonical = decode(&frame("seed 7\nbag 4 material orvale:oak_log 5\nend\n")).unwrap();
        assert_eq!(
            canonical.snapshot.profile.inventory.get(4),
            bare.snapshot.profile.inventory.get(4)
        );
        assert_eq!(
            canonical.snapshot.profile.inventory.get(4),
            Some(&Stack::Material {
                key: "orvale:oak_log",
                count: 5
            })
        );
    }

    #[test]
    fn a_stack_is_capped_at_the_stack_limit() {
        let back = decode(&frame("seed 7\nbag 4 material oak_log 500\nend\n")).unwrap();
        assert_eq!(
            back.snapshot.profile.inventory.get(4),
            Some(&Stack::Material {
                key: "orvale:oak_log",
                count: STACK_LIMIT
            })
        );
    }

    #[test]
    fn a_larger_bag_in_the_file_is_kept_whole() {
        let s = sample();
        let mut big = s.clone();
        big.profile.inventory = Inventory::new(40);
        big.profile.inventory.set_slot(
            35,
            Some(Stack::Material {
                key: "orvale:sap",
                count: 2,
            }),
        );
        let back = decode(&encode(&big, 1)).unwrap();
        assert_eq!(back.snapshot.profile.inventory.slots().len(), 40);
        assert_eq!(
            back.snapshot.profile.inventory.get(35),
            big.profile.inventory.get(35)
        );
    }

    #[test]
    fn a_mode_this_build_lacks_falls_back_to_survival() {
        let back = decode(&frame("seed 7\nmode hardcore\nend\n")).unwrap();
        assert_eq!(back.snapshot.mode, GameMode::Survival);
        assert!(back.notes[0].contains("hardcore"));
    }

    #[test]
    fn every_action_and_armour_piece_has_a_stable_key() {
        let keys: Vec<&str> = Action::ALL.iter().map(|a| a.key()).collect();
        assert_eq!(keys, ["chop", "mine", "forage", "fish", "fight", "craft"]);
        let mut keys: Vec<&str> = Armour::ALL.iter().map(|a| armour_key(*a)).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), Armour::ALL.len());
    }

    #[test]
    fn a_version_two_save_moves_its_cloak_and_keeps_every_charm() {
        // Version 2 wore the cloak under armour and charms by number. Version 3 has a cloak trinket and typed
        // trinket slots. The Seedling Charm is a talisman now (never worn), so both charms go to the bag, not lost.
        let old = "seed 7\nmode survival\nslots 2\n\
                   equip armour cloak orvale:hearth_cloak -\n\
                   equip accessory 0 orvale:seedling_charm -\n\
                   equip accessory 1 orvale:seedling_charm -\nend\n";
        let read = decode(&frame_at(2, old)).expect("a version 2 save reads");
        let eq = &read.snapshot.profile.equipment;
        assert_eq!(
            eq.accessories[Trinket::Cloak.index()],
            Some(Gear::new("orvale:hearth_cloak")),
            "the cloak moves from armour to its trinket slot"
        );
        assert_eq!(eq.accessories[Trinket::Necklace.index()], None);
        assert!(eq.armour.iter().all(Option::is_none));
        let bagged = read
            .snapshot
            .profile
            .inventory
            .slots()
            .iter()
            .filter(|s| matches!(s, Some(Stack::Gear(g)) if g.item == "orvale:seedling_charm"))
            .count();
        assert_eq!(bagged, 2, "both charms are kept in the bag");
        assert!(
            read.notes.is_empty(),
            "nothing was dropped: {:?}",
            read.notes
        );
    }

    #[test]
    fn the_migration_chain_runs_in_order_from_the_file_version() {
        // `Step` is `fn(&mut Vec<String>)`, so the test steps take the Vec the real ones do.
        #[allow(clippy::ptr_arg)]
        fn to_two(lines: &mut Vec<String>) {
            for l in lines.iter_mut() {
                *l = l.replace("moss ", "lichen ");
            }
        }
        fn to_three(lines: &mut Vec<String>) {
            lines.push("note migrated".to_owned());
        }
        let steps: &[Step] = &[to_two, to_three];
        let mut lines = vec!["moss 1".to_owned()];
        upgrade(&mut lines, 1, steps);
        assert_eq!(lines, ["lichen 1", "note migrated"]);
        let mut from_two = vec!["moss 1".to_owned()];
        upgrade(&mut from_two, 2, steps);
        assert_eq!(from_two, ["moss 1", "note migrated"]);
    }

    #[test]
    fn enchants_and_enchanting_xp_round_trip_and_bad_words_drop_alone() {
        use crate::gameplay::enchant::Enchantment;
        let mut s = sample();
        let mut sword = Gear::new("orvale:forgeplate_helmet");
        sword.enchants = vec![
            Enchantment {
                key: "orvale:bulwark",
                level: 6,
            },
            Enchantment {
                key: "orvale:vigor",
                level: 2,
            },
        ];
        s.profile.inventory.add_gear(sword.clone()).unwrap();
        s.profile.enchanting.xp = 4321;
        s.profile.xp.total = 777;
        let text = encode(&s, 1);
        assert!(String::from_utf8_lossy(&text).contains("orvale:bulwark*6,orvale:vigor*2"));
        let back = decode(&text).unwrap();
        assert_eq!(back.snapshot, s);
        assert!(back.notes.is_empty());
        // An unknown enchant word drops only itself; the piece and its other enchants stay.
        let odd = decode(&frame(
            "seed 7\nslots 4\nbag 0 gear orvale:forgeplate_helmet - orvale:nope*3,orvale:vigor*2\nend\n",
        ))
        .unwrap();
        let Some(Stack::Gear(g)) = &odd.snapshot.profile.inventory.slots()[0] else {
            panic!("the helmet is kept");
        };
        assert_eq!(
            g.enchants,
            vec![Enchantment {
                key: "orvale:vigor",
                level: 2
            }]
        );
    }

    #[test]
    fn an_enchanted_book_round_trips_with_its_enchants() {
        use crate::gameplay::book::book_with;
        let mut s = sample();
        let mut book = book_with("orvale:keenedge", 5);
        book.enchants.push(crate::gameplay::enchant::Enchantment {
            key: "orvale:siphon",
            level: 2,
        });
        s.profile.inventory.add_gear(book).unwrap();
        s.profile
            .inventory
            .add_gear(Gear::new("orvale:enchanted_book"))
            .unwrap();
        let back = decode(&encode(&s, 1)).unwrap();
        assert_eq!(back.snapshot, s);
        assert!(back.notes.is_empty());
    }

    #[test]
    fn there_is_one_migration_step_per_version_gap() {
        assert_eq!(MIGRATIONS.len() as u32, VERSION - 1);
    }

    /// A version 2 save written by main (`encode(sample(), 1_765_000_000)` before the 3.7 and 3.8 work). Every later
    /// change must still read it back as the same player, so a new line never breaks an old save.
    #[test]
    fn a_version_two_save_from_main_still_reads_back_the_same_player() {
        let bytes = include_bytes!("testdata/main_v2.sav");
        let back = decode(bytes).expect("the main save reads back");
        // The v4 to v5 step seeds the Collections counts from the bag, so the expected player has them too.
        let mut want = sample();
        for stack in want.profile.inventory.slots().iter().flatten() {
            if let Stack::Material { key, count } = stack {
                want.profile.collections.restore(key, *count, 0);
            }
        }
        want.profile.collections.settle();
        // The v5 to v6 step drops the old grid: its cells were copies of the bag, not items.
        want.grid = [None; 4];
        assert_eq!(back.snapshot, want);
        assert_eq!(back.saved_at, 1_765_000_000);
        assert!(back.notes.is_empty(), "{:?}", back.notes);
    }
}
