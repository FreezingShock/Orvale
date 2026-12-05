# Session: crafting preview needs the real counts (4 Dec 2026)

## Made
- The 2x2 grid holds a kind and a count per cell (`(key, count)`). A click puts the selected material in as one,
  or adds one more of the same kind, up to 64. A drop from the bag puts one.
- `from_grid` matches on the grid's totals per kind: they must equal the recipe's counts exactly. The bag must
  still hold each count. Oak Axe needs 8 logs and 2 sap; 3 logs and 1 sap now makes nothing.
- The save line is `grid <cell> <key> <count>`. A line without a count reads as 1, so older saves load.
- The capture preset `hud_craft` shows the axe's real counts (8 logs, 2 sap).

## Verified
- `cargo test --release -p orvale` (257 pass, including the rewritten grid tests and a new legacy-line read test)
  and `-p terrane_app` pass. `cargo fmt --check` is clean. `orvale_game` builds.
- Headless capture (lavapipe, seed 7) of `hud_craft` and `hud_pack`: the grid shows 8 and 2, and the output is
  the axe's icon.

## Not verified
- Not on a GPU or the PC. The clicking is not played; only the capture state was checked.
- The axe icon renders as a green tree sprite in the Pack and hotbar on this build, both with and without this change.
  It was an axe in the first playtest on 7022992. Not caused by this change; still open.

## Next
- Dropped-item outlines follow the voxel shape (next PR).
- After #254 merges: Storage/Pack counts and the Pack name tag.
