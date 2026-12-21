# Enchant look settings (17 Dec 2026)

## Made
- Options > Controls: "Enchant outline" and "Enchant glint" toggles (`enchant_outline`, `enchant_glint` in `orvale_shell` settings), both on by default. Outline only, glint only, both, or neither are all reachable.
- `hud::model::set_shine_parts` is fed from settings each character frame; the `_ench_<rarity>_<part>` capture presets still override it.

## Verified
- `orvale_shell` settings tests (new round-trip test) pass; release build ok; default capture shows both parts.

## Not verified
- The Options rows were not opened on screen; real-GPU look.

## Next
- If Nate wants a single three-way choice instead of two toggles, swap the rows for a choice widget (none exists in options.rs yet).
