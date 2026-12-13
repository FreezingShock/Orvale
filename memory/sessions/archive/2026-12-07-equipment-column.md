# Session 2026-12-07: equipment column and blank slots (follow-up to armour equip)

## Made
- A worn piece picked up from its slot shows that slot's silhouette under it (`hides` now also counts as empty).
- Every empty gear and equipment slot shows a name tooltip ("Necklace", "Empty") via `show_empty_tip` in `hud/mod.rs`.
- The right column is named Equipment and sits on a 12-point gap from the dwarf preview, matching the gap on the
  left. The gutter formula takes the second gap into account.
- Code-drawn silhouettes for Necklace, Cloak, Belt and Gloves. Three variants each were drawn; the picks are the A
  variants. The sheet is `/mnt/project-files/armor-equip/equipment_variants.png`.
- Input script `docs/workflow/input-scripts/pack_equipment_tips.input`.

## Verified (and how)
- `cargo test --release -p terrane_app` (208 passed, including the new silhouette-size and preview-gap tests).
- `cargo check -p terrane_app` clean, `cargo fmt` clean.
- Scripted input under `xvfb-run` (software renderer): empty tooltip on the necklace slot, worn helmet picked up with the
  silhouette showing, and the layout shots in `/mnt/project-files/armor-equip/equip_*.png`.

## Not verified
- Not run on Windows, macOS or the PC GPU. Tooltips and art were read at 1280x720 only.
- The 12-point gap is a choice. Nate's wording could also mean the margin, so check the look on the PC.

## Next
- Nate picks the final look of the variants. The silhouettes for the four armour pieces are still the first set.
