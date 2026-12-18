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
pub const STAGGER: f32 = 0.30;
/// Seconds the card stays before it leaves on its own, counted from the start.
pub const HOLD: f32 = 9.0;
/// Seconds the card takes to leave, on its own or after a click.
pub const EXIT: f32 = 0.40;
/// A click or the Collections key is ignored this long after the start, so the click that was breaking a block
/// when the tier landed does not close the card before it is seen.
pub const ARM: f32 = 0.9;
/// Particles in the burst, and the seconds each lives.
pub const SPARKS: usize = 26;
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
    /// The Hearth XP row: a dark gray "+" and an aqua amount.
    pub xp: bool,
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
        "ore_luck" => ("Ore Luck", "treasure_chance", None),
        "health" => ("Health", "spark", Some(Stat::Health)),
        "intelligence" => ("Intelligence", "spark", Some(Stat::Intelligence)),
        "chop_power" => ("Sweep", "spark", Some(Stat::ChopPower)),
        "wood_yield" => ("Wood Yield", "spark", Some(Stat::ForagingFortune)),
        "sapling_luck" => ("Sapling Luck", "spark", Some(Stat::ForagingFortune)),
        "farming_fortune" => ("Farming Fortune", "spark", Some(Stat::FarmingFortune)),
        "harvest_speed" => ("Harvest Speed", "spark", Some(Stat::FarmingFortune)),
        "seed_luck" => ("Seed Luck", "spark", Some(Stat::FarmingFortune)),
        "catch_luck" => ("Catch Luck", "spark", Some(Stat::FishingSpeed)),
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
                    colour: Chat::Gold.rgb(),
                    amount: n,
                    percent: false,
                    before: None,
                    code: "",
                    xp: true,
                }),
            }
        }
        u.buffs.push(Buff {
            name: "Hearth XP",
            icon: "xp",
            colour: Chat::Gold.rgb(),
            amount: crate::gameplay::collection::hearth_xp_for(key),
            percent: false,
            before: None,
            code: "E03D",
            xp: true,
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
                },
            ],
            recipes: Vec::new(),
            beast: Some(kind),
        })
    }

    /// The card's accent: the colour of its first buff, or gold.
    pub fn accent(&self) -> Rgb {
        if let Some(k) = self.beast {
            return crate::gameplay::bestiary::entry(k).colour.rgb();
        }
        Chat::Gold.rgb()
    }

    /// Reward rows, buffs then recipes: the order they appear in.
    pub fn rows(&self) -> usize {
        self.buffs.len() + self.recipes.len()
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
    /// The whole card's opacity.
    pub alpha: f32,
    /// The light line's reach during the wind-up (it then stays as the plate's top rule).
    pub line: f32,
    /// How open the plate is, from a line (0) to full height (1). Overshoots a little on the way.
    pub open: f32,
    /// The title and the item row.
    pub title: f32,
    /// The pips: the new one lights last.
    pub pips: f32,
    /// How far the card has lifted away while leaving (0 on screen).
    pub lift: f32,
    /// The glow around the plate: a flash as it opens, then a slow pulse.
    pub glow: f32,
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

/// When a reward row (`i`, counting buffs then recipes) starts to appear, in seconds from the start.
pub fn row_start(i: usize) -> f32 {
    WINDUP + UNFOLD * 0.6 + TITLE * 0.6 + i as f32 * STAGGER
}

/// How far row `i` has come at `age`, 0 to 1.
pub fn row_in(age: f32, i: usize) -> f32 {
    ease_out((age - row_start(i)) / 0.28)
}

/// The timeline of a card `age` seconds old that was dismissed at `dismissed` (seconds from the start). None
/// once it is over.
pub fn timeline(age: f32, dismissed: Option<f32>) -> Option<Timeline> {
    if age < 0.0 || !age.is_finite() {
        return None;
    }
    let leave_at = dismissed.map_or(HOLD, |d| d.min(HOLD));
    let out = (age - leave_at) / EXIT;
    if out >= 1.0 {
        return None;
    }
    let out = out.max(0.0);
    let line = ease_out(age / WINDUP);
    let open = ease_back((age - WINDUP) / UNFOLD);
    let t0 = WINDUP + UNFOLD * 0.6;
    let title = ease_out((age - t0) / TITLE);
    let pips = ease_out((age - t0 - TITLE * 0.4) / (TITLE * 1.2));
    let flash = (1.0 - ((age - WINDUP) / 0.5).clamp(0.0, 1.0)).powi(2);
    let pulse = 0.5 + 0.5 * (age * 2.4).sin();
    Some(Timeline {
        alpha: (1.0 - out * out).min((age / 0.08).clamp(0.0, 1.0)),
        line,
        open: open.max(0.0),
        title,
        pips,
        lift: out * out,
        glow: (flash * 0.9 + pulse * 0.18).clamp(0.0, 1.0),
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

/// The cards waiting to show and the one showing.
#[derive(Clone, Debug, Default)]
pub struct Queue {
    waiting: Vec<Unlock>,
    current: Option<Live>,
}

/// The card on screen.
#[derive(Clone, Debug)]
pub struct Live {
    pub unlock: Unlock,
    pub started: f32,
    pub dismissed: Option<f32>,
}

impl Queue {
    /// Adds a card. It shows now, or after the ones before it.
    pub fn push(&mut self, unlock: Unlock, now: f32) {
        self.waiting.push(unlock);
        self.step(now);
    }

    /// Starts the next card when none shows or the last one is over.
    pub fn step(&mut self, now: f32) {
        let over = self
            .current
            .as_ref()
            .is_some_and(|c| timeline(now - c.started, c.dismissed).is_none());
        if over {
            self.current = None;
        }
        if self.current.is_none() && !self.waiting.is_empty() {
            self.current = Some(Live {
                unlock: self.waiting.remove(0),
                started: now,
                dismissed: None,
            });
        }
    }

    /// The card showing and its timeline at `now`.
    pub fn live(&self, now: f32) -> Option<(&Live, Timeline)> {
        let c = self.current.as_ref()?;
        let t = timeline(now - c.started, c.dismissed)?;
        Some((c, t))
    }

    /// True while a card is on screen and armed, so a click or the Collections key can answer it.
    pub fn answerable(&self, now: f32) -> bool {
        self.live(now).is_some_and(|(c, _)| {
            let age = now - c.started;
            c.dismissed.is_none() && age >= ARM
        })
    }

    /// Dismisses the card showing. Returns true when there was an armed card to dismiss.
    pub fn dismiss(&mut self, now: f32) -> bool {
        if !self.answerable(now) {
            return false;
        }
        if let Some(c) = self.current.as_mut() {
            c.dismissed = Some(now - c.started);
        }
        true
    }

    /// Cards still waiting behind the one showing.
    pub fn waiting(&self) -> usize {
        self.waiting.len()
    }

    /// Sets the card showing by hand at `age` seconds in (capture presets).
    pub fn set_preset(&mut self, unlock: Unlock, now: f32, age: f32) {
        self.waiting.clear();
        self.current = Some(Live {
            unlock,
            started: now - age,
            dismissed: None,
        });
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
        let at = |a| timeline(a, None);
        let t0 = at(0.15).unwrap();
        assert!(t0.line > 0.3 && t0.open == 0.0);
        assert!(at(WINDUP + UNFOLD + TITLE + 0.5).unwrap().open > 0.99);
        assert!(at(HOLD - 0.1).unwrap().alpha > 0.99);
        assert!(at(HOLD + EXIT * 0.5).unwrap().alpha < 0.9);
        assert!(at(HOLD + EXIT + 0.01).is_none());
        assert!(at(-1.0).is_none() && at(f32::NAN).is_none());
    }

    #[test]
    fn a_dismissed_card_leaves_at_once_but_never_before_it_is_armed() {
        let mut q = Queue::default();
        q.push(Unlock::for_tier("cobble", 1).unwrap(), 10.0);
        assert!(!q.dismiss(10.2), "a click in the first moments is ignored");
        assert!(q.dismiss(11.0));
        assert!(q.live(11.0 + EXIT + 0.05).is_none());
        assert!(!q.dismiss(11.5), "nothing left to dismiss");
    }

    #[test]
    fn cards_queue_and_show_one_at_a_time() {
        let mut q = Queue::default();
        q.push(Unlock::for_tier("cobble", 1).unwrap(), 0.0);
        q.push(Unlock::for_tier("cobble", 2).unwrap(), 0.1);
        assert_eq!(q.waiting(), 1);
        assert_eq!(q.live(1.0).unwrap().0.unlock.tier, 1);
        q.step(HOLD + EXIT + 0.1);
        assert_eq!(q.live(HOLD + EXIT + 0.2).unwrap().0.unlock.tier, 2);
        assert_eq!(q.waiting(), 0);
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
}
