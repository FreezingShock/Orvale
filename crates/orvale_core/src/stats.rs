//! Orvale's stats as the player sees them: the stat registry (name, icon, group, what it does), what each piece of
//! gear adds, and the totals a player wears. Pure logic, so the tooltips, the Your Profile page and the tests read
//! one table.
//!
//! The list was cut from the Hypixel SkyBlock wiki's stat table (https://hypixelskyblock.minecraft.wiki/w/Stats).
//! Orvale keeps the stats that match a system it has, and renames them its own way. Each stat's `keep` note says why it
//! is in, or which wiki stat it stands in for. Numbers are placeholders for the balance pass.
//!
//! Icons: each stat has a 12 by 12 pixel icon drawn in code (`ICONS`), in front of its line on the profile and in the
//! item tooltips. Font glyphs were tried first, but Marcellus and Spectral lack most symbols, so they were dropped.

use crate::buttons::Attribute;
use crate::gameplay::action::Action;
use crate::gameplay::data;
use crate::gameplay::item::{Gear, Layer};
use crate::gameplay::profile::Profile;
use crate::gameplay::sets;
use crate::hub::sprites::Sprite;
use terrane_core::registry::Tool;

/// One stat Orvale shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Stat {
    Health,
    Defense,
    Strength,
    Speed,
    CritChance,
    CritDamage,
    AttackSpeed,
    MiningSpeed,
    BreakingPower,
    MiningFortune,
    ChopPower,
    FarmingFortune,
    ForagingFortune,
    FishingSpeed,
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
        stat: Stat::Defense,
        name: "Defense",
        group: Group::Body,
        text: "Cuts damage taken. Armour adds to it.",
        keep: "Wiki Defense. Effective Health is Health x (1 + Defense / 100).",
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
        group: Group::Body,
        text: "How fast you move. 100 is the base.",
        keep: "Wiki Speed (base 100). Kept as the movement number.",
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
        text: "How often you can attack.",
        keep: "Wiki Attack Speed. Already on the Combat page.",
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
        name: "Chop Power",
        group: Group::Foraging,
        text: "How hard each chop hits a tree.",
        keep: "Stands in for wiki Sweep (logs per tree). Axes carry it.",
    },
    Info {
        stat: Stat::ForagingFortune,
        name: "Foraging Fortune",
        group: Group::Foraging,
        text: "Chance of extra wood drops.",
        keep: "Wiki Foraging Fortune. Already on the Foraging page as Wood Yield.",
    },
    Info {
        stat: Stat::FarmingFortune,
        name: "Farming Fortune",
        group: Group::Farming,
        text: "Chance of extra crop drops.",
        keep: "Wiki Farming Fortune. Already on the Farming page as Crop Yield.",
    },
    Info {
        stat: Stat::FishingSpeed,
        name: "Fishing Speed",
        group: Group::Fishing,
        text: "How fast a bite lands.",
        keep: "Wiki Fishing Speed. Fishing is not built, so it shows only.",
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

    /// The stat's pixel icon: 12 by 12, drawn in code in the Orvale palette.
    pub fn icon(self) -> &'static Sprite {
        ICONS
            .iter()
            .find(|(s, _)| *s == self)
            .map(|(_, art)| art)
            .expect("every Stat has an icon")
    }

    /// The body attribute this stat starts from, for the four that have one. Its base value is the body's number.
    fn body(self) -> Option<Attribute> {
        match self {
            Stat::Health => Some(Attribute::Health),
            Stat::Speed => Some(Attribute::Speed),
            Stat::Strength => Some(Attribute::Strength),
            Stat::Defense => Some(Attribute::Defense),
            _ => None,
        }
    }

    /// The value a new player starts with: the body's base, or zero.
    pub fn base(self) -> f32 {
        self.body().map_or(0.0, Attribute::base)
    }
}

/// The text of one stat line: the signed value, then the name. The icon is drawn in front of it, not in the text.
/// Example: `+12 Health`.
pub fn line_text(stat: Stat, value: f32) -> String {
    let sign = if value < 0.0 { "" } else { "+" };
    format!("{sign}{value:.0} {}", stat.name())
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
                (Stat::Defense, 2.0 + 2.0 * t),
                (Stat::Health, 5.0 + 5.0 * t),
            ]
        }
        Layer::Tool(action) => {
            let scale = 5.0 * f32::from(def.tier.max(1));
            vec![(tool_stat(action), scale)]
        }
        Layer::Break(class) => {
            let scale = 5.0 * f32::from(def.tier.max(1));
            match class {
                Tool::Pick => vec![(Stat::MiningSpeed, scale), (Stat::BreakingPower, scale)],
                Tool::Axe => vec![(Stat::ChopPower, scale)],
                Tool::Shovel => vec![(Stat::MiningSpeed, scale)],
                Tool::Hand => Vec::new(),
            }
        }
        Layer::Accessory(_) => Vec::new(),
    }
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

/// Each stat's icon: 12 by 12, one character per pixel, in the Orvale palette (`hub::sprites::color`). `.` is clear.
/// Drawn in code; no image files. Shapes are Orvale's own, not the wiki's icon art.
pub const ICONS: &[(Stat, Sprite)] = &[
    (
        Stat::Health,
        [
            "..kk..kk....",
            ".kRRkkRRk...",
            "kRRRRRRRRk..",
            "kRRWRRRRRk..",
            "kRRRRRRRRk..",
            ".kRRRRRRk...",
            "..kRRRRk....",
            "...kRRk.....",
            "....kk......",
            "............",
            "............",
            "............",
        ],
    ),
    (
        Stat::Defense,
        [
            ".....k......",
            "....kSk.....",
            "...kSSSk....",
            "..kSSdSSk...",
            ".kSSdddSSk..",
            "kSSdddddSSk.",
            ".kSSdddSSk..",
            "..kSSdSSk...",
            "...kSSSk....",
            "....kSk.....",
            ".....k......",
            "............",
        ],
    ),
    (
        Stat::Strength,
        [
            "............",
            ".........ccc",
            "........ccc.",
            ".......ccc..",
            "...w..ccc...",
            ".W..wccc....",
            "..W.ccc.....",
            "...cccw.....",
            "....W.......",
            "............",
            "............",
            "............",
        ],
    ),
    (
        Stat::Speed,
        [
            "............",
            ".BB...BB....",
            "..BB...BB...",
            "...BB...BB..",
            "....BB...BB.",
            ".....BB...BB",
            ".....BB...BB",
            "....BB...BB.",
            "...BB...BB..",
            "..BB...BB...",
            ".BB...BB....",
            "............",
        ],
    ),
    (
        Stat::CritChance,
        [
            ".....G......",
            ".....G......",
            "....GGG.....",
            "GGGGGGGGGGG.",
            "....GGG.....",
            ".....G......",
            ".....G......",
            "............",
            "............",
            "............",
            "............",
            "............",
        ],
    ),
    (
        Stat::CritDamage,
        [
            ".....gg.....",
            ".....gg.....",
            "..gg.gg.gg..",
            "..gggggggg..",
            "...ggGGgg...",
            "ggggGGGGgggg",
            "ggggGGGGgggg",
            "...ggGGgg...",
            "..gggggggg..",
            "..gg.gg.gg..",
            ".....gg.....",
            ".....gg.....",
        ],
    ),
    (
        Stat::AttackSpeed,
        [
            "......GG....",
            ".....GG.....",
            "....GG......",
            "...GGGGG....",
            "......GG....",
            ".....GG.....",
            "....GG......",
            "...GG.......",
            "............",
            "............",
            "............",
            "............",
        ],
    ),
    (
        Stat::MiningSpeed,
        [
            "..kkkkk.....",
            ".kSSSSSk....",
            "kSSkkkSSk...",
            "kkk...kSSk..",
            "......kwwk..",
            ".......kwwk.",
            "........kwk.",
            ".........kk.",
            "............",
            "............",
            "............",
            "............",
        ],
    ),
    (
        Stat::BreakingPower,
        [
            "...kkkkk....",
            "..kbbbbbk...",
            ".kbBBbbbbk..",
            "kbBbbbbbbbk.",
            ".kbbbbbbbk..",
            "..kbbbbbk...",
            "...kbbbk....",
            "....kbk.....",
            "............",
            "............",
            "............",
            "............",
        ],
    ),
    (
        Stat::MiningFortune,
        [
            "...kkkkk....",
            "..kSSSSSk...",
            ".kSkkSkkSk..",
            "kSSSSSSSSSk.",
            ".kSkkSkkSk..",
            "..kSSSSSk...",
            "...kkkkk....",
            "............",
            "............",
            "............",
            "............",
            "............",
        ],
    ),
    (
        Stat::ChopPower,
        [
            "..kkkk......",
            ".kSSSSk.....",
            "kSSSSSSk....",
            "kSSSSSSk....",
            ".kSSSSk.kwk.",
            "..kkkk..kwk.",
            "........kwk.",
            ".........kwk",
            "..........kk",
            "............",
            "............",
            "............",
        ],
    ),
    (
        Stat::ForagingFortune,
        [
            "........kk..",
            "......kllk..",
            "....kkLllk..",
            "...kLLlllk..",
            "..kLLlllk...",
            ".kLlllkk....",
            "kllkkk......",
            "kkk.........",
            "............",
            "............",
            "............",
            "............",
        ],
    ),
    (
        Stat::FarmingFortune,
        [
            "....G.......",
            "...GGk......",
            "....GGk.....",
            "...GGk......",
            "....GGk.....",
            "...GGk......",
            "....wwk.....",
            "....wk......",
            "............",
            "............",
            "............",
            "............",
        ],
    ),
    (
        Stat::FishingSpeed,
        [
            "...kkkkkk...",
            "..kBBBBBBk..",
            ".kBBBBBBBBk.",
            "kBBBBBBBBBBk",
            ".kBBBBBBBBk.",
            "..kBBBBBBk.k",
            "...kkkkkk.kk",
            "......kkkkk.",
            "............",
            "............",
            "............",
            "............",
        ],
    ),
];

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
}

/// Every stat's total for a profile: the base, plus every piece of equipment.
pub fn totals(profile: &Profile) -> Totals {
    let mut values = [0.0_f32; REGISTRY.len()];
    for (i, row) in REGISTRY.iter().enumerate() {
        values[i] = row.stat.base();
    }
    for gear in profile.equipment.iter() {
        for (stat, v) in gear_lines(gear) {
            if let Some(i) = REGISTRY.iter().position(|r| r.stat == stat) {
                values[i] += v;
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
    fn every_stat_has_one_row_and_an_icon() {
        assert_eq!(ICONS.len(), REGISTRY.len());
        for row in REGISTRY {
            assert_eq!(row.stat.info().name, row.name);
            let art = row.stat.icon();
            assert_eq!(art.len(), 12);
            assert!(
                art.iter().all(|r| r.chars().count() == 12),
                "{} icon is not 12 by 12",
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
    fn line_text_has_the_sign_and_name() {
        assert_eq!(line_text(Stat::Health, 12.0), "+12 Health");
    }
}
