# 2026-12-07 Item forge: tools, swords and materials in one voxel style

## Made
- Three style mockups (flat sprite, bevelled forge, bevelled forge with light spill) from a Python copy of the icon
  baker. Nate picked style C ("these are great"). Mockups: `/mnt/project-files/item-style/`.
- `orvale_core/src/item_forge.rs`: eight tier swatches, pixel patterns for pickaxes (8 tiers), swords (8), axes and
  shovels (wood, stone, iron; alloys reuse the iron head), sickle, hammer and stick, extruded with a bevel and
  built-in rim light. Material shapes: ingots (glowing seam on alloys), three-bar stacks (iron, gold), brilliant-cut
  diamond, emerald crystal, rough lumps (coal, lapis, ember), dust piles (Redspark, glowstone dust), log, sap drop,
  pearl, honeycomb.
- `item_look.rs` calls the forge for break tools, press tools and those materials. Iron bars, gold bars, coal,
  coal lump, diamond, emerald, lapis and Redspark had no model before (a grey cube).
- `terrane_app::icon_bake`: glowing pixels spill light: the outline beside them takes half their colour, and a soft
  halo is baked in. Only when an outline is asked for (icons).
- Drop per-voxel rim limit raised from 160 to 320 boxes (`hud/model.rs`), so every forged model keeps a voxel rim.
- Icon sheet test lists every forged material and every gear item first.
- Input script `docs/workflow/input-scripts/forge_items.input`: creative Tools and Materials tabs.

- Held items, reworked after Nate rejected the first pass ("those aren't good scales or holding for any") and sent a
  reference of a figure carrying a pickaxe: a tool's handle now goes through the middle of the fist (`FIST`, grip point
  near the handle's end from `grip_point`), first person about forearm size leaning up-left with the head square to
  the handle, third person about arm length pointing forward, up and out from the body, and the figure's right arm is
  brought forward 0.55 rad while it holds anything (`holding` in `app/character.rs`). Small things and blocks are
  bigger on the first-person knuckles and sit in the fist on a figure.
- Eight tier swords registered (`data.rs`, `sword()`): Fight tools, power 4 to 25 (placeholder, three a tier),
  recipes from each tier's material plus oak log and sap.
- Presets `hand_hold_<key>` (from main), `dwarf_hold_forge`, `dwarf_hold_forge2`. Sheet:
  `/mnt/project-files/item-style/held_check_v2.png`.

## Verified (and how)
- `cargo test --release -p orvale_core`, `-p terrane_core`, `-p terrane_app`: pass. New tests: pattern shape and roles,
  glow only from tier 4, voxel budget, no black swatch colour, icon halo and tinted rim.
- Icon sheet (`TERRANE_ICON_SHEET`) and headless Linux runs (lavapipe): `hud_tools`, `hud_drops_close`, `hand_hold_axe`
  presets and the forge input script. Looked at every PNG.

## Not verified
- Not seen on a GPU: GPU check pending after merge. Held views seen on lavapipe only (17 items first person, 8 third
  person).
- Sword power numbers are placeholders until Nate sets them; combat is not built.

- Third person: tool x axis now points down the arm so an axe blade faces away from the hand; small items sit on the knuckles. Checked in held_check_v3 (headless lavapipe).

- Armour icons: `item_forge::armour(piece, tier)`, four 16x16 patterns (T-visor helmet, broad-shouldered chestplate, two-greave leggings, a pair of boots in profile) forged in each set's tier metal; glow inlays from Sunbrass up. Shown with the Plant icon view (upright, near front-on). Sheet: /mnt/project-files/item-style/armour_icons.png (icon baker, no GPU). Worn armour (armour_model.rs) untouched.

- First person (Nate, 7 Dec): tools lean forward into the scene with their flat side turned ~50 degrees off the camera instead of facing it; held materials 1.15 (was 0.5), on the figure 0.65 (was 0.38). Sheet held_check_v4. Note: the capture binary is built by `-p orvale_game`; `-p terrane_app` alone leaves it stale (held_check_v3 was stale).

## Next
- Armour-piece icons in the forge style (coordinator asked, 7 Dec).
- Armour and blocks are other threads' (`cube_pieces` untouched).
