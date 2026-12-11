# Session 2026-12-07: stat registry, gear stats, profile totals

## Made
- `orvale_core::stats`: stat registry (14 stats), gear_lines (armour and tools), totals, line_text.
- Armour: Defense and Health on every set piece. Tools: one stat each.
- Item tooltips show the stat lines first (`gameplay/tip.rs`).
- Your Profile: a TOTALS block under the skills (Health, Defense, Strength, Speed, Effective Health) in
  `orvale_game/src/menu/book/profile.rs`.
- Decision: memory/decisions/2026/2026-12-07-stat-registry.md.

## Verified (and how)
- `cargo test --release -p orvale_core`: 501 passed, 1 ignored (includes 6 new stats tests).
- `cargo check -p orvale_game`: builds. Only pre-existing warnings.
- `cargo fmt --all` run.

## Captured (headless, Xvfb, lavapipe)
- `hud_book_profile`: TOTALS row shows `♥ +100 Health`, `◆ +0 Defense`, `EHP 100`. First try overflowed the panel and sat under the Back/Close buttons; moved to one row. Pictures in /mnt/project-files/stats/.
- Font check: Marcellus has none of the new glyphs except » and ≈. Spectral has ♥ ◆ ◇ » ≈ but not ⚔ ✦ ✹ ⚡ ⛏ ◉ ✂ ♣ ✿. Those rely on egui fallback fonts, unverified.

## Not verified
- Armour item tooltip not captured (needs a Pack hover script). The stat lines in tooltips are covered by unit tests only.
- Glyphs without Spectral coverage may show as boxes on the PC. Code-drawn icons are the fix if so.
- PC GPU run after merge not done.
- Numbers are placeholders.

## Next
- Confirm the glyphs in the game fonts; if any are missing, draw 1-bit icons in code and render them inline.
- Give accessories stats; show stat lines on the Pack's gear tooltips as well.
- Make Health, Defense and Speed do something in play (currently display only).
