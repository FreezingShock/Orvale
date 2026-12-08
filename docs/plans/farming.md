# Farming spec: tilling, water, hoes, seeds, fertilizer, wheat

Status: Decided by Nate (8 Dec 2026, thread "Add farming with tilling, seeds and hoes"). Built in three PRs.

## Decisions
- Tilled dirt is 15/16 of a block tall (the top pixel row is removed), so it reads as tilled without a new shape.
- Hydration: tilled dirt stays wet when water is within 4 blocks horizontally, in the same layer or one below (Minecraft-style).
- Wheat is the final stage of a planted seed, not a standalone plant. The `wheat` block id stays; a planted crop is a
  growth stage on tilled dirt. Existing standalone wheat (worldgen and village fields) becomes a fully grown crop so saves still load.
- Crop stages 0 to 7. Growth is deterministic from position and the world tick, never load order.
- Fertilizer advances growth by 1 to 3 random stages, with particles.
- Harvest drops wheat plus seeds.
- Final wheat gets random height variation, deterministic per position, and sits into the tilled surface.

## PR 1: tilling, water, bucket and water bucket
- Engine: a `Tilled` block (15/16 height, mesher draws a custom height), hydration check from water within 4.
- Items: bucket and water bucket. Use on water fills the bucket; use on a block places water.
- Tilling: a hoe is needed (PR 2). PR 1 tills with a shovel as a stand-in, noted in the PR.

## PR 2: hoes for every tier
- Item forge style C (orvale_core/src/item_forge.rs), one hoe per tier, symmetrical, facing the correct way in hand and icons.
- Ids are `orvale:<tier>_hoe`, matching the pickaxes, with the tool class `Tool::Hoe` (PR #609).
- Matches the other tier tools' silhouettes and glows.

## PR 3: seeds, wheat stages, fertilizer, harvest
- Seeds plant on tilled dirt only. Crops grow through stages. Fertilizer and harvest as above.
- Farming skill XP hooked in where it exists.

## Verification
- Each PR: core tests, captures under /mnt/project-files/farming/, a TERRANE_INPUT script for till, plant, fertilize and harvest.
- Worldgen touched means a chunk-load bench before and after.
- Headless Linux captures miss GPU-only bugs. Mark GPU checks as pending until the PC run.

## Follow-up (8 Dec, after #633): wetness, drying, trampling

- Wetness spreads from water tile by tile. When water changes, each tilled cell in reach that would change state gets a
  job due after `60 ms x (blocks from the change + 1)` plus up to 110 ms of random jitter per cell. A job already waiting
  keeps its time. Jobs are applied by the worker's loop, which wakes every 4 ms while any are waiting.
- Dry tilled dirt with no crop above it turns back to dirt. Each one-second check gives `DRY_REVERT_CHANCE` = 1/60, so
  a dry cell lasts about a minute on average. A cell with a crop in it never reverts this way.
- Trampling: a footstep on tilled dirt has a 3% chance (walking) to 6% (sprinting); a landing has 35% scaled by the force
  of the landing. A trampled cell goes back to dirt and a crop above it is uprooted (no drop). Each step is its own roll.
