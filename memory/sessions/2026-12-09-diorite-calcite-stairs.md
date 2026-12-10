# Diorite and calcite blocks, stairs for the new rocks (9 Dec 2026)

## Made
- Diorite and calcite are their own blocks, each with a bottom and top slab. Nate's answer (9 Dec): own blocks.
  They sit in a second terrain section at the end of the table, after the stairs, so no existing id moves.
- Stairs for granite, andesite, slate, diorite and calcite: five materials appended to `STAIR_BASES` (now 15) and
  their names to `STAIR_NAMES` (now 120). Stairs take their material's art (`art_for` strips `_stair_...`).
- Art: diorite as a speckle (`Grain`), calcite as veined (`Veined`).
- Terrain lab: now shows the seven terrain blocks, their slabs and a row of five south stairs.

## Verified (and how)
- `cargo fmt --all -- --check`: ok. `cargo test --release -p orvale_core`: 666 passed.
- `cargo test --release -p terrane_core`: ok. `cargo build --release -p orvale_game`: ok.
- World digests (seeds 7, 2026, 1) identical to main before this change: generation unchanged.
- Headless lab capture (`TERRANE_TERRAIN_LAB=1 ... preset:terrain_lab`): exit 0. The front shot shows the new blocks
  in the row. Close-up and stair shapes not reviewed closely.

## Not verified
- The GPU look (PC check after merge). Diorite vs calcite colours by eye only.
- Worldgen placement of diorite and calcite: that belongs to the "Place new terrain blocks in worldgen" thread.

## Next
- Worldgen thread places diorite and calcite in mountains and rocky areas.
