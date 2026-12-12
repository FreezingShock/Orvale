# Orvale Codex artifact (10 Dec 2026)

## Made
- `codexdump` bin in orvale_core: JSON export of palette, rarities, stats, glyphs (with in-game uses), sets, items with tooltip content and model pieces.
- tools/codex: build.py, render.py (software icon renderer, one atlas), template.html. Folds in the Lore Codex.
- Artifact "Orvale Codex": glyph-wall home, chapter panels, Lore, Inventory (hover tooltip, click spins the model), Weapons & Tools by tier, Armour Sets, Attributes, Icon Glyphs (hooked vs free, size slider), Tooltip Gallery, Rarities & Palette, Ideas (PROPOSAL tag).

## Verified (and how)
- codexdump builds and runs; Playwright screenshots of every page at 1440 and 390 wide, no page errors.

## Not verified
- Icons are a software render, not the game's renderer: shapes and colours match the pieces, lighting does not.
- Glyph uses are from code search (stats ICONS, skill_glyph, two ability-meta codes); other hard-coded uses could be missing.

## Next
- Nate's edits to the Codex. Regenerate after merges that change items, stats or glyphs.

## Round 2 (11 Dec)
- Glyphs now ship as one embedded WOFF2 font built from glyphs.rs (fonttools); item icons as one atlas in a single CSS rule. Items page opens in about 40 ms instead of 4.2 s (Playwright, desktop); home DOM 631 to 297 nodes.
- Phone: bottom tab bar, bottom-sheet inspect with swipe to close, global search (/ or Ctrl K), pin and compare up to 3 items, filters remembered.
- 3D inspect is a WebGL solid mesh (voxelised pieces, hidden faces culled, depth buffer), so no seams; drag, pinch and wheel zoom, reset.
- Panels, chips and buttons use the game's style-2 plate (1 px chamfer outline, inset fill, square lined border in slots). Eyebrow labels and the footer line removed.
- Not verified: WebGL ran on SwiftShader headless, not a real phone GPU.

## Round 4 (12 Dec): glyph uses and colours
- Made: codexdump exports each glyph use with its colour (attributes, skill tiles, talisman crests, extra Hearthbook skills, planned slots). build.py scans orvale_game/orvale_core for other glyph code literals and the colour drawn nearby, so new uses appear on the next refresh. Tiles show colour dots and "N uses"; the click view lists every place with its colour.
- Verified: headless Chromium, Icon glyphs page and E01A sheet, no page errors.
- Not verified: dynamic codes (block_info code variable, tier_card glyph_named) are not caught by the scan.
