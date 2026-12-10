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
