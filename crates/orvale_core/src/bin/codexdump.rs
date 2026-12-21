//! Orvale Codex data export: `cargo run -p orvale_core --bin codexdump > codex.json`.
//! Dumps what the Codex artifact shows straight from the game tables, so the page matches the game: the chat
//! palette, rarities, attributes and their icons, every icon glyph and where it is used, armour sets, and every
//! creative item with its real tooltip content and its model pieces.
use orvale_core::chat_palette;
use orvale_core::gameplay::action::Action;
use orvale_core::gameplay::inventory::Stack;
use orvale_core::gameplay::item::{self, Armour, Layer};
use orvale_core::gameplay::tip_blocks::{self, Block};
use orvale_core::gameplay::{
    companion, creative, enchant, equipment, rarity, recipe, reforge, sets, smelting, talisman, tip,
};
use orvale_core::glyphs::{self, GLYPHS};
use orvale_core::hub::viewer;
use orvale_core::item_look;
use orvale_core::stats::{self, REGISTRY};
use terrane_core::registry::Tool;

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

fn opt_s(v: &Option<String>) -> String {
    v.as_ref().map_or("null".into(), |x| s(x))
}
fn chip_json(c: &tip_blocks::Chip) -> String {
    format!(
        "{{\"t\":{},\"g\":{},\"c\":{},\"dim\":{}}}",
        s(&c.text),
        c.glyph.map_or("null".into(), s),
        hex(c.rgb),
        c.dim
    )
}
/// One tooltip section, tagged by kind, so the Codex draws the game's own blocks.
fn block_json(b: &Block) -> String {
    match b {
        Block::Title { text, rgb } => {
            format!("{{\"k\":\"title\",\"t\":{},\"c\":{}}}", s(text), hex(*rgb))
        }
        Block::Text { text } => format!("{{\"k\":\"text\",\"t\":{}}}", s(text)),
        Block::Plate { text, rgb } => {
            format!("{{\"k\":\"plate\",\"t\":{},\"c\":{}}}", s(text), hex(*rgb))
        }
        Block::Progress {
            label,
            have,
            need,
            rgb,
        } => format!(
            "{{\"k\":\"progress\",\"t\":{},\"have\":{},\"need\":{},\"c\":{}}}",
            s(label),
            have,
            need,
            hex(*rgb)
        ),
        Block::Bar { frac, text, rgb } => {
            format!(
                "{{\"k\":\"bar\",\"f\":{},\"t\":{},\"c\":{}}}",
                f(*frac),
                s(text),
                hex(*rgb)
            )
        }
        Block::Cells(cells) => format!(
            "{{\"k\":\"cells\",\"cells\":{}}}",
            arr(cells
                .iter()
                .map(|c| format!(
                    "{{\"l\":{},\"g\":{},\"v\":{},\"c\":{}}}",
                    s(&c.label),
                    s(c.glyph),
                    s(&c.value),
                    hex(c.rgb)
                ))
                .collect())
        ),
        Block::Pips {
            on,
            total,
            caption,
            rgb,
        } => format!(
            "{{\"k\":\"pips\",\"on\":{},\"n\":{},\"t\":{},\"c\":{}}}",
            on,
            total,
            s(caption),
            hex(*rgb)
        ),
        Block::Chips(cs) => format!(
            "{{\"k\":\"chips\",\"chips\":{}}}",
            arr(cs.iter().map(chip_json).collect())
        ),
        Block::Hint { key, text } => format!(
            "{{\"k\":\"hint\",\"key\":{},\"t\":{}}}",
            opt_s(key),
            s(text)
        ),
        Block::Swatches { colours, me } => format!(
            "{{\"k\":\"swatches\",\"cs\":{},\"me\":{}}}",
            arr(colours.iter().map(|c| hex(*c)).collect()),
            me
        ),
        Block::Tier {
            label,
            glyph,
            text,
            on,
            rgb,
        } => format!(
            "{{\"k\":\"tier\",\"l\":{},\"g\":{},\"t\":{},\"on\":{},\"c\":{}}}",
            s(label),
            glyph.map_or("null".into(), s),
            s(text),
            on,
            hex(*rgb)
        ),
    }
}
fn blocks_json(v: &[Block]) -> String {
    arr(v.iter().map(block_json).collect())
}
/// A stack's tooltip content, every section the game draws.
fn tip_json(stack: &Stack) -> String {
    let Some(c) = tip::content(stack) else {
        return "null".into();
    };
    let ab = c.ability.as_ref().map_or("null".into(), |a| {
        format!(
            "{{\"name\":{},\"trigger\":{},\"text\":{},\"cd\":{},\"cost\":{},\"dmg\":{},\"icon\":{}}}",
            s(&a.name),
            s(&a.trigger),
            s(&a.text),
            a.cooldown_s.map_or("null".into(), f),
            a.mana.map_or("null".into(), |m| m.to_string()),
            a.damage.map_or("null".into(), f),
            a.icon.as_ref().map_or("null".into(), |(g, c)| format!("[{},{}]", s(g), hex(*c)))
        )
    });
    format!(
        "{{\"name\":{},\"lines\":{},\"stats\":{},\"parts\":{},\"set\":{},\"tags\":{},\"footer\":{},\"ench\":{},\"gems\":{},\"ab\":{},\"lore\":{},\"top\":{},\"blocks\":{},\"tiers\":{},\"max\":{}}}",
        s(&c.name),
        arr(c.lines.iter().map(|x| s(x)).collect()),
        arr(c.stat_lines.iter().map(|(st, v)| format!("[\"{:?}\",{}]", st, f(*v))).collect()),
        arr(c.stat_parts
            .iter()
            .map(|p| format!("[\"{:?}\",\"{:?}\",{},{}]", p.stat, p.source, f(p.value), s(&p.label)))
            .collect()),
        c.set.map_or("null".into(), |x| s(x.key)),
        arr(c.tags.iter().map(|x| s(x)).collect()),
        s(&c.footer),
        arr(c.enchants
            .iter()
            .map(|e| format!(
                "{{\"n\":{},\"c\":{},\"b\":{},\"l\":{},\"r\":{},\"t\":{},\"k\":\"{:?}\",\"ln\":{},\"pk\":{}}}",
                s(&e.name), hex(e.name_rgb), e.bold, s(&e.level), s(e.rarity.name()), s(&e.text), e.kind, e.level_n, e.peak
            ))
            .collect()),
        arr(c.gems.iter().map(|g| g.map_or("null".into(), hex)).collect()),
        ab,
        opt_s(&c.lore),
        blocks_json(&c.top),
        blocks_json(&c.blocks),
        blocks_json(&c.set_blocks),
        arr(c.stat_max.iter().map(|(st, v)| format!("[\"{:?}\",{}]", st, f(*v))).collect())
    )
}
/// A sample layer for an enchant fit, so per-level text names the right stat.
fn fit_layer(fit: enchant::Fit) -> Layer {
    use enchant::Fit::*;
    match fit {
        Sword => Layer::Tool(Action::Fight),
        Pickaxe | AnyTool => Layer::Break(Tool::Pick),
        Axe => Layer::Break(Tool::Axe),
        Shovel => Layer::Break(Tool::Shovel),
        Hoe => Layer::Break(Tool::Hoe),
        Helmet | AnyArmour => Layer::Armour(Armour::Helmet),
        Chestplate => Layer::Armour(Armour::Chestplate),
        Leggings => Layer::Armour(Armour::Leggings),
        Boots => Layer::Armour(Armour::Boots),
        Gloves | Trinket => Layer::Accessory(item::Trinket::Gloves),
    }
}
fn stats_arr(v: &[(stats::Stat, f32)]) -> String {
    arr(v
        .iter()
        .map(|(st, x)| format!("[\"{:?}\",{}]", st, f(*x)))
        .collect())
}
fn costs(v: &[(&str, u32)]) -> String {
    arr(v.iter().map(|(k, n)| format!("[{},{}]", s(k), n)).collect())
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
        ("E041", "Hearthbook: Companions"),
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

    out.push(format!(
        "\"enchants\":{}",
        arr(enchant::ENCHANTS
            .iter()
            .map(|e| {
                let lay = fit_layer(e.fits[0]);
                let lv: Vec<String> = (1..=e.peak())
                    .map(|l| format!(
                        "{{\"l\":{},\"num\":{},\"r\":{},\"t\":{},\"needs\":{},\"cost\":{},\"xp\":{}}}",
                        l,
                        s(&enchant::roman(l)),
                        s(enchant::level_rarity(e, l).name()),
                        s(&e.text(l, lay)),
                        if l <= e.max { e.level_needs(l).to_string() } else { "null".into() },
                        costs(&enchant::cost(e, l)),
                        enchant::base_xp(e, l)
                    ))
                    .collect();
                format!(
                    "{{\"key\":{},\"name\":{},\"kind\":\"{:?}\",\"c\":{},\"fits\":{},\"max\":{},\"peak\":{},\"group\":{},\"unlock\":{},\"blurb\":{},\"levels\":{}}}",
                    s(e.key), s(e.name), e.kind, hex(enchant::name_rgb(e.kind)),
                    arr(e.fits.iter().map(|x| format!("\"{:?}\"", x)).collect()),
                    e.max, e.peak(), e.group.map_or("null".into(), s), e.unlock, s(e.blurb), arr(lv)
                )
            })
            .collect())
    ));
    out.push(format!(
        "\"prefixes\":{}",
        arr(orvale_core::gameplay::data::PREFIXES
            .iter()
            .map(|p| {
                let kind = match p.kind {
                    reforge::PrefixKind::ToolSpeed => "{\"k\":\"speed\"}".to_string(),
                    reforge::PrefixKind::PerfectChance => "{\"k\":\"perfect\"}".to_string(),
                    reforge::PrefixKind::Attribute { categories, bonuses } => format!(
                        "{{\"k\":\"attr\",\"cats\":{},\"bon\":{}}}",
                        arr(categories.iter().map(|c| format!("\"{:?}\"", c)).collect()),
                        arr(bonuses
                            .iter()
                            .map(|b| format!(
                                "[\"{:?}\",{}]",
                                b.stat,
                                arr(b.by_rarity.iter().map(|x| f(*x)).collect())
                            ))
                            .collect())
                    ),
                };
                format!(
                    "{{\"key\":{},\"name\":{},\"grade\":{},\"w\":{},\"blurb\":{},\"kind\":{},\"t1\":{},\"t3\":{}}}",
                    s(p.key), s(p.name), s(p.grade.name()), p.weight, s(p.blurb), kind, f(p.tier1), f(p.tier3)
                )
            })
            .collect())
    ));
    out.push(format!(
        "\"talismans\":{}",
        arr(talisman::ALL
            .iter()
            .map(|t| format!(
                "{{\"key\":{},\"fam\":{},\"rank\":{},\"r\":{},\"stats\":{},\"lore\":{}}}",
                s(t.key),
                s(t.family),
                t.rank,
                s(t.rarity.name()),
                stats_arr(t.stats),
                s(t.lore)
            ))
            .collect())
    ));
    out.push(format!(
        "\"equipment\":{}",
        arr(equipment::ALL
            .iter()
            .map(|e| format!(
                "{{\"key\":{},\"slot\":\"{:?}\",\"tier\":{},\"stats\":{},\"lore\":{}}}",
                s(e.key),
                e.slot,
                e.tier,
                stats_arr(e.stats),
                s(e.lore)
            ))
            .collect())
    ));
    out.push(format!(
        "\"companions\":{}",
        arr(companion::ALL
            .iter()
            .map(|c| format!(
                "{{\"key\":{},\"name\":{},\"skill\":\"{:?}\",\"r\":{},\"critter\":\"{:?}\",\"stats\":{},\"perks\":{},\"lore\":{},\"maxl\":{}}}",
                s(c.key), s(companion::name(c)), c.skill, s(c.rarity.name()), c.critter,
                arr(c.stats.iter().map(|(st, a, b)| format!("[\"{:?}\",{},{}]", st, f(*a), f(*b))).collect()),
                arr(c.perks
                    .iter()
                    .map(|p| format!("{{\"l\":{},\"n\":{},\"s\":\"{:?}\",\"a\":{}}}", p.level, s(p.name), p.stat, f(p.amount)))
                    .collect()),
                s(c.lore),
                companion::MAX_LEVEL
            ))
            .collect())
    ));
    // Sample pieces with enchants and a prefix, so the Codex shows the enchant block and the reforge section.
    let mut demos = Vec::new();
    for (id, pre, ench) in [
        (
            "orvale:verdant_sword",
            Some("orvale:vesper"),
            &[
                ("orvale:keenedge", 6u8),
                ("orvale:kingsbane", 4),
                ("orvale:bloodpact", 3),
            ][..],
        ),
        (
            "orvale:azure_chestplate",
            None,
            &[("orvale:bulwark", 5), ("orvale:sanctum", 2)][..],
        ),
        (
            "orvale:rime_pickaxe",
            None,
            &[("orvale:swiftdelve", 5), ("orvale:insight", 3)][..],
        ),
    ] {
        let Some(Stack::Gear(mut g)) = creative::stack_for(id, 1) else {
            continue;
        };
        if let Some(p) = pre.and_then(reforge_key) {
            g.prefix = Some(p);
        }
        for (k, l) in ench {
            enchant::force(&mut g, k, *l);
        }
        enchant::sort(&mut g);
        if g.enchants.is_empty() && g.prefix.is_none() {
            continue;
        }
        let st = Stack::Gear(g);
        demos.push(format!(
            "{{\"id\":{},\"r\":{},\"tip\":{}}}",
            s(id),
            s(rarity::of(&st).name()),
            tip_json(&st)
        ));
    }
    out.push(format!("\"demos\":{}", arr(demos)));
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
        let tipj = tip_json(&stack);
        items.push(format!(
            "{{\"id\":{},\"name\":{},\"cat\":\"{:?}\",\"rarity\":{},\"form\":\"{:?}\",\"glow\":{},\"pieces\":{},\"tip\":{}}}",
            s(&l.id), s(&l.name), l.category, s(r.name()), look.form, hex(look.glow), pieces, tipj
        ));
    }
    // Recipes, smelts and alloys, for the website's item pages (tools/site).
    let recipes = recipe::list().iter().map(|r| {
        let (key, count) = match r.makes {
            recipe::Makes::Gear(key) => (key, 1),
            recipe::Makes::Items { key, count } => (key, count),
        };
        let inputs = r
            .ingredients
            .iter()
            .map(|(k, n)| format!("[{},{},{}]", s(k), n, s(&viewer::name_of(k))))
            .collect();
        let pack = recipe::fits_pack(r);
        format!("[{},{count},{},{pack},{}]", s(key), arr(inputs), s(r.name))
    });
    out.push(format!("\"recipes\":{}", arr(recipes.collect())));
    let smelts = smelting::SMELTS
        .iter()
        .map(|m| format!("[{},{},{}]", s(m.input), s(m.output), m.ticks));
    out.push(format!("\"smelts\":{}", arr(smelts.collect())));
    let alloys = smelting::ALLOYS
        .iter()
        .chain(smelting::TOP_ALLOYS)
        .map(|a| {
            let fuel = a.fuel.map_or("null".into(), s);
            format!("[{},{},{},{fuel}]", costs(a.inputs), s(a.output), a.ticks)
        });
    out.push(format!("\"alloys\":{}", arr(alloys.collect())));
    out.push(format!("\"items\":[{}]", items.join(",\n")));
    println!("{{{}}}", out.join(",\n"));
}

fn reforge_key(k: &str) -> Option<&'static str> {
    orvale_core::gameplay::data::PREFIXES
        .iter()
        .find(|p| p.key == k)
        .map(|p| p.key)
}
