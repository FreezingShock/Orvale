# Villager models and job blocks (15 Dec 2026)

## Made
- `orvale_core::villagers`: 16 trades (`jobs.rs`), villager rigs for every trade and 8 faces (`look.rs`), seven new
  job-block models in four facings (`stations.rs`): Compost Bin, Whetwheel, Lectern, Loom, Fletching Bench, Stone Saw,
  Map Table. Blocks appended last, recipes, creative order, placement facing (worker.rs), recipe categories.
- Offline renderer bin `villagerlook`. Doc `docs/game/VILLAGERS.md`.

## Verified (and how)
- `cargo test -p orvale_core` all pass; `cargo check -p terrane_app` clean.
- Mockups rendered offline (/mnt/project-files/villagers/mockup-v1/); Nate approved the look.

## Not verified
- Not seen in game or on a GPU: block placement, icons, collision bounds of the new blocks.

## Next
- Villager kind in the crowd with procedural animations, then AI (paths, flee, night indoors, beds, claims), jobs,
  proximity talk and voice lines.
