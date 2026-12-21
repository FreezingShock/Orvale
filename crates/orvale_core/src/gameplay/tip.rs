//! What an item's tooltip says: its name, its lines, its tags and its footer (the rarity and the kind, in caps).
//! Pure text, so the HUD draws it (`terrane_app`) and the tests check it here. A tooltip shows no stack count.

use super::data;
use super::inventory::Stack;
use super::item::{Gear, Layer};
use super::kind;
use super::recipe;
use super::tip_blocks as blocks;
pub use super::tip_blocks::Block;

/// What a tooltip says about one stack: its name, its lines, its tags, and its footer.
pub struct Content {
    pub name: String,
    pub lines: Vec<String>,
    /// Stat lines, each with its icon. Drawn before `lines`.
    pub stat_lines: Vec<(crate::stats::Stat, f32)>,
    /// Where each stat line comes from: the item's own line, and its reforge prefix when it has one.
    pub stat_parts: Vec<crate::stats::Part>,
    /// The enchant block (`enchant::chips`): centred names in caps with level badges, under the stats. Empty with no
    /// enchants.
    pub enchants: Vec<super::enchant::Chip>,
    /// The armour set section: its name, colour and the bonus rows. None for gear outside a set.
    pub set: Option<crate::stats::SetSection>,
    /// Small tags above the footer. Each has its text and whether it is a highlight (drawn in the rarity colour).
    pub tags: Vec<String>,
    /// The bottom line: rarity and kind, in caps. The tooltip does not draw it (the header already says both).
    pub footer: String,
    /// Gem sockets, one per slot: the gem's colour when it is filled, None when empty. Empty list = no sockets section.
    pub gems: Vec<Option<crate::theme::Rgb>>,
    /// The item's ability, when it has one. None for every item until abilities exist.
    pub ability: Option<Ability>,
    /// A flavour line under the ability. None = no lore.
    pub lore: Option<String>,
    /// Sections drawn above the stat rows (a companion's level banner).
    pub top: Vec<Block>,
    /// Sections drawn under the stats and enchants: reforge, companion perks, talisman family, book, station, bedding.
    pub blocks: Vec<Block>,
    /// The armour set's tiers (1PC, 2PC, 4PC), lit by how many pieces are worn. `content_for` refills them for a
    /// profile.
    pub set_blocks: Vec<Block>,
    /// A dim "[max +60]" beside a stat's amount: companions show what levelling buys.
    pub stat_max: Vec<(crate::stats::Stat, f32)>,
    /// A food's length in minutes: drawn as a green Duration row under the stats. None for everything else.
    pub duration: Option<u32>,
}

/// An item ability: a name with its trigger, a description, and an optional cooldown, mana cost and damage. Text uses
/// the chat colour tags of `chat_palette`; attribute words in it ("Strength", "Damage", "Mana") get their icon and
/// colour when drawn, so plain text is enough. Mana is Intelligence.
#[derive(Clone, Debug, PartialEq)]
pub struct Ability {
    pub name: String,
    /// The trigger tag beside the name, e.g. "RIGHT CLICK" or "PASSIVE".
    pub trigger: String,
    pub text: String,
    pub cooldown_s: Option<f32>,
    /// Mana spent per use (Intelligence). None = free.
    pub mana: Option<u32>,
    /// Base damage the ability deals. None = no damage line.
    pub damage: Option<f32>,
    /// The ability's own icon in the title row: a glyph code (`glyphs.rs`) and its colour. None = the generic
    /// ability glyph `E002` in gold.
    pub icon: Option<(String, crate::theme::Rgb)>,
}

/// The content of a stack's tooltip. Pure, so it can be tested.
pub fn content(stack: &Stack) -> Option<Content> {
    let footer = kind::line(stack);
    match stack {
        Stack::Material { key, .. } => {
            // A banner picked with its painting carries it in its key: the tooltip names the glyph and its ink.
            let design = crate::banner_designs::split_key(key);
            let key = crate::banner_designs::base_key(key);
            let lines = design.map_or_else(Vec::new, |(_, d)| {
                vec![
                    format!("Glyph: {}", title_words(&d.glyph_name())),
                    format!("Ink: {}", d.ink_name()),
                    "Places this exact banner.".to_string(),
                ]
            });
            // A material has a family tag. A block item has none, but still needs a name.
            let (name, tags) = match data::material(key) {
                Some(m) => (m.name.to_string(), vec![material_tag(key, m.family)]),
                None => (recipe::kind_name(key), Vec::new()),
            };
            Some(Content {
                name,
                lines: if lines.is_empty() {
                    material_lines(key)
                } else {
                    lines
                },
                stat_lines: crate::food::of(key)
                    .map(|f| f.buffs.to_vec())
                    .unwrap_or_default(),
                stat_parts: Vec::new(),
                enchants: Vec::new(),
                set: None,
                tags,
                footer,
                gems: Vec::new(),
                ability: None,
                lore: None,
                top: Vec::new(),
                blocks: material_blocks(key),
                set_blocks: Vec::new(),
                stat_max: Vec::new(),
                duration: crate::food::of(key).map(|f| f.minutes),
            })
        }
        Stack::Gear(gear) => gear_content(gear, footer),
    }
}

/// Words with each first letter raised ("heart up" is "Heart Up").
fn title_words(s: &str) -> String {
    s.split(' ')
        .map(|w| {
            let mut c = w.chars();
            c.next()
                .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The tooltip for `stack` as seen by `profile`: the same as `content`, except a companion shows its stats at the
/// level it has reached, its level, skill and perks (open or not) and its lore. Without a profile a companion reads
/// as level 1.
pub fn content_for(stack: &Stack, profile: Option<&super::profile::Profile>) -> Option<Content> {
    let mut c = content(stack)?;
    if let Stack::Gear(gear) = stack {
        if let (Some(section), Some(p)) = (&c.set, profile) {
            let worn = crate::stats::worn_in_set(p, section.key);
            c.set_blocks = set_blocks_for(gear.item, Some(section), worn);
        }
        if let Some(comp) = super::companion::of(gear.item) {
            companion_section(&mut c, comp, profile);
        }
    }
    Some(c)
}

/// Fills a companion's tooltip: stat lines at its level (perk parts split out), a level line, the perks and the lore.
fn companion_section(
    c: &mut Content,
    comp: &super::companion::Companion,
    profile: Option<&super::profile::Profile>,
) {
    use super::companion::{self, MAX_LEVEL};
    let level = profile.map_or(1, |p| p.companions.level_of(comp.key));
    let parts: Vec<crate::stats::Part> = companion::lines_at(comp, level)
        .into_iter()
        .map(|(stat, value, label)| crate::stats::Part {
            stat,
            source: crate::stats::Source::Companion,
            value,
            label: label.to_string(),
        })
        .collect();
    let mut lines: Vec<(crate::stats::Stat, f32)> = Vec::new();
    for part in &parts {
        match lines.iter_mut().find(|(s, _)| *s == part.stat) {
            Some((_, v)) => *v += part.value,
            None => lines.push((part.stat, part.value)),
        }
    }
    c.stat_lines = lines;
    c.stat_parts = parts;
    // The level banner above the stats, the perks under them, and each stat's top value beside it.
    let xp = profile.map_or(0, |p| p.companions.xp_of(comp.key));
    c.top = blocks::companion_banner(comp, level, xp);
    c.top.insert(
        0,
        Block::Chips(vec![blocks::chip(
            format!("{} XP", comp.skill.name()),
            Some("E029"),
            crate::chat_palette::Chat::Aqua.rgb(),
        )]),
    );
    // Each stat's value at the top level, perks included, summed per stat like the lines above.
    for (stat, value, _) in companion::lines_at(comp, MAX_LEVEL) {
        match c.stat_max.iter_mut().find(|(s, _)| *s == stat) {
            Some((_, v)) => *v += value,
            None => c.stat_max.push((stat, value)),
        }
    }
    let shown = c.stat_lines.clone();
    c.stat_max
        .retain(|(s, _)| shown.iter().any(|(t, _)| t == s));
    let side = profile.is_some_and(|p| p.companions.active_key() == Some(comp.key));
    c.blocks = blocks::companion_perks(comp, level, side);
    c.tags.push(comp.skill.name().to_uppercase());
    c.lore = Some(comp.lore.to_string());
}

fn gear_content(gear: &Gear, footer: String) -> Option<Content> {
    let def = gear.def()?;
    // `def.power` is a placeholder press strength with no stat behind it (combat is not built), so it is not shown.
    let mut lines = Vec::new();
    // Stat lines first, each with its icon, as the Your Profile page shows them.
    // Each stat's line is its item line plus any reforge part; the parts keep the split for the breakdown.
    let stat_parts = crate::stats::piece_parts(gear);
    let mut stat_lines: Vec<(crate::stats::Stat, f32)> = Vec::new();
    for part in &stat_parts {
        match stat_lines.iter_mut().find(|(stat, _)| *stat == part.stat) {
            Some((_, value)) => *value += part.value,
            None => stat_lines.push((part.stat, part.value)),
        }
    }
    // Tags are the extra labels under the header. The header keeps only the rarity and the type, so no tier tag.
    let mut tags = Vec::new();
    let mut blocks_out: Vec<Block> = Vec::new();
    if def.layer == Layer::Book {
        blocks_out.extend(blocks::book(&super::book::fits(gear)));
    }
    if let Some(t) = super::talisman::of(def.key) {
        blocks_out.extend(blocks::talisman(t));
    }
    if let Layer::Tool(action) = def.layer {
        tags.push(action.name().to_uppercase());
    }
    if let Some(bow) = super::super::bow::def(def.key) {
        tags.push("RANGED".to_string());
        let [a, b, c] = bow.stages.map(|s| s.damage);
        lines.push(format!(
            "&7Hold right-click to draw. Damage &f{a:.0}&7, &f{b:.0}&7, &f{c:.0}&7 by draw stage."
        ));
    }
    if let Layer::Break(class) = def.layer {
        // A hoe speeds up no block yet, and the break speed is implied, so no tool shows a "faster on" line: its stat line shows its Farming bonus.
        if class == terrane_core::registry::Tool::Hoe {
            tags.push("FARMING".to_string());
        } else {
            tags.push(breaks_word(class).to_uppercase());
        }
    }
    let set = crate::stats::set_section(def.key);
    if let Some(section) = &set {
        tags.push(section.name.to_uppercase());
    }
    // The prefix's use case sits under the stats, with its grade.
    if let Some(px) = gear.prefix.and_then(data::prefix) {
        blocks_out.extend(blocks::reforge(px, &stat_parts));
    }
    let blocks = blocks_out;
    let set_ref = set.clone();
    // A reforge prefix becomes part of the title, not a label.
    let name = match gear.prefix {
        Some(prefix) => {
            let word = data::PREFIXES
                .iter()
                .find(|x| x.key == prefix)
                .map_or(prefix, |x| x.name);
            format!("{word} {}", def.name)
        }
        None => def.name.to_string(),
    };
    Some(Content {
        name,
        lines,
        stat_lines,
        stat_parts,
        enchants: super::enchant::chips(gear),
        set,
        tags,
        footer,
        gems: Vec::new(),
        // The top swords' abilities (`sword_ability`).
        ability: crate::sword_ability::of(def.key).map(|a| Ability {
            name: a.name.into(),
            trigger: crate::sword_ability::TRIGGER.into(),
            text: a.text.into(),
            cooldown_s: Some(a.cooldown),
            mana: Some(a.mana),
            damage: Some(a.damage as f32),
            // The tooltip draws the ability icon gold (Nate, 12 Dec).
            icon: Some((a.icon.into(), [0xFF, 0xAA, 0x00])),
        }),
        lore: None,
        top: Vec::new(),
        blocks,
        set_blocks: set_blocks_for(def.key, set_ref.as_ref(), 0),
        stat_max: Vec::new(),
        duration: None,
    })
}

/// The small label under a material's name. The old material family is the default; items that are not made of a
/// family's stuff (dyes, drops, food, fish, tools) get the label a player would expect.
fn material_tag(key: &str, family: super::stat::Family) -> String {
    let k = key.strip_prefix("orvale:").unwrap_or(key);
    let tag = if k.ends_with("_dye") {
        "DYE"
    } else if k.starts_with("raw_")
        || k.starts_with("cooked_")
        || k.ends_with("_bread")
        || crate::food::of(key).is_some()
    {
        "FOOD"
    } else if matches!(k, "hide" | "antler") {
        "DROP"
    } else if k == "bone_meal" || k == "fertilizer" {
        "FERTILIZER"
    } else if matches!(
        k,
        "fishing_rod"
            | "bucket"
            | "water_bucket"
            | "shears"
            | "iron_knife"
            | "gold_knife"
            | "diamond_knife"
    ) {
        "TOOL"
    } else if super::super::bow::arrow_def(key).is_some() {
        "AMMO"
    } else if k == "experience_bottle" {
        "XP"
    } else {
        return family.name().to_uppercase();
    };
    tag.to_string()
}

/// A material's own text lines: an arrow says what it is for.
fn material_lines(key: &str) -> Vec<String> {
    if super::super::bow::arrow_def(key).is_some() {
        let mut out = vec!["&7Ammo for any bow.".to_string()];
        if let Some(def) = super::super::bow::arrow_def(key) {
            if def.bonus > 0.0 {
                let colour = def.name.strip_suffix(" Tipped Arrow").unwrap_or(def.name);
                out.push(format!(
                    "&7Tipped in &f{colour}&7 dye: &f+{:.0}&7 damage.",
                    def.bonus
                ));
            }
        }
        return out;
    }
    let k = key.strip_prefix("orvale:").unwrap_or(key);
    // Food is an item for now: nothing eats it. Say so, and say how to cook the raw kind.
    if k.starts_with("raw_") {
        return vec!["&7Smelt it in a furnace to cook it.".to_string()];
    }
    if let Some(food) = crate::food::of(key) {
        let _ = food;
        return vec!["&e&lRight click to eat.".to_string()];
    }
    Vec::new()
}

/// The sections of a block item (a bed, wool, a station). Empty for every other material.
fn material_blocks(key: &str) -> Vec<Block> {
    let key = key.strip_prefix("orvale:").unwrap_or(key);
    let mut out = blocks::bedding(key);
    if out.is_empty() {
        out = blocks::station(key);
    }
    out
}

/// This piece's own bonus as an icon and tagged text (`+1% Perfect chance`), for the set's 1PC tier.
fn piece_line(item_key: &str) -> Option<(Option<&'static str>, String)> {
    use super::effect::{Effect, Target};
    use crate::stats::Stat;
    let Effect::Flat { target, amount } = super::sets::piece_effect(item_key)? else {
        return None;
    };
    let stat = match target {
        Target::PerfectChance => Stat::PerfectChance,
        Target::PerfectYield => Stat::PerfectYield,
        Target::XpAll => Stat::XpGain,
        _ => Stat::MiningSpeed,
    };
    let (glyph, word) = match target {
        Target::Speed(_) => (blocks::stat_glyph(Stat::MiningSpeed), "Mining speed"),
        _ => (blocks::stat_glyph(stat), stat.name()),
    };
    Some((
        glyph,
        format!(
            "&{}+{:.0}% {word}",
            crate::stats::chat(stat).code(),
            amount * 100.0
        ),
    ))
}

/// The set tiers for a piece with `worn` pieces of its set on.
pub fn set_blocks_for(
    item_key: &str,
    section: Option<&crate::stats::SetSection>,
    worn: usize,
) -> Vec<Block> {
    match section {
        Some(s) => blocks::set_tiers(s, piece_line(item_key), worn),
        None => Vec::new(),
    }
}

/// The kind of block a break tool is faster on, in plain words for the tooltip.
fn breaks_word(class: terrane_core::registry::Tool) -> &'static str {
    use terrane_core::registry::Tool;
    match class {
        Tool::Pick => "stone",
        Tool::Axe => "wood",
        Tool::Shovel => "earth",
        Tool::Hoe => "crop",
        Tool::Hand => "any",
    }
}

#[cfg(test)]
mod tests {
    use super::super::item::Gear;
    use super::*;

    #[test]
    fn a_companion_shows_its_level_stats_and_perks() {
        let mut p = crate::gameplay::profile::Profile::new();
        let fox = Stack::Gear(Gear::new("orvale:ember_fox"));
        let c = content_for(&fox, None).unwrap();
        assert_eq!(c.footer, "UNCOMMON COMPANION");
        assert_eq!(c.stat_lines[0], (crate::stats::Stat::ForagingFortune, 3.0));
        assert!(
            matches!(&c.top[1], Block::Progress { label, .. } if label == "LEVEL 1"),
            "{:?}",
            c.top
        );
        assert!(
            c.blocks
                .iter()
                .any(|b| matches!(b, Block::Chips(ch) if ch[0].dim)),
            "a locked perk shows a dim chip"
        );
        assert_eq!(c.stat_max.len(), c.stat_lines.len());
        p.companions.insert(Gear::new("orvale:ember_fox")).unwrap();
        p.companions.set_xp(
            "orvale:ember_fox",
            crate::gameplay::companion::xp_for(50, crate::gameplay::rarity::Rarity::Uncommon),
        );
        let c = content_for(&fox, Some(&p)).unwrap();
        assert_eq!(c.stat_lines[0], (crate::stats::Stat::ForagingFortune, 35.0));
        assert!(c
            .blocks
            .iter()
            .all(|b| !matches!(b, Block::Chips(ch) if ch[0].dim && ch[0].glyph.is_some())));
        assert!(c.lore.is_some());
    }

    #[test]
    fn the_footer_is_rarity_then_kind_in_caps() {
        let dust = Stack::Material {
            key: "orvale:gem_dust",
            count: 3,
        };
        assert_eq!(content(&dust).unwrap().footer, "RARE MATERIAL");
        let axe = Stack::Gear(Gear::new("orvale:oak_axe"));
        assert_eq!(content(&axe).unwrap().footer, "COMMON AXE");
    }

    #[test]
    fn no_tooltip_shows_a_stack_count() {
        let log = Stack::Material {
            key: "orvale:oak_log",
            count: 64,
        };
        let c = content(&log).unwrap();
        let all = [
            vec![c.name.clone(), c.footer.clone()],
            c.lines.clone(),
            c.tags.clone(),
        ]
        .concat();
        assert!(all
            .iter()
            .all(|s| !s.contains("64") && !s.contains("stack")));
    }

    #[test]
    fn a_reforged_tool_puts_its_prefix_in_the_title() {
        let mut axe = Gear::new("orvale:oak_axe");
        axe.prefix = Some("orvale:swift");
        let c = content(&Stack::Gear(axe)).unwrap();
        assert_eq!(c.name, "Swift Oak Axe");
        assert!(!c.tags.iter().any(|t| t == "SWIFT"));
        assert_eq!(c.footer, "UNCOMMON AXE");
    }

    #[test]
    fn an_armour_piece_names_its_set_and_its_piece_stat() {
        let c = content(&Stack::Gear(Gear::new("orvale:glow_steel_helmet"))).unwrap();
        // The piece's own bonus is the 1PC tier, then the 2PC and 4PC rows: three tiers, none lit with nothing worn.
        let tiers: Vec<_> = c
            .set_blocks
            .iter()
            .filter_map(|b| match b {
                Block::Tier { label, on, .. } => Some((label.as_str(), *on)),
                _ => None,
            })
            .collect();
        assert_eq!(tiers, [("1PC", false), ("2PC", false), ("4PC", false)]);
        assert!(c.lines.iter().all(|l| !l.starts_with("Piece: ")));
        let set = c.set.expect("glow steel is a set");
        assert_eq!(set.name, "Glow Steel");
        assert_eq!(set.rows[0].pieces, 2);
        assert_eq!(set.rows[0].stat, crate::stats::Stat::PerfectYield);
        assert_eq!(set.rows[0].amount, 10.0);
        assert!(c.tags.iter().any(|t| t == "GLOW STEEL"));
    }

    #[test]
    fn a_swift_tool_shows_its_item_line_and_its_reforge_part() {
        let mut axe = Gear::new("orvale:oak_axe");
        axe.prefix = Some("orvale:swift");
        let c = content(&Stack::Gear(axe)).unwrap();
        let item = c
            .stat_parts
            .iter()
            .find(|part| part.source == crate::stats::Source::Item)
            .expect("the axe has an item line");
        let reforge = c
            .stat_parts
            .iter()
            .find(|part| part.source == crate::stats::Source::Reforge)
            .expect("a swift axe has a reforge part");
        assert_eq!(reforge.label, "Swift");
        assert!(reforge.value > 0.0 && reforge.value < item.value);
        let total = c
            .stat_lines
            .iter()
            .find(|(s, _)| *s == item.stat)
            .unwrap()
            .1;
        assert!((total - (item.value + reforge.value)).abs() < 1e-3);
    }
}

/// A sample tooltip with six stat lines and their breakdowns, for the HUD's side-by-side capture. It is not an item:
/// it shows the layout of a piece with many attributes. Each line's parts add up to its total.
pub fn sample_content() -> Content {
    use crate::stats::{Part, Source, Stat};
    let part = |stat: Stat, source: Source, value: f32, label: &str| Part {
        stat,
        source,
        value,
        label: label.to_string(),
    };
    let stat_lines = vec![
        (Stat::Strength, 75.0),
        (Stat::MiningSpeed, 3260.0),
        (Stat::CritChance, 5.0),
        (Stat::MiningFortune, 445.0),
        (Stat::Health, 150.0),
        (Stat::Intelligence, 110.0),
    ];
    let stat_parts = vec![
        part(Stat::Strength, Source::Base, 50.0, "base"),
        part(Stat::Strength, Source::Item, 15.0, "item"),
        part(Stat::Strength, Source::Reforge, 10.0, "Swift"),
        part(Stat::MiningSpeed, Source::Base, 2500.0, "base"),
        part(Stat::MiningSpeed, Source::Item, 500.0, "item"),
        part(Stat::MiningSpeed, Source::Reforge, 260.0, "Swift"),
        part(Stat::CritChance, Source::Base, 3.0, "base"),
        part(Stat::CritChance, Source::Reforge, 2.0, "Keen"),
        part(Stat::MiningFortune, Source::Base, 400.0, "base"),
        part(Stat::MiningFortune, Source::Item, 25.0, "item"),
        part(Stat::MiningFortune, Source::Reforge, 20.0, "Lucky"),
        part(Stat::Health, Source::Base, 100.0, "base"),
        part(Stat::Health, Source::Item, 50.0, "item"),
        part(Stat::Intelligence, Source::Base, 100.0, "base"),
        part(Stat::Intelligence, Source::Item, 10.0, "item"),
    ];
    Content {
        name: "Sample Tool".to_string(),
        lines: Vec::new(),
        stat_lines: stat_lines.into_iter().collect(),
        stat_parts,
        enchants: Vec::new(),
        set: None,
        tags: Vec::new(),
        footer: String::new(),
        gems: Vec::new(),
        ability: None,
        lore: None,
        top: Vec::new(),
        blocks: Vec::new(),
        set_blocks: Vec::new(),
        stat_max: Vec::new(),
        duration: None,
    }
}

#[cfg(test)]
mod section_tests {
    use super::super::item::Gear;
    use super::*;

    /// No item has gem sockets or lore yet (Nate, 10 Dec), and only the three top swords have an ability (12 Dec).
    #[test]
    fn no_item_has_sockets_or_lore_and_only_top_swords_have_abilities() {
        for def in super::data::ITEMS {
            let Some(c) = content(&Stack::Gear(Gear::new(def.key))) else {
                continue;
            };
            assert!(c.gems.is_empty() && c.lore.is_none());
            assert_eq!(
                c.ability.is_some(),
                crate::sword_ability::of(def.key).is_some(),
                "{}",
                def.key
            );
        }
        let c = content(&Stack::Gear(Gear::new("orvale:rime_sword"))).unwrap();
        let a = c.ability.unwrap();
        assert_eq!((a.mana, a.damage), (Some(70), Some(240.0)));
    }
}

#[cfg(test)]
mod sample_tests {
    use super::sample_content;

    /// Every sample stat's parts add up to its total, so the breakdown the HUD shows never disagrees with the total.
    #[test]
    fn sample_parts_add_up_to_each_total() {
        let c = sample_content();
        for (stat, total) in &c.stat_lines {
            let parts: f32 = c
                .stat_parts
                .iter()
                .filter(|p| p.stat == *stat)
                .map(|p| p.value)
                .sum();
            assert!(
                (parts - total).abs() < 1e-3,
                "{stat:?}: parts {parts} != total {total}"
            );
        }
        assert_eq!(c.stat_lines.len(), 6, "the sample shows six stat lines");
    }
}

#[cfg(test)]
mod wording_tests {
    use super::*;

    fn mat(key: &'static str) -> Content {
        content(&Stack::Material { key, count: 1 }).expect("material has a tip")
    }

    /// A tag says what a thing is: a dye is not "WOOL" and a fish is not "PEARL" (audit, 13 Dec).
    #[test]
    fn material_tags_name_the_thing() {
        assert_eq!(mat("orvale:red_dye").tags, ["DYE"]);
        assert_eq!(mat("orvale:cooked_venison").tags, ["FOOD"]);
        assert_eq!(mat("orvale:raw_carp").tags, ["FOOD"]);
        assert_eq!(mat("orvale:antler").tags, ["DROP"]);
        assert_eq!(mat("orvale:bone_meal").tags, ["FERTILIZER"]);
        assert_eq!(mat("orvale:fishing_rod").tags, ["TOOL"]);
        assert_eq!(mat("orvale:arrow").tags, ["AMMO"]);
        assert_eq!(mat("orvale:oak_log").tags, ["OAK"]);
    }

    #[test]
    fn spears_say_spear_and_bows_show_their_damage() {
        let spear = Stack::Gear(Gear::new("orvale:iron_spear"));
        assert_eq!(kind::line(&spear), "RARE SPEAR");
        let c = content(&spear).unwrap();
        assert!(c.lines.is_empty(), "{:?}", c.lines);
        let tip = super::material_lines("orvale:red_tipped_arrow");
        assert!(tip.iter().any(|l| l.contains("Red")), "{tip:?}");
        let bow = content(&Stack::Gear(Gear::new("orvale:oak_bow"))).unwrap();
        assert!(bow.tags.contains(&"RANGED".to_string()));
        assert!(
            bow.lines[0].contains("&f6&7, &f12&7, &f14"),
            "{:?}",
            bow.lines
        );
    }

    #[test]
    fn family_titles_read_like_the_item_names() {
        use super::super::talisman;
        for t in talisman::ALL.iter() {
            let blocks = blocks::talisman(t);
            let Some(Block::Title { text, .. }) = blocks.first() else {
                panic!("{} has no family title", t.key);
            };
            assert!(
                !text.contains("Crest Combat") && !text.contains("Sigil Speed"),
                "{text}"
            );
        }
    }
}

#[cfg(test)]
mod food_tests {
    use super::*;

    #[test]
    fn raw_and_cooked_food_have_a_line() {
        let raw = content(&Stack::Material {
            key: "orvale:raw_venison",
            count: 1,
        })
        .unwrap();
        let cooked = content(&Stack::Material {
            key: "orvale:cooked_carp",
            count: 1,
        })
        .unwrap();
        assert_eq!(raw.lines.len(), 1);
        assert_eq!(cooked.lines.len(), 1);
        assert!(cooked.lines[0].contains("Right click to eat."));
        assert!(!cooked.stat_lines.is_empty());
        assert_eq!(cooked.duration, Some(5));
        assert_eq!(raw.duration, None);
    }
}
