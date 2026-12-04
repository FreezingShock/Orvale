# 2026-12-04: Pause menu: Back to Title and Quit, both save

**Changed**
- `crates/terrane_app/src/menu/pause.rs`: "Save and quit" is two buttons side by side, "Back to Title" and "Quit". Back to Title pushes `Act::Save`, then goes to the title page through the morph. Quit pushes `Act::Quit` as before.
- `crates/terrane_app/src/menu/mod.rs`: new `Act::Save`.
- `crates/terrane_app/src/worker.rs`: new `Cmd::Save` writes every changed chunk to the saves and keeps the world running. Quit already flushed on shutdown.
- `crates/terrane_app/src/app/mod.rs`: `Act::Save` sends `Cmd::Save`.

**Verified**
- `cargo fmt --check`, `cargo build -p terrane_app`, `cargo test -p terrane_app` (94 passed), `cargo test -p terrane_core --test boundaries`.
- Capture `pause_menu+glass`: the two buttons fit at 420 points, and their labels are not clipped.

**Not verified**
- The save itself: not exercised in a run. The save path reuses the worker's existing flush.
- Title screen after Back to Title, on the PC GPU.
