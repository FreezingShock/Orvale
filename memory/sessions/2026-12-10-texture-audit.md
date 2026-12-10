# Texture audit (10 Dec 2026)

## Made
- Audited block art palette (`orvale_core/src/block_art.rs`) against the item swatch floor.
- Fixed `wet_tilled_dirt`, the one near-black block tone. Added guard test `no_block_colour_is_near_black`.
- Added an audit section to `docs/game/BLOCK_ART.md`.

## Verified (and how)
- `cargo test --release -p orvale_core block_art`: 6 passed.
- Gallery capture under Xvfb (`TERRANE_BLOCK_GALLERY=1 TERRANE_CAPTURE=preset:block_gallery+d=36+h=13`): before and after.
  Run-to-run noise in rows 0, 11, 12 means byte compare is not valid. Captures in /mnt/project-files/texture-audit/.

## Not verified
- GPU look on the PC. No PC job run for this change.
- Cross-biome and item-vs-block palette consistency.

## Next
- Nate's eye on the item and block palette match, and on the gallery.
- Consider a pixel-diff check for captures so noise stops reading as change.
