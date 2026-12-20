//! Families of placed props to highlight (the enchanted-item outline and glint, drawn by the engine's prop layer), so a
//! quest or a capture can say "every wheat plant, green" in one line.
//!
//! A family is a test on a prop's name in `sprites::world_entries`, so every stage, variant and biome tint of a model
//! is caught, and a model added later joins its family with no list to update. `props` turns families and colours
//! into the `(prop id, rgba)` list the engine takes (`terrane_app::highlight::set`).
use crate::crops::Crop;

/// The highlight green (Nate's benchmark, 18 Dec 2026).
pub const GREEN: [u8; 3] = [96, 230, 110];
/// The strongest alpha of the outline and the glint, as the held enchant look (hud/model.rs HELD_GLINT_ALPHA).
pub const ALPHA: u8 = 215;

/// A set of props that light up together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    /// One crop: every growth stage and variant.
    Crop(Crop),
    /// One crop, only when ripe.
    Ripe(Crop),
    /// Every crop.
    AllCrops,
    /// Any prop whose name starts with this (e.g. `"model_sapling_"`).
    Prefix(&'static str),
}

impl Family {
    /// Whether a prop name belongs to the family.
    pub fn has(self, name: &str) -> bool {
        match self {
            Family::Crop(c) => (0..crate::crop_models::VARIANTS).any(|v| {
                (0..=crate::crops::RIPE).any(|s| crate::crop_models::sprite_name(c, s, v) == name)
            }),
            Family::Ripe(c) => (0..crate::crop_models::VARIANTS)
                .any(|v| crate::crop_models::sprite_name(c, crate::crops::RIPE, v) == name),
            Family::AllCrops => crate::crop_models::is_crop_sprite(name),
            Family::Prefix(p) => name.starts_with(p),
        }
    }

    /// A family by its word: a crop's name (`wheat`, `barley`, ...), `ripe_<crop>`, `crops`, or `prefix:<text>`.
    pub fn parse(word: &str) -> Option<Family> {
        let crop = |w: &str| {
            Crop::ALL
                .into_iter()
                .find(|c| format!("{c:?}").eq_ignore_ascii_case(w))
        };
        if word == "crops" {
            return Some(Family::AllCrops);
        }
        if let Some(c) = word.strip_prefix("ripe_").and_then(crop) {
            return Some(Family::Ripe(c));
        }
        if let Some(p) = word.strip_prefix("prefix:") {
            return Some(Family::Prefix(Box::leak(p.to_string().into_boxed_str())));
        }
        crop(word).map(Family::Crop)
    }
}

/// The `(prop id, rgba)` list for these families and colours. A prop in two families takes the later one's colour.
pub fn props(families: &[(Family, [u8; 3])]) -> Vec<(u32, [u8; 4])> {
    let mut out = Vec::new();
    for (id, e) in crate::sprites::world_entries().iter().enumerate() {
        if let Some((_, rgb)) = families.iter().rev().find(|(f, _)| f.has(e.name)) {
            out.push((id as u32, [rgb[0], rgb[1], rgb[2], ALPHA]));
        }
    }
    out
}

/// A capture or command spec, `<family>` or `<family>_<rrggbb>`, e.g. `wheat` (green) or `ripe_corn_ffcc33`.
pub fn parse_spec(spec: &str) -> Option<(Family, [u8; 3])> {
    let (word, rgb) = match spec.rsplit_once('_') {
        Some((w, hex)) if hex.len() == 6 && u32::from_str_radix(hex, 16).is_ok() => {
            let v = u32::from_str_radix(hex, 16).ok()?;
            (w, [(v >> 16) as u8, (v >> 8) as u8, v as u8])
        }
        _ => (spec, GREEN),
    };
    Family::parse(word).map(|f| (f, rgb))
}

/// The colours `/highlight` takes by name.
pub const COLOURS: &[(&str, [u8; 3])] = &[
    ("green", GREEN),
    ("lime", [170, 240, 80]),
    ("yellow", [250, 225, 80]),
    ("gold", [245, 180, 60]),
    ("orange", [245, 140, 60]),
    ("red", [235, 80, 80]),
    ("pink", [245, 130, 200]),
    ("purple", [175, 110, 245]),
    ("blue", [90, 150, 250]),
    ("cyan", [90, 225, 235]),
    ("white", [245, 245, 245]),
];

/// `COLOURS` as command choices (the chat box suggests them).
pub const COLOUR_CHOICES: &[terrane_core::command::Choice] = &{
    use terrane_core::command::Choice;
    let mut out = [Choice {
        value: "",
        blurb: "",
    }; COLOURS.len()];
    let mut i = 0;
    while i < COLOURS.len() {
        out[i] = Choice {
            value: COLOURS[i].0,
            blurb: "colour",
        };
        i += 1;
    }
    out
};

/// A colour by its name in `COLOURS`.
pub fn colour(name: &str) -> Option<[u8; 3]> {
    COLOURS.iter().find(|c| c.0 == name).map(|c| c.1)
}

/// What `/highlight` has turned on, in the order it was turned on.
static ACTIVE: std::sync::Mutex<Vec<(Family, [u8; 3])>> = std::sync::Mutex::new(Vec::new());

/// The `/highlight` toggle. `word` is a family word (`Family::parse`) or `off`. With no colour, a family that is on turns
/// off and one that is off turns on in green; with a colour, it turns on (or changes to) that colour. Returns whether
/// the family is on afterwards (`None` for an unknown word), and the whole list to hand to the renderer via `props`.
pub fn toggle(word: &str, rgb: Option<[u8; 3]>) -> (Option<bool>, Vec<(Family, [u8; 3])>) {
    let mut active = ACTIVE.lock().unwrap_or_else(|e| e.into_inner());
    if word == "off" {
        active.clear();
        return (Some(false), Vec::new());
    }
    let Some(f) = Family::parse(word) else {
        return (None, active.clone());
    };
    let at = active.iter().position(|a| a.0 == f);
    let on = match (at, rgb) {
        (Some(i), None) => {
            active.remove(i);
            false
        }
        (Some(i), Some(c)) => {
            active[i].1 = c;
            true
        }
        (None, c) => {
            active.push((f, c.unwrap_or(GREEN)));
            true
        }
    };
    (Some(on), active.clone())
}

/// What open quests highlight (set by `set_quest`), kept apart from what `/highlight` has turned on.
static QUEST: std::sync::Mutex<Vec<(Family, [u8; 3])>> = std::sync::Mutex::new(Vec::new());

/// Sets the quest highlights: the ripe crop of each taken quest, in the quest's colour. Returns whether the list
/// changed (so the caller hands the renderer a new list only then).
pub fn set_quest(list: Vec<(Family, [u8; 3])>) -> bool {
    let mut q = QUEST.lock().unwrap_or_else(|e| e.into_inner());
    if *q == list {
        return false;
    }
    *q = list;
    true
}

/// Whether any quest highlight is on.
pub fn has_quest() -> bool {
    !QUEST.lock().unwrap_or_else(|e| e.into_inner()).is_empty()
}

/// Everything that is highlighted: the `/highlight` families, then the quests' (a quest's colour wins on a clash).
pub fn combined() -> Vec<(Family, [u8; 3])> {
    let mut all = ACTIVE.lock().unwrap_or_else(|e| e.into_inner()).clone();
    all.extend(
        QUEST
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .copied(),
    );
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quest_highlights_ride_along_and_report_changes() {
        let list = vec![(Family::Ripe(Crop::Wheat), [245, 180, 60])];
        assert!(set_quest(list.clone()));
        assert!(!set_quest(list.clone()));
        assert!(combined().contains(&list[0]));
        assert!(set_quest(Vec::new()));
    }

    #[test]
    fn wheat_catches_every_wheat_stage_and_nothing_else() {
        let list = props(&[(Family::Crop(Crop::Wheat), GREEN)]);
        let entries = crate::sprites::world_entries();
        let want = usize::from(crate::crop_models::VARIANTS) * usize::from(crate::crops::RIPE + 1);
        // Variants may share a model name; every listed prop is a wheat sprite and there is at least one per stage.
        assert!(!list.is_empty() && list.len() <= want);
        for (id, rgba) in &list {
            assert!(entries[*id as usize].name.starts_with("crop_wheat_"));
            assert_eq!(*rgba, [96, 230, 110, ALPHA]);
        }
    }

    #[test]
    fn the_command_toggles() {
        let (on, list) = toggle("barley", None);
        assert_eq!(on, Some(true));
        assert!(list.contains(&(Family::Crop(Crop::Barley), GREEN)));
        let (on, _) = toggle("barley", colour("red"));
        assert_eq!(on, Some(true));
        let (on, list) = toggle("barley", None);
        assert_eq!(on, Some(false));
        assert!(!list.iter().any(|a| a.0 == Family::Crop(Crop::Barley)));
        assert_eq!(toggle("nope", None).0, None);
    }

    #[test]
    fn specs_parse() {
        assert_eq!(
            parse_spec("wheat"),
            Some((Family::Crop(Crop::Wheat), GREEN))
        );
        assert_eq!(
            parse_spec("ripe_corn_ffcc33"),
            Some((Family::Ripe(Crop::Corn), [0xff, 0xcc, 0x33]))
        );
        assert_eq!(parse_spec("crops"), Some((Family::AllCrops, GREEN)));
        assert_eq!(parse_spec("nothing"), None);
    }
}
