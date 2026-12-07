# Session: flowing water (7 Dec 2026)

## Made
- Engine: flowing-water ids 72 to 79 (`block.rs`), `fluid.rs` settle rules with a tick budget, `is_water` used by the
  mesher, player, ray and world depth check. Player gets `submerged`.
- Game table: eight `flowing_water_<n>` entries (`orvale_core/src/blocks.rs`). Recipe title-case test skips them.
- App: worker ticks the fluid each pass and remeshes changed chunks; break and place touch the fluid; water quads of
  flow cells top out at their level (`water.rs`); camera underwater flag comes from `submerged` (`app/frame.rs`).
- Tests: `terrane_core/tests/fluid.rs` (5), `player.rs` submersion test, `orvale_core` flow-id test.

## Verified (and how)
- `cargo test --release -p terrane_core`: 211 pass, 0 warnings (Linux).
- `cargo test --release -p orvale_core`: pass.
- `cargo test --release -p terrane_app --no-default-features`: pass (2 warnings are pre-existing: frame.rs `show_window`,
  pool.rs `footprint`).
- `cargo fmt --all -- --check`: clean.
- `cargo check -p orvale_game -p orvale_launcher --locked --no-default-features`: passes. Without the flag it fails in
  alsa-sys on this box (no ALSA headers), which is an environment limit, not this change.

## Not verified
- No GPU, no window, no screenshot. The per-cell surface height and the flowing look are unseen. The water shader
  (`water.wgsl`) is unchanged, so flow quads get the same wave and colour as the sea.
- No bench. The mesher now calls `is_water` per cell and the chunk scan for seabed depth uses `any`. Expected cost is
  small but it is not measured. Bench before and after is the next step.
- Not tested: placing a block into a flow cell in play, LOD rings above 0 (a coarse water cell uses its block id's
  level), and rivers at different heights (worldgen still makes sea-level channels only).
- Seabed depth colour for flow cells uses the seabed under the sea, so flows above sea level read as deep water colour.

## Next
- Bench load (`bench`, `parbench`) before and after on the same seed, and write the core count down.
- PC run: break a bank next to a river, place a block into a flow, check the step-down surface, the submerged view
  when the eye enters a flow, and the PC GPU check.
- Worldgen can now place flow cells at river heights (the overhaul thread owns those files: coordinate).
