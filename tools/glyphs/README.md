# Adding a glyph: the fast path

1. Edit `tools/glyphs/new_glyphs.g7` (one block: `@ CODE name colour | where used`, then 7 rows of 7, `X` ink, `.` clear).
2. `python3 tools/glyphs/glyphgen.py check tools/glyphs/new_glyphs.g7`  validates the grid and warns on size, edge span, piece count, code clashes.
3. `python3 tools/glyphs/glyphgen.py sheet tools/glyphs/new_glyphs.g7 sheet.png crates/orvale_core/src/glyphs.rs`  preview beside the existing set at 8x and 1x/2x/3x.
4. `python3 tools/glyphs/glyphgen.py rust ...` prints doubled 14x14 entries to paste into `GLYPHS` in glyphs.rs (the game);
   `python3 tools/glyphs/glyphgen.py json ...` prints Codex glyph data (code, name, colour, uses, 14x14 rows), which
   `tools/codex/build.py` already turns into SVG paths and the OrvaleIcons font.
`new_glyphs.g7` is the source of truth for the glyphs added on 11 Dec (E02F to E046). They are already pasted into
`crates/orvale_core/src/glyphs.rs`; after an edit, regenerate with `rust` and replace those entries. Style rules:
`docs/game/GLYPH_STYLE.md`. Codes still free: E047-E04F, E05C-E05F, E064-E065, E069, E0A0+.
