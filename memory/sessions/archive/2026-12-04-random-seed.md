# 2026-12-04: random seed for new worlds (thread `claude/random-seed`)

## Made
- `crates/terrane_app/src/seed.rs`: `launch()` / `launch_in(dir)` (last world from `saves/last_world.txt`, else an old
  `saves/seed_7` folder, else a random seed) and `remember()` / `remember_in(dir, seed)` (writes the pointer).
  Three tests on a scratch folder: the last world reopens, an old seed_7 save still opens, a fresh folder is random.
- `main.rs`: no seed typed and not capturing → `seed::launch()`. Capture mode → 7. Non-capture launches remember the seed.
- `app/mod.rs` `set_seed`: remembers the new world unless capture mode is on.
- `docs/engine/APP_STRUCTURE.md`: the `main.rs` row describes the new default.
- Decision: `memory/decisions/2026/2026-12-04-random-seed.md`.

## Verified
- `cargo test -p terrane_app seed`: 7 passed (including the 3 new ones). `cargo fmt --all --check` clean.
  `cargo build -p terrane_app` reported no warnings. `cargo test -p terrane_core --test boundaries` passes.

## Not verified
- Not run in the window: first launch with no save, F6, and the title screen on a random seed. Not seen on the PC GPU.
- Windows and macOS builds: CI only.
- Title load time is not measured here; that belongs to the title-chunk task.

## Follow-up (4 Dec)
- Nathan: random seeds only go to 10000. `seed::random()` now returns 0 to `RANDOM_MAX` (10000). The seed test checks 500 picks are in range and vary. Done in `claude/seed-range`.

## Next
- Title loads only chunks near the cairn, with the rest streamed after entry. Measure title load time before and after.
