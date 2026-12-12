//! Enchantments: named, levelled bonuses written onto a piece of gear at the enchanting table, and merged at the anvil.
//!
//! Design: `docs/game/ENCHANTING.md`. The short version:
//!
//! - Each enchant fits some gear (`Fit`), has a table cap (`max`) and a peak one level higher that only the anvil reaches.
//! - Most enchants add stats per level, through the same stat lines as gear and reforges (`stats::Source::Enchant`).
//!   Two of the new stats cut damage taken: Ward (all damage) and Fall Guard (falls), read by `health`.
//! - Three kinds. Normal enchants stack freely. A gear piece holds one **Gilded** enchant (Enchanting 35+) and one
//!   **Pact** enchant (a big bonus with a price). Enchants in the same `group` replace each other.
//! - The Enchanting skill trains here: every enchant gives XP, scaled by Enchanting Wisdom. The skill level gates the
//!   levels the table offers and gives a **surge** chance (1% per level) to land one level higher than paid for.
//!
//! Pure logic and data, no graphics: the table and anvil modals call `table_rows`, `cost`, `apply` and `combine`.
//! Numbers are placeholders for the balance pass.

use super::action::Action;
use super::inventory::{InvError, Inventory};
use super::item::{Armour, Cost, Gear, Layer, Trinket};
use super::profile::Profile;
use super::rarity::Rarity;
use crate::stats::Stat;
use std::sync::atomic::{AtomicBool, Ordering};
use terrane_core::registry::Tool;

/// One enchant on a piece of gear: which one and its level (1 up to the enchant's peak).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Enchantment {
    pub key: &'static str,
    pub level: u8,
}

/// The gear an enchant can go on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fit {
    Sword,
    Pickaxe,
    Axe,
    Shovel,
    Hoe,
    /// Every tool that is not a sword: the press tools and the break tools.
    AnyTool,
    Helmet,
    Chestplate,
    Leggings,
    Boots,
    AnyArmour,
    Gloves,
    /// Any of the four worn trinkets (Necklace, Cloak, Belt, Gloves). Talismans are never enchanted.
    Trinket,
}

impl Fit {
    /// Whether gear of `layer` is this fit.
    pub fn takes(self, layer: Layer) -> bool {
        match (self, layer) {
            (Fit::Sword, Layer::Tool(Action::Fight)) => true,
            (Fit::Pickaxe, Layer::Break(Tool::Pick)) => true,
            (Fit::Axe, Layer::Break(Tool::Axe)) => true,
            (Fit::Shovel, Layer::Break(Tool::Shovel)) => true,
            (Fit::Hoe, Layer::Break(Tool::Hoe)) => true,
            (Fit::AnyTool, Layer::Tool(action)) => action != Action::Fight,
            (Fit::AnyTool, Layer::Break(class)) => class != Tool::Hand,
            (Fit::Helmet, Layer::Armour(Armour::Helmet)) => true,
            (Fit::Chestplate, Layer::Armour(Armour::Chestplate)) => true,
            (Fit::Leggings, Layer::Armour(Armour::Leggings)) => true,
            (Fit::Boots, Layer::Armour(Armour::Boots)) => true,
            (Fit::AnyArmour, Layer::Armour(_)) => true,
            (Fit::Gloves, Layer::Accessory(Trinket::Gloves)) => true,
            (Fit::Trinket, Layer::Accessory(_)) => true,
            _ => false,
        }
    }

    /// The fit in plain words, for the design doc and the table's "goes on" line.
    pub fn name(self) -> &'static str {
        match self {
            Fit::Sword => "Swords",
            Fit::Pickaxe => "Pickaxes",
            Fit::Axe => "Axes",
            Fit::Shovel => "Shovels",
            Fit::Hoe => "Hoes",
            Fit::AnyTool => "Tools",
            Fit::Helmet => "Helmets",
            Fit::Chestplate => "Chestplates",
            Fit::Leggings => "Leggings",
            Fit::Boots => "Boots",
            Fit::AnyArmour => "Armour",
            Fit::Gloves => "Gloves",
            Fit::Trinket => "Trinkets",
        }
    }
}

/// Normal enchants stack freely. A piece holds at most one Gilded and one Pact enchant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Normal,
    /// A strong enchant with a stat that goes down. Red in the tooltip.
    Pact,
    /// The top enchant of a piece, from Enchanting 35. Gold in the tooltip.
    Gilded,
}

/// What an enchant does per level.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Effect {
    /// Stat amounts per level, added as `Source::Enchant` parts. A negative amount is the Pact's price.
    Stats(&'static [(Stat, f32)]),
    /// Wisdom of the tool's own skill per level (a pickaxe gives Mining Wisdom, a rod Fishing Wisdom).
    Insight(f32),
    /// Health per level for every enchant level on the armour you wear (this piece included). Read from the whole
    /// profile, so it shows in the totals and the breakdown, not on the piece's own stat lines.
    Chorus(f32),
}

/// One enchant, as data.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnchantDef {
    pub key: &'static str,
    pub name: &'static str,
    pub fits: &'static [Fit],
    /// The highest level the table writes. The anvil can merge two of these into one more (`peak`).
    pub max: u8,
    pub kind: Kind,
    /// Enchants sharing a group replace each other on a piece.
    pub group: Option<&'static str>,
    pub effect: Effect,
    /// The Enchanting level that opens level I. Each level above needs `STEP` more (Gilded: `GILDED_STEP`).
    pub unlock: u32,
    /// Base Enchanting XP for level I.
    pub xp: u32,
    /// One line on what it is for, shown under the stat text on the table.
    pub blurb: &'static str,
}

/// Enchanting levels between one enchant level and the next on the table.
pub const STEP: u32 = 4;
/// The same for Gilded enchants, which open late.
pub const GILDED_STEP: u32 = 3;
/// The Enchanting level at which Gilded enchants open (the skill's milestone).
pub const GILDED_AT: u32 = 35;
/// The most Ward any set of gear gives, in percent.
pub const WARD_CAP: f32 = 60.0;
/// The most Fall Guard any set of gear gives, in percent.
pub const FALL_GUARD_CAP: f32 = 80.0;

/// Every enchant, in table order: weapons, armour, tools, trinkets.
pub const ENCHANTS: &[EnchantDef] = &[
    // Weapons.
    EnchantDef {
        key: "orvale:keenedge",
        name: "Keenedge",
        fits: &[Fit::Sword],
        max: 5,
        kind: Kind::Normal,
        group: None,
        effect: Effect::Stats(&[(Stat::Strength, 4.0)]),
        unlock: 1,
        xp: 10,
        blurb: "A whetted edge that never dulls.",
    },
    EnchantDef {
        key: "orvale:bloodletter",
        name: "Bloodletter",
        fits: &[Fit::Sword],
        max: 5,
        kind: Kind::Normal,
        group: None,
        effect: Effect::Stats(&[(Stat::CritDamage, 8.0)]),
        unlock: 3,
        xp: 12,
        blurb: "Critical hits bite deeper.",
    },
    EnchantDef {
        key: "orvale:truesight",
        name: "Truesight",
        fits: &[Fit::Sword],
        max: 5,
        kind: Kind::Normal,
        group: None,
        effect: Effect::Stats(&[(Stat::CritChance, 2.0)]),
        unlock: 6,
        xp: 14,
        blurb: "You see the gap in every guard.",
    },
    EnchantDef {
        key: "orvale:flurry",
        name: "Flurry",
        fits: &[Fit::Sword, Fit::Gloves],
        max: 4,
        kind: Kind::Normal,
        group: None,
        effect: Effect::Stats(&[(Stat::AttackSpeed, 3.0)]),
        unlock: 8,
        xp: 14,
        blurb: "Lighter in the hand, quicker to swing.",
    },
    EnchantDef {
        key: "orvale:siphon",
        name: "Siphon",
        fits: &[Fit::Sword],
        max: 3,
        kind: Kind::Normal,
        group: None,
        effect: Effect::Stats(&[(Stat::Regeneration, 0.5)]),
        unlock: 12,
        xp: 18,
        blurb: "The blade drinks, and you mend.",
    },
    EnchantDef {
        key: "orvale:bloodpact",
        name: "Bloodpact",
        fits: &[Fit::Sword],
        max: 3,
        kind: Kind::Pact,
        group: None,
        effect: Effect::Stats(&[(Stat::Strength, 12.0), (Stat::Health, -15.0)]),
        unlock: 20,
        xp: 30,
        blurb: "Strength paid for in your own blood.",
    },
    EnchantDef {
        key: "orvale:kingsbane",
        name: "Kingsbane",
        fits: &[Fit::Sword],
        max: 5,
        kind: Kind::Gilded,
        group: None,
        effect: Effect::Stats(&[(Stat::Strength, 3.0), (Stat::CritDamage, 6.0)]),
        unlock: GILDED_AT,
        xp: 60,
        blurb: "Forged for the fall of crowned things.",
    },
    // Armour.
    EnchantDef {
        key: "orvale:bulwark",
        name: "Bulwark",
        fits: &[Fit::AnyArmour],
        max: 5,
        kind: Kind::Normal,
        group: Some("guard"),
        effect: Effect::Stats(&[(Stat::Defense, 3.0)]),
        unlock: 1,
        xp: 10,
        blurb: "Thicker plate. Replaces Sanctum.",
    },
    EnchantDef {
        key: "orvale:sanctum",
        name: "Sanctum",
        fits: &[Fit::AnyArmour],
        max: 5,
        kind: Kind::Normal,
        group: Some("guard"),
        effect: Effect::Stats(&[(Stat::Ward, 1.0)]),
        unlock: 10,
        xp: 18,
        blurb: "A ward that turns part of every blow. Replaces Bulwark.",
    },
    EnchantDef {
        key: "orvale:vigor",
        name: "Vigor",
        fits: &[Fit::AnyArmour],
        max: 5,
        kind: Kind::Normal,
        group: None,
        effect: Effect::Stats(&[(Stat::Health, 4.0)]),
        unlock: 2,
        xp: 10,
        blurb: "A stronger heart under the plate.",
    },
    EnchantDef {
        key: "orvale:rekindle",
        name: "Rekindle",
        fits: &[Fit::AnyArmour],
        max: 5,
        kind: Kind::Normal,
        group: None,
        effect: Effect::Stats(&[(Stat::Regeneration, 0.2)]),
        unlock: 14,
        xp: 18,
        blurb: "Embers in the lining keep you mending.",
    },
    EnchantDef {
        key: "orvale:lorekeeper",
        name: "Lorekeeper",
        fits: &[Fit::Helmet],
        max: 5,
        kind: Kind::Normal,
        group: None,
        effect: Effect::Stats(&[(Stat::Intelligence, 6.0)]),
        unlock: 5,
        xp: 12,
        blurb: "Runes stitched along the brow.",
    },
    EnchantDef {
        key: "orvale:deepbreath",
        name: "Deepbreath",
        fits: &[Fit::Helmet],
        max: 3,
        kind: Kind::Normal,
        group: None,
        effect: Effect::Stats(&[(Stat::Respiration, 15.0)]),
        unlock: 4,
        xp: 12,
        blurb: "Hold your breath far longer under water.",
    },
    EnchantDef {
        key: "orvale:heartwood",
        name: "Heartwood",
        fits: &[Fit::Chestplate],
        max: 3,
        kind: Kind::Normal,
        group: None,
        effect: Effect::Stats(&[(Stat::Health, 10.0)]),
        unlock: 16,
        xp: 20,
        blurb: "Old oak heart set behind the breastplate.",
    },
    EnchantDef {
        key: "orvale:stride",
        name: "Stride",
        fits: &[Fit::Leggings],
        max: 5,
        kind: Kind::Normal,
        group: None,
        effect: Effect::Stats(&[(Stat::Speed, 3.0)]),
        unlock: 6,
        xp: 12,
        blurb: "Longer steps for the long road.",
    },
    EnchantDef {
        key: "orvale:cushion",
        name: "Cushion",
        fits: &[Fit::Boots],
        max: 4,
        kind: Kind::Normal,
        group: None,
        effect: Effect::Stats(&[(Stat::FallGuard, 12.0)]),
        unlock: 3,
        xp: 12,
        blurb: "Land soft. Cuts fall damage.",
    },
    EnchantDef {
        key: "orvale:stonebound",
        name: "Stonebound",
        fits: &[Fit::AnyArmour],
        max: 3,
        kind: Kind::Pact,
        group: None,
        effect: Effect::Stats(&[(Stat::Defense, 8.0), (Stat::Speed, -4.0)]),
        unlock: 20,
        xp: 30,
        blurb: "Heavy as a cairn, and as hard to move.",
    },
    EnchantDef {
        key: "orvale:chorus",
        name: "Chorus",
        fits: &[Fit::AnyArmour],
        max: 5,
        kind: Kind::Gilded,
        group: None,
        effect: Effect::Chorus(0.1),
        unlock: GILDED_AT,
        xp: 60,
        blurb: "Every enchant you wear sings together.",
    },
    // Tools.
    EnchantDef {
        key: "orvale:swiftdelve",
        name: "Swiftdelve",
        fits: &[Fit::Pickaxe, Fit::Shovel],
        max: 5,
        kind: Kind::Normal,
        group: None,
        effect: Effect::Stats(&[(Stat::MiningSpeed, 12.0)]),
        unlock: 1,
        xp: 10,
        blurb: "Stone gives way faster.",
    },
    EnchantDef {
        key: "orvale:prospector",
        name: "Prospector",
        fits: &[Fit::Pickaxe],
        max: 3,
        kind: Kind::Normal,
        group: None,
        effect: Effect::Stats(&[(Stat::MiningFortune, 15.0)]),
        unlock: 8,
        xp: 16,
        blurb: "More ore from every vein.",
    },
    EnchantDef {
        key: "orvale:timbercut",
        name: "Timbercut",
        fits: &[Fit::Axe],
        max: 5,
        kind: Kind::Normal,
        group: None,
        effect: Effect::Stats(&[(Stat::ChopPower, 12.0)]),
        unlock: 1,
        xp: 10,
        blurb: "Trunks fall in fewer strokes.",
    },
    EnchantDef {
        key: "orvale:grovekeeper",
        name: "Grovekeeper",
        fits: &[Fit::Axe],
        max: 3,
        kind: Kind::Normal,
        group: None,
        effect: Effect::Stats(&[(Stat::ForagingFortune, 15.0)]),
        unlock: 8,
        xp: 16,
        blurb: "The forest gives a little more.",
    },
    EnchantDef {
        key: "orvale:bountiful",
        name: "Bountiful",
        fits: &[Fit::Hoe],
        max: 5,
        kind: Kind::Normal,
        group: None,
        effect: Effect::Stats(&[(Stat::FarmingFortune, 12.0)]),
        unlock: 1,
        xp: 10,
        blurb: "Fuller sheaves at harvest.",
    },
    EnchantDef {
        key: "orvale:finesse",
        name: "Finesse",
        fits: &[Fit::AnyTool],
        max: 5,
        kind: Kind::Normal,
        group: None,
        effect: Effect::Stats(&[(Stat::PerfectChance, 1.0)]),
        unlock: 5,
        xp: 12,
        blurb: "Steadier hands: more Perfect presses.",
    },
    EnchantDef {
        key: "orvale:insight",
        name: "Insight",
        fits: &[Fit::AnyTool],
        max: 4,
        kind: Kind::Normal,
        group: None,
        effect: Effect::Insight(3.0),
        unlock: 10,
        xp: 16,
        blurb: "Learn more from the work in hand.",
    },
    EnchantDef {
        key: "orvale:longarm",
        name: "Longarm",
        fits: &[Fit::AnyTool, Fit::Sword],
        max: 2,
        kind: Kind::Normal,
        group: None,
        effect: Effect::Stats(&[(Stat::Reach, 0.25)]),
        unlock: 15,
        xp: 20,
        blurb: "Reach a little further.",
    },
    EnchantDef {
        key: "orvale:lodestar",
        name: "Lodestar",
        fits: &[Fit::AnyTool],
        max: 5,
        kind: Kind::Gilded,
        group: None,
        effect: Effect::Stats(&[(Stat::MagicFind, 4.0), (Stat::PerfectYield, 2.0)]),
        unlock: GILDED_AT,
        xp: 60,
        blurb: "A star in the handle points to rare things.",
    },
    // Trinkets.
    EnchantDef {
        key: "orvale:goldthread",
        name: "Goldthread",
        fits: &[Fit::Trinket],
        max: 3,
        kind: Kind::Normal,
        group: None,
        effect: Effect::Stats(&[(Stat::MagicFind, 2.0)]),
        unlock: 6,
        xp: 14,
        blurb: "Luck woven into the seam.",
    },
];

/// The enchant with this key (with or without `orvale:`), or None.
pub fn def(key: &str) -> Option<&'static EnchantDef> {
    let bare = key.strip_prefix("orvale:").unwrap_or(key);
    ENCHANTS
        .iter()
        .find(|e| e.key.strip_prefix("orvale:") == Some(bare))
}

impl EnchantDef {
    /// Whether it can go on gear of `layer`.
    pub fn fits_layer(&self, layer: Layer) -> bool {
        self.fits.iter().any(|f| f.takes(layer))
    }

    /// The highest level at all: one above the table cap for Normal enchants (anvil only). Pact and Gilded stop at
    /// the table cap.
    pub fn peak(&self) -> u8 {
        match self.kind {
            Kind::Normal => self.max + 1,
            Kind::Pact | Kind::Gilded => self.max,
        }
    }

    /// The Enchanting level the table needs to write `level`.
    pub fn level_needs(&self, level: u8) -> u32 {
        let step = if self.kind == Kind::Gilded {
            GILDED_STEP
        } else {
            STEP
        };
        self.unlock + u32::from(level.saturating_sub(1)) * step
    }

    /// The highest level the table offers at an Enchanting level: 0 when level I is still locked.
    pub fn table_max(&self, skill_level: u32) -> u8 {
        (1..=self.max)
            .rev()
            .find(|&l| self.level_needs(l) <= skill_level)
            .unwrap_or(0)
    }

    /// The stat amounts at `level` on gear of `layer`. Chorus gives none here (it is read from the whole profile).
    pub fn stats_at(&self, level: u8, layer: Layer) -> Vec<(Stat, f32)> {
        let n = f32::from(level);
        match self.effect {
            Effect::Stats(rows) => rows.iter().map(|&(s, v)| (s, v * n)).collect(),
            Effect::Insight(per) => insight_stat(layer)
                .map(|s| vec![(s, per * n)])
                .unwrap_or_default(),
            Effect::Chorus(_) => Vec::new(),
        }
    }

    /// What `level` does, as tagged text for the tooltip and the table: `&7Grants &c+20 Strength&7.`
    pub fn text(&self, level: u8, layer: Layer) -> String {
        match self.effect {
            Effect::Chorus(per) => format!(
                "&7Grants &c+{} Health &7for every enchant level on your worn armour.",
                trim(per * f32::from(level))
            ),
            _ => {
                let parts: Vec<String> = self
                    .stats_at(level, layer)
                    .into_iter()
                    .map(|(s, v)| {
                        let code = if v < 0.0 {
                            "&4".to_string()
                        } else {
                            format!("&{}", crate::stats::chat(s).code())
                        };
                        format!("{code}{} {}", crate::stats::amount_text(s, v), s.name())
                    })
                    .collect();
                format!("&7Grants {}&7.", parts.join("&7, "))
            }
        }
    }
}

/// A number with no trailing ".0".
fn trim(v: f32) -> String {
    if (v - v.round()).abs() < 1e-4 {
        format!("{v:.0}")
    } else {
        format!("{v:.1}")
    }
}

/// The Wisdom stat of a tool's own skill.
fn insight_stat(layer: Layer) -> Option<Stat> {
    Some(match layer {
        Layer::Tool(Action::Chop) | Layer::Tool(Action::Forage) | Layer::Break(Tool::Axe) => {
            Stat::WisdomForaging
        }
        Layer::Tool(Action::Mine) | Layer::Break(Tool::Pick) | Layer::Break(Tool::Shovel) => {
            Stat::WisdomMining
        }
        Layer::Tool(Action::Fish) => Stat::WisdomFishing,
        Layer::Tool(Action::Fight) => Stat::WisdomCombat,
        Layer::Tool(Action::Craft) | Layer::Break(Tool::Hoe) => Stat::WisdomFarming,
        _ => return None,
    })
}

/// A level as a Roman numeral (any level: `/enchant` can go to 255, CCLV).
pub fn roman(level: u8) -> String {
    const R: [(u8, &str); 9] = [
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut n = level;
    let mut out = String::new();
    for (v, s) in R {
        while n >= v {
            out.push_str(s);
            n -= v;
        }
    }
    out
}

/// Whether tooltips write levels as Roman numerals (the default) or plain numbers. Set from the settings
/// (`Settings::roman_numerals`) when they load and while the options page is open.
static ROMAN: AtomicBool = AtomicBool::new(true);

/// Sets the numeral style the tooltips use.
pub fn set_roman(on: bool) {
    ROMAN.store(on, Ordering::Relaxed);
}

/// Whether tooltips use Roman numerals.
pub fn roman_numerals() -> bool {
    ROMAN.load(Ordering::Relaxed)
}

/// A level as the tooltips write it: `V`, or `5` with Roman numerals off.
pub fn numeral(level: u8) -> String {
    if roman_numerals() {
        roman(level)
    } else {
        level.to_string()
    }
}

/// The rarity colour of a level badge: how far the level is toward the highest it can go (its peak). A level past the
/// table cap (anvil work) is Mythic, the table cap is Legendary, then Epic from 75% of the peak, Rare from 50%,
/// Uncommon from 25%, Common below.
pub fn level_rarity(def: &EnchantDef, level: u8) -> Rarity {
    if level > def.max {
        return Rarity::Mythic;
    }
    if level >= def.max {
        return Rarity::Legendary;
    }
    let share = f32::from(level) / f32::from(def.peak());
    if share >= 0.75 {
        Rarity::Epic
    } else if share >= 0.5 {
        Rarity::Rare
    } else if share >= 0.25 {
        Rarity::Uncommon
    } else {
        Rarity::Common
    }
}

/// The colour of an enchant's name in the tooltip: blue for Normal, light purple for Gilded (bold), red for Pact.
pub fn name_rgb(kind: Kind) -> [u8; 3] {
    match kind {
        Kind::Normal => [110, 150, 255],
        Kind::Gilded => crate::chat_palette::Chat::LightPurple.rgb(),
        Kind::Pact => crate::chat_palette::Chat::Red.rgb(),
    }
}

/// The colour of a piece's enchant shimmer: light purple with a Gilded enchant, red with a Pact, blue otherwise.
/// None with no enchants. Particle bursts and any glint use it.
pub fn glint(gear: &Gear) -> Option<[u8; 3]> {
    let kinds: Vec<Kind> = gear
        .enchants
        .iter()
        .filter_map(|e| def(e.key))
        .map(|d| d.kind)
        .collect();
    if kinds.is_empty() {
        None
    } else if kinds.contains(&Kind::Gilded) {
        Some(name_rgb(Kind::Gilded))
    } else if kinds.contains(&Kind::Pact) {
        Some(name_rgb(Kind::Pact))
    } else {
        Some(name_rgb(Kind::Normal))
    }
}

// ------------------------------------------------------------------------------------------------------------------
// The Enchanting skill.

/// The Enchanting skill's progress: total XP, a whole number. Levels follow the button skills' curve
/// (`buttons::xp_for`), and every skill shows at least Lv 1.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Enchanting {
    pub xp: u64,
}

impl Enchanting {
    /// The shown level (1 to `hub::skills::LEVEL_CAP`).
    pub fn level(&self) -> u32 {
        crate::buttons::shown_level(crate::buttons::level_for(self.xp))
            .min(crate::hub::skills::LEVEL_CAP)
    }

    /// The shown level, XP into it, and XP the next level needs (the button skills' rule).
    pub fn progress(&self) -> (u32, u64, u64) {
        let raw = crate::buttons::level_for(self.xp);
        let shown = crate::buttons::shown_level(raw);
        let lo = if raw == 0 {
            0
        } else {
            crate::buttons::xp_for(shown)
        };
        (shown, self.xp - lo, crate::buttons::xp_for(shown + 1) - lo)
    }

    /// Adds XP. Returns true when the level went up.
    pub fn gain(&mut self, xp: u64) -> bool {
        let before = self.level();
        self.xp = self.xp.saturating_add(xp);
        self.level() > before
    }
}

/// Enchanting XP for writing `level` of `def`: base XP x level x (1 + level / 4), so high levels pay more than their
/// count. Before Wisdom.
pub fn base_xp(def: &EnchantDef, level: u8) -> u64 {
    let l = f64::from(level);
    (f64::from(def.xp) * l * (1.0 + l / 4.0)).round() as u64
}

/// XP after Enchanting Wisdom: each point is +1%.
pub fn xp_with_wisdom(base: u64, wisdom: f32) -> u64 {
    (base as f64 * (1.0 + f64::from(wisdom.max(0.0)) / 100.0)).round() as u64
}

/// The enchant levels that open at exactly Enchanting level `n`, for the skill page: "Keenedge II, Bulwark II", or
/// "Surge chance only" when none do.
pub fn opens_at(n: u32) -> String {
    let names: Vec<String> = ENCHANTS
        .iter()
        .flat_map(|d| {
            (1..=d.max)
                .filter(move |&l| d.level_needs(l) == n)
                .map(move |l| format!("{} {}", d.name, roman(l)))
        })
        .collect();
    if names.is_empty() {
        "Surge chance only".to_string()
    } else {
        names.join(", ")
    }
}

/// The surge chance at an Enchanting level, in percent: 1% per level (the skill's "+1% enchant chance").
pub fn surge_chance(skill_level: u32) -> u32 {
    skill_level.min(100)
}

// ------------------------------------------------------------------------------------------------------------------
// The table.

/// The cost of writing `level` of `def` at the table: Lapis for every level, Gem Dust from level IV, Diamonds for
/// Gilded, Redspark Dust for Pact.
pub fn cost(def: &EnchantDef, level: u8) -> Vec<Cost> {
    let l = u32::from(level);
    let mut out = vec![(
        "orvale:lapis_lazuli",
        if def.kind == Kind::Gilded {
            6 * l
        } else {
            3 * l
        },
    )];
    if l >= 4 {
        out.push(("orvale:gem_dust", l - 3));
    }
    match def.kind {
        Kind::Gilded => out.push(("orvale:diamond", l)),
        Kind::Pact => out.push(("orvale:redspark_dust", 2 * l)),
        Kind::Normal => {}
    }
    out
}

/// One row of the enchanting table for a piece of gear.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub def: &'static EnchantDef,
    /// The level on the piece now, 0 if none.
    pub current: u8,
    /// The highest level the table offers at this Enchanting level (0 = locked).
    pub offered: u8,
    /// Why the row cannot be used, if it cannot: "Needs Enchanting 12", "Already at its best".
    pub locked: Option<String>,
}

/// The table's rows for a piece: every enchant that fits it, in `ENCHANTS` order. Empty for gear nothing fits
/// (talismans) and for unknown items.
pub fn table_rows(gear: &Gear, skill_level: u32) -> Vec<Row> {
    let Some(item) = gear.def() else {
        return Vec::new();
    };
    ENCHANTS
        .iter()
        .filter(|d| d.fits_layer(item.layer))
        .map(|d| {
            let current = level_on(gear, d.key);
            let offered = d.table_max(skill_level);
            let locked = if offered == 0 {
                Some(format!("Needs Enchanting {}", d.unlock))
            } else if current >= offered {
                Some(if current >= d.max {
                    "Already at its best".to_string()
                } else {
                    format!("Next level needs Enchanting {}", d.level_needs(current + 1))
                })
            } else {
                None
            };
            Row {
                def: d,
                current,
                offered,
                locked,
            }
        })
        .collect()
}

/// The level of `key` on a piece, 0 if absent.
pub fn level_on(gear: &Gear, key: &str) -> u8 {
    gear.enchants
        .iter()
        .find(|e| e.key == key)
        .map_or(0, |e| e.level)
}

/// Why an enchant was refused. A refused enchant takes nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnchantError {
    UnknownItem,
    UnknownEnchant,
    /// The enchant does not go on this kind of gear.
    DoesNotFit,
    /// Level 0, or above the table cap.
    BadLevel,
    /// The Enchanting level is too low for this level.
    Locked {
        needs: u32,
    },
    /// The piece already has this level or higher.
    NotHigher,
    Cost(InvError),
}

/// What an enchant did, for the table's toast and sound.
#[derive(Clone, Debug, PartialEq)]
pub struct Applied {
    /// The level written: the level paid for, or one more on a surge.
    pub level: u8,
    pub surged: bool,
    pub xp: u64,
    /// Whether the Enchanting level went up.
    pub level_up: bool,
    /// Enchants this one replaced (same group, or the piece's other Gilded or Pact).
    pub replaced: Vec<&'static str>,
}

/// Checks an enchant without changing anything: the reason the table greys a level out, or Ok.
pub fn can_apply(
    gear: &Gear,
    bag: &Inventory,
    skill_level: u32,
    key: &str,
    level: u8,
) -> Result<&'static EnchantDef, EnchantError> {
    let item = gear.def().ok_or(EnchantError::UnknownItem)?;
    let d = def(key).ok_or(EnchantError::UnknownEnchant)?;
    if !d.fits_layer(item.layer) {
        return Err(EnchantError::DoesNotFit);
    }
    if level == 0 || level > d.max {
        return Err(EnchantError::BadLevel);
    }
    if d.level_needs(level) > skill_level {
        return Err(EnchantError::Locked {
            needs: d.level_needs(level),
        });
    }
    if level_on(gear, d.key) >= level {
        return Err(EnchantError::NotHigher);
    }
    if let Some(&(key, _)) = cost(d, level).iter().find(|&&(k, n)| bag.count(k) < n) {
        return Err(EnchantError::Cost(InvError::NotEnough(key)));
    }
    Ok(d)
}

/// Writes `level` of `key` onto `gear` at the table: takes the cost from `bag`, gives Enchanting XP (with `wisdom`,
/// the player's Enchanting Wisdom), and rolls the surge. `roll` is any number below 100 from the caller's seeded
/// `Rng` (`rng.below(100)`): below the surge chance, the enchant lands one level higher (never past the table cap).
pub fn apply(
    gear: &mut Gear,
    bag: &mut Inventory,
    skill: &mut Enchanting,
    wisdom: f32,
    key: &str,
    level: u8,
    roll: u32,
) -> Result<Applied, EnchantError> {
    let d = can_apply(gear, bag, skill.level(), key, level)?;
    bag.take_all(&cost(d, level)).map_err(EnchantError::Cost)?;
    let surged = roll < surge_chance(skill.level()) && level < d.max;
    let written = if surged { level + 1 } else { level };
    let replaced = write(gear, d, written);
    let xp = xp_with_wisdom(base_xp(d, level), wisdom);
    let level_up = skill.gain(xp);
    Ok(Applied {
        level: written,
        surged,
        xp,
        level_up,
        replaced,
    })
}

/// Puts `def` at `level` on the piece, removing what it replaces: same group, or the other Gilded or Pact. Returns
/// the keys removed.
fn write(gear: &mut Gear, d: &'static EnchantDef, level: u8) -> Vec<&'static str> {
    let mut replaced = Vec::new();
    gear.enchants.retain(|e| {
        if e.key == d.key {
            return false;
        }
        let Some(other) = def(e.key) else {
            return true;
        };
        let clash = (d.group.is_some() && other.group == d.group)
            || (d.kind != Kind::Normal && other.kind == d.kind);
        if clash {
            replaced.push(other.key);
        }
        !clash
    });
    gear.enchants.push(Enchantment { key: d.key, level });
    sort(gear);
    replaced
}

/// The `/enchant` cheat: puts `key` at any `level` on any piece, past the peak and off its fit, with no cost and no
/// clash rules (only the same enchant is replaced). Level 0 takes it off. Returns the enchant, or None for an
/// unknown key.
pub fn force(gear: &mut Gear, key: &str, level: u8) -> Option<&'static EnchantDef> {
    let d = def(key)?;
    gear.enchants.retain(|e| e.key != d.key);
    if level > 0 {
        gear.enchants.push(Enchantment { key: d.key, level });
        sort(gear);
    }
    Some(d)
}

/// Keeps a piece's enchants in table order, so tooltips and saves read the same every time.
pub fn sort(gear: &mut Gear) {
    gear.enchants.sort_by_key(|e| {
        ENCHANTS
            .iter()
            .position(|d| d.key == e.key)
            .unwrap_or(usize::MAX)
    });
}

// ------------------------------------------------------------------------------------------------------------------
// The anvil.

/// Why a merge was refused. A refused merge changes nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CombineError {
    /// The two pieces are not the same item.
    NotSameItem,
    /// The sacrifice has no enchant that would change the target.
    NothingToGain,
    /// None of the book's enchants goes on this kind of gear.
    DoesNotFit,
}

/// What a merge did, for the anvil's preview and toast.
#[derive(Clone, Debug, PartialEq)]
pub struct Combined {
    /// Every enchant that is new or higher on the target, at its new level.
    pub raised: Vec<Enchantment>,
    /// Enchants on the sacrifice that clashed with the target's, or (from a book) do not fit it, and were left off.
    pub skipped: Vec<&'static str>,
}

/// The anvil's merge, Minecraft style: the sacrifice's enchants go onto the target. Two equal levels make one level
/// more, up to the enchant's peak (one above the table cap for Normal enchants). A higher level replaces a lower one.
/// An enchant that clashes with one the target keeps (same group, or a second Gilded or Pact) is skipped.
pub fn combine(target: &mut Gear, sacrifice: &Gear) -> Result<Combined, CombineError> {
    let preview = combine_preview(target, sacrifice)?;
    for e in &preview.raised {
        if let Some(d) = def(e.key) {
            target.enchants.retain(|x| x.key != d.key);
            target.enchants.push(*e);
        }
    }
    sort(target);
    Ok(preview)
}

/// What `combine` would do, without changing anything.
pub fn combine_preview(target: &Gear, sacrifice: &Gear) -> Result<Combined, CombineError> {
    if target.item != sacrifice.item {
        return Err(CombineError::NotSameItem);
    }
    merge_preview(target, sacrifice, false)
}

/// What an enchanted book would do to a piece of gear at the anvil: `combine_preview` without the same-item rule,
/// and with the fit rule. An enchant that does not go on the piece, or clashes with one it keeps, is left off and
/// listed in `skipped`. Refused with `DoesNotFit` when the book carries nothing the piece takes.
pub fn book_preview(target: &Gear, book: &Gear) -> Result<Combined, CombineError> {
    merge_preview(target, book, true)
}

/// `book_preview`, done: the book's enchants go onto the target. The caller removes the book.
pub fn apply_book(target: &mut Gear, book: &Gear) -> Result<Combined, CombineError> {
    let preview = book_preview(target, book)?;
    for e in &preview.raised {
        target.enchants.retain(|x| x.key != e.key);
        target.enchants.push(*e);
    }
    sort(target);
    Ok(preview)
}

fn merge_preview(
    target: &Gear,
    sacrifice: &Gear,
    check_fit: bool,
) -> Result<Combined, CombineError> {
    let layer = target.def().map(|d| d.layer);
    let mut raised = Vec::new();
    let mut skipped = Vec::new();
    let mut unfit = 0;
    for e in &sacrifice.enchants {
        let Some(d) = def(e.key) else { continue };
        if check_fit && !layer.is_some_and(|l| d.fits_layer(l)) {
            skipped.push(d.key);
            unfit += 1;
            continue;
        }
        let have = level_on(target, d.key);
        let clash = target.enchants.iter().any(|t| {
            t.key != d.key
                && def(t.key).is_some_and(|o| {
                    (d.group.is_some() && o.group == d.group)
                        || (d.kind != Kind::Normal && o.kind == d.kind)
                })
        });
        if clash {
            skipped.push(d.key);
            continue;
        }
        let new = if have == e.level {
            (have + 1).min(d.peak())
        } else {
            have.max(e.level)
        };
        if new > have {
            raised.push(Enchantment {
                key: d.key,
                level: new,
            });
        }
    }
    if raised.is_empty() {
        return Err(if unfit > 0 && unfit == sacrifice.enchants.len() {
            CombineError::DoesNotFit
        } else {
            CombineError::NothingToGain
        });
    }
    Ok(Combined { raised, skipped })
}

/// The anvil's price for a merge: 2 Lapis per level raised, and a Diamond for each level that reaches a peak.
pub fn combine_cost(preview: &Combined) -> Vec<Cost> {
    let levels: u32 = preview.raised.iter().map(|e| u32::from(e.level)).sum();
    let peaks = preview
        .raised
        .iter()
        .filter(|e| def(e.key).is_some_and(|d| e.level > d.max))
        .count() as u32;
    let mut out = vec![("orvale:lapis_lazuli", 2 * levels)];
    if peaks > 0 {
        out.push(("orvale:diamond", peaks));
    }
    out
}

// ------------------------------------------------------------------------------------------------------------------
// Stats.

/// The stat lines a piece's enchants give, as (stat, value, label) with the label "Keenedge V".
pub fn piece_stats(gear: &Gear) -> Vec<(Stat, f32, String)> {
    let Some(item) = gear.def() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for e in &gear.enchants {
        let Some(d) = def(e.key) else { continue };
        for (stat, value) in d.stats_at(e.level, item.layer) {
            out.push((stat, value, format!("{} {}", d.name, numeral(e.level))));
        }
    }
    out
}

/// The parts read from the whole profile: Chorus on worn armour. (stat, value, label).
pub fn profile_stats(profile: &Profile) -> Vec<(Stat, f32, String)> {
    let armour: Vec<&Gear> = profile.equipment.armour.iter().flatten().collect();
    let levels: u32 = armour
        .iter()
        .flat_map(|g| g.enchants.iter())
        .map(|e| u32::from(e.level))
        .sum();
    let mut out = Vec::new();
    for piece in &armour {
        for e in &piece.enchants {
            if let Some(d) = def(e.key) {
                if let Effect::Chorus(per) = d.effect {
                    out.push((
                        Stat::Health,
                        per * f32::from(e.level) * levels as f32,
                        format!("{} {}", d.name, numeral(e.level)),
                    ));
                }
            }
        }
    }
    out
}

/// One enchant as the tooltip draws it: a name in caps, then a level badge in a rarity colour.
#[derive(Clone, Debug, PartialEq)]
pub struct Chip {
    /// The name in capitals: `KEENEDGE`.
    pub name: String,
    pub name_rgb: [u8; 3],
    /// Gilded names are bold.
    pub bold: bool,
    /// The level as written (`V` or `5`, by the numeral setting).
    pub level: String,
    /// The badge's colour: how close the level is to the enchant's peak (`level_rarity`).
    pub rarity: Rarity,
    /// What the level does, as tagged text: shown under the block while Shift is held.
    pub text: String,
    /// The same effect without the name in front (`&7Grants &c+20 Strength&7.`), for the Shift view's own rows.
    pub effect: String,
    pub kind: Kind,
    /// The level as a number and the highest level this enchant reaches (anvil work included), for the pips.
    pub level_n: u8,
    pub peak: u8,
}

/// The tooltip's enchant chips, in table order. Gilded first, then Pact, then the rest, so the rarest reads first.
pub fn chips(gear: &Gear) -> Vec<Chip> {
    let Some(item) = gear.def() else {
        return Vec::new();
    };
    let mut known: Vec<(&EnchantDef, u8)> = gear
        .enchants
        .iter()
        .filter_map(|e| def(e.key).map(|d| (d, e.level)))
        .collect();
    known.sort_by_key(|(d, _)| match d.kind {
        Kind::Gilded => 0,
        Kind::Pact => 1,
        Kind::Normal => 2,
    });
    known
        .into_iter()
        .map(|(d, l)| Chip {
            name: d.name.to_uppercase(),
            name_rgb: name_rgb(d.kind),
            bold: d.kind == Kind::Gilded,
            level: numeral(l),
            rarity: level_rarity(d, l),
            effect: d.text(l, item.layer),
            kind: d.kind,
            level_n: l,
            peak: d.peak(),
            text: format!(
                "&9{} {}&7: {}",
                d.name,
                numeral(l),
                d.text(l, item.layer).trim_start_matches("&7")
            ),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::rng::Rng;

    fn sword() -> Gear {
        let key = super::super::data::ITEMS
            .iter()
            .find(|d| d.layer == Layer::Tool(Action::Fight))
            .expect("a sword exists")
            .key;
        Gear::new(key)
    }

    fn rich_bag() -> Inventory {
        let mut bag = Inventory::new(8);
        for (key, n) in [
            ("orvale:lapis_lazuli", 99),
            ("orvale:gem_dust", 99),
            ("orvale:diamond", 99),
            ("orvale:redspark_dust", 99),
        ] {
            bag.add_material(key, n).unwrap();
        }
        bag
    }

    #[test]
    fn keys_are_unique_namespaced_and_clear_of_prefixes() {
        for (i, a) in ENCHANTS.iter().enumerate() {
            assert!(a.key.starts_with("orvale:"), "{}", a.key);
            assert!(
                super::super::data::prefix(a.key).is_none(),
                "{} is a prefix key",
                a.key
            );
            assert!(
                super::super::data::item(a.key).is_none(),
                "{} is an item key",
                a.key
            );
            for b in &ENCHANTS[i + 1..] {
                assert_ne!(a.key, b.key);
                assert_ne!(a.name, b.name);
            }
        }
    }

    #[test]
    fn every_enchant_fits_something_and_opens_by_level_fifty() {
        for d in ENCHANTS {
            assert!(!d.fits.is_empty(), "{}", d.key);
            assert!(
                super::super::data::ITEMS
                    .iter()
                    .any(|item| d.fits_layer(item.layer)),
                "{} fits no item in the game",
                d.key
            );
            assert!(d.max >= 1 && d.peak() <= 10, "{}", d.key);
            assert!(
                d.level_needs(d.max) <= crate::hub::skills::LEVEL_CAP,
                "{} max level needs Enchanting {}",
                d.key,
                d.level_needs(d.max)
            );
            if d.kind == Kind::Gilded {
                assert!(d.unlock >= GILDED_AT, "{}", d.key);
            }
        }
    }

    #[test]
    fn every_cost_material_drops_in_play() {
        for d in ENCHANTS {
            for level in 1..=d.max {
                for (key, n) in cost(d, level) {
                    assert!(n > 0);
                    assert!(
                        super::super::data::material(key).is_some(),
                        "{key} is not a material"
                    );
                }
            }
        }
    }

    #[test]
    fn the_table_writes_takes_the_cost_and_gives_xp() {
        let mut gear = sword();
        let mut bag = rich_bag();
        let mut skill = Enchanting::default();
        let got = apply(
            &mut gear,
            &mut bag,
            &mut skill,
            0.0,
            "orvale:keenedge",
            1,
            99,
        )
        .unwrap();
        assert_eq!(got.level, 1);
        assert!(!got.surged);
        assert_eq!(level_on(&gear, "orvale:keenedge"), 1);
        assert_eq!(bag.count("orvale:lapis_lazuli"), 96);
        assert_eq!(skill.xp, got.xp);
        assert!(got.xp > 0);
    }

    #[test]
    fn locked_levels_and_lower_levels_are_refused_and_take_nothing() {
        let mut gear = sword();
        let mut bag = rich_bag();
        let mut skill = Enchanting::default();
        assert_eq!(
            apply(
                &mut gear,
                &mut bag,
                &mut skill,
                0.0,
                "orvale:keenedge",
                5,
                99
            ),
            Err(EnchantError::Locked { needs: 17 })
        );
        assert_eq!(
            apply(
                &mut gear,
                &mut bag,
                &mut skill,
                0.0,
                "orvale:bulwark",
                1,
                99
            ),
            Err(EnchantError::DoesNotFit)
        );
        skill.xp = crate::buttons::xp_for(30);
        apply(
            &mut gear,
            &mut bag,
            &mut skill,
            0.0,
            "orvale:keenedge",
            3,
            99,
        )
        .unwrap();
        let before = bag.clone();
        assert_eq!(
            apply(
                &mut gear,
                &mut bag,
                &mut skill,
                0.0,
                "orvale:keenedge",
                2,
                99
            ),
            Err(EnchantError::NotHigher)
        );
        assert_eq!(bag, before);
    }

    #[test]
    fn a_short_bag_is_refused_and_keeps_its_items() {
        let mut gear = sword();
        let mut bag = Inventory::new(4);
        bag.add_material("orvale:lapis_lazuli", 2).unwrap();
        let mut skill = Enchanting::default();
        assert_eq!(
            apply(
                &mut gear,
                &mut bag,
                &mut skill,
                0.0,
                "orvale:keenedge",
                1,
                99
            ),
            Err(EnchantError::Cost(InvError::NotEnough(
                "orvale:lapis_lazuli"
            )))
        );
        assert_eq!(bag.count("orvale:lapis_lazuli"), 2);
        assert!(gear.enchants.is_empty());
    }

    #[test]
    fn a_surge_lands_one_level_higher_but_never_past_the_cap() {
        let mut skill = Enchanting {
            xp: crate::buttons::xp_for(40),
        };
        let mut bag = rich_bag();
        let mut gear = sword();
        let got = apply(
            &mut gear,
            &mut bag,
            &mut skill,
            0.0,
            "orvale:keenedge",
            2,
            0,
        )
        .unwrap();
        assert!(got.surged);
        assert_eq!(level_on(&gear, "orvale:keenedge"), 3);
        let got = apply(
            &mut gear,
            &mut bag,
            &mut skill,
            0.0,
            "orvale:keenedge",
            5,
            0,
        )
        .unwrap();
        assert!(!got.surged);
        assert_eq!(got.level, 5);
    }

    #[test]
    fn group_gilded_and_pact_replace_each_other() {
        let helmet = Gear::new("orvale:forgeplate_helmet");
        let mut gear = helmet;
        let mut bag = rich_bag();
        let mut skill = Enchanting {
            xp: crate::buttons::xp_for(50),
        };
        apply(
            &mut gear,
            &mut bag,
            &mut skill,
            0.0,
            "orvale:bulwark",
            3,
            99,
        )
        .unwrap();
        let got = apply(
            &mut gear,
            &mut bag,
            &mut skill,
            0.0,
            "orvale:sanctum",
            1,
            99,
        )
        .unwrap();
        assert_eq!(got.replaced, vec!["orvale:bulwark"]);
        assert_eq!(level_on(&gear, "orvale:bulwark"), 0);
        apply(&mut gear, &mut bag, &mut skill, 0.0, "orvale:vigor", 2, 99).unwrap();
        assert_eq!(gear.enchants.len(), 2, "Vigor stacks with Sanctum");
        apply(
            &mut gear,
            &mut bag,
            &mut skill,
            0.0,
            "orvale:stonebound",
            1,
            99,
        )
        .unwrap();
        apply(&mut gear, &mut bag, &mut skill, 0.0, "orvale:chorus", 1, 99).unwrap();
        assert_eq!(gear.enchants.len(), 4);
    }

    #[test]
    fn the_anvil_raises_equal_levels_to_the_peak() {
        let mut a = sword();
        let mut b = sword();
        a.enchants.push(Enchantment {
            key: "orvale:keenedge",
            level: 5,
        });
        b.enchants.push(Enchantment {
            key: "orvale:keenedge",
            level: 5,
        });
        b.enchants.push(Enchantment {
            key: "orvale:siphon",
            level: 2,
        });
        let got = combine(&mut a, &b).unwrap();
        assert_eq!(
            level_on(&a, "orvale:keenedge"),
            6,
            "peak is one above the table cap"
        );
        assert_eq!(level_on(&a, "orvale:siphon"), 2);
        assert_eq!(got.raised.len(), 2);
        assert!(combine_cost(&got).contains(&("orvale:diamond", 1)));
        // At the peak, merging again gains nothing.
        let mut c = sword();
        c.enchants.push(Enchantment {
            key: "orvale:keenedge",
            level: 6,
        });
        assert_eq!(combine(&mut a, &c), Err(CombineError::NothingToGain));
        assert_eq!(
            combine(&mut a, &Gear::new("orvale:forgeplate_helmet")),
            Err(CombineError::NotSameItem)
        );
    }

    #[test]
    fn enchant_stats_reach_the_totals_and_the_breakdown() {
        let mut profile = Profile::new();
        let mut boots = Gear::new("orvale:forgeplate_boots");
        boots.enchants.push(Enchantment {
            key: "orvale:cushion",
            level: 2,
        });
        boots.enchants.push(Enchantment {
            key: "orvale:vigor",
            level: 3,
        });
        let base = crate::stats::totals(&profile).get(Stat::Health);
        profile.equipment.armour[Armour::Boots as usize] = Some(boots);
        let t = crate::stats::totals(&profile);
        assert_eq!(t.get(Stat::FallGuard), 24.0);
        let item_health: f32 = crate::stats::gear_lines(&Gear::new("orvale:forgeplate_boots"))
            .iter()
            .filter(|(s, _)| *s == Stat::Health)
            .map(|(_, v)| v)
            .sum();
        assert_eq!(t.get(Stat::Health), base + item_health + 12.0);
        let parts = crate::stats::breakdown(&profile, Stat::Health);
        assert!(parts.contains(&(crate::stats::Source::Enchant, 12.0)));
    }

    #[test]
    fn chorus_counts_every_worn_enchant_level() {
        let mut profile = Profile::new();
        let mut helmet = Gear::new("orvale:forgeplate_helmet");
        helmet.enchants = vec![
            Enchantment {
                key: "orvale:vigor",
                level: 5,
            },
            Enchantment {
                key: "orvale:chorus",
                level: 5,
            },
        ];
        let mut chest = Gear::new("orvale:forgeplate_chestplate");
        chest.enchants = vec![Enchantment {
            key: "orvale:bulwark",
            level: 10,
        }];
        profile.equipment.armour[Armour::Helmet as usize] = Some(helmet);
        profile.equipment.armour[Armour::Chestplate as usize] = Some(chest);
        // 5 + 5 + 10 = 20 levels; Chorus V gives 0.5 Health per level = 10.
        let chorus: f32 = profile_stats(&profile).iter().map(|p| p.1).sum();
        assert!((chorus - 10.0).abs() < 1e-4);
    }

    #[test]
    fn insight_gives_the_tools_own_wisdom() {
        let pick = super::super::data::ITEMS
            .iter()
            .find(|d| d.layer == Layer::Break(Tool::Pick))
            .unwrap();
        let mut gear = Gear::new(pick.key);
        gear.enchants.push(Enchantment {
            key: "orvale:insight",
            level: 2,
        });
        assert_eq!(
            piece_stats(&gear),
            vec![(Stat::WisdomMining, 6.0, "Insight II".to_string())]
        );
    }

    #[test]
    fn chips_are_caps_with_rarity_badges_and_rarest_kind_first() {
        let mut gear = sword();
        gear.enchants = vec![
            Enchantment {
                key: "orvale:keenedge",
                level: 6,
            },
            Enchantment {
                key: "orvale:bloodletter",
                level: 5,
            },
            Enchantment {
                key: "orvale:truesight",
                level: 1,
            },
            Enchantment {
                key: "orvale:kingsbane",
                level: 2,
            },
        ];
        sort(&mut gear);
        let c = chips(&gear);
        assert_eq!(c[0].name, "KINGSBANE");
        assert!(c[0].bold);
        let keen = c.iter().find(|x| x.name == "KEENEDGE").unwrap();
        assert_eq!(keen.rarity, Rarity::Mythic, "past the table cap");
        let blood = c.iter().find(|x| x.name == "BLOODLETTER").unwrap();
        assert_eq!(blood.rarity, Rarity::Legendary, "at the table cap");
        let sight = c.iter().find(|x| x.name == "TRUESIGHT").unwrap();
        assert_eq!(sight.rarity, Rarity::Common, "I of VI");
        assert!(blood.text.contains("+40 Crit Damage"), "{}", blood.text);
    }

    #[test]
    fn badge_rarity_climbs_with_the_level() {
        let d = def("keenedge").unwrap();
        let order: Vec<Rarity> = (1..=d.peak()).map(|l| level_rarity(d, l)).collect();
        assert!(order.windows(2).all(|w| w[0] <= w[1]), "{order:?}");
        assert_eq!(roman(4), "IV");
        assert_eq!(roman(9), "IX");
        assert_eq!(roman(40), "XL");
        assert_eq!(roman(255), "CCLV");
    }

    #[test]
    fn xp_grows_faster_than_the_level_and_wisdom_adds_to_it() {
        let d = def("keenedge").unwrap();
        assert!(base_xp(d, 4) > 4 * base_xp(d, 1));
        assert_eq!(xp_with_wisdom(100, 25.0), 125);
        let mut skill = Enchanting::default();
        assert_eq!(skill.level(), 1);
        assert!(skill.gain(crate::buttons::xp_for(2)));
        assert_eq!(skill.level(), 2);
    }

    #[test]
    fn table_rows_show_locks_and_offers() {
        let rows = table_rows(&sword(), 1);
        let keen = rows
            .iter()
            .find(|r| r.def.key == "orvale:keenedge")
            .unwrap();
        assert_eq!(keen.offered, 1);
        assert!(keen.locked.is_none());
        let king = rows
            .iter()
            .find(|r| r.def.key == "orvale:kingsbane")
            .unwrap();
        assert_eq!(king.offered, 0);
        assert_eq!(king.locked.as_deref(), Some("Needs Enchanting 35"));
        assert!(rows.iter().all(|r| r.def.fits.contains(&Fit::Sword)));
        // A random sequence of table enchants never leaves two of a group, two Gilded or two Pacts.
        let mut rng = Rng::new(9);
        let mut gear = Gear::new("orvale:forgeplate_helmet");
        let mut bag = rich_bag();
        let mut skill = Enchanting {
            xp: crate::buttons::xp_for(50),
        };
        for _ in 0..200 {
            let rows = table_rows(&gear, skill.level());
            let row = &rows[rng.below(rows.len() as u32) as usize];
            let level = 1 + rng.below(u32::from(row.def.max)) as u8;
            bag = if bag.count("orvale:lapis_lazuli") < 40 {
                rich_bag()
            } else {
                bag
            };
            let _ = apply(
                &mut gear,
                &mut bag,
                &mut skill,
                0.0,
                row.def.key,
                level,
                rng.below(100),
            );
            let defs: Vec<_> = gear.enchants.iter().filter_map(|e| def(e.key)).collect();
            assert!(defs.iter().filter(|d| d.kind == Kind::Gilded).count() <= 1);
            assert!(defs.iter().filter(|d| d.kind == Kind::Pact).count() <= 1);
            assert!(defs.iter().filter(|d| d.group == Some("guard")).count() <= 1);
        }
    }

    #[test]
    fn force_ignores_fit_peak_and_clashes() {
        let mut g = Gear::new("orvale:forgeplate_helmet");
        let pacts: Vec<_> = ENCHANTS.iter().filter(|d| d.kind == Kind::Pact).collect();
        assert!(force(&mut g, pacts[0].key, 200).is_some());
        assert!(force(&mut g, pacts[1].key, 1).is_some());
        assert_eq!(level_on(&g, pacts[0].key), 200);
        assert_eq!(g.enchants.len(), 2);
        force(&mut g, pacts[0].key, 3);
        assert_eq!(level_on(&g, pacts[0].key), 3);
        force(&mut g, pacts[0].key, 0);
        assert_eq!(g.enchants.len(), 1);
        assert!(force(&mut g, "nope", 1).is_none());
    }
}
