//! What an item's tooltip says: its name, its lines, its tags and its footer (the rarity and the kind, in caps).
//! Pure text, so the HUD draws it (`terrane_app`) and the tests check it here. A tooltip shows no stack count.

use super::data;
use super::inventory::Stack;
use super::item::{Gear, Layer};
use super::kind;
use super::recipe;

/// What a tooltip says about one stack: its name, its lines, its tags, and its footer.
pub struct Content {
    pub name: String,
    pub lines: Vec<String>,
    /// Stat lines, each with its icon. Drawn before `lines`.
    pub stat_lines: Vec<(crate::stats::Stat, f32)>,
    /// The armour set section: its name, colour and the bonus rows. None for gear outside a set.
    pub set: Option<crate::stats::SetSection>,
    /// Small tags above the footer. Each has its text and whether it is a highlight (drawn in the rarity colour).
    pub tags: Vec<String>,
    /// The bottom line: rarity and kind, in caps.
    pub footer: String,
}

/// The content of a stack's tooltip. Pure, so it can be tested.
pub fn content(stack: &Stack) -> Option<Content> {
    let footer = kind::line(stack);
    match stack {
        Stack::Material { key, .. } => {
            // A material has a family tag. A block item has none, but still needs a name.
            let (name, tags) = match data::material(key) {
                Some(m) => (m.name.to_string(), vec![m.family.name().to_uppercase()]),
                None => (recipe::kind_name(key), Vec::new()),
            };
            Some(Content {
                name,
                lines: Vec::new(),
                stat_lines: Vec::new(),
                set: None,
                tags,
                footer,
            })
        }
        Stack::Gear(gear) => gear_content(gear, footer),
    }
}

fn gear_content(gear: &Gear, footer: String) -> Option<Content> {
    let def = gear.def()?;
    let mut lines = Vec::new();
    if def.power > 0.0 {
        lines.push(format!("Power {:.1}", def.power));
    }
    // Stat lines first, each with its icon, as the Your Profile page shows them.
    let stat_lines = crate::stats::gear_lines(gear);
    // Tags are the extra labels under the header. The header keeps only the rarity and the type, so no tier tag.
    let mut tags = Vec::new();
    if let Layer::Tool(action) = def.layer {
        tags.push(action.name().to_uppercase());
    }
    if let Layer::Break(class) = def.layer {
        let speed = crate::breaking::SPEED_PER_TIER * f32::from(def.tier);
        lines.push(format!(
            "Faster on {} blocks: {speed:.0}x",
            breaks_word(class)
        ));
        tags.push(breaks_word(class).to_uppercase());
    }
    let set = crate::stats::set_section(def.key);
    if let Some(section) = &set {
        if let Some(effect) = super::sets::piece_effect(def.key) {
            lines.push(format!("Piece: {}", effect_text(effect)));
        }
        tags.push(section.name.to_uppercase());
    }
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
        set,
        tags,
        footer,
    })
}

/// A flat effect in plain words: "3% Perfect chance". Used for armour piece lines.
fn effect_text(effect: super::effect::Effect) -> String {
    use super::effect::{Effect, Target};
    match effect {
        Effect::Flat { target, amount } => {
            let what = match target {
                Target::PerfectChance => "Perfect chance".to_string(),
                Target::PerfectYield => "Perfect yield".to_string(),
                Target::XpAll => "XP to every skill".to_string(),
                Target::Speed(action) => format!("{} speed", action.name()),
                _ => "stat".to_string(),
            };
            format!("{:.0}% {what}", amount * 100.0)
        }
        _ => String::new(),
    }
}

/// The kind of block a break tool is faster on, in plain words for the tooltip.
fn breaks_word(class: terrane_core::registry::Tool) -> &'static str {
    use terrane_core::registry::Tool;
    match class {
        Tool::Pick => "stone",
        Tool::Axe => "wood",
        Tool::Shovel => "earth",
        Tool::Hand => "any",
    }
}

#[cfg(test)]
mod tests {
    use super::super::item::Gear;
    use super::*;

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
        assert!(
            c.lines.iter().any(|l| l.starts_with("Piece: ")),
            "{:?}",
            c.lines
        );
        let set = c.set.expect("glow steel is a set");
        assert_eq!(set.name, "Glow Steel");
        assert_eq!(set.rows[0].pieces, 2);
        assert_eq!(set.rows[0].stat, crate::stats::Stat::PerfectYield);
        assert_eq!(set.rows[0].amount, 10.0);
        assert!(c.tags.iter().any(|t| t == "GLOW STEEL"));
    }
}
