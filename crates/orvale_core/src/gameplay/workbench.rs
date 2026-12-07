//! The Workbench's 3 by 3 grid: the layout the player builds, the output it makes from the bag, and the three
//! recipes the page recommends. Pure logic: no graphics.
//!
//! The grid is a plan. Its cells name a kind and a count, and nothing leaves the bag until a craft. A recipe shows
//! in the output only when the bag holds every count the grid asks for (the real-count rule, `recipe::from_grid`).
//! Crafting uses the same recipes as the Pack's 2 by 2 grid, so a recipe that works in one works in both.

use super::inventory::{InvError, Inventory, STACK_LIMIT};
use super::recipe::{self, Recipe};

/// The grid's side: 3 cells across and down.
pub const SIDE: usize = 3;
/// The cells in the grid.
pub const SIZE: usize = SIDE * SIDE;
/// The most crafts one shift-click makes: one stack's worth.
pub const CRAFT_LIMIT: u32 = STACK_LIMIT;
/// How many recipes the page recommends.
pub const SUGGESTIONS: usize = 3;

/// One cell: a kind and how many of it, at most one stack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub key: &'static str,
    pub count: u32,
}

/// The 3 by 3 grid. Empty cells are `None`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Grid {
    cells: [Option<Cell>; SIZE],
}

/// What a craft from the grid did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Craft {
    /// The grid makes nothing from the bag as it stands.
    NoRecipe,
    /// The recipe matched, but the bag could not take the result (no room).
    Failed(InvError),
    /// This many crafts were made.
    Made(u32),
}

/// A recipe the page recommends, and what the bag is short of for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Suggestion {
    pub recipe: Recipe,
    /// True when the bag holds every ingredient in full: craftable now.
    pub ready: bool,
    /// How many times the bag holds the recipe in full right now (0 when it is short).
    pub craftable: u32,
    /// Each ingredient the bag is short of, with how many more it needs. Empty when `ready`.
    pub missing: Vec<(&'static str, u32)>,
}

impl Grid {
    pub fn cells(&self) -> &[Option<Cell>; SIZE] {
        &self.cells
    }

    /// True when no cell holds anything.
    pub fn is_empty(&self) -> bool {
        self.cells.iter().all(|c| c.is_none())
    }

    /// Puts `cell` in cell `i`. A count of 0 empties the cell; a count above one stack is held at one stack.
    /// Cells past the grid are ignored.
    pub fn set(&mut self, i: usize, cell: Option<Cell>) {
        if let Some(slot) = self.cells.get_mut(i) {
            *slot = cell.filter(|c| c.count > 0).map(|c| Cell {
                count: c.count.min(STACK_LIMIT),
                ..c
            });
        }
    }

    pub fn clear(&mut self) {
        self.cells = [None; SIZE];
    }

    /// Lays out a recipe's ingredients, one kind to a cell from the top left, with each count the recipe asks for.
    /// False, and the grid cleared, when the recipe has more kinds than there are cells.
    pub fn fill(&mut self, recipe: &Recipe) -> bool {
        self.clear();
        if recipe.ingredients.len() > SIZE {
            return false;
        }
        for (i, &(key, count)) in recipe.ingredients.iter().enumerate() {
            self.cells[i] = Some(Cell { key, count });
        }
        true
    }

    /// The kinds and counts the grid holds, empty cells left out.
    fn pairs(&self) -> Vec<(&'static str, u32)> {
        self.cells
            .iter()
            .flatten()
            .map(|c| (c.key, c.count))
            .collect()
    }

    /// The recipe the grid makes from the bag now. The totals must match the recipe and the bag must hold each count.
    pub fn recipe(&self, bag: &Inventory) -> Option<Recipe> {
        recipe::from_grid(&self.pairs(), bag)
    }
}

/// Crafts from the grid into the bag: once, or as many times as the bag allows up to `CRAFT_LIMIT` when `max` is set.
/// Each craft checks the real counts again, so the bag decides when it stops.
pub fn craft(grid: &Grid, bag: &mut Inventory, max: bool) -> Craft {
    let limit = if max { CRAFT_LIMIT } else { 1 };
    let mut made = 0;
    let mut failed = None;
    while made < limit {
        let Some(r) = grid.recipe(bag) else { break };
        match recipe::craft(&r, bag) {
            Ok(()) => made += 1,
            Err(e) => {
                failed = Some(e);
                break;
            }
        }
    }
    match (made, failed) {
        (0, Some(e)) => Craft::Failed(e),
        (0, None) => Craft::NoRecipe,
        (n, _) => Craft::Made(n),
    }
}

/// How many crafts a max craft would make now, with the bag left as it is.
pub fn max_crafts(grid: &Grid, bag: &Inventory) -> u32 {
    let mut trial = bag.clone();
    match craft(grid, &mut trial, true) {
        Craft::Made(n) => n,
        _ => 0,
    }
}

/// The recipes to recommend from the bag: the ones craftable now first, then those the bag is closest to, with the
/// fewest items missing. A recipe needs at least one ingredient in the bag to be offered. Ties keep the recipe order.
pub fn suggest(bag: &Inventory) -> Vec<Suggestion> {
    let mut out: Vec<(Suggestion, u32, u32)> = Vec::new();
    for r in recipe::all() {
        let mut missing = Vec::new();
        let mut any_in_bag = false;
        for &(key, need) in r.ingredients {
            let have = bag.count(key);
            any_in_bag |= have > 0;
            if have < need {
                missing.push((key, need - have));
            }
        }
        if !any_in_bag {
            continue;
        }
        let short: u32 = missing.iter().map(|&(_, n)| n).sum();
        let size: u32 = r.ingredients.iter().map(|&(_, n)| n).sum();
        let ready = missing.is_empty();
        let craftable = r
            .ingredients
            .iter()
            .map(|&(key, need)| bag.count(key) / need.max(1))
            .min()
            .unwrap_or(0);
        out.push((
            Suggestion {
                recipe: r,
                ready,
                craftable,
                missing,
            },
            short,
            size,
        ));
    }
    out.sort_by_key(|(s, short, size)| (!s.ready, *short, *size));
    out.into_iter()
        .take(SUGGESTIONS)
        .map(|(s, _, _)| s)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::inventory::{Inventory, DEFAULT_SLOTS};

    fn bag_with(items: &[(&'static str, u32)]) -> Inventory {
        let mut bag = Inventory::new(DEFAULT_SLOTS);
        for &(key, n) in items {
            bag.add_material(key, n).unwrap();
        }
        bag
    }

    fn recipe(key: &str) -> Recipe {
        recipe::all().into_iter().find(|r| r.key == key).unwrap()
    }

    #[test]
    fn a_filled_grid_makes_its_recipe_only_with_real_counts() {
        let mut grid = Grid::default();
        assert!(grid.fill(&recipe("orvale:oak_axe")));
        // 8 logs and 2 sap: the axe. Short of either, the output stays empty.
        let full = bag_with(&[("orvale:oak_log", 8), ("orvale:sap", 2)]);
        assert_eq!(grid.recipe(&full).unwrap().key, "orvale:oak_axe");
        let short = bag_with(&[("orvale:oak_log", 7), ("orvale:sap", 2)]);
        assert!(grid.recipe(&short).is_none());
    }

    #[test]
    fn a_cell_count_is_held_to_one_stack() {
        let mut grid = Grid::default();
        grid.set(
            0,
            Some(Cell {
                key: "orvale:oak_log",
                count: 500,
            }),
        );
        assert_eq!(grid.cells()[0].unwrap().count, STACK_LIMIT);
        grid.set(
            0,
            Some(Cell {
                key: "orvale:oak_log",
                count: 0,
            }),
        );
        assert!(grid.is_empty());
        // Cells past the grid are ignored, not a panic.
        grid.set(
            SIZE + 4,
            Some(Cell {
                key: "plank",
                count: 1,
            }),
        );
        assert!(grid.is_empty());
    }

    #[test]
    fn a_single_craft_makes_one_batch_and_takes_its_ingredients() {
        let mut grid = Grid::default();
        grid.fill(&recipe("plank"));
        let mut bag = bag_with(&[("orvale:oak_log", 3)]);
        assert_eq!(craft(&grid, &mut bag, false), Craft::Made(1));
        assert_eq!(bag.count("orvale:oak_log"), 2);
        assert_eq!(bag.count("plank"), 4);
    }

    #[test]
    fn a_max_craft_uses_the_whole_bag_it_can() {
        let mut grid = Grid::default();
        grid.fill(&recipe("plank"));
        let mut bag = bag_with(&[("orvale:oak_log", 8)]);
        assert_eq!(max_crafts(&grid, &bag), 8);
        assert_eq!(craft(&grid, &mut bag, true), Craft::Made(8));
        assert_eq!(bag.count("orvale:oak_log"), 0);
        assert_eq!(bag.count("plank"), 32);
        // Nothing left to craft: the grid says so and the bag is unchanged.
        assert_eq!(craft(&grid, &mut bag, true), Craft::NoRecipe);
    }

    #[test]
    fn an_empty_grid_or_a_short_bag_makes_nothing() {
        let mut bag = bag_with(&[("orvale:oak_log", 1)]);
        assert_eq!(craft(&Grid::default(), &mut bag, true), Craft::NoRecipe);
        let mut grid = Grid::default();
        grid.fill(&recipe("orvale:oak_axe"));
        assert_eq!(craft(&grid, &mut bag, true), Craft::NoRecipe);
        assert_eq!(bag.count("orvale:oak_log"), 1);
    }

    #[test]
    fn suggestions_put_the_craftable_recipes_first() {
        // Empty bag: nothing to offer.
        assert!(suggest(&Inventory::new(DEFAULT_SLOTS)).is_empty());
        // 8 logs and 1 sap: planks are ready, the axe is one sap short, and there are at most three.
        let bag = bag_with(&[("orvale:oak_log", 8), ("orvale:sap", 1)]);
        let s = suggest(&bag);
        assert!(s.len() <= SUGGESTIONS);
        assert!(s[0].ready);
        assert_eq!(s[0].recipe.key, "plank");
        assert_eq!(s[0].craftable, 8);
        let axe = s.iter().find(|x| x.recipe.key == "orvale:oak_axe");
        if let Some(axe) = axe {
            assert!(!axe.ready);
            assert_eq!(axe.missing, vec![("orvale:sap", 1)]);
        }
        // Every ready suggestion comes before every short one.
        let first_short = s.iter().position(|x| !x.ready).unwrap_or(s.len());
        assert!(s[first_short..].iter().all(|x| !x.ready));
    }

    #[test]
    fn a_suggestion_needs_something_from_the_bag() {
        let bag = bag_with(&[("orvale:oak_log", 1)]);
        assert!(suggest(&bag).iter().all(|s| s
            .recipe
            .ingredients
            .iter()
            .any(|&(k, _)| bag.count(k) > 0)));
    }
}
