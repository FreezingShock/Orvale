# Orvale Codex generator

Builds the Orvale Codex artifact (a themed HTML compendium) from the game's own tables, so it matches the game.

    cargo run -q -p orvale_core --bin codexdump > /tmp/codex.json
    python3 tools/codex/build.py /tmp/codex.json   # writes index.html in the current folder (needs Pillow, fonttools and brotli)

- `codexdump` (orvale_core) exports the chat palette, rarities, attributes and their glyphs, every icon glyph with
  where it is used, armour sets, and every creative item with its real tooltip content (`tip::content`) and model pieces.
- `render.py` draws item icons from the model pieces (isometric, shade toward the blue-purple, never black) into one atlas.
- `lore_src.html` is the Lore Codex body; edit lore there (or in docs/game/LORE.md and regenerate it).
- Ideas (proposals) live in `template.html` (`IDEAS`). They are not in the game.
Republish the result to the existing Codex artifact after big merges.

## Automatic updates
`tools/codex/update.sh [out_dir] [--force]` fetches origin/main, and if items, blocks, stats, sets, glyphs, models
(crates/orvale_core), lore (tools/codex, docs/game/LORE.md) or tools/glyphs changed since the last build, rebuilds
`index.html` and stamps the commit on the page. A scheduled Claude task runs it every few hours and republishes the
Codex artifact when it rebuilt (exit 0); exit 3 means nothing changed. Adding content never needs a Codex edit:
anything in the registries codexdump reads (creative items, tooltips, sets, stats, glyphs) appears on the next run.
