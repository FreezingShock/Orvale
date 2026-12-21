//! The player's health: what hurts it, how it comes back, and what death does.
//!
//! Pure rules, no graphics and no clock of its own: the app feeds it the frame time, the body's height and whether
//! it is in water. The numbers are placeholders for the balance pass, written where the rule is.
//!
//! - Damage is reduced by Defense with the wiki's shape: taken = amount x 100 / (100 + Defense), so Defense 100
//!   halves a hit (`stats::Totals`, the same Defense the tooltips show).
//! - Falls: a fall up to `SAFE_FALL` blocks does nothing. Each block past it costs `FALL_PER_BLOCK` health before
//!   Defense. Water cancels a fall, and so does flight. Fall Guard (enchant Cushion) takes its percent off first.
//! - Ward (enchant Sanctum) takes its percent off every hit. It multiplies, so it can go before or after Defense; the
//!   app applies it with `warded` before `Vitals::hurt`. Every new damage source must go through `warded`.
//! - Regeneration: after `REGEN_DELAY` seconds with no hurt, health comes back at `REGEN_BASE` plus the Regeneration
//!   stat each second, up to the Health total.
//! - Breath: with the eye under water, air runs out over `BREATH_PER_POINT` seconds per Respiration point (base 30,
//!   so 15 s). In air it refills in `BREATH_REFILL` seconds. With none left, each `DROWN_EVERY` seconds takes
//!   `DROWN_SHARE` of the maximum health: Ward applies, Defense does not. Creative and Spectator never drown.
//! - Death: health at zero. The app shows the death screen for `DEATH_SCREEN` seconds, then calls `respawn`.

use crate::mode::GameMode;
use crate::stats::{Stat, Totals};

/// Blocks a body can fall with no damage.
pub const SAFE_FALL: f32 = 3.0;
/// Health lost per block fallen past `SAFE_FALL`, before Defense.
pub const FALL_PER_BLOCK: f32 = 5.0;
/// Seconds without damage before health starts to come back.
pub const REGEN_DELAY: f32 = 5.0;
/// Extra health per second on top of the Health Regen total (which starts at 3).
pub const REGEN_BASE: f32 = 0.0;
/// Seconds the bar stays lit after a hit, and the fade time of the damage label.
pub const HURT_FLASH: f32 = 0.35;
/// Seconds the damage label rises and fades after a hit.
pub const LABEL_TIME: f32 = 1.0;
/// Seconds a hit's screen shake takes to die away.
pub const SHAKE_TIME: f32 = 0.3;
/// The largest screen shake, in radians of view turn, for a hit that takes all of the health.
pub const SHAKE_MAX: f32 = 0.06;
/// Seconds the death screen lasts before the respawn.
pub const DEATH_SCREEN: f32 = 2.0;

/// Seconds of breath per point of Respiration.
pub const BREATH_PER_POINT: f32 = 0.5;
/// Seconds to refill an empty breath bar in air.
pub const BREATH_REFILL: f32 = 3.0;
/// Seconds between drowning hits once the breath is gone.
pub const DROWN_EVERY: f32 = 1.0;
/// The share of the maximum health one drowning hit takes, before Ward.
pub const DROWN_SHARE: f32 = 0.1;

/// Breath's maximum in seconds: the Respiration total times `BREATH_PER_POINT`, never below 1.
pub fn max_breath(t: &Totals) -> f32 {
    (t.get(Stat::Respiration) * BREATH_PER_POINT).max(1.0)
}

/// Health's maximum: the Health total, never below 1.
pub fn max_health(t: &Totals) -> f32 {
    t.get(Stat::Health).max(1.0)
}

/// Damage after Defense: `amount x 100 / (100 + defense)`. A negative Defense is treated as zero.
pub fn after_defense(amount: f32, defense: f32) -> f32 {
    amount * 100.0 / (100.0 + defense.max(0.0))
}

/// Health lost from a fall of `blocks`, before Defense. Zero up to `SAFE_FALL`.
pub fn fall_damage(blocks: f32) -> f32 {
    (blocks - SAFE_FALL).max(0.0) * FALL_PER_BLOCK
}

/// A hit after Ward: `amount x (1 - Ward / 100)`, with Ward clamped to 0 to `enchant::WARD_CAP`.
pub fn warded(amount: f32, t: &Totals) -> f32 {
    let ward = t
        .get(Stat::Ward)
        .clamp(0.0, crate::gameplay::enchant::WARD_CAP);
    amount * (1.0 - ward / 100.0)
}

/// A fall's loss before Defense, with this player's Fall Guard and Ward taken off.
pub fn fall_loss(blocks: f32, t: &Totals) -> f32 {
    let guard = t
        .get(Stat::FallGuard)
        .clamp(0.0, crate::gameplay::enchant::FALL_GUARD_CAP);
    warded(fall_damage(blocks) * (1.0 - guard / 100.0), t)
}

/// Health and its timers. The HUD reads `hp`, `flash`, `label` and `label_age`; the app writes the rest through the methods.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vitals {
    /// Current health, from 0 to the maximum.
    pub hp: f32,
    /// Seconds since the last hit. Regeneration waits for `REGEN_DELAY`.
    pub since_hurt: f32,
    /// 1 at the moment of a hit, falling to 0 over `HURT_FLASH`. The HUD bar brightens with it.
    pub flash: f32,
    /// The health lost in the latest hit, shown as a label beside the bar. Hits close together add up.
    pub label: f32,
    /// Seconds since the label last changed. The label fades over `LABEL_TIME`.
    pub label_age: f32,
    /// The view shake left, in radians of turn. Set by a hit in proportion to the loss, and dying away over `SHAKE_TIME`.
    pub shake: f32,
    /// Seconds the body has been dead. Zero while alive.
    pub dead_for: f32,
    /// Whether the body is dead. Set when health reaches zero, cleared by `respawn`.
    pub dead: bool,
    /// Mana spent and not yet back. Mana left is the Intelligence total less this, so a change of gear never strands
    /// a stale current value.
    pub mana_used: f32,
    /// Seconds of breath used. Breath left is the maximum less this, as for mana. Zero is a full bar.
    pub air_used: f32,
    /// Seconds spent with no breath since the last drowning hit.
    pub drown_timer: f32,
}

impl Vitals {
    /// Full health at the given maximum.
    pub fn full(max: f32) -> Self {
        Self {
            hp: max,
            since_hurt: REGEN_DELAY,
            flash: 0.0,
            label: 0.0,
            label_age: LABEL_TIME,
            shake: 0.0,
            dead_for: 0.0,
            dead: false,
            mana_used: 0.0,
            air_used: 0.0,
            drown_timer: 0.0,
        }
    }

    /// Hurt the body by `amount` before Defense. Returns the health lost. Does nothing while dead. A hit that
    /// reduces health to zero or below kills the body.
    pub fn hurt(&mut self, amount: f32, defense: f32, max: f32) -> f32 {
        if self.dead || amount <= 0.0 {
            return 0.0;
        }
        let taken = after_defense(amount, defense).min(self.hp);
        self.hp = (self.hp - taken).max(0.0);
        self.since_hurt = 0.0;
        self.flash = 1.0;
        self.label = if self.label_age < LABEL_TIME {
            self.label + taken
        } else {
            taken
        };
        self.label_age = 0.0;
        self.shake = self.shake.max(SHAKE_MAX * (taken / max).min(1.0));
        if self.hp <= 0.0 {
            self.dead = true;
            self.dead_for = 0.0;
        }
        self.clamp(max);
        taken
    }

    /// Move the timers on by `dt` seconds and regenerate. `regen` is the Regeneration stat.
    pub fn tick(&mut self, dt: f32, regen: f32, max: f32) {
        if self.dead {
            self.dead_for += dt;
            return;
        }
        self.since_hurt += dt;
        self.flash = (self.flash - dt / HURT_FLASH).max(0.0);
        self.label_age += dt;
        self.shake = (self.shake - SHAKE_MAX * dt / SHAKE_TIME).max(0.0);
        if self.since_hurt >= REGEN_DELAY && self.hp < max {
            self.hp = (self.hp + (REGEN_BASE + regen.max(0.0)) * dt).min(max);
        }
        self.clamp(max);
    }

    /// Mana left out of `max` (the Intelligence total).
    pub fn mana(&self, max: f32) -> f32 {
        (max - self.mana_used).clamp(0.0, max.max(0.0))
    }

    /// Spends `cost` mana out of `max` if there is that much left. Returns whether it was spent. Nothing while dead.
    pub fn spend_mana(&mut self, cost: f32, max: f32) -> bool {
        if self.dead || self.mana(max) < cost {
            return false;
        }
        self.mana_used = (self.mana_used + cost).min(max.max(0.0));
        true
    }

    /// Mana comes back at `regen` percent of the total a second (the Mana Regen stat, base 2).
    pub fn tick_mana(&mut self, dt: f32, max: f32, regen: f32) {
        self.mana_used =
            (self.mana_used - regen.max(0.0) * 0.01 * max.max(0.0) * dt).clamp(0.0, max.max(0.0));
    }

    /// Breath left in seconds, out of `max`.
    pub fn air(&self, max: f32) -> f32 {
        (max - self.air_used).clamp(0.0, max.max(0.0))
    }

    /// Move the breath on by `dt` seconds. `under` is whether the eye is under water. Returns whether a drowning hit
    /// is due now; the caller applies it. Nothing moves while dead.
    pub fn tick_breath(&mut self, dt: f32, under: bool, max: f32) -> bool {
        if self.dead {
            return false;
        }
        if !under {
            self.air_used = (self.air_used - max * dt / BREATH_REFILL).clamp(0.0, max);
            self.drown_timer = 0.0;
            return false;
        }
        // The frame that empties the bar does not count toward the first hit.
        let was_empty = self.air_used >= max;
        self.air_used = (self.air_used + dt).min(max);
        if !was_empty {
            return false;
        }
        self.drown_timer += dt;
        if self.drown_timer < DROWN_EVERY {
            return false;
        }
        self.drown_timer -= DROWN_EVERY;
        true
    }

    /// One step of breathing for this player: the whole drowning rule. Creative and Spectator hold a full bar.
    /// Returns the hit to take now, after Ward and with no Defense, when one is due.
    pub fn breathe(&mut self, dt: f32, submerged: bool, mode: GameMode, t: &Totals) -> Option<f32> {
        if mode.is_creative() || mode == GameMode::Spectator {
            self.air_used = 0.0;
            self.drown_timer = 0.0;
            return None;
        }
        self.tick_breath(dt, submerged, max_breath(t))
            .then(|| warded(max_health(t) * DROWN_SHARE, t))
    }

    /// Bring the body back to full health at the plaza, with the hit timers cleared.
    pub fn respawn(&mut self, max: f32) {
        *self = Self::full(max);
    }

    fn clamp(&mut self, max: f32) {
        self.hp = self.hp.clamp(0.0, max);
    }
}

impl Default for Vitals {
    /// Full health at the base maximum (100), before any gear is counted.
    fn default() -> Self {
        Self::full(100.0)
    }
}

/// Tracks one fall: the highest point of the body since it left the ground, and the landing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fall {
    airborne: bool,
    peak: f32,
    /// The feet height on the last frame the body was on the ground. A fall starts from here, not from the first
    /// airborne frame, which has already dropped one physics step (that step was lost at low frame rates).
    ground: f32,
}

impl Fall {
    /// Mark where the body is resting before the physics step: a body on the ground at `feet_y` is where a fall
    /// starts, even if the step moves it (the spawn settle or a teleport). Does nothing while airborne.
    pub fn rest_at(&mut self, feet_y: f32, on_ground: bool) {
        if on_ground && !self.airborne {
            self.ground = feet_y;
        }
    }

    /// Feed the body's state each frame. Returns the fall in blocks when the body lands, and `None` otherwise.
    /// Water and flight cancel a fall in progress.
    pub fn update(
        &mut self,
        feet_y: f32,
        on_ground: bool,
        in_water: bool,
        flying: bool,
    ) -> Option<f32> {
        if on_ground || in_water || flying {
            let landed = self.airborne && on_ground && !in_water && !flying;
            let blocks = if landed { self.peak - feet_y } else { 0.0 };
            self.airborne = false;
            if on_ground {
                self.ground = feet_y;
            }
            self.peak = feet_y;
            return (blocks > 0.0).then_some(blocks);
        }
        if !self.airborne {
            self.airborne = true;
            self.peak = self.ground.max(feet_y);
        }
        self.peak = self.peak.max(feet_y);
        None
    }
}

#[cfg(test)]
mod mana_tests {
    use super::*;

    #[test]
    fn mana_is_spent_only_when_there_is_enough_and_comes_back() {
        let mut v = Vitals::full(100.0);
        assert_eq!(v.mana(100.0), 100.0);
        assert!(v.spend_mana(70.0, 100.0));
        assert!(!v.spend_mana(40.0, 100.0), "30 left is not enough for 40");
        assert_eq!(v.mana(100.0), 30.0);
        v.tick_mana(5.0, 100.0, 2.0);
        assert!(
            (v.mana(100.0) - 40.0).abs() < 1e-4,
            "2% of 100 a second for 5 s"
        );
        v.tick_mana(100.0, 100.0, 2.0);
        assert_eq!(v.mana(100.0), 100.0);
        // A smaller total after a gear change never leaves more mana than the total.
        assert!(v.spend_mana(50.0, 100.0));
        assert_eq!(v.mana(40.0), 0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breath_runs_out_drowns_once_a_second_and_refills_in_air() {
        let mut v = Vitals::full(100.0);
        assert!(!v.tick_breath(14.0, true, 15.0));
        assert!((v.air(15.0) - 1.0).abs() < 1e-4);
        assert!(!v.tick_breath(1.0, true, 15.0), "empty, but not yet a hit");
        assert!(!v.tick_breath(0.75, true, 15.0));
        assert!(
            v.tick_breath(0.25, true, 15.0),
            "one second after it emptied"
        );
        assert!(!v.tick_breath(0.25, true, 15.0));
        assert!(!v.tick_breath(1.5, false, 15.0));
        assert!(
            (v.air(15.0) - 7.5).abs() < 1e-4,
            "half back in half the refill"
        );
        v.tick_breath(10.0, false, 15.0);
        assert_eq!(v.air(15.0), 15.0);
        v.tick_breath(20.0, true, 15.0);
        v.respawn(100.0);
        assert_eq!(v.air(15.0), 15.0);
    }

    #[test]
    fn only_a_body_that_can_drown_is_hurt() {
        let t = crate::stats::totals(&crate::gameplay::profile::Profile::new());
        let mut v = Vitals::full(100.0);
        for _ in 0..100 {
            assert_eq!(v.breathe(1.0, true, GameMode::Creative, &t), None);
        }
        v.breathe(15.0, true, GameMode::Survival, &t);
        let hit = v.breathe(1.0, true, GameMode::Survival, &t);
        assert_eq!(hit, Some(max_health(&t) * DROWN_SHARE));
    }

    #[test]
    fn breath_is_fifteen_seconds_at_base_respiration() {
        let t = crate::stats::totals(&crate::gameplay::profile::Profile::new());
        assert_eq!(max_breath(&t), 15.0);
    }

    #[test]
    fn defense_halves_a_hit_at_one_hundred() {
        assert!((after_defense(72.0, 100.0) - 36.0).abs() < 1e-4);
        assert!((after_defense(72.0, 0.0) - 72.0).abs() < 1e-4);
        assert!(
            (after_defense(72.0, -5.0) - 72.0).abs() < 1e-4,
            "negative defense counts as none"
        );
    }

    #[test]
    fn fall_guard_and_ward_cut_a_fall_and_stop_at_their_caps() {
        use crate::gameplay::enchant::Enchantment;
        use crate::gameplay::item::{Armour, Gear};
        let mut profile = crate::gameplay::profile::Profile::new();
        let bare = crate::stats::totals(&profile);
        assert_eq!(fall_loss(13.0, &bare), fall_damage(13.0));
        let mut boots = Gear::new("orvale:forgeplate_boots");
        boots.enchants = vec![
            Enchantment {
                key: "orvale:cushion",
                level: 5,
            },
            Enchantment {
                key: "orvale:sanctum",
                level: 5,
            },
        ];
        profile.equipment.armour[Armour::Boots.index()] = Some(boots);
        let t = crate::stats::totals(&profile);
        // Cushion V is 60% and Sanctum V is 5%: 50 x 0.4 x 0.95 = 19.
        assert!((fall_loss(13.0, &t) - 19.0).abs() < 1e-3);
        let mut heavy = crate::gameplay::profile::Profile::new();
        let mut b = Gear::new("orvale:forgeplate_boots");
        b.enchants = vec![Enchantment {
            key: "orvale:cushion",
            level: 10,
        }];
        heavy.equipment.armour[Armour::Boots.index()] = Some(b);
        let t = crate::stats::totals(&heavy);
        assert!(
            (fall_loss(13.0, &t) - 10.0).abs() < 1e-3,
            "Fall Guard stops at 80%"
        );
    }

    #[test]
    fn falls_are_safe_to_three_blocks_then_cost_per_block() {
        assert_eq!(fall_damage(0.5), 0.0);
        assert_eq!(fall_damage(SAFE_FALL), 0.0);
        assert!((fall_damage(5.0) - 2.0 * FALL_PER_BLOCK).abs() < 1e-4);
    }

    #[test]
    fn a_hit_lowers_health_after_defense_and_flashes() {
        let mut v = Vitals::full(100.0);
        let lost = v.hurt(40.0, 100.0, 100.0);
        assert!((lost - 20.0).abs() < 1e-4);
        assert!((v.hp - 80.0).abs() < 1e-4);
        assert_eq!(v.flash, 1.0);
        assert!((v.label - 20.0).abs() < 1e-4, "the label shows the loss");
        assert!(
            v.shake > 0.0 && v.shake <= SHAKE_MAX,
            "a hit shakes the view a little"
        );
        assert!(!v.dead);
    }

    #[test]
    fn hits_close_together_add_up_on_the_label_and_a_late_hit_restarts_it() {
        let mut v = Vitals::full(100.0);
        v.hurt(10.0, 0.0, 100.0);
        v.tick(0.2, 0.0, 100.0);
        v.hurt(5.0, 0.0, 100.0);
        assert!(
            (v.label - 15.0).abs() < 1e-4,
            "second hit is added: {}",
            v.label
        );
        v.tick(LABEL_TIME + 0.1, 0.0, 100.0);
        v.hurt(3.0, 0.0, 100.0);
        assert!((v.label - 3.0).abs() < 1e-4, "after the fade it restarts");
    }

    #[test]
    fn health_never_goes_below_zero_and_death_is_set() {
        let mut v = Vitals::full(100.0);
        let lost = v.hurt(500.0, 0.0, 100.0);
        assert!((lost - 100.0).abs() < 1e-4);
        assert_eq!(v.hp, 0.0);
        assert!(v.dead);
        assert_eq!(
            v.hurt(10.0, 0.0, 100.0),
            0.0,
            "a dead body takes no more damage"
        );
    }

    #[test]
    fn regeneration_waits_then_climbs_to_the_maximum() {
        let mut v = Vitals::full(100.0);
        v.hurt(50.0, 0.0, 100.0);
        v.tick(REGEN_DELAY - 0.5, 0.0, 100.0);
        assert!((v.hp - 50.0).abs() < 1e-4, "no regen inside the delay");
        v.tick(1.0, 3.0, 100.0);
        assert!(
            v.hp > 50.0 && v.hp < 60.0,
            "regen runs after the delay: {}",
            v.hp
        );
        v.tick(1000.0, 3.0, 100.0);
        assert_eq!(v.hp, 100.0);
    }

    #[test]
    fn respawn_restores_full_health_and_clears_death() {
        let mut v = Vitals::full(100.0);
        v.hurt(1000.0, 0.0, 100.0);
        v.tick(0.5, 0.0, 100.0);
        v.respawn(100.0);
        assert!(!v.dead);
        assert_eq!(v.hp, 100.0);
        assert_eq!(v.label, 0.0);
    }

    #[test]
    fn a_fall_reports_its_height_on_landing() {
        let mut f = Fall::default();
        assert_eq!(
            f.update(10.0, true, false, false),
            None,
            "standing does nothing"
        );
        assert_eq!(
            f.update(10.0, false, false, false),
            None,
            "leaving the ground starts it"
        );
        assert_eq!(
            f.update(12.0, false, false, false),
            None,
            "rising climbs the peak"
        );
        assert_eq!(f.update(9.0, false, false, false), None);
        assert_eq!(
            f.update(9.0, true, false, false),
            Some(3.0),
            "land: peak 12 to feet 9"
        );
    }

    #[test]
    fn a_fall_starts_from_the_last_ground_height_not_the_first_airborne_frame() {
        // Standing at 12 (a ledge top), then the first airborne frame has already dropped to 11.84.
        let mut f = Fall::default();
        f.update(12.0, true, false, false);
        assert_eq!(f.update(11.84, false, false, false), None);
        let blocks = f.update(6.0, true, false, false).expect("a landing");
        assert!(
            (blocks - 6.0).abs() < 1e-4,
            "the full 6 blocks count: {blocks}"
        );
    }

    #[test]
    fn a_body_set_down_in_the_air_counts_from_where_it_was_put() {
        // Grounded at 61 (a teleport keeps on_ground), the first airborne frame is already at 60.84.
        let mut f = Fall::default();
        f.update(55.0, true, false, false);
        f.update(61.0, true, false, false);
        assert_eq!(f.update(60.84, false, false, false), None);
        let blocks = f.update(55.0, true, false, false).expect("a landing");
        assert!(
            (blocks - 6.0).abs() < 1e-4,
            "the full 6 blocks count: {blocks}"
        );
    }

    #[test]
    fn water_and_flight_cancel_a_fall() {
        let mut f = Fall::default();
        f.update(20.0, false, false, false);
        assert_eq!(
            f.update(10.0, false, true, false),
            None,
            "entering water cancels"
        );
        assert_eq!(
            f.update(10.0, true, false, false),
            None,
            "landing after water is not a fall"
        );
        f.update(20.0, false, false, false);
        assert_eq!(
            f.update(10.0, true, false, true),
            None,
            "flying lands without damage"
        );
    }
}
