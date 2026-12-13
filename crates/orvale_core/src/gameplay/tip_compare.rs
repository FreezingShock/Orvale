//! Live compare tooltips: what a hovered piece of gear is worth against what you already hold, wear or carry.
//!
//! Pure logic. The tooltip asks `compare` and draws each `Delta` as an arrow, its stat icon and a coloured amount.
//! What a piece is compared with:
//! - a tool, weapon or bow: the stack in the selected hotbar slot when it is the same kind, else the tool worn for
//!   that action;
//! - armour and trinkets: the piece worn in the same slot;
//! - a talisman: the one of its family that counts (the best rank carried in the Talismans bag or the Pack).
//!
//! Nothing to compare against (or the very same piece) gives `None`, so the tooltip shows no deltas.

use super::inventory::Stack;
use super::item::{Gear, Layer};
use super::profile::Profile;
use crate::stats::Stat;

/// Where the compared piece is: in your hand, worn on you, or carried in a bag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Against {
    Held,
    Worn,
    Carried,
}

impl Against {
    /// The word the tooltip's "vs" line uses.
    pub fn word(self) -> &'static str {
        match self {
            Against::Held => "Held",
            Against::Worn => "Worn",
            Against::Carried => "Carried",
        }
    }
}

/// One stat's change: what the hovered piece gives, what the compared piece gives, and the difference.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Delta {
    pub stat: Stat,
    pub now: f32,
    pub was: f32,
    pub diff: f32,
}

/// The result: what was compared against, where it is, and the stat changes (never empty).
#[derive(Clone, Debug, PartialEq)]
pub struct Compare {
    pub against: String,
    pub place: Against,
    pub deltas: Vec<Delta>,
}

impl Compare {
    /// The change for `stat`, if the comparison has one.
    pub fn delta(&self, stat: Stat) -> Option<&Delta> {
        self.deltas.iter().find(|d| d.stat == stat)
    }
}

/// A piece's stat lines, summed per stat in the order the tooltip shows them.
pub fn lines_of(gear: &Gear) -> Vec<(Stat, f32)> {
    let mut out: Vec<(Stat, f32)> = Vec::new();
    for part in crate::stats::piece_parts(gear) {
        match out.iter_mut().find(|(s, _)| *s == part.stat) {
            Some((_, v)) => *v += part.value,
            None => out.push((part.stat, part.value)),
        }
    }
    out
}

/// The piece `gear` is compared with, and where it is. None when there is nothing fitting, or it is `gear` itself.
pub fn reference<'a>(gear: &Gear, profile: &'a Profile) -> Option<(&'a Gear, Against)> {
    let layer = gear.def()?.layer;
    let held = || match profile.hotbar.selected_stack(&profile.inventory) {
        Some(Stack::Gear(g)) => Some(g),
        _ => None,
    };
    let found = match layer {
        Layer::Tool(action) => {
            let same = |g: &&Gear| g.def().is_some_and(|d| d.layer == layer);
            match held().filter(same) {
                Some(g) => Some((g, Against::Held)),
                None => profile.equipment.tools[action.index()]
                    .as_ref()
                    .map(|g| (g, Against::Worn)),
            }
        }
        Layer::Break(_) | Layer::Bow => held()
            .filter(|g| g.def().is_some_and(|d| d.layer == layer))
            .map(|g| (g, Against::Held)),
        Layer::Armour(piece) => profile.equipment.armour[piece.index()]
            .as_ref()
            .map(|g| (g, Against::Worn)),
        Layer::Accessory(slot) => profile.equipment.accessories[slot.index()]
            .as_ref()
            .map(|g| (g, Against::Worn)),
        Layer::Talisman => {
            let family = super::talisman::of(gear.item)?.family;
            super::talisman::active(profile)
                .into_iter()
                .find(|g| super::talisman::of(g.item).is_some_and(|t| t.family == family))
                .map(|g| (g, Against::Carried))
        }
        Layer::Companion | Layer::Book => None,
    };
    found.filter(|(g, _)| *g != gear)
}

/// The stat changes of `gear` against the compared piece. None when there is no comparison or nothing differs.
pub fn compare(gear: &Gear, profile: &Profile) -> Option<Compare> {
    let (other, place) = reference(gear, profile)?;
    let now = lines_of(gear);
    let was = lines_of(other);
    let mut deltas: Vec<Delta> = Vec::new();
    for (stat, value) in &now {
        let old = was.iter().find(|(s, _)| s == stat).map_or(0.0, |(_, v)| *v);
        deltas.push(Delta {
            stat: *stat,
            now: *value,
            was: old,
            diff: value - old,
        });
    }
    // A stat the compared piece has and this one lacks is a loss.
    for (stat, old) in &was {
        if !now.iter().any(|(s, _)| s == stat) {
            deltas.push(Delta {
                stat: *stat,
                now: 0.0,
                was: *old,
                diff: -old,
            });
        }
    }
    deltas.retain(|d| d.diff.abs() > 1e-4);
    if deltas.is_empty() {
        return None;
    }
    let against = super::tip::content(&Stack::Gear(other.clone()))?.name;
    Some(Compare {
        against,
        place,
        deltas,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::data;

    fn gear(key: &str) -> Gear {
        Gear::new(
            data::item(key)
                .unwrap_or_else(|| panic!("no item {key}"))
                .key,
        )
    }

    #[test]
    fn an_empty_profile_has_nothing_to_compare() {
        let profile = Profile::new();
        for def in data::ITEMS.iter().take(40) {
            let g = Gear::new(def.key);
            assert!(compare(&g, &profile).is_none(), "{}", def.key);
        }
    }

    #[test]
    fn a_talisman_compares_with_its_family_and_not_itself() {
        use crate::gameplay::talisman;
        let all = talisman::ALL;
        let (low, high) = all
            .windows(2)
            .find_map(|w| (w[0].family == w[1].family).then(|| (w[0], w[1])))
            .expect("a family with two ranks");
        let mut profile = Profile::new();
        profile.talismans.restore(gear(high.key));
        let lower = gear(low.key);
        let c = compare(&lower, &profile).expect("deltas against the higher rank");
        assert_eq!(c.place, Against::Carried);
        assert!(c.deltas.iter().all(|d| d.diff < 0.0), "{c:?}");
        // The piece that counts compares with nothing.
        assert!(compare(&gear(high.key), &profile).is_none());
    }

    #[test]
    fn worn_armour_is_the_reference_for_its_slot() {
        let mut profile = Profile::new();
        let pieces: Vec<&crate::gameplay::item::ItemDef> = data::ITEMS
            .iter()
            .filter(|d| matches!(d.layer, Layer::Armour(_)))
            .collect();
        let first = Gear::new(pieces[0].key);
        profile.equipment.place(first.clone()).unwrap();
        let other = pieces
            .iter()
            .skip(1)
            .find(|d| d.layer == pieces[0].layer && d.key != pieces[0].key)
            .map(|d| Gear::new(d.key));
        if let Some(other) = other {
            if let Some(c) = compare(&other, &profile) {
                assert_eq!(c.place, Against::Worn);
            }
        }
        assert!(compare(&first, &profile).is_none());
    }
}
