//! Potted plants of the village (21 Dec 2026): the new flower pots (`crate::flower_pots`) set where people would put them,
//! on the ground under each front window, beside house doors, and along the plaza's garden walls. One pick function so
//! every spot draws from the same sunset-leaning palette. Pure function of the seed and a cell hash, no state.
use super::*;

fn ids() -> &'static [BlockId] {
    static IDS: std::sync::OnceLock<Vec<BlockId>> = std::sync::OnceLock::new();
    IDS.get_or_init(|| {
        [
            "potted_poppy",
            "potted_orange_poppy",
            "potted_marigold",
            "potted_lavender",
            "potted_foxglove",
            "potted_bluebell",
            "potted_aster",
            "potted_rose",
            "potted_pink_daisy",
            "potted_fern",
            "potted_clover",
            "potted_heather",
            "potted_sunflower",
            "potted_buttercup",
        ]
        .iter()
        .map(|n| {
            crate::blocks::REGISTRY
                .id_of(n)
                .unwrap_or_else(|| panic!("village pot {n}"))
        })
        .collect()
    })
}

/// A potted plant for the spot `(a, b)`: stable per seed, so a village never reshuffles its pots.
pub(super) fn pick(seed: u64, a: i32, b: i32) -> BlockId {
    let ids = ids();
    let r = rand(seed ^ salt::VILLAGE_CAIRN, a * 31 + 5, b * 17 - 9);
    ids[((r * ids.len() as f32) as usize).min(ids.len() - 1)]
}
