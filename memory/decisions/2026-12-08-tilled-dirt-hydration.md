# Tilled dirt: 15/16 height, wet within 4 blocks, buckets carry water

Status: Decided (thread "Add tilled dirt, water and buckets", 8 Dec 2026; spec in `docs/plans/farming.md`, Nate's go-ahead in the farming thread).

## Decision
- Tilled dirt is a full cell with its top shaved to 15/16 of a block, drawn by the cut-block mesher (PR #605 `mark_shaved_block`).
- Two ids, dry (`tilled_dirt`) and wet (`wet_tilled_dirt`), so the look shows the state. Both drop dirt.
- Water keeps tilled dirt wet when it is within 4 blocks horizontally, in the same layer or one below. Minecraft-style.
- The world thread re-checks tilled cells in reach whenever water or a tilled block changes near them (`rehydrate` in `terrane_app/src/worker.rs`).
- Buckets: an empty bucket (3 iron bars) scoops water, a water bucket pours it into the open cell in front. Right-click uses them. Water is not solid, so a pour may go into the player's own cell.
- Till on use needs a hoe (`orvale:hoe_<tier>`, PR 2). Until then a shovel stands in, behind one check, `orvale_core::farming::is_till_tool`.

## Why
- A shaved cell reads as tilled without a new shape or model. The mesher already supports it, so no new mesh path.
- Two ids avoid storing a wet flag per cell; the state is recomputed from neighbours on change.

## Not decided (open)
- Whether the re-check should also run when chunks load (today a wet or dry cell keeps its saved id until water near it changes).
- Cost of the re-check on a large flood: each changed water cell scans up to 162 cells, and each tilled cell in reach scans up to 162 water cells.
