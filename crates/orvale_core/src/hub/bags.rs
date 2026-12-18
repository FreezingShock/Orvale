//! The Your Bags pages: the picker (Talismans or the Sack of Sacks), the Sack of Sacks (the five sacks) and one sack's
//! contents. Pure data, like the other hub pages; the Hearthbook draws them with its ordinary page grid
//! (`menu/book.rs`) and turns a click into a `Link`.

use super::{PageView, Slot};
use crate::gameplay::inventory::Stack;
use crate::gameplay::profile::Profile;
use crate::gameplay::sack::{self, SackKind};
use crate::gameplay::talisman;

/// A page under Your Bags.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    /// The Talismans pouch (drawn by the book itself).
    Pouch,
    /// The Sack of Sacks: the five sacks.
    Sacks,
    /// One sack's contents.
    Sack(SackKind),
}

/// Where a slot on these pages goes when clicked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Link {
    /// Open a page.
    Open(Page),
    /// Take a stack of this material out of its sack (shift: all that fits).
    Take(&'static str),
}

/// The Sack of Sacks' glyph key (`E0B2`).
pub const SACK_OF_SACKS: &str = "glyph_E0B2";

fn icon(key: &'static str) -> Option<Stack> {
    Some(Stack::Material { key, count: 1 })
}

fn clamp(n: u64) -> u32 {
    n.min(u64::from(u32::MAX)) as u32
}

/// A roman numeral for a sack tier (0 is "Base").
pub fn tier_name(tier: u32) -> String {
    match tier {
        0 => "Base".into(),
        n => crate::gameplay::bestiary::roman(n).to_string(),
    }
}

/// The picker: Talismans, and the Sack of Sacks.
pub fn home(p: &Profile) -> PageView {
    let bag = &p.talismans;
    let mut tal = Slot::new(
        "talismans",
        "Talismans",
        format!("{} / {}", bag.len(), bag.capacity()),
        "Charms you carry. The best of each family adds to your stats.",
    )
    .line("Bag", format!("{} / {}", bag.len(), bag.capacity()))
    .line("Counted", talisman::tally(p).0.to_string())
    .hint("Click to open!")
    .lit(!bag.is_empty());
    tal.bag = Some(Link::Open(Page::Pouch));
    let mut sacks = Slot::new(
        SACK_OF_SACKS,
        "Sack of Sacks",
        format!("{} items", sack::short(clamp(p.sacks.grand_total()))),
        "Holds every sack you own. Each keeps its own materials in bulk.",
    )
    .hint("Click to open!")
    .lit(p.sacks.grand_total() > 0);
    for k in SackKind::ALL {
        sacks = sacks.line(k.name(), sack::short(clamp(p.sacks.total(k))));
    }
    sacks.bag = Some(Link::Open(Page::Sacks));
    PageView {
        chips: vec![
            ("Talismans", bag.len().to_string()),
            ("Sack items", sack::short(clamp(p.sacks.grand_total()))),
        ],
        slots: vec![tal, sacks],
        note: None,
    }
}

/// What the next upgrade needs, in one tooltip line: both anchor collections at the next tier.
fn upgrade_line(k: SackKind, tier: u32) -> String {
    if tier >= sack::MAX_TIER {
        return "Fully upgraded".into();
    }
    let [a, b] = k.anchors();
    format!(
        "{} + {} at tier {}",
        sack::name_of(a),
        sack::name_of(b),
        tier_name(tier + 1)
    )
}

/// The Sack of Sacks: one slot a sack.
pub fn sacks(p: &Profile) -> PageView {
    let slots = SackKind::ALL
        .into_iter()
        .map(|k| {
            let tier = sack::tier(k, &p.collections);
            let cap = sack::capacity_at(tier);
            let held = p.sacks.total(k);
            let kinds = p.sacks.stored(k).len();
            let mut s = Slot::new(
                k.glyph(),
                k.name(),
                if tier == 0 {
                    format!("{} each", sack::short(cap))
                } else {
                    format!("Tier {}", tier_name(tier))
                },
                k.blurb(),
            )
            .line("Stored", format!("{} items", sack::short(clamp(held))))
            .line("Kinds", format!("{kinds} / {}", k.accepts().len()))
            .line("Holds each", sack::short(cap))
            .line("Upgrade", upgrade_line(k, tier))
            .hint("Click to see what is inside!")
            .lit(held > 0);
            s.bag = Some(Link::Open(Page::Sack(k)));
            s
        })
        .collect();
    PageView {
        chips: vec![
            ("Sacks", SackKind::ALL.len().to_string()),
            ("Stored", sack::short(clamp(p.sacks.grand_total()))),
        ],
        slots,
        note: Some(
            "Deposit All puts the Pack's materials in. Withdraw empties every sack into the Pack.",
        ),
    }
}

/// One sack's contents: a slot for every material it takes, the stored count in the tag, empty ones dimmed.
pub fn sack(p: &Profile, kind: SackKind) -> PageView {
    let cap = sack::capacity(kind, &p.collections);
    let slots = kind
        .accepts()
        .iter()
        .map(|&key| {
            let n = p.sacks.count(key);
            let mut s = Slot::new("storage", sack::name_of(key), sack::short(n), kind.name())
                .line("Stored", format!("{n} / {cap}"))
                .lit(n > 0);
            s.ghost = true;
            s.locked = n == 0;
            s.stack = icon(key);
            s.hint = Some(if n == 0 {
                "Empty sack!"
            } else {
                "Click to take a stack!"
            });
            if n > 0 {
                s.bag = Some(Link::Take(key));
                s = s.line("Shift-click", "Take all that fits");
            }
            s
        })
        .collect();
    PageView {
        chips: vec![
            ("Stored", sack::short(clamp(p.sacks.total(kind)))),
            ("Holds each", sack::short(cap)),
        ],
        slots,
        note: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pages_have_the_right_slots_and_links() {
        let mut p = Profile::new();
        p.sacks.restore("cobble", 5);
        let h = home(&p);
        assert_eq!(h.slots.len(), 2);
        assert_eq!(h.slots[1].bag, Some(Link::Open(Page::Sacks)));
        let s = sacks(&p);
        assert_eq!(s.slots.len(), SackKind::ALL.len());
        assert_eq!(
            s.slots[3].bag,
            Some(Link::Open(Page::Sack(SackKind::Mining)))
        );
        let m = sack(&p, SackKind::Mining);
        assert_eq!(m.slots.len(), SackKind::Mining.accepts().len());
        assert_eq!(m.slots[0].tag, "5");
        assert_eq!(m.slots[0].bag, Some(Link::Take("cobble")));
        assert!(m.slots[1].bag.is_none() && m.slots[1].locked);
    }
}
