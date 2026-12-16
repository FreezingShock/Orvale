# 2026-12-16 Grower farming, part 3 (trade and check)

## Made
- Grower trade offers for wheat, barley and wheat seeds come out of its barrel; what the player sells it goes in. Empty barrel refuses ("Their barrel is empty."). Offers shifted (fertilizer is now offer 7).
- `expect barrel_min <item> <n>` script check, `TERRANE_GROWER_RIPE=1` capture aid, `docs/workflow/input-scripts/grower_harvest.input`.

## Verified
- `cargo test -p orvale_core -p orvale_game` (all pass); `cargo check -p terrane_app`.

## Not verified
- The harvest script FAILS on the Linux software renderer (0.7 s per frame): the game starts, the title is left, the village wakes with villagers in view, but the sim is too slow to reach a harvest. It needs a real-time PC run. Not seen on a GPU; the trade menu with the new rows not seen.

## Next
- PC run of grower_harvest.input; fetch bone meal with empty hands; look check of the menu rows.

## Follow-up (PC run failed, diagnosis)
- PC run of grower_harvest.input failed (barrel_min 0). Added a Grower state line to every script `log` (TERRANE_GROWER_RIPE=1). A headless run showed `barrels []` with 189 ripe crops: the barrel is the Angler's job block, so `sites::note_chunk` filed it only as a station and never as a barrel. Fixed (a barrel is noted as both) with a unit test of a built chunk; before this fix no Grower had a barrel, so none farmed.
- Second cause: villagers could not walk through farm gates. `blocks_mobs` treated the cell above a gate as solid for everyone, so the gate cell was never standable and every fenced plot was unreachable (model of the NW plot: 0 of 36 crops reachable, 36 of 36 after the fix; test `village_farm_paths.rs`). A failed path now skips that cell for 30 s.
- Verified: orvale_core tests pass; headless run showed barrels found and no_path rising before the gate fix. Not run after the gate fix (the headless renderer is too slow for a full harvest). PC run still needed.
