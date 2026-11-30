//! Vertex budgets for fine-voxel templates (docs/engine/RENDERING_ROADMAP.md, section S2).
//! The budget is checked on each template, not on a scene: 6,000 vertices is about 1,000 exposed faces.
use terrane_core::fine::{coarse, mesh};
use terrane_core::foliage::{sprite, variants, Spot, PLANTS, SUB};

/// Vertices allowed per template mesh (6 vertices per face).
const MAX_VERTICES: usize = 6_000;

#[test]
fn every_foliage_template_is_within_the_vertex_budget() {
    // Tints change colours only, not shapes, but check two so a tint-dependent shape cannot slip through.
    for tint in [[80u8, 170, 60], [200, 120, 40]] {
        for &plant in &PLANTS {
            for variant in 0..variants(plant) {
                let voxels = sprite(Spot { plant, variant }, tint);
                let full = mesh(&voxels, SUB as u8).len();
                assert!(
                    full <= MAX_VERTICES,
                    "{plant:?} variant {variant}: full detail {full} vertices, budget {MAX_VERTICES}"
                );
                let half = mesh(&coarse(&voxels), (SUB as u8).div_ceil(2)).len();
                assert!(
                    half <= MAX_VERTICES,
                    "{plant:?} variant {variant}: half detail {half} vertices, budget {MAX_VERTICES}"
                );
            }
        }
    }
}
