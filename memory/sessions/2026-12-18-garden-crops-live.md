# Garden crops live: replant and rich-soil growth (18 Dec 2026)
## Made
- `crops::grow_with(.., ticks_per_stage)`; `grow` is the same call with the base period, so plain soil is unchanged.
- Worker growth scan: a crop on `rich_soil` is hydrated by nearby water like tilled dirt and grows at `garden_rules::ticks_per_stage(crop, true)`.
- Worker `break_block`: in a dimension with a respawn table (the Garden) a broken crop is replaced by its stage-0 sprout (saved edit), drop unchanged.
## Verified
- orvale_core crops tests 20 pass (new: base period == grow, shorter period ripens sooner).
## Not verified
- terrane_app does not build here (no ALSA headers): the worker edits are uncompiled until CI. Not seen running.
## Not done (Next)
- Farming XP (`xp_for`) and hoe bonus (`tool_bonus`) still have no callers: the XP award and held-tool plumbing live in terrane_app/app (frame.rs Msg::Broke) and need a compile to do safely.
- Rice and the casual crops.

## Addendum: Farming XP and hoe bonus (same day, second PR)
- frame.rs `Msg::Broke`: a broken crop pays `garden_rules::xp_for` Farming XP (new `farming_xp` in character.rs with Wisdom and level-up fx) and a held hoe adds one set of drops (`tool_bonus`, new `held_hoe`). Written blind: terrane_app does not build here, CI is the first compile. XP applies to ripe crops everywhere, not only the Garden.
