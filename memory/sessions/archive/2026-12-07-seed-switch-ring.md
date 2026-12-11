# Session: seed-switch reveal (screen-space ring, D)

## Made
- `crates/terrane_app/src/render/ring.rs`: the reveal. On a seed switch the last world-only frame stays, and the new
  world shows inside a ring growing from screen centre (1.2 s of loaded time, eased). A pure `Clock` holds the run
  while the spawn is loading (`spawn_settle`), with an 8 s limit so a stuck load cannot freeze the screen.
- Wiring: `Gpu.ring` (render/mod.rs, setup.rs), a copy of the frame each draw while no run is active and no menu
  is open (render/draw.rs), the ring pass before the glass, `ring.clock.tick` and `hold` (app/frame.rs), and
  `ring.start()` at the end of `set_seed` (app/mod.rs).
- Mockups for the four options: /mnt/project-files/seed-switch/ (not in the repo).

## Verified (and how)
- `cargo build --release -p orvale_game --locked` passes on Linux (ALSA dev package installed).
- `cargo test --release -p terrane_app --lib ring`: 7 tests pass (ring radius, clamp, run end, hold, hold limit).
- `cargo fmt --all -- --check` passes.
- Headless capture under xvfb (`TERRANE_CAPTURE` with a `seed 2026` line) runs to the end and writes PNGs.

## Not verified
- The ring is NOT seen mid-run. The capture shots land after the 1.2 s run has ended, so the pictures show only the
  finished new world. The look of the ring is unverified, on lavapipe and on GPU.
- The per-frame copy of the surface costs a full-screen copy on every frame with no menu open. Not measured.
- The old frame is frozen (no motion) while the spawn loads. Not judged on a GPU.
- Windows and Mac builds: CI only.

## Next
- A GPU check on the PC shows the ring at its real speed and whether the frame copy costs frame time.
- C (block assembly) follows, as its own PR.
