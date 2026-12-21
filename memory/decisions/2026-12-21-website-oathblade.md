# The website and published Codex wear the Oathblade brand (21 Dec 2026)

Status: accepted (Nathan, 21 Dec 2026)

- Branding A with the mountain background, one title everywhere, no underline under it. The site takes logos and icons from
  `brand/` at build time (`tools/site/brand.py`), so there is no second copy to keep in step.
- Plates are rounded with gold or steel strokes (`brand/STYLE.md`). Item slots and tooltips keep the game's chamfer and
  colours, because they show the game.
- Wiki titles use the game's pixel font, Jersey 10, in the page's own palette colour. The front page, navigation and buttons
  stay in Marcellus, as the kit says.
- Search shows a line about every result, written from the item's own data, with the real tooltip beside it.
- Item icons are ten sheets instead of one, and voxel models forty files instead of one. A page fetches only what it shows.
