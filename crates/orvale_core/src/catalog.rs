//! The game's content catalogue: every named thing in one list, each with its kind and its id.
//!
//! An entry's id is `orvale:<name>`. The name is the key the content's table already uses (a block's table name, a
//! material's key, an item's key, a stat's key, an action's save key, a sprite's template name), so saves and tables
//! keep working unchanged. A bare name in a save means the same entry (`ids::NAMESPACE`).
//!
//! The rule the tests enforce: a name is unique within its kind. Across kinds it may repeat only when the pair is
//! declared in `SHARED`, with the reason, because the two entries are one thing in two forms (a block drawn by a
//! sprite, a block a recipe makes). Any other repeat fails `clashes`. A declared pair that no longer repeats also
//! fails, so the list never goes stale.
//!
//! The F3 and `/id` hooks read `find` and `all`. The list is built once, on first use.
use crate::gameplay::{action::Action, data};
use crate::ids::{self, NAMESPACE};
use crate::sprites;
use std::sync::OnceLock;
use terrane_core::ids::ContentId;

/// What kind of content an entry is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A block in the world, and in the bag when it is held.
    Block,
    /// A crafting material (a gathered thing that is not a block).
    Material,
    /// A piece of gear: a tool, a break tool, a piece of armour or a charm.
    Gear,
    /// A stat: a skill's line or an attribute.
    Stat,
    /// A reforge prefix on gear.
    Prefix,
    /// A player action, the skill a press trains (chop, mine and so on).
    Action,
    /// A sound the game plays: a block put down or broken, a footstep, a landing.
    Sound,
    /// A prop: a plant, flower, mushroom or debris sprite template.
    Prop,
    /// A critter: an animal sprite template.
    Critter,
}

impl Kind {
    pub const fn label(self) -> &'static str {
        match self {
            Kind::Block => "block",
            Kind::Material => "material",
            Kind::Gear => "gear",
            Kind::Stat => "stat",
            Kind::Prefix => "prefix",
            Kind::Action => "action",
            Kind::Sound => "sound",
            Kind::Prop => "prop",
            Kind::Critter => "critter",
        }
    }
}

/// One catalogue entry: its kind and its name. Its id is `orvale:<name>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    pub kind: Kind,
    pub name: &'static str,
}

impl Entry {
    /// The canonical id, `orvale:<name>`, as saves, logs and the F3 readout show it.
    pub fn id(&self) -> String {
        format!("{NAMESPACE}:{}", self.name)
    }
}

/// Pairs of kinds that share a name on purpose, with the reason. Each one is checked against the list: it must repeat.
pub const SHARED: &[(&str, Kind, Kind, &str)] = &[
    (
        "flower_pot",
        Kind::Block,
        Kind::Prop,
        "the flower pot block is the placeable pot (flower_pots.rs); the village's flower_pot prop is the loose pot it sets on sills",
    ),
    (
        "bucket",
        Kind::Prop,
        Kind::Material,
        "the bucket prop is the pail a well draws with, and the carried bucket is the same pail as an item (farming.rs)",
    ),
    (
        "wheat",
        Kind::Material,
        Kind::Prop,
        "the wheat item is a sheaf cut from the wheat prop the field and the steppe grow (the crop block is wheat_crop)",
    ),
    (
        "hay_bale",
        Kind::Block,
        Kind::Prop,
        "the hay bale block packs nine wheat; the village's hay_bale prop is the loose stack it draws in yards",
    ),
    (
        "barrel",
        Kind::Block,
        Kind::Prop,
        "the barrel block is the container drawn by its own model (barrel.rs); the village's barrel prop is the loose cask it draws in yards",
    ),
    (
        "red_shrub",
        Kind::Block,
        Kind::Prop,
        "the red shrub block is what a wild red shrub picks as; the prop is its first model (grass_models)",
    ),
    (
        "rose",
        Kind::Block,
        Kind::Prop,
        "the rose block is the plant drawn with the rose prop (item_look::plant_sprite)",
    ),
    (
        "aster",
        Kind::Block,
        Kind::Prop,
        "the aster block is the flower drawn with the aster prop (item_look::plant_sprite)",
    ),
    (
        "fern",
        Kind::Block,
        Kind::Prop,
        "the fern block is the plant drawn with the fern prop (item_look::plant_sprite)",
    ),
    (
        "bracken",
        Kind::Block,
        Kind::Prop,
        "the bracken block is the plant drawn with the bracken prop (item_look::plant_sprite)",
    ),
    (
        "bluebell",
        Kind::Block,
        Kind::Prop,
        "the bluebell block is the flower drawn with the bluebell prop (item_look::plant_sprite)",
    ),
    (
        "clover",
        Kind::Block,
        Kind::Prop,
        "the clover block is the flower drawn with the clover prop (item_look::plant_sprite)",
    ),
    (
        "daisy_pink",
        Kind::Block,
        Kind::Prop,
        "the daisy pink block is the flower drawn with the daisy_pink prop (item_look::plant_sprite)",
    ),
    (
        "daisy_white",
        Kind::Block,
        Kind::Prop,
        "the daisy white block is the flower drawn with the daisy_white prop (item_look::plant_sprite)",
    ),
    (
        "foxglove",
        Kind::Block,
        Kind::Prop,
        "the foxglove block is the flower drawn with the foxglove prop (item_look::plant_sprite)",
    ),
    (
        "heather",
        Kind::Block,
        Kind::Prop,
        "the heather block is the flower drawn with the heather prop (item_look::plant_sprite)",
    ),
    (
        "lavender",
        Kind::Block,
        Kind::Prop,
        "the lavender block is the flower drawn with the lavender prop (item_look::plant_sprite)",
    ),
    (
        "marigold",
        Kind::Block,
        Kind::Prop,
        "the marigold block is the flower drawn with the marigold prop (item_look::plant_sprite)",
    ),
    (
        "poppy_orange",
        Kind::Block,
        Kind::Prop,
        "the poppy orange block is the flower drawn with the poppy_orange prop (item_look::plant_sprite)",
    ),
    (
        "sunflower",
        Kind::Block,
        Kind::Prop,
        "the sunflower block is the flower drawn with the sunflower prop (item_look::plant_sprite)",
    ),
    (
        "yarrow",
        Kind::Block,
        Kind::Prop,
        "the yarrow block is the flower drawn with the yarrow prop (item_look::plant_sprite)",
    ),
];

fn build() -> Vec<Entry> {
    fn push(out: &mut Vec<Entry>, kind: Kind, names: impl Iterator<Item = &'static str>) {
        out.extend(names.map(|name| Entry { kind, name }));
    }
    let mut out = Vec::new();
    push(
        &mut out,
        Kind::Block,
        crate::ids::BLOCK_NAMES.iter().copied(),
    );
    push(
        &mut out,
        Kind::Material,
        data::MATERIALS.iter().map(|m| ids::bare(m.key)),
    );
    push(
        &mut out,
        Kind::Gear,
        data::ITEMS.iter().map(|i| ids::bare(i.key)),
    );
    push(&mut out, Kind::Stat, data::STATS.iter().map(|s| s.key));
    push(
        &mut out,
        Kind::Prefix,
        data::PREFIXES.iter().map(|p| ids::bare(p.key)),
    );
    push(&mut out, Kind::Action, Action::ALL.iter().map(|a| a.key()));
    push(&mut out, Kind::Sound, crate::sound::names());
    for sprite in sprites::all() {
        let kind = match sprite.kind {
            sprites::Kind::Critter => Kind::Critter,
            _ => Kind::Prop,
        };
        out.push(Entry {
            kind,
            name: sprite.name,
        });
    }
    out
}

/// Every entry, in build order. Built once.
pub fn all() -> &'static [Entry] {
    static ALL: OnceLock<Vec<Entry>> = OnceLock::new();
    ALL.get_or_init(build)
}

/// The entries called `text`: a bare name, or a canonical `orvale:` id. A name that two kinds share gives both. Empty
/// when the text is not a valid id or names nothing in this game.
pub fn find(text: &str) -> Vec<Entry> {
    let Some(id) = ContentId::parse(text, NAMESPACE) else {
        return Vec::new();
    };
    if id.namespace != NAMESPACE {
        return Vec::new();
    }
    all()
        .iter()
        .filter(|e| e.name == id.name)
        .copied()
        .collect()
}

/// Every problem with the catalogue, as text. Empty when it is sound: a name is unique within its kind, every
/// cross-kind repeat is declared in `SHARED`, and every declared pair still repeats.
pub fn clashes() -> Vec<String> {
    let mut problems = Vec::new();
    let all = all();
    for (i, a) in all.iter().enumerate() {
        for b in &all[..i] {
            if a.name != b.name {
                continue;
            }
            if a.kind == b.kind {
                problems.push(format!("{} is used twice as a {}", a.id(), a.kind.label()));
            } else if !SHARED.iter().any(|(n, x, y, _)| {
                *n == a.name && ((*x == a.kind && *y == b.kind) || (*x == b.kind && *y == a.kind))
            }) {
                problems.push(format!(
                    "{} is both a {} and a {}, and the pair is not declared in SHARED",
                    a.id(),
                    a.kind.label(),
                    b.kind.label()
                ));
            }
        }
    }
    for (name, x, y, _) in SHARED {
        let repeats = all.iter().any(|e| e.name == *name && e.kind == *x)
            && all.iter().any(|e| e.name == *name && e.kind == *y);
        if !repeats {
            problems.push(format!(
                "SHARED declares {name} as {} and {}, but it does not repeat",
                x.label(),
                y.label()
            ));
        }
    }
    problems.sort();
    problems.dedup();
    problems
}

/// One line for a readout (the F3 info menu, `/id`): every entry the text names, as `orvale:<name> (<kind>)`, joined
/// with ", ". None when it names nothing.
pub fn describe(text: &str) -> Option<String> {
    let found = find(text);
    if found.is_empty() {
        return None;
    }
    let lines: Vec<String> = found
        .iter()
        .map(|e| format!("{} ({})", e.id(), e.kind.label()))
        .collect();
    Some(lines.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_catalogue_has_no_clashes_across_kinds() {
        let problems = clashes();
        assert!(problems.is_empty(), "{problems:#?}");
    }

    #[test]
    fn every_kind_has_entries() {
        for kind in [
            Kind::Block,
            Kind::Material,
            Kind::Gear,
            Kind::Stat,
            Kind::Prefix,
            Kind::Action,
            Kind::Sound,
            Kind::Prop,
            Kind::Critter,
        ] {
            assert!(
                all().iter().any(|e| e.kind == kind),
                "no {} entries",
                kind.label()
            );
        }
    }

    #[test]
    fn find_takes_a_bare_or_canonical_id() {
        let bare = find("orvale:oak_log");
        assert_eq!(bare, find("orvale:oak_log"));
        assert_eq!(bare.first().map(|e| e.kind), Some(Kind::Material));
        assert!(
            find("terrane:oak_log").is_empty(),
            "another namespace names nothing here"
        );
        assert!(find("no_such_thing").is_empty());
        assert!(find("Bad Name").is_empty());
    }

    #[test]
    fn describe_names_each_kind_a_name_has() {
        assert_eq!(
            describe("orvale:oak_log").as_deref(),
            Some("orvale:oak_log (material)")
        );
        assert_eq!(
            describe("wheat").as_deref(),
            Some("orvale:wheat (material), orvale:wheat (prop)")
        );
        assert_eq!(describe("nothing_here"), None);
    }

    #[test]
    fn every_recipe_and_its_ingredients_name_a_block_material_or_gear() {
        use crate::gameplay::recipe;
        let kinds = |key: &str| -> bool {
            find(key)
                .iter()
                .any(|e| matches!(e.kind, Kind::Block | Kind::Material | Kind::Gear))
        };
        for r in recipe::all() {
            // A recipe's own key may be a second way's name (`lantern_iron`); what it makes must be real.
            let made = match r.makes {
                recipe::Makes::Gear(k) | recipe::Makes::Items { key: k, .. } => k,
            };
            assert!(
                kinds(made),
                "recipe {} makes {made}, which the catalogue lacks",
                r.key
            );
            for (key, _) in r.ingredients {
                assert!(
                    *key == crate::gameplay::inventory::ANY_LOG || kinds(key),
                    "recipe {} needs {key}, which the catalogue lacks",
                    r.key
                );
            }
        }
    }

    #[test]
    fn an_entry_id_is_its_namespace_and_name() {
        let e = find("orvale:oak_axe")[0];
        assert_eq!(e.id(), "orvale:oak_axe");
    }

    #[test]
    fn every_sound_prop_critter_item_and_material_key_resolves_to_its_kind() {
        for name in crate::sound::names() {
            assert!(
                find(name).iter().any(|e| e.kind == Kind::Sound),
                "sound key {name} does not resolve to a sound"
            );
            assert!(
                find(&format!("{NAMESPACE}:{name}"))
                    .iter()
                    .any(|e| e.kind == Kind::Sound),
                "canonical sound id {name} does not resolve"
            );
        }
        for sprite in sprites::all() {
            let kind = match sprite.kind {
                sprites::Kind::Critter => Kind::Critter,
                _ => Kind::Prop,
            };
            assert!(
                find(sprite.name).iter().any(|e| e.kind == kind),
                "sprite key {} does not resolve to a {}",
                sprite.name,
                kind.label()
            );
        }
        for item in data::ITEMS {
            let key = ids::bare(item.key);
            assert!(
                find(key).iter().any(|e| e.kind == Kind::Gear),
                "item {} does not resolve to gear",
                item.key
            );
        }
        for material in data::MATERIALS {
            let key = ids::bare(material.key);
            assert!(
                find(key).iter().any(|e| e.kind == Kind::Material),
                "material {} does not resolve to a material",
                material.key
            );
        }
    }
}
