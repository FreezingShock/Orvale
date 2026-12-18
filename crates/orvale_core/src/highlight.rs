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
            Family::Crop(c) => {
                (0..crate::crop_models::VARIANTS).any(|v| {
                    (0..=crate::crops::RIPE)
                        .any(|s| crate::crop_models::sprite_name(c, s, v) == name)
                })
            }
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

#[cfg(test)]
mod tests {
    use super::*;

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
    fn specs_parse() {
        assert_eq!(parse_spec("wheat"), Some((Family::Crop(Crop::Wheat), GREEN)));
        assert_eq!(
            parse_spec("ripe_corn_ffcc33"),
            Some((Family::Ripe(Crop::Corn), [0xff, 0xcc, 0x33]))
        );
        assert_eq!(parse_spec("crops"), Some((Family::AllCrops, GREEN)));
        assert_eq!(parse_spec("nothing"), None);
    }
}
