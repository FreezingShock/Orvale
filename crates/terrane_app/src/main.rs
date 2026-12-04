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
mod audio;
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
    let typed: Option<u64> = std::env::args().nth(1).and_then(|s| s.parse().ok());
    // Capture mode keeps seed 7, the seed its presets were drawn on, and must not overwrite the player's last world.
    let capturing = std::env::var_os("TERRANE_CAPTURE").is_some();
    let seed = match typed {
        Some(seed) => seed,
        None if capturing => 7,
        None => seed::launch(),
    };
    if !capturing {
        seed::remember(seed);
    }
    app::run(seed);
}
