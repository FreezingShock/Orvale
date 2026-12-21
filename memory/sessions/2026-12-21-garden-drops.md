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
- Nothing was seen running; the PC check is owed.

## Next
- Stage 0 crops still pay 1 Farming XP and their seeds on every break in the Garden (Nate's ladder; his call).
- Felled leaves give saplings that do not count toward Collections (New Growth counts only hand-broken ones).
