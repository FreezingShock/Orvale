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

## Updating on change
`tools/codex/update.sh [out_dir] [--force]` fetches origin/main and checks whether items, blocks, stats, sets, glyphs,
models (crates/orvale_core), lore (tools/codex, docs/game/LORE.md) or tools/glyphs changed since the last build. Nothing
changed: exit 3 in about a second, no build. Changed: rebuilds `index.html`, stamps the commit, exit 0; then republish it
to the Codex artifact (slug 034d7e6f-0cc0-45ac-aeaf-18ba468b6225) with publish_files from /mnt/project-files/codex
(publish_files refuses /tmp). Threads run it after merging a content PR (docs/WORKFLOW.md, After merge). No timed runs.
Adding content never needs a Codex edit: anything codexdump reads appears on the next run.
