//! The game's ground plants, handed to the engine's mesher through `terrane_core::content::PlantContent`. The rules
//! themselves are in `placement`; this module only holds the sprite index they share and the entry point.
use crate::placement::{self, SpriteIndex};
use std::sync::OnceLock;
use terrane_core::{content::PlantContent, fine::Prop, plan::WorldPlan, terrain::Column, ChunkPos};

/// The sprite ids, built once and shared by every mesher thread.
fn sprites() -> &'static SpriteIndex {
    static INDEX: OnceLock<SpriteIndex> = OnceLock::new();
    INDEX.get_or_init(SpriteIndex::new)
}

/// The game's plant rules, for the engine's mesher. A unit value: the rules hold no state.
pub struct GroundPlants;

/// The one value of `GroundPlants`, borrowed by the app's mesher.
pub static PLANTS: GroundPlants = GroundPlants;

impl PlantContent for GroundPlants {
    fn candidates(
        &self,
        plan: &WorldPlan,
        p: ChunkPos,
        cols: &[Column],
        y0: i32,
        y1: i32,
    ) -> Vec<Prop> {
        placement::chunk_props(plan.seed, plan, p.x, p.z, cols, y0, y1, sprites())
    }
}
