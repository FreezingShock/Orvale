# 2026-12-13 Icon audit of new items

## Made
- `icon_audit_sheet` test (hud/model.rs): contact sheet of the creative list, filter by id words. `TERRANE_ICON_AUDIT=out.png TERRANE_ICON_FILTER=cherry,moss cargo test --release -p terrane_app icon_audit_sheet`. The older `icon_sheet` misses trapdoors and signs because it reads `blocks::DEFS`.
- Trapdoor items are the shut board seen from above (Form::Block), like a slab. The open board face on looked like a picture frame and filled the cell more than blocks.
- Flat ground cover (petals, leaf litter, moss carpet) is baked from nearly above, decided from its shape (height under a quarter of its spread), so new ground cover needs nothing listed.
- Antler redrawn as a V rack with tines so it fills the icon.

## Verified
- Before/after sheets of 59 new items in /mnt/project-files/icon-audit/ (CPU bake, headless). orvale_core and terrane_app hud tests pass.

## Not verified
- Not seen in the real Pack or on a GPU. Held trapdoor now shows the shut board (Block form grip) in hand; not seen.
- Walls and polished stones do not exist yet; add them to the filter when they land.

## Next
- `cherry_log_x`, `cherry_log_z` and `*_stair_south` show up as separate creative items; the family rule should hide them (not touched here).
