# Garden drops, lucky cells, Tide Regatta

## Made
- Lucky drops (lapis, flint, redspark, diamond, sap, gem dust, leaf sapling) roll on the `salted` cell, so each break
  rolls afresh (`hud::broke_n`, `app/frame.rs`).
- Garden: a block that grows back and is no resource gives nothing (`garden_rules::gives_when_regrown`, `Msg::Barren`):
  no drop, lucky drop or XP. Generated plants (ferns, grass) now stay when punched there.
- Bought honeycomb counts toward its Collection (`trade::counts_for_collection`), so Tide Regatta can be finished.

## Verified (and how)
- `cargo test --release -p orvale_core` and `-p terrane_app`, the boundary test, clippy on the core crates, and a Linux
  build of `orvale_game` without ALSA.

## Not verified
- `docs/workflow/input-scripts/garden_drops.input` passes headless on Linux (lavapipe), 0 fails, about 5 minutes.
- The GPU check on the PC is owed. The trade that counts honeycomb was not run in the app.

## Next
- PC run of the script: 44 pass, 2 fail. Garden wheat is generated ripe; a Grower had cut the script's cell (14 blocks from
  their posts) before the run reached it. The script now uses wheat 101 blocks away; rerun on the PC is owed.
- Stage 0 crops still pay 1 Farming XP and their seeds on every break in the Garden (Nate's ladder; his call).
- Felled leaves give saplings that do not count toward Collections (New Growth counts only hand-broken ones).
