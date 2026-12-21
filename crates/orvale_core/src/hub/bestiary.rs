//! The Bestiary's Hearthbook pages, as data: the home page (the families and the Milestones slot), a family's
//! creatures, one creature's ten tiers, and the Bestiary Milestones. The rules are in `gameplay::bestiary`; the
//! Hearthbook draws these pages with its shared page code (`menu/book.rs`) and the reward pages (`hub::rewards`).
//!
//! Every slot is a glyph: a family wears one of Nate's mob-type glyphs, a creature its own (`glyphs::bestiary_code`).

use super::{PageView, Slot, SlotReward};
use crate::chat_palette::Chat;
use crate::creatures::Kind;
use crate::gameplay::bestiary::{
    self as b, entry, kills_for, of_family, roman, Entry, Family, ENTRIES, HEALTH_PER_MILESTONE,
    HEARTH_XP_PER_MILESTONE, HEARTH_XP_PER_TIER, MAX_TIER, MILESTONES, TIERS_PER_MILESTONE,
};
use crate::gameplay::profile::Profile;
use crate::stats::Stat;

/// The sprite key of the Bestiary tile and its Milestones slot (the paw glyph `E0A6`).
pub const SPRITE: &str = "bestiary";

/// Every tier there is, across all creatures.
pub const MAX_TIERS: u32 = ENTRIES.len() as u32 * MAX_TIER as u32;

/// Where a Bestiary slot goes when clicked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Link {
    /// A family's creatures.
    Family(Family),
    /// One creature's ten tiers.
    Mob(Kind),
    /// The Bestiary Milestones page.
    Milestones,
    /// One tier's reward page: the creature and the tier, 1 to 10.
    Tier(Kind, u8),
    /// One Bestiary milestone's reward page, 1 to `MILESTONES`.
    Milestone(u8),
}

/// The colour of a Bestiary sprite (a family, a creature or the paw), None for any other key.
pub fn colour_of(key: &str) -> Option<crate::theme::Rgb> {
    if key == SPRITE {
        return Some(Chat::Red.rgb());
    }
    if let Some(f) = Family::ALL.into_iter().find(|f| f.sprite() == key) {
        return Some(f.colour().rgb());
    }
    b::by_sprite(key).map(|e| e.colour.rgb())
}

/// The status colour of a step (chat palette, as Collections milestones): reached green, the one being worked on
/// yellow, the rest red.
fn status_tag(reached: bool, next: bool) -> &'static str {
    match (reached, next) {
        (true, _) => "Reached",
        (_, true) => "Next up",
        _ => "Not reached",
    }
}

fn status(reached: bool, next: bool) -> crate::theme::Rgb {
    match (reached, next) {
        (true, _) => Chat::Green,
        (_, true) => Chat::Yellow,
        _ => Chat::Red,
    }
    .rgb()
}

/// A tier's three stat bonuses against `e`'s creature, at `t` tiers (the creature's name before each stat, as
/// "Zombie Magic Find").
fn stat_rows(e: &Entry, t: u32) -> Vec<SlotReward> {
    let name = e.kind.name();
    vec![
        SlotReward::StatGain {
            stat: Stat::MagicFind,
            name: format!("{name} Magic Find"),
            amount: t * b::MAGIC_FIND_PER_TIER,
        },
        SlotReward::StatGain {
            stat: Stat::Strength,
            name: format!("{name} Strength"),
            amount: t * b::STRENGTH_PER_TIER,
        },
        SlotReward::StatGain {
            stat: Stat::WisdomCombat,
            name: "Combat Wisdom".into(),
            amount: t * b::XP_PERCENT_PER_TIER,
        },
    ]
}

/// Tier `t`'s stat steps for a tier above I: each running total goes from the tier before to this one.
fn step_rows(e: &Entry, t: u32) -> Vec<SlotReward> {
    let name = e.kind.name();
    let (a, b2) = (t - 1, t);
    vec![
        SlotReward::StatStep {
            stat: Stat::MagicFind,
            name: format!("{name} Magic Find"),
            from: a * b::MAGIC_FIND_PER_TIER,
            to: b2 * b::MAGIC_FIND_PER_TIER,
        },
        SlotReward::StatStep {
            stat: Stat::Strength,
            name: format!("{name} Strength"),
            from: a * b::STRENGTH_PER_TIER,
            to: b2 * b::STRENGTH_PER_TIER,
        },
        SlotReward::StatStep {
            stat: Stat::WisdomCombat,
            name: "Combat Wisdom".into(),
            from: a * b::XP_PERCENT_PER_TIER,
            to: b2 * b::XP_PERCENT_PER_TIER,
        },
    ]
}

/// What tier `t` gives: Tier I its plain steps, later tiers the running totals, then its one-time Hearth XP.
pub fn tier_rewards(e: &Entry, t: u32) -> Vec<SlotReward> {
    let mut v = if t <= 1 {
        stat_rows(e, 1)
    } else {
        step_rows(e, t)
    };
    v.push(if t <= 1 {
        SlotReward::HearthXpRow(HEARTH_XP_PER_TIER)
    } else {
        SlotReward::HearthXpStep {
            from: (t - 1) * HEARTH_XP_PER_TIER,
            to: t * HEARTH_XP_PER_TIER,
        }
    });
    v
}

/// What one Bestiary milestone gives.
pub fn milestone_rewards() -> Vec<SlotReward> {
    vec![
        SlotReward::Stat {
            stat: Stat::Health,
            name: "Health".into(),
            amount: HEALTH_PER_MILESTONE,
        },
        SlotReward::HearthXp(HEARTH_XP_PER_MILESTONE),
    ]
}

/// "Lv" style count with thousands separators: 1,320.
fn count(n: u32) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// One creature's slot on its family page: its glyph (grey until met), its tier in the corner, and a tooltip with its
/// kills, deaths, the rewards of its current tier and the bar to the next tier.
pub fn mob_slot(p: &Profile, e: &Entry) -> Slot {
    let bs = &p.bestiary;
    let kind = e.kind;
    let name = kind.name();
    let tier = bs.tier(kind);
    let kills = bs.kills(kind);
    let met = bs.met(kind);
    let tag = if !met {
        "Unmet".to_string()
    } else if tier == 0 {
        "Tier 0".into()
    } else {
        format!("Tier {}", roman(u32::from(tier)))
    };
    // The plain name: it is the label under the slot, and the tier is the tag line and the badge.
    let mut s = Slot::new(e.sprite, name, tag, e.blurb)
        .tag2(e.family.name())
        .count("E026", "Kills", count(kills))
        .count("E081", "Deaths", count(bs.deaths(kind)))
        .locked_if(!met)
        .lit(tier == MAX_TIER)
        .hint("Click to view!");
    if tier > 0 {
        // The creature's totals at its current tier, never the next tier's.
        s = s.badge(u32::from(tier));
        s.rewards.push(SlotReward::HeadCentre("Bonuses".into()));
        // The family page shows only the current values (no previous -> this); the steps live on each creature's page.
        s.rewards.extend(stat_rows(e, u32::from(tier)));
        s.rewards.push(SlotReward::HearthXpRow(
            u32::from(tier) * HEARTH_XP_PER_TIER,
        ));
    }
    if let Some(top) = kills_for(MAX_TIER) {
        let pct = u64::from(kills.min(top)) * 100 / u64::from(top);
        s.progress2 = Some((
            format!("Overall Progress ({pct}%)"),
            u64::from(kills.min(top)),
            u64::from(top),
        ));
    }
    if let Some(need) = kills_for(tier + 1) {
        let next = roman(u32::from(tier) + 1);
        s = s.progress(
            format!("Progress to Tier {next}"),
            u64::from(kills),
            u64::from(need),
        );
    } else {
        s.rewards
            .push(SlotReward::Line("&6Every tier reached.".into()));
    }
    s.bestiary = Some(Link::Mob(kind));
    s
}

/// One family's slot on the home page.
fn family_slot(p: &Profile, f: Family) -> Slot {
    let bs = &p.bestiary;
    let (t, max) = bs.family_tiers(f);
    let met = of_family(f).filter(|e| bs.met(e.kind)).count();
    let total = of_family(f).count();
    let names: Vec<&str> = of_family(f).map(|e| e.kind.name()).collect();
    let mut s = Slot::new(f.sprite(), f.name(), format!("{met} / {total}"), f.blurb())
        .line("Creatures", names.join(", "))
        .line("Met", format!("{met} / {total}"))
        .line("Kills", count(bs.family_kills(f)))
        .lit(t == max)
        .hint("Click to view!")
        .progress("Tiers", u64::from(t), u64::from(max));
    s.bestiary = Some(Link::Family(f));
    s
}

/// The Milestones slot: the milestone reached, the bar to the next and what it gives.
fn milestones_slot(p: &Profile) -> Slot {
    let bs = &p.bestiary;
    let m = bs.milestone();
    let tiers = bs.total_tiers();
    let mut s = Slot::new(
        SPRITE,
        "Milestones",
        format!("{m} / {MILESTONES}"),
        "Reach new milestones by unlocking creature tiers.",
    )
    .line("Tiers unlocked", count(tiers))
    .line("Bonus Health", format!("+{}", bs.health()))
    .lit(m == MILESTONES)
    .hint("Click to view!");
    if m < MILESTONES {
        let need = (m + 1) * TIERS_PER_MILESTONE;
        s.rewards.push(SlotReward::Head(format!(
            "Milestone {} Rewards",
            roman(m + 1)
        )));
        s.rewards.extend(milestone_rewards());
        s = s.progress(
            format!("Milestone {}", roman(m + 1)),
            u64::from(tiers - m * TIERS_PER_MILESTONE),
            u64::from(need - m * TIERS_PER_MILESTONE),
        );
    }
    s.bestiary = Some(Link::Milestones);
    s
}

/// The Bestiary tile's page: one slot per family, then the Milestones slot, on one row.
pub fn home(p: &Profile) -> PageView {
    let bs = &p.bestiary;
    let met = ENTRIES.iter().filter(|e| bs.met(e.kind)).count();
    let mut slots: Vec<Slot> = Family::ALL.iter().map(|&f| family_slot(p, f)).collect();
    slots.push(milestones_slot(p));
    PageView {
        chips: vec![
            // Two chips: a third runs under the header icon. Kills are on the icon's tooltip.
            ("Met", format!("{met} / {}", ENTRIES.len())),
            ("Milestone", format!("{} / {MILESTONES}", bs.milestone())),
        ],
        slots,
        note: None,
    }
}

/// A family's page: its creatures, seven to a row.
pub fn family(p: &Profile, f: Family) -> PageView {
    let bs = &p.bestiary;
    let (t, max) = bs.family_tiers(f);
    PageView {
        chips: vec![
            ("Kills", count(bs.family_kills(f))),
            ("Tiers", format!("{t} / {max}")),
        ],
        slots: of_family(f).map(|e| mob_slot(p, e)).collect(),
        note: None,
    }
}

/// One creature's page: its ten tiers, each with its kills, its rewards and its status edge.
pub fn mob(p: &Profile, kind: Kind) -> PageView {
    let bs = &p.bestiary;
    let e = entry(kind);
    let kills = bs.kills(kind);
    let tier = bs.tier(kind);
    let mut slots: Vec<Slot> = (1..=MAX_TIER)
        .map(|t| {
            let need = kills_for(t).unwrap_or(0);
            let done = kills >= need;
            let mut s = Slot::new(
                e.sprite,
                format!("{} {}", kind.name(), roman(u32::from(t))),
                status_tag(done, t == tier + 1),
                format!(
                    "Defeat &{}{} {}s&f.",
                    e.colour.code(),
                    count(need),
                    kind.name()
                ),
            )
            .progress("", u64::from(kills.min(need)), u64::from(need))
            .badge(u32::from(t))
            .locked_if(!done)
            .lit(done && t == tier)
            .hint("Click to view!");
            s.status = Some(status(done, t == tier + 1));
            s.rewards = tier_rewards(e, u32::from(t));
            s.bestiary = Some(Link::Tier(kind, t));
            s
        })
        .collect();
    // This creature's Magic Find: yours plus its Bestiary bonus, counted only from Tier I.
    let player = crate::stats::totals(p).get(Stat::MagicFind);
    let mf = b::kill_magic_find(bs, kind, player);
    slots.extend(drop_slots(kind, mf));
    PageView {
        chips: vec![
            ("Kills", count(kills)),
            ("Tier", format!("{tier} / {MAX_TIER}")),
        ],
        slots,
        note: None,
    }
}

/// One slot per drop, most common first, edged and tagged in its drop-rarity colour. `mf` is the Magic Find this
/// creature counts (None below Tier I).
fn drop_slots(kind: Kind, mf: Option<f32>) -> Vec<Slot> {
    use crate::creatures::drops::{chance_rarity, listed};
    listed(kind)
        .into_iter()
        .map(|r| {
            let rar = chance_rarity(r.chance);
            let amount = if r.min == r.max {
                format!("{}", r.max)
            } else {
                format!("{} to {}", r.min, r.max)
            };
            let mut s = Slot::new(
                "bestiary",
                crate::hub::viewer::name_of(r.item),
                format!("{} drop", rar.name()),
                format!("Dropped by {}s.", kind.name()),
            )
            .line("Chance", pct(r.chance))
            .line("Amount", amount);
            if r.when.min_level > crate::creatures::level::MIN {
                s = s.line("From", format!("Lv. {}", r.when.min_level));
            }
            s = match mf {
                Some(m) => s
                    .line(
                        format!("{} Magic Find", kind.name()),
                        format!("{}", m.round() as i64),
                    )
                    .line("Bonus copies", bonus_text(m)),
                None => s.line("Magic Find", "Needs Tier I"),
            };
            s.status = Some(rar.colour());
            s.stack = Some(crate::hub::viewer::stack_of(r.item));
            s
        })
        .collect()
}

/// What Magic Find adds to a drop: "None", "+40%" (a chance of one more set) or "1 extra set, +50% for another".
fn bonus_text(mf: f32) -> String {
    let (whole, frac) = b::extra_sets(mf);
    let f = (frac * 100.0).round() as i64;
    match (whole, f) {
        (0, 0) => "None".into(),
        (0, f) => format!("{f}% for an extra set"),
        (w, 0) => format!("{w} extra set{}", if w == 1 { "" } else { "s" }),
        (w, f) => format!("{w} extra, {f}% for another"),
    }
}

/// A chance as a percent: whole numbers, one decimal under 10%.
fn pct(c: f32) -> String {
    let p = c * 100.0;
    if p >= 10.0 || (p - p.round()).abs() < 0.05 {
        format!("{}%", p.round() as i64)
    } else {
        format!("{p:.1}%")
    }
}

/// Magic Find per creature, for the Magic Find attribute card: the creature's name and the total it counts (yours plus
/// its Bestiary bonus), for each creature at Tier I or higher.
pub fn magic_find_rows(p: &Profile) -> Vec<(String, f32)> {
    let player = crate::stats::totals(p).get(Stat::MagicFind);
    ENTRIES
        .iter()
        .filter_map(|e| {
            b::kill_magic_find(&p.bestiary, e.kind, player).map(|m| (e.kind.name().to_string(), m))
        })
        .collect()
}

/// The Bestiary Milestones page: every milestone, each with its tiers needed and its rewards.
pub fn milestones(p: &Profile) -> PageView {
    let bs = &p.bestiary;
    let tiers = bs.total_tiers();
    let m = bs.milestone();
    let slots = (1..=MILESTONES)
        .map(|n| {
            let need = n * TIERS_PER_MILESTONE;
            let done = tiers >= need;
            let mut s = Slot::new(
                SPRITE,
                format!("Bestiary Milestone {}", roman(n)),
                status_tag(done, n == m + 1),
                format!("Unlock {need} creature tiers in all."),
            )
            .progress("", u64::from(tiers.min(need)), u64::from(need))
            .badge(n)
            .locked_if(!done)
            .lit(done && n == m)
            .hint("Click to view!");
            s.status = Some(status(done, n == m + 1));
            s.rewards = milestone_rewards();
            s.bestiary = Some(Link::Milestone(n as u8));
            s
        })
        .collect();
    PageView {
        chips: vec![
            ("Tiers", format!("{tiers} / {MAX_TIERS}")),
            ("Milestone", format!("{m} / {MILESTONES}")),
        ],
        slots,
        note: None,
    }
}

/// The Bestiary tile's badge on the main page.
pub fn badge(p: &Profile) -> String {
    format!("Milestone {}", p.bestiary.milestone())
}

/// The Bestiary tile's tooltip rows on the main page.
pub fn tile_lines(p: &Profile) -> Vec<(String, String)> {
    let bs = &p.bestiary;
    vec![
        (
            "Met".into(),
            format!(
                "{} / {}",
                ENTRIES.iter().filter(|e| bs.met(e.kind)).count(),
                ENTRIES.len()
            ),
        ),
        ("Kills".into(), count(bs.total_kills())),
        (
            "Milestone".into(),
            format!("{} / {MILESTONES}", bs.milestone()),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile() -> Profile {
        let mut p = Profile::new();
        p.bestiary.set(Kind::Zombie, 61, 2);
        p.bestiary.set(Kind::Deer, 1000, 0);
        p
    }

    #[test]
    fn home_has_every_family_and_the_milestones_slot() {
        let v = home(&profile());
        assert_eq!(v.slots.len(), Family::ALL.len() + 1);
        assert_eq!(v.slots.last().unwrap().bestiary, Some(Link::Milestones));
        assert!(v.slots.iter().all(|s| colour_of(s.sprite).is_some()));
    }

    #[test]
    fn a_family_page_greys_the_unmet_and_badges_the_tier() {
        let p = profile();
        let v = family(&p, Family::Undead);
        assert_eq!(v.slots.len(), 2);
        let z = &v.slots[0];
        assert_eq!((z.name.as_str(), z.tag.as_str()), ("Zombie", "Tier IV"));
        assert_eq!(z.badge, Some(4));
        assert!(!z.locked);
        assert_eq!(z.progress, Some(("Progress to Tier V".into(), 61, 100)));
        assert!(z
            .rewards
            .contains(&SlotReward::HeadCentre("Bonuses".into())));
        let sk = &v.slots[1];
        assert!(sk.locked);
        assert_eq!(sk.tag, "Unmet");
        let deer = family(&p, Family::Wild)
            .slots
            .into_iter()
            .find(|s| s.bestiary == Some(Link::Mob(Kind::Deer)))
            .unwrap();
        assert!(deer.lit);
        assert_eq!(deer.progress, None);
    }

    #[test]
    fn a_mob_page_has_ten_tiers_coloured_by_status() {
        let v = mob(&profile(), Kind::Zombie);
        // Ten tiers, then one slot per Zombie drop.
        assert_eq!(
            v.slots.len(),
            10 + crate::creatures::drops::table(Kind::Zombie).len()
        );
        assert_eq!(v.slots[3].status, Some(Chat::Green.rgb()));
        assert_eq!(v.slots[4].status, Some(Chat::Yellow.rgb()));
        assert_eq!(v.slots[5].status, Some(Chat::Red.rgb()));
        assert_eq!(v.slots[9].bestiary, Some(Link::Tier(Kind::Zombie, 10)));
    }

    #[test]
    fn the_milestones_page_counts_tiers() {
        let p = profile();
        let v = milestones(&p);
        assert_eq!(v.slots.len() as u32, MILESTONES);
        // 4 zombie tiers + 10 deer tiers = 14: milestones I and II reached, III next.
        assert!(!v.slots[1].locked);
        assert_eq!(v.slots[2].status, Some(Chat::Yellow.rgb()));
        assert_eq!(v.slots[2].progress, Some((String::new(), 14, 15)));
    }

    #[test]
    fn counts_have_separators() {
        assert_eq!(count(0), "0");
        assert_eq!(count(999), "999");
        assert_eq!(count(1320), "1,320");
        assert_eq!(count(2_999_999), "2,999,999");
    }
}

#[cfg(test)]
mod step_tests {
    use super::*;

    #[test]
    fn tier_two_and_up_show_running_totals() {
        let e = crate::gameplay::bestiary::entry(Kind::Zombie);
        assert!(matches!(
            tier_rewards(e, 1)[0],
            SlotReward::StatGain { amount: 1, .. }
        ));
        assert!(matches!(
            tier_rewards(e, 4)[0],
            SlotReward::StatStep { from: 3, to: 4, .. }
        ));
        assert!(matches!(
            tier_rewards(e, 4).last(),
            Some(SlotReward::HearthXpStep { from: 15, to: 20 })
        ));
    }
}
