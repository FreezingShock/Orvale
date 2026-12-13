# Hearthbook and Codex sweep (13 Dec 2026)

## Made
- Title Versions card: new `0.20.0` entry in `changelog.txt` (7 to 13 Dec) and `orvale_core` Cargo.toml and Cargo.lock bumped 0.2.0 to 0.20.0, the current tag, because the test ties the newest card to Cargo.toml. Fits the batch-release scheme: Cargo.toml is the milestone version, bumped by hand with a card (docs/workflow/version-tags.md); tags follow on their own.
- Orvale Codex World page (`tools/codex/template.html`): new Bows and arrows, Experience and Weather cards; Skeleton, Station blocks and Water cards updated (bow stages, XP costs, chests and furnaces, graded rivers, deep sea). Items, blocks, beds, wool, bows and arrows were already picked up by `codexdump` (411 items).

## Verified (and how)
- `codexdump` runs and lists the Oak Bow, Arrow, beds, wool and stairs; `tools/codex/build.py` builds; headless Chromium shows the World page with no page errors (screenshot in /mnt/project-files/codex-sweep/).
- `cargo test --release -p orvale_core --locked`: 995 passed, including the changelog version test.
- Numbers read from `bow.rs`, `gameplay/xp.rs`, the XP decision and the weather memory note.

## Not verified
- XP from smelting, breeding and fishing is described in the XP decision but not built yet, so the Codex does not claim it.
- Maple Spruce and Cherry Blossom biomes and the cherry wood set are not merged, so neither is listed. Recipe Book, Collections and Hearth Level pages read live game tables and needed no edit.

## Next
- At the next milestone, bump Cargo.toml and add a card again.
- Re-run `tools/codex/update.sh` after the biomes, XP bottle and rivers PRs merge; add a Codex card per new creature and biome.
