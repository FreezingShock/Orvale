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

## Not verified
- Not seen running. No capture or screenshot was taken, so the TOTALS block's layout and the glyphs' rendering are unchecked.
  Needs a capture preset and a PC GPU check.
- Glyphs (♥ ◆ ⚔ » ✦ ✹ ⚡ ⛏ ◉ ◇ ✂ ♣ ✿ ≈) may fall back to a missing-glyph box in the game fonts.
- Numbers are placeholders.

## Next
- Confirm the glyphs in the game fonts; if any are missing, draw 1-bit icons in code and render them inline.
- Give accessories stats; show stat lines on the Pack's gear tooltips as well.
- Make Health, Defense and Speed do something in play (currently display only).
