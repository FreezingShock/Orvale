//! Terrane window binary. The window lives in the library (`lib.rs`); this file starts it with the built-in game.
//! Run: cargo run --release -p terrane_app -- <seed>
//!
//! The game records any panic in `last_error.txt` (see `orvale_core::start_error`), so the launcher can show why it stopped.
//! Windows: a GUI-subsystem exe, so a capture run does not get a console window that takes focus. The game then
//! prints nothing to a terminal; capture output is in `captures/` and the panic log is in `last_error.txt`.
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
fn main() {
    // Heap profile for one run (`--features heap-profile`): the report is written when `main` returns.
    #[cfg(feature = "heap-profile")]
    // Untrimmed backtraces: dhat's trimming dropped every frame on Windows (18 Dec run: all sites had no frames).
    let _heap_profile = dhat::Profiler::builder().trim_backtraces(None).build();
    // `--export-sky <folder>` writes the sky as pictures and quits: no window, no world, no saves.
    if let Some(code) = orvale_game::sky_export::from_args() {
        std::process::exit(code);
    }
    // An installed copy plays from the player's own folder (saves, cache, captures). A checkout build stays where it is.
    orvale_core::install::enter_user_folder();
    orvale_core::taskbar::set_app_id();
    orvale_core::start_error::install_panic_hook();
    // Hang watchdog: a main thread stuck for 5 s leaves a line in hang_log.txt (Windows kills it silently).
    if let Some(dir) = orvale_core::settings::config_dir() {
        terrane_app::watchdog::start(dir.join("hang_log.txt"));
    }
    terrane_app::app::start_from_args(Box::new(orvale_game::menu::Builtin::new()));
    // A normal quit reaches here. Only a crash that ended the game leaves its reason on disk.
    orvale_core::start_error::clear();
    let code = terrane_app::app::exit_code();
    #[cfg(feature = "heap-profile")]
    drop(_heap_profile); // writes dhat-heap.json before the exit below skips destructors
                         // Exit now: a scripted run must end even if a stray thread is still alive.
    std::process::exit(code);
}
