# GPU look pass (one batched PC job for a day's new features)

Use it when many features landed with only headless (lavapipe) pictures. One job, one hidden launch per part, no
baseline compare: a person reads the pictures.

Run it in the testing clone (`C:\dev\orvale-test`), after `cargo build --release -p orvale_game --locked`:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\gpu_look_pass.ps1
```

Output: `target\pc-out\look-pass\<sha7>\` (PNGs, `report.md`, `input\<script>\report.txt`).

## What it covers (13 Dec 2026 batch)

| Feature | Where it shows |
| --- | --- |
| Foxes (both coats), enemy level nameplates, wild herd, hostiles | presets `mob_fox`, `mob_levels`, `mob_wild`, `mob_hostiles` (+ night) |
| Leather armour, spears | `dwarf_armour_leather_front` and `_side`, `hand_hold_iron_spear`, `hand_hold_hunters_spear`, `hand_hold_leather_chestplate` |
| Bone block, bone meal | `hand_hold_bone_block`, `hand_hold_bone_meal`, `block_gallery_*` (needs `TERRANE_BLOCK_GALLERY=1`, set by the runner) |
| Bluebell, dye | `hand_hold_bluebell`, `hand_hold_blue_dye` |
| Mode switcher | presets `mode_switcher`, `mode_toast`, script `mode_switcher.input` |
| Tooltips: spear, bow, arrow, dye, sigil, crest (PR 1306 text) | script `look_pass_tooltips.input` (shots `lpt_*`) |
| Sigils, crests (the ten and six shapes, ranks) | script `look_pass_talismans.input` (shots `lp_tal_*`) |
| Collections pages | script `collections_milestones.input` |
| Enchanting table (menu, walk-up) | `station_blocks`, `enchant_table_walk`, `menu_fit_enchanting_table` |
| HUD, tooltips, icons | `hud_xp`, `hud_full`, `hud_tip_armour`, `hud_icons_armour`, `hud_icons_books` |

A name the build does not know shows in `report.md` under "Presets with no picture". Expected today: `hand_hold_bluebell`
and `hand_hold_blue_dye` if their items are not on main yet.

## Not covered until they merge

Banners (#1298), sugarcane on beaches and paper (#1297), feathers/flint/fox tails/tipped arrows (#1294). Add their
presets or a place script, then re-run. The enchanting table's Book mode needs a click script with coordinates read from a
first run's picture (`station_blocks.input` shows the table menu).

## Not checked by this job

Sound (banners, spears, foxes, bone meal), third-person spear jab, fox hunting behaviour: those need play, not stills.
