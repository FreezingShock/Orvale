//! The block info panel's rules: what a block needs to be broken, whether the held tool suits it, the panel's
//! words, and its timeline (open, change of target, close). The drawing is in `orvale_game/src/block_info.rs`.
//! Pure maths and table lookups, so the tests run without a window.
use terrane_core::registry::Tool;

use crate::blocks;
use crate::breaking::Held;
use crate::gameplay::data;

/// Seconds the panel takes to open.
pub const OPEN: f32 = 0.30;
/// Seconds the panel takes to close.
pub const CLOSE: f32 = 0.18;
/// Seconds a change of target takes: the old row leaves, the new one comes in, the plate's width follows.
pub const CHANGE: f32 = 0.24;
/// Seconds the check or cross takes to settle when it flips.
pub const MARK: f32 = 0.32;
/// Seconds the aim may leave every block before the panel closes, so a sweep across a gap does not flicker it.
pub const GRACE: f32 = 0.22;

/// What a block needs to be broken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Need {
    /// Nothing can break it.
    Unbreakable,
    /// Any hand breaks it at full speed (plants, sand by hand-class blocks).
    Hand,
    /// A tool of this class at `tier` or better (1 wood, 2 stone, 3 iron). `strict` is true when nothing weaker
    /// can break it at all (ores), false when a weaker tool or a hand only breaks it slowly.
    Tool { class: Tool, tier: u8, strict: bool },
}

/// What the block with this name needs, or None for an unknown name.
pub fn need(name: &str) -> Option<Need> {
    let def = blocks::REGISTRY.id_of(name).and_then(blocks::def)?;
    Some(if def.hardness.is_none() {
        Need::Unbreakable
    } else if def.instabreak || def.tool == Tool::Hand {
        Need::Hand
    } else {
        Need::Tool {
            class: def.tool,
            tier: def.power.max(1),
            strict: def.power > 0,
        }
    })
}

/// Whether the held tool suits the need: right class and tier. A hand need is always met; an unbreakable block
/// never is.
pub fn suits(need: Need, held: Held) -> bool {
    match need {
        Need::Unbreakable => false,
        Need::Hand => true,
        Need::Tool { class, tier, .. } => held.class == class && held.tier >= tier,
    }
}

/// The item key of the tool to show for a need: the lowest tier that suits it (`orvale:stone_pickaxe`).
pub fn tool_key(need: Need) -> Option<&'static str> {
    let Need::Tool { class, tier, .. } = need else {
        return None;
    };
    let material = match tier {
        0 | 1 => "wood",
        2 => "stone",
        _ => "iron",
    };
    let kind = class_word(class)?;
    let key = format!("orvale:{material}_{kind}");
    data::item(&key).map(|d| d.key)
}

fn class_word(class: Tool) -> Option<&'static str> {
    Some(match class {
        Tool::Pick => "pickaxe",
        Tool::Axe => "axe",
        Tool::Shovel => "shovel",
        Tool::Hoe => "hoe",
        Tool::Hand => return None,
    })
}

/// The panel's second line: what breaks the block, in words ("Stone Pickaxe or better", "Any Axe", "By hand").
pub fn need_line(need: Need) -> String {
    match need {
        Need::Unbreakable => "Unbreakable".into(),
        Need::Hand => "Breaks by hand".into(),
        Need::Tool {
            class,
            tier,
            strict,
        } => {
            let word = match class {
                Tool::Pick => "Pickaxe",
                Tool::Axe => "Axe",
                Tool::Shovel => "Shovel",
                Tool::Hoe => "Hoe",
                Tool::Hand => "Hand",
            };
            if !strict {
                format!("Any {word}")
            } else {
                let tier = match tier {
                    1 => "Wood",
                    2 => "Stone",
                    _ => "Iron",
                };
                format!("{tier} {word} or better")
            }
        }
    }
}

/// The block's name as the player reads it: its material's name, else its key in title case (`oak_log` reads
/// "Oak Log").
pub fn display_name(name: &str) -> String {
    // One name for a family: no facing or state (`variants`).
    let family = crate::variants::family_key(name);
    let name = family.as_str();
    match name {
        "apple_hang" => return "Apple".to_string(),
        "pear_hang" => return "Pear".to_string(),
        "apple_stem" => return "Apple Stalk".to_string(),
        "pear_stem" => return "Pear Stalk".to_string(),
        _ => {}
    }
    if let Some(n) = crate::leaf_types::name_of(name) {
        return n.to_string();
    }
    if let Some(m) = data::material(name) {
        return m.name.to_string();
    }
    name.split('_')
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut c = w.chars();
            c.next()
                .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The panel's state over time. Every field is a time on the app's clock, so a capture can pose any moment.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Track {
    /// The block shown now (its key), and the one it replaced while a change plays.
    pub current: Option<&'static str>,
    pub previous: Option<&'static str>,
    /// When the panel began to open, when the target last changed, when the mark last flipped.
    pub opened_at: f32,
    pub changed_at: f32,
    pub mark_at: f32,
    /// Whether the held tool suits the current block.
    pub ok: bool,
    /// When the aim left every block, and when the panel began to close.
    pub lost_at: Option<f32>,
    pub closed_at: Option<f32>,
}

impl Track {
    /// One frame's aim: the block key under the crosshair (None for none) and whether the held tool suits it.
    pub fn aim(&mut self, target: Option<&'static str>, ok: bool, now: f32) {
        match target {
            Some(key) => {
                self.lost_at = None;
                if self.current.is_none() || self.closed_at.is_some() {
                    // A fresh open, or a reopen partway through a close: carry on from the shown amount.
                    let shown = self.closing_alpha(now);
                    self.opened_at = now - shown * OPEN;
                    self.closed_at = None;
                    if self.current != Some(key) {
                        self.previous = None;
                        self.changed_at = -1.0e6;
                    }
                    self.current = Some(key);
                    self.mark_at = -1.0e6;
                    self.ok = ok;
                    return;
                }
                if self.current != Some(key) {
                    self.previous = self.current;
                    self.current = Some(key);
                    self.changed_at = now;
                }
                if self.ok != ok {
                    self.ok = ok;
                    self.mark_at = now;
                }
            }
            None => {
                if self.current.is_none() || self.closed_at.is_some() {
                    return;
                }
                let lost = *self.lost_at.get_or_insert(now);
                if now - lost >= GRACE {
                    self.closed_at = Some(now);
                }
            }
        }
    }

    /// How shown the panel still is during a close (1 at its start), or 0 when it is not on screen.
    fn closing_alpha(&self, now: f32) -> f32 {
        match (self.current, self.closed_at) {
            (None, _) => 0.0,
            (Some(_), Some(c)) => 1.0 - ((now - c) / CLOSE).clamp(0.0, 1.0),
            (Some(_), None) => 0.0,
        }
    }

    /// The panel's poses at `now`, or None once it is fully closed.
    pub fn pose(&self, now: f32) -> Option<Pose> {
        self.current?;
        let open = ((now - self.opened_at) / OPEN).clamp(0.0, 1.0);
        let close = self
            .closed_at
            .map_or(0.0, |c| ((now - c) / CLOSE).clamp(0.0, 1.0));
        if close >= 1.0 {
            return None;
        }
        Some(Pose {
            open,
            close,
            change: ((now - self.changed_at) / CHANGE).clamp(0.0, 1.0),
            mark: ((now - self.mark_at) / MARK).clamp(0.0, 1.0),
        })
    }
}

/// Linear progress of each move at one moment, 0 to 1. The drawing eases them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub open: f32,
    pub close: f32,
    pub change: f32,
    pub mark: f32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ores_need_their_tier() {
        let n = need("iron_ore").unwrap();
        assert_eq!(
            n,
            Need::Tool {
                class: Tool::Pick,
                tier: 2,
                strict: true
            }
        );
        assert!(!suits(n, Held::HAND));
        assert!(!suits(
            n,
            Held {
                class: Tool::Pick,
                tier: 1
            }
        ));
        assert!(suits(
            n,
            Held {
                class: Tool::Pick,
                tier: 3
            }
        ));
        assert_eq!(need_line(n), "Stone Pickaxe or better");
        assert_eq!(tool_key(n), Some("orvale:stone_pickaxe"));
    }

    #[test]
    fn names_read_well() {
        assert_eq!(display_name("no_such_block"), "No Such Block");
    }

    #[test]
    fn track_opens_changes_and_closes_after_grace() {
        let mut t = Track::default();
        t.aim(Some("stone"), false, 0.0);
        assert_eq!(t.pose(0.0).unwrap().open, 0.0);
        t.aim(Some("dirt"), false, 1.0);
        assert_eq!(t.previous, Some("stone"));
        assert_eq!(t.changed_at, 1.0);
        t.aim(None, false, 2.0);
        t.aim(None, false, 2.1);
        assert!(t.closed_at.is_none());
        t.aim(None, false, 2.0 + GRACE);
        assert!(t.closed_at.is_some());
        assert!(t.pose(2.0 + GRACE + CLOSE).is_none());
    }
}
