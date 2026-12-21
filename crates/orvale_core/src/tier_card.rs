//! The collection level-up card: what it says and when each part of it moves. A tier claimed on a collection
//! (see `gameplay::collection`) makes one `Unlock` (its item, its tier, the permanent buffs and the recipes the
//! tier grants), and the `Queue` shows them one at a time. `timeline` says how far each part has come at one
//! moment, and `spark` places a particle, so the drawing in `orvale_game` holds no timing of its own.
//! The look is in `docs/game/TOASTS.md`. No graphics here.
use crate::chat_palette::Chat;
use crate::gameplay::collection::{ladder_for, rewards_at, Reward, MINING_ITEMS, SKILL_ITEMS};
use crate::stats::Stat;
use crate::theme::Rgb;

/// Seconds the wind-up takes: a light line grows from the middle of the plate.
pub const WINDUP: f32 = 0.30;
/// Seconds the plate takes to unfold from the line to its full height.
pub const UNFOLD: f32 = 0.34;
/// Seconds the title and the pips take once the plate is open.
pub const TITLE: f32 = 0.50;
/// Seconds between one reward row and the next appearing.
pub const STAGGER: f32 = 0.22;
/// How long a card stays: `HOLD_BASE` plus `HOLD_PER_ROW` for every reward row, never past `HOLD_MAX`. A card leaves
/// on its own; no click is needed. See `hold_for`.
pub const HOLD_BASE: f32 = 4.2;
pub const HOLD_PER_ROW: f32 = 0.7;
pub const HOLD_MAX: f32 = 8.0;
/// Seconds the card takes to leave on its own: the reverse of its entrance (rows fade, the plate folds back to the
/// light line, the line draws in).
pub const EXIT: f32 = 0.55;
/// Seconds the same exit takes when a newer card replaces this one.
pub const SWAP_EXIT: f32 = 0.30;
/// How long after a level card arrives the next level still joins it.
pub const JOIN: f32 = 1.0;
/// Particles in the burst, and the seconds each lives.
pub const SPARKS: usize = 12;
pub const SPARK_LIFE: f32 = 1.1;

/// One permanent buff a tier grants.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Buff {
    pub name: &'static str,
    /// The icon's name in `glyphs`.
    pub icon: &'static str,
    pub colour: Rgb,
    /// What the row shows on the right. For a collection stat it is the total now (+15); for a Bestiary tier the
    /// gain; for Hearth XP the amount. Whole percent, or flat when `percent` is false.
    pub amount: u32,
    pub percent: bool,
    /// The total before this milestone (+10 in "+10 up +15"). None shows `amount` alone.
    pub before: Option<u32>,
    /// The attribute glyph's code (`E010`), or empty to use `icon` by name.
    pub code: &'static str,
    /// The Hearth XP row: icon, name, "+" and amount all one colour (aqua).
    pub xp: bool,
    /// A row whose value is a word ("Title" then "Wayfarer"): drawn in `colour` on the right instead of `+amount`.
    /// Empty for a number row.
    pub text: &'static str,
    /// A row that is only its name (a skill's "+4% Mining Wisdom", an unlock): no leader and no value.
    pub line: bool,
    /// How many levels of a run gave this same line (shown as "x7" when more than one).
    pub times: u32,
}

/// One tier-up: what to show.
#[derive(Clone, Debug, PartialEq)]
pub struct Unlock {
    /// The collection item's key (`orvale:coal`) and its name.
    pub item: &'static str,
    pub name: &'static str,
    /// The tier reached (1 to `of`) and how many tiers the ladder has.
    pub tier: u32,
    pub of: u32,
    pub buffs: Vec<Buff>,
    /// Recipe keys (see `recipe::by_key`).
    pub recipes: Vec<&'static str>,
    /// A Bestiary tier instead of a collection: the creature, drawn as its glyph (`item` is empty).
    pub beast: Option<crate::creatures::Kind>,
    /// The header line (`COLLECTION MILESTONE`).
    pub label: &'static str,
    /// The card's colour. None is gold (a Bestiary card uses its family colour).
    pub accent: Option<Rgb>,
    /// The icon's glyph code (`E05A`) for a card with neither an item nor a creature.
    pub glyph: &'static str,
    /// How many the player has (a collection's lifetime count). The card reads the live count from the profile while
    /// it shows; this is the fallback (captures set it).
    pub count: Option<u32>,
    /// A line on the name's row for a card with no ladder ("Level 12"). Empty for none.
    pub sub: String,
    /// The count at which the next tier starts, or None at the top of the ladder (or with no ladder).
    pub next_at: Option<u32>,
    /// The first and last level of a skill, Hearth Level or collection card (a collection's levels are its tiers).
    /// None for every other card.
    pub levels: Option<(u32, u32)>,
}

/// The Mining stat keys' look. A stat the game has no attribute for yet gets its own icon and colour.
fn buff(key: &'static str, amount: u32, before: Option<u32>) -> Buff {
    let (name, icon, stat) = match key {
        "mining_speed" => ("Mining Speed", "mining_speed", Some(Stat::MiningSpeed)),
        "breaking_power" => (
            "Breaking Power",
            "breaking_power",
            Some(Stat::BreakingPower),
        ),
        "mining_fortune" => ("Mining Fortune", "gem_spread", Some(Stat::MiningFortune)),
        "health" => ("Health", "spark", Some(Stat::Health)),
        "intelligence" => ("Intelligence", "spark", Some(Stat::Intelligence)),
        "foraging_fortune" => ("Foraging Fortune", "spark", Some(Stat::ForagingFortune)),
        "chop_power" => ("Sweep", "spark", Some(Stat::ChopPower)),
        "farming_fortune" => ("Farming Fortune", "spark", Some(Stat::FarmingFortune)),
        "fishing_speed" => ("Fishing Speed", "spark", Some(Stat::FishingSpeed)),
        _ => ("Bonus", "spark", None),
    };
    let colour = stat.map_or(Chat::LightPurple.rgb(), crate::stats::colour);
    let code = stat
        .and_then(crate::gameplay::tip_blocks::stat_glyph)
        .unwrap_or("");
    Buff {
        name,
        icon,
        colour,
        amount,
        percent: false,
        before,
        code,
        xp: false,
        text: "",
        line: false,
        times: 1,
    }
}

impl Unlock {
    /// The card for tier `tier` of the item `key`. None for an item without a ladder or a tier past the top.
    pub fn for_tier(key: &str, tier: u32) -> Option<Unlock> {
        let (name, _) = ladder_for(key)?;
        let key = MINING_ITEMS
            .iter()
            .map(|i| i.key)
            .chain(SKILL_ITEMS.iter().map(|i| i.key))
            .find(|k| *k == key)?;
        if tier == 0 || tier as usize > crate::gameplay::collection::tiers_for(key).len() {
            return None;
        }
        let mut u = Unlock {
            item: key,
            name,
            tier,
            of: crate::gameplay::collection::tiers_for(key).len() as u32,
            buffs: Vec::new(),
            recipes: Vec::new(),
            beast: None,
            label: "COLLECTION MILESTONE",
            accent: None,
            glyph: "",
            sub: String::new(),
            count: None,
            levels: Some((tier, tier)),
            next_at: crate::gameplay::collection::tiers_for(key)
                .get(tier as usize)
                .copied(),
        };
        // The total a stat has from this item's milestones below `upto` (0-based, exclusive).
        let total = |stat_key: &str, upto: usize| -> u32 {
            (0..upto)
                .flat_map(|i| rewards_at(key, i))
                .map(|r| match r {
                    Reward::Stat { stat, amount } if stat == stat_key => amount,
                    _ => 0,
                })
                .sum()
        };
        for r in rewards_at(key, tier as usize - 1) {
            match r {
                Reward::Stat { stat, .. } => {
                    // One row per stat, showing the total before and after this milestone.
                    if u.buffs.iter().any(|b| b.name == buff(stat, 0, None).name) {
                        continue;
                    }
                    let now = total(stat, tier as usize);
                    u.buffs
                        .push(buff(stat, now, Some(total(stat, tier as usize - 1))));
                }
                Reward::Recipe(k) => u.recipes.push(k),
                Reward::FarmingXp(n) => u.buffs.push(Buff {
                    name: "Farming XP",
                    icon: "xp",
                    colour: Chat::Aqua.rgb(),
                    amount: n,
                    percent: false,
                    before: None,
                    code: "",
                    xp: true,
                    text: "",
                    line: false,
                    times: 1,
                }),
            }
        }
        u.buffs.push(Buff {
            name: "Hearth XP",
            icon: "xp",
            colour: Chat::Aqua.rgb(),
            amount: crate::gameplay::collection::hearth_xp_for(key),
            percent: false,
            before: None,
            code: "E03D",
            xp: true,
            text: "",
            line: false,
            times: 1,
        });
        Some(u)
    }

    /// The card for a creature's Bestiary tier `tier` (1 to 10): what one tier adds against it. None past the top.
    pub fn for_beast(kind: crate::creatures::Kind, tier: u32) -> Option<Unlock> {
        use crate::gameplay::bestiary as b;
        if tier == 0 || tier > u32::from(b::MAX_TIER) {
            return None;
        }
        let flat = |name, icon, stat: Stat, amount, percent| Buff {
            name,
            icon,
            colour: crate::stats::colour(stat),
            amount,
            percent,
            before: None,
            code: "",
            xp: false,
            text: "",
            line: false,
            times: 1,
        };
        Some(Unlock {
            item: "",
            name: kind.name(),
            tier,
            of: u32::from(b::MAX_TIER),
            buffs: vec![
                flat(
                    "Magic Find",
                    "magic_find",
                    Stat::MagicFind,
                    b::MAGIC_FIND_PER_TIER,
                    false,
                ),
                flat(
                    "Strength",
                    "strength",
                    Stat::Strength,
                    b::STRENGTH_PER_TIER,
                    false,
                ),
                Buff {
                    name: "Combat XP",
                    icon: "xp",
                    colour: Chat::DarkAqua.rgb(),
                    amount: b::XP_PERCENT_PER_TIER,
                    percent: true,
                    before: None,
                    code: "",
                    xp: false,
                    text: "",
                    line: false,
                    times: 1,
                },
            ],
            recipes: Vec::new(),
            beast: Some(kind),
            label: "BESTIARY TIER UP",
            accent: None,
            glyph: "",
            sub: String::new(),
            count: None,
            next_at: None,
            levels: None,
        })
    }

    /// A card for any other mechanic (a skill level, a quest, a festival): a header, a name and an icon glyph, then
    /// rows added with `with_stat`, `with_xp`, `with_text` and `with_recipe`. `tier` and `of` draw the tier track
    /// (give `of` 0 for no track). Push it with `Queue::push`.
    pub fn custom(
        label: &'static str,
        name: &'static str,
        glyph: &'static str,
        tier: u32,
        of: u32,
    ) -> Unlock {
        Unlock {
            item: "",
            name,
            tier,
            of,
            buffs: Vec::new(),
            recipes: Vec::new(),
            beast: None,
            label,
            accent: None,
            glyph,
            sub: String::new(),
            count: None,
            next_at: None,
            levels: None,
        }
    }

    /// Sets the card's colour.
    pub fn with_accent(mut self, accent: Rgb) -> Unlock {
        self.accent = Some(accent);
        self
    }

    /// Adds an attribute row: `+before` up `+now`, in the attribute's own glyph and colour (pass `None` for a plain
    /// `+amount`).
    pub fn with_stat(mut self, stat: Stat, amount: u32, before: Option<u32>) -> Unlock {
        self.buffs.push(Buff {
            name: stat.name(),
            icon: "spark",
            colour: crate::stats::colour(stat),
            amount,
            percent: false,
            before,
            code: crate::gameplay::tip_blocks::stat_glyph(stat).unwrap_or(""),
            xp: false,
            text: "",
            line: false,
            times: 1,
        });
        self
    }

    /// Adds a Hearth XP row (icon, name, "+" and amount all aqua).
    pub fn with_xp(mut self, amount: u32) -> Unlock {
        self.buffs.push(Buff {
            name: "Hearth XP",
            icon: "xp",
            colour: Chat::Aqua.rgb(),
            amount,
            percent: false,
            before: None,
            code: "E03D",
            xp: true,
            text: "",
            line: false,
            times: 1,
        });
        self
    }

    /// Adds a row of your own: a name in `colour`, a glyph code and `+amount` (`percent` adds a `%`).
    pub fn with_text(
        mut self,
        name: &'static str,
        code: &'static str,
        colour: Rgb,
        amount: u32,
        percent: bool,
    ) -> Unlock {
        self.buffs.push(Buff {
            name,
            icon: "spark",
            colour,
            amount,
            percent,
            before: None,
            code,
            xp: false,
            text: "",
            line: false,
            times: 1,
        });
        self
    }

    /// Adds a row of a name and a word on the right ("Title" then "Wayfarer"), both in `colour`.
    pub fn with_word(
        mut self,
        name: &'static str,
        word: &'static str,
        code: &'static str,
        colour: Rgb,
    ) -> Unlock {
        self.buffs.push(Buff {
            name,
            icon: "spark",
            colour,
            amount: 0,
            percent: false,
            before: None,
            code,
            xp: false,
            text: word,
            line: false,
            times: 1,
        });
        self
    }

    /// Adds a row that is only a line of text with a glyph ("+4% Mining Wisdom", "Gilded crops unlock").
    pub fn with_line(mut self, text: &'static str, code: &'static str, colour: Rgb) -> Unlock {
        self.buffs.push(Buff {
            name: text,
            icon: "spark",
            colour,
            amount: 0,
            percent: false,
            before: None,
            code,
            xp: false,
            text: "",
            line: true,
            times: 1,
        });
        self
    }

    /// Adds a recipe row (a key `recipe::by_key` knows).
    pub fn with_recipe(mut self, key: &'static str) -> Unlock {
        self.recipes.push(key);
        self
    }

    /// The card for a skill reaching `level`: the rows of its reward page (`hub::rewards`), in the skill's colour.
    /// None for a skill without a pad button yet.
    pub fn for_skill(skill: crate::hub::skills::HubSkill, level: u32) -> Option<Unlock> {
        use crate::hub::rewards::{view, Of, Row};
        skill.button()?;
        let page = view(
            Of::Level(skill, level.min(255) as u8),
            &crate::gameplay::profile::Profile::new(),
        )?;
        let mut u = Unlock::custom("SKILL LEVEL UP", skill.name(), skill_code(skill), 0, 0)
            .with_accent(skill_chat(skill).rgb());
        u.sub = format!("Level {level}");
        u.levels = Some((level, level));
        let colour = skill_chat(skill).rgb();
        for row in page.rows {
            u = match row {
                Row::Bonus(t) | Row::Unlock(t) => u.with_line(t, skill_code(skill), colour),
                Row::HearthXp(n) | Row::HearthXpRow(n) => u.with_xp(n),
                Row::HearthXpStep { to, .. } => u.with_xp(to),
                Row::Stat { stat, amount, .. } | Row::StatGain { stat, amount, .. } => {
                    u.with_stat(stat, amount, None)
                }
                Row::StatStep { stat, from, to, .. } => u.with_stat(stat, to, Some(from)),
                Row::Recipe { key, .. } => u.with_recipe(key),
                Row::Line { .. } => u,
            };
        }
        Some(u)
    }

    /// The card for the Hearth Level `level`: the stat totals before and after, then the title, emblem, mark, bag room
    /// and bottles the level hands over, in the level's title colour.
    pub fn for_hearth(level: u32) -> Option<Unlock> {
        use crate::gameplay::hearth::{rewards_at, stat_total, title_of, Reward, EMBLEMS, TITLES};
        if level == 0 || level > crate::gameplay::hearth::LEVEL_CAP {
            return None;
        }
        let title = title_of(level);
        let mut u =
            Unlock::custom("HEARTH LEVEL UP", "Hearth Level", "E03D", 0, 0).with_accent(title.rgb);
        u.sub = format!("Level {level}  ·  {}", title.name);
        u.levels = Some((level, level));
        let (now, before) = (stat_total(level), stat_total(level - 1));
        let total = |v: &[(Stat, f32)], s: Stat| -> u32 {
            v.iter()
                .find(|(t, _)| *t == s)
                .map_or(0, |(_, x)| x.round() as u32)
        };
        let gold = Chat::Gold.rgb();
        for r in rewards_at(level) {
            u = match r {
                Reward::Stat(s, _) => {
                    let (a, b) = (total(&now, s), total(&before, s));
                    u.with_stat(s, a, Some(b))
                }
                Reward::Title(i) => u.with_word(
                    "Title",
                    TITLES[i.min(TITLES.len() - 1)].name,
                    "E03D",
                    title.rgb,
                ),
                Reward::Emblem(i) => {
                    u.with_word("Emblem", EMBLEMS[i.min(EMBLEMS.len() - 1)].0, "E03D", gold)
                }
                Reward::Mark(rank) => {
                    u.with_text("Hearth Mark rank", "E03D", gold, u32::from(rank), false)
                }
                Reward::BagRoom(n) => {
                    u.with_text("Talismans bag room", "E03D", gold, n as u32, false)
                }
                Reward::Bottles(n) => {
                    u.with_text("Experience Bottle", "E03D", Chat::Green.rgb(), n, false)
                }
            };
        }
        Some(u)
    }

    /// The card's accent: its own colour, a creature's family colour, or gold.
    pub fn accent(&self) -> Rgb {
        if let Some(c) = self.accent {
            return c;
        }
        if let Some(k) = self.beast {
            return crate::gameplay::bestiary::entry(k).colour.rgb();
        }
        Chat::Gold.rgb()
    }

    /// The card's record in the chat: one line each for the header and name, every reward row (glyph, name, pixel
    /// amount, before and after) and every recipe it unlocks, so the chat says all the card did.
    pub fn chat_lines(&self) -> Vec<String> {
        use crate::chat_rich::{icon, num, recipe_link};
        let accent = self.accent();
        let code = |c: &str| {
            if c.is_empty() {
                "E03D".to_string()
            } else {
                c.to_string()
            }
        };
        let mut head = format!(
            "{} &6&l{} &f{}",
            icon(&code(self.glyph), accent),
            self.label,
            self.name
        );
        if self.tier > 0 && self.of > 0 {
            head = match self.levels {
                Some((from, to)) if from < to => {
                    format!("{head} {} to {}", roman(from), roman(to))
                }
                _ => format!("{head} {}", roman(self.tier)),
            };
        }
        if !self.sub.is_empty() {
            head = format!("{head} &7- {}", self.sub);
        }
        let mut out = vec![head];
        for b in &self.buffs {
            use crate::chat_rich::{tint, untint, FILL};
            let g = icon(&code(b.code), b.colour);
            let up = icon("E062", b.colour);
            let unit = if b.percent { "%" } else { "" };
            // Name left, dots, then the value right-aligned: all in the attribute's own colour.
            let value = if !b.text.is_empty() {
                b.text.to_string()
            } else if b.line && b.times > 1 {
                num(&format!("x{}", b.times))
            } else if b.line {
                String::new()
            } else {
                match b.before {
                    Some(before) => format!(
                        "{} {up} {}",
                        num(&format!("+{before}{unit}")),
                        num(&format!("+{}{unit}", b.amount))
                    ),
                    None => num(&format!("+{}{unit}", b.amount)),
                }
            };
            let fill = if value.is_empty() { "" } else { FILL };
            out.push(format!(
                "    {g}{} {}{fill}{value}{}",
                tint(b.colour),
                b.name,
                untint()
            ));
        }
        let book = icon("E03C", Chat::Yellow.rgb());
        for key in &self.recipes {
            if let Some(r) = crate::gameplay::recipe::by_key(key) {
                out.push(format!(
                    "    {book} &eRecipe unlocked   &b{}",
                    recipe_link(r.key, r.name)
                ));
            }
        }
        out
    }

    /// Folds the next level of the same skill, Hearth Level or collection into this card, so a run of levels is one card
    /// and one chat message: "Level 19 to 25", each stat from before the run to after it. False when `next` is
    /// not the level that follows this card's.
    pub fn absorb(&mut self, next: &Unlock) -> bool {
        let (Some((from, to)), Some((level, _))) = (self.levels, next.levels) else {
            return false;
        };
        if self.label != next.label
            || self.name != next.name
            || self.item != next.item
            || level != to + 1
        {
            return false;
        }
        for b in &next.buffs {
            let same = self.buffs.iter_mut().find(|a| a.name == b.name);
            match same {
                None => self.buffs.push(*b),
                Some(a) if a.line => a.times += 1,
                Some(a) if !a.text.is_empty() => *a = *b,
                Some(a) if a.before.is_some() && b.before.is_some() => a.amount = b.amount,
                // A rank is where you stand, not something that adds up.
                Some(a) if a.name == "Hearth Mark rank" => a.amount = a.amount.max(b.amount),
                Some(a) => a.amount += b.amount,
            }
        }
        for key in &next.recipes {
            if !self.recipes.contains(key) {
                self.recipes.push(key);
            }
        }
        self.levels = Some((from, level));
        if self.item.is_empty() {
            // "Level 25  ·  Gatherer" keeps what follows the number.
            let tail = next.sub.find("  ·").map_or("", |i| &next.sub[i..]);
            self.sub = format!("Level {from} to {level}{tail}");
        } else {
            self.tier = next.tier;
            self.next_at = next.next_at;
        }
        self.accent = next.accent;
        true
    }

    /// Reward rows, buffs then recipes: the order they appear in.
    pub fn rows(&self) -> usize {
        self.buffs.len() + self.recipes.len()
    }
}

/// A skill's card colour, from the 16 chat colours.
fn skill_chat(s: crate::hub::skills::HubSkill) -> Chat {
    use crate::hub::skills::HubSkill as H;
    match s {
        H::Combat => Chat::Red,
        H::Farming => Chat::Green,
        H::Fishing => Chat::DarkAqua,
        H::Mining => Chat::Aqua,
        H::Foraging => Chat::DarkGreen,
        _ => Chat::Gold,
    }
}

/// A skill's glyph code (`glyphs::skill_glyph`'s table).
fn skill_code(s: crate::hub::skills::HubSkill) -> &'static str {
    use crate::hub::skills::HubSkill as H;
    match s {
        H::Combat => "E050",
        H::Farming => "E051",
        H::Fishing => "E052",
        H::Mining => "E053",
        H::Foraging => "E054",
        _ => "E05A",
    }
}

/// The roman numeral for a tier, I to XII.
pub fn roman(n: u32) -> &'static str {
    const R: [&str; 13] = [
        "", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII",
    ];
    R[(n as usize).min(12)]
}

/// How far each part of a card has come. Every value is 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Timeline {
    /// The whole card's opacity (the light line and the inside).
    pub alpha: f32,
    /// The plate fill's opacity: it fades in as the plate unfolds, so no empty dark panel pops up before its text.
    pub plate: f32,
    /// The inside's opacity: it fades first on the way out, and last in on the way in.
    pub content: f32,
    /// The light line's reach (it grows on entry, stays as the top rule, and draws in at the very end of the exit).
    pub line: f32,
    /// How open the plate is, from a line (0) to full height (1). Overshoots a little on the way in, folds back on
    /// the way out.
    pub open: f32,
    /// The title and the item row.
    pub title: f32,
    /// The tier track: the new node lights last.
    pub pips: f32,
    /// How far the card has lifted away while leaving (0 on screen).
    pub lift: f32,
    /// The glow around the plate: a flash as it opens, then a slow pulse.
    pub glow: f32,
    /// How far through the exit it is (0 while it holds).
    pub out: f32,
}

/// Ease-out cubic.
pub fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// Ease-out with a small overshoot, for the plate opening.
fn ease_back(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let c = 1.2;
    1.0 + (c + 1.0) * (t - 1.0).powi(3) + c * (t - 1.0).powi(2)
}

/// Ease-in cubic, for things leaving.
pub fn ease_in(t: f32) -> f32 {
    t.clamp(0.0, 1.0).powi(3)
}

/// How long a card with `rows` reward rows stays before it leaves on its own.
pub fn hold_for(rows: usize) -> f32 {
    (HOLD_BASE + HOLD_PER_ROW * rows as f32).min(HOLD_MAX)
}

/// When a reward row (`i`, counting buffs then recipes) starts to appear, in seconds from the start.
pub fn row_start(i: usize) -> f32 {
    WINDUP + UNFOLD * 0.6 + TITLE * 0.6 + i as f32 * STAGGER
}

/// How far row `i` has come at `age`, 0 to 1.
pub fn row_in(age: f32, i: usize) -> f32 {
    ease_out((age - row_start(i)) / 0.28)
}

/// How a card leaves: at `at` seconds from its start, taking `len` seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leave {
    pub at: f32,
    pub len: f32,
}

/// The timeline of a card `age` seconds old that leaves as `leave` says. None once it is over. The exit is the
/// entrance played backwards: the inside fades, the plate folds back to the light line, the line draws in.
pub fn timeline(age: f32, leave: Leave) -> Option<Timeline> {
    if age < 0.0 || !age.is_finite() {
        return None;
    }
    let out = ((age - leave.at) / leave.len.max(0.01)).max(0.0);
    if out >= 1.0 {
        return None;
    }
    let enter_line = ease_out(age / WINDUP);
    // Exit phases: the inside fades over the first 40%, the plate folds over 20% to 85%, the line draws in over 75% to 100%.
    let fade = ease_in(out / 0.4);
    let fold = ease_in((out - 0.2) / 0.65);
    let draw = ease_in((out - 0.75) / 0.25);
    let t0 = WINDUP;
    let enter_open = ease_back((age - WINDUP) / UNFOLD).max(0.0);
    let title = ease_out((age - t0) / TITLE) * (1.0 - fade);
    let pips = ease_out((age - t0 - TITLE * 0.4) / (TITLE * 1.2));
    let flash = (1.0 - ((age - WINDUP) / 0.5).clamp(0.0, 1.0)).powi(2);
    let pulse = 0.5 + 0.5 * (age * 2.4).sin();
    let open = if out > 0.0 {
        enter_open.min(1.0) * (1.0 - fold)
    } else {
        enter_open
    };
    Some(Timeline {
        alpha: (age / 0.08).clamp(0.0, 1.0),
        plate: if out > 0.0 {
            1.0
        } else {
            ease_out((age - WINDUP) / 0.25)
        },
        content: 1.0 - fade,
        line: enter_line * (1.0 - draw),
        open,
        title,
        pips,
        lift: 0.0,
        glow: ((flash * 0.9 + pulse * 0.18) * (1.0 - fold)).clamp(0.0, 1.0),
        out,
    })
}

/// A hash to 0..1 from two numbers, the same on every run, so a particle is a pure function of its index.
fn unit(i: usize, k: u32) -> f32 {
    let mut x = (i as u32).wrapping_mul(0x9E37_79B9) ^ k.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297A_2D39);
    x ^= x >> 15;
    (x & 0xFFFF) as f32 / 65535.0
}

/// One spark of the burst at `age`: its offset from the plate's top-centre in points, its size in points and its
/// opacity. None before the burst, after its life, or for an index past `SPARKS`. The burst fires as the plate
/// opens and fans out and up from the top rule, then falls.
pub fn spark(i: usize, age: f32) -> Option<([f32; 2], f32, f32)> {
    if i >= SPARKS {
        return None;
    }
    let t = age - WINDUP - unit(i, 1) * 0.08;
    let life = SPARK_LIFE * (0.6 + unit(i, 2) * 0.4);
    if !(0.0..life).contains(&t) {
        return None;
    }
    let ang = -std::f32::consts::PI * (0.08 + 0.84 * unit(i, 3));
    let speed = 70.0 + 190.0 * unit(i, 4);
    let speed = speed * 1.5;
    let origin = (unit(i, 9) - 0.5) * 360.0;
    let x = origin + ang.cos() * speed * t * (1.0 - 0.35 * t);
    let y = ang.sin() * speed * t + 160.0 * t * t;
    let k = t / life;
    let size = if unit(i, 5) > 0.6 { 6.0 } else { 4.0 };
    Some(([x, y], size, (1.0 - k).powi(2)))
}

/// An ember that drifts up from the plate's lower edge while it holds: its x as a share of the width (0 to 1), its
/// rise in points and its opacity, for ember `i` of `n` at `age`. A slow loop, so there are always a few.
pub fn ember(i: usize, n: usize, age: f32) -> Option<(f32, f32, f32)> {
    if i >= n || age < WINDUP + UNFOLD + TITLE {
        return None;
    }
    let period = 2.2 + unit(i, 6) * 1.4;
    let t = (age + unit(i, 7) * period) % period / period;
    let x = unit(i, 8) + 0.03 * (age * 1.7 + i as f32).sin();
    Some((x, t * 46.0, (t * (1.0 - t) * 4.0).clamp(0.0, 1.0) * 0.8))
}

/// The cards waiting to show and the one showing. A newer card replaces the one showing: the old one folds away
/// quickly (`SWAP_EXIT`) and the new one opens in its place. Only the newest waits, so a burst shows its last card.
#[derive(Clone, Debug, Default)]
pub struct Queue {
    waiting: Option<Unlock>,
    current: Option<Live>,
    /// Every card pushed and not yet told to the chat (a burst shows only its last card, the chat keeps them
    /// all; a run of levels is one).
    chat: Vec<Unlock>,
}

/// The card on screen.
#[derive(Clone, Debug)]
pub struct Live {
    pub unlock: Unlock,
    pub started: f32,
    pub leave: Leave,
}

impl Live {
    fn new(unlock: Unlock, started: f32) -> Live {
        let at = hold_for(unlock.rows());
        Live {
            unlock,
            started,
            leave: Leave { at, len: EXIT },
        }
    }

    /// True once the card has begun to leave, on its own or because it was answered or replaced.
    pub fn leaving(&self, now: f32) -> bool {
        now - self.started >= self.leave.at
    }

    /// Starts the exit now, quicker than a natural one, unless it is already leaving sooner.
    fn leave_now(&mut self, now: f32, len: f32) {
        let age = (now - self.started).max(0.0);
        if age < self.leave.at {
            self.leave = Leave { at: age, len };
        }
    }
}

impl Queue {
    /// Adds a card. It replaces the one showing (which folds away) and any card still waiting, except that the
    /// next level of a card that has only just arrived joins it.
    pub fn push(&mut self, unlock: Unlock, now: f32) {
        if !self
            .chat
            .last_mut()
            .is_some_and(|last| last.absorb(&unlock))
        {
            self.chat.push(unlock.clone());
        }
        if let Some(w) = self.waiting.as_mut() {
            if w.absorb(&unlock) {
                self.step(now);
                return;
            }
        } else if let Some(c) = self.current.as_mut() {
            if now - c.started < JOIN && !c.leaving(now) && c.unlock.absorb(&unlock) {
                c.leave.at = hold_for(c.unlock.rows());
                return;
            }
        }
        self.waiting = Some(unlock);
        if let Some(c) = self.current.as_mut() {
            // A card that has barely opened goes at once; one that has been read folds away.
            c.leave_now(now, SWAP_EXIT);
        }
        self.step(now);
    }

    /// The chat lines of the cards pushed since the last call.
    pub fn take_chat(&mut self) -> Vec<String> {
        std::mem::take(&mut self.chat)
            .iter()
            .map(|u| u.chat_lines().join("\n"))
            .collect()
    }

    /// Starts the waiting card when none shows or the last one is over.
    pub fn step(&mut self, now: f32) {
        // A replaced card hands over once its plate has folded to the light line, so the new card's line grows from the
        // old one's and the screen is never bare between them.
        let handover = self.waiting.is_some();
        let over = self.current.as_ref().is_some_and(|c| {
            timeline(now - c.started, c.leave).is_none_or(|t| handover && t.out >= 0.8)
        });
        let replaced = over && self.current.is_some();
        if over {
            self.current = None;
        }
        if self.current.is_none() {
            if let Some(u) = self.waiting.take() {
                // A card that takes over from another starts with its light line already drawn (the old card's line
                // was still there), so no bare frame shows between them, however slow the frames.
                let start = if replaced { now - WINDUP } else { now };
                self.current = Some(Live::new(u, start));
            }
        }
    }

    /// The card showing and its timeline at `now`.
    pub fn live(&self, now: f32) -> Option<(&Live, Timeline)> {
        let c = self.current.as_ref()?;
        let t = timeline(now - c.started, c.leave)?;
        Some((c, t))
    }

    /// True while a card is on screen and not yet leaving, so the Collections key can answer it.
    pub fn answerable(&self, now: f32) -> bool {
        self.live(now).is_some_and(|(c, _)| !c.leaving(now))
    }

    /// Answers the card showing (the book key): it folds away at once. Returns true when there was one.
    pub fn dismiss(&mut self, now: f32) -> bool {
        if !self.answerable(now) {
            return false;
        }
        // The book opens over the card's place, so it goes at once: no fold, no empty plate left over the book.
        self.current = None;
        self.waiting = None;
        true
    }

    /// Cards still waiting behind the one showing (0 or 1).
    pub fn waiting(&self) -> usize {
        usize::from(self.waiting.is_some())
    }

    /// Sets the card showing by hand at `age` seconds in (capture presets).
    pub fn set_preset(&mut self, unlock: Unlock, now: f32, age: f32) {
        self.waiting = None;
        self.current = Some(Live::new(unlock, now - age));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::recipe;

    #[test]
    fn every_authored_recipe_reward_is_a_real_recipe() {
        for (_, ladder) in MINING_ITEMS
            .iter()
            .map(|i| (i.key, i.ladder))
            .chain(SKILL_ITEMS.iter().map(|i| (i.key, i.ladder)))
        {
            for tier in ladder {
                for r in tier.iter() {
                    if let Reward::Recipe(k) = r {
                        assert!(recipe::by_key(k).is_some(), "{k} is not a recipe");
                    }
                }
            }
        }
    }

    #[test]
    fn a_card_has_its_buffs_and_recipes() {
        let u = Unlock::for_tier("orvale:iron_bars", 3).unwrap();
        assert_eq!(u.tier, 3);
        assert_eq!(u.of, 5);
        assert!(!u.buffs.is_empty());
        assert!(!u.recipes.is_empty());
        assert!(Unlock::for_tier("orvale:iron_bars", 0).is_none());
        assert!(Unlock::for_tier("orvale:iron_bars", 6).is_none());
        assert!(Unlock::for_tier("not_an_item", 1).is_none());
    }

    #[test]
    fn the_card_winds_up_opens_holds_and_leaves() {
        let l = Leave { at: 5.0, len: EXIT };
        let at = |a| timeline(a, l);
        let t0 = at(0.15).unwrap();
        assert!(t0.line > 0.3 && t0.open == 0.0);
        assert!(at(WINDUP + UNFOLD + TITLE + 0.5).unwrap().open > 0.99);
        assert!(at(4.9).unwrap().content > 0.99);
        // The exit: the inside fades first, then the plate folds, then the line draws in.
        let a = at(5.0 + EXIT * 0.35).unwrap();
        assert!(a.content < 0.5 && a.open > 0.9);
        let b = at(5.0 + EXIT * 0.7).unwrap();
        assert!(b.open < 0.6 && b.line > 0.9);
        let c = at(5.0 + EXIT * 0.95).unwrap();
        assert!(c.open < 0.05 && c.line < 0.6);
        assert!(at(5.0 + EXIT + 0.01).is_none());
        assert!(at(-1.0).is_none() && at(f32::NAN).is_none());
    }

    #[test]
    fn a_card_stays_longer_with_more_rows_but_never_past_the_cap() {
        assert!(hold_for(5) > hold_for(1));
        assert_eq!(hold_for(100), HOLD_MAX);
    }

    #[test]
    fn a_new_card_replaces_the_one_showing_and_only_the_newest_waits() {
        let mut q = Queue::default();
        q.push(Unlock::for_tier("cobble", 1).unwrap(), 0.0);
        assert!(q.answerable(2.0));
        q.push(Unlock::for_tier("cobble", 2).unwrap(), 2.0);
        q.push(Unlock::for_tier("cobble", 3).unwrap(), 2.0);
        assert_eq!(q.waiting(), 1);
        assert_eq!(q.live(2.0).unwrap().0.unlock.tier, 1);
        assert!(!q.answerable(2.0 + SWAP_EXIT * 0.5 + 0.01) || q.live(2.1).unwrap().0.leaving(2.1));
        q.step(2.0 + SWAP_EXIT * 0.9);
        assert_eq!(q.live(2.3).unwrap().0.unlock.tier, 3);
        assert_eq!(q.waiting(), 0);
    }

    #[test]
    fn a_replacing_card_starts_with_its_line_drawn_and_the_book_key_clears_at_once() {
        let mut q = Queue::default();
        q.push(Unlock::for_tier("cobble", 1).unwrap(), 0.0);
        q.push(Unlock::for_tier("cobble", 2).unwrap(), 3.0);
        // A slow frame lands after the old plate has folded: the new card is already showing, line drawn.
        q.step(3.0 + SWAP_EXIT * 0.9);
        let (live, t) = q.live(3.0 + SWAP_EXIT * 0.9).unwrap();
        assert_eq!(live.unlock.tier, 2);
        assert!(t.line > 0.99, "no bare frame between cards");
        assert!(q.dismiss(3.0 + SWAP_EXIT));
        assert!(
            q.live(3.0 + SWAP_EXIT).is_none(),
            "gone the instant the book opens"
        );
    }

    #[test]
    fn a_card_leaves_on_its_own_and_the_book_key_answers_it_once() {
        let mut q = Queue::default();
        q.push(Unlock::for_tier("cobble", 1).unwrap(), 10.0);
        assert!(q.dismiss(10.2), "the book key answers at once");
        assert!(!q.dismiss(10.25), "a second press has nothing to answer");
        assert!(q.live(10.2 + SWAP_EXIT + 0.05).is_none());
        q.push(Unlock::for_tier("cobble", 2).unwrap(), 20.0);
        let hold = hold_for(q.live(20.0).unwrap().0.unlock.rows());
        assert!(q.live(20.0 + hold + EXIT + 0.05).is_none());
    }

    #[test]
    fn a_custom_card_takes_rows_from_the_builder() {
        let u = Unlock::custom("SKILL LEVEL", "Mining 12", "E05A", 0, 0)
            .with_stat(Stat::MiningSpeed, 4, Some(2))
            .with_xp(5)
            .with_recipe("slate_helmet");
        assert_eq!(u.rows(), 3);
        assert_eq!(u.label, "SKILL LEVEL");
        assert!(u.buffs[0].before == Some(2) && !u.buffs[0].code.is_empty());
    }

    #[test]
    fn skill_and_hearth_levels_make_cards() {
        use crate::hub::skills::HubSkill;
        let u = Unlock::for_skill(HubSkill::Mining, 5).unwrap();
        assert_eq!(u.sub, "Level 5");
        assert!(u.rows() >= 2 && u.buffs.iter().any(|b| b.xp));
        assert!(Unlock::for_skill(HubSkill::Enchanting, 5).is_none());
        let h = Unlock::for_hearth(10).unwrap();
        assert!(h.buffs.iter().any(|b| b.text == "Wayfarer"));
        assert!(Unlock::for_hearth(0).is_none() && Unlock::for_hearth(1).is_some());
    }

    #[test]
    fn a_collection_card_knows_the_next_milestone() {
        let u = Unlock::for_tier("cobble", 1).unwrap();
        assert!(u.next_at.is_some());
        let top = Unlock::for_tier("cobble", u.of).unwrap();
        assert!(top.next_at.is_none());
    }

    #[test]
    fn sparks_are_steady_and_bounded() {
        for i in 0..SPARKS {
            assert_eq!(spark(i, 0.5), spark(i, 0.5));
            assert!(spark(i, 0.0).is_none());
            assert!(spark(i, 5.0).is_none());
        }
        assert!(spark(SPARKS, 0.5).is_none());
        assert!((0..SPARKS).filter(|&i| spark(i, 0.55).is_some()).count() > 10);
    }

    #[test]
    fn rows_come_in_one_after_another() {
        assert!(row_start(1) > row_start(0));
        assert_eq!(row_in(0.0, 0), 0.0);
        assert!(row_in(5.0, 3) > 0.99);
    }

    #[test]
    fn a_collection_card_shows_the_total_before_and_after_and_hearth_xp_last() {
        let first = Unlock::for_tier("cobble", 1).unwrap();
        let h = first.buffs.iter().find(|b| b.name == "Health").unwrap();
        assert_eq!((h.before, h.amount), (Some(0), 5));
        let third = Unlock::for_tier("cobble", 3).unwrap();
        let ms = third
            .buffs
            .iter()
            .find(|b| b.name == "Mining Speed")
            .unwrap();
        assert_eq!(ms.before, Some(2));
        assert_eq!(ms.amount, 4);
        let last = third.buffs.last().unwrap();
        assert!(last.xp && last.before.is_none());
        assert_eq!(
            last.amount,
            crate::gameplay::collection::HEARTH_XP_PER_MILESTONE
        );
        // Every stat row carries its attribute glyph.
        assert!(third
            .buffs
            .iter()
            .filter(|b| !b.xp)
            .all(|b| !b.code.is_empty()));
    }

    #[test]
    fn a_run_of_levels_is_one_card_and_one_chat_message() {
        let mut q = Queue::default();
        for level in 19..=25 {
            if let Some(u) = Unlock::for_hearth(level) {
                q.push(u, 1.0);
            }
        }
        let (live, _) = q.live(1.5).expect("a card shows");
        assert_eq!(live.unlock.levels, Some((19, 25)));
        assert!(live.unlock.sub.starts_with("Level 19 to 25"));
        let health = live.unlock.buffs.iter().find(|b| b.name == "Health");
        let health = health.expect("health rises");
        assert_eq!(health.amount - health.before.unwrap_or(0), 7);
        assert_eq!(q.take_chat().len(), 1);
    }

    #[test]
    fn tiers_of_one_collection_join_too() {
        let mut a = Unlock::for_tier("cobble", 1).expect("tier I");
        assert!(a.absorb(&Unlock::for_tier("cobble", 2).expect("tier II")));
        assert_eq!((a.tier, a.levels), (2, Some((1, 2))));
        assert!(a.chat_lines()[0].contains("I to II"));
    }

    #[test]
    fn a_level_that_does_not_follow_gets_its_own_card() {
        let mut a = Unlock::for_hearth(3).expect("level 3");
        assert!(!a.absorb(&Unlock::for_hearth(5).expect("level 5")));
        assert!(!a.absorb(&Unlock::for_tier("cobble", 1).expect("tier I")));
    }
}
