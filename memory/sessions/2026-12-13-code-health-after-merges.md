# Code health after the 13 Dec merges

## Made
- Clippy autofix on 31 files in orvale_core, orvale_game, orvale_launcher, terrane_app and terrane_core: `is_multiple_of`, `contains`, `div_ceil`, `from_ref`, a few needless clones and borrows. Same behaviour.
- `std::f32::consts::SQRT_2` for the third pickup chime (was 1.4142, 0.00001 apart, inaudible). This one was a deny-level clippy error.
- Removed dead code: `ngon` (talisman_forge) and `BONE_SHADE` (item_look, the creatures one is separate and used).
- Left alone on purpose: files in the chunk/LOD (`terrain.rs`, `lod.rs`, `pool.rs`, meshers), bestiary/enemy (`hostile.rs`, creatures), banners and other open-PR lanes. Clippy also wanted to move items in `pool.rs`, `capture.rs`, `item_forge.rs`, `biome_names.rs`, `profile_page.rs`, `attack.rs` and `chat_keys.rs` (items after test module); those were reverted as churn.

## Verified (and how)
- `cargo test --release -p terrane_core` (357 pass, includes boundary guard), `-p orvale_core` (1011 pass), `-p terrane_app -p orvale_game --no-default-features` (all pass), `tools/check_drift.sh --strict` (no new problems). Linux, no ALSA.
- Test runtime is small: terrane_core 1.8 s, orvale_core 4.8 s, terrane_app 20.5 s (all test time, excluding compile).

## Not verified
- Windows and Mac builds (CI checks). World digests (seeds 7, 2026, 1) not re-run; only `art_paint.rs` in terrane_core changed, via `is_multiple_of` on identical values.
- `is_multiple_of` on integers needs Rust 1.90 or newer. CI uses stable; a local toolchain older than that would not build.

## Next
- About 30 clippy warnings remain (identical `if` blocks in doors/humanoid/crowd, `type_complexity` in village.rs, `items_after_test_module` in the files above). Do them when those lanes are idle.
- Clippy has 7 deny-level `approx_constant` errors in terrane_app tests/lib (`3.14`, `6.28`, `6.283`). Changing them shifts a capture preset and wind/water phase slightly, so they need a visual check. Clippy is not in CI, so nothing breaks today.
