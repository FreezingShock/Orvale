# Farming PR 1: tilled dirt, water, buckets (8 Dec 2026)

## Made
- `orvale_core/src/farming.rs`: tilled block ids (dry, wet), tillable grounds, hydration (radius 4, layer or one below), the one till-tool check.
- Tilled dirt blocks appended last in `blocks.rs` (`FARM_DEFS`), marked as 15/16 cut blocks in `models::register`.
- Bucket and water bucket materials, icons (`item_forge::bucket`), a bucket recipe, rarity rows; loot drops dirt from tilled.
- `terrane_app` worker: `Cmd::Use` (till, scoop, pour) and `Msg::Used`; `rehydrate` after every water or tilled change.
- Right-click uses a held bucket or shovel (`held_use`, `swap_bucket_in` in `app/frame.rs`, which is on the known-breaks list, so the game name stays out of `input.rs`). A scoop is refused with a full bag, so no water is lost.
- Branched from main with PR #605 (`claude/farming-shaved-top`) merged in.

## Verified (and how)
- Headless game under xvfb (release `terrane_app` built with `default-features = false` on terrane_app, which needs no ALSA; Mesa Vulkan for wgpu). `docs/workflow/input-scripts/farming_till.input` PASS: `expect aimed tilled_dirt` after a right-click with a shovel on pine grass. Captures in /mnt/project-files/farming/ (farming_till_0_grass.png, farming_till_1_tilled.png, till_tilled_patch.png).
- `cargo check --no-default-features -p orvale_core -p terrane_app`: passes (warnings are pre-existing).
- `cargo test --no-default-features -p orvale_core`: 565 passed, 0 failed, 1 ignored.
- `cargo test -p terrane_core`: all pass, including the boundary guard.
- `cargo fmt --all` applied.

## Not verified
- Pour was refused at every aim before the fix. Cause, confirmed with a log: the cell in front of the tilled dirt was the player's own cell, so `overlaps_player` refused it. Water is not solid, so it is now allowed into the body (`place_block` in `worker.rs`). `farming_pour.input` PASS (bucket swap counts checked). Capture: /mnt/project-files/farming/farming_pour_1_water.png.
- Hydration and the wet look were not seen in-game. The pour lands above the tilled cell (layer +1), which the rule does not count, so a wet check needs water in the tilled layer, which needs a dug hole. Only the rule is unit-tested (`farming.rs`).
- The emptied bucket goes to the first free bag slot, not the slot it came from.
- Scooping was not tried in-game.
- Saves persist between runs under the config folder, so an earlier till can already be there.
- No GPU check. The cut-block shape and the wet and dry colours need a PC run.
- Not benched: the re-check is per change, not measured on a flood.

## Follow-up (same day, after #621 merged)
- Tilling now takes any hoe (`Tool::Hoe`, #609): `farming::is_till_tool(stack)`. The shovel stand-in is gone.
- Wet tests added in `worker.rs` (`hydration_tests`), both pass. Pour fix and scripts are on main via #621.
- `farming_till.input` and `farming_pour.input` pass in a fresh world with `give iron_hoe 1`.

## Next
- PR 2: hoes for all tiers (item_forge style C). Replace `is_till_tool` with the hoe check and drop the shovel stand-in.
- PR 3: seeds on tilled dirt, wheat as the final crop stage, fertilizer, harvest.
