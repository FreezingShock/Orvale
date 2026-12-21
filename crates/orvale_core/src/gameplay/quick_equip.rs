//! Right-click equip: a talisman or a companion in the selected hotbar slot goes into its bag (the Talismans bag
//! or the Companions pen) without opening the Hearthbook. Pure logic; the app calls `quick_equip` on the right
//! click and shows the answer as a toast.
//!
//! Rules (Nate, 14 Dec):
//! - A talisman goes into the Talismans bag. If the bag already holds one of its family, the better rank wins:
//!   a higher rank swaps in and the old one comes back to the hand slot (which the new one just freed, so there is
//!   always room). The same piece, or a lower or equal rank, is refused and nothing changes.
//! - A full bag refuses, and so does a bag at its capacity; a refused click changes nothing.
//! - A companion goes into the pen and comes to your side. One of the same kind already in the pen is refused.
//! - Creative keeps the hand as it is (the stack is a copy), so nothing is used up and nothing comes back.
//! - The deltas are what the piece adds to your totals: the totals after minus the totals with the piece out of
//!   the way (a talisman in the Pack already counts, so this reads as "what it gives you", not a change you will
//!   feel when you click).

use super::companion;
use super::inventory::Stack;
use super::item::Gear;
use super::profile::Profile;
use super::talisman;
use crate::stats::{self, Part, Stat};

/// What was equipped.
#[derive(Clone, Debug, PartialEq)]
pub struct Equipped {
    /// "Talisman" or "Companion", for the toast's wording.
    pub is_companion: bool,
    /// The piece's name.
    pub name: &'static str,
    /// The piece it replaced in its family, which went back to the hand slot.
    pub replaced: Option<&'static str>,
    /// Per stat, what the piece adds (positive) or takes away (negative). Empty when nothing changes.
    pub deltas: Vec<(Stat, f32)>,
}

/// Why a click did nothing.
#[derive(Clone, Debug, PartialEq)]
pub enum Refusal {
    /// The bag or pen is at its capacity.
    Full { is_companion: bool },
    /// The very same piece is already in the bag or pen.
    Duplicate { name: &'static str },
    /// A better (or equal) one of the family is already in the bag.
    Outranked {
        name: &'static str,
        by: &'static str,
    },
}

/// The answer to a click on a held talisman or companion.
pub type Answer = Result<Equipped, Refusal>;

fn name_of(gear: &Gear) -> &'static str {
    super::data::item(gear.item).map_or(gear.item, |d| d.name)
}

fn totals(parts: Vec<Part>) -> Vec<(Stat, f32)> {
    let mut out: Vec<(Stat, f32)> = Vec::new();
    for p in parts {
        match out.iter_mut().find(|(s, _)| *s == p.stat) {
            Some((_, v)) => *v += p.value,
            None => out.push((p.stat, p.value)),
        }
    }
    out
}

/// `after - before` per stat, dropping what does not change, in the order the stats first appear.
fn diff(before: &[(Stat, f32)], after: &[(Stat, f32)]) -> Vec<(Stat, f32)> {
    let mut stats: Vec<Stat> = after.iter().map(|(s, _)| *s).collect();
    for (s, _) in before {
        if !stats.contains(s) {
            stats.push(*s);
        }
    }
    let get = |l: &[(Stat, f32)], s: Stat| l.iter().find(|(t, _)| *t == s).map_or(0.0, |(_, v)| *v);
    stats
        .into_iter()
        .map(|s| (s, get(after, s) - get(before, s)))
        .filter(|(_, d)| d.abs() > 1e-4)
        .collect()
}

/// Whether the stack in bag slot `slot` is something right-click equips.
pub fn equippable(profile: &Profile, slot: usize) -> bool {
    matches!(profile.inventory.get(slot), Some(Stack::Gear(g)) if talisman::is_talisman(g) || companion::is_companion(g))
}

/// Right-click equip for the piece in bag slot `slot` (the selected hotbar slot). `None` when the slot holds
/// nothing this applies to. `keep_hand` is Creative: the hand keeps its piece.
pub fn quick_equip(profile: &mut Profile, slot: usize, keep_hand: bool) -> Option<Answer> {
    let gear = match profile.inventory.get(slot) {
        Some(Stack::Gear(g)) => g.clone(),
        _ => return None,
    };
    if talisman::is_talisman(&gear) {
        Some(equip_talisman(profile, slot, gear, keep_hand))
    } else if companion::is_companion(&gear) {
        Some(equip_companion(profile, slot, gear, keep_hand))
    } else {
        None
    }
}

fn equip_talisman(profile: &mut Profile, slot: usize, gear: Gear, keep_hand: bool) -> Answer {
    let name = name_of(&gear);
    let Some(t) = talisman::of(gear.item) else {
        return Err(Refusal::Full {
            is_companion: false,
        });
    };
    profile.sync_talisman_room();
    // The bag's piece of this family, if any.
    let old_at = profile
        .talismans
        .items()
        .iter()
        .position(|g| talisman::of(g.item).is_some_and(|o| o.family == t.family));
    if let Some(i) = old_at {
        let old = &profile.talismans.items()[i];
        let o = talisman::of(old.item).expect("a bag piece is a talisman");
        if old.item == gear.item {
            return Err(Refusal::Duplicate { name });
        }
        if o.rank >= t.rank {
            return Err(Refusal::Outranked {
                name,
                by: name_of(old),
            });
        }
    } else if profile.talismans.is_full() {
        return Err(Refusal::Full {
            is_companion: false,
        });
    }
    // The totals with the piece out of the way: what it adds is measured from there.
    let before = {
        let mut p = profile.clone();
        p.inventory.set_slot(slot, None);
        totals(stats::talisman_parts(&p))
    };
    let mut replaced = None;
    if let Some(i) = old_at {
        let old = profile.talismans.take(i).expect("index just found");
        replaced = Some(name_of(&old));
        if !keep_hand {
            // The hand slot is freed just below, so the old piece takes its place.
            profile.inventory.set_slot(slot, None);
            profile.inventory.set_slot(slot, Some(Stack::Gear(old)));
        }
    } else if !keep_hand {
        profile.inventory.set_slot(slot, None);
    }
    if profile.talismans.insert(gear).is_err() {
        unreachable!("room was checked above");
    }
    let after = totals(stats::talisman_parts(profile));
    Ok(Equipped {
        is_companion: false,
        name,
        replaced,
        deltas: diff(&before, &after),
    })
}

fn equip_companion(profile: &mut Profile, slot: usize, gear: Gear, keep_hand: bool) -> Answer {
    let name = name_of(&gear);
    if profile
        .companions
        .items()
        .iter()
        .any(|g| g.item == gear.item)
    {
        return Err(Refusal::Duplicate { name });
    }
    if profile.companions.is_full() {
        return Err(Refusal::Full { is_companion: true });
    }
    let before = totals(stats::companion_parts(profile));
    let key = gear.item;
    if !keep_hand {
        profile.inventory.set_slot(slot, None);
    }
    if profile.companions.insert(gear).is_err() {
        unreachable!("room was checked above");
    }
    profile.companions.set_active(key);
    let after = totals(stats::companion_parts(profile));
    Ok(Equipped {
        is_companion: true,
        name,
        replaced: None,
        deltas: diff(&before, &after),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn give(p: &mut Profile, slot: usize, key: &'static str) {
        p.inventory
            .set_slot(slot, Some(Stack::Gear(Gear::new(key))));
    }

    /// Two talismans of one family, lower rank first.
    fn family() -> (&'static str, &'static str) {
        let a = talisman::ALL
            .iter()
            .find(|t| {
                t.rank == 1
                    && talisman::ALL
                        .iter()
                        .any(|u| u.family == t.family && u.rank == 2)
            })
            .expect("a family with two ranks");
        let b = talisman::ALL
            .iter()
            .find(|u| u.family == a.family && u.rank == 2)
            .unwrap();
        (a.key, b.key)
    }

    #[test]
    fn an_empty_or_ordinary_hand_does_nothing() {
        let mut p = Profile::new();
        assert!(quick_equip(&mut p, 0, false).is_none());
        p.inventory.add_material("orvale:xp_bottle", 1).unwrap();
        assert!(quick_equip(&mut p, 0, false).is_none());
    }

    #[test]
    fn a_talisman_goes_in_the_bag_and_leaves_the_hand() {
        let (low, _) = family();
        let mut p = Profile::new();
        give(&mut p, 0, low);
        let ans = quick_equip(&mut p, 0, false).unwrap().unwrap();
        assert_eq!(p.talismans.len(), 1);
        assert!(p.inventory.get(0).is_none());
        assert!(!ans.deltas.is_empty());
        // Putting it in again (a second copy in the hand) is a duplicate and changes nothing.
        give(&mut p, 0, low);
        assert!(matches!(
            quick_equip(&mut p, 0, false),
            Some(Err(Refusal::Duplicate { .. }))
        ));
        assert_eq!(p.talismans.len(), 1);
        assert!(p.inventory.get(0).is_some());
    }

    #[test]
    fn a_higher_rank_swaps_and_the_old_one_comes_back_to_the_hand() {
        let (low, high) = family();
        let mut p = Profile::new();
        give(&mut p, 0, low);
        quick_equip(&mut p, 0, false).unwrap().unwrap();
        give(&mut p, 0, high);
        let ans = quick_equip(&mut p, 0, false).unwrap().unwrap();
        assert!(ans.replaced.is_some());
        assert_eq!(p.talismans.len(), 1);
        assert_eq!(p.talismans.items()[0].item, high);
        match p.inventory.get(0) {
            Some(Stack::Gear(g)) => assert_eq!(g.item, low),
            other => panic!("the old talisman should be in hand, got {other:?}"),
        }
    }

    #[test]
    fn a_lower_rank_is_refused_and_stays_in_hand() {
        let (low, high) = family();
        let mut p = Profile::new();
        give(&mut p, 0, high);
        quick_equip(&mut p, 0, false).unwrap().unwrap();
        give(&mut p, 0, low);
        assert!(matches!(
            quick_equip(&mut p, 0, false),
            Some(Err(Refusal::Outranked { .. }))
        ));
        assert_eq!(p.talismans.items()[0].item, high);
        assert!(p.inventory.get(0).is_some());
    }

    #[test]
    fn a_full_bag_refuses_a_new_family_but_still_swaps_within_one() {
        let (low, high) = family();
        let mut p = Profile::new();
        give(&mut p, 0, low);
        quick_equip(&mut p, 0, false).unwrap().unwrap();
        // Fill the rest with other families.
        for t in talisman::ALL
            .iter()
            .filter(|t| t.family != talisman::of(low).unwrap().family)
        {
            if p.talismans.insert(Gear::new(t.key)).is_err() {
                break;
            }
        }
        assert!(p.talismans.is_full());
        let n = p.talismans.len();
        let other = talisman::ALL
            .iter()
            .find(|t| {
                !p.talismans
                    .items()
                    .iter()
                    .any(|g| talisman::of(g.item).unwrap().family == t.family)
            })
            .unwrap();
        give(&mut p, 1, other.key);
        assert!(matches!(
            quick_equip(&mut p, 1, false),
            Some(Err(Refusal::Full { .. }))
        ));
        assert!(p.inventory.get(1).is_some());
        give(&mut p, 0, high);
        quick_equip(&mut p, 0, false).unwrap().unwrap();
        assert_eq!(p.talismans.len(), n);
    }

    #[test]
    fn creative_keeps_the_hand() {
        let (low, high) = family();
        let mut p = Profile::new();
        give(&mut p, 0, low);
        quick_equip(&mut p, 0, true).unwrap().unwrap();
        assert!(p.inventory.get(0).is_some());
        give(&mut p, 1, high);
        quick_equip(&mut p, 1, true).unwrap().unwrap();
        // The old one is not handed back in Creative: it is still a copy anyone can take again.
        assert!(matches!(p.inventory.get(0), Some(Stack::Gear(g)) if g.item == low));
        assert_eq!(p.talismans.items()[0].item, high);
    }

    #[test]
    fn a_companion_joins_the_pen_and_comes_to_your_side() {
        let key = companion::ALL[0].key;
        let mut p = Profile::new();
        give(&mut p, 2, key);
        let ans = quick_equip(&mut p, 2, false).unwrap().unwrap();
        assert!(ans.is_companion);
        assert_eq!(p.companions.active_key(), Some(key));
        assert!(p.inventory.get(2).is_none());
        give(&mut p, 2, key);
        assert!(matches!(
            quick_equip(&mut p, 2, false),
            Some(Err(Refusal::Duplicate { .. }))
        ));
    }

    #[test]
    fn a_second_companion_takes_the_side_place() {
        let (a, b) = (companion::ALL[0].key, companion::ALL[1].key);
        let mut p = Profile::new();
        give(&mut p, 0, a);
        quick_equip(&mut p, 0, false).unwrap().unwrap();
        give(&mut p, 0, b);
        quick_equip(&mut p, 0, false).unwrap().unwrap();
        assert_eq!(p.companions.active_key(), Some(b));
        assert_eq!(p.companions.len(), 2);
    }
}
