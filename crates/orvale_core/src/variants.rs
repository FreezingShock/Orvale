//! One name per block family (Nate, 13 Dec 2026). A stair has eight blocks (four facings, bottom and top), a lantern
//! hangs or leans on a wall, a log lies along an axis, a chest turns and opens, a furnace burns: each is one thing to
//! the player, so none of them shows its facing or state in a name. `family_key` turns any block's key into the key of
//! its family, and every place that shows a block's name (the item list, tooltips, the look-at plate, pickups) reads
//! the name of that key. The keys themselves (saves, `/give`, recipes) do not change.
use crate::blocks;

/// The key of the block's family: `thatch_stair_north_top` is `thatch_stair`, `chest_open_w` is `chest`, `birch_x`
/// is `birch`. A key that is no variant of anything comes back as it was.
pub fn family_key(key: &str) -> String {
    for facing in ["_south", "_north", "_east", "_west"] {
        // A stair: `<name>_stair_<facing>` with an optional `_top`.
        let k = key.strip_suffix("_top").unwrap_or(key);
        if let Some(head) = k.strip_suffix(facing) {
            if head.ends_with("_stair") {
                return head.to_string();
            }
        }
    }
    // A door or bed in another shape (swung, mirrored, turned): `oak_door_5` is `oak_door`.
    if let Some((head, n)) = key.rsplit_once('_') {
        if (head.ends_with("_door") || head.ends_with("_bed"))
            && matches!(n, "1" | "2" | "3" | "4" | "5" | "6" | "7")
        {
            return head.to_string();
        }
        // A sign's or banner's other seven states.
        if (head.ends_with("_sign") || head.ends_with("_banner"))
            && matches!(n, "1" | "2" | "3" | "4" | "5" | "6" | "7")
        {
            return head.to_string();
        }
        // A fence gate's other five states.
        if head.ends_with("_fence_gate") && n.parse::<u8>().is_ok_and(|n| (1..6).contains(&n)) {
            return head.to_string();
        }
        // A trapdoor's other fifteen states.
        if head.ends_with("_trapdoor") && n.parse::<u8>().is_ok_and(|n| (1..16).contains(&n)) {
            return head.to_string();
        }
    }
    // A slab's upper half.
    if let Some(head) = key.strip_suffix("_slab_top") {
        return format!("{head}_slab");
    }
    // A lantern hanging or on a wall.
    if key == "lantern_hanging" || key.starts_with("lantern_wall_") {
        return "lantern".to_string();
    }
    // A torch on a wall.
    if key.starts_with("torch_wall_") {
        return "torch".to_string();
    }
    // The chest turned or open, the anvil's other way, a furnace turned or burning.
    if key.starts_with("chest_") {
        return "chest".to_string();
    }
    if key.starts_with("furnace_") {
        return "furnace".to_string();
    }
    // A cooking station turned to face another way.
    if let Some(base) = crate::villagers::stations::base_of(key) {
        return base.to_string();
    }
    if let Some(base) = crate::cooking::base_of(key) {
        return base.to_string();
    }
    // A barrel turned or open, a ladder on another wall.
    if key.starts_with("barrel_") {
        return "barrel".to_string();
    }
    // A cell of two to four candles, lit or not: its wax's single candle.
    if let Some(base) = crate::candles::base_name(key) {
        return base.to_string();
    }
    // A carrot cake with a slice gone: the whole cake.
    if let Some(base) = crate::cake::base_name(key) {
        return base.to_string();
    }
    // A potted plant: the empty pot.
    if let Some(base) = crate::flower_pots::base_name(key) {
        return base.to_string();
    }
    // A pressed pressure plate: its plate.
    if let Some(base) = crate::plates::base_name(key) {
        return base.to_string();
    }
    if key.starts_with("chain_") {
        return "chain".to_string();
    }
    if key.starts_with("ladder_wall_") {
        return "ladder".to_string();
    }
    // A carpet two to four layers thick.
    if let Some(head) = ["_2", "_3", "_4"].iter().find_map(|n| key.strip_suffix(n)) {
        if crate::carpets::KINDS.iter().any(|k| k[0] == head) {
            return head.to_string();
        }
    }
    // A snow layer two to seven eighths deep.
    if key.starts_with("snow_layer_") {
        return "snow_layer".to_string();
    }
    match key {
        "anvil_z" => return "anvil".to_string(),
        "irrigation_channel_wet"
        | "irrigation_channel_z"
        | "irrigation_channel_z_wet"
        | "irrigation_fall_xp"
        | "irrigation_fall_xn"
        | "irrigation_fall_zp"
        | "irrigation_fall_zn"
        | "irrigation_fall_xp_top"
        | "irrigation_fall_xn_top"
        | "irrigation_fall_zp_top"
        | "irrigation_fall_zn_top"
        | "irrigation_channel_fed_xp"
        | "irrigation_channel_fed_xn"
        | "irrigation_channel_fed_zp"
        | "irrigation_channel_fed_zn" => return "irrigation_channel".to_string(),
        "furnace_lit" => return "furnace".to_string(),
        "wet_tilled_dirt" | "damp_tilled_dirt" => return "tilled_dirt".to_string(),
        n if n.ends_with("_sapling_grown") => return n.trim_end_matches("_grown").to_string(),
        "cherry_bush_young" | "cherry_bush_fruit" | "cherry_bush_ripe" => {
            return "cherry_bush".to_string()
        }
        _ => {}
    }
    // A log lying along x or z: its upright log, when there is one.
    for axis in ["_x", "_z"] {
        if let Some(head) = key.strip_suffix(axis) {
            if blocks::REGISTRY.id_of(head).is_some() {
                return head.to_string();
            }
        }
    }
    // Every shade and spare block of a tree's leaves is that tree's one leaf item (`leaf_types`).
    if let Some(item) = crate::leaf_types::item_of(key) {
        return item.to_string();
    }
    key.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variants_read_as_their_family() {
        for (key, family) in [
            ("thatch_stair_north", "thatch_stair"),
            ("thatch_stair_west_top", "thatch_stair"),
            ("dark_stone_stair_south", "dark_stone_stair"),
            ("stone_slab_top", "stone_slab"),
            ("stone_slab", "stone_slab"),
            ("lantern_wall_n", "lantern"),
            ("lantern_hanging", "lantern"),
            ("torch_wall_e", "torch"),
            ("chest_open_e", "chest"),
            ("chest", "chest"),
            ("anvil_z", "anvil"),
            ("furnace_lit", "furnace"),
            ("trunk_z", "trunk"),
            ("birch_x", "birch"),
            ("stone", "stone"),
        ] {
            assert_eq!(family_key(key), family, "{key}");
        }
    }

    /// What the player reads: the item list, tooltips and the look-at plate show the family's name.
    #[test]
    fn names_shown_have_no_facing_or_state() {
        use crate::gameplay::recipe::kind_name;
        assert_eq!(kind_name("thatch_stair_south"), "Thatch Stair");
        assert_eq!(kind_name("chest_open_w"), "Chest");
        assert_eq!(
            crate::block_info::display_name("thatch_stair_north"),
            "Thatch Stair"
        );
        assert_eq!(crate::block_info::display_name("lantern_wall_e"), "Lantern");
        for l in crate::gameplay::creative::items() {
            let n = l.name.to_lowercase();
            assert!(
                !(n.ends_with(" south")
                    || n.ends_with(" north")
                    || n.ends_with(" east")
                    || n.ends_with(" west")),
                "{} shows a facing",
                l.name
            );
        }
    }

    /// No block of a family shows more than one name: every block's family key is itself a block (or a key the name
    /// code reads as one family).
    #[test]
    fn a_family_key_is_a_block_or_a_stair() {
        for d in blocks::DEFS.iter() {
            let f = family_key(d.name);
            let known = blocks::REGISTRY.id_of(&f).is_some()
                || blocks::REGISTRY.id_of(&format!("{f}_south")).is_some();
            assert!(known, "{} -> {f} is no block", d.name);
        }
    }

    /// Every block that is not itself an item resolves, by name, to a block that is. Lists the offenders.
    #[test]
    fn every_variant_names_an_item() {
        let mut bad = vec![];
        for (i, d) in blocks::DEFS.iter().enumerate().skip(1) {
            if crate::ids::is_retired(d.name) {
                continue;
            }
            let id = i as terrane_core::block::BlockId;
            // Cherry bushes have no item of their own: cherries plant them.
            if crate::gameplay::creative::is_item_state(id) || crate::cherry_bush::is_bush(id) {
                continue;
            }
            let f = family_key(d.name);
            let ok = blocks::REGISTRY
                .id_of(&f)
                .or_else(|| blocks::REGISTRY.id_of(&format!("{f}_south")))
                .is_some_and(|fid| fid != id && crate::gameplay::creative::is_item_state(fid));
            if !ok {
                bad.push(format!("{} -> {f}", d.name));
            }
        }
        assert!(
            bad.is_empty(),
            "{} variants: {:?}",
            bad.len(),
            &bad[..bad.len().min(60)]
        );
    }
}
