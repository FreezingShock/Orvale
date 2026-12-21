//! Farm animals: what a penned kind eats and what it gives. One table row per kind, so a cow or a goat joins by adding
//! a `Kind` and a row here (and a pen entry in `garden_layout::livestock`); nothing else reads the kinds by name.

use super::Kind;

/// What a fed animal gives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Produce {
    /// Nothing (no kind uses it now; kept for animals kept only for company).
    Nothing,
    /// Its fleece grows back at once (the shears take it again).
    Fleece,
    /// An item lands near it `after` seconds after the feed.
    Item { key: &'static str, after: f32 },
}

/// One kind's feeding row.
#[derive(Clone, Copy, Debug)]
pub struct Livestock {
    pub kind: Kind,
    /// The material that feeds it.
    pub feed: &'static str,
    pub produce: Produce,
    /// Seconds before it takes another feed.
    pub full_for: f32,
}

/// Every farm kind. Add a row to keep a new animal.
pub const LIVESTOCK: &[Livestock] = &[
    Livestock {
        kind: Kind::Sheep,
        feed: "orvale:wheat",
        produce: Produce::Fleece,
        full_for: 90.0,
    },
    Livestock {
        kind: Kind::Chicken,
        feed: "orvale:wheat",
        produce: Produce::Item {
            key: "orvale:egg",
            after: 5.0,
        },
        full_for: 90.0,
    },
    Livestock {
        kind: Kind::Pig,
        feed: "orvale:wheat",
        // A fed pig leaves fertilizer for the fields.
        produce: Produce::Item {
            key: "orvale:fertilizer",
            after: 8.0,
        },
        full_for: 90.0,
    },
];

/// The row of `kind`, if it is a farm animal.
pub fn of(kind: Kind) -> Option<&'static Livestock> {
    LIVESTOCK.iter().find(|l| l.kind == kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_row_is_a_kind_once_and_its_items_exist() {
        for (i, l) in LIVESTOCK.iter().enumerate() {
            assert!(LIVESTOCK[i + 1..].iter().all(|o| o.kind != l.kind));
            assert!(
                crate::gameplay::data::material(l.feed).is_some(),
                "{}",
                l.feed
            );
            if let Produce::Item { key, after } = l.produce {
                assert!(crate::gameplay::data::material(key).is_some(), "{key}");
                assert!(after > 0.0);
            }
        }
    }
}
