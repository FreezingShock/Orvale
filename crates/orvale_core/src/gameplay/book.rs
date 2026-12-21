//! Enchanted books: an enchant written onto a book at the enchanting table, carried, and applied to a piece at the
//! anvil. A book is a `Gear` of `orvale:enchanted_book` (`Layer::Book`) whose `enchants` hold what it carries.
//!
//! - **Bind** (table): pick any enchant and level the Enchanting skill opens, pay the table's cost plus `PAGES`
//!   (3 Paper and 1 Leather), and get a book. It needs no piece of gear, so you can enchant gear you do not own yet. The surge roll,
//!   the XP and the cost work as for gear (`enchant::apply`). Fit is not checked: the book is checked where it lands.
//! - **Apply** (anvil): a book and a piece go in; every enchant on the book that fits the piece (and does not clash
//!   with one it keeps) is written on, by the anvil's merge rules (`enchant::book_preview`). Cost is `enchant::
//!   combine_cost`. The book is used up. Two books of the same kind merge by the same rules (`combine_books`).
use super::enchant::{self, Applied, CombineError, Combined, EnchantError, Enchanting};
use super::inventory::{InvError, Inventory, Stack};
use super::item::{Cost, Gear, Layer};

/// The key of the book item.
pub const KEY: &str = "orvale:enchanted_book";

/// The extra cost of binding to a book instead of a piece: a blank book's three sheets of paper and its leather cover.
pub const PAGES: [Cost; 2] = [("orvale:paper", 3), ("orvale:leather", 1)];

/// Whether this gear is an enchanted book.
pub fn is_book(gear: &Gear) -> bool {
    matches!(gear.def().map(|d| d.layer), Some(Layer::Book))
}

/// The gear kinds a book's enchants fit, in order of first appearance, as names (`Swords`).
pub fn fits(gear: &Gear) -> Vec<&'static str> {
    let mut fits: Vec<&'static str> = Vec::new();
    for e in &gear.enchants {
        if let Some(d) = enchant::def(e.key) {
            for f in d.fits {
                if !fits.contains(&f.name()) {
                    fits.push(f.name());
                }
            }
        }
    }
    fits
}

/// The tooltip's lines for a book: what it goes on, and how to use it.
pub fn tip_lines(gear: &Gear) -> Vec<String> {
    let fits = fits(gear);
    let mut out = Vec::new();
    if !fits.is_empty() {
        out.push(format!("Goes on: {}", fits.join(", ")));
    }
    out.push("Use it on a piece at an anvil.".to_string());
    out
}

/// The cost of binding `level` of `def` to a book: the table's cost, and the pages.
pub fn bind_cost(def: &enchant::EnchantDef, level: u8) -> Vec<Cost> {
    let mut cost = enchant::cost(def, level);
    cost.extend(PAGES);
    cost
}

/// A book carrying `key` at `level` (no checks; the table's `bind` is the checked way, this is for tests and tools).
pub fn book_with(key: &'static str, level: u8) -> Gear {
    let mut g = Gear::new(KEY);
    g.enchants.push(enchant::Enchantment { key, level });
    g
}

/// Why a book job was refused. A refused job changes nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BookError {
    /// The enchant key is unknown, the level is 0 or above the table cap, or the skill does not open it.
    Enchant(EnchantError),
    /// Binding needs one free bag slot for the book.
    BagFull,
    /// The slot is empty, or holds no gear.
    NoGear,
    /// The slot does not hold an enchanted book.
    NotABook,
    /// The target is a book, not a piece of gear.
    TargetIsBook,
    /// The anvil's merge refused.
    Merge(CombineError),
}

/// What binding did, for the table's toast, sound and burst.
#[derive(Clone, Debug, PartialEq)]
pub struct Bound {
    /// The bag slot the book went to.
    pub slot: usize,
    pub applied: Applied,
    /// The kind-colour of the book (`enchant::glint`), for the burst.
    pub glint: [u8; 3],
}

/// Checks a bind without changing anything: the reason the table greys it out, or Ok.
pub fn can_bind(
    bag: &Inventory,
    skill_level: u32,
    key: &str,
    level: u8,
) -> Result<&'static enchant::EnchantDef, BookError> {
    let d = enchant::def(key).ok_or(BookError::Enchant(EnchantError::UnknownEnchant))?;
    if level == 0 || level > d.max {
        return Err(BookError::Enchant(EnchantError::BadLevel));
    }
    if d.level_needs(level) > skill_level {
        return Err(BookError::Enchant(EnchantError::Locked {
            needs: d.level_needs(level),
        }));
    }
    if let Some(&(k, _)) = bind_cost(d, level).iter().find(|&&(k, n)| bag.count(k) < n) {
        return Err(BookError::Enchant(EnchantError::Cost(InvError::NotEnough(
            k,
        ))));
    }
    if bag.free_slots() == 0 {
        return Err(BookError::BagFull);
    }
    Ok(d)
}

/// Binds `level` of `key` to a new book in the bag at the table. `roll` is `rng.below(100)`, as for `enchant::apply`.
pub fn bind(
    bag: &mut Inventory,
    skill: &mut Enchanting,
    wisdom: f32,
    key: &str,
    level: u8,
    roll: u32,
) -> Result<Bound, BookError> {
    let d = can_bind(bag, skill.level(), key, level)?;
    bag.take_all(&bind_cost(d, level))
        .map_err(|e| BookError::Enchant(EnchantError::Cost(e)))?;
    let surged = roll < enchant::surge_chance(skill.level()) && level < d.max;
    let written = if surged { level + 1 } else { level };
    let book = book_with(d.key, written);
    let glint = enchant::glint(&book).unwrap_or([110, 150, 255]);
    let slot = bag.add_gear(book).map_err(|_| BookError::BagFull)?;
    let xp = enchant::xp_with_wisdom(enchant::base_xp(d, level), wisdom);
    let level_up = skill.gain(xp);
    Ok(Bound {
        slot,
        applied: Applied {
            level: written,
            surged,
            xp,
            level_up,
            replaced: Vec::new(),
        },
        glint,
    })
}

fn book_and_gear(bag: &Inventory, target: usize, book: usize) -> Result<(&Gear, &Gear), BookError> {
    let Some(Stack::Gear(t)) = bag.get(target) else {
        return Err(BookError::NoGear);
    };
    let Some(Stack::Gear(b)) = bag.get(book) else {
        return Err(BookError::NoGear);
    };
    if !is_book(b) {
        return Err(BookError::NotABook);
    }
    Ok((t, b))
}

/// What applying the book in `book` to the gear in `target` would do and cost, for the anvil's preview.
pub fn preview(
    bag: &Inventory,
    target: usize,
    book: usize,
) -> Result<(Combined, Vec<Cost>), BookError> {
    let (t, b) = book_and_gear(bag, target, book)?;
    let merge = if is_book(t) {
        enchant::combine_preview(t, b)
    } else {
        enchant::book_preview(t, b)
    }
    .map_err(BookError::Merge)?;
    let cost = enchant::combine_cost(&merge);
    Ok((merge, cost))
}

/// Applies the book in slot `book` to the piece (or the other book) in slot `target`, paying the anvil's price from
/// the bag and using the book up. Returns what changed and the shimmer colour of the result, for the burst.
pub fn apply(
    bag: &mut Inventory,
    target: usize,
    book: usize,
) -> Result<(Combined, [u8; 3]), BookError> {
    if target == book {
        return Err(BookError::NotABook);
    }
    let (merge, cost) = preview(bag, target, book)?;
    // The book and piece stay put while the cost is taken from the rest of the bag. A failed payment changes nothing.
    let held = bag.clone();
    bag.take_all(&cost)
        .map_err(|e| BookError::Enchant(EnchantError::Cost(e)))?;
    let (t, b) = book_and_gear(&held, target, book)?;
    let mut piece = t.clone();
    let result = if is_book(t) {
        enchant::combine(&mut piece, b)
    } else {
        enchant::apply_book(&mut piece, b)
    };
    debug_assert_eq!(result.as_ref().ok(), Some(&merge));
    let glint = enchant::glint(&piece).unwrap_or([110, 150, 255]);
    bag.set_slot(target, Some(Stack::Gear(piece)));
    bag.set_slot(book, None);
    Ok((merge, glint))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rich(skill_wool: u32) -> Inventory {
        let mut bag = Inventory::new(12);
        bag.add_material("orvale:lapis_lazuli", 200).unwrap();
        bag.add_material("orvale:gem_dust", 20).unwrap();
        bag.add_material("orvale:diamond", 20).unwrap();
        bag.add_material("orvale:redspark_dust", 40).unwrap();
        if skill_wool > 0 {
            bag.add_material("orvale:paper", 3 * skill_wool).unwrap();
            bag.add_material("orvale:leather", skill_wool).unwrap();
        }
        bag
    }

    fn skill(level: u32) -> Enchanting {
        // Find the xp that lands on `level` without depending on the curve.
        let mut s = Enchanting::default();
        while s.level() < level {
            s.gain(50);
        }
        s
    }

    #[test]
    fn the_book_item_is_a_book() {
        assert!(is_book(&Gear::new(KEY)));
        assert!(!is_book(&Gear::new("orvale:oak_axe")));
    }

    #[test]
    fn binding_pays_makes_a_book_and_gives_xp() {
        let mut bag = rich(2);
        let mut sk = skill(1);
        let before = sk.xp;
        let b = bind(&mut bag, &mut sk, 0.0, "orvale:keenedge", 1, 99).unwrap();
        assert_eq!(b.applied.level, 1);
        assert!(sk.xp > before);
        assert_eq!(bag.count("orvale:paper"), 3);
        assert_eq!(bag.count("orvale:leather"), 1);
        assert_eq!(bag.count("orvale:lapis_lazuli"), 197);
        match bag.get(b.slot) {
            Some(Stack::Gear(g)) => {
                assert!(is_book(g));
                assert_eq!(enchant::level_on(g, "orvale:keenedge"), 1);
            }
            other => panic!("no book: {other:?}"),
        }
    }

    #[test]
    fn a_surge_binds_one_level_higher() {
        let mut bag = rich(2);
        let mut sk = skill(20);
        let b = bind(&mut bag, &mut sk, 0.0, "orvale:keenedge", 1, 0).unwrap();
        assert!(b.applied.surged);
        assert_eq!(b.applied.level, 2);
    }

    #[test]
    fn a_refused_bind_takes_nothing() {
        let mut sk = skill(1);
        // No wool.
        let mut bag = rich(0);
        let before = bag.clone();
        assert!(matches!(
            bind(&mut bag, &mut sk, 0.0, "orvale:keenedge", 1, 99),
            Err(BookError::Enchant(EnchantError::Cost(_)))
        ));
        assert_eq!(bag, before);
        // Locked level, unknown enchant, level 0.
        let mut bag = rich(2);
        assert!(matches!(
            bind(&mut bag, &mut sk, 0.0, "orvale:kingsbane", 1, 99),
            Err(BookError::Enchant(EnchantError::Locked { .. }))
        ));
        assert!(bind(&mut bag, &mut sk, 0.0, "orvale:nope", 1, 99).is_err());
        assert!(bind(&mut bag, &mut sk, 0.0, "orvale:keenedge", 0, 99).is_err());
        // A full bag has no room for the book.
        let mut full = Inventory::new(3);
        full.add_material("orvale:lapis_lazuli", 3).unwrap();
        full.add_material("orvale:paper", 3).unwrap();
        full.add_material("orvale:leather", 1).unwrap();
        assert_eq!(
            bind(&mut full, &mut sk, 0.0, "orvale:keenedge", 1, 99),
            Err(BookError::BagFull)
        );
    }

    fn bag_with_pair(book: Gear, gear: &'static str) -> Inventory {
        let mut bag = rich(0);
        bag.add_gear(Gear::new(gear)).unwrap();
        bag.add_gear(book).unwrap();
        bag
    }

    fn slots_of(bag: &Inventory) -> (usize, usize) {
        let gear: Vec<usize> = (0..12)
            .filter(|&i| matches!(bag.get(i), Some(Stack::Gear(_))))
            .collect();
        (gear[0], gear[1])
    }

    #[test]
    fn a_book_goes_onto_a_fitting_piece_and_is_used_up() {
        let mut bag = bag_with_pair(book_with("orvale:keenedge", 2), "orvale:oak_axe");
        // Keenedge is a sword enchant: an axe refuses it.
        let (t, b) = slots_of(&bag);
        assert_eq!(
            apply(&mut bag, t, b),
            Err(BookError::Merge(CombineError::DoesNotFit))
        );
        let mut bag = bag_with_pair(book_with("orvale:finesse", 2), "orvale:oak_axe");
        let (t, b) = slots_of(&bag);
        let (merge, _) = apply(&mut bag, t, b).unwrap();
        assert_eq!(merge.raised[0].level, 2);
        assert!(bag.get(b).is_none());
        match bag.get(t) {
            Some(Stack::Gear(g)) => assert_eq!(enchant::level_on(g, "orvale:finesse"), 2),
            other => panic!("gear gone: {other:?}"),
        }
        // 2 lapis per level raised.
        assert_eq!(bag.count("orvale:lapis_lazuli"), 196);
    }

    #[test]
    fn a_book_cannot_lower_a_level() {
        let mut bag = bag_with_pair(book_with("orvale:finesse", 1), "orvale:oak_axe");
        let (t, b) = slots_of(&bag);
        if let Some(Stack::Gear(g)) = bag.get(t).cloned() {
            let mut g = g;
            enchant::force(&mut g, "orvale:finesse", 3);
            bag.set_slot(t, Some(Stack::Gear(g)));
        }
        let before = bag.clone();
        assert_eq!(
            apply(&mut bag, t, b),
            Err(BookError::Merge(CombineError::NothingToGain))
        );
        assert_eq!(bag, before);
    }

    #[test]
    fn an_unaffordable_apply_changes_nothing() {
        let mut bag = Inventory::new(4);
        bag.add_gear(Gear::new("orvale:oak_axe")).unwrap();
        bag.add_gear(book_with("orvale:finesse", 2)).unwrap();
        let before = bag.clone();
        assert!(matches!(
            apply(&mut bag, 0, 1),
            Err(BookError::Enchant(EnchantError::Cost(_)))
        ));
        assert_eq!(bag, before);
    }

    #[test]
    fn two_equal_books_make_a_better_one() {
        let mut bag = rich(0);
        bag.add_gear(book_with("orvale:keenedge", 3)).unwrap();
        bag.add_gear(book_with("orvale:keenedge", 3)).unwrap();
        let (a, b) = slots_of(&bag);
        apply(&mut bag, a, b).unwrap();
        match bag.get(a) {
            Some(Stack::Gear(g)) => assert_eq!(enchant::level_on(g, "orvale:keenedge"), 4),
            other => panic!("{other:?}"),
        }
        assert!(bag.get(b).is_none());
    }

    #[test]
    fn a_plain_piece_is_not_a_book() {
        let mut bag = rich(0);
        bag.add_gear(Gear::new("orvale:oak_axe")).unwrap();
        bag.add_gear(Gear::new("orvale:oak_axe")).unwrap();
        let (a, b) = slots_of(&bag);
        assert_eq!(apply(&mut bag, a, b), Err(BookError::NotABook));
    }

    #[test]
    fn pages_are_materials_the_player_can_make() {
        for (key, _) in PAGES {
            assert!(super::super::data::material(key).is_some(), "{key}");
        }
    }
}

#[cfg(test)]
mod tip_tests {
    use super::*;
    use crate::gameplay::rarity::{self, Rarity};

    #[test]
    fn a_book_is_as_rare_as_its_best_enchant_and_lists_where_it_goes() {
        assert_eq!(rarity::of_gear(&Gear::new(KEY)), Rarity::Common);
        let peak = book_with("orvale:keenedge", 5);
        assert_eq!(rarity::of_gear(&peak), Rarity::Legendary);
        let lines = tip_lines(&peak);
        assert!(lines[0].contains("Swords"));
        assert!(lines.last().unwrap().contains("anvil"));
    }

    #[test]
    fn a_book_gives_no_stats_while_carried() {
        assert!(crate::stats::piece_parts(&book_with("orvale:keenedge", 5)).is_empty());
    }
}
