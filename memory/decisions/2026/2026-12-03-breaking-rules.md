# Breaking rules (2026-12-03)

Status: Decided

- Break time is the block's hardness in seconds, by hand (bare hands). Hardness lives in `crates/orvale/src/breaking.rs`.
  The engine only knows block ids.
- Creative breaks on the press. Survival holds the left button for the hardness time. Adventure never breaks.
- Break power is a number. Bare hands are 0, and a block takes `hardness / (1 + power)`. Tools will raise it.
  Tiers (whether a tool can break a block at all) are not in yet.
- Unbreakable blocks: `UNBREAKABLE` in `breaking.rs`. Marble starts there because it is the village's landmark stone.
  This is a placeholder for Nathan to confirm: it makes the village walls unbreakable too.
- The world's bottom layer (y = 0) is still not targetable (`edit_hit`), as before.
- Crack stages: ten stages, shown as dark lines on all six faces of the aimed block. Flat palette, no textures.
