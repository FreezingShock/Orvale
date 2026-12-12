# Chest and furnace menus (12 Dec 2026)

## Made
- Right-click on a chest or furnace opens the Pack on the shared well (`Face::Station`), same morph as the anvil. Drawing: `crates/orvale_game/src/menu/container.rs`. Chest = 27 slots; furnace = input, fuel, output, a fire bar and an arrow bar.
- Opening: `Hud::use_block(id, cell)` (now takes the aimed cell). A container is made empty on first open. Contents live in `Hud::containers` (map by position), the open one in `Hud::container_at`.
- Putting in: shift-click a material in the bag (`hud::shift_click`) goes through `Container::shift_from_bag`, so a furnace sorts ore and fuel itself. Taking out: click a container slot (`shift_to_bag`). Gear stays in the bag (rules unchanged).
- Furnaces tick on game time, all of them, open or not (`furnace::tick_all`, 20 ticks a second, one frame caps at 0.25 s). A broken chest or furnace spills its contents as drops.
- Saved to `saves/seed_<n>/containers.dat` with the player autosave and on quit (`save_containers`, dirty-checked). Reloaded in `load_player`, cleared on a seed switch. Headless runs never write.
- Core: `Kind::of_block`, `Container::take_all`, `tick_all`. Tests added in `orvale_core::containers`.
- Scripts: `docs/workflow/input-scripts/containers_chest.input`, `containers_furnace.input` (delete `saves/` first).

## Verified (and how)
- `cargo test --release -p orvale_core` and `-p terrane_core` pass (boundary guard included).
- Both scripts pass on Linux (Xvfb, lavapipe): chest puts 30 cobble in and takes it back; furnace smelts one iron bar to an ingot and the click on the output puts it in the bag. Screenshots in project files `chests-furnaces/`.

## Not verified
- Not seen on a real GPU, Windows or Mac.
- A save and reload of `containers.dat` in a real run (headless never writes); only the core encode/decode tests cover it.
- A broken chest spilling drops, and a furnace running while the player is far away (all furnaces tick, even in unloaded chunks).
- Found: a scripted run that opens one block menu after another loses its pointer after the second open, so the chest and furnace have separate scripts.

## Next
- Click-to-carry (hand) between container and bag, a "take all" button, and sound events for open and smelt (sound thread owns `sound/`).
- Furnace and chest as model blocks (a lid, a lit front) through the model-block system.
