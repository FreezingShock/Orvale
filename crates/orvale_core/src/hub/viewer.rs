//! The Hearthbook's recipe viewer, in the style of JEI and EMI: look up any item and see every way to make it, every
//! thing it is used in, and what it costs in raw materials all the way down. Pure data for the book to draw, no
//! drawing code.
//!
//! One source, as in `recipes.rs`: the crafting table (`recipe::all()`), and the furnace's smelts, alloys and fuels
//! (`smelting.rs`). A crafting recipe the player has not unlocked is hidden (it is counted, so the page can say how
//! many are still to find), except in Creative, which shows all. An item is searchable once the player knows it: it
//! is in an unlocked recipe, or was collected or held, or is in a furnace chain they have started. Creative knows all.
use crate::gameplay::creative;
use crate::gameplay::data;
use crate::gameplay::inventory::{item_block, Stack, ANY_LOG};
use crate::gameplay::item::{Gear, Layer};
use crate::gameplay::profile::Profile;
use crate::gameplay::rarity::{self, Rarity};
use crate::gameplay::recipe::{self, Makes, Recipe};
use crate::gameplay::smelting::{self, Alloy, Fuel, Smelt};
use crate::ids::bare;
use crate::theme::Rgb;

/// Furnace ticks in a second, to turn a smelt's ticks into the seconds the page shows.
const TICKS_PER_SECOND: u32 = 20;

/// One way an item is made or used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Craft(Recipe),
    Smelt(Smelt),
    Alloy(Alloy),
    /// The item burns in a furnace.
    Fuel(Fuel),
}

/// An item in a card: what it is, how many the card takes or gives, and how many the bag holds.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub key: &'static str,
    pub name: String,
    pub count: u32,
    pub have: u32,
    pub stack: Stack,
}

/// One recipe card: its inputs, its output (none for a fuel) and where it happens.
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub way: Way,
    pub inputs: Vec<Part>,
    pub output: Option<Part>,
    /// Where it is done: "Pack grid or Workbench", "Workbench", "Furnace" and so on.
    pub station: &'static str,
    /// A second line: the time a smelt takes, the fuel an alloy burns, what a fuel is worth.
    pub note: String,
    /// The crafting recipe's key, to send to the Workbench. None for a furnace card.
    pub craft_key: Option<&'static str>,
    /// True when the bag holds every input now.
    pub ready: bool,
}

/// What the viewer shows for one item.
#[derive(Clone, Debug, PartialEq)]
pub struct ItemView {
    pub key: &'static str,
    pub name: String,
    pub kind: &'static str,
    pub stack: Stack,
    pub rarity: Rarity,
    /// Where it comes from in the world (`recipes::source`), when it has a source line.
    pub gathered: Option<&'static str>,
    /// The skill its work belongs to: that of the first crafting recipe that makes it, else the first that uses it.
    /// General when no recipe names it.
    pub skill: super::collections::Cat,
    /// One or two plain sentences for the item card: how it is made or found, and how much it is used.
    pub summary: String,
    pub made: Vec<Card>,
    pub used: Vec<Card>,
    /// Crafting recipes hidden because the player has not unlocked them yet.
    pub hidden_made: usize,
    pub hidden_used: usize,
    /// The raw materials the item costs by its first way of making it, all the way down.
    pub raw: Vec<Part>,
}

/// A search result.
#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
    pub key: &'static str,
    pub name: String,
    pub stack: Stack,
    pub made: usize,
    pub used: usize,
}

/// The static key of a stack, the one the recipe tables use.
fn key_of(stack: &Stack) -> &'static str {
    match stack {
        Stack::Material { key, .. } => key,
        Stack::Gear(g) => g.item,
    }
}

/// The key the tables use for an item named by any spelling (`orvale:oak_log` or `oak_log`). None when it is no item.
pub fn resolve(key: &str) -> Option<&'static str> {
    let id = if key.contains(':') {
        key.to_string()
    } else {
        format!("orvale:{key}")
    };
    creative::stack_for(&id, 1).map(|s| key_of(&s))
}

/// The bag stack that draws an item's icon.
pub fn stack_of(key: &'static str) -> Stack {
    // A log group shows as the oak log, the kind the book's icon has always been.
    let key = if key == ANY_LOG {
        "orvale:oak_log"
    } else {
        key
    };
    if data::item(key).is_some() {
        Stack::Gear(Gear::new(key))
    } else {
        Stack::Material { key, count: 1 }
    }
}

/// An item's name for a player.
pub fn name_of(key: &str) -> String {
    match data::item(key) {
        Some(i) => i.name.to_string(),
        None => recipe::kind_name(key),
    }
}

/// What kind of thing an item is, for the card's caps line.
pub fn kind_of(key: &str) -> &'static str {
    match data::item(key).map(|i| i.layer) {
        Some(Layer::Tool(_)) | Some(Layer::Break(_)) => "Tool",
        Some(Layer::Armour(_)) => "Armour",
        Some(Layer::Accessory(_)) => "Equipment",
        Some(Layer::Talisman) => "Talisman",
        Some(Layer::Companion) => "Companion",
        Some(Layer::Book) => "Enchanted book",
        Some(Layer::Bow) => "Bow",
        None if item_block(key).is_some() => "Block",
        None => "Material",
    }
}

/// The tint of an item's name: its rarity colour.
pub fn tint(key: &'static str) -> Rgb {
    rarity::of(&stack_of(key)).colour()
}

fn same(a: &str, b: &str) -> bool {
    bare(a) == bare(b)
}

fn out_key(r: &Recipe) -> &'static str {
    match r.makes {
        Makes::Gear(k) => k,
        Makes::Items { key, .. } => key,
    }
}

fn out_count(r: &Recipe) -> u32 {
    match r.makes {
        Makes::Gear(_) => 1,
        Makes::Items { count, .. } => count,
    }
}

fn part(p: &Profile, key: &'static str, count: u32) -> Part {
    Part {
        key,
        name: name_of(key),
        count,
        have: p.inventory.count(key),
        stack: stack_of(key),
    }
}

fn seconds(ticks: u32) -> String {
    if ticks == 0 {
        "At once".into()
    } else {
        format!("{} s", ticks / TICKS_PER_SECOND)
    }
}

/// The card for one way.
fn card(p: &Profile, way: Way) -> Card {
    match way {
        Way::Craft(r) => {
            let inputs: Vec<Part> = r.ingredients.iter().map(|&(k, n)| part(p, k, n)).collect();
            // The Pack's 2 by 2 grid holds four kinds; anything wider needs the Workbench's 3 by 3.
            let station = if inputs.len() <= 4 {
                "Pack grid or Workbench"
            } else {
                "Workbench"
            };
            Card {
                way,
                ready: inputs.iter().all(|i| i.have >= i.count),
                inputs,
                output: Some(part(p, out_key(&r), out_count(&r))),
                station,
                note: String::new(),
                craft_key: Some(r.key),
            }
        }
        Way::Smelt(s) => {
            let inputs = vec![part(p, s.input, 1)];
            Card {
                way,
                ready: inputs[0].have >= 1,
                inputs,
                output: Some(part(p, s.output, 1)),
                station: "Furnace",
                note: format!("Takes {}", seconds(s.ticks)),
                craft_key: None,
            }
        }
        Way::Alloy(a) => {
            let inputs: Vec<Part> = a.inputs.iter().map(|&(k, n)| part(p, k, n)).collect();
            let fuel = match a.fuel {
                Some(f) => format!("Burns {}", name_of(f)),
                None => "Any fuel".into(),
            };
            let station = if a.ticks == 0 { "Workbench" } else { "Furnace" };
            Card {
                way,
                ready: inputs.iter().all(|i| i.have >= i.count),
                inputs,
                output: Some(part(p, a.output, 1)),
                station,
                note: if a.ticks == 0 {
                    "Cold-forged, no fuel".into()
                } else {
                    format!("{}, takes {}", fuel, seconds(a.ticks))
                },
                craft_key: None,
            }
        }
        Way::Fuel(f) => {
            let inputs = vec![part(p, f.key, 1)];
            Card {
                way,
                ready: inputs[0].have >= 1,
                inputs,
                output: None,
                station: "Furnace fuel",
                note: format!("Burns for {}", seconds(f.ticks)),
                craft_key: None,
            }
        }
    }
}

/// Whether every key a furnace way names is an item the game has. The ore plan lists ingots, lapis and glowstone dust
/// that are not registered yet (`smelting.rs` says so); a card for them would show items that cannot be held, so
/// those ways stay out until the items land. This is the one place that changes then: nothing to edit.
fn all_registered(keys: &[&str]) -> bool {
    keys.iter().all(|k| resolve(k).is_some())
}

fn smelts() -> impl Iterator<Item = &'static Smelt> {
    smelting::SMELTS
        .iter()
        .filter(|s| all_registered(&[s.input, s.output]))
}

fn alloys() -> impl Iterator<Item = &'static Alloy> {
    smelting::ALLOYS
        .iter()
        .chain(smelting::TOP_ALLOYS.iter())
        .filter(|a| {
            a.inputs.iter().all(|&(k, _)| resolve(k).is_some()) && all_registered(&[a.output])
        })
}

/// Every way to make `key`, and how many crafting recipes are hidden from the player.
pub fn made_by(p: &Profile, creative: bool, key: &str) -> (Vec<Way>, usize) {
    let mut ways = Vec::new();
    let mut hidden = 0;
    for r in recipe::all() {
        if !same(out_key(&r), key) {
            continue;
        }
        if recipe::visible(p, creative, &r) {
            ways.push(Way::Craft(r));
        } else {
            hidden += 1;
        }
    }
    ways.extend(
        smelts()
            .filter(|s| same(s.output, key))
            .map(|s| Way::Smelt(*s)),
    );
    ways.extend(
        alloys()
            .filter(|a| same(a.output, key))
            .map(|a| Way::Alloy(*a)),
    );
    (ways, hidden)
}

/// Every way `key` is used, and how many crafting recipes are hidden.
pub fn used_in(p: &Profile, creative: bool, key: &str) -> (Vec<Way>, usize) {
    let mut ways = Vec::new();
    let mut hidden = 0;
    for r in recipe::all() {
        if !r.ingredients.iter().any(|&(k, _)| same(k, key)) {
            continue;
        }
        if recipe::visible(p, creative, &r) {
            ways.push(Way::Craft(r));
        } else {
            hidden += 1;
        }
    }
    ways.extend(
        smelts()
            .filter(|s| same(s.input, key))
            .map(|s| Way::Smelt(*s)),
    );
    ways.extend(
        alloys()
            .filter(|a| a.inputs.iter().any(|&(k, _)| same(k, key)))
            .map(|a| Way::Alloy(*a)),
    );
    if let Some(f) = smelting::FUELS
        .iter()
        .find(|f| same(f.key, key) && all_registered(&[f.key]))
    {
        ways.push(Way::Fuel(*f));
    }
    (ways, hidden)
}

/// The inputs of a way, as keys and counts, for the raw-cost walk.
fn inputs_of(way: &Way) -> Vec<(&'static str, u32)> {
    match way {
        Way::Craft(r) => r.ingredients.to_vec(),
        Way::Smelt(s) => vec![(s.input, 1)],
        Way::Alloy(a) => a.inputs.to_vec(),
        Way::Fuel(_) => Vec::new(),
    }
}

/// How many of the output one run of a way gives.
fn yield_of(way: &Way) -> u32 {
    match way {
        Way::Craft(r) => out_count(r),
        _ => 1,
    }
}

/// Adds `n` of `key` to a raw-cost list, breaking it into its parts by its first way of making when it has one. The
/// depth stops a loop in the tables (a way that uses what it makes).
fn expand(
    p: &Profile,
    creative: bool,
    key: &'static str,
    n: u32,
    depth: u8,
    out: &mut Vec<(&'static str, u32)>,
) {
    let first = if depth < 8 {
        made_by(p, creative, key)
            .0
            .into_iter()
            .find(|w| !inputs_of(w).iter().any(|&(k, _)| same(k, key)))
    } else {
        None
    };
    match first {
        Some(way) => {
            // Whole runs: three planks need one run of four.
            let runs = n.div_ceil(yield_of(&way).max(1));
            for (k, c) in inputs_of(&way) {
                expand(p, creative, k, c * runs, depth + 1, out);
            }
        }
        None => match out.iter_mut().find(|(k, _)| same(k, key)) {
            Some(e) => e.1 += n,
            None => out.push((key, n)),
        },
    }
}

/// Everything the viewer shows for `key`.
pub fn item_view(p: &Profile, creative: bool, key: &'static str) -> ItemView {
    let (made, hidden_made) = made_by(p, creative, key);
    let (used, hidden_used) = used_in(p, creative, key);
    let mut raw_keys = Vec::new();
    expand(p, creative, key, 1, 0, &mut raw_keys);
    // An item with no way of making it is its own raw material: the cost list is empty, not a loop to itself.
    let raw = if made.is_empty() {
        Vec::new()
    } else {
        raw_keys.into_iter().map(|(k, n)| part(p, k, n)).collect()
    };
    let stack = stack_of(key);
    let skill = made
        .iter()
        .chain(used.iter())
        .find_map(|w| match w {
            Way::Craft(r) => Some(super::recipes::category(r)),
            _ => None,
        })
        .unwrap_or(super::collections::Cat::General);
    let summary = summary_of(&made, used.len() + hidden_used, super::recipes::source(key));
    ItemView {
        key,
        skill,
        summary,
        name: name_of(key),
        kind: kind_of(key),
        rarity: rarity::of(&stack),
        stack,
        gathered: super::recipes::source(key),
        made: made.into_iter().map(|w| card(p, w)).collect(),
        used: used.into_iter().map(|w| card(p, w)).collect(),
        hidden_made,
        hidden_used,
        raw,
    }
}

/// The item card's sentences. The first says how to get it (the first way of making it, else where it is found), the
/// second how much use it has.
fn summary_of(made: &[Way], used: usize, found: Option<&str>) -> String {
    let names = |keys: Vec<&str>| -> String {
        let n: Vec<String> = keys.into_iter().map(name_of).collect();
        match n.len() {
            0 => String::new(),
            1 => n[0].clone(),
            _ => format!("{} and {}", n[..n.len() - 1].join(", "), n[n.len() - 1]),
        }
    };
    let mut text = match made.first() {
        Some(Way::Craft(r)) => format!(
            "Crafted from {}.",
            names(r.ingredients.iter().map(|&(k, _)| k).collect())
        ),
        Some(Way::Smelt(s)) => format!("Smelted from {}.", names(vec![s.input])),
        Some(Way::Alloy(_)) => "Alloyed in a furnace.".to_string(),
        Some(Way::Fuel(_)) | None => match found {
            Some(src) => format!("{src}."),
            None => "A raw material.".to_string(),
        },
    };
    match used {
        0 => {}
        1 => text.push_str(" Used in 1 recipe."),
        n => text.push_str(&format!(" Used in {n} recipes.")),
    }
    text
}

/// Whether the player has met an item: collected it, or holds it.
fn met(p: &Profile, key: &str) -> bool {
    p.collections.count(key) > 0 || p.inventory.count(key) > 0
}

/// Every item the viewer can look up for this player, in the creative list's order.
pub fn known(p: &Profile, creative: bool) -> Vec<&'static str> {
    let mut seen: Vec<&'static str> = Vec::new();
    let add = |k: &'static str, seen: &mut Vec<&'static str>| {
        if !seen.iter().any(|s| same(s, k)) {
            seen.push(k);
        }
    };
    if !creative {
        for r in recipe::all()
            .iter()
            .filter(|r| recipe::visible(p, false, r))
        {
            add(out_key(r), &mut seen);
            for &(k, _) in r.ingredients {
                add(k, &mut seen);
            }
        }
        // A furnace chain opens with its first input, the way a crafting recipe does. Two passes follow an alloy
        // whose ingot a smelt has just opened.
        for _ in 0..2 {
            for s in smelts() {
                if met(p, s.input) || seen.iter().any(|k| same(k, s.input)) {
                    add(s.input, &mut seen);
                    add(s.output, &mut seen);
                }
            }
            for a in alloys() {
                if a.inputs
                    .iter()
                    .any(|&(k, _)| met(p, k) || seen.iter().any(|s| same(s, k)))
                {
                    for &(k, _) in a.inputs {
                        add(k, &mut seen);
                    }
                    add(a.output, &mut seen);
                }
            }
        }
    }
    creative::by_id()
        .into_iter()
        .filter_map(|l| {
            let key = resolve(&l.id)?;
            (creative || met(p, key) || seen.iter().any(|s| same(s, key))).then_some(key)
        })
        .collect()
}

/// A search result as a book slot, for its tooltip: the item, its kind and how many ways it is made and used.
pub fn hit_slot(h: &Hit) -> super::Slot {
    let ways = |n: usize| match n {
        0 => "None".to_string(),
        1 => "1 way".to_string(),
        n => format!("{n} ways"),
    };
    super::Slot::new("recipes", h.name.clone(), kind_of(h.key), "")
        .item(h.stack.clone())
        .line("Made", ways(h.made))
        .line("Used", ways(h.used))
}

/// An ingredient or output on a card as a book slot, for its tooltip: its name and kind, how many the card takes or
/// gives, and how many the bag holds.
pub fn part_slot(p: &Part) -> super::Slot {
    super::Slot::new("recipes", p.name.clone(), kind_of(p.key), "")
        .item(p.stack.clone())
        .line("On the card", p.count.to_string())
        .line("In your bag", p.have.to_string())
}

/// The items the player starred, as hits, in key order. A key the tables no longer know is dropped.
pub fn favourites(p: &Profile, creative: bool) -> Vec<Hit> {
    p.collections
        .favourites()
        .filter_map(resolve)
        .map(|key| Hit {
            key,
            name: name_of(key),
            stack: stack_of(key),
            made: made_by(p, creative, key).0.len(),
            used: used_in(p, creative, key).0.len(),
        })
        .collect()
}

/// A search over the known items: names that start with the text first, then names with a word that starts with it,
/// then names that contain it. An empty search finds nothing (the page shows its categories then).
pub fn search(p: &Profile, creative: bool, query: &str) -> Vec<Hit> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let mut hits: Vec<(u8, Hit)> = known(p, creative)
        .into_iter()
        .filter_map(|key| {
            let name = name_of(key);
            let lower = name.to_lowercase();
            let rank = if lower.starts_with(&q) {
                0
            } else if lower.split(' ').any(|w| w.starts_with(&q)) {
                1
            } else if lower.contains(&q) {
                2
            } else {
                return None;
            };
            Some((
                rank,
                Hit {
                    key,
                    name,
                    stack: stack_of(key),
                    made: made_by(p, creative, key).0.len(),
                    used: used_in(p, creative, key).0.len(),
                },
            ))
        })
        .collect();
    hits.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.name.cmp(&b.1.name)));
    hits.into_iter().map(|(_, h)| h).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_item_card_names_its_skill_and_says_how_to_get_it() {
        let p = Profile::default();
        let axe = item_view(&p, true, "orvale:oak_axe");
        assert_eq!(axe.skill, super::super::collections::Cat::Foraging);
        assert!(axe.summary.starts_with("Crafted from "), "{}", axe.summary);
        let log = item_view(&p, true, "orvale:oak_log");
        assert!(log.summary.starts_with("Chop trees."), "{}", log.summary);
        assert!(log.summary.contains("Used in"), "{}", log.summary);
        assert_ne!(log.skill, super::super::collections::Cat::General);
    }

    #[test]
    fn every_craftable_item_page_shows_its_recipe() {
        let p = profile();
        for r in recipe::all() {
            let key = out_key(&r);
            let (ways, hidden) = made_by(&p, true, key);
            assert_eq!(hidden, 0, "{} hidden in creative", r.key);
            assert!(
                ways.iter()
                    .any(|w| matches!(w, Way::Craft(c) if c.key == r.key)),
                "{} missing from the page of {key}",
                r.key
            );
            let v = item_view(&p, true, resolve(key).unwrap());
            assert!(!v.made.is_empty(), "{key} page has no Made tab entry");
        }
    }

    #[test]
    fn every_ingredient_page_lists_its_use() {
        let p = profile();
        for r in recipe::all() {
            for &(k, _) in r.ingredients {
                if k == ANY_LOG {
                    continue;
                }
                let (ways, _) = used_in(&p, true, k);
                assert!(
                    ways.iter()
                        .any(|w| matches!(w, Way::Craft(c) if c.key == r.key)),
                    "{} missing from Used of {k}",
                    r.key
                );
            }
        }
    }

    fn profile() -> Profile {
        Profile::default()
    }

    #[test]
    fn every_recipe_part_resolves_to_an_item() {
        for r in recipe::all() {
            assert!(resolve(out_key(&r)).is_some(), "output of {}", r.key);
            for &(k, _) in r.ingredients {
                assert!(
                    resolve(k).is_some() || k == ANY_LOG,
                    "ingredient {k} of {}",
                    r.key
                );
            }
        }
    }

    #[test]
    fn creative_finds_every_output_by_name() {
        let p = profile();
        for r in recipe::all() {
            let key = out_key(&r);
            let name = name_of(key);
            let hits = search(&p, true, &name);
            assert!(
                hits.iter().any(|h| same(h.key, key)),
                "{name} is not found by its own name"
            );
        }
    }

    #[test]
    fn plank_is_made_from_a_log_and_makes_sticks() {
        let p = profile();
        let v = item_view(&p, true, "plank");
        assert!(v
            .made
            .iter()
            .any(|c| c.inputs.iter().any(|i| i.key == "orvale:oak_log")));
        assert!(v
            .used
            .iter()
            .any(|c| c.output.as_ref().is_some_and(|o| o.key == "orvale:stick")));
        // Four planks from one run: the stick's raw cost is whole logs.
        let stick = item_view(&p, true, "orvale:stick");
        assert_eq!(stick.raw.len(), 1);
        assert_eq!(stick.raw[0].key, "orvale:oak_log");
        assert_eq!(stick.raw[0].count, 1);
    }

    #[test]
    fn furnace_ways_show_up_both_ways() {
        let p = profile();
        let glass = item_view(&p, true, "glass");
        assert!(glass.made.iter().any(|c| matches!(c.way, Way::Smelt(_))));
        let sand = item_view(&p, true, "sand");
        assert!(sand.used.iter().any(|c| matches!(c.way, Way::Smelt(_))));
        let log = item_view(&p, true, "orvale:oak_log");
        assert!(log.used.iter().any(|c| matches!(c.way, Way::Fuel(_))));
    }

    #[test]
    fn a_furnace_way_with_an_unregistered_item_is_left_out() {
        // The ore plan's ingots are not materials yet, so no card may name one.
        for s in smelts() {
            assert!(resolve(s.input).is_some() && resolve(s.output).is_some());
        }
        for a in alloys() {
            assert!(resolve(a.output).is_some());
        }
        let p = profile();
        for key in known(&p, true) {
            let v = item_view(&p, true, key);
            for c in v.made.iter().chain(v.used.iter()) {
                for part in c.inputs.iter().chain(c.output.iter()) {
                    assert!(
                        resolve(part.key).is_some() || part.key == ANY_LOG,
                        "{} on a card for {key}",
                        part.key
                    );
                }
            }
        }
    }

    #[test]
    fn a_fresh_survival_player_cannot_look_up_what_they_have_not_met() {
        let p = profile();
        let all = known(&p, true).len();
        assert!(known(&p, false).len() < all);
        assert!(search(&p, false, "verdant").is_empty());
        assert!(!search(&p, true, "verdant").is_empty());
    }

    #[test]
    fn locked_recipes_are_counted_not_shown() {
        let p = profile();
        let seen = item_view(&p, true, "plank");
        let hidden = item_view(&p, false, "plank");
        assert!(hidden.made.len() + hidden.hidden_made >= seen.made.len());
        assert!(hidden.hidden_made > 0 || hidden.made.len() == seen.made.len());
    }

    #[test]
    fn search_ranks_a_name_start_before_a_contained_word() {
        let p = profile();
        let hits = search(&p, true, "oak");
        assert!(!hits.is_empty());
        let first = hits[0].name.to_lowercase();
        assert!(first.starts_with("oak"), "first hit was {first}");
    }

    #[test]
    fn creative_search_finds_more_than_two_rows() {
        // The book scrolls a result list longer than two rows of nine; Creative has far more than that.
        assert!(search(&profile(), true, "e").len() > 18);
    }

    #[test]
    fn an_empty_search_finds_nothing() {
        assert!(search(&profile(), true, "  ").is_empty());
    }
}
