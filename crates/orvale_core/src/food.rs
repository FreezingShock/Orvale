//! Eating (16 Dec 2026): every cooked food gives attribute buffs for a while. Up to [`MAX_FOODS`] different foods
//! count at once, each with its own timer; eating the same food again refreshes its timer instead of taking a second
//! place. The buffs go into the stat totals as `Source::Food` (`stats::food_parts`).
//!
//! One table, [`FOODS`], says what each food is: its item key, its length in minutes (steps of five) and its buffs.
//! A new food (bread, stew) is one more row. Active foods are saved with the character as `meal` lines (`save/codec.rs`).
use crate::stats::Stat;
use terrane_core::moves::{joint, Beat, REST};

/// How many different foods can be active at once.
pub const MAX_FOODS: usize = 3;
/// Seconds of holding the button to finish one food.
pub const EAT_SECONDS: f32 = 1.6;
/// How many times the food is shoved to the face in one meal.
pub const BITES: u32 = 4;

/// One food: the item, how long its buffs last and what they are.
pub struct Food {
    pub key: &'static str,
    /// How long the buffs last. A multiple of five.
    pub minutes: u32,
    pub buffs: &'static [(Stat, f32)],
}

/// Every food. Cheap and quick foods last 5 minutes; the best fish and the venison last the longest so far (25 and
/// 20); 30 is left for the cooked dishes still to come.
pub const FOODS: &[Food] = &[
    Food {
        key: "orvale:apple",
        minutes: 5,
        buffs: &[(Stat::Speed, 5.0), (Stat::Regeneration, 1.0)],
    },
    Food {
        key: "orvale:pear",
        minutes: 5,
        buffs: &[(Stat::Speed, 5.0), (Stat::FarmingFortune, 10.0)],
    },
    Food {
        key: "orvale:cherry",
        minutes: 5,
        buffs: &[
            (Stat::Speed, 5.0),
            (Stat::Regeneration, 1.0),
            (Stat::ForagingFortune, 10.0),
        ],
    },
    Food {
        key: "orvale:wheat_bread",
        minutes: 15,
        buffs: &[
            (Stat::Health, 20.0),
            (Stat::Regeneration, 1.0),
            (Stat::FarmingFortune, 10.0),
        ],
    },
    Food {
        key: "orvale:barley_bread",
        minutes: 20,
        buffs: &[
            (Stat::Health, 25.0),
            (Stat::Defense, 5.0),
            (Stat::FarmingFortune, 15.0),
            (Stat::WisdomFarming, 5.0),
        ],
    },
    // Root-crop foods (17 Dec 2026): a golden carrot is the strongest healer of the farm foods, a baked potato a plain
    // filling one, and a slice of carrot cake (eaten off the cake block, `cake`) the sweetest of the three.
    Food {
        key: "orvale:golden_carrot",
        minutes: 20,
        buffs: &[
            (Stat::Health, 35.0),
            (Stat::Regeneration, 2.0),
            (Stat::FarmingFortune, 20.0),
            (Stat::XpGain, 3.0),
        ],
    },
    Food {
        key: "orvale:baked_potato",
        minutes: 15,
        buffs: &[
            (Stat::Health, 25.0),
            (Stat::Defense, 5.0),
            (Stat::Regeneration, 1.0),
        ],
    },
    Food {
        key: "orvale:carrot_cake_slice",
        minutes: 20,
        buffs: &[
            (Stat::Health, 30.0),
            (Stat::Speed, 10.0),
            (Stat::FarmingFortune, 15.0),
            (Stat::WisdomFarming, 5.0),
        ],
    },
    // Wheat sweets (17 Dec 2026): a slice of cherry pie off the pie block (`cake`), and two small baked snacks.
    Food {
        key: "orvale:cherry_pie_slice",
        minutes: 20,
        buffs: &[
            (Stat::Health, 25.0),
            (Stat::Regeneration, 2.0),
            (Stat::ForagingFortune, 15.0),
            (Stat::Speed, 5.0),
        ],
    },
    Food {
        key: "orvale:wheat_pretzel",
        minutes: 5,
        buffs: &[(Stat::Speed, 10.0), (Stat::FarmingFortune, 10.0)],
    },
    Food {
        key: "orvale:honey_biscuit",
        minutes: 10,
        buffs: &[
            (Stat::Speed, 10.0),
            (Stat::Regeneration, 2.0),
            (Stat::XpGain, 2.0),
        ],
    },
    Food {
        key: "orvale:cooked_rabbit",
        minutes: 10,
        buffs: &[
            (Stat::Speed, 10.0),
            (Stat::AttackSpeed, 1.0),
            (Stat::Regeneration, 1.0),
        ],
    },
    Food {
        key: "orvale:cooked_chicken",
        minutes: 10,
        buffs: &[
            (Stat::Health, 15.0),
            (Stat::Regeneration, 1.0),
            (Stat::Intelligence, 10.0),
        ],
    },
    Food {
        key: "orvale:cooked_mutton",
        minutes: 15,
        buffs: &[
            (Stat::Health, 35.0),
            (Stat::Defense, 10.0),
            (Stat::Regeneration, 1.0),
        ],
    },
    Food {
        key: "orvale:cooked_pork",
        minutes: 15,
        buffs: &[
            (Stat::Health, 30.0),
            (Stat::Strength, 10.0),
            (Stat::Defense, 5.0),
        ],
    },
    Food {
        key: "orvale:cooked_venison",
        minutes: 20,
        buffs: &[
            (Stat::Health, 40.0),
            (Stat::Strength, 15.0),
            (Stat::Defense, 10.0),
            (Stat::CritDamage, 5.0),
        ],
    },
    Food {
        key: "orvale:cooked_carp",
        minutes: 5,
        buffs: &[(Stat::FishingSpeed, 10.0), (Stat::Health, 10.0)],
    },
    Food {
        key: "orvale:cooked_perch",
        minutes: 5,
        buffs: &[(Stat::FishingSpeed, 10.0), (Stat::Speed, 5.0)],
    },
    Food {
        key: "orvale:cooked_trout",
        minutes: 10,
        buffs: &[
            (Stat::FishingSpeed, 15.0),
            (Stat::Regeneration, 1.0),
            (Stat::Defense, 5.0),
        ],
    },
    Food {
        key: "orvale:cooked_char",
        minutes: 10,
        buffs: &[
            (Stat::FishingSpeed, 15.0),
            (Stat::TreasureChance, 5.0),
            (Stat::Intelligence, 15.0),
        ],
    },
    Food {
        key: "orvale:cooked_catfish",
        minutes: 15,
        buffs: &[
            (Stat::Health, 25.0),
            (Stat::FishingSpeed, 20.0),
            (Stat::WisdomFishing, 5.0),
        ],
    },
    Food {
        key: "orvale:cooked_pike",
        minutes: 15,
        buffs: &[
            (Stat::Strength, 15.0),
            (Stat::CritChance, 3.0),
            (Stat::FishingSpeed, 15.0),
        ],
    },
    Food {
        key: "orvale:cooked_cod",
        minutes: 20,
        buffs: &[
            (Stat::Health, 30.0),
            (Stat::Defense, 10.0),
            (Stat::FishingSpeed, 20.0),
            (Stat::XpGain, 3.0),
        ],
    },
    Food {
        key: "orvale:cooked_bream",
        minutes: 25,
        buffs: &[
            (Stat::Health, 35.0),
            (Stat::TreasureChance, 10.0),
            (Stat::FishingSpeed, 25.0),
            (Stat::MagicFind, 5.0),
        ],
    },
];

/// The food an item key is, if it can be eaten.
pub fn of(key: &str) -> Option<&'static Food> {
    FOODS.iter().find(|f| f.key == key)
}

impl Food {
    /// How long the buffs last, in seconds.
    pub fn seconds(&self) -> f32 {
        self.minutes as f32 * 60.0
    }
}

/// One food whose buffs are running.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Active {
    pub key: &'static str,
    /// Seconds left.
    pub left: f32,
}

impl Active {
    /// The food's row.
    pub fn food(&self) -> &'static Food {
        of(self.key).expect("an active food is in the table")
    }

    /// The share of the full time left, 0 to 1.
    pub fn fraction(&self) -> f32 {
        (self.left / self.food().seconds()).clamp(0.0, 1.0)
    }
}

/// Why a food was not eaten.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The item is not a food.
    NotFood,
    /// Three other foods are already active.
    Full,
}

/// The foods whose buffs are running, oldest first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Meals {
    active: Vec<Active>,
}

impl Meals {
    pub fn active(&self) -> &[Active] {
        &self.active
    }

    /// Whether `key` could be eaten now: a food, and either already active (it refreshes) or a place is free.
    pub fn can_eat(&self, key: &str) -> Result<(), Refusal> {
        if of(key).is_none() {
            return Err(Refusal::NotFood);
        }
        if self.active.iter().any(|a| a.key == key) || self.active.len() < MAX_FOODS {
            Ok(())
        } else {
            Err(Refusal::Full)
        }
    }

    /// Eat `key`: its timer starts full, or goes back to full if it was running. Nothing changes on a refusal.
    pub fn eat(&mut self, key: &str) -> Result<(), Refusal> {
        self.can_eat(key)?;
        let food = of(key).expect("can_eat checked");
        match self.active.iter_mut().find(|a| a.key == key) {
            Some(a) => a.left = food.seconds(),
            None => self.active.push(Active {
                key: food.key,
                left: food.seconds(),
            }),
        }
        Ok(())
    }

    /// Run every timer down by `dt` seconds; a food whose time is up goes.
    pub fn tick(&mut self, dt: f32) {
        for a in &mut self.active {
            a.left -= dt;
        }
        self.active.retain(|a| a.left > 0.0);
    }

    /// Put a saved food back with `left` seconds. A key this build does not know, or a time that is not a finite
    /// number above zero, is dropped; the time is cut to the food's full length and a fourth food is ignored.
    pub fn restore(&mut self, key: &str, left: f32) {
        let Some(food) = of(key) else {
            return;
        };
        if !left.is_finite() || left <= 0.0 || self.active.len() >= MAX_FOODS {
            return;
        }
        if self.active.iter().any(|a| a.key == food.key) {
            return;
        }
        self.active.push(Active {
            key: food.key,
            left: left.min(food.seconds()),
        });
    }

    /// Drop every food (a death, a new world).
    pub fn clear(&mut self) {
        self.active.clear();
    }
}

/// A time left as the HUD writes it: `12:05`, or `45s` under a minute.
pub fn clock_text(left: f32) -> String {
    let s = left.max(0.0).ceil() as u32;
    if s < 60 {
        format!("{s}s")
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

/// A whole length as the tooltip writes it: `15 min`.
pub fn minutes_text(minutes: u32) -> String {
    format!("{minutes} min")
}

/// How far into bite `i` (0 to 1) the food is at time `t`, and which bite it is.
fn bite_phase(t: f32) -> (u32, f32) {
    let x = (t.max(0.0) * BITES as f32 / EAT_SECONDS).min(BITES as f32 - 1e-3);
    (x.floor() as u32, x.fract())
}

/// The pose of eating `t` seconds in, in the beat the held item and the arm both read. In first person only the food
/// shows (no hand): it comes up to the middle of the view and tips toward the player, then for each of [`BITES`]
/// bites it is pulled back a little, shoved in at the face with a quick jolt, and drops back while a bite's worth of it
/// is gone (`view_scale` steps down), with a small chew wobble between. `blend` (0 to 1) eases the pose in and out.
pub fn eat_beat(t: f32, blend: f32) -> Beat {
    let rise = (t / 0.25).clamp(0.0, 1.0);
    let rise = rise * rise * (3.0 - 2.0 * rise);
    let (i, ph) = bite_phase(t);
    // Wind up (rising away), shove down fast, then HOLD at the bottom through the chew before settling back, so a
    // sample at any phase of the cycle often finds the food low in the view.
    let push = if ph < 0.35 {
        let k = ph / 0.35;
        -0.35 * k * (2.0 - k)
    } else if ph < 0.5 {
        let k = (ph - 0.35) / 0.15;
        -0.35 + 1.35 * k * k
    } else if ph < 0.78 {
        1.0
    } else {
        let k = (ph - 0.78) / 0.22;
        1.0 - k * k * (3.0 - 2.0 * k)
    };
    // The bite lands as the shove ends (a bit past 55%); the food is smaller from then on, eased over a tenth.
    let landed = i as f32 + ((ph - 0.55) / 0.12).clamp(0.0, 1.0);
    // It is held a little smaller than at rest, and loses a bite's worth each bite.
    let shrink = 0.4 + (landed / BITES as f32) * 0.35;
    let chew = (t * 34.0).sin() * 0.02 * (1.0 - (ph - 0.6).abs().min(0.4) / 0.4) * rise;
    let mut b = REST;
    // First person: the food sits at the middle of the view (the material rest place is low right), nearer the
    // player, tipped up toward the face; the shove carries it up and in, and tips it further.
    // The mouth is below the view's bottom edge and toward the player: each shove carries the food down and in until
    // it fills the bottom of the screen, and the wind-up lifts it away and up.
    b.view_pos = [
        -0.4 * rise + chew,
        0.24 * rise - 0.14 * push * rise,
        -0.04 * rise - 0.06 * push * rise,
    ];
    b.view_rot = [
        0.4 * rise + 0.5 * push * rise,
        0.0,
        -0.1 * rise + chew * 3.0,
    ];
    b.view_scale = -shrink * rise;
    // Third person: the arm comes up to the mouth with the elbow folded.
    b.arm = joint(1.0 + 0.6 * push.max(0.0), 0.0, 0.0);
    b.elbow = 1.5 * rise;
    b.head = joint(0.1 * push.max(0.0), 0.0, 0.0);
    b.wrist = 0.6 * rise;
    b.scaled(blend.clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_food_is_an_item_with_a_five_minute_step_and_buffs() {
        for f in FOODS {
            assert!(
                crate::gameplay::data::material(f.key).is_some(),
                "{}",
                f.key
            );
            assert!(f.minutes % 5 == 0 && f.minutes >= 5, "{}", f.key);
            assert!(!f.buffs.is_empty(), "{}", f.key);
        }
        let mut keys: Vec<_> = FOODS.iter().map(|f| f.key).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), FOODS.len());
    }

    #[test]
    fn three_different_foods_fit_and_a_fourth_is_refused() {
        let mut m = Meals::default();
        for f in &FOODS[..3] {
            assert_eq!(m.eat(f.key), Ok(()));
        }
        assert_eq!(m.eat(FOODS[3].key), Err(Refusal::Full));
        assert_eq!(m.active().len(), 3);
        assert_eq!(m.eat("orvale:raw_pork"), Err(Refusal::NotFood));
    }

    #[test]
    fn the_same_food_again_refreshes_its_timer() {
        let mut m = Meals::default();
        m.eat("orvale:cooked_cod").unwrap();
        m.tick(100.0);
        assert!(m.active()[0].left < of("orvale:cooked_cod").unwrap().seconds());
        m.eat("orvale:cooked_cod").unwrap();
        assert_eq!(m.active().len(), 1);
        assert_eq!(m.active()[0].left, 20.0 * 60.0);
    }

    #[test]
    fn a_food_ends_when_its_time_is_up_and_frees_its_place() {
        let mut m = Meals::default();
        m.eat("orvale:cherry").unwrap();
        m.tick(299.0);
        assert_eq!(m.active().len(), 1);
        m.tick(2.0);
        assert!(m.active().is_empty());
    }

    #[test]
    fn a_restored_food_keeps_its_time_and_bad_ones_are_dropped() {
        let mut m = Meals::default();
        m.restore("orvale:cooked_cod", 600.5);
        m.restore("orvale:cooked_cod", 5.0);
        m.restore("orvale:no_such_food", 5.0);
        m.restore("orvale:cherry", f32::NAN);
        m.restore("orvale:cooked_pork", 99999.0);
        assert_eq!(m.active().len(), 2);
        assert_eq!(m.active()[0].left, 600.5);
        assert_eq!(m.active()[1].left, 900.0);
    }

    #[test]
    fn the_clock_reads_minutes_and_seconds() {
        assert_eq!(clock_text(725.0), "12:05");
        assert_eq!(clock_text(45.2), "46s");
        assert_eq!(minutes_text(15), "15 min");
    }

    #[test]
    fn the_pose_is_rest_at_zero_blend_and_moves_with_the_bites() {
        assert_eq!(eat_beat(0.5, 0.0), REST);
        let up = eat_beat(0.3, 1.0);
        assert!(up.view_pos != REST.view_pos);
        assert_ne!(eat_beat(0.3, 1.0), eat_beat(0.5, 1.0));
    }
}
