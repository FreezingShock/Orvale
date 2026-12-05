# Break tools: pickaxe, axe, shovel (2026-12-04)

## Made
- `terrane_core/src/registry.rs`: `Tool::for_material` picks a block's default tool class from its material. `BlockDef::cube`
  uses it, so every block has a class without a per-block edit. Test: `a_cube_is_broken_best_by_the_tool_its_material_suggests`.
- `orvale/src/breaking.rs`: `Held` (class and tier, or `Held::HAND`), `SPEED_PER_TIER` (2.0), `held()` reads a bag stack,
  `break_seconds(id, mode, held)` applies the ore gate and the class speed-up. Tests cover wood, stone and iron tiers, class
  mismatch, the ore gate, and reading the held stack.
- `orvale/src/mining.rs`: `Mining::update` takes `Held` where it took a power number.
- `orvale/src/gameplay/item.rs`: `Layer::Break(Tool)`. `profile.rs`: `EquipError::NotWearable`. `slots.rs`: break tools do not
  fit gear slots. `reforge.rs`: a break tool cannot be reforged. `kind.rs`, `tip.rs`, `hub/mod.rs`: the new layer's kind,
  tooltip line and tag, and hub sprite.
- `orvale/src/gameplay/data.rs`: nine `ItemDef`s (`wood_pickaxe` ... `iron_shovel`). The test that checks recipe materials also
  accepts block-named ingredients (`cobble`, `iron_ore`), since the bag stores blocks by their name.
- `orvale_game` / `terrane_app/src/app/frame.rs`: `BREAK_POWER` is gone; mining and the crack preview read the held stack.
- `terrane_app/src/hud/model.rs`: break tools drawn with a tier-coloured head in the bag and on drops.
- `terrane_app/src/hud/mod.rs` and `capture.rs`: `hud_tools` (the nine tools in the bag, Pack open) and `hud_tip_tool`
  (tooltip of the stone pickaxe) presets. `tools_demo` fills the bag for them.
- Decision: `memory/decisions/2026/2026-12-04-break-tools.md`.

## Verified
- `cargo test -p orvale`: 192 passed, 1 ignored.
- `cargo test --release -p terrane_core`: all passed, including `--test boundaries`.
- `cargo test -p terrane_app` (default features, after installing ALSA headers): 109 passed.
- `cargo fmt --all -- --check`: clean.
- Clippy on the three changed crates: no warnings in the code this touches. Remaining warnings were already on main
  (`ground.rs`, `mining.rs:78`, `frame.rs` "items after a test module" and others).
- Capture on Linux, Xvfb with Mesa software Vulkan (lavapipe), seed 7: `hud_tools` and `hud_tip_tool` ran and wrote PNGs. The
  Pack shows the nine tools in three tier colours (brown, grey, light grey-blue) with the wood pickaxe selected. The stone
  pickaxe tooltip reads "Faster on stone blocks: 4x", "TIER 2", "STONE", "UNCOMMON PICKAXE".

## Not verified
- Not seen running in a game window or on the PC's GPU. The capture above is lavapipe, so brightness and tints can differ.
- Breaking in play (holding the button with a tool, the ore gate) is covered by unit tests of the timing, not by playing.
- The hand does not show the held tool; only the hotbar and the Pack do.
- Frame timing and load speed are unchanged in principle (the registry change adds one field value per block); not benched.
- Generation digests: no generation code changed (`breaking` and `registry` are not in `gencache::SOURCES`), so the digests
  are not re-run.

## Next
- Look at the tiers on the PC: are speed numbers (2x per tier) right, and does the stone pick feel worth it?
- Recipes: switch the handles to `stick` once the crafting thread merges; check the placeholder costs.
- Decide: a tool that breaks a block should lose durability? Reforge prefixes for break tools?
- A shovel sprite (it borrows the paddle now).
