//! The Hearthbook ("the hub"): the game's central menu. One grid of tiles, each opening a page that is
//! itself a grid of icon slots. Hovering a slot shows its details; a skill slot opens that skill's level track.
//!
//! This module is data only, with no drawing: tiles, sprites, tooltips and every page's slots, read from the
//! player's `Profile` and the gameplay tables. The menu code (`terrane_app/src/menu/hub.rs`) draws it.
//! Systems that are not built yet (quests, companions, waystones, heirlooms, the calendar clock) show their
//! designed content as locked slots with what opens them. Design: `docs/game/HEARTHBOOK.md`.
pub mod sprites;

use crate::buttons::perks::Perk;
use crate::buttons::Skill;
use crate::gameplay::action::Action;
use crate::gameplay::data;
use crate::gameplay::inventory::{item_block, Stack};
use crate::gameplay::item::Layer;
use crate::gameplay::profile::Profile;
use crate::gameplay::recipe::{self, Makes, Recipe};
use crate::gameplay::stat::{self, Family, TrainedBy};

/// One tile on the hub, and the page it opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tile {
    Level,
    Profile,
    Skills,
    Collections,
    Recipes,
    Quests,
    Calendar,
    Warps,
    Crafting,
    Storage,
    Pets,
    Talismans,
    Prestige,
}

impl Tile {
    /// Every tile, in the order the tests and captures walk them. Profile is the big slot on the main page.
    pub const ALL: [Tile; 13] = [
        Tile::Level,
        Tile::Profile,
        Tile::Skills,
        Tile::Collections,
        Tile::Recipes,
        Tile::Quests,
        Tile::Calendar,
        Tile::Warps,
        Tile::Crafting,
        Tile::Storage,
        Tile::Pets,
        Tile::Talismans,
        Tile::Prestige,
    ];

    /// The name a capture preset uses: `hub_skills` opens the Skills page.
    pub const fn key(self) -> &'static str {
        match self {
            Tile::Level => "level",
            Tile::Profile => "profile",
            Tile::Skills => "skills",
            Tile::Collections => "collections",
            Tile::Recipes => "recipes",
            Tile::Quests => "quests",
            Tile::Calendar => "calendar",
            Tile::Warps => "warps",
            Tile::Crafting => "workbench",
            Tile::Storage => "storage",
            Tile::Pets => "pets",
            Tile::Talismans => "talismans",
            Tile::Prestige => "heirlooms",
        }
    }

    pub fn from_key(key: &str) -> Option<Tile> {
        Tile::ALL.into_iter().find(|t| t.key() == key)
    }

    /// The tile's sprite. Each tile's sprite has the same name as its key.
    pub fn sprite(self) -> &'static sprites::Sprite {
        sprites::get(self.key())
    }

    pub const fn name(self) -> &'static str {
        match self {
            Tile::Level => "Hearth Level",
            Tile::Profile => "Your Profile",
            Tile::Skills => "Skills",
            Tile::Collections => "Collections",
            Tile::Recipes => "Recipe Book",
            Tile::Quests => "Quests",
            Tile::Calendar => "Calendar",
            Tile::Warps => "Waystones",
            Tile::Crafting => "Workbench",
            Tile::Storage => "Storage",
            Tile::Pets => "Companions",
            Tile::Talismans => "Talismans",
            Tile::Prestige => "Heirlooms",
        }
    }

    pub const fn blurb(self) -> &'static str {
        match self {
            Tile::Level => "One level for everything you do in Orvale.",
            Tile::Profile => "Your gear, your stats and where you stand.",
            Tile::Skills => "Six crafts of the valley, trained one press at a time.",
            Tile::Collections => "Every material you have gathered, by family.",
            Tile::Recipes => "What you can make, and what it takes.",
            Tile::Quests => "Errands from the village and the roads beyond.",
            Tile::Calendar => "Seasons, festivals and the turning of the year.",
            Tile::Warps => "Travel between the places you have reached.",
            Tile::Crafting => "Make gear and reforge it at the bench.",
            Tile::Storage => "Your pack, the barn and the family satchels.",
            Tile::Pets => "Critters who follow you and lend a hand.",
            Tile::Talismans => "Charms and trinkets with quiet, lasting effects.",
            Tile::Prestige => "Seeds of past seasons, and the perks they buy.",
        }
    }
}

std::thread_local! {
    static NOW: std::cell::Cell<Option<terrane_core::sky::WorldTime>> = const { std::cell::Cell::new(None) };
}

/// Set the world clock the Calendar reads. The menu calls it each frame before drawing the Hearthbook.
pub fn set_now(t: terrane_core::sky::WorldTime) {
    NOW.with(|n| n.set(Some(t)));
}

/// "In 1 day", "In 5 days".
fn in_days(n: u32) -> String {
    if n == 1 {
        "In 1 day".into()
    } else {
        format!("In {n} days")
    }
}

/// The world clock the Calendar reads: the last `set_now`, or a new world's first morning.
pub fn now() -> terrane_core::sky::WorldTime {
    NOW.with(|n| n.get()).unwrap_or_else(crate::seasons::start)
}

/// One icon slot on a page, and everything its tooltip shows.
#[derive(Clone, Debug, PartialEq)]
pub struct Slot {
    /// Sprite name in `sprites::SPRITES`.
    pub sprite: &'static str,
    pub name: String,
    /// Short, under the name and in the tooltip's header: "Lv 11", "Tier II", "Worn".
    pub tag: String,
    pub blurb: String,
    /// Label and value rows in the tooltip.
    pub lines: Vec<(String, String)>,
    /// Drawn grey with a lock; the tooltip says what opens it.
    pub locked: bool,
    /// Gold edge: worn, chosen or ready now.
    pub lit: bool,
    /// Small progress pips under the name (0 to 5), or none.
    pub pips: Option<u8>,
    /// Clicking opens this skill's level track.
    pub opens: Option<Action>,
}

impl Slot {
    fn new(
        sprite: &'static str,
        name: impl Into<String>,
        tag: impl Into<String>,
        blurb: impl Into<String>,
    ) -> Slot {
        Slot {
            sprite,
            name: name.into(),
            tag: tag.into(),
            blurb: blurb.into(),
            lines: Vec::new(),
            locked: false,
            lit: false,
            pips: None,
            opens: None,
        }
    }
    fn line(mut self, k: impl Into<String>, v: impl Into<String>) -> Slot {
        self.lines.push((k.into(), v.into()));
        self
    }
    fn lines_from(mut self, rows: impl Iterator<Item = (String, String)>) -> Slot {
        self.lines.extend(rows);
        self
    }
    fn locked(mut self) -> Slot {
        self.locked = true;
        self
    }
    fn lit(mut self, on: bool) -> Slot {
        self.lit = on;
        self
    }
    fn pips(mut self, n: u32) -> Slot {
        self.pips = Some(n.min(5) as u8);
        self
    }
}

/// One page: chips for its header, and its slots in grid order.
#[derive(Clone, Debug, PartialEq)]
pub struct PageView {
    pub chips: Vec<(&'static str, String)>,
    pub slots: Vec<Slot>,
    /// A line under the grid, when the page has something to explain (such as "click a skill").
    pub note: Option<&'static str>,
}

/// Hearth XP per Hearth Level. Flat for now; the balance pass tunes it.
pub const HEARTH_XP_PER_LEVEL: u32 = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HearthLevel {
    pub level: u32,
    pub xp: u32,
    /// XP into the current level.
    pub into: u32,
}

fn hearth_sources(p: &Profile) -> [(&'static str, &'static str, &'static str, u32); 5] {
    let stat_levels: u32 = p
        .xp_by_index()
        .iter()
        .map(|&xp| stat::level_from_xp(xp))
        .sum();
    let found = data::MATERIALS
        .iter()
        .filter(|m| p.inventory.count(m.key) > 0)
        .count() as u32;
    let tiers: u32 = data::MATERIALS
        .iter()
        .map(|m| collection_tier(p.inventory.count(m.key)).0)
        .sum();
    let gear = p.equipment.iter().count() as u32;
    let button_levels = p.buttons.total_level();
    [
        (
            "skills",
            "Skill levels",
            "10 per level in a button skill",
            button_levels * 10,
        ),
        (
            "skills",
            "Stat levels",
            "10 per level in any stat",
            stat_levels * 10,
        ),
        (
            "collections",
            "Materials found",
            "5 per new material",
            found * 5,
        ),
        ("log", "Collection tiers", "15 per tier reached", tiers * 15),
        ("profile", "Gear worn", "20 per piece equipped", gear * 20),
    ]
}

pub fn hearth_level(p: &Profile) -> HearthLevel {
    let xp: u32 = hearth_sources(p).iter().map(|s| s.3).sum();
    HearthLevel {
        level: xp / HEARTH_XP_PER_LEVEL,
        xp,
        into: xp % HEARTH_XP_PER_LEVEL,
    }
}

/// Collection tiers: the count needed for each. Placeholders for the balance pass.
pub const COLLECTION_TIERS: [u32; 5] = [10, 50, 200, 500, 1500];

/// The tier reached for `count`, and the count the next tier needs (None at the top).
pub fn collection_tier(count: u32) -> (u32, Option<u32>) {
    let reached = COLLECTION_TIERS.iter().filter(|&&n| count >= n).count() as u32;
    (reached, COLLECTION_TIERS.get(reached as usize).copied())
}

fn roman(n: u32) -> &'static str {
    ["0", "I", "II", "III", "IV", "V", "VI", "VII"]
        .get(n as usize)
        .copied()
        .unwrap_or("+")
}

/// Level, fill to the next level, and an "xp / next" label for a total XP.
pub fn progress(xp: f64) -> (u32, f32, String) {
    let level = stat::level_from_xp(xp);
    if level >= stat::MAX_LEVEL {
        return (level, 1.0, "Max".into());
    }
    let (lo, hi) = (stat::xp_for_level(level), stat::xp_for_level(level + 1));
    let fill = ((xp - lo) / (hi - lo)) as f32;
    (
        level,
        fill,
        format!("{:.0} / {:.0}", (xp - lo).max(0.0) + 0.0, hi - lo),
    )
}

/// The sprite of a family's material.
pub const fn family_sprite(f: Family) -> &'static str {
    match f {
        Family::Oak => "log",
        Family::Iron => "ore",
        Family::Honey => "comb",
        Family::Pearl => "pearl",
        Family::Elements => "ember",
        Family::Clay => "clay",
        Family::Gems => "dust",
        Family::Wool => "wool",
    }
}

/// What a skill attribute does, for its slot.
fn perk_text(perk: Perk) -> &'static str {
    match perk {
        Perk::DoubleOre => {
            "Chance for stone and metal blocks to drop an extra item. Over 100% drops more."
        }
        Perk::DoubleCrop => "Chance for crops and plants to drop an extra item.",
        Perk::ForagingSpeed => "Wood breaks this much faster.",
        Perk::DoubleLog => "Chance for wood to drop an extra log.",
        Perk::FishingSpeed => "Fish bite this much sooner. Fishing is coming later.",
        Perk::XpIncrease => "More XP from enemies. Enemies are coming later.",
    }
}

/// The sprite of a button skill.
pub const fn skill_sprite(s: Skill) -> &'static str {
    match s {
        Skill::General => "dust",
        Skill::Farming => "sickle",
        Skill::Foraging => "axe",
        Skill::Mining => "pick",
        Skill::Combat => "blade",
        Skill::Fishing => "rod",
    }
}

/// The hub sprite of a break tool: a pick, an axe, or the paddle for a shovel (there is no shovel sprite yet).
pub const fn break_sprite(class: terrane_core::registry::Tool) -> &'static str {
    use terrane_core::registry::Tool;
    match class {
        Tool::Pick => "pick",
        Tool::Axe => "axe",
        Tool::Shovel | Tool::Hand => "paddle",
    }
}

/// The sprite of an action's tool.
pub const fn action_sprite(a: Action) -> &'static str {
    match a {
        Action::Chop => "axe",
        Action::Mine => "pick",
        Action::Forage => "sickle",
        Action::Fish => "rod",
        Action::Fight => "blade",
        Action::Craft => "paddle",
    }
}

/// A skill's total XP: the summed XP of the stats it trains.
fn skill_xp(p: &Profile, a: Action) -> f64 {
    data::STATS
        .iter()
        .zip(p.xp_by_index())
        .filter(|(s, _)| s.trained_by == TrainedBy::Press(a))
        .map(|(_, &x)| x)
        .sum()
}

pub fn skill_level(p: &Profile, a: Action) -> u32 {
    stat::level_from_xp(skill_xp(p, a))
}

/// Seeds this profile would earn at the next harvest: one per 10 stat levels above 20, summed.
pub fn heirloom_seeds(p: &Profile) -> u32 {
    p.xp_by_index()
        .iter()
        .map(|&xp| stat::level_from_xp(xp).saturating_sub(20) / 10)
        .sum()
}

/// A short line on a tile's face, so the hub shows progress without opening a page.
pub fn badge(tile: Tile, p: &Profile) -> String {
    match tile {
        Tile::Level => {
            let h = hearth_level(p);
            format!(
                "{} / {HEARTH_XP_PER_LEVEL} XP to Level {}",
                h.into,
                h.level + 1
            )
        }
        Tile::Profile => match p.equipment.iter().count() {
            0 => "Nothing worn yet".into(),
            1 => "1 piece worn".into(),
            n => format!("{n} pieces worn"),
        },
        Tile::Skills => format!("Total Lv {}", p.buttons.total_level()),
        Tile::Collections => {
            let found = data::MATERIALS
                .iter()
                .filter(|m| p.inventory.count(m.key) > 0)
                .count();
            format!("{found} / {} found", collections(p).len())
        }
        Tile::Recipes => format!(
            "{} ready",
            recipe::all()
                .iter()
                .filter(|r| r.ready(&p.inventory))
                .count()
        ),
        Tile::Quests => format!("{} open", quests(p).iter().filter(|q| !q.locked).count()),
        Tile::Calendar => crate::seasons::date(&now()),
        Tile::Warps => "1 awake".into(),
        Tile::Crafting => "Craft · Reforge".into(),
        Tile::Storage => {
            let total = p.inventory.slots().len();
            format!("{} / {total} slots", total - p.inventory.free_slots())
        }
        Tile::Pets => "None yet".into(),
        Tile::Talismans => format!("{} / 2 worn", worn_talismans(p)),
        Tile::Prestige => format!("{} seeds", heirloom_seeds(p)),
    }
}

/// Tooltip rows for a hub tile.
pub fn tile_lines(tile: Tile, p: &Profile) -> Vec<(String, String)> {
    let h = hearth_level(p);
    let v = |a: &str, b: String| (a.to_string(), b);
    match tile {
        Tile::Level => vec![
            v("Level", h.level.to_string()),
            v("Total XP", h.xp.to_string()),
        ],
        Tile::Profile => vec![
            v("Gear worn", p.equipment.iter().count().to_string()),
            v("Season", "Autumn".into()),
        ],
        Tile::Skills => {
            let best = Skill::ALL
                .iter()
                .max_by_key(|&&s| p.buttons.skill_level(s))
                .copied()
                .unwrap_or(Skill::General);
            vec![
                v(
                    "Highest",
                    format!("{} {}", best.name(), p.buttons.skill_level(best)),
                ),
                v("Skills", "6".into()),
            ]
        }
        Tile::Collections => vec![v("Tiers", COLLECTION_TIERS.len().to_string())],
        Tile::Recipes => vec![v("Known", recipe::all().len().to_string())],
        Tile::Quests => vec![v("Open", badge(tile, p))],
        Tile::Calendar => {
            let t = now();
            let (c, ampm) = crate::seasons::clock(t.hour());
            vec![
                v("Date", crate::seasons::date(&t)),
                v("Time", format!("{c} {ampm}")),
                v("Part of day", crate::seasons::period(t.hour()).into()),
            ]
        }
        Tile::Warps => vec![v("Awake", "1 of 11".into())],
        Tile::Crafting => vec![v(
            "Gem Dust",
            p.inventory.count("orvale:gem_dust").to_string(),
        )],
        Tile::Storage => vec![v("Pack", badge(tile, p))],
        Tile::Pets => vec![v("Befriended", "0 of 6".into())],
        Tile::Talismans => vec![
            v("Slots", "2".into()),
            v("Next slot", "Hearth Level 5".into()),
        ],
        Tile::Prestige => vec![v("Seeds at harvest", heirloom_seeds(p).to_string())],
    }
}

fn worn_talismans(p: &Profile) -> usize {
    p.equipment
        .iter()
        .filter(|g| g.def().is_some_and(|d| d.layer == Layer::Accessory))
        .count()
}

fn layer_name(l: Layer) -> &'static str {
    match l {
        Layer::Tool(_) | Layer::Break(_) => "Tool",
        Layer::Armour(_) => "Armour",
        Layer::Accessory => "Talisman",
    }
}

fn collections(p: &Profile) -> Vec<Slot> {
    let mut out: Vec<Slot> = data::MATERIALS
        .iter()
        .map(|m| {
            let n = p.inventory.count(m.key);
            let (tier, next) = collection_tier(n);
            let sprite = match m.key {
                "orvale:oak_log" => "log",
                "orvale:sap" => "orvale:sap",
                "orvale:sapling" => "orvale:sapling",
                "orvale:gem_dust" => "dust",
                _ => family_sprite(m.family),
            };
            let s = Slot::new(
                sprite,
                m.name,
                format!("Tier {}", roman(tier)),
                format!("A {} material.", m.family.name()),
            )
            .line("Collected", n.to_string())
            .pips(tier);
            match next {
                Some(next) => s.line("Next tier", next.to_string()),
                None => s.line("Tiers", "Complete").lit(true),
            }
        })
        .collect();
    let undiscovered = [
        ("ore", "Iron Ore", "Iron", "Shallow ore in the first ring."),
        (
            "comb",
            "Honeycomb",
            "Honey",
            "From the meadow patches past the clearing.",
        ),
        ("pearl", "Pearl", "Pearl", "Fish the deep cove to find one."),
        (
            "clay",
            "Clay",
            "Clay",
            "Dig at the riverbank once the Kiln stands.",
        ),
        ("wool", "Wool", "Wool", "Shear the hill flocks."),
        (
            "ember",
            "Ember",
            "Elements",
            "Dropped by the guardians of the far rings.",
        ),
    ];
    for (sp, n, fam, how) in undiscovered {
        out.push(
            Slot::new(sp, n, "?", how)
                .line("Family", fam)
                .line("Found", "Not yet")
                .locked(),
        );
    }
    out
}

fn quests(p: &Profile) -> Vec<Slot> {
    let logs = p.inventory.count("orvale:oak_log");
    let has_axe = p
        .equipment
        .iter()
        .chain(
            p.inventory
                .slots()
                .iter()
                .flatten()
                .filter_map(|s| match s {
                    Stack::Gear(g) => Some(g),
                    _ => None,
                }),
        )
        .any(|g| g.item == "orvale:oak_axe");
    vec![
        Slot::new(
            "log",
            "Firewood",
            "Chore",
            "Bring 20 Oak Logs to the village hearth.",
        )
        .line("Logs", format!("{} / 20", logs.min(20)))
        .line("Reward", "30 Hearth XP")
        .lit(logs >= 20),
        Slot::new(
            "axe",
            "A Proper Edge",
            "Chore",
            "Make an Oak Axe at the workbench.",
        )
        .line("Status", if has_axe { "Done" } else { "Not yet" })
        .line("Reward", "20 Hearth XP")
        .lit(has_axe),
        Slot::new(
            "warps",
            "Walk the Clearing",
            "Road",
            "Reach the edge of the first ring, 60 blocks out.",
        )
        .line("Reward", "Waystone: Clearing's Edge"),
        Slot::new(
            "workbench",
            "The Smithy's Bellows",
            "Village",
            "Help the village raise the Smithy.",
        )
        .line("Opens", "Hearth Level 3")
        .locked(),
        Slot::new(
            "lantern",
            "Lantern Night",
            "Festival",
            "Light the lanterns in the festival week.",
        )
        .line("Opens", "Winter festival")
        .locked(),
    ]
}

/// Build the page for `tile` from the profile.
pub fn page(tile: Tile, p: &Profile) -> PageView {
    let h = hearth_level(p);
    let level_chip = ("Hearth Level", h.level.to_string());
    let mut note = None;
    let (chips, slots): (Vec<(&'static str, String)>, Vec<Slot>) = match tile {
        Tile::Level => {
            let mut s: Vec<Slot> = hearth_sources(p)
                .iter()
                .map(|&(sp, n, how, xp)| {
                    Slot::new(sp, n, format!("{xp} XP"), how).line("Earned", format!("{xp} XP"))
                })
                .collect();
            for (lvl, sp, name, text) in [
                (2, "storage", "Bigger Pack", "Pack +3 slots."),
                (
                    3,
                    "workbench",
                    "Smithy Plans",
                    "The village can raise the Smithy.",
                ),
                (
                    5,
                    "talismans",
                    "Third Talisman Slot",
                    "Wear one more charm.",
                ),
                (
                    8,
                    "warps",
                    "Second Ring",
                    "Waystones past the clearing wake.",
                ),
                (
                    12,
                    "pets",
                    "Companion Leash",
                    "A second companion waits at home.",
                ),
            ] {
                let slot = Slot::new(sp, name, format!("Lv {lvl}"), text)
                    .line("Needs", format!("Hearth Level {lvl}"));
                s.push(if h.level >= lvl {
                    slot.lit(true)
                } else {
                    slot.locked()
                });
            }
            note = Some("Every system feeds Hearth XP. Milestones open as the level climbs.");
            (vec![level_chip, ("Total XP", h.xp.to_string())], s)
        }
        Tile::Profile => {
            let mut s: Vec<Slot> = p
                .equipment
                .iter()
                .filter_map(|g| g.def().map(|d| (g, d)))
                .map(|(g, d)| {
                    let name = match g.prefix.and_then(data::prefix) {
                        Some(px) => format!("{} {}", px.name, d.name),
                        None => d.name.to_string(),
                    };
                    Slot::new("workbench", name, layer_name(d.layer), "Worn.")
                        .line("Tier", roman(d.tier as u32))
                        .lit(true)
                })
                .collect();
            if s.is_empty() {
                s.push(Slot::new(
                    "storage",
                    "Nothing Worn",
                    "Gear",
                    "Craft gear at the Workbench, then equip it from your pack.",
                ));
            }
            for f in Family::ALL {
                let xp: f64 = data::STATS
                    .iter()
                    .zip(p.xp_by_index())
                    .filter(|(st, _)| st.family == f)
                    .map(|(_, &x)| x)
                    .sum();
                let trained = data::STATS.iter().any(|st| st.family == f);
                let (lvl, _, label) = progress(xp);
                let slot = Slot::new(family_sprite(f), f.name(), format!("Lv {lvl}"), f.theme())
                    .line("Family level", lvl.to_string())
                    .line("XP", label);
                s.push(if trained { slot } else { slot.locked() });
            }
            // Skill attributes from the button skills.
            for perk in Perk::ALL {
                let mut slot = Slot::new(
                    skill_sprite(perk.skill()),
                    perk.short(),
                    format!("+{:.0}%", p.buttons.perk(perk)),
                    perk_text(perk),
                )
                .line("Attribute", perk.name())
                .line("From", format!("{} level", perk.skill().name()))
                .line("Per level", format!("+{:.0}%", perk.per_level()));
                if !perk.live() {
                    slot = slot.line("Works", "Once its system is built");
                }
                s.push(slot);
            }
            (
                vec![
                    ("Season", "Autumn".into()),
                    ("Seeds", heirloom_seeds(p).to_string()),
                ],
                s,
            )
        }
        Tile::Skills => {
            let s = Skill::ALL
                .iter()
                .map(|&k| {
                    let (lvl, into, need) = p.buttons.skill_progress(k);
                    let fill = into as f32 / need.max(1) as f32;
                    Slot::new(
                        skill_sprite(k),
                        k.name(),
                        format!("Lv {lvl}"),
                        format!(
                            "Press the {} button by the plaza. Each press gives +1 {}.",
                            k.name(),
                            k.stat().name()
                        ),
                    )
                    .line("Level", lvl.to_string())
                    .line("XP to next", format!("{into} / {need}"))
                    .line("Presses", p.buttons.presses[k.index()].to_string())
                    .line(k.stat().name(), p.buttons.stat(k.stat()).to_string())
                    .lines_from(crate::buttons::perks::Perk::of(k).map(|perk| {
                        (
                            perk.name().to_string(),
                            format!("+{:.0}%", p.buttons.perk(perk)),
                        )
                    }))
                    .pips((fill * 5.0) as u32)
                })
                .collect();
            note = Some("Press the six buttons beside the plaza to train these skills.");
            let total = p.buttons.total_level();
            (
                vec![
                    ("Total level", total.to_string()),
                    ("Max", crate::buttons::MAX_SKILL_LEVEL.to_string()),
                ],
                s,
            )
        }
        Tile::Collections => {
            let s = collections(p);
            let found = s
                .iter()
                .filter(|x| !x.locked && x.lines[0].1 != "0")
                .count();
            (
                vec![
                    ("Found", format!("{found} / {}", s.len())),
                    ("Tiers", COLLECTION_TIERS.len().to_string()),
                ],
                s,
            )
        }
        Tile::Recipes => {
            let mut s: Vec<Slot> = recipe::all().iter().map(|r| recipe_slot(r, p)).collect();
            for (sp, n, how) in [
                ("sickle", "Honey Sickle", "Honey collection Tier I"),
                ("rod", "Pearl Rod", "Pearl collection Tier I"),
                ("wool", "Mossweave Vest", "Wool collection Tier II"),
            ] {
                s.push(
                    Slot::new(sp, n, "Unknown", "A recipe still to find.")
                        .line("Reveals at", how)
                        .locked(),
                );
            }
            (vec![("Known", recipe::all().len().to_string())], s)
        }
        Tile::Quests => {
            let s = quests(p);
            (
                vec![
                    ("Open", s.iter().filter(|q| !q.locked).count().to_string()),
                    level_chip,
                ],
                s,
            )
        }
        Tile::Calendar => {
            let t = now();
            let cal = crate::seasons::calendar();
            let season = t.season(&cal) as usize;
            let day = t.day_of_season(&cal);
            let left = cal.season_days - day;
            let (clock, ampm) = crate::seasons::clock(t.hour());
            let mut s: Vec<Slot> = [
                ("orvale:sapling", "Bloom regrows faster.", "Blossom Fair"),
                ("comb", "Long days, calm seas.", "Tide Regatta"),
                ("log", "The village season.", "Harvest Festival"),
                ("pearl", "Frost on the ridges.", "Lantern Night"),
            ]
            .iter()
            .enumerate()
            .map(|(i, &(sp, blurb, fest))| {
                let ahead = (i + 4 - season) % 4;
                let tag = match ahead {
                    0 => format!("Day {} of {}", day + 1, cal.season_days),
                    _ => in_days(left + (ahead as u32 - 1) * cal.season_days),
                };
                Slot::new(sp, crate::seasons::NAMES[i], &tag, blurb)
                    .line("Ends with", fest)
                    .lit(ahead == 0)
            })
            .collect();
            let fest = [
                "Blossom Fair",
                "Tide Regatta",
                "Harvest Festival",
                "Lantern Night",
            ][season];
            s.push(
                Slot::new(
                    "level",
                    fest,
                    &if left <= 1 {
                        "Today".to_string()
                    } else {
                        in_days(left - 1)
                    },
                    "The season's last day. Stats settle to their floor; earn Heirloom Seeds.",
                )
                .line("Season day", format!("{} of {}", day + 1, cal.season_days))
                .lit(left <= 1),
            );
            let market = 7 - (t.day_count() % 7) as u32;
            s.push(
                Slot::new(
                    "storage",
                    "Market Day",
                    &if market == 7 {
                        "Today".to_string()
                    } else {
                        in_days(market)
                    },
                    "Traders visit the square with rare materials.",
                )
                .line("Every", "7 days")
                .lit(market == 7),
            );
            s.push(
                Slot::new(
                    "lantern",
                    "Clock",
                    format!("{clock} {ampm}"),
                    "A day lasts 24 minutes of play.",
                )
                .line("Part of day", crate::seasons::period(t.hour())),
            );
            (
                vec![
                    ("Season", crate::seasons::NAMES[season].into()),
                    ("Time", crate::seasons::period(t.hour()).into()),
                ],
                s,
            )
        }
        Tile::Warps => {
            let mut s = vec![
                Slot::new(
                    "warps",
                    "Village Square",
                    "Awake",
                    "The plaza at the heart of the village.",
                )
                .line("Travel", "Free")
                .lit(true),
                Slot::new(
                    "warps",
                    "Clearing's Edge",
                    "Ring 1",
                    "Oak, honey and shallow ore.",
                )
                .line("Distance", "60 to 150 blocks")
                .locked(),
                Slot::new(
                    "warps",
                    "Old Oak Hollow",
                    "Ring 2",
                    "Old Oaks and the deep cove.",
                )
                .line("Opens", "Grain 20 or Depth 10")
                .locked(),
                Slot::new(
                    "warps",
                    "Gem Ridge",
                    "Ring 3",
                    "Ancient oaks and gem veins.",
                )
                .line("Opens", "Strata 15 and Ember 25")
                .locked(),
            ];
            for i in 1..=7 {
                s.push(
                    Slot::new(
                        "heirlooms",
                        format!("Landmark {}", roman(i)),
                        "Ring 4",
                        "Undiscovered. Each holds one guardian.",
                    )
                    .line("Distance", "About 600 blocks")
                    .locked(),
                );
            }
            (
                vec![("Awake", "1".into()), ("Landmarks", "0 / 7".into())],
                s,
            )
        }
        Tile::Crafting => {
            let mut s = vec![
                Slot::new(
                    "workbench",
                    "Workbench",
                    "Open",
                    "Crafts tools, armour and charms from your pack.",
                )
                .line("Station", "Built")
                .lit(true),
                Slot::new("workbench", "Smithy", "Building", "Opens Tier II reforges.")
                    .line("Costs", "Iron bars, Gem Dust")
                    .locked(),
                Slot::new("clay", "Kiln", "Building", "Fires Clay in batches.")
                    .line("Costs", "Clay, Sap")
                    .locked(),
            ];
            s.extend(recipe::gear().iter().map(|r| recipe_slot(r, p)));
            for px in data::PREFIXES {
                s.push(
                    Slot::new(
                        "dust",
                        px.name,
                        "Prefix",
                        "A reforge roll. Pay Gem Dust to reroll.",
                    )
                    .line("Weight", px.weight.to_string())
                    .line(
                        "Tier I",
                        match px.key {
                            "orvale:swift" => "+15% action speed",
                            "orvale:keen" => "+4% Perfect chance",
                            _ => "",
                        },
                    ),
                );
            }
            (
                vec![("Gem Dust", p.inventory.count("orvale:gem_dust").to_string())],
                s,
            )
        }
        Tile::Storage => {
            let total = p.inventory.slots().len();
            let used = total - p.inventory.free_slots();
            let mut s = vec![
                Slot::new(
                    "storage",
                    "Pack",
                    format!("{used} / {total}"),
                    "Carried with you. Grows with Hearth Level.",
                )
                .line("Used", used.to_string())
                .line("Free", p.inventory.free_slots().to_string())
                .lit(true),
                Slot::new("storage", "Barn", "Building", "Village storage.")
                    .line("Costs", "Oak Logs, Wool")
                    .locked(),
            ];
            for f in Family::ALL {
                s.push(
                    Slot::new(
                        family_sprite(f),
                        format!("{} Satchel", f.name()),
                        "Tier II",
                        format!("Holds {} materials.", f.name()),
                    )
                    .line("Opens", format!("{} collection Tier II", f.name()))
                    .locked(),
                );
            }
            (
                vec![("Free slots", p.inventory.free_slots().to_string())],
                s,
            )
        }
        Tile::Pets => {
            let s = [
                (
                    "pets",
                    "Ember Fox",
                    "Oak",
                    "Chop presses give a little more XP.",
                    "The village woods",
                ),
                (
                    "hedgehog",
                    "Burrow Hedgehog",
                    "Iron",
                    "Mining shows nearby veins.",
                    "Under the ridges",
                ),
                (
                    "bee",
                    "Meadow Bee",
                    "Honey",
                    "Patches regrow a little faster.",
                    "Meadow patches",
                ),
                (
                    "otter",
                    "River Otter",
                    "Pearl",
                    "Bites come a little sooner.",
                    "The deep cove",
                ),
                (
                    "moth",
                    "Dusk Moth",
                    "Elements",
                    "Shade lasts longer at night.",
                    "Lantern Night",
                ),
                (
                    "cat",
                    "Hearth Cat",
                    "Wool",
                    "Chill drains faster near a hearth.",
                    "The tavern",
                ),
            ]
            .iter()
            .map(|&(sp, n, f, t, where_)| {
                Slot::new(sp, n, f, t)
                    .line("Family", f)
                    .line("Find", where_)
                    .locked()
            })
            .collect();
            (
                vec![("Befriended", "0 / 6".into()), ("Walking", "None".into())],
                s,
            )
        }
        Tile::Talismans => {
            let worn: Vec<&str> = p.equipment.iter().map(|g| g.item).collect();
            let s = [
                (
                    "charm",
                    "orvale:seedling_charm",
                    "Seedling Charm",
                    "Every 10th chop plants a sapling.",
                ),
                (
                    "locket",
                    "gem_locket",
                    "Gem Locket",
                    "5% of Perfect presses drop a Gem Shard.",
                ),
                (
                    "ring",
                    "pearl_ring",
                    "Pearl Ring",
                    "A catch refills the Cast band.",
                ),
                (
                    "lantern",
                    "moth_lantern",
                    "Moth Lantern",
                    "At night, doubles Shade while it burns.",
                ),
            ]
            .iter()
            .map(|&(sp, k, n, t)| {
                let known = data::item(k).is_some();
                let on = worn.contains(&k);
                let slot = Slot::new(
                    sp,
                    n,
                    if on {
                        "Worn"
                    } else if known {
                        "Known"
                    } else {
                        "Unknown"
                    },
                    t,
                )
                .line("Effect", t);
                if known {
                    slot.lit(on)
                } else {
                    slot.line("Recipe", "Not found yet").locked()
                }
            })
            .collect();
            (
                vec![("Slots", "2".into()), ("Next slot", "Level 5".into())],
                s,
            )
        }
        Tile::Prestige => {
            let seeds = heirloom_seeds(p);
            let mut s = vec![Slot::new(
                "heirlooms",
                "Seeds This Season",
                seeds.to_string(),
                "One seed for every 10 levels above 20, summed over every stat.",
            )
            .line("At the harvest", seeds.to_string())];
            for (n, cost, t) in [
                (
                    "Deep Roots",
                    3,
                    "Start each season with every stat at level 12.",
                ),
                ("Second Prefix", 5, "Reforged gear keeps two prefixes."),
                ("Early Roads", 4, "Ring tiers open five levels sooner."),
                ("Long Lull", 2, "Rest stores two more hours."),
            ] {
                let slot = Slot::new("orvale:sapling", n, format!("{cost} seeds"), t)
                    .line("Cost", format!("{cost} Heirloom Seeds"));
                s.push(if seeds >= cost {
                    slot.lit(true)
                } else {
                    slot.locked()
                });
            }
            (
                vec![("Seeds", seeds.to_string()), ("Seasons done", "0".into())],
                s,
            )
        }
    };
    PageView { chips, slots, note }
}

/// A recipe as a Hearthbook slot: its icon, what it makes, and what it takes from the bag with how much is held.
fn recipe_slot(r: &Recipe, p: &Profile) -> Slot {
    let ready = r.ready(&p.inventory);
    let (sprite, tag, text): (&'static str, String, String) = match r.makes {
        Makes::Gear(key) => match data::item(key) {
            Some(i) => (
                match i.layer {
                    Layer::Tool(a) => action_sprite(a),
                    Layer::Break(class) => break_sprite(class),
                    Layer::Armour(_) => "profile",
                    Layer::Accessory => "charm",
                },
                if ready {
                    "Ready".into()
                } else {
                    layer_name(i.layer).into()
                },
                format!(
                    "Tier {} {}.",
                    roman(i.tier as u32),
                    layer_name(i.layer).to_lowercase()
                ),
            ),
            None => ("recipes", "Unknown".into(), String::new()),
        },
        Makes::Items { key, count } => (
            item_sprite(key),
            match (ready, item_block(key).is_some()) {
                (true, _) => "Ready".into(),
                (false, true) => "Block".into(),
                (false, false) => "Material".into(),
            },
            format!("Makes {count} {}.", recipe::kind_name(key)),
        ),
    };
    let mut s = Slot::new(sprite, r.name, tag, text);
    for &(k, n) in r.ingredients {
        s = s.line(
            recipe::kind_name(k),
            format!("{} / {n}", p.inventory.count(k)),
        );
    }
    s.lit(ready)
}

/// The icon of a block or material recipe's output.
fn item_sprite(key: &str) -> &'static str {
    match key {
        "plank" => "log",
        "orvale:stick" => "orvale:sapling",
        "glass" => "dust",
        "brick" => "clay",
        "lantern" => "charm",
        _ => "recipes",
    }
}

/// Where a level stands on a level track.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LevelState {
    Reached,
    Current,
    Next,
    Later,
}

/// One level on a skill's track.
#[derive(Clone, Debug, PartialEq)]
pub struct LevelSlot {
    pub level: u32,
    pub state: LevelState,
    /// What this level opens beyond the per-level bonus, if it is a milestone.
    pub milestone: Option<&'static str>,
    pub lines: Vec<(String, String)>,
}

/// Levels shown on a track.
pub const TRACK_LEN: u32 = 20;

/// Per-level bonus, the stat it raises, and the milestones, for each skill. Placeholders for the balance pass.
fn track_data(a: Action) -> (&'static str, &'static str, &'static [(u32, &'static str)]) {
    match a {
        Action::Chop => (
            "+1% chop power",
            "Grain",
            &[
                (3, "Sap drops twice as often"),
                (5, "Old Oaks show their rings"),
                (8, "Heartwood can drop"),
                (10, "Oak Satchel recipe"),
                (12, "Swift reforges roll higher"),
                (15, "Ancient oaks in Ring 3"),
                (20, "Title: Woodwarden"),
            ],
        ),
        Action::Mine => (
            "+1% mine power",
            "Hardness",
            &[
                (3, "Veins glint at night"),
                (5, "Iron Pickaxe II recipe"),
                (8, "Deep ore in Ring 2"),
                (10, "Iron Satchel recipe"),
                (15, "Gem veins in Ring 3"),
                (20, "Title: Stonekeeper"),
            ],
        ),
        Action::Forage => (
            "+1% forage yield",
            "Nectar",
            &[
                (3, "Patches regrow 5% faster"),
                (5, "Honey Sickle II recipe"),
                (10, "Honey Satchel recipe"),
                (15, "Royal comb can drop"),
                (20, "Title: Meadowkin"),
            ],
        ),
        Action::Fish => (
            "+1% bite speed",
            "Cast",
            &[
                (3, "The cove opens at dusk"),
                (5, "Pearl Rod II recipe"),
                (10, "Pearl Satchel recipe"),
                (15, "Deep cove fish"),
                (20, "Title: Tidecaller"),
            ],
        ),
        Action::Fight => (
            "+1% fight power",
            "Ember",
            &[
                (5, "Ring 2 guardians"),
                (10, "Elements Satchel recipe"),
                (20, "Title: Wardbearer"),
            ],
        ),
        Action::Craft => (
            "+1% craft yield",
            "Fire",
            &[
                (5, "Glazed clay"),
                (10, "Clay Satchel recipe"),
                (20, "Title: Kilnmaster"),
            ],
        ),
    }
}

/// The skill's level track: every level up to `TRACK_LEN`, with its state and rewards.
pub fn level_track(p: &Profile, a: Action) -> Vec<LevelSlot> {
    let lv = skill_level(p, a);
    let (per, stat_name, miles) = track_data(a);
    (1..=TRACK_LEN)
        .map(|n| {
            let milestone = miles.iter().find(|m| m.0 == n).map(|m| m.1);
            let state = match n {
                n if n < lv => LevelState::Reached,
                n if n == lv => LevelState::Current,
                n if n == lv + 1 => LevelState::Next,
                _ => LevelState::Later,
            };
            let mut lines = vec![
                ("Bonus".to_string(), per.to_string()),
                ("Stat".to_string(), format!("{stat_name} +1")),
            ];
            if let Some(m) = milestone {
                lines.push(("Unlocks".to_string(), m.to_string()));
            }
            lines.push((
                "Total XP".to_string(),
                format!("{:.0}", stat::xp_for_level(n)),
            ));
            LevelSlot {
                level: n,
                state,
                milestone,
                lines,
            }
        })
        .collect()
}

/// A profile with some progress, for capture presets and previews of the Hearthbook.
pub fn sample_profile() -> Profile {
    let mut p = Profile::new();
    for (k, l) in [
        ("grain", 7),
        ("knot", 4),
        ("hardness", 2),
        ("padding", 3),
        ("ruby", 1),
    ] {
        p.set_level(k, l);
    }
    let _ = p.inventory.add_material("orvale:oak_log", 64);
    let _ = p.inventory.add_material("orvale:sap", 12);
    let _ = p.inventory.add_material("orvale:gem_dust", 3);
    p.buttons = crate::buttons::Ledger {
        stats: [212, 41, 9, 3, 1, 0],
        skill_xp: [480, 260, 96, 40, 15, 0],
        presses: [480, 130, 32, 10, 3, 0],
    };
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tile_has_a_sprite_a_unique_key_and_a_full_page() {
        let p = sample_profile();
        for t in Tile::ALL {
            assert_eq!(Tile::from_key(t.key()), Some(t));
            assert!(
                sprites::SPRITES.iter().any(|(k, _)| *k == t.key()),
                "{t:?} sprite"
            );
            let v = page(t, &p);
            assert!(v.slots.len() >= 3, "{t:?} has {} slots", v.slots.len());
            for s in &v.slots {
                assert!(
                    sprites::SPRITES.iter().any(|(k, _)| *k == s.sprite),
                    "{} sprite {}",
                    s.name,
                    s.sprite
                );
            }
            assert!(!badge(t, &Profile::new()).is_empty());
        }
    }

    #[test]
    fn level_tracks_mark_the_current_level() {
        let p = sample_profile();
        let lv = skill_level(&p, Action::Chop);
        let track = level_track(&p, Action::Chop);
        assert_eq!(track.len(), TRACK_LEN as usize);
        assert_eq!(track[lv as usize - 1].state, LevelState::Current);
        assert!(track.iter().any(|l| l.milestone.is_some()));
    }

    #[test]
    fn hearth_level_grows_with_stats_and_collections() {
        assert_eq!(hearth_level(&Profile::new()).level, 0);
        assert!(hearth_level(&sample_profile()).level >= 1);
        assert_eq!(collection_tier(64), (2, Some(200)));
    }

    #[test]
    fn your_profile_never_names_hearth_level() {
        for p in [sample_profile(), Profile::new()] {
            let view = page(Tile::Profile, &p);
            let banner = hero(Tile::Profile, &p);
            let mut words = vec![badge(Tile::Profile, &p), banner.title, banner.sub];
            words.extend(
                tile_lines(Tile::Profile, &p)
                    .into_iter()
                    .flat_map(|(a, b)| [a, b]),
            );
            words.extend(
                view.chips
                    .iter()
                    .flat_map(|(a, b)| [a.to_string(), b.clone()]),
            );
            for s in &view.slots {
                words.push(s.name.clone());
                words.push(s.tag.clone());
                words.push(s.blurb.clone());
                words.extend(s.lines.iter().flat_map(|(a, b)| [a.clone(), b.clone()]));
            }
            for w in words {
                assert!(!w.contains("Hearth Level"), "Your Profile says {w:?}");
            }
        }
    }
}

/// The banner at the top of a page: a headline, a line under it, and a progress bar when the page has one.
#[derive(Clone, Debug, PartialEq)]
pub struct Hero {
    pub title: String,
    pub sub: String,
    /// 0 to 1, when the page tracks progress toward something.
    pub progress: Option<f32>,
}

/// The banner for a page. The headline is the page's main number; the line under it says what it means, or what
/// to do first when nothing is open yet.
pub fn hero(tile: Tile, p: &Profile) -> Hero {
    let view = page(tile, p);
    let open = view.slots.iter().filter(|s| !s.locked).count();
    let total = view.slots.len().max(1);
    let (title, progress) = match tile {
        Tile::Level => {
            let h = hearth_level(p);
            (
                format!("Hearth Level {}", h.level),
                Some(h.into as f32 / HEARTH_XP_PER_LEVEL as f32),
            )
        }
        Tile::Profile => ("Your Profile".into(), None),
        Tile::Skills => {
            let sum = p.buttons.total_level();
            let max = Skill::ALL.len() as u32 * crate::buttons::MAX_SKILL_LEVEL;
            (format!("Total Level {sum}"), Some(sum as f32 / max as f32))
        }
        Tile::Collections | Tile::Talismans | Tile::Pets | Tile::Recipes => {
            (badge(tile, p), Some(open as f32 / total as f32))
        }
        Tile::Calendar => {
            let cal = crate::seasons::calendar();
            let t = now();
            (
                crate::seasons::date(&t),
                Some((t.day_of_season(&cal) + 1) as f32 / cal.season_days as f32),
            )
        }
        _ => (badge(tile, p), None),
    };
    let sub = if open == 0 {
        match tile {
            Tile::Pets => {
                "No companions yet. Feed a wild critter its favourite food to befriend it.".into()
            }
            Tile::Talismans => "No talismans yet. Craft one at the Workbench to wear it.".into(),
            Tile::Prestige => "Heirlooms open once a season ends. Seeds carry over.".into(),
            _ => "Nothing open yet. Keep playing and this page fills in.".into(),
        }
    } else {
        tile.blurb().into()
    };
    Hero {
        title,
        sub,
        progress,
    }
}

#[cfg(test)]
mod hero_tests {
    use super::*;

    #[test]
    fn every_page_has_a_hero_with_text_and_sane_progress() {
        for p in [sample_profile(), Profile::default()] {
            for t in Tile::ALL {
                let h = hero(t, &p);
                assert!(!h.title.is_empty() && !h.sub.is_empty(), "{t:?}");
                if let Some(f) = h.progress {
                    assert!((0.0..=1.0).contains(&f), "{t:?} {f}");
                }
            }
        }
    }
}

#[cfg(test)]
mod calendar_tests {
    use super::*;

    #[test]
    fn the_calendar_follows_the_world_clock() {
        let cal = crate::seasons::calendar();
        set_now(terrane_core::sky::WorldTime::at(&cal, 0, 4, 13.0));
        assert_eq!(badge(Tile::Calendar, &sample_profile()), "Spring, Day 5");
        let v = page(Tile::Calendar, &sample_profile());
        assert!(v.slots[0].lit && v.slots[0].tag == "Day 5 of 24");
        assert_eq!(v.slots[1].tag, "In 20 days");
        assert_eq!(v.slots[4].name, "Blossom Fair");
        set_now(crate::seasons::start());
        assert_eq!(badge(Tile::Calendar, &sample_profile()), "Autumn, Day 1");
    }
}
