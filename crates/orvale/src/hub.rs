//! The Hearthbook: the game's central menu. One hub of tiles, each opening a page built from one template.
//!
//! This module is data only, with no drawing: the tiles, their groups, icons and tooltips, and the
//! content of every page, read from the player's `Profile` and the gameplay tables. The game's menu code
//! (`terrane_app/src/menu/hub.rs`) draws it. Design: `docs/game/HEARTHBOOK.md`.
//!
//! Systems that are not built yet (quests, pets, the calendar clock, warps, prestige) show their designed
//! content as locked cards with the condition that opens them, so every page is complete and honest.
use crate::gameplay::action::Action;
use crate::gameplay::data;
use crate::gameplay::item::Layer;
use crate::gameplay::profile::Profile;
use crate::gameplay::stat::{self, Family};
use crate::theme::{self, Rgb};

/// One tile on the hub, and the page it opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tile {
    Profile,
    Skills,
    Collections,
    Recipes,
    Level,
    Quests,
    Calendar,
    Crafting,
    Storage,
    Pets,
    Talismans,
    Warps,
    Prestige,
}

impl Tile {
    pub const ALL: [Tile; 13] = [
        Tile::Profile,
        Tile::Skills,
        Tile::Collections,
        Tile::Recipes,
        Tile::Level,
        Tile::Quests,
        Tile::Calendar,
        Tile::Crafting,
        Tile::Storage,
        Tile::Pets,
        Tile::Talismans,
        Tile::Warps,
        Tile::Prestige,
    ];

    /// The name a capture preset uses: `hub_skills` opens the Skills page.
    pub const fn key(self) -> &'static str {
        match self {
            Tile::Profile => "profile",
            Tile::Skills => "skills",
            Tile::Collections => "collections",
            Tile::Recipes => "recipes",
            Tile::Level => "level",
            Tile::Quests => "quests",
            Tile::Calendar => "calendar",
            Tile::Crafting => "crafting",
            Tile::Storage => "storage",
            Tile::Pets => "pets",
            Tile::Talismans => "talismans",
            Tile::Warps => "warps",
            Tile::Prestige => "prestige",
        }
    }

    pub fn from_key(key: &str) -> Option<Tile> {
        Tile::ALL.into_iter().find(|t| t.key() == key)
    }

    pub const fn name(self) -> &'static str {
        match self {
            Tile::Profile => "Your Profile",
            Tile::Skills => "Skills",
            Tile::Collections => "Collections",
            Tile::Recipes => "Recipe Book",
            Tile::Level => "Hearth Level",
            Tile::Quests => "Quests",
            Tile::Calendar => "Calendar",
            Tile::Crafting => "Workbench",
            Tile::Storage => "Storage",
            Tile::Pets => "Companions",
            Tile::Talismans => "Talismans",
            Tile::Warps => "Waystones",
            Tile::Prestige => "Heirlooms",
        }
    }

    /// One line under the page title, and the first line of the tooltip.
    pub const fn blurb(self) -> &'static str {
        match self {
            Tile::Profile => "Your gear, your stats and where you stand.",
            Tile::Skills => "Six crafts of the valley, trained one press at a time.",
            Tile::Collections => "Every material you have gathered, by family.",
            Tile::Recipes => "What you can make, and what it takes.",
            Tile::Level => "One level for everything you do in Orvale.",
            Tile::Quests => "Errands from the village and the roads beyond.",
            Tile::Calendar => "Seasons, festivals and the turning of the year.",
            Tile::Crafting => "Make gear and reforge it at the bench.",
            Tile::Storage => "Your pack, the barn and the family satchels.",
            Tile::Pets => "Critters who follow you and lend a hand.",
            Tile::Talismans => "Charms and trinkets with quiet, lasting effects.",
            Tile::Warps => "Travel between the places you have reached.",
            Tile::Prestige => "Seeds of past seasons, and the perks they buy.",
        }
    }

    /// Detail lines in the tooltip, under the blurb.
    pub const fn tip(self) -> &'static [&'static str] {
        match self {
            Tile::Profile => &[
                "Equipped gear and its bonuses",
                "Your eight stat families at a glance",
            ],
            Tile::Skills => &[
                "Chop, Mine, Forage, Fish, Fight, Craft",
                "Each skill trains one stat family",
            ],
            Tile::Collections => &[
                "Collect more to open new tiers",
                "Tiers unlock recipes and satchels",
            ],
            Tile::Recipes => &[
                "Gold marks a recipe you can make now",
                "Unknown recipes show what reveals them",
            ],
            Tile::Level => &[
                "Earn Hearth XP from every system",
                "Milestones add slots and open roads",
            ],
            Tile::Quests => &[
                "Village chores and road errands",
                "Rewards in Hearth XP and materials",
            ],
            Tile::Calendar => &[
                "Four seasons, each with a festival",
                "The season ends at the harvest",
            ],
            Tile::Crafting => &["Craft from your pack", "Reforge with Gem Dust for a prefix"],
            Tile::Storage => &[
                "Pack slots grow with Hearth Level",
                "Satchels hold one family each",
            ],
            Tile::Pets => &[
                "Befriend critters in the wild",
                "One companion walks with you",
            ],
            Tile::Talismans => &[
                "Two talisman slots to start",
                "Each charm has one effect, no repeats",
            ],
            Tile::Warps => &[
                "Waystones wake when you reach them",
                "Travel is free and instant",
            ],
            Tile::Prestige => &[
                "Earned at each harvest festival",
                "Spent on perks that last forever",
            ],
        }
    }

    pub const fn icon(self) -> &'static Icon {
        match self {
            Tile::Profile => &ICON_PROFILE,
            Tile::Skills => &ICON_SKILLS,
            Tile::Collections => &ICON_COLLECTIONS,
            Tile::Recipes => &ICON_RECIPES,
            Tile::Level => &ICON_LEVEL,
            Tile::Quests => &ICON_QUESTS,
            Tile::Calendar => &ICON_CALENDAR,
            Tile::Crafting => &ICON_CRAFTING,
            Tile::Storage => &ICON_STORAGE,
            Tile::Pets => &ICON_PETS,
            Tile::Talismans => &ICON_TALISMANS,
            Tile::Warps => &ICON_WARPS,
            Tile::Prestige => &ICON_PRESTIGE,
        }
    }
}

/// A labelled run of tiles on the hub. The profile sits above the groups as its own wide banner.
pub struct Group {
    pub name: &'static str,
    pub tiles: &'static [Tile],
}

/// The hub's layout: the progress row first, then belongings, then travel and legacy.
pub const GROUPS: &[&[Group]] = &[
    &[Group {
        name: "Journey",
        tiles: &[
            Tile::Skills,
            Tile::Collections,
            Tile::Recipes,
            Tile::Level,
            Tile::Quests,
            Tile::Calendar,
        ],
    }],
    &[
        Group {
            name: "Belongings",
            tiles: &[Tile::Crafting, Tile::Storage, Tile::Pets, Tile::Talismans],
        },
        Group {
            name: "Roads",
            tiles: &[Tile::Warps, Tile::Prestige],
        },
    ],
];

/// A 12 by 12 pixel icon. Each character is one pixel: see `icon_color`.
pub type Icon = [&'static str; 12];

/// The colour of one icon pixel, or None for clear. Icons use only the Orvale palette.
pub fn icon_color(c: char) -> Option<Rgb> {
    Some(match c {
        'g' => theme::EMBER,
        'G' => theme::GLOW,
        'p' => theme::EMBER_PRESSED,
        'c' => theme::CREAM,
        'f' => theme::FIRST_LIGHT,
        's' => theme::STONE,
        'S' => theme::STONE_LIGHT,
        'r' => theme::ROSE,
        'd' => theme::SLATE,
        'h' => theme::HAZE_HI,
        'H' => theme::HAZE,
        'k' => theme::SHADE,
        'm' => theme::MUTED,
        'w' => [0x8A, 0x5A, 0x3C], // bark
        'W' => [0xB0, 0x7A, 0x4E], // light wood
        'l' => [0x8F, 0xA8, 0x5E], // leaf
        'b' => [0x6F, 0x9F, 0xC8], // water
        _ => return None,
    })
}

// A hooded wanderer's head and shoulders.
const ICON_PROFILE: Icon = [
    "....rrrr....",
    "...rrrrrr...",
    "..rrkkkkrr..",
    "..rkccccdr..",
    "..rkcckcdr..",
    "..rrccccrr..",
    "...rrccrr...",
    "..rrrggrrr..",
    ".rrrrggrrrr.",
    ".rrrrrrrrrr.",
    "rrrrrrrrrrrr",
    "rrrrrrrrrrrr",
];
// A crossed axe and pickaxe.
const ICON_SKILLS: Icon = [
    "SS........SS",
    "SSS......SSS",
    ".SSw....wSS.",
    "..Sww..wwS..",
    "....ww.w....",
    ".....ww.....",
    "....w.ww....",
    "...w...ww...",
    "..w.....ww..",
    ".w.......ww.",
    "w.........w.",
    "............",
];
// Three stacked gem, log and ore chunks.
const ICON_COLLECTIONS: Icon = [
    ".....hh.....",
    "....hffh....",
    "...hhffhh...",
    "....hhhh....",
    "..wwwwwWW...",
    ".wWWwwwwWw..",
    ".wwwwwwwww..",
    "...ssSSss...",
    "..sSSggSSs..",
    ".ssSgGgSsss.",
    ".sssSSssss..",
    "............",
];
// An open book with a gold ribbon.
const ICON_RECIPES: Icon = [
    "............",
    ".ccc....ccc.",
    "cmmcc..ccmmc",
    "cmcccccccmmc",
    "cmmccgcccmmc",
    "cmccgccccmmc",
    "cmmccgcccmmc",
    "cmccccgccmmc",
    "cccccgcccccc",
    "rrrrrgrrrrrr",
    ".....g......",
    "............",
];
// A flame over a hearth stone: the central level.
const ICON_LEVEL: Icon = [
    ".....g......",
    "....gg......",
    "....gGg.....",
    "...gGGg.g...",
    "...gGfGgg...",
    "..gGffGGg...",
    "..gGffffGg..",
    "..pgGffGgp..",
    "...pgggggp..",
    "..ssssssss..",
    ".sSSSSSSSSs.",
    ".ssssssssss.",
];
// A scroll with a wax seal.
const ICON_QUESTS: Icon = [
    "..cccccccc..",
    ".cmcccccccc.",
    "..cmmmmmmc..",
    "..cccccccc..",
    "..cmmmmmc...",
    "..cccccccc..",
    "..cmmmmc....",
    "..ccccccrr..",
    "..cccccrrrr.",
    ".cmccccrrrr.",
    "..cccccc.r..",
    "............",
];
// A page calendar with a leaf.
const ICON_CALENDAR: Icon = [
    "..s......s..",
    "rrsrrrrrrsrr",
    "rrrrrrrrrrrr",
    "cccccccccccc",
    "cmcmcmcmccmc",
    "cccccccccccc",
    "cmcmcgggcmcc",
    "ccccggGgcccc",
    "cmcmcgggcmcc",
    "cccccgcccccc",
    "cccccccccccc",
    "............",
];
// A hammer over an anvil.
const ICON_CRAFTING: Icon = [
    "...SSSS.....",
    "...SSSSw....",
    "....SS.w....",
    ".......w....",
    "........w...",
    "........w...",
    "..ssssssss..",
    ".sSSSSSSSSs.",
    "..ssssssss..",
    "....ssss....",
    "...ssssss...",
    "..ssssssss..",
];
// A bound chest with a gold clasp.
const ICON_STORAGE: Icon = [
    "............",
    "..wwwwwwww..",
    ".wWWWWWWWWw.",
    ".wWWWWWWWWw.",
    "sssssssssss.",
    ".wwwwggwwww.",
    ".wWWWgGWWWw.",
    ".wWWWWWWWWw.",
    ".wWWWWWWWWw.",
    "sssssssssss.",
    ".wwwwwwwwww.",
    "............",
];
// A sitting fox.
const ICON_PETS: Icon = [
    ".g......g...",
    ".gg....gg...",
    ".gGgggggg...",
    ".ggkgggkg...",
    "..ggcccgg...",
    "...gcckg....",
    "...ggggg....",
    "..ggggggg..g",
    "..gcccggg.gg",
    "..gcccgggggc",
    "..ggggggggc.",
    "..p.p..p.p..",
];
// A pendant on a chain with a stone.
const ICON_TALISMANS: Icon = [
    "..S......S..",
    "...S....S...",
    "....S..S....",
    ".....SS.....",
    "....gggg....",
    "...gbbhhg...",
    "..gbbbhhhg..",
    "..gbbbbhhg..",
    "..gbbbbbhg..",
    "...gbbbbg...",
    "....gggg....",
    "............",
];
// A waystone with a gold rune and a path.
const ICON_WARPS: Icon = [
    "....ssss....",
    "...sSSSSs...",
    "...sSgSSs...",
    "...sgGgSs...",
    "...sSgSSs...",
    "...sSSgSs...",
    "...sSgGSs...",
    "...sSSgSs...",
    "..ssssssss..",
    ".llllccllll.",
    "lllllcclllll",
    "....cccc....",
];
// A seed sprouting golden leaves.
const ICON_PRESTIGE: Icon = [
    "....g..g....",
    "...gGggGg...",
    "..gGg..gGg..",
    "...g.ll.g...",
    ".....ll.....",
    ".....ll.....",
    "....wwww....",
    "...wWWWWw...",
    "...wWgGWw...",
    "...wWWWWw...",
    "....wwww....",
    "............",
];

/// One card on a page: a name, a tag on the right, a line of text, and an optional progress bar.
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub title: String,
    /// Short and on the right: a level, a count, "Ready".
    pub tag: String,
    pub text: String,
    /// Fill from 0 to 1, and the label shown on the bar.
    pub progress: Option<(f32, String)>,
    /// Drawn dim, with what opens it in `text`.
    pub locked: bool,
    /// Gold border: ready to use, equipped, or the current one.
    pub highlight: bool,
}

impl Card {
    fn new(title: impl Into<String>, tag: impl Into<String>, text: impl Into<String>) -> Card {
        Card {
            title: title.into(),
            tag: tag.into(),
            text: text.into(),
            progress: None,
            locked: false,
            highlight: false,
        }
    }
    fn bar(mut self, fill: f32, label: impl Into<String>) -> Card {
        self.progress = Some((fill.clamp(0.0, 1.0), label.into()));
        self
    }
    fn locked(mut self) -> Card {
        self.locked = true;
        self
    }
    fn lit(mut self, on: bool) -> Card {
        self.highlight = on;
        self
    }
}

/// A headed block of cards.
#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    pub heading: &'static str,
    pub cards: Vec<Card>,
}

/// One page of the Hearthbook. Every page uses this shape, so one template draws them all.
#[derive(Clone, Debug, PartialEq)]
pub struct PageView {
    pub tile: Tile,
    /// Label and value pairs shown as chips under the title.
    pub chips: Vec<(&'static str, String)>,
    pub sections: Vec<Section>,
}

/// Hearth XP per Hearth Level. Flat for now; the balance pass tunes it.
pub const HEARTH_XP_PER_LEVEL: u32 = 100;

/// The central level: Hearth XP from every system, and the level it gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HearthLevel {
    pub level: u32,
    pub xp: u32,
    /// XP into the current level.
    pub into: u32,
}

/// Where each source of Hearth XP stands for a profile.
fn hearth_sources(p: &Profile) -> [(&'static str, &'static str, u32); 4] {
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
    [
        ("Stat levels", "10 per level in any stat", stat_levels * 10),
        ("Materials found", "5 per new material", found * 5),
        ("Collection tiers", "15 per tier reached", tiers * 15),
        ("Gear worn", "20 per piece equipped", gear * 20),
    ]
}

pub fn hearth_level(p: &Profile) -> HearthLevel {
    let xp: u32 = hearth_sources(p).iter().map(|s| s.2).sum();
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

/// Level, fill to the next level, and a "xp / next" label for a stat's total XP.
fn stat_progress(xp: f64) -> (u32, f32, String) {
    let level = stat::level_from_xp(xp);
    if level >= stat::MAX_LEVEL {
        return (level, 1.0, "Max".into());
    }
    let (lo, hi) = (stat::xp_for_level(level), stat::xp_for_level(level + 1));
    let fill = ((xp - lo) / (hi - lo)) as f32;
    (
        level,
        fill,
        format!("{:.0} / {:.0} XP", (xp - lo).max(0.0) + 0.0, hi - lo),
    )
}

/// The family's total stat XP and its stat count, from the starter tables.
fn family_xp(p: &Profile, f: Family) -> (f64, usize) {
    data::STATS
        .iter()
        .zip(p.xp_by_index())
        .filter(|(s, _)| s.family == f)
        .fold((0.0, 0), |(x, n), (_, &xp)| (x + xp, n + 1))
}

/// A short line for a tile's face, so the hub shows progress without opening a page.
pub fn badge(tile: Tile, p: &Profile) -> String {
    match tile {
        Tile::Profile => format!("Hearth Level {}", hearth_level(p).level),
        Tile::Skills => {
            let total: u32 = Action::ALL.iter().map(|&a| skill_progress(p, a).0).sum();
            format!("Total Lv {total}")
        }
        Tile::Collections => {
            let found = data::MATERIALS
                .iter()
                .filter(|m| p.inventory.count(m.key) > 0)
                .count();
            format!("{found} / {} found", data::MATERIALS.len())
        }
        Tile::Recipes => {
            let ready = data::ITEMS
                .iter()
                .filter(|i| p.inventory.has_all(i.recipe))
                .count();
            format!("{ready} ready")
        }
        Tile::Level => {
            let h = hearth_level(p);
            format!("{} / {HEARTH_XP_PER_LEVEL}", h.into)
        }
        Tile::Quests => format!("{} open", quests(p).iter().filter(|c| !c.locked).count()),
        Tile::Calendar => "Autumn".into(),
        Tile::Crafting => format!("{} recipes", data::ITEMS.len()),
        Tile::Storage => {
            let used = p.inventory.slots().len() - p.inventory.free_slots();
            format!("{used} / {} slots", p.inventory.slots().len())
        }
        Tile::Pets => "None yet".into(),
        Tile::Talismans => {
            let worn = p
                .equipment
                .iter()
                .filter(|g| g.def().is_some_and(|d| d.layer == Layer::Accessory))
                .count();
            format!("{worn} / 2 worn")
        }
        Tile::Warps => "1 awake".into(),
        Tile::Prestige => format!("{} seeds", heirloom_seeds(p)),
    }
}

/// A skill's level is the level of the summed XP of the stats it trains.
fn skill_progress(p: &Profile, a: Action) -> (u32, f32, String) {
    let xp: f64 = data::STATS
        .iter()
        .zip(p.xp_by_index())
        .filter(|(s, _)| s.trained_by == stat::TrainedBy::Press(a))
        .map(|(_, &x)| x)
        .sum();
    stat_progress(xp)
}

/// Seeds this profile would earn at the next harvest: one per 10 stat levels above 20, summed.
pub fn heirloom_seeds(p: &Profile) -> u32 {
    p.xp_by_index()
        .iter()
        .map(|&xp| stat::level_from_xp(xp).saturating_sub(20) / 10)
        .sum()
}

fn quests(p: &Profile) -> Vec<Card> {
    let logs = p.inventory.count("oak_log");
    let has_axe = p
        .equipment
        .iter()
        .chain(
            p.inventory
                .slots()
                .iter()
                .flatten()
                .filter_map(|s| match s {
                    crate::gameplay::inventory::Stack::Gear(g) => Some(g),
                    _ => None,
                }),
        )
        .any(|g| g.item == "oak_axe");
    vec![
        Card::new(
            "Firewood for the Hearth",
            "Chore",
            "Bring 20 Oak Logs to the village hearth.",
        )
        .bar(logs as f32 / 20.0, format!("{} / 20 logs", logs.min(20))),
        Card::new(
            "A Proper Edge",
            "Chore",
            "Make an Oak Axe at the workbench.",
        )
        .bar(
            if has_axe { 1.0 } else { 0.0 },
            if has_axe { "Done" } else { "Not yet" },
        )
        .lit(has_axe),
        Card::new(
            "Walk the Clearing",
            "Road",
            "Reach the edge of the first ring, 60 blocks out.",
        ),
        Card::new(
            "The Smithy's Bellows",
            "Village",
            "Opens at Hearth Level 3: help raise the Smithy.",
        )
        .locked(),
        Card::new(
            "Lantern Night",
            "Festival",
            "Opens in the festival week of each season.",
        )
        .locked(),
    ]
}

/// Build the page for `tile` from the profile.
pub fn page(tile: Tile, p: &Profile) -> PageView {
    let h = hearth_level(p);
    let level_chip = ("Hearth Level", h.level.to_string());
    match tile {
        Tile::Profile => {
            let gear: Vec<Card> = p
                .equipment
                .iter()
                .filter_map(|g| g.def().map(|d| (g, d)))
                .map(|(g, d)| {
                    let name = match g.prefix.and_then(data::prefix) {
                        Some(px) => format!("{} {}", px.name, d.name),
                        None => d.name.to_string(),
                    };
                    Card::new(
                        name,
                        layer_name(d.layer),
                        format!("Tier {} gear", roman(d.tier as u32)),
                    )
                    .lit(true)
                })
                .collect();
            let gear = if gear.is_empty() {
                vec![Card::new(
                    "Nothing worn",
                    "",
                    "Craft gear at the Workbench, then equip it from your pack.",
                )]
            } else {
                gear
            };
            let families = Family::ALL
                .iter()
                .map(|&f| {
                    let (xp, n) = family_xp(p, f);
                    let (lvl, fill, label) = stat_progress(xp);
                    let c = Card::new(f.name(), format!("Lv {lvl}"), f.theme());
                    if n == 0 {
                        c.locked()
                    } else {
                        c.bar(fill, label)
                    }
                })
                .collect();
            PageView {
                tile,
                chips: vec![
                    level_chip,
                    ("Season", "Autumn".into()),
                    ("Heirloom Seeds", heirloom_seeds(p).to_string()),
                ],
                sections: vec![
                    Section {
                        heading: "Equipped",
                        cards: gear,
                    },
                    Section {
                        heading: "Stat families",
                        cards: families,
                    },
                ],
            }
        }
        Tile::Skills => {
            let skills = Action::ALL
                .iter()
                .map(|&a| {
                    let (lvl, fill, label) = skill_progress(p, a);
                    let fam = Family::ALL
                        .iter()
                        .find(|f| f.trained_by() == Some(a))
                        .map_or("", |f| f.name());
                    Card::new(
                        a.name(),
                        format!("Lv {lvl}"),
                        format!("Trains the {fam} family."),
                    )
                    .bar(fill, label)
                })
                .collect();
            let stats = data::STATS
                .iter()
                .zip(p.xp_by_index())
                .map(|(s, &xp)| {
                    let (lvl, fill, label) = stat_progress(xp);
                    Card::new(s.name, format!("Lv {lvl}"), s.text).bar(fill, label)
                })
                .collect();
            PageView {
                tile,
                chips: vec![level_chip, ("Max level", stat::MAX_LEVEL.to_string())],
                sections: vec![
                    Section {
                        heading: "Skills",
                        cards: skills,
                    },
                    Section {
                        heading: "Stats",
                        cards: stats,
                    },
                ],
            }
        }
        Tile::Collections => {
            let mut sections = Vec::new();
            for f in Family::ALL {
                let cards: Vec<Card> = data::MATERIALS
                    .iter()
                    .filter(|m| m.family == f)
                    .map(|m| {
                        let n = p.inventory.count(m.key);
                        let (tier, next) = collection_tier(n);
                        let c = Card::new(
                            m.name,
                            format!("Tier {}", roman(tier)),
                            format!("{n} collected"),
                        );
                        match next {
                            Some(next) => c.bar(n as f32 / next as f32, format!("{n} / {next}")),
                            None => c.bar(1.0, "Complete").lit(true),
                        }
                    })
                    .collect();
                if !cards.is_empty() {
                    sections.push(Section {
                        heading: f.name(),
                        cards,
                    });
                }
            }
            let undiscovered = Family::ALL
                .iter()
                .filter(|&&f| !data::MATERIALS.iter().any(|m| m.family == f))
                .map(|f| Card::new(format!("{} materials", f.name()), "?", f.theme()).locked())
                .collect();
            sections.push(Section {
                heading: "Undiscovered",
                cards: undiscovered,
            });
            PageView {
                tile,
                chips: vec![("Tiers", COLLECTION_TIERS.len().to_string()), level_chip],
                sections,
            }
        }
        Tile::Recipes | Tile::Crafting => {
            let recipes: Vec<Card> = data::ITEMS
                .iter()
                .map(|i| {
                    let cost = i
                        .recipe
                        .iter()
                        .map(|(k, n)| {
                            let name = data::material(k).map_or(*k, |m| m.name);
                            format!("{n} {name} ({})", p.inventory.count(k))
                        })
                        .collect::<Vec<_>>()
                        .join(", ");
                    let ready = p.inventory.has_all(i.recipe);
                    Card::new(
                        i.name,
                        if ready { "Ready" } else { layer_name(i.layer) },
                        cost,
                    )
                    .lit(ready)
                })
                .collect();
            if tile == Tile::Recipes {
                let unknown = [
                    ("Iron Pickaxe", "Reach Iron collection Tier I."),
                    ("Honey Sickle", "Reach Honey collection Tier I."),
                    ("Pearl Rod", "Reach Pearl collection Tier I."),
                    ("Mossweave Vest", "Reach Wool collection Tier II."),
                ]
                .iter()
                .map(|(n, t)| Card::new(*n, "Unknown", *t).locked())
                .collect();
                PageView {
                    tile,
                    chips: vec![("Known", data::ITEMS.len().to_string())],
                    sections: vec![
                        Section {
                            heading: "Known recipes",
                            cards: recipes,
                        },
                        Section {
                            heading: "Still to find",
                            cards: unknown,
                        },
                    ],
                }
            } else {
                let reforges = data::PREFIXES
                    .iter()
                    .map(|px| Card::new(px.name, "Prefix", px_text(px.key)))
                    .collect();
                let stations = vec![
                    Card::new(
                        "Workbench",
                        "Open",
                        "Crafts tools, armour and charms from your pack.",
                    )
                    .lit(true),
                    Card::new(
                        "Smithy",
                        "Building",
                        "Opens Tier II reforges. Costs Iron bars and Gem Dust.",
                    )
                    .locked(),
                    Card::new(
                        "Kiln",
                        "Building",
                        "Fires Clay in batches. Costs Clay and Sap.",
                    )
                    .locked(),
                ];
                PageView {
                    tile,
                    chips: vec![("Gem Dust", p.inventory.count("gem_dust").to_string())],
                    sections: vec![
                        Section {
                            heading: "Stations",
                            cards: stations,
                        },
                        Section {
                            heading: "Craft",
                            cards: recipes,
                        },
                        Section {
                            heading: "Reforge prefixes",
                            cards: reforges,
                        },
                    ],
                }
            }
        }
        Tile::Level => {
            let head = Card::new(
                format!("Hearth Level {}", h.level),
                format!("{} XP", h.xp),
                "Every system in Orvale feeds this one level.",
            )
            .bar(
                h.into as f32 / HEARTH_XP_PER_LEVEL as f32,
                format!(
                    "{} / {HEARTH_XP_PER_LEVEL} to Level {}",
                    h.into,
                    h.level + 1
                ),
            )
            .lit(true);
            let sources = hearth_sources(p)
                .iter()
                .map(|(n, how, xp)| Card::new(*n, format!("{xp} XP"), *how))
                .collect();
            let rewards = [
                (2, "Pack +3 slots", "More room for the road."),
                (3, "Smithy plans", "The village can raise the Smithy."),
                (5, "Third talisman slot", "Wear one more charm."),
                (
                    8,
                    "Waystones of the second ring",
                    "Travel past the clearing.",
                ),
                (
                    12,
                    "Companion leash",
                    "A second companion can wait at home.",
                ),
            ]
            .iter()
            .map(|&(lvl, name, text)| {
                let c = Card::new(name, format!("Lv {lvl}"), text);
                if h.level >= lvl {
                    c.lit(true)
                } else {
                    c.locked()
                }
            })
            .collect();
            PageView {
                tile,
                chips: vec![level_chip, ("Total XP", h.xp.to_string())],
                sections: vec![
                    Section {
                        heading: "Progress",
                        cards: vec![head],
                    },
                    Section {
                        heading: "Sources",
                        cards: sources,
                    },
                    Section {
                        heading: "Milestones",
                        cards: rewards,
                    },
                ],
            }
        }
        Tile::Quests => {
            let q = quests(p);
            let (open, later): (Vec<Card>, Vec<Card>) = q.into_iter().partition(|c| !c.locked);
            PageView {
                tile,
                chips: vec![("Open", open.len().to_string()), level_chip],
                sections: vec![
                    Section {
                        heading: "Open",
                        cards: open,
                    },
                    Section {
                        heading: "Later",
                        cards: later,
                    },
                ],
            }
        }
        Tile::Calendar => {
            let seasons = [
                (
                    "Spring",
                    "Bloom regrows faster. Ends with the Blossom Fair.",
                ),
                (
                    "Summer",
                    "Long days, calm seas. Ends with the Tide Regatta.",
                ),
                (
                    "Autumn",
                    "The village season. Ends with the Harvest Festival.",
                ),
                ("Winter", "Frost on the ridges. Ends with Lantern Night."),
            ]
            .iter()
            .map(|&(n, t)| {
                Card::new(n, if n == "Autumn" { "Now" } else { "" }, t).lit(n == "Autumn")
            })
            .collect();
            let events = vec![
                Card::new(
                    "Harvest Festival",
                    "Season end",
                    "Stats settle to their floor; earn Heirloom Seeds.",
                )
                .bar(0.0, "Day 1 of 28"),
                Card::new(
                    "Market Day",
                    "Weekly",
                    "Traders visit the square with rare materials.",
                ),
                Card::new(
                    "Lantern Night",
                    "Winter",
                    "The moths come out. Shade doubles while lanterns burn.",
                )
                .locked(),
            ];
            PageView {
                tile,
                chips: vec![("Season", "Autumn".into()), ("Time", "Dusk".into())],
                sections: vec![
                    Section {
                        heading: "Seasons",
                        cards: seasons,
                    },
                    Section {
                        heading: "Events",
                        cards: events,
                    },
                ],
            }
        }
        Tile::Storage => {
            let total = p.inventory.slots().len();
            let used = total - p.inventory.free_slots();
            let store = vec![
                Card::new(
                    "Pack",
                    format!("{used} / {total}"),
                    "Carried with you. Grows with Hearth Level.",
                )
                .bar(
                    used as f32 / total.max(1) as f32,
                    format!("{used} of {total} slots"),
                ),
                Card::new(
                    "Barn",
                    "Building",
                    "Village storage. Costs Oak Logs and Wool.",
                )
                .locked(),
            ];
            let satchels = Family::ALL
                .iter()
                .map(|f| {
                    Card::new(
                        format!("{} Satchel", f.name()),
                        "Tier II",
                        format!("Holds {} materials.", f.name()),
                    )
                    .locked()
                })
                .collect();
            PageView {
                tile,
                chips: vec![("Free slots", p.inventory.free_slots().to_string())],
                sections: vec![
                    Section {
                        heading: "Storage",
                        cards: store,
                    },
                    Section {
                        heading: "Satchels",
                        cards: satchels,
                    },
                ],
            }
        }
        Tile::Pets => {
            let pets = [
                ("Ember Fox", "Oak", "Chop presses give a little more XP."),
                ("Burrow Hedgehog", "Iron", "Mining shows nearby veins."),
                ("Meadow Bee", "Honey", "Patches regrow a little faster."),
                ("River Otter", "Pearl", "Bites come a little sooner."),
                ("Dusk Moth", "Elements", "Shade lasts longer at night."),
                ("Hearth Cat", "Wool", "Chill drains faster near a hearth."),
            ]
            .iter()
            .map(|&(n, f, t)| Card::new(n, f, format!("{t} Befriend one in the wild.")).locked())
            .collect();
            PageView {
                tile,
                chips: vec![
                    ("Befriended", "0".into()),
                    ("Walking with you", "None".into()),
                ],
                sections: vec![Section {
                    heading: "Critters of the valley",
                    cards: pets,
                }],
            }
        }
        Tile::Talismans => {
            let worn: Vec<&str> = p.equipment.iter().map(|g| g.item).collect();
            let charms = [
                (
                    "seedling_charm",
                    "Seedling Charm",
                    "Every 10th chop plants a sapling.",
                ),
                (
                    "gem_locket",
                    "Gem Locket",
                    "5% of Perfect presses drop a Gem Shard.",
                ),
                ("pearl_ring", "Pearl Ring", "A catch refills the Cast band."),
                (
                    "moth_lantern",
                    "Moth Lantern",
                    "At night, doubles Shade while it burns.",
                ),
            ]
            .iter()
            .map(|&(k, n, t)| {
                let known = data::item(k).is_some();
                let on = worn.contains(&k);
                let c = Card::new(
                    n,
                    if on {
                        "Worn"
                    } else if known {
                        "Known"
                    } else {
                        "Unknown"
                    },
                    t,
                );
                if known {
                    c.lit(on)
                } else {
                    c.locked()
                }
            })
            .collect();
            PageView {
                tile,
                chips: vec![
                    ("Slots", "2".into()),
                    ("Next slot", "Hearth Level 5".into()),
                ],
                sections: vec![Section {
                    heading: "Talismans",
                    cards: charms,
                }],
            }
        }
        Tile::Warps => {
            let stones = vec![
                Card::new(
                    "Village Square",
                    "Awake",
                    "The plaza at the heart of the village.",
                )
                .lit(true),
                Card::new(
                    "Clearing's Edge",
                    "Ring 1",
                    "60 to 150 blocks out. Oak, honey and shallow ore.",
                )
                .locked(),
                Card::new("Old Oak Hollow", "Ring 2", "Opens at Grain 20 or Depth 10.").locked(),
                Card::new("Gem Ridge", "Ring 3", "Opens at Strata 15 and Ember 25.").locked(),
            ];
            let landmarks = (1..=7)
                .map(|i| {
                    Card::new(
                        format!("Landmark {}", roman(i)),
                        "Ring 4",
                        "Undiscovered. Each holds one guardian.",
                    )
                    .locked()
                })
                .collect();
            PageView {
                tile,
                chips: vec![("Awake", "1".into()), ("Landmarks", "0 / 7".into())],
                sections: vec![
                    Section {
                        heading: "Waystones",
                        cards: stones,
                    },
                    Section {
                        heading: "Landmarks",
                        cards: landmarks,
                    },
                ],
            }
        }
        Tile::Prestige => {
            let seeds = heirloom_seeds(p);
            let perks = [
                (
                    "Deep Roots",
                    3,
                    "Start each season with every stat at level 12.",
                ),
                ("Second Prefix", 5, "Reforged gear keeps two prefixes."),
                ("Early Roads", 4, "Ring tiers open five levels sooner."),
                ("Long Lull", 2, "Rest stores two more hours."),
            ]
            .iter()
            .map(|&(n, cost, t)| {
                let c = Card::new(n, format!("{cost} seeds"), t);
                if seeds >= cost {
                    c.lit(true)
                } else {
                    c.locked()
                }
            })
            .collect();
            PageView {
                tile,
                chips: vec![
                    ("Heirloom Seeds", seeds.to_string()),
                    ("Seasons done", "0".into()),
                ],
                sections: vec![
                    Section {
                        heading: "This season",
                        cards: vec![Card::new(
                            "Seeds at the harvest",
                            seeds.to_string(),
                            "One seed for every 10 levels above 20, summed over every stat.",
                        )],
                    },
                    Section {
                        heading: "Perks",
                        cards: perks,
                    },
                ],
            }
        }
    }
}

fn layer_name(l: Layer) -> &'static str {
    match l {
        Layer::Tool(_) => "Tool",
        Layer::Armour(_) => "Armour",
        Layer::Accessory => "Talisman",
    }
}

fn px_text(key: &str) -> &'static str {
    match key {
        "swift" => "+15% action speed at Tier I.",
        "keen" => "+4% Perfect chance at Tier I.",
        _ => "",
    }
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
    let _ = p.inventory.add_material("oak_log", 64);
    let _ = p.inventory.add_material("sap", 12);
    let _ = p.inventory.add_material("gem_dust", 3);
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tile_has_a_page_a_unique_key_and_a_square_icon() {
        for t in Tile::ALL {
            assert_eq!(Tile::from_key(t.key()), Some(t));
            let icon = t.icon();
            assert!(
                icon.iter().all(|row| row.chars().count() == 12),
                "{t:?} icon"
            );
            let view = page(t, &sample_profile());
            assert!(
                !view.sections.is_empty() && view.sections.iter().all(|s| !s.cards.is_empty()),
                "{t:?}"
            );
            assert!(!badge(t, &Profile::new()).is_empty());
        }
    }

    #[test]
    fn groups_hold_every_tile_but_the_profile_once() {
        let mut seen: Vec<Tile> = GROUPS
            .iter()
            .flat_map(|r| r.iter())
            .flat_map(|g| g.tiles.iter().copied())
            .collect();
        seen.push(Tile::Profile);
        seen.sort_by_key(|t| t.key());
        seen.dedup();
        assert_eq!(seen.len(), Tile::ALL.len());
    }

    #[test]
    fn hearth_level_grows_with_stats_and_collections() {
        assert_eq!(hearth_level(&Profile::new()).level, 0);
        let s = hearth_level(&sample_profile());
        assert!(s.level >= 1, "{s:?}");
        assert_eq!(collection_tier(0), (0, Some(10)));
        assert_eq!(collection_tier(64), (2, Some(200)));
    }
}
