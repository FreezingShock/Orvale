# terrane_app: main.rs split into modules

Status: Decided

`crates/terrane_app/src/main.rs` (1,760 lines) is split into `app/` (state, frame, input, event loop), `render/`
(device and pipelines, draw, shadow matrix), `worker.rs` (world thread, dig), `mesh.rs` (vertex expansion),
and `player.rs` (eye position and look). `main.rs` is now the module list and `main()`.

Why: six roadmap sections and the gameplay threads all need `main.rs`. A pure move, with no behaviour change,
is the cheapest way to let them work in parallel. The map and the hook points are in `docs/engine/APP_STRUCTURE.md`.

Hook points, decided:
- Player movement and physics: `App::update_player` and `Player`.
- Controls: `app/input.rs` (`on_key`, `on_click`, `on_look`, `Input::wish`).
- Block edits: `Cmd::Dig` from `on_click`, applied on the world thread by `worker::dig`.
- Other per-frame game state: a field on `App`, stepped between `update_player` and the world drain.

Also decided: `cargo fmt --all` runs as its own commit at the start of the split PR (it was the only red part of `lint`).
