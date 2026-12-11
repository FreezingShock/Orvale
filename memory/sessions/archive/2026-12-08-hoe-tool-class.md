# Hoe tool class and eight tier hoes (2026-12-08)

## Made
- `terrane_core/src/registry.rs`: `Tool::Hoe`, the new break-tool class. Generic, no game name. No block's class is `Hoe`
  yet, so a hoe breaks nothing faster (`breaking::Held::speed_on` returns 1.0 for it).
- `orvale_core/src/gameplay/data.rs`: eight `breaker(...)` entries, `orvale:wood_hoe`, `stone_hoe`, `iron_hoe`,
  `sunbrass_hoe`, `azure_hoe`, `glow_steel_hoe`, `rime_hoe`, `verdant_hoe` (tiers 1 to 8). Recipes are the pickaxe recipes
  of the same tier (wood 3 log 2 sap; stone 2 log 2 sap 3 cobble; iron 2 log 2 sap 3 iron ore; alloys 3 ingot 2 log 2 sap).
  Test: `there_is_one_hoe_per_tier_from_one_to_eight`.
- `orvale_core/src/item_forge.rs`: `HOE` patterns (wood, stone, iron, and an alloy head for tiers 4 to 8 with a `G` glow edge
  on the blade) and `hoe(tier)`, beside `pickaxe`, `axe`, `shovel`. The head is a blade on the left of the handle, as the axe's,
  so it points the same way on an icon. The model is symmetric front to back. Tests: the existing tool, glow, outline and
  swatch tests now cover hoes.
- Exhaustive matches updated for `Tool::Hoe`: `item_look.rs` (model), `stats.rs` (a hoe gives `Stat::FarmingFortune`,
  scaled as the other break tools), `gameplay/kind.rs` ("HOE"), `gameplay/tip.rs` (tag "FARMING", no "Faster on" line
  because a hoe speeds up no block), `hub/mod.rs` (hub sprite "sickle"), `hub/recipes.rs` (Farming category).
- Captures (only in `terrane_app`): preset `hud_icons_hoe` (eight hoes in the bag, `icons_demo`), `dwarf_hold_hoe` (four
  dwarves holding the iron, sunbrass, glow steel and verdant hoes, third person), and `hand_hold_<tier>_hoe` (first person,
  through the existing `demo_hold`).
- Grip: poses are per form (`Form::Tool`), so hoes use the current `GRIP`/`grip_third`/`grip_first` constants. The
  hand-grip draft (#602) was not on `origin/main` when this ran, so nothing was changed in the poses.

## Verified (and how)
- `cargo fmt --all -- --check`: clean.
- `cargo test --release -p terrane_core -p orvale_core -p terrane_app` (through `tools/quiet.sh`): all pass, including the
  boundary guard and the item_forge tests.
- `cargo check --release -p terrane_app --no-default-features`: passes. Its 8 warnings are in files this PR does not touch.
- `cargo build --release -p orvale_game -p orvale_launcher --locked` and `-p terrane_app`: build on Linux (after installing
  `libasound2-dev` and the X11 libraries on this box).
- Headless captures on Mesa lavapipe under Xvfb (`VK_ICD_FILENAMES=.../lvp_icd.json xvfb-run -a terrane_app 7`). Pictures
  are in `/mnt/project-files/farming/hoes/`. Seen on lavapipe only: the eight hoes are in the bag row, the first-person
  hand holds the head up and to the right of the handle (the same side as the wood axe's head in the same capture set),
  and the dwarves hold the four hoe tiers. The glow shows on the glow steel and verdant hoes in the third-person shot;
  the sunbrass ember was too small to judge.

## Not verified
- Not seen on the PC GPU. The lavapipe pictures are the software renderer's look, not the PC's.
- The icons were judged at about 40 px in the hotbar row, and the first-person head at a glance. Nobody has checked the
  silhouettes against the mockups. Treat the hoe heads as a first pass.
- `cargo clippy` on this toolchain (1.97) reports warnings and errors in `terrane_core` and `orvale_core` in lines this PR
  does not touch (`content.rs`, `plan.rs`, `item_look.rs:769` doc comment). They predate this change. CI's `-D warnings`
  will not pass on this toolchain until those are fixed in their own PR.
- The CI jobs (`core-tests`, `app-windows`, `app-macos`) have not run yet.

## Next
- Give hoes a real effect: a farming action that tills ground, or a block class `Tool::Hoe`. Neither exists yet.
- Decide the recipe costs. They copy the pickaxes for now.
- Look at the hoe heads next to the mockups and fix the silhouettes if they read wrong.
- Check the PC GPU run of `hud_icons_hoe`, `hand_hold_*_hoe` and `dwarf_hold_hoe` after merge.

## Redraw (8 Dec, coordinator note)
- Hoe heads redrawn as one-sided flat blades at the handle top, hooked at the cutting end (wood, stone, iron, alloy). The hammer-like heads are gone. Alloys (4 to 8) glow on the hook edge.
- Verified: item_forge tests pass (4). Headless captures under Xvfb: hud_icons_hoe, dwarf_hold_hoe, hand_hold_iron_hoe. Lavapipe, not the PC GPU.
- Not verified: CI on this commit; the PC GPU look.

## Own heads for tiers 4 to 8 (8 Dec, coordinator note)
- Sunbrass: rounded ember blade with a glowing core. Azure: forked blade with cyan tips. Glow Steel: narrow gunmetal blade with lime veins. Rime: scalloped ice blade. Verdant: leafed blade with a mint core.
- Verified: item_forge tests pass (4). Headless Xvfb captures of the 8-hoe icon row, dwarf lineup and iron hold. Software renderer, not the PC GPU.
- Not verified: CI on this commit; the PC GPU look; Azure and Glow Steel heads are rough at icon size.

## Hands-only mirror (8 Dec, Nate: held hoe faces the wrong way)
- Held hoes swing the blade to the other side of the handle (item_look::holds_mirrored, hud/model.rs mirror_about_handle). Icons and bag are unchanged.
- Verified: build passes; forge tests pass; Xvfb hold and icon captures. Software renderer, not the PC GPU.
- Not verified: which side Nate wants; the third-person blade now runs near the frame edge for the left dwarf.
