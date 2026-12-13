# 2026-12-12 Chest and furnace models (follow-up to #1130)

## Made
- Furnace: new patterns `Furnace` and `FurnaceTop` (arched mouth with grate on every side, iron-capped flue on top, Rust + WGSL twins). `furnace_lit` swaps in while smelting: glowing mouths, light (lamp mark), embers from the flue (`container_fx`).
- Chest: a model block with a lid rig. Lid opens while the panel shows the chest and eases shut after (`chest_model.rs`); `chest`/`chest_open` states swapped by `Cmd::SetBlock`.
- Container lab (`TERRANE_CONTAINER_LAB`, preset `container_lab`), script `chest_lid.input`, furnace script extended with day/night shots.

## Verified (how)
- orvale_core and terrane_core tests pass (incl. boundary guard, shader pattern numbers, lid unit tests).
- Headless Linux runs (lavapipe): lab captures day and night, lid close filmstrip at TERRANE_TABLE_STEP=0.03, furnace script all expects pass. Shots in /mnt/project-files/chests-furnaces/models/.

## Not verified
- Real GPU, Mac, Windows. The lid rig's shading vs the static block shading.
- Open filmstrip: the Pack covers the world; only the close was filmed.
- Chest orientation: one only (clasp faces south).

## Next
- Chest facing from the placer's view (needs states), open/close sounds, a lid-up filmstrip from the lab.
