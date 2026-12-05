//! Terrane window binary. The window lives in the library (`lib.rs`); this file starts it with the built-in game.
//! Run: cargo run --release -p terrane_app -- <seed>
//!
//! The game records any panic in `last_error.txt` (see `orvale_core::start_error`), so the launcher can show why it stopped.
fn main() {
    orvale_core::start_error::install_panic_hook();
    terrane_app::app::start_from_args(Box::new(orvale_game::menu::Builtin::new()));
    // A normal quit reaches here. Only a crash that ended the game leaves its reason on disk.
    orvale_core::start_error::clear();
}
