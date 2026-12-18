# Dimension tab under the top bar (18 Dec 2026)

## Made
- Inside a dimension the season pill gets a bevelled tab hanging under it: Hold glyph (14 px, centred) and name in Chakra Petch SemiBold, in the Hold's rim colour, plate tinted toward it, outline and inner rule in the same tint (Nate picked option B, 18 Dec).
- `orvale_core::thinway::hold_of_dimension`, `bar_extra`/`set_bar_extra`: biome, block-info and tier cards add 18 pt to their top while the tab shows, so nothing sits under it.

## Verified (and how)
- Release build ok; headless capture in the Garden (`DIM=garden tools/snap.sh`, shots in /mnt/project-files/dimension-topbar/cap/) shows the tab and glyph fit.

## Not verified
- Cards shifted by the tab not captured; real GPU look; Mac. `cargo test` not run.

## Next
- Delverhold/Mossmere pick up the tab automatically once they have a dimension spec.
