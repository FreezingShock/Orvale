//! Orvale Codex data export: `cargo run -p orvale_core --bin codexdump > codex.json`.
//! Dumps what the Codex artifact shows straight from the game tables, so the page matches the game: the chat
//! palette, rarities, attributes and their icons, every icon glyph and where it is used, armour sets, and every
//! creative item with its real tooltip content and its model pieces.
use orvale_core::chat_palette;
use orvale_core::gameplay::{creative, rarity, sets, tip};
use orvale_core::glyphs::{self, GLYPHS};
use orvale_core::item_look;
use orvale_core::stats::{self, REGISTRY};

fn s(t: &str) -> String {
    let mut o = String::from("\"");
    for c in t.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}
fn hex(c: [u8; 3]) -> String {
    format!("\"#{:02X}{:02X}{:02X}\"", c[0], c[1], c[2])
}
fn f(v: f32) -> String {
    let r = (v * 1000.0).round() / 1000.0;
    format!("{}", r)
}
fn arr(v: Vec<String>) -> String {
    format!("[{}]", v.join(","))
}

fn main() {
    let mut out = Vec::new();
    out.push(format!(
        "\"palette\":{}",
        arr(chat_palette::ALL
            .iter()
            .map(|k| format!(
                "{{\"code\":\"{}\",\"name\":{},\"hex\":{}}}",
                k.code(),
                s(k.name()),
                hex(k.rgb())
            ))
            .collect())
    ));
    use rarity::Rarity::*;
    out.push(format!(
        "\"rarities\":{}",
        arr([Common, Uncommon, Rare, Epic, Legendary, Mythic, Divine]
            .iter()
            .map(|r| format!("{{\"name\":{},\"hex\":{}}}", s(r.name()), hex(r.colour())))
            .collect())
    ));
    let icon_of = |st: stats::Stat| {
        stats::ICONS
            .iter()
            .find(|(x, _)| *x == st)
            .map(|(_, c)| *c)
            .unwrap_or("")
    };
    out.push(format!(
        "\"stats\":{}",
        arr(REGISTRY
            .iter()
            .map(|i| format!(
                "{{\"key\":\"{:?}\",\"name\":{},\"group\":\"{:?}\",\"text\":{},\"keep\":{},\"icon\":\"{}\",\"hex\":{}}}",
                i.stat, s(i.name), i.group, s(i.text), s(i.keep), icon_of(i.stat), hex(stats::colour(i.stat))
            ))
            .collect())
    ));
    // Where each glyph is hooked up in the game, and in which colour (None = drawn in its own art colour or not yet).
    // tools/codex/build.py adds any other code literal it finds in the game source, so new uses still show up.
    use orvale_core::chat_palette::Chat;
    use orvale_core::gameplay::talisman::CrestOf;
    let mut uses: Vec<(String, String, Option<[u8; 3]>)> = Vec::new();
    for i in REGISTRY {
        uses.push((
            icon_of(i.stat).into(),
            format!("Attribute: {}", i.name),
            Some(stats::colour(i.stat)),
        ));
    }
    let crests = [
        (CrestOf::Combat, "Combat", "skill_combat"),
        (CrestOf::Farming, "Farming", "skill_farming"),
        (CrestOf::Fishing, "Fishing", "skill_fishing"),
        (CrestOf::Mining, "Mining", "skill_mining"),
        (CrestOf::Foraging, "Foraging", "skill_foraging"),
        (CrestOf::General, "General", "skill_general"),
    ];
    let code_of = |g: &glyphs::Glyph| {
        GLYPHS
            .iter()
            .find(|(_, _, x)| *x == *g)
            .map(|(c, _, _)| c.to_string())
    };
    for (cr, n, k) in crests {
        if let Some(c) = glyphs::skill_glyph(k).and_then(code_of) {
            uses.push((
                c,
                format!("Skill tile and Collections category: {}", n),
                Some(cr.colour()),
            ));
        }
        uses.push((
            cr.glyph().into(),
            format!("Talisman crest face: {} Crest", n),
            Some(cr.colour()),
        ));
    }
    // Not profile skills yet; the Hearthbook colours them itself (menu/book.rs glyph_hue).
    for (k, n, col) in [
        ("skill_enchanting", "Enchanting", Chat::LightPurple),
        ("skill_carpentry", "Carpentry", Chat::Blue),
        ("skill_special", "Special", Chat::Gold),
    ] {
        if let Some(c) = glyphs::skill_glyph(k).and_then(code_of) {
            uses.push((
                c,
                format!("Skill tile and Collections category: {}", n),
                Some(col.rgb()),
            ));
        }
    }
    // Glyphs added 11 Dec: designed for these places; "(planned)" until the screen draws them.
    for (c, w) in [
        ("E02F", "Experience lines and bars (planned)"),
        ("E030", "Experience orb (planned)"),
        ("E032", "Armour slot: helmet (planned)"),
        ("E033", "Armour slot: chestplate (planned)"),
        ("E034", "Armour slot: leggings (planned)"),
        ("E035", "Armour slot: boots (planned)"),
        ("E036", "Equipment slot: necklace (planned)"),
        ("E037", "Equipment slot: cloak (planned)"),
        ("E038", "Equipment slot: belt (planned)"),
        ("E039", "Equipment slot: gloves (planned)"),
        ("E03A", "Hearthbook: Skills (planned)"),
        ("E03B", "Hearthbook: Collections (planned)"),
        ("E03C", "Hearthbook: Recipe Book (planned)"),
        ("E03D", "Hearthbook: Hearth Level (planned)"),
        ("E03E", "Hearthbook: Quests (planned)"),
        ("E03F", "Hearthbook: Calendar (planned)"),
        ("E040", "Hearthbook: Storage (planned)"),
        ("E041", "Hearthbook: Companions (planned)"),
        ("E042", "Hearthbook: Talismans (planned)"),
        ("E043", "Hearthbook: Workbench (planned)"),
        ("E044", "Hearthbook: Heirlooms (removed 12 Dec)"),
        ("E045", "Hearthbook: Options (planned)"),
        ("E046", "Hearthbook: Resume (planned)"),
        ("E067", "Hearthbook: Map"),
    ] {
        uses.push((c.into(), w.into(), None));
    }
    out.push(format!(
        "\"glyphs\":{}",
        arr(GLYPHS
            .iter()
            .map(|(c, n, rows)| {
                let u: Vec<String> = uses
                    .iter()
                    .filter(|(x, _, _)| x == c)
                    .map(|(_, w, col)| {
                        format!(
                            "{{\"w\":{},\"c\":{}}}",
                            s(w),
                            col.map_or("null".into(), hex)
                        )
                    })
                    .collect();
                format!(
                    "{{\"code\":\"{}\",\"name\":{},\"rows\":{},\"uses\":{}}}",
                    c,
                    s(n),
                    arr(rows.iter().map(|r| s(r)).collect()),
                    arr(u)
                )
            })
            .collect())
    ));
    out.push(format!(
        "\"sets\":{}",
        arr(sets::SETS
            .iter()
            .map(|st| format!(
                "{{\"key\":{},\"name\":{},\"tier\":{},\"bonus\":{},\"rows\":{}}}",
                s(st.key),
                s(st.name),
                st.tier,
                s(st.bonus_text),
                arr(stats::set_rows(st.key)
                    .iter()
                    .map(|r| format!(
                        "{{\"pieces\":{},\"stat\":\"{:?}\",\"amount\":{}}}",
                        r.pieces,
                        r.stat,
                        f(r.amount)
                    ))
                    .collect())
            ))
            .collect())
    ));
    let mut items = Vec::new();
    for l in creative::by_id() {
        let Some(stack) = creative::stack_for(&l.id, 1) else {
            continue;
        };
        let r = rarity::of(&stack);
        let look = item_look::of(&stack);
        let pieces = arr(look
            .pieces
            .iter()
            .map(|p| {
                format!(
                    "[{},{},{},{},{},{},{},{}]",
                    f(p.min[0]),
                    f(p.min[1]),
                    f(p.min[2]),
                    f(p.max[0]),
                    f(p.max[1]),
                    f(p.max[2]),
                    hex(p.rgb),
                    if p.glow { 1 } else { 0 }
                )
            })
            .collect());
        let tipj = match tip::content(&stack) {
            Some(c) => format!(
                "{{\"name\":{},\"lines\":{},\"stats\":{},\"parts\":{},\"set\":{},\"tags\":{},\"footer\":{}}}",
                s(&c.name),
                arr(c.lines.iter().map(|x| s(x)).collect()),
                arr(c.stat_lines.iter().map(|(st, v)| format!("[\"{:?}\",{}]", st, f(*v))).collect()),
                arr(c.stat_parts
                    .iter()
                    .map(|p| format!("[\"{:?}\",\"{:?}\",{},{}]", p.stat, p.source, f(p.value), s(&p.label)))
                    .collect()),
                c.set.map_or("null".into(), |x| s(x.key)),
                arr(c.tags.iter().map(|x| s(x)).collect()),
                s(&c.footer)
            ),
            None => "null".into(),
        };
        items.push(format!(
            "{{\"id\":{},\"name\":{},\"cat\":\"{:?}\",\"rarity\":{},\"form\":\"{:?}\",\"glow\":{},\"pieces\":{},\"tip\":{}}}",
            s(&l.id), s(&l.name), l.category, s(r.name()), look.form, hex(look.glow), pieces, tipj
        ));
    }
    out.push(format!("\"items\":[{}]", items.join(",\n")));
    println!("{{{}}}", out.join(",\n"));
}
