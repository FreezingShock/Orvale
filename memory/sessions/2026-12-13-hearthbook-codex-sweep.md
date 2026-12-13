# Hearthbook and Codex sweep (13 Dec 2026)

## Made
- Title screen Versions card: new `0.20.0` entry in `crates/orvale_core/data/changelog.txt` covering 7 to 13 Dec (the file stopped at 0.2.0, 6 Dec).
- Orvale Codex World page (`tools/codex/template.html`): new Bows and arrows, Experience and Weather cards; Skeleton, Station blocks and Water cards updated (bow stages, XP costs, chests and furnaces, graded rivers, deep sea). Items, blocks, beds, wool, bows and arrows were already picked up by `codexdump` (411 items).

## Verified (and how)
- `codexdump` runs and lists the Oak Bow, Arrow, beds, wool and stairs; `tools/codex/build.py` builds; headless Chromium shows the World page with no page errors (screenshot in /mnt/project-files/codex-sweep/).
- Numbers read from `bow.rs`, `gameplay/xp.rs`, the XP decision and the weather memory note.

## Not verified
- Not compiled in the game (the changelog is plain text parsed at run time; CI builds it). Not seen on the title screen.
- XP from smelting, breeding and fishing is described in the XP decision but not built yet, so the Codex does not claim it.
- Maple Spruce and Cherry Blossom biomes and the cherry wood set are not merged, so neither is listed. Recipe Book, Collections and Hearth Level pages read live game tables and needed no edit.

## Next
- Re-run `tools/codex/update.sh` after the biomes, XP bottle and rivers PRs merge; add a Codex card per new creature and biome.
