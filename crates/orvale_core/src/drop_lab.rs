//! The drop lab: a flat stone plate with a low back wall, high above the world, for the `hud_drops*` captures. The
//! drops are judged on a plate that is the same on every seed and every machine, not on whatever terrain (or tree
//! crown) the spawn spot happens to have. The game builds it when a `hud_drops` capture is asked for.

use crate::blocks;
use terrane_core::block::BlockId;

/// The middle of the plate's top surface, minus one block of height: the plate is the layer at this y.
pub const LAB_BASE: [i32; 3] = [-1100, 180, 1024];

/// Whether this process was started to capture a `hud_drops*` or `hud_pickup*` preset, or asked for the plate with
/// `TERRANE_DROP_LAB=1` (the scripts that throw items stand on it).
pub fn wanted() -> bool {
    std::env::var("TERRANE_CAPTURE")
        .is_ok_and(|v| v.contains("hud_drops") || v.contains("hud_pickup"))
        || std::env::var("TERRANE_DROP_LAB").is_ok_and(|v| v == "1")
}

/// Where the eye stands for the drop captures, looking along +z over the plate: the middle of the near edge.
pub fn eye(eye_height: f32) -> [f32; 3] {
    let [bx, by, bz] = LAB_BASE;
    [
        bx as f32 + 0.5,
        by as f32 + 1.0 + eye_height,
        bz as f32 + 0.5,
    ]
}

pub fn lab_cells() -> Vec<([i32; 3], BlockId)> {
    let [bx, by, bz] = LAB_BASE;
    let stone = blocks::REGISTRY.id_of("stone").expect("stone");
    let brick = blocks::REGISTRY.id_of("brick").unwrap_or(stone);
    let mut out = Vec::new();
    for x in -14..=14 {
        for z in -6..=16 {
            out.push(([bx + x, by, bz + z], stone));
        }
    }
    // A low wall behind the drops, so the outlines are seen against stone as well as sky.
    for x in -14..=14 {
        for y in 1..=3 {
            out.push(([bx + x, by + y, bz + 16], brick));
        }
    }
    out
}
