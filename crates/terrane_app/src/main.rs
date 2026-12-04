//! Terrane window binary. The window lives in the library (`lib.rs`); this file only starts it.
//! Run: cargo run --release -p terrane_app -- <seed>
fn main() {
    terrane_app::app::start_from_args();
}
