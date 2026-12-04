//! Terrane window. A worker thread owns the world and turns chunks into vertices;
//! this thread only uploads them and draws. Run: cargo run --release -p terrane_app -- <seed>
//!
//! Controls: click to capture the mouse, WASD to fly, Space up, C down, Shift fast,
//! left click to dig, V to toggle vsync. Esc opens the pause menu (Esc again closes it).
//! F6 starts a new world with a random seed. F7 opens the seed prompt in the pause menu.
//!
//! The module map and the per-frame order are in docs/engine/APP_STRUCTURE.md.
mod actor;
mod app;
mod capture;
mod chat;
mod cull;
mod frame_stats;
mod glass;
mod gpu_cull;
mod gpu_time;
mod ground_color;
mod hud;
mod keys;
mod light_grid;
mod memory;
mod menu;
mod mesh;
mod mesher;
mod pacing;
mod player;
mod pool;
mod render;
mod seed;
mod toast;
mod water;
mod worker;

fn main() {
    let seed: u64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(7);
    app::run(seed);
}
