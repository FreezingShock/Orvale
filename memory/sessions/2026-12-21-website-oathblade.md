# Website and Codex: Oathblade restyle, new search, faster icons

## Made
- Restyle of `site/` and `tools/codex/template.html` from the brand kit: header, hero with the mountains at five hours, cairn on
  the Download page, tab icon, share picture, 404, buttons, panels, dividers, Codex covers.
- Pixel titles in palette colours on wiki, item, biome and category pages.
- Search rebuilt: groups, filters with counts, descriptions, tooltip preview, recent pages, spelling slips.
- Icon sheets, model files, late hero pictures; glyphs centred in the Codex font itself, so the site no longer patches it.

## Verified (and how)
Headless Chromium on a local copy at `/Orvale/`, gzip on, 10 Mbit/s and 60 ms; phone runs at a quarter of the CPU speed.
Median of 3, item page, before then after:

| | Phone | Desktop |
| --- | --- | --- |
| First icons shown | 2.1 s, 0.73 s | 1.9 s, 0.79 s |
| Downloaded from the site | 2020 KB, 400 KB | 2020 KB, 677 KB |
| Fast scroll, 95th percentile frame | 32.8 ms, 33.5 ms | 17.0 ms, 17.5 ms |
| Filter by typing | 283 ms, 239 ms | 42 ms, 32 ms |

An item page's model download went from 3.6 MB to about 90 KB (before gzip). 165 pages at 390, 720 and 1100 px: no
sideways scroll, missing picture, leak or dead link. 21 interaction checks passed (search, filters, 3D model, download, 404).
The Codex opened on 14 pages at desktop and phone width with no error.

## Not verified
Safari, Firefox and a real phone. Scrolling is no faster than before, only level.

## Next
Biome, item and creature pages generated from the game's tables, biomes first, with a build that fails when they drift.

## Found on the way
The old icon sheet's side grew with the item count, but `.ico` had 30 written into it. The 901st item made it 31, so every
icon on the site pointed at the wrong cell. Sheets are now always 10 by 10, whatever the count.
