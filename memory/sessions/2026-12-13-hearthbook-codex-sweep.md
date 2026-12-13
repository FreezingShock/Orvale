# Hearthbook and Codex sweep (13 Dec 2026)

## Made
- Title Versions card NOT changed: `changelog.txt` stops at 0.2.0 (6 Dec) and a test requires its newest entry to equal the crate version (Cargo.toml says 0.2.0, git tags say v0.20.0). A 0.20.0 entry failed core-tests, so I removed it; it needs a version decision.
- Orvale Codex World page (`tools/codex/template.html`): new Bows and arrows, Experience and Weather cards; Skeleton, Station blocks and Water cards updated (bow stages, XP costs, chests and furnaces, graded rivers, deep sea). Items, blocks, beds, wool, bows and arrows were already picked up by `codexdump` (411 items).

## Verified (and how)
- `codexdump` runs and lists the Oak Bow, Arrow, beds, wool and stairs; `tools/codex/build.py` builds; headless Chromium shows the World page with no page errors (screenshot in /mnt/project-files/codex-sweep/).
- Numbers read from `bow.rs`, `gameplay/xp.rs`, the XP decision and the weather memory note.

## Not verified
- XP from smelting, breeding and fishing is described in the XP decision but not built yet, so the Codex does not claim it.
- Maple Spruce and Cherry Blossom biomes and the cherry wood set are not merged, so neither is listed. Recipe Book, Collections and Hearth Level pages read live game tables and needed no edit.

## Next
- Decide how the crate version relates to tags, then add the 7 to 13 Dec patch notes.
- Re-run `tools/codex/update.sh` after the biomes, XP bottle and rivers PRs merge; add a Codex card per new creature and biome.
