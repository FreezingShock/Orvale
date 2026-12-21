# Biome and creature wiki pages come from the game (21 Dec 2026)

Status: accepted (Nathan, 21 Dec 2026: "also do the wiki with the biomes")

- `wikidump` measures biomes in four generated worlds instead of copying the placement tables, so the pages show what a
  player meets, after slopes, water, trails and landmarks have had their say. Landmarks and 60 blocks round them are left out.
- Words stay in `site/js/content.js`, numbers never do. The hand-typed creature pages had already drifted (zombie Combat XP
  said 8 and is 48, skeleton 10 and is 60, bestiary milestones 12 and are 16).
- A mismatch between the game's biomes or creatures and the pages fails `core-tests` in the pull request that caused it, and the
  site build. Autumn Woods never generates, so it has no page. Sealed Codex volumes stay out.
