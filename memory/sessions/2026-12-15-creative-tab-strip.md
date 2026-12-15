# 15 Dec: creative tab strip

## Made
- Tab row scrolls: All pinned, five categories whole, the next and previous half in view (dimmer), strip ends where the old row ended so search box and grid do not move.
- Gold underbar glides between tabs (through All into the strip) and travels with the strip. Wheel over the strip moves one tab a notch; picking a tab scrolls it fully into view; All resets the strip.
- Grid scrollbar already existed (scroll::bar, right margin); shots now show wheel and thumb drag.
- Scripts re-aimed at the new tab centres (472 + 46 per category at strip start; tab 7 needs a half-tab click first).
## Verified (and how)
- Headless: creative_categories 14 pass, creative_tabs_all 11, creative_drop_delete 13, menu_faces 15, creative_tabs and label_tips run clean; no FAIL.
## Not verified
- Real GPU/Mac look; half tab dimming amount is my pick. Leading half-pitch gap after All at offset 0. forge_items and glyphs_v2 use old tab x and were not touched.
## Next
- Nate to judge. A ninth category will scroll with no further code.

## Update (Nate, 15 Dec 01:16 PT): no gaps
- Strip is sized to its tabs: five whole plus a half tab only on a side that has more, so no gap at either end. The search box starts where the strip ends and grows into the freed room. Tab pitch is back to 40, so tabs 1 to 5 sit where they always did; the sixth and seventh are half tabs (x 640, then 662 after one scroll). Scripts re-aimed; creative_categories 14 pass, others clean.
