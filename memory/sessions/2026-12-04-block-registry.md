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

## Rebase onto main and CI fixes (same PR)
- main moved on (S3 plant rules, #201). Merged `origin/main` into this branch (merge, not rebase). The merged tree
  failed `core-tests`: `mesher.rs` named the game again through the colour lookup, and main had already taken it off
  `KNOWN_BREAKS`. Fixed by passing the colour function from `worker.rs` (which already passes `orvale::ground::PLANTS`)
  through `mesher::build` and `build_one`, to `mesh::expand`. `mesher.rs` and `mesh.rs` no longer name the game.
- Digests re-checked against origin/main (run in a worktree of main, same machine): seed 7 `da4a870b81285606`,
  seed 2026 `53335dcd9f5d22fc`, seed 1 `ef19324e933a98a1`. Identical on this branch and on main, so the block
  change does not move the world. (The S1 values in older notes are out of date after the later landmark and plant work.)

## Instant-break class
- `BlockDef.instant` (default false). `break_seconds` returns `Some(0.0)` for an instant block in Survival, so one
  hit breaks it. Adventure still breaks nothing. Rose and wheat are instant (they are the only plant blocks in the table).
- Not done here: the held-button loop that keeps breaking each instant block swept over. That belongs to the
  "Keep mining while left click is held" thread, which reads `def.instant`.
- Ground props (grass, flowers, bushes from `orvale::ground`) are not block ids, so they have no registry entry yet.
  They get entries when they become blocks (the shapes stage).

## Instabreak, renamed and extended (coordinator decision)
- `BlockDef.instabreak` (was `instant`): one hit in Survival. Roses and wheat set. New table entries 58 to 65:
  grass_tuft, tall_grass, flower_yellow, flower_blue, poppy, bush, mushroom, pebble (Cross, not solid, instabreak).
  They are inert until the shapes stage draws them and the world places them.
- Tests: `instabreak_defaults_to_off_and_can_be_set`, `plants_are_walk_through_and_instabreak`, and the survival break test.
- Verified on Linux: fmt clean, core and orvale tests pass, app and launcher build, digest unchanged (seed 7
  `da4a870b81285606`). A stale build once reported an unresolved `terrane_core::registry` import after the merge; a
  touch of `terrane_core/src/lib.rs` cleared it and the tree compiles.
- Not done: the held-button loop, saves and outline (the "Keep mining" thread).
