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

- Held check (Nate: "make sure everything is held well in the hand"): small materials now rest on the first-person
  knuckles (they hid inside the fist before); third-person tools are held upright and leaning out, head above the
  fist (they pointed at the viewer end-on before). Presets `hand_hold_<key>`, `dwarf_hold_forge`, `dwarf_hold_forge2`.
  Sheet: `/mnt/project-files/item-style/held_check.png`.

## Verified (and how)
- `cargo test --release -p orvale_core`, `-p terrane_core`, `-p terrane_app`: pass. New tests: pattern shape and roles,
  glow only from tier 4, voxel budget, no black swatch colour, icon halo and tinted rim.
- Icon sheet (`TERRANE_ICON_SHEET`) and headless Linux runs (lavapipe): `hud_tools`, `hud_drops_close`, `hand_hold_axe`
  presets and the forge input script. Looked at every PNG.

## Not verified
- Not seen on a GPU: GPU check pending after merge. Held views seen on lavapipe only (17 items first person, 8 third
  person).
- Swords have models but no items yet (waits for PR #488, which edits `data.rs`).

## Next
- Register the eight tier swords with recipes after #488 merges, and add a capture preset that holds a tier 6 to 8 tool.
- Armour and blocks are other threads' (`cube_pieces` untouched).
