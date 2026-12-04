//! Terrane window binary. The window lives in the library (`lib.rs`); this file starts it with the built-in game.
//! Run: cargo run --release -p terrane_app -- <seed>
fn main() {
    terrane_app::app::start_from_args(Box::new(terrane_app::game::Builtin::new()));
}
