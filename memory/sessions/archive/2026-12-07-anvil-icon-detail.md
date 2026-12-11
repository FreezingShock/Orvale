# Session 2026-12-07: anvil icon detail

## Made
- The crafting button's anvil is now a 12 by 12 sprite drawn like the Hearthbook icons: a dark outline, light from the
  top left, a shaded bottom right, and palette colours only (ember top, iron body). `draw_anvil` in `hud/craft.rs`.
- Three variants were drawn. Variant A was picked for its clear horn and waist.

## Verified (and how)
- `cargo check -p terrane_app` clean. Headless `TERRANE_INPUT` run under `xvfb-run`. The crop beside a Hearthbook
  workbench icon is at `/mnt/project-files/armor-equip/anvil_vs_hearthbook.png`.

## Not verified
- Not seen on Windows, macOS or the PC GPU. Not run through the full test suites on this branch.

## Next
- Nate reviews the look on the PC.
