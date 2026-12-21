# Orvale glyph style guide (measured from the 112 existing glyphs, 11 Dec 2026)

**Grid.** Every glyph is a 7x7 design drawn with 2x2 pixels on the font's 14x14 grid. All 112 existing glyphs obey this
(0 exceptions), so new ones are authored at 7x7 and doubled by the tool.
**Size.** 106 of 112 span the full 7 columns, 110 the full 7 rows; every glyph touches the box edge. Ink is 13 to 43
logical pixels (average 25). Smaller reads weak, bigger turns into a slab.
**Outline.** None. The glyph is one flat silhouette in one colour. Detail is cut out as clear pixels (eyes, slits, the lock
keyhole), never drawn in a second colour. Cut-outs are 1 logical pixel wide; strokes are 2 or more wide (a 1 pixel
stroke is allowed only for chains or diagonals and reads poorly at 1x).
**Shading.** None inside the glyph (the set uses only `X`). The renderer supports `x` light and `d` shade
(sprite.rs `draw_mono`: light = main 35% toward white, shade = main 55% toward black) but Nate's set never uses them. Keep it flat.
**Drop shadow.** Built by the renderer, not drawn: the same silhouette in ink = main x 0.3 (70% toward black), offset
one cell of the 14 grid (half a logical pixel) down and right, drawn first. At 1x it is a 1 pixel hard shadow, no blur, no
outline. Integer scales only (1x, 2x, 3x...).
**Palette.** One colour per glyph from the 16 chat colours (chat_palette.rs); the glyph takes the colour of the thing it
marks. Shipped glyphs use Red, Aqua, Gold, Green, Blue, Light Purple, Yellow, White, Gray; avoid Black and Dark Gray (the
shadow disappears).
**Silhouette rules.** Read it at 14 px with eyes squinted: one clear object, front or side view, no scene. Prefer
symmetry unless the object is not (swords, boots). Max about 6 separate pieces, ideally 1 to 3. Flat edges and 45 degree
diagonals only; no curves except by stepping corners (the orb, the ring).
**Codes.** Free: E02F-E04F except E04B-E04F (creative tabs: All, Blocks, Decor, Materials, Food; 14 Dec), E05C-E05F, E064-E065, E069, E0A0+. Proposed here: E02F-E046.
