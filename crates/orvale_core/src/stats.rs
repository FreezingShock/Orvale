//! Orvale's stats as the player sees them: the stat registry (name, icon, group, what it does), what each piece of
//! gear adds, and the totals a player wears. Pure logic, so the tooltips, the Your Profile page and the tests read
//! one table.
//!
//! The list was cut from the Hypixel SkyBlock wiki's stat table (https://hypixelskyblock.minecraft.wiki/w/Stats).
//! Orvale keeps the stats that match a system it has, and renames them its own way. Each stat's `keep` note says why it
//! is in, or which wiki stat it stands in for. Numbers are placeholders for the balance pass.
//!
//! Icons: each stat has one of Nate's 14 by 14 pixel glyphs (`ICONS`, art in `glyphs.rs`), in front of its line on the
//! profile and in the item tooltips. They are pixel arrays, not a font, so they stay crisp at any whole pixel scale.

use crate::buttons::{Attribute, Skill};
use crate::gameplay::action::Action;
use crate::gameplay::data;
use crate::gameplay::item::{Gear, Layer};
use crate::gameplay::profile::Profile;
use crate::gameplay::rarity;
use crate::gameplay::reforge::PrefixKind;
use crate::gameplay::sets;
use crate::gameplay::weapons::Kind;
use crate::theme::{self, Rgb};
use terrane_core::registry::Tool;

/// One stat Orvale shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Stat {
    Health,
    Defense,
    Intelligence,
    Strength,
    Speed,
    Reach,
    CritChance,
    CritDamage,
    AttackSpeed,
    MiningSpeed,
    BreakingPower,
    MiningFortune,
    ChopPower,
    FarmingFortune,
    /// Extra ripe crops one harvest cuts (`reaping`): 10 = one, the remainder a chance of one more. Base 10.
    Reap,
    ForagingFortune,
    FishingSpeed,
    /// Each point adds 0.05 points of pearl chance on a catch (Nate, 13 Dec: pearl luck moved here from Magic Find).
    TreasureChance,
    PerfectChance,
    XpGain,
    PerfectYield,
    Regeneration,
    MagicFind,
    Respiration,
    /// How high a jump goes, base 100 (150 = half as high again).
    JumpHeight,
    /// Mana regained each second, as a percent of the Intelligence total. Base 2.
    ManaRegen,
    /// How far away drops and XP orbs fly to you, in blocks. Base 2.
    PickupRange,
    /// Percent of every hit turned aside after Defense (enchants: Sanctum). Capped at `enchant::WARD_CAP`.
    Ward,
    /// Percent of fall damage taken off before Defense (enchants: Cushion). Capped at `enchant::FALL_GUARD_CAP`.
    FallGuard,
    WisdomCombat,
    WisdomMining,
    WisdomForaging,
    WisdomFarming,
    WisdomFishing,
    WisdomEnchanting,
    WisdomCarpentry,
}

/// Where a stat is grouped on the profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Body,
    Combat,
    Mining,
    Foraging,
    Farming,
    Fishing,
    /// Speed, Magic Find, Respiration and the per-skill Wisdom. Its own Your Profile tile, not a skill.
    Misc,
    /// Stats that come from set bonuses and the gameplay effects.
    Bonus,
}

/// A stat's registry row.
pub struct Info {
    pub stat: Stat,
    pub name: &'static str,
    pub group: Group,
    /// What the stat does, in one line.
    pub text: &'static str,
    /// Why it is kept, and the wiki stat it stands in for.
    pub keep: &'static str,
}

/// Every stat Orvale shows, in profile order. The wiki's full list is 90-odd; these are the ones that match a system.
pub const REGISTRY: &[Info] = &[
    Info {
        stat: Stat::Health,
        name: "Health",
        group: Group::Body,
        text: "Hit points. Armour adds to it.",
        keep: "Wiki Health (base 100). Gear adds to it.",
    },
    Info {
        stat: Stat::Regeneration,
        name: "Health Regen",
        group: Group::Body,
        text: "Health you regain each second after 5 seconds unhurt.",
        keep: "Stands in for wiki Health Regen. Base 3 a second; gear and enchants add.",
    },
    Info {
        stat: Stat::Defense,
        name: "Defense",
        group: Group::Body,
        text: "Cuts damage taken. Armour adds to it.",
        keep: "Wiki Defense. Effective Health is Health x (1 + Defense / 100).",
    },
    Info {
        stat: Stat::Ward,
        name: "Ward",
        group: Group::Body,
        text: "Turns aside a share of every hit, after Defense.",
        keep: "Stands in for the wiki's True Defense: a flat share off every hit. From enchants (Sanctum). Cap 60%.",
    },
    Info {
        stat: Stat::FallGuard,
        name: "Fall Guard",
        group: Group::Body,
        text: "Takes a share off fall damage.",
        keep: "Minecraft's Feather Falling as a stat. From enchants (Cushion). Cap 80%.",
    },
    Info {
        stat: Stat::Strength,
        name: "Strength",
        group: Group::Combat,
        text: "Adds to the damage you deal.",
        keep: "Wiki Strength. Swords and fight tools carry it.",
    },
    Info {
        stat: Stat::Speed,
        name: "Speed",
        group: Group::Misc,
        text: "How fast you move. 100 is the base.",
        keep: "Wiki Speed (base 100). Kept as the movement number.",
    },
    Info {
        stat: Stat::JumpHeight,
        name: "Jump Height",
        group: Group::Misc,
        text: "How high you jump. 100 is the base.",
        keep: "Orvale's own stat (17 Dec). Scales the jump's launch height; base 100.",
    },
    Info {
        stat: Stat::ManaRegen,
        name: "Mana Regen",
        group: Group::Misc,
        text: "Mana you regain each second, as a percent of your Intelligence.",
        keep: "Orvale's own stat (17 Dec). Base 2, the old fixed 2% a second.",
    },
    Info {
        stat: Stat::PickupRange,
        name: "Pickup Range",
        group: Group::Misc,
        text: "How far away drops and XP orbs fly to you, in blocks.",
        keep: "Orvale's own stat (17 Dec). Base 2 blocks, the old fixed drop range.",
    },
    Info {
        stat: Stat::Reach,
        name: "Reach",
        group: Group::Combat,
        text: "How far you can break, place and use blocks, in blocks.",
        keep: "Orvale's own stat. Base is the Reach attribute; gear and prefixes add to it.",
    },
    Info {
        stat: Stat::CritChance,
        name: "Crit Chance",
        group: Group::Combat,
        text: "The chance a hit is a critical hit.",
        keep: "Wiki Crit Chance. Already on the Combat page.",
    },
    Info {
        stat: Stat::CritDamage,
        name: "Crit Damage",
        group: Group::Combat,
        text: "Extra damage on a critical hit.",
        keep: "Wiki Crit Damage. Already on the Combat page.",
    },
    Info {
        stat: Stat::AttackSpeed,
        name: "Attack Speed",
        group: Group::Combat,
        text: "How fast you swing weapons and tools: 10 is normal, 15 is 1.5 times as fast, 40 is the most.",
        keep: "Wiki Attack Speed. Base 10, cap 40 (17 Dec); swing time = base time x 10 / Attack Speed. Speeds attack strokes, the hand swing and block breaking.",
    },
    Info {
        stat: Stat::MiningSpeed,
        name: "Mining Speed",
        group: Group::Mining,
        text: "How fast you break stone and ore.",
        keep: "Wiki Mining Speed. Pick and shovel carry it.",
    },
    Info {
        stat: Stat::BreakingPower,
        name: "Breaking Power",
        group: Group::Mining,
        text: "The hardest rock you can break.",
        keep: "Wiki Breaking Power. Picks carry it.",
    },
    Info {
        stat: Stat::MiningFortune,
        name: "Mining Fortune",
        group: Group::Mining,
        text: "Chance of extra mining drops.",
        keep: "Wiki Mining Fortune (per 100 gives one extra drop). Already on the Mining page.",
    },
    Info {
        stat: Stat::ChopPower,
        name: "Sweep",
        group: Group::Foraging,
        text: "Logs broken per chop. Each whole point is a log; a fraction is the chance of one more (1.5 = 1 log, 50% chance of a 2nd).",
        keep: "Wiki Sweep. Was Chop Power. Total 1 = one log; extra logs come from axes (`sweep_of_tier`).",
    },
    Info {
        stat: Stat::ForagingFortune,
        name: "Foraging Fortune",
        group: Group::Foraging,
        text: "Chance of extra wood drops.",
        keep: "Wiki Foraging Fortune. Already on the Foraging page.",
    },
    Info {
        stat: Stat::FarmingFortune,
        name: "Farming Fortune",
        group: Group::Farming,
        text: "Chance of extra crop drops.",
        keep: "Wiki Farming Fortune. Already on the Farming page, where Farming levels add to it.",
    },
    Info {
        stat: Stat::Reap,
        name: "Reap",
        group: Group::Farming,
        text: "Harvesting a ripe crop also cuts ripe crops joined to it: 1 more per 10.",
        keep: "Orvale's own stat (21 Dec). Base 10; spreads ring by ring (`reaping::spread`).",
    },
    Info {
        stat: Stat::FishingSpeed,
        name: "Fishing Speed",
        group: Group::Fishing,
        text: "How fast a bite lands.",
        keep: "Wiki Fishing Speed. Fishing is not built, so it shows only.",
    },
    Info {
        stat: Stat::TreasureChance,
        name: "Treasure Chance",
        group: Group::Fishing,
        text: "Better odds of a pearl instead of a fish.",
        keep: "Wiki Treasure Chance. Pearl luck on every catch (fishing::pearl_chance).",
    },
    Info {
        stat: Stat::PerfectChance,
        name: "Perfect Chance",
        group: Group::Bonus,
        text: "The chance a press lands a perfect judge.",
        keep: "Gameplay effect of the wood, sunbrass, rime and some pieces. Shows as a set bonus.",
    },
    Info {
        stat: Stat::XpGain,
        name: "XP Gain",
        group: Group::Bonus,
        text: "Extra skill XP from every action.",
        keep: "Stands in for wiki Wisdom. Set bonus on slate, azure and verdant.",
    },
    Info {
        stat: Stat::PerfectYield,
        name: "Perfect Yield",
        group: Group::Bonus,
        text: "Extra drops from a perfect press.",
        keep: "Gameplay effect of forgeplate and glow steel. Set bonus only.",
    },
    Info {
        stat: Stat::Intelligence,
        name: "Intelligence",
        group: Group::Body,
        text: "Mana you hold. Spent by abilities; the mana bar's total.",
        keep: "Mana pool, base 100. Stands in for wiki Intelligence.",
    },
    Info {
        stat: Stat::MagicFind,
        name: "Magic Find",
        group: Group::Misc,
        text: "Extra copies of every drop from a creature at Bestiary Tier I or higher: 100 is one more set, 150 is one more and a half chance of another.",
        keep: "Second copy at base x (1 + MF / 100), base 10% or the drop's own chance (gameplay::bestiary).",
    },
    Info {
        stat: Stat::Respiration,
        name: "Respiration",
        group: Group::Misc,
        text: "Longer breath underwater. Each point is half a second; 30 is the base.",
        keep: "Stands in for wiki Respiration (base 30). Sets the breath bar (health::max_breath).",
    },
    Info {
        stat: Stat::WisdomCombat,
        name: "Combat Wisdom",
        group: Group::Misc,
        text: "Extra Combat XP from every fight.",
        keep: "Wisdom for one skill. Display only for now.",
    },
    Info {
        stat: Stat::WisdomMining,
        name: "Mining Wisdom",
        group: Group::Misc,
        text: "Extra Mining XP from every block.",
        keep: "Wisdom for one skill. Display only for now.",
    },
    Info {
        stat: Stat::WisdomForaging,
        name: "Foraging Wisdom",
        group: Group::Misc,
        text: "Extra Foraging XP from every log.",
        keep: "Wisdom for one skill. Display only for now.",
    },
    Info {
        stat: Stat::WisdomFarming,
        name: "Farming Wisdom",
        group: Group::Misc,
        text: "Extra Farming XP from every crop.",
        keep: "Wisdom for one skill. Display only for now.",
    },
    Info {
        stat: Stat::WisdomFishing,
        name: "Fishing Wisdom",
        group: Group::Misc,
        text: "Extra Fishing XP from every catch.",
        keep: "Wisdom for one skill. Display only for now.",
    },
    Info {
        stat: Stat::WisdomEnchanting,
        name: "Enchanting Wisdom",
        group: Group::Misc,
        text: "Extra Enchanting XP from every enchant.",
        keep: "Wisdom for one skill. Display only for now.",
    },
    Info {
        stat: Stat::WisdomCarpentry,
        name: "Carpentry Wisdom",
        group: Group::Misc,
        text: "Extra Carpentry XP from every build.",
        keep: "Wisdom for one skill. Display only for now.",
    },
];

impl Stat {
    /// The registry row for this stat.
    pub fn info(self) -> &'static Info {
        REGISTRY
            .iter()
            .find(|i| i.stat == self)
            .expect("every Stat has a REGISTRY row")
    }

    /// The stat's name, as the page and the tooltips write it.
    pub fn name(self) -> &'static str {
        self.info().name
    }

    /// The stat's pixel icon: one of Nate's 14 by 14 glyphs, drawn in the stat's colour.
    pub fn icon(self) -> &'static crate::glyphs::Glyph {
        ICONS
            .iter()
            .find(|(s, _)| *s == self)
            .map(|(_, code)| crate::glyphs::glyph(code))
            .expect("every Stat has an icon")
    }

    /// The body attribute this stat starts from, for the four that have one. Its base value is the body's number.
    fn body(self) -> Option<Attribute> {
        match self {
            Stat::Health => Some(Attribute::Health),
            Stat::Speed => Some(Attribute::Speed),
            Stat::Reach => Some(Attribute::Reach),
            Stat::Strength => Some(Attribute::Strength),
            Stat::Defense => Some(Attribute::Defense),
            _ => None,
        }
    }

    /// The value a new player starts with: the body's base, or zero.
    pub fn base(self) -> f32 {
        match self {
            Stat::Intelligence => 100.0,
            Stat::Respiration => 30.0,
            Stat::Reap => 10.0,
            Stat::ChopPower => 1.0,
            Stat::Regeneration => 3.0,
            Stat::JumpHeight => 100.0,
            Stat::AttackSpeed => 10.0,
            Stat::ManaRegen | Stat::PickupRange => 2.0,
            Stat::MiningFortune | Stat::ForagingFortune | Stat::FarmingFortune => 100.0,
            Stat::CritChance => 30.0,
            Stat::CritDamage => 50.0,
            _ => self.body().map_or(0.0, Attribute::base),
        }
    }
}

/// The Wisdom stat that boosts one skill's incoming XP (each point is +1%).
pub fn wisdom_stat(skill: Skill) -> Option<Stat> {
    match skill {
        Skill::Combat => Some(Stat::WisdomCombat),
        Skill::Mining => Some(Stat::WisdomMining),
        Skill::Foraging => Some(Stat::WisdomForaging),
        Skill::Farming => Some(Stat::WisdomFarming),
        Skill::Fishing => Some(Stat::WisdomFishing),
        Skill::General => None,
    }
}

/// XP after the skill's Wisdom: each point adds 1%.
pub fn xp_with_wisdom(profile: &Profile, skill: Skill, base: u64) -> u64 {
    let t = totals(profile);
    // XP Gain is a percent on every skill's XP, on top of the skill's own Wisdom.
    let base = crate::gameplay::enchant::xp_with_wisdom(base, t.get(Stat::XpGain));
    match wisdom_stat(skill) {
        Some(w) => crate::gameplay::enchant::xp_with_wisdom(base, t.get(w)),
        None => base,
    }
}

/// Whether a stat reads as a percent.
pub fn is_percent(stat: Stat) -> bool {
    matches!(
        stat,
        Stat::CritChance
            | Stat::CritDamage
            | Stat::PerfectChance
            | Stat::XpGain
            | Stat::PerfectYield
            | Stat::Ward
            | Stat::FallGuard
    )
}

/// A number with a thousands comma, as the references write it: `3,260`.
pub fn grouped(value: f32) -> String {
    let whole = format!("{:.0}", value.abs());
    let mut out = String::new();
    for (i, ch) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// A value as the tooltips show it: `+2%` for a percent stat, `+5` otherwise, `-3` when it is negative.
pub fn amount_text(stat: Stat, value: f32) -> String {
    let sign = if value < 0.0 { "-" } else { "+" };
    if is_percent(stat) {
        format!("{sign}{:.0}%", value.abs())
    } else if stat == Stat::Reach || value.fract().abs() > 1e-4 {
        // Reach, and any part that is not whole (Siphon's +0.5 Regeneration), keep one decimal.
        format!("{sign}{:.1}", value.abs())
    } else {
        format!("{sign}{}", grouped(value))
    }
}

/// A total as the profile shows it: the number, with a % for a percent stat. No sign.
pub fn total_text(stat: Stat, value: f32) -> String {
    plain_text(stat, value)
}

/// A value in the stat's own format, with no cap.
pub fn plain_text(stat: Stat, value: f32) -> String {
    if is_percent(stat) {
        format!("{value:.0}%")
    } else if stat == Stat::Reach {
        format!("{value:.1}")
    } else {
        format!("{value:.0}")
    }
}

/// How much faster the clock runs for an Attack Speed total: 10 is 1.0, 15 is 1.5, 40 is 4.0. A total under 2 (a heavy
/// negative prefix) still swings at a fifth of the speed.
pub fn swing_scale(attack_speed: f32) -> f32 {
    attack_speed.clamp(2.0, 40.0) / 10.0
}

/// The display cap for the stats that have one (display only: nothing clamps to it yet). None for the rest.
/// Values from the attribute proposal (11 Dec 2026): Speed 400, Attack Speed 100, Crit Chance 100%, Fishing Speed 300,
/// Swing Range 15. Magic Find has no cap (#1386).
pub fn cap(stat: Stat) -> Option<f32> {
    match stat {
        Stat::Speed => Some(400.0),
        Stat::AttackSpeed => Some(40.0),
        Stat::CritChance => Some(100.0),
        Stat::FishingSpeed => Some(300.0),
        Stat::Reach => Some(15.0),
        Stat::Ward => Some(crate::gameplay::enchant::WARD_CAP),
        Stat::FallGuard => Some(crate::gameplay::enchant::FALL_GUARD_CAP),
        _ => None,
    }
}

/// The text of one stat line: the signed value, then the name. The icon is drawn in front of it, not in the text.
/// Example: `+12 Health`.
pub fn line_text(stat: Stat, value: f32) -> String {
    let sign = if value < 0.0 { "-" } else { "+" };
    let number = if stat == Stat::Reach {
        format!("{:.1}", value.abs())
    } else {
        grouped(value)
    };
    format!("{sign}{number} {}", stat.name())
}

/// Where a part of a stat's total comes from: the stat's base, the item's own line, its reforge prefix, or a set bonus.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Source {
    Base,
    Item,
    Reforge,
    Set,
    /// The talismans that count (`gameplay/talisman.rs`).
    Talisman,
    /// Enchantments on worn gear (`gameplay/enchant.rs`).
    Enchant,
    /// The companion at your side (`gameplay/companion.rs`).
    Companion,
    /// Hearth Level: its stat rewards, and the Hearth Mark's growth (`gameplay/hearth.rs`).
    Hearth,
    /// Bestiary milestones (`gameplay/bestiary.rs`).
    Bestiary,
    /// Claimed collection milestones (`gameplay/collection.rs`).
    Collections,
    /// A skill level's attribute lines (`profile_page`): Combat, Foraging and Fishing. Mining and Farming read theirs in
    /// `pipeline::mining_mods` and `pipeline::farming_fortune`, so they are not added here a second time.
    Skill,
    /// The character's race (`race.rs`): its inherent buffs.
    Race,
    /// Foods eaten and still running (`food.rs`).
    Food,
    /// The `/attribute` cheat command.
    Cheat,
}

/// One part of a piece's stat: the stat, where it comes from, its value, and the label a tooltip shows for it.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub stat: Stat,
    pub source: Source,
    pub value: f32,
    pub label: String,
}

/// The parts one piece of gear gives: its item line for each stat, then its reforge prefix (if it has one). A
/// ToolSpeed prefix adds its percent of the tool's own line; a PerfectChance prefix adds its percent to Perfect chance.
pub fn piece_parts(gear: &Gear) -> Vec<Part> {
    // A book's enchants count only once they are on a piece (`gameplay/book.rs`).
    if gear.def().is_some_and(|d| d.layer == Layer::Book) {
        return Vec::new();
    }
    let mut out: Vec<Part> = gear_lines(gear)
        .into_iter()
        .map(|(stat, value)| Part {
            stat,
            source: Source::Item,
            value,
            label: "base".to_string(),
        })
        .collect();
    prefix_parts(gear, &mut out);
    for (stat, value, label) in crate::gameplay::enchant::piece_stats(gear) {
        out.push(Part {
            stat,
            source: Source::Enchant,
            value,
            label,
        });
    }
    out
}

/// A piece's reforge prefix parts, pushed after its item lines.
fn prefix_parts(gear: &Gear, out: &mut Vec<Part>) {
    let (Some(def), Some(key)) = (gear.def(), gear.prefix) else {
        return;
    };
    let Some(prefix) = data::prefix(key) else {
        return;
    };
    let share = prefix.value(def.tier);
    match prefix.kind {
        PrefixKind::PerfectChance => out.push(Part {
            stat: Stat::PerfectChance,
            source: Source::Reforge,
            value: share * 100.0,
            label: prefix.name.to_string(),
        }),
        PrefixKind::ToolSpeed => {
            if let Some(line) = out.first().cloned() {
                out.push(Part {
                    stat: line.stat,
                    source: Source::Reforge,
                    value: line.value * share,
                    label: prefix.name.to_string(),
                });
            }
        }
        PrefixKind::Attribute { bonuses, .. } => {
            // The piece's rarity sets the value: a prefixed piece is at least Uncommon (see `rarity::of_gear`).
            let rarity = rarity::of_gear(gear) as usize;
            for bonus in bonuses {
                let value = bonus.by_rarity[rarity];
                if value != 0.0 {
                    out.push(Part {
                        stat: bonus.stat,
                        source: Source::Reforge,
                        value,
                        label: prefix.name.to_string(),
                    });
                }
            }
        }
    }
}

/// The parts of one stat's total, in order, with zero parts left out. They add up to `Totals::get`.
pub fn breakdown(profile: &Profile, stat: Stat) -> Vec<(Source, f32)> {
    let mut parts = Vec::new();
    let base = stat.base();
    if base != 0.0 {
        parts.push((Source::Base, base));
    }
    let item: f32 = worn_parts(profile)
        .iter()
        .filter(|part| part.stat == stat && part.source == Source::Item)
        .map(|part| part.value)
        .sum();
    if item != 0.0 {
        parts.push((Source::Item, item));
    }
    let reforge: f32 = worn_parts(profile)
        .iter()
        .filter(|part| part.stat == stat && part.source == Source::Reforge)
        .map(|part| part.value)
        .sum();
    if reforge != 0.0 {
        parts.push((Source::Reforge, reforge));
    }
    let enchant: f32 = worn_parts(profile)
        .iter()
        .filter(|part| part.stat == stat && part.source == Source::Enchant)
        .map(|part| part.value)
        .sum::<f32>()
        + crate::gameplay::enchant::profile_stats(profile)
            .iter()
            .filter(|p| p.0 == stat)
            .map(|p| p.1)
            .sum::<f32>();
    if enchant != 0.0 {
        parts.push((Source::Enchant, enchant));
    }
    let set: f32 = set_bonus_total(profile, stat);
    if set != 0.0 {
        parts.push((Source::Set, set));
    }
    let talismans: f32 = talisman_parts(profile)
        .iter()
        .filter(|part| part.stat == stat)
        .map(|part| part.value)
        .sum();
    if talismans != 0.0 {
        parts.push((Source::Talisman, talismans));
    }
    let companion: f32 = companion_parts(profile)
        .iter()
        .filter(|part| part.stat == stat)
        .map(|part| part.value)
        .sum();
    if companion != 0.0 {
        parts.push((Source::Companion, companion));
    }
    let hearth: f32 = hearth_parts(profile)
        .iter()
        .filter(|part| part.stat == stat)
        .map(|part| part.value)
        .sum();
    if hearth != 0.0 {
        parts.push((Source::Hearth, hearth));
    }
    let bestiary: f32 = bestiary_parts(profile)
        .iter()
        .filter(|part| part.stat == stat)
        .map(|part| part.value)
        .sum();
    if bestiary != 0.0 {
        parts.push((Source::Bestiary, bestiary));
    }
    let collections: f32 = collection_stats(profile)
        .iter()
        .filter(|(s, _)| *s == stat)
        .map(|(_, v)| v)
        .sum();
    if collections != 0.0 {
        parts.push((Source::Collections, collections));
    }
    let race: f32 = race_parts(profile)
        .iter()
        .filter(|part| part.stat == stat)
        .map(|part| part.value)
        .sum();
    if race != 0.0 {
        parts.push((Source::Race, race));
    }
    let food: f32 = food_parts(profile)
        .iter()
        .filter(|part| part.stat == stat)
        .map(|part| part.value)
        .sum();
    if food != 0.0 {
        parts.push((Source::Food, food));
    }
    let cheat: f32 = profile
        .cheat_stats
        .iter()
        .filter(|(s, _)| *s == stat)
        .map(|(_, v)| v)
        .sum();
    if cheat != 0.0 {
        parts.push((Source::Cheat, cheat));
    }
    parts
}

/// The colour of a breakdown part's brackets: the base blue, the gear pink, the set gold.
pub fn source_colour(source: Source) -> [u8; 3] {
    match source {
        Source::Base => [96, 170, 255],
        Source::Item => [255, 104, 220],
        Source::Reforge => [190, 140, 255],
        Source::Set => [255, 196, 80],
        Source::Talisman => [120, 230, 160],
        Source::Enchant => [100, 110, 255],
        Source::Companion => [255, 150, 110],
        Source::Hearth => [255, 176, 74],
        Source::Bestiary => [220, 90, 90],
        Source::Collections => [130, 214, 230],
        Source::Skill => [150, 200, 255],
        Source::Race => [255, 214, 120],
        Source::Food => [255, 190, 110],
        Source::Cheat => [255, 255, 255],
    }
}

/// What one piece of gear adds: its stat lines, in order. Armour gives Defense and Health by its set's tier. A tool
/// gives the stat its action or break class needs, scaled by the tool's tier. Accessories give none yet.
pub fn gear_lines(gear: &Gear) -> Vec<(Stat, f32)> {
    let Some(def) = gear.def() else {
        return Vec::new();
    };
    match def.layer {
        Layer::Armour(_) => {
            let tier = sets::set_of(def.key).map_or(0, |set| set.tier);
            let t = f32::from(tier);
            vec![
                (Stat::Health, 5.0 + 5.0 * t),
                (Stat::Defense, 2.0 + 2.0 * t),
            ]
        }
        Layer::Tool(Action::Fight) => {
            let t = f32::from(def.tier.max(1));
            match crate::gameplay::weapons::kind_of(def.key) {
                Kind::Sword => vec![(Stat::Strength, 5.0 * t)],
                Kind::Spear => vec![
                    (Stat::Strength, 4.0 * t),
                    (
                        Stat::Reach,
                        crate::gameplay::weapons::spear_reach(def.tier.max(1)),
                    ),
                ],
            }
        }
        Layer::Tool(action) => {
            let scale = 5.0 * f32::from(def.tier.max(1));
            vec![(tool_stat(action), scale)]
        }
        Layer::Break(class) => {
            let scale = 5.0 * f32::from(def.tier.max(1));
            match class {
                Tool::Pick => vec![(Stat::MiningSpeed, scale), (Stat::BreakingPower, scale)],
                Tool::Axe => vec![(Stat::ChopPower, sweep_of_tier(def.tier))],
                Tool::Shovel => vec![(Stat::MiningSpeed, scale)],
                Tool::Hoe => hoe_lines(def.tier),
                Tool::Hand => Vec::new(),
            }
        }
        Layer::Accessory(_) => {
            crate::gameplay::equipment::of(def.key).map_or(Vec::new(), |e| e.stats.to_vec())
        }
        Layer::Talisman => {
            crate::gameplay::talisman::of(def.key).map_or(Vec::new(), |t| t.stats.to_vec())
        }
        // A book gives nothing while it is carried: its enchants only count once they are on a piece.
        Layer::Book => Vec::new(),
        // A bow adds no stats: Strength scales its arrows' damage.
        Layer::Bow => Vec::new(),
        // A companion's lines at level 1; its level and perks come from the pen (`companion_parts`).
        Layer::Companion => crate::gameplay::companion::of(def.key).map_or(Vec::new(), |c| {
            c.stats.iter().map(|&(s, a, _)| (s, a)).collect()
        }),
    }
}

/// A hoe's lines by tier (Nate, 18 Dec). Farming Fortune climbs +10, 20, 30, 45, 60, 75, 90, 125 over the 8 tiers.
/// Speed starts at Rare (tier 3): 25, 50, 75, 100, 150, 200. Pickup Range starts at Epic (tier 4): 2, 4, 6, 8, 10.
fn hoe_lines(tier: u8) -> Vec<(Stat, f32)> {
    const FORTUNE: [f32; 8] = [10.0, 20.0, 30.0, 45.0, 60.0, 75.0, 90.0, 125.0];
    const SPEED: [f32; 6] = [25.0, 50.0, 75.0, 100.0, 150.0, 200.0];
    const PICKUP: [f32; 5] = [2.0, 4.0, 6.0, 8.0, 10.0];
    let t = usize::from(tier.clamp(1, 8));
    let mut lines = vec![(Stat::FarmingFortune, FORTUNE[t - 1])];
    if t >= 3 {
        lines.push((Stat::Speed, SPEED[t - 3]));
    }
    if t >= 4 {
        lines.push((Stat::PickupRange, PICKUP[t - 4]));
    }
    lines
}

/// The Sweep an axe of this tier adds. Each tier gives more than the one before it, by 1, 1, 1.5, 1.5, 2, 2...:
/// wood +1, stone +2, iron +3.5, then 5, 7, 9 (and +2 more for every tier past that).
pub fn sweep_of_tier(tier: u8) -> f32 {
    const STEP: [f32; 6] = [1.0, 1.0, 1.5, 1.5, 2.0, 2.0];
    (0..usize::from(tier))
        .map(|i| STEP.get(i).copied().unwrap_or(2.0))
        .sum()
}

/// How many logs one chop breaks for a Sweep total: the whole part, plus one more with the fraction as its chance.
/// `roll` is a number in [0, 1) (a fresh random number each chop).
pub fn logs_broken(sweep: f32, roll: f32) -> u32 {
    let s = sweep.max(1.0);
    let whole = s.floor();
    (whole + if roll < s - whole { 1.0 } else { 0.0 }) as u32
}

/// The stat a press tool trains on: its action's line.
fn tool_stat(action: Action) -> Stat {
    match action {
        Action::Chop => Stat::ChopPower,
        Action::Mine => Stat::MiningSpeed,
        Action::Forage => Stat::ForagingFortune,
        Action::Fish => Stat::FishingSpeed,
        Action::Fight => Stat::Strength,
        Action::Craft => Stat::FarmingFortune,
    }
}

/// Each stat's colour is in `colour`, from the Minecraft chat palette. The menu draws each glyph's shadow, one pixel
/// down and right, so none is written in the art.
/// Each stat's icon: the code of one of Nate's 14 by 14 glyphs (`glyphs.rs`), read off the font's layout.
pub const ICONS: &[(Stat, &str)] = &[
    (Stat::Health, "E010"),
    (Stat::Defense, "E008"),
    (Stat::Intelligence, "E003"),
    (Stat::Strength, "E00D"),
    (Stat::Speed, "E022"),
    (Stat::Reach, "E024"),
    (Stat::CritChance, "E02C"),
    (Stat::CritDamage, "E007"),
    (Stat::AttackSpeed, "E001"),
    (Stat::MiningSpeed, "E015"),
    (Stat::BreakingPower, "E005"),
    (Stat::MiningFortune, "E053"),
    (Stat::ChopPower, "E02E"),
    (Stat::FarmingFortune, "E051"),
    (Stat::Reap, "E051"),
    (Stat::ForagingFortune, "E054"),
    (Stat::FishingSpeed, "E00C"),
    (Stat::TreasureChance, "E025"),
    (Stat::PerfectChance, "E01A"),
    (Stat::XpGain, "E029"),
    (Stat::PerfectYield, "E01C"),
    (Stat::Regeneration, "E011"),
    (Stat::MagicFind, "E01A"),
    (Stat::Respiration, "E01D"),
    (Stat::JumpHeight, "E065"),
    (Stat::ManaRegen, "E004"),
    (Stat::PickupRange, "E02D"),
    (Stat::Ward, "E027"),
    (Stat::FallGuard, "E00E"),
    (Stat::WisdomCombat, "E031"),
    (Stat::WisdomMining, "E031"),
    (Stat::WisdomForaging, "E031"),
    (Stat::WisdomFarming, "E031"),
    (Stat::WisdomFishing, "E031"),
    (Stat::WisdomEnchanting, "E031"),
    (Stat::WisdomCarpentry, "E031"),
];

/// The colour of each attribute, from the Minecraft chat palette: red for combat and health, gold for mining,
/// dark aqua for wisdom, light purple for the Pristine stats. Shadows are darker versions of these.
pub fn colour(stat: Stat) -> Rgb {
    chat(stat).rgb()
}

/// A stat's chat colour (its `&` code is `chat(stat).code()`), for tagged text such as enchant lines.
pub fn chat(stat: Stat) -> crate::chat_palette::Chat {
    use crate::chat_palette::Chat::*;
    match stat {
        Stat::Health | Stat::Strength | Stat::Regeneration | Stat::Reap => Red,
        Stat::Defense => Green,
        Stat::Intelligence => Aqua,
        Stat::Speed => White,
        Stat::Reach => White,
        Stat::CritChance | Stat::CritDamage => Blue,
        Stat::AttackSpeed => Yellow,
        Stat::MiningSpeed | Stat::MiningFortune | Stat::FarmingFortune | Stat::ForagingFortune => {
            Gold
        }
        Stat::ChopPower | Stat::BreakingPower => DarkGreen,
        Stat::FishingSpeed => Aqua,
        Stat::TreasureChance => Gold,
        Stat::PerfectChance | Stat::PerfectYield => LightPurple,
        Stat::MagicFind => Aqua,
        Stat::Respiration => Blue,
        Stat::JumpHeight => Green,
        Stat::ManaRegen => Blue,
        Stat::PickupRange => Gold,
        Stat::Ward => White,
        Stat::FallGuard => Aqua,
        Stat::WisdomCombat
        | Stat::WisdomMining
        | Stat::WisdomForaging
        | Stat::WisdomFarming
        | Stat::WisdomFishing
        | Stat::WisdomEnchanting
        | Stat::WisdomCarpentry => DarkAqua,
        Stat::XpGain => DarkAqua,
    }
}

/// One set bonus row: how many pieces of the set must be worn, the attribute it raises and by how much.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SetRow {
    pub pieces: u8,
    pub stat: Stat,
    pub amount: f32,
}

/// Each set's bonuses: a 2-piece row and a 4-piece row. The 4-piece bonus is on top of the 2-piece one.
pub const SET_BONUSES: &[(&str, [SetRow; 2])] = &[
    (
        "wood",
        [
            SetRow {
                pieces: 2,
                stat: Stat::PerfectChance,
                amount: 2.0,
            },
            SetRow {
                pieces: 4,
                stat: Stat::ChopPower,
                amount: 5.0,
            },
        ],
    ),
    (
        "leather",
        [
            SetRow {
                pieces: 2,
                stat: Stat::Speed,
                amount: 5.0,
            },
            SetRow {
                pieces: 4,
                stat: Stat::ForagingFortune,
                amount: 5.0,
            },
        ],
    ),
    (
        "slate",
        [
            SetRow {
                pieces: 2,
                stat: Stat::XpGain,
                amount: 2.0,
            },
            SetRow {
                pieces: 4,
                stat: Stat::Defense,
                amount: 5.0,
            },
        ],
    ),
    (
        "forgeplate",
        [
            SetRow {
                pieces: 2,
                stat: Stat::PerfectYield,
                amount: 5.0,
            },
            SetRow {
                pieces: 4,
                stat: Stat::MiningFortune,
                amount: 10.0,
            },
        ],
    ),
    (
        "sunbrass",
        [
            SetRow {
                pieces: 2,
                stat: Stat::PerfectChance,
                amount: 3.0,
            },
            SetRow {
                pieces: 4,
                stat: Stat::CritChance,
                amount: 5.0,
            },
        ],
    ),
    (
        "azure",
        [
            SetRow {
                pieces: 2,
                stat: Stat::XpGain,
                amount: 3.0,
            },
            SetRow {
                pieces: 4,
                stat: Stat::Speed,
                amount: 5.0,
            },
        ],
    ),
    (
        "glow_steel",
        [
            SetRow {
                pieces: 2,
                stat: Stat::PerfectYield,
                amount: 10.0,
            },
            SetRow {
                pieces: 4,
                stat: Stat::Strength,
                amount: 10.0,
            },
        ],
    ),
    (
        "rime",
        [
            SetRow {
                pieces: 2,
                stat: Stat::PerfectChance,
                amount: 5.0,
            },
            SetRow {
                pieces: 4,
                stat: Stat::Regeneration,
                amount: 3.0,
            },
        ],
    ),
    (
        "verdant",
        [
            SetRow {
                pieces: 2,
                stat: Stat::XpGain,
                amount: 5.0,
            },
            SetRow {
                pieces: 4,
                stat: Stat::FarmingFortune,
                amount: 10.0,
            },
        ],
    ),
];

/// The bonus rows for one set key, or none for an unknown set.
pub fn set_rows(key: &str) -> &'static [SetRow] {
    SET_BONUSES
        .iter()
        .find(|(k, _)| *k == key)
        .map_or(&[], |(_, rows)| rows.as_slice())
}

/// Each set's colour in its tooltip header: a muted hue for the material. The pieces' bonus labels stay gold.
pub fn set_colour(key: &str) -> Rgb {
    match key {
        "wood" => [0x9A, 0x6B, 0x3F],
        "leather" => [0xB0, 0x70, 0x48],
        "slate" => [0x6F, 0x7F, 0x96],
        "forgeplate" => [0xB0, 0x7A, 0x4E],
        "sunbrass" => [0xE0, 0xA0, 0x3C],
        "azure" => [0x6F, 0xB8, 0xD0],
        "glow_steel" => [0xB6, 0xE0, 0x5E],
        "rime" => [0xB8, 0xD8, 0xE8],
        "verdant" => [0x7F, 0xC8, 0x9A],
        _ => theme::CREAM,
    }
}

/// A set's tooltip section: its name, its colour and its rows.
#[derive(Clone, Debug, PartialEq)]
pub struct SetSection {
    pub name: &'static str,
    pub key: &'static str,
    pub rows: &'static [SetRow],
}

/// The set section for a piece of armour, or None if the item is not in a set.
pub fn set_section(item_key: &str) -> Option<SetSection> {
    let set = sets::set_of(item_key)?;
    Some(SetSection {
        name: set.name,
        key: set.key,
        rows: set_rows(set.key),
    })
}

/// Every stat's total for a player: the base, plus what their worn and held gear adds.
#[derive(Clone, Debug, PartialEq)]
pub struct Totals {
    values: [f32; REGISTRY.len()],
}

impl Totals {
    /// The total for one stat.
    pub fn get(&self, stat: Stat) -> f32 {
        let i = REGISTRY.iter().position(|r| r.stat == stat).unwrap_or(0);
        self.values[i]
    }

    /// Effective Health, as the wiki defines it: Health x (1 + Defense / 100).
    pub fn effective_health(&self) -> f32 {
        self.get(Stat::Health) * (1.0 + self.get(Stat::Defense) / 100.0)
    }

    /// A hash of every total, so a cache can tell when the stats changed and rebuild only then.
    pub fn fingerprint(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        for v in &self.values {
            v.to_bits().hash(&mut h);
        }
        h.finish()
    }
}

/// The stats one category lists, in registry order: the Your Profile slot's hover card, its attribute subpage and the
/// header's tooltip all read this one list, so they always show the same stats. General is the body and bonus stats;
/// a skill is its own group.
pub fn page_stats(skill: Skill) -> Vec<Stat> {
    let groups: &[Group] = match skill {
        Skill::General => &[Group::Body, Group::Bonus],
        Skill::Combat => &[Group::Combat],
        Skill::Mining => &[Group::Mining],
        Skill::Foraging => &[Group::Foraging],
        Skill::Farming => &[Group::Farming],
        Skill::Fishing => &[Group::Fishing],
    };
    REGISTRY
        .iter()
        .filter(|row| groups.contains(&row.group))
        .map(|row| row.stat)
        .collect()
}

/// The Misc tile's stats, in registry order. It is not a skill, so it has its own list.
pub fn misc_stats() -> Vec<Stat> {
    REGISTRY
        .iter()
        .filter(|row| row.group == Group::Misc)
        .map(|row| row.stat)
        .collect()
}

/// Every category with the stats it lists, in the order the header tooltip shows them: General first, then the skills.
pub fn all_categories() -> Vec<(Skill, Vec<Stat>)> {
    [
        Skill::General,
        Skill::Combat,
        Skill::Mining,
        Skill::Foraging,
        Skill::Farming,
        Skill::Fishing,
    ]
    .into_iter()
    .map(|skill| (skill, page_stats(skill)))
    .collect()
}

/// How many armour pieces of one set are worn: the `n` in the set's `(n/4)`.
pub fn worn_in_set(profile: &Profile, key: &str) -> usize {
    profile
        .equipment
        .armour
        .iter()
        .flatten()
        .filter(|piece| sets::set_of(piece.item).is_some_and(|set| set.key == key))
        .count()
}

/// The pieces in every armour set.
pub const SET_PIECES: usize = 4;

/// The parts of every worn piece (armour, tools and trinkets).
pub fn worn_parts(profile: &Profile) -> Vec<Part> {
    let mut parts: Vec<Part> = profile.equipment.iter().flat_map(piece_parts).collect();
    parts.extend(held_spear_parts(profile));
    parts.extend(held_hoe_parts(profile));
    parts
}

/// A hoe in the selected hotbar slot adds its lines (Farming Fortune, Speed, Pickup Range) while it is held, so
/// holding it raises Speed and Pickup Range and the Your Profile page shows them.
pub fn held_hoe_parts(profile: &Profile) -> Vec<Part> {
    match profile.hotbar.selected_stack(&profile.inventory) {
        Some(crate::gameplay::inventory::Stack::Gear(gear))
            if gear
                .def()
                .is_some_and(|d| d.layer == Layer::Break(Tool::Hoe)) =>
        {
            piece_parts(gear)
        }
        _ => Vec::new(),
    }
}

/// A spear in the selected hotbar slot lengthens the player's Reach while it is held, so the Reach attribute and the
/// melee range (`creatures::damage::melee_reach`) both read it. Only the Reach line counts: a sword's or spear's
/// Strength line is display only, since a hit already adds the weapon's own power.
pub fn held_spear_parts(profile: &Profile) -> Vec<Part> {
    match profile.hotbar.selected_stack(&profile.inventory) {
        Some(crate::gameplay::inventory::Stack::Gear(gear)) => spear_reach_part(gear),
        _ => Vec::new(),
    }
}

/// The Reach part of one gear piece if it is a spear.
fn spear_reach_part(gear: &Gear) -> Vec<Part> {
    let Some(def) = gear.def() else {
        return Vec::new();
    };
    if def.layer != Layer::Tool(Action::Fight)
        || crate::gameplay::weapons::kind_of(def.key) != Kind::Spear
    {
        return Vec::new();
    }
    vec![Part {
        stat: Stat::Reach,
        source: Source::Item,
        value: crate::gameplay::weapons::spear_reach(def.tier.max(1)),
        label: "base".to_string(),
    }]
}

/// The parts every talisman that counts adds: its own lines and its prefix, all as `Source::Talisman`.
pub fn talisman_parts(profile: &Profile) -> Vec<Part> {
    let n = crate::gameplay::talisman::sigils_counted(profile);
    let bond = crate::gameplay::talisman::bond_reached(profile).flat_map(|tier| {
        tier.stats.iter().map(move |&(stat, value)| Part {
            stat,
            source: Source::Talisman,
            value,
            label: format!("Sigil Bond ({n})"),
        })
    });
    crate::gameplay::talisman::active(profile)
        .into_iter()
        .flat_map(piece_parts)
        .map(|part| Part {
            source: Source::Talisman,
            ..part
        })
        .chain(bond)
        .collect()
}

/// The parts the companion at your side adds: its stats at its level, labelled "Level", and each open perk by name,
/// all as `Source::Companion`.
pub fn companion_parts(profile: &Profile) -> Vec<Part> {
    crate::gameplay::companion::active_lines(profile)
        .into_iter()
        .map(|(stat, value, label)| Part {
            stat,
            source: Source::Companion,
            value,
            label: label.to_string(),
        })
        .collect()
}

/// The parts Hearth Level adds: every level's stat boost, and the carried Hearth Mark's growth per level. All as
/// `Source::Hearth`. Reads the level cached on the ledger (`Profile::sync_hearth`).
pub fn hearth_parts(profile: &Profile) -> Vec<Part> {
    use crate::gameplay::hearth;
    let level = profile.hearth.level;
    if level == 0 {
        return Vec::new();
    }
    let mut parts: Vec<Part> = hearth::stat_total(level)
        .into_iter()
        .map(|(stat, value)| Part {
            stat,
            source: Source::Hearth,
            value,
            label: format!("Hearth Level {level}"),
        })
        .collect();
    let rank = crate::gameplay::talisman::active(profile)
        .into_iter()
        .filter_map(|g| crate::gameplay::talisman::of(g.item))
        .filter(|t| t.family == "mark")
        .map(|t| t.rank)
        .max();
    if let Some(rank) = rank {
        for (stat, per) in hearth::mark_per_level(rank) {
            parts.push(Part {
                stat,
                source: Source::Hearth,
                value: (per * level as f32 * 10.0).round() / 10.0,
                label: "Hearth Mark".to_string(),
            });
        }
    }
    parts
}

/// The parts a character's race adds (none until a race is chosen), as `Source::Race`.
pub fn race_parts(profile: &Profile) -> Vec<Part> {
    profile.race.map(crate::race::parts).unwrap_or_default()
}

/// The parts the foods running add, each labelled with its food's name, as `Source::Food`.
pub fn food_parts(profile: &Profile) -> Vec<Part> {
    profile
        .meals
        .active()
        .iter()
        .flat_map(|a| {
            let food = a.food();
            let name = crate::gameplay::data::material(food.key).map_or(food.key, |m| m.name);
            food.buffs.iter().map(move |&(stat, value)| Part {
                stat,
                source: Source::Food,
                value,
                label: name.to_string(),
            })
        })
        .collect()
}

/// The parts the Bestiary's milestones add: their Health, as `Source::Bestiary`.
pub fn bestiary_parts(profile: &Profile) -> Vec<Part> {
    let health = profile.bestiary.health();
    if health == 0 {
        return Vec::new();
    }
    vec![Part {
        stat: Stat::Health,
        source: Source::Bestiary,
        value: health as f32,
        label: "Bestiary".to_string(),
    }]
}

/// What each skill level adds, from the skill page's attribute lines: Combat (Strength, Attack Speed, Crit Damage),
/// Foraging (Sweep as Chop Power, Foraging Fortune) and Fishing (Fishing Speed, Treasure Chance, Perfect Chance).
/// Mining and Farming are left out: the game reads their lines through the Mining and Farming pipelines.
pub fn skill_parts(profile: &Profile) -> Vec<Part> {
    use crate::buttons::Skill;
    use crate::profile_page;
    let mut out = Vec::new();
    for skill in [Skill::Combat, Skill::Foraging, Skill::Fishing] {
        let level = profile_page::level(profile, skill);
        if level == 0 {
            continue;
        }
        for attr in profile_page::lines(skill) {
            let stat = match attr.name {
                "Strength" => Stat::Strength,
                "Attack Speed" => Stat::AttackSpeed,
                "Crit Damage" => Stat::CritDamage,
                "Sweep" => Stat::ChopPower,
                "Foraging Fortune" => Stat::ForagingFortune,
                "Fishing Speed" => Stat::FishingSpeed,
                "Treasure Chance" => Stat::TreasureChance,
                "Perfect Chance" => Stat::PerfectChance,
                _ => continue,
            };
            out.push(Part {
                stat,
                source: Source::Skill,
                value: profile_page::value(*attr, level),
                label: format!("{} level {level}", skill.name()),
            });
        }
    }
    if crate::perks::has(profile, crate::perks::Perk::WideReap) {
        out.push(Part {
            stat: Stat::Reap,
            source: Source::Skill,
            value: crate::perks::WIDE_REAP,
            label: "Wide Reap".to_string(),
        });
    }
    out
}

/// The set bonus this profile gets for one stat: each set's rows, once enough of its pieces are worn.
fn set_bonus_total(profile: &Profile, stat: Stat) -> f32 {
    let mut counts: Vec<(&str, u8)> = Vec::new();
    for piece in profile.equipment.armour.iter().flatten() {
        if let Some(set) = sets::set_of(piece.item) {
            match counts.iter_mut().find(|(k, _)| *k == set.key) {
                Some((_, n)) => *n += 1,
                None => counts.push((set.key, 1)),
            }
        }
    }
    let mut total = 0.0;
    for (key, worn) in counts {
        for row in set_rows(key) {
            if worn >= row.pieces && row.stat == stat {
                total += row.amount;
            }
        }
    }
    total
}

/// The stat a collection reward key stands for, or None for the four Mining keys (those are read by
/// `pipeline::mining_mods`, so they are not added here a second time).
fn collection_stat(key: &str) -> Option<Stat> {
    Some(match key {
        "health" => Stat::Health,
        "intelligence" => Stat::Intelligence,
        "chop_power" => Stat::ChopPower,
        "foraging_fortune" => Stat::ForagingFortune,
        "farming_fortune" => Stat::FarmingFortune,
        "fishing_speed" => Stat::FishingSpeed,
        _ => return None,
    })
}

/// What the claimed collection milestones add, per stat: Health, Intelligence and the Foraging, Farming and Fishing
/// rewards the cards show. Derived on every call, so a load gives the same numbers.
pub fn collection_stats(profile: &Profile) -> Vec<(Stat, f32)> {
    use crate::gameplay::collection::{rewards_at, Reward, MINING_ITEMS, SKILL_ITEMS};
    let mut out: Vec<(Stat, f32)> = Vec::new();
    let keys = MINING_ITEMS
        .iter()
        .map(|i| i.key)
        .chain(SKILL_ITEMS.iter().map(|i| i.key));
    for key in keys {
        for index in 0..profile.collections.claimed_tier(key) as usize {
            for reward in rewards_at(key, index) {
                if let Reward::Stat { stat, amount } = reward {
                    if let Some(st) = collection_stat(stat) {
                        out.push((st, amount as f32));
                    }
                }
            }
        }
    }
    out
}

/// Every stat's total for a profile: the base, plus every piece of equipment.
pub fn totals(profile: &Profile) -> Totals {
    let mut values = [0.0_f32; REGISTRY.len()];
    for (i, row) in REGISTRY.iter().enumerate() {
        values[i] = row.stat.base();
    }
    for part in worn_parts(profile)
        .into_iter()
        .chain(talisman_parts(profile))
        .chain(companion_parts(profile))
        .chain(hearth_parts(profile))
        .chain(bestiary_parts(profile))
        .chain(race_parts(profile))
        .chain(food_parts(profile))
        .chain(skill_parts(profile))
    {
        if let Some(i) = REGISTRY.iter().position(|r| r.stat == part.stat) {
            values[i] += part.value;
        }
    }
    for (stat, value, _) in crate::gameplay::enchant::profile_stats(profile) {
        if let Some(i) = REGISTRY.iter().position(|r| r.stat == stat) {
            values[i] += value;
        }
    }
    for (stat, value) in collection_stats(profile)
        .into_iter()
        .chain(profile.cheat_stats.iter().copied())
    {
        if let Some(i) = REGISTRY.iter().position(|r| r.stat == stat) {
            values[i] += value;
        }
    }
    // Set bonuses: each set counts the armour pieces worn from it, and a row applies once enough are worn.
    let mut counts: Vec<(&str, u8)> = Vec::new();
    for piece in profile.equipment.armour.iter().flatten() {
        if let Some(set) = sets::set_of(piece.item) {
            match counts.iter_mut().find(|(k, _)| *k == set.key) {
                Some((_, n)) => *n += 1,
                None => counts.push((set.key, 1)),
            }
        }
    }
    for (key, worn) in counts {
        for row in set_rows(key) {
            if worn >= row.pieces {
                if let Some(i) = REGISTRY.iter().position(|r| r.stat == row.stat) {
                    values[i] += row.amount;
                }
            }
        }
    }
    Totals { values }
}

/// The item key a piece of gear has, for tests and tooltips that need to find a row in the data.
pub fn armour_keys() -> impl Iterator<Item = &'static str> {
    data::ITEMS
        .iter()
        .filter(|d| matches!(d.layer, Layer::Armour(_)))
        .map(|d| d.key)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::item::Gear;

    #[test]
    fn every_stat_is_listed_by_exactly_one_category() {
        let listed: Vec<Stat> = all_categories()
            .into_iter()
            .flat_map(|(_, list)| list)
            .chain(misc_stats())
            .collect();
        assert_eq!(listed.len(), REGISTRY.len());
        for row in REGISTRY {
            assert_eq!(
                listed.iter().filter(|s| **s == row.stat).count(),
                1,
                "{}",
                row.name
            );
        }
    }

    #[test]
    fn claimed_collection_milestones_raise_the_totals() {
        let mut p = Profile::default();
        let (h, c) = (
            totals(&p).get(Stat::Health),
            totals(&p).get(Stat::ChopPower),
        );
        p.collections.record("orvale:oak_log", 1000);
        let t = totals(&p);
        // Every milestone: +5 Health each, and the last one Sweep +1.
        assert!(t.get(Stat::Health) > h);
        assert_eq!(t.get(Stat::ChopPower), c + 1.0);
        let line = breakdown(&p, Stat::ChopPower)
            .into_iter()
            .find(|(s, _)| *s == Source::Collections);
        assert_eq!(line, Some((Source::Collections, 1.0)));
    }

    #[test]
    fn a_new_player_breaks_one_log_and_sweep_rounds_by_chance() {
        assert_eq!(totals(&Profile::default()).get(Stat::ChopPower), 1.0);
        assert_eq!(logs_broken(1.0, 0.99), 1);
        assert_eq!(logs_broken(2.5, 0.4), 3);
        assert_eq!(logs_broken(2.5, 0.6), 2);
        assert_eq!(sweep_of_tier(1), 1.0);
        assert_eq!(sweep_of_tier(2), 2.0);
        assert_eq!(sweep_of_tier(3), 3.5);
        assert!(sweep_of_tier(6) > sweep_of_tier(5));
    }

    #[test]
    fn the_four_17_dec_stats_have_bases_colours_and_icons() {
        use crate::chat_palette::Chat;
        assert_eq!(Stat::JumpHeight.base(), 100.0);
        assert_eq!(Stat::AttackSpeed.base(), 10.0);
        assert_eq!(Stat::ManaRegen.base(), 2.0);
        assert_eq!(Stat::PickupRange.base(), 2.0);
        assert_eq!(chat(Stat::JumpHeight), Chat::Green);
        assert_eq!(chat(Stat::ManaRegen), Chat::Blue);
        assert_eq!(chat(Stat::PickupRange), Chat::Gold);
        assert_eq!(chat(Stat::AttackSpeed), Chat::Yellow);
        for s in [
            Stat::JumpHeight,
            Stat::ManaRegen,
            Stat::PickupRange,
            Stat::AttackSpeed,
        ] {
            let _ = s.icon();
        }
    }

    #[test]
    fn reach_is_a_body_stat_with_the_attribute_base() {
        assert_eq!(Stat::Reach.base(), 7.5);
        assert!(page_stats(Skill::Combat).contains(&Stat::Reach));
        assert_eq!(total_text(Stat::Reach, 7.5), "7.5");
    }

    #[test]
    fn the_total_has_no_cap_in_it_and_caps_exist_only_where_set() {
        assert_eq!(total_text(Stat::Speed, 100.0), "100");
        assert_eq!(total_text(Stat::CritChance, 30.0), "30%");
        assert_eq!(total_text(Stat::Strength, 5.0), "5");
        assert_eq!(cap(Stat::CritChance), Some(100.0));
        assert_eq!(cap(Stat::MagicFind), None);
        assert_eq!(cap(Stat::Defense), None);
    }

    #[test]
    fn every_stat_has_one_row_and_an_icon() {
        assert_eq!(ICONS.len(), REGISTRY.len());
        for row in REGISTRY {
            assert_eq!(row.stat.info().name, row.name);
            let art = row.stat.icon();
            assert_eq!(art.len(), 14);
            assert!(
                art.iter().all(|r| r.chars().count() == 14),
                "{} icon is not 14 by 14",
                row.name
            );
        }
    }

    #[test]
    fn every_armour_piece_gives_defense_and_health() {
        let mut count = 0;
        for key in armour_keys() {
            let lines = gear_lines(&Gear::new(key));
            assert!(
                lines.iter().any(|(s, v)| *s == Stat::Defense && *v > 0.0),
                "{key} has no Defense"
            );
            assert!(
                lines.iter().any(|(s, v)| *s == Stat::Health && *v > 0.0),
                "{key} has no Health"
            );
            count += 1;
        }
        assert!(count >= 4, "the armour sets are in the data");
    }

    #[test]
    fn armour_gets_stronger_with_tier() {
        let wood = gear_lines(&Gear::new("orvale:wood_helmet"));
        let top = gear_lines(&Gear::new("orvale:verdant_helmet"));
        let defense =
            |lines: &[(Stat, f32)]| lines.iter().find(|(s, _)| *s == Stat::Defense).unwrap().1;
        assert!(defense(&top) > defense(&wood));
    }

    #[test]
    fn a_worn_set_adds_to_the_totals() {
        let mut p = Profile::new();
        let base = totals(&p);
        assert_eq!(base.get(Stat::Health), Stat::Health.base());
        p.equipment.place(Gear::new("orvale:slate_helmet")).unwrap();
        let worn = totals(&p);
        assert!(worn.get(Stat::Defense) > base.get(Stat::Defense));
        assert!(worn.get(Stat::Health) > base.get(Stat::Health));
    }

    #[test]
    fn effective_health_follows_the_wiki_formula() {
        let mut p = Profile::new();
        p.equipment
            .place(Gear::new("orvale:slate_chestplate"))
            .unwrap();
        let t = totals(&p);
        let want = t.get(Stat::Health) * (1.0 + t.get(Stat::Defense) / 100.0);
        assert!((t.effective_health() - want).abs() < 1e-4);
    }

    #[test]
    fn every_set_has_two_bonus_rows_that_raise_a_registered_stat() {
        for key in [
            "wood",
            "leather",
            "slate",
            "forgeplate",
            "sunbrass",
            "azure",
            "glow_steel",
            "rime",
            "verdant",
        ] {
            let rows = set_rows(key);
            assert_eq!(rows.len(), 2, "{key} needs a 2-piece and a 4-piece bonus");
            assert_eq!(rows[0].pieces, 2);
            assert_eq!(rows[1].pieces, 4);
            assert!(rows.iter().all(|r| r.amount > 0.0));
        }
    }

    #[test]
    fn set_bonuses_count_worn_pieces() {
        let mut p = Profile::new();
        p.equipment.place(Gear::new("orvale:slate_helmet")).unwrap();
        let one = totals(&p).get(Stat::XpGain);
        p.equipment
            .place(Gear::new("orvale:slate_chestplate"))
            .unwrap();
        let two = totals(&p).get(Stat::XpGain);
        assert!(two > one, "two slate pieces raise XP Gain");
        p.equipment
            .place(Gear::new("orvale:slate_leggings"))
            .unwrap();
        p.equipment.place(Gear::new("orvale:slate_boots")).unwrap();
        let four = totals(&p);
        // Four slate pieces: 6 Defense each at tier 2, plus the 4-piece bonus of 5.
        assert!((four.get(Stat::Defense) - 29.0).abs() < 1e-4);
    }

    #[test]
    fn set_section_names_the_set_and_its_colour() {
        let section = set_section("orvale:slate_helmet").expect("slate is a set");
        assert_eq!(section.name, "Slate");
        assert_eq!(section.rows.len(), 2);
        assert_ne!(set_colour("slate"), theme::CREAM);
    }

    #[test]
    fn line_text_has_the_sign_and_name() {
        assert_eq!(line_text(Stat::Health, 12.0), "+12 Health");
    }
}

#[cfg(test)]
mod hoe_tier_tests {
    use super::*;

    #[test]
    fn hoes_climb_by_tier_with_speed_from_rare_and_pickup_from_epic() {
        let f = |t| hoe_lines(t);
        assert_eq!(f(1), vec![(Stat::FarmingFortune, 10.0)]);
        assert_eq!(f(3)[1], (Stat::Speed, 25.0));
        assert_eq!(f(4)[2], (Stat::PickupRange, 2.0));
        assert_eq!(
            f(8),
            vec![
                (Stat::FarmingFortune, 125.0),
                (Stat::Speed, 200.0),
                (Stat::PickupRange, 10.0)
            ]
        );
    }
}

#[cfg(test)]
mod held_hoe_tests {
    use super::*;
    use crate::gameplay::inventory::Stack;

    #[test]
    fn a_held_hoe_raises_speed_and_pickup_range() {
        let mut p = Profile::default();
        let before = totals(&p);
        let slot = p.hotbar.selected();
        p.inventory
            .set_slot(slot, Some(Stack::Gear(Gear::new("orvale:verdant_hoe"))));
        let after = totals(&p);
        assert_eq!(after.get(Stat::Speed) - before.get(Stat::Speed), 200.0);
        assert_eq!(
            after.get(Stat::PickupRange) - before.get(Stat::PickupRange),
            10.0
        );
    }
}

#[cfg(test)]
mod audit_tests {
    use super::*;
    use crate::buttons::Skill;

    fn at_level(skill: Skill, xp: u64) -> Profile {
        let mut p = Profile::default();
        p.buttons.skill_xp[skill.index()] = xp;
        p
    }

    #[test]
    fn combat_level_raises_strength_attack_speed_and_crit_damage() {
        let base = totals(&Profile::default());
        let p = at_level(Skill::Combat, 100_000);
        let t = totals(&p);
        assert!(t.get(Stat::Strength) > base.get(Stat::Strength));
        assert!(t.get(Stat::AttackSpeed) > base.get(Stat::AttackSpeed));
        assert!(t.get(Stat::CritDamage) > base.get(Stat::CritDamage));
    }

    #[test]
    fn foraging_and_fishing_levels_raise_their_attributes() {
        let base = totals(&Profile::default());
        let f = totals(&at_level(Skill::Foraging, 100_000));
        assert!(f.get(Stat::ForagingFortune) > base.get(Stat::ForagingFortune));
        assert!(f.get(Stat::ChopPower) > base.get(Stat::ChopPower));
        let s = totals(&at_level(Skill::Fishing, 100_000));
        assert!(s.get(Stat::FishingSpeed) > base.get(Stat::FishingSpeed));
        assert!(s.get(Stat::TreasureChance) > base.get(Stat::TreasureChance));
    }

    #[test]
    fn mining_and_farming_levels_stay_with_their_pipelines() {
        // Added by `pipeline::mining_mods` / `farming_fortune`, so adding them to the totals too would count twice.
        let base = totals(&Profile::default());
        let m = totals(&at_level(Skill::Mining, 100_000));
        assert_eq!(m.get(Stat::MiningFortune), base.get(Stat::MiningFortune));
        let f = totals(&at_level(Skill::Farming, 100_000));
        assert_eq!(f.get(Stat::FarmingFortune), base.get(Stat::FarmingFortune));
    }

    #[test]
    fn xp_gain_scales_every_skills_xp() {
        let mut p = Profile::default();
        assert_eq!(xp_with_wisdom(&p, Skill::Mining, 100), 100);
        p.cheat_stats.push((Stat::XpGain, 50.0));
        assert_eq!(xp_with_wisdom(&p, Skill::Mining, 100), 150);
        assert_eq!(xp_with_wisdom(&p, Skill::General, 100), 150);
    }

    #[test]
    fn every_source_reaches_the_totals_breakdown() {
        let mut p = Profile::default();
        p.cheat_stats.push((Stat::MagicFind, 10.0));
        assert!(breakdown(&p, Stat::MagicFind).contains(&(Source::Cheat, 10.0)));
    }
}
