//! Recipes in the options search: a search for an item name lists the item, and choosing it opens the Hearthbook on that
//! item's recipe page. The search (`search.rs`) knows no game text; this is the provider the game registers with it.
//!
//! A provider is asked with no profile in hand, so it keeps a list of the items the player knows, refreshed by the
//! menu's frame while someone is typing. In survival it lists only what the Recipes page would find, so the search
//! never names an item the player has not met.
use super::search::{Hit, Provider};
use orvale_core::gameplay::profile::Profile;
use orvale_core::hub::viewer;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

/// How long a refreshed list is trusted. The profile does not change while a menu is up, so this only catches the
/// first frames after a pickup.
const STALE: Duration = Duration::from_secs(2);

/// The items the search may offer: their key, name, and the name in lower case for matching.
type Known = Vec<(&'static str, String, String)>;

/// The shared list: the menu's frame fills it, the provider reads it.
#[derive(Clone, Default)]
pub struct Items {
    known: Rc<RefCell<Known>>,
    at: Rc<RefCell<Option<Instant>>>,
}

impl Items {
    /// Refresh the list if it is older than `STALE`. Called while the options search has text.
    pub fn refresh(&self, profile: &Profile, creative: bool) {
        let fresh = self.at.borrow().is_some_and(|t| t.elapsed() < STALE);
        if fresh {
            return;
        }
        *self.known.borrow_mut() = viewer::known(profile, creative)
            .into_iter()
            .map(|key| {
                let name = viewer::name_of(key);
                let lower = name.to_lowercase();
                (key, name, lower)
            })
            .collect();
        *self.at.borrow_mut() = Some(Instant::now());
    }

    /// Forget the list: the title screen's Options has no Pack to open, so it offers no recipes.
    pub fn clear(&self) {
        self.known.borrow_mut().clear();
        *self.at.borrow_mut() = None;
    }

    /// The provider to register with the search.
    pub fn provider(&self) -> Box<dyn Provider> {
        Box::new(RecipeHits(self.clone()))
    }
}

struct RecipeHits(Items);

impl Provider for RecipeHits {
    fn hits(&self, terms: &[String]) -> Vec<Hit> {
        self.0
            .known
            .borrow()
            .iter()
            .filter(|(_, _, lower)| terms.iter().all(|t| lower.contains(t.as_str())))
            .map(|(key, name, _)| Hit {
                title: name.clone(),
                crumb: "Recipes".into(),
                keys: String::new(),
                target: format!("recipe/{key}"),
                focus: String::new(),
            })
            .collect()
    }
}

/// The item a recipe hit's target names, ready for the book's page. None for any other target.
pub fn item_of(target: &str) -> Option<&'static str> {
    target.strip_prefix("recipe/").and_then(viewer::resolve)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_finds_its_item_and_the_target_round_trips() {
        let items = Items::default();
        items.refresh(&Profile::default(), true);
        let p = items.provider();
        let hits = p.hits(&["oak".to_string(), "axe".to_string()]);
        let hit = hits.iter().find(|h| h.title == "Oak Axe").expect("Oak Axe");
        assert_eq!(item_of(&hit.target), Some("orvale:oak_axe"));
        assert_eq!(hit.crumb, "Recipes");
        assert_eq!(item_of("options/graphics"), None);
    }

    #[test]
    fn survival_offers_only_what_the_player_knows() {
        let items = Items::default();
        items.refresh(&Profile::default(), false);
        let p = items.provider();
        assert!(p.hits(&["verdant".to_string()]).is_empty());
    }
}
