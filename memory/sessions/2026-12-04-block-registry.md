# Block registry (stage 1 of the block plan)

## Made
- `terrane_core/src/registry.rs` (new): `BlockDef`, `Shape` (Cube, Slab, Cross), `Tool`, `Material`, `Registry`
  (`get`, `len`, `id_of`, `validate`), `valid_name`. Engine code, names no game.
- `crates/orvale/src/blocks.rs` (new): `DEFS`, 58 entries. Ids 0 to 41 are the legacy blocks; 42 to 57 are new:
  mossy_cobble, brick, whitewash, sandstone, chiselled_stone, dark_brick, dark_plank, timber_frame, birch_plank,
  stripped_trunk, packed_earth, peat, coal_ore (tier 1), iron_ore (tier 2), gold_ore (tier 3), glow_stone (light 14).
  Also `REGISTRY`, `def`, `color`, `shape`, and tests.
- `crates/orvale/src/breaking.rs`: `hardness`, `breakable` and `break_seconds` read the table. Added the tier check
  (power below the block's `power` means no break). Legacy behaviour is unchanged (tests kept).
- `terrane_app/src/mesh.rs` and `mesher.rs`: mesh colour comes from `orvale::blocks::color`, passed into `expand`.
  `mesh.rs` no longer names the game, so the boundary guard holds.
- `terrane_core/src/lib.rs`: `pub mod registry`. `orvale/src/lib.rs`: `pub mod blocks`.

## Verified (Linux, 4 cores, not the PC)
- `cargo test --release -p terrane_core`: all pass, including the boundary guard (`--test boundaries`).
- `cargo test --release -p orvale`: all pass (143 lib tests, the new blocks and tier tests included).
- `cargo test --release -p terrane_app`: 95 pass.
- World digests unchanged (seed 7 `5dc541ee561c63fc`, seed 2026 `34de49f0c5a1376a`, seed 1 `4421469debf37ec2`), as
  they must be: no generation code changed and no legacy id moved.
- Legacy colours and hardness are tested against `COLORS` and the old rules.
- `cargo fmt --all -- --check` clean. Clippy: no warnings in the new or touched files. Existing clippy warnings
  remain in `anim.rs`, `hub/mod.rs`, `placement.rs` and `sprites.rs` (not touched here).
- `cargo build --release -p terrane_app -p orvale_launcher`: builds on Linux.

## Not verified
- Not seen running. The game looks the same by design (legacy colours unchanged, no new block is placeable yet),
  but nothing was captured. No capture preset: this PR changes no look.
- Windows and macOS: CI's `app-windows` and `app-macos` are the check.
- The 16 new blocks are not placeable in the game yet (the build palette is two slots and takes `Block` values).
  Placement waits for stage 3.
- Ores: with bare hands (the only break power in the game now), coal, iron and gold ore cannot be broken in survival.
  This is intended until tools exist, but it is a play change to check.

## Next
- Stage 2 (shapes) in the mesher. Stage 3 (items, hotbar, icons, in-hand) waits for the hotbar (#118).
- Stage 4 needs an audio decision (no audio crate in the repo yet).
