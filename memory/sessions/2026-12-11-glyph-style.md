# 2026-12-11 Glyph style, tool and 24 new glyphs

## Made
- 24 glyphs E02F-E046 (XP, XP orb, Wisdom, 4 armour slots, 4 equipment slots, 13 Hearthbook tiles), 7x7 designs doubled to the 14x14 grid, in `glyphs.rs`.
- `tools/glyphs/` (source `new_glyphs.g7`, `glyphgen.py` check/rust/json/sheet) and `docs/game/GLYPH_STYLE.md` (measured from the 112 existing glyphs).
- `glyphs::tile_code` and `glyphs::slot_code` map Hearthbook tile keys and gear slot names to codes; unit tests for doubling, unique codes and mapped codes.
- Wisdom stats now use E031 (they used E056). Codex dump lists the new glyphs as "(planned)" uses.

## Verified
- `cargo test --release -p orvale_core` passes; `codexdump` runs; generator check passes for all 24. Sheet rendered with the generator.

## Not verified
- Not drawn in the running game (no capture of the Wisdom icon). Hearthbook tiles and gear slots do not draw the new glyphs yet.
- Codex artifact not regenerated or republished.

## Next
- The Hearthbook-home thread draws tiles via `tile_code`; gear slots via `slot_code`. Nate may redraw weak ones (gloves, wisdom, necklace, XP).
