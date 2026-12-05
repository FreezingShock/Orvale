# Hotbar, Pack and item drops

## Made
- `crates/orvale/src/gameplay/`: `inventory.rs` gains `take_one`, `add_stack` and `Hotbar::step` and `binding`;
  `rarity.rs` (rarity and its name and colour); `loot.rs` (what a broken block gives: a trunk gives a log, one leaf
  cell in four gives a sapling).
- `crates/orvale/src/theme.rs`: the five `RARITY_*` colours.
- `crates/terrane_app/src/hud/`: `mod.rs` (state, drops, pickup, `show`, the hotbar, `demo` and `spawn_demo`),
  `pack.rs` (the Pack: gear row of four above a 3 by 9 bag, hotbar row, crafting button), `craft.rs` (the crafting window: search bar, recipes, craft), `preview.rs` (head-follow pose),
  `model.rs` (drop voxel models), with unit tests.
- Wiring, small edits to shared files: `worker.rs` (`break_block` returns the block and cell; `Msg::Broke`);
  `app/mod.rs` (fields, init, wheel event); `app/frame.rs` (drain, pickup, HUD pass, `hud_draw`, `floor_of`, capture
  demo); `app/input.rs` (E, Q, 1 to 9, Esc in the Pack, scroll, click guards); `app/character.rs` (one line,
  `hud_draw`, before the actor upload); `menu/mod.rs` (`look` made `pub(crate)`); `main.rs` (`mod hud`).
- Capture presets `hud_hotbar`, `hud_pack`, `hud_drops` in `capture.rs`.
- Decision: `memory/decisions/2026/2026-12-03-hud-pack-drops.md`.

## Bugs found while capturing, and fixed
- Drops and the Pack preview were set down at the player's feet height. Where the terrain is a block higher, they sat
  inside the block and did not draw. Found by probing: a cube at the drop's spot was hidden, and one a block higher
  showed. Fix: `app::frame::floor_of` sets the height to the top of the solid block under the spot, using the collision.
- Sample drops were spawned at the start of a capture pose, before the chunks under them had arrived, so the ground
  was not known yet. Fix: `Hud::demo_drops` holds them, and `App::frame` spawns them once the capture has synced.
- The Pack preview stood 2.2 blocks from the camera, so the frame cropped it. Moved to 5 blocks ahead and 2.6 right.

## Verified (this machine, Xvfb with software Vulkan, release build)
- `cargo fmt --all`: clean. `cargo test -p orvale`: 94 passed. `cargo test -p terrane_app`: 57 passed, including the
  HUD tests (trunk drops a log, stone drops nothing, pickup range and delay, a full bag keeps the drop, dropping takes
  one unit, the preview eases). `cargo test -p terrane_core`: 62 passed.
- `cargo clippy -p terrane_app -p orvale --all-targets`: no warnings in the files this change adds. Warnings that remain
  were already on main (`sprites.rs`, the theme asserts, `actor.rs`, `terrane_ui`).
- Captures viewed: `hud_hotbar` (hotbar with demo items and the selected key raised), `hud_pack` (Pack with bag, gear
  column, hotbar row and craft list; the dwarf preview stands to the right of the panel, facing the camera, standing on
  the ground), `hud_drops` (three drops hovering with ground shadows and their sparkle rings).
- `dwarf_lineup` capture: the actor pass draws figures in this environment, so the earlier "nothing draws" was the
  placement bug above, not the renderer.
- `spawn` capture: the village looks the same. Two runs of `spawn` produced identical bytes, but the PNG is 3 bytes
  smaller than the one from an earlier build of this branch, and I did not check where that came from. Pixel-identical
  is not proven.

## Not verified
- Not played. Keys 1 to 9, the wheel, E, Q and pickup were checked by unit tests and by reading the code, not by
  pressing keys. Nothing was sent to Nate's PC.
- The head-follow: captures run with no pointer, so the head sits at rest. The turn direction for a pointer on each
  side is by reading the code and is not seen.
- Drop size and glow are seen in the capture only. Whether the sparkles read well in play is not checked.
- A thin outline at the bottom centre of the HUD captures is the quick switcher's idle bar (`app/switcher.rs`). It is
  not from this change and was not changed.
- Windows and Mac builds: CI decides.
- Items are not saved; the bag resets on restart.

## Decisions taken without asking
- Gear row shows four slots (three armour, the first accessory). Nate asked for "only 4", which may have meant the
  whole gear stack, so confirm.
- Craft list: first built on the right of the Pack. Nate's pin on the capture (21:52 UTC) moved it to a crafting window
  opened by a button, with a search bar, and centred the Pack; the bag is 3 by 9 and the gear row sits above it.
- Stone and other blocks drop nothing, because the data has no materials for them yet.

## Next
- Play-test the movement of the head follow and the drop glow on Nate's PC, using `hud_*` capture presets.
- Stone and other blocks need materials before they drop anything.
- The second accessory slot, a tool row, and the Stats tab are not built.
- The preview is a world-space figure. It can be hidden by buildings and moves with the camera; a screen-space render
  would need an offscreen target, which is a larger change.

## Merged with main and integrated (4 Dec)
- Merged origin/main into the branch (merge commit 8dab058). Conflicts were in character.rs, frame.rs, input.rs,
  app/mod.rs, main.rs, menu/mod.rs and worker.rs. Each was resolved by keeping main's behaviour and adding the HUD hooks.
- The HUD now draws inside chat's single egui pass (chat_keys.rs), so the frame runs one egui pass, not two.
- Keys 1 and 2 no longer set the build palette (cobble and glass). Digits 1 to 9 select hotbar keys only. Placement
  uses `worker::PLACE_BLOCK` (cobble) until hotbar items carry blocks; glass becomes an item later.
- `hud::pack::bag_grid` and `bag_tooltip` are public to the crate, so the Hearthbook Storage page can draw the real bag.
  The Pack output is unchanged (checked with the hud_pack capture).
- Hearthbook wiring is not done here: the hub files belong to the hub thread. It is asked to call these from the
  Storage page.

## Verified in this session
- `cargo build --release -p terrane_app`: no warnings.
- `cargo test -p terrane_core -p orvale -p terrane_app`: all pass (core 122 with 1 ignored, orvale 124, terrane_app 83
  with 2 ignored).
- Headless capture `hud_pack`: layout as before the merge. Image was checked by eye in the capture folder, not on the PC.

## Still open
- CI on the pushed head was running when this was written. Read the result before marking the PR ready.
- Gear art: after #120 merges, the Pack and dropped gear switch to `gear_art::icon` and `gear_art::model`.
- Hearthbook wiring (see above).
