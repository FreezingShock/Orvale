//! Terrane window, as a library. A worker thread owns the world and turns chunks into vertices;
//! the window thread only uploads them and draws. The binary (`src/main.rs`) starts it with
//! `app::start_from_args`. A game built on Terrane depends on this crate and calls the same entry point
//! from its own binary.
//!
//! Controls: click to capture the mouse, WASD to fly, Space up, C down, Shift fast,
//! left click to dig, V to toggle vsync. Esc opens the pause menu (Esc again closes it).
//! F6 starts a new world with a random seed. F7 opens the seed prompt in the pause menu.
//!
//! The module map and the per-frame order are in docs/engine/APP_STRUCTURE.md.
pub mod actor;
pub mod app;
pub mod block_art;
pub mod capture;
pub mod char_prof;
pub mod chat;
pub mod cloud_cache;
pub mod crowd;
pub mod cull;
pub mod damage_num;
pub mod drop_gpu;
pub mod flame_fx;
pub mod follow;
pub mod frame_stats;
pub mod game;
pub mod glass;
pub mod godrays;
pub mod gpu_ab;
pub mod gpu_cull;
pub mod gpu_particles;
pub mod gpu_time;
pub mod ground_color;
pub mod highlight;
pub mod hud;
pub mod icon_bake;
pub mod keys;
pub mod lazy_cards;
#[cfg(test)]
mod leaf_budget;
pub mod leaf_index;
pub mod light_grid;
pub mod load_log;
pub mod look;
pub mod map;
pub mod mem_log;
pub mod memory;
pub mod menu;
pub mod mesh;
pub mod mesher;
pub mod pacing;
pub mod player;
pub mod pool;
pub mod post;
mod power;
pub mod radial_wheel;
pub mod rain_grid;
pub mod ram;
pub mod render;
mod retire;
pub mod script_input;
pub mod seed;
mod shown_index;
pub mod sign_view;
pub mod skin;
pub mod sky_half;
pub mod startup;
pub mod stream_check;
pub mod targets;
pub mod test_fault;
pub mod thread_priority;
pub mod toast;
pub mod watchdog;
pub mod water;
pub mod water_fx;
pub mod wind;
pub mod worker;

#[cfg(test)]
mod id_stability_tests {
    /// egui 0.38 hashes `Id::unique` with fixed seeds, and `Id::new` only calls it. The ids must
    /// stay the same across calls, so saved window and collapse state keeps its key.
    #[test]
    fn unique_ids_are_stable_and_match_the_old_new() {
        #[allow(deprecated)]
        let old = egui::Id::new("stability-sample");
        let a = egui::Id::unique("stability-sample");
        let b = egui::Id::unique("stability-sample");
        assert_eq!(a, b, "Id::unique must give the same id on every call");
        assert_eq!(a, old, "Id::unique must equal the old Id::new hash");
        assert_ne!(a, egui::Id::unique("stability-other"));
    }
}
