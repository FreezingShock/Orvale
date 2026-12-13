//! The rich sections of an item tooltip, as plain data: titled dividers, a level plate with its bar, cost cells, pips,
//! chips, hints, dye swatches and set tiers. `tip.rs` builds them from the item's data and the game's painter
//! (`orvale_game::hud_tip_blocks`) lays them out and draws them, so the text and rules are tested here without
//! graphics. A section exists only when the item has that data (Nate, 10 Dec).
//!
//! Text uses the chat colour tags of `chat_palette` (`&a`, `&7`); attribute words in it get their icon when drawn.

use crate::chat_palette::Chat;
use crate::theme::Rgb;

/// One drawn section.
#[derive(Clone, Debug, PartialEq)]
pub enum Block {
    /// A divider with a centred title between two diamonds, both in `rgb`: `-- * Night Watch * --`.
    Title { text: String, rgb: Rgb },
    /// Centred, wrapped tagged text.
    Text { text: String },
    /// A banner plate with caps text and a coloured outline: `LEVEL 18`.
    Plate { text: String, rgb: Rgb },
    /// The tooltip progress bar of Collections: a label plate over a slanted track with `have` and `need`. `need` 0 is
    /// a full bar.
    Progress {
        label: String,
        have: u64,
        need: u64,
        rgb: Rgb,
    },
    /// A progress bar, `frac` of 0 to 1, with its numbers centred on it.
    Bar { frac: f32, text: String, rgb: Rgb },
    /// A centred row of boxes, each a small label over an icon and a value.
    Cells(Vec<Cell>),
    /// `on` of `total` diamonds lit, with an optional caption to the right.
    Pips {
        on: u8,
        total: u8,
        caption: String,
        rgb: Rgb,
    },
    /// A centred, wrapping row of chips.
    Chips(Vec<Chip>),
    /// A dim centred line, optionally with a key cap before it: `[SHIFT] enchant details`.
    Hint { key: Option<String>, text: String },
    /// Dye swatches, the one at `me` outlined.
    Swatches { colours: Vec<Rgb>, me: usize },
    /// One tier of an armour set: its label (`1PC`), its bonus in tagged text and its icon. Lit when `on`.
    Tier {
        label: String,
        glyph: Option<&'static str>,
        text: String,
        on: bool,
        rgb: Rgb,
    },
}

/// One cost cell: `Mana` over the icon and `40`.
#[derive(Clone, Debug, PartialEq)]
pub struct Cell {
    pub label: String,
    pub glyph: &'static str,
    pub value: String,
    pub rgb: Rgb,
}

/// One chip: a short caps label, an optional icon before it, and the colour of both.
#[derive(Clone, Debug, PartialEq)]
pub struct Chip {
    pub text: String,
    pub glyph: Option<&'static str>,
    pub rgb: Rgb,
    /// Dark and dull: a locked or missing thing.
    pub dim: bool,
}

pub const GLYPH_CHECK: &str = "2714";
pub const GLYPH_LOCK: &str = "E066";
pub const GLYPH_MARKER: &str = "E067";

pub fn title(text: impl Into<String>, rgb: Rgb) -> Block {
    Block::Title {
        text: text.into(),
        rgb,
    }
}

pub fn text(text: impl Into<String>) -> Block {
    Block::Text { text: text.into() }
}

pub fn chip(text: impl Into<String>, glyph: Option<&'static str>, rgb: Rgb) -> Chip {
    Chip {
        text: text.into(),
        glyph,
        rgb,
        dim: false,
    }
}

pub fn dim_chip(text: impl Into<String>, glyph: Option<&'static str>) -> Chip {
    Chip {
        text: text.into(),
        glyph,
        rgb: Chat::DarkGray.rgb(),
        dim: true,
    }
}

pub fn hint(key: Option<&str>, text: impl Into<String>) -> Block {
    Block::Hint {
        key: key.map(str::to_string),
        text: text.into(),
    }
}

/// The glyph code for a stat's icon.
pub fn stat_glyph(stat: crate::stats::Stat) -> Option<&'static str> {
    crate::stats::ICONS
        .iter()
        .find(|(s, _)| *s == stat)
        .map(|(_, g)| *g)
}

/// A bonus as tagged text, coloured as its stat: `&a+10 Perfect Yield`. A negative amount is dark red.
pub fn stat_text(stat: crate::stats::Stat, amount: f32) -> String {
    let code = if amount < 0.0 {
        Chat::Red.code()
    } else {
        crate::stats::chat(stat).code()
    };
    format!(
        "&{code}{} {}",
        crate::stats::amount_text(stat, amount),
        stat.name()
    )
}

/// The companion's level banner: the Collections progress bar (label `LEVEL 24`, XP into the level over the XP it
/// needs) and what is left to the next level. `xp` is the companion's total XP.
pub fn companion_banner(comp: &super::companion::Companion, level: u32, xp: u64) -> Vec<Block> {
    use super::companion::{progress, MAX_LEVEL};
    let (lv, into, need) = progress(xp, comp.rarity);
    let lv = lv.max(level);
    let mut out = vec![Block::Progress {
        label: if lv >= MAX_LEVEL {
            "MAX LEVEL".to_string()
        } else {
            format!("LEVEL {lv}")
        },
        have: into,
        need,
        rgb: crate::theme::GLOW,
    }];
    if need > 0 {
        out.push(Block::Hint {
            key: None,
            text: format!("{} XP to level {}", group(need - into), lv + 1),
        });
    }
    out
}

/// A companion's perks, one titled section each: gold with its effect and an "Unlocked" chip, or dark grey with a lock
/// chip while its level is ahead. The last block says whether it is at the player's side.
pub fn companion_perks(
    comp: &super::companion::Companion,
    level: u32,
    at_side: bool,
) -> Vec<Block> {
    let mut out = Vec::new();
    for perk in comp.perks {
        let open = level >= perk.level;
        let effect = stat_text(perk.stat, perk.amount);
        if open {
            out.push(title(perk.name, Chat::Gold.rgb()));
            out.push(text(format!("&7Grants {effect}&7.")));
        } else {
            out.push(title(perk.name, Chat::DarkGray.rgb()));
            out.push(text(format!("&8Grants {}.", plain(&effect))));
            out.push(Block::Chips(vec![dim_chip(
                format!("Unlocks at Lv {}", perk.level),
                Some(GLYPH_LOCK),
            )]));
        }
    }
    out.push(Block::Chips(vec![if at_side {
        chip(
            "At your side, its stats count",
            Some(GLYPH_MARKER),
            Chat::Green.rgb(),
        )
    } else {
        dim_chip("Pick it in the Companions pen", None)
    }]));
    out
}

/// A tagged string with its colour codes removed.
pub fn plain(s: &str) -> String {
    crate::chat_palette::parse(s)
        .into_iter()
        .map(|r| r.text)
        .collect()
}

/// A number with thousands separators: `1,200`.
pub fn group(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// The reforge section: the prefix as a title in its grade's colour, the grade chip, what it changes, and its blurb.
pub fn reforge(prefix: &super::reforge::Prefix, parts: &[crate::stats::Part]) -> Vec<Block> {
    use super::rarity::Rarity;
    use super::reforge::Grade;
    let rgb = match prefix.grade {
        Grade::Common => Rarity::Common,
        Grade::Uncommon => Rarity::Uncommon,
        Grade::Rare => Rarity::Rare,
        Grade::Epic => Rarity::Epic,
        Grade::Legendary => Rarity::Legendary,
    }
    .colour();
    let mut out = vec![
        title(format!("Reforge: {}", prefix.name), rgb),
        Block::Chips(vec![chip(prefix.grade.name().to_uppercase(), None, rgb)]),
    ];
    let deltas: Vec<String> = parts
        .iter()
        .filter(|p| p.source == crate::stats::Source::Reforge)
        .map(|p| stat_text(p.stat, p.value))
        .collect();
    if !deltas.is_empty() {
        out.push(text(deltas.join("&7, ")));
    }
    out.push(text(format!("&8{}", prefix.blurb)));
    out
}

/// A family's display name, worded like the items in it: `crest_combat` reads "Combat Crest", `sigil_speed` "Speed
/// Sigil", `crest_general` "Hearth Crest" (the General crest is the Hearth Crest).
fn family_name(family: &str) -> String {
    let (rest, suffix) = match family.split_once('_') {
        Some(("crest", rest)) => (
            if rest == "general" { "hearth" } else { rest },
            Some("crest"),
        ),
        Some(("sigil", rest)) => (rest, Some("sigil")),
        _ => (family, None),
    };
    let mut out = String::new();
    for w in rest.split('_').chain(suffix) {
        if !out.is_empty() {
            out.push(' ');
        }
        let mut cs = w.chars();
        if let Some(f) = cs.next() {
            out.extend(f.to_uppercase());
            out.push_str(cs.as_str());
        }
    }
    out
}

/// A talisman's family section: the rank in pips, the one-line rule, and where it counts from.
pub fn talisman(t: &super::talisman::Talisman) -> Vec<Block> {
    let ranks = super::talisman::ALL
        .iter()
        .filter(|x| x.family == t.family)
        .count()
        .max(1) as u8;
    let name = family_name(&t.family);
    let green = Chat::Green.rgb();
    let mut out = vec![title(format!("Family: {name}"), Chat::Blue.rgb())];
    if ranks > 1 {
        out.push(Block::Pips {
            on: t.rank,
            total: ranks,
            caption: format!("Rank {} of {ranks}", t.rank),
            rgb: Chat::Blue.rgb(),
        });
    }
    out.push(text(if ranks > 1 {
        "&7Only your best rank in the family counts. A duplicate counts once."
    } else {
        "&7A duplicate counts once."
    }));
    out.push(title("Counts from", Chat::DarkGray.rgb()));
    out.push(Block::Chips(vec![
        chip("Pouch", Some(GLYPH_CHECK), green),
        chip("Pack", Some(GLYPH_CHECK), green),
        chip("Hand", Some(GLYPH_CHECK), green),
    ]));
    out
}

/// An enchanted book's section: what it goes on, and the hint.
pub fn book(fits: &[&'static str]) -> Vec<Block> {
    let mut out = Vec::new();
    if !fits.is_empty() {
        out.push(title("Goes on", Chat::Aqua.rgb()));
        out.push(Block::Chips(
            fits.iter()
                .map(|f| chip(f.to_uppercase(), None, Chat::Aqua.rgb()))
                .collect(),
        ));
    }
    out.push(hint(None, "Use it on a piece at an anvil"));
    out
}

/// The sixteen dye colours of beds and wool, (a different order from `dyes::COLOURS`: look a colour up by name in `DYE_NAMES`).
pub const DYE_RGB: [Rgb; 16] = [
    [240, 240, 240],
    [232, 154, 58],
    [200, 90, 216],
    [106, 168, 232],
    [232, 216, 74],
    [126, 208, 58],
    [232, 138, 176],
    [85, 90, 96],
    [154, 154, 160],
    [58, 160, 176],
    [138, 74, 208],
    [58, 80, 192],
    [122, 74, 42],
    [74, 122, 42],
    [216, 74, 74],
    [30, 30, 38],
];

/// The dye names in `DYE_RGB` order.
pub const DYE_NAMES: [&str; 16] = [
    "white",
    "orange",
    "magenta",
    "light_blue",
    "yellow",
    "lime",
    "pink",
    "gray",
    "light_gray",
    "cyan",
    "purple",
    "blue",
    "brown",
    "green",
    "red",
    "black",
];

/// A bed or wool block's section. `key` is the block key (`red_bed`, `red_wool`), None for neither.
pub fn bedding(key: &str) -> Vec<Block> {
    let (dye, bed) = match key
        .strip_suffix("_bed")
        .map(|d| (d, true))
        .or_else(|| key.strip_suffix("_wool").map(|d| (d, false)))
        .or_else(|| key.strip_suffix("_carpet").map(|d| (d, false)))
    {
        Some(x) => x,
        None => return Vec::new(),
    };
    let me = DYE_NAMES.iter().position(|d| *d == dye);
    let mut out = Vec::new();
    if key.ends_with("_carpet") {
        out.push(title("Made from", Chat::Aqua.rgb()));
        out.push(Block::Chips(vec![chip(
            format!("2 {} wool", dye.replace('_', " ")),
            None,
            me.map_or(Chat::Gray.rgb(), |i| DYE_RGB[i]),
        )]));
    } else if bed {
        out.push(title("Sleep", Chat::Aqua.rgb()));
        out.push(text(
            "&7Night only, after dusk.\n&7Sets your respawn point.\n&7Skips to morning.",
        ));
    } else {
        out.push(title("Made from", Chat::Aqua.rgb()));
        out.push(Block::Chips(vec![
            chip("Wool fibre", None, Chat::Gray.rgb()),
            chip(
                format!("{} dye", dye.replace('_', " ")),
                None,
                me.map_or(Chat::Gray.rgb(), |i| DYE_RGB[i]),
            ),
        ]));
    }
    if let Some(me) = me {
        out.push(title("Colours", Chat::DarkGray.rgb()));
        out.push(Block::Swatches {
            colours: DYE_RGB.to_vec(),
            me,
        });
    }
    if bed {
        out.push(hint(None, "Needs two free cells"));
    }
    out
}

/// A station block's section: one titled job each, and the use hint.
pub fn station(key: &str) -> Vec<Block> {
    let gold = Chat::Gold.rgb();
    let purple = Chat::LightPurple.rgb();
    let mut out = match key {
        "crafting_table" => vec![
            title("Workbench", gold),
            text("&7Opens the Workbench page with the full recipe grid."),
        ],
        "anvil" | "anvil_z" => vec![
            title("Reforge", purple),
            text("&7Re-roll a piece's &dprefix&7 for materials."),
            title("Combine", purple),
            text("&7Merge two pieces, or bind a &dbook&7 onto gear."),
        ],
        "enchanting_table" => vec![
            title("Enchant", purple),
            text("&7Spend &dEnchanting&7 XP to write enchants onto gear. A higher skill opens higher levels, and gives a chance of a &asurge&7."),
        ],
        _ => return Vec::new(),
    };
    out.push(hint(Some("RIGHT CLICK"), "to use"));
    out
}

/// The set tiers as three rows: 1PC (the piece's own stat, so each worn piece adds one), 2PC and 4PC. `worn` is how
/// many pieces of the set the player wears (0 when unknown); `piece_line` is this piece's own bonus.
pub fn set_tiers(
    section: &crate::stats::SetSection,
    piece_line: Option<(Option<&'static str>, String)>,
    worn: usize,
) -> Vec<Block> {
    let rgb = crate::stats::set_colour(section.key);
    let mut out = vec![title(
        format!("{} Set  {worn}/{}", section.name, crate::stats::SET_PIECES),
        rgb,
    )];
    let has_piece = piece_line.is_some();
    if let Some((glyph, text)) = piece_line {
        out.push(Block::Tier {
            label: "1PC".into(),
            glyph,
            text,
            on: worn >= 1,
            rgb,
        });
    }
    for row in section.rows {
        out.push(Block::Tier {
            label: format!("{}PC", row.pieces),
            glyph: stat_glyph(row.stat),
            text: stat_text(row.stat, row.amount),
            on: worn >= usize::from(row.pieces),
            rgb,
        });
    }
    if has_piece {
        out.push(hint(None, "Each worn piece adds its own 1PC stat"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn group_puts_commas_in() {
        assert_eq!(group(0), "0");
        assert_eq!(group(999), "999");
        assert_eq!(group(1200), "1,200");
        assert_eq!(group(12_345_678), "12,345,678");
    }

    #[test]
    fn dyes_line_up() {
        assert_eq!(DYE_RGB.len(), DYE_NAMES.len());
        assert!(!bedding("red_bed").is_empty());
        assert!(!bedding("red_wool").is_empty());
        assert!(bedding("stone").is_empty());
    }

    #[test]
    fn stations_have_a_hint() {
        for k in ["crafting_table", "anvil", "enchanting_table"] {
            assert!(matches!(station(k).last(), Some(Block::Hint { .. })), "{k}");
        }
        assert!(station("stone").is_empty());
    }

    #[test]
    fn plain_strips_codes() {
        assert_eq!(plain("&a+10 &7Speed"), "+10 Speed");
    }
}
