# Enchanting: enchants, Ward and Fall Guard, Enchanting XP (12 Dec 2026)

## Made
- `gameplay/enchant.rs`: 28 enchants (7 sword, 11 armour, 9 tool, 1 trinket), kinds Normal/Pact/Gilded, groups, table
  rows, cost, `can_apply`/`apply` (cost, surge, XP), anvil `combine`/`combine_preview`/`combine_cost`, `glint`,
  `opens_at`, tooltip lines, and the `Enchanting` skill (XP on `Profile::enchanting`).
- `Gear::enchants`; saves write them as one extra word on gear lines, plus `enchanting <xp>`.
- Stats: `Ward`, `FallGuard` (Body group, caps 60/80, icons E027/E00E), `Source::Enchant` in parts, breakdown and
  totals; `stats::chat(stat)` gives a stat's chat colour. Chorus is read from the whole profile.
- `health::warded`, `health::fall_loss`; the app's fall damage now goes through `fall_loss` (one line in `frame.rs`).
- Hearthbook: Enchanting levels from its own XP (`hub::skills` now takes `&Profile`), XP bar, "Opens" line per level.
- Tooltip: enchant section under the stat rows (`Content::enchants`, painted in `hud_tip.rs`). Profile breakdown label
  "Enchants". Capture presets `hud_tip_enchant`, `hud_tip_enchant_helmet`.
- Design doc `docs/game/ENCHANTING.md`; decision `memory/decisions/2026-12-12-enchanting.md`.

- Redesign from Nate's reference: centred chip block (caps names, rarity-coloured level badges by share of peak),
  Gilded names light purple and listed first, wider plate at 4+ enchants, Shift lists effects with icons
  (`hud_tip_rich`). Setting `roman_numerals` (Interface tab) switches V / 5. Non-whole stat parts show one decimal.

## Verified (and how)
- `cargo test --release -p orvale_core -p orvale_game -p terrane_core --no-default-features`: 1,278 passed, 0 failed
  (17 new tests across enchant, health, codec, skills). Boundary guard passes.
- `cargo build --release -p orvale_game` builds with 0 warnings.
- Headless captures (lavapipe, Linux): both tooltip presets look right; `/mnt/project-files/enchants/`.

## Not verified
- Not seen on a real GPU or in a live session. No table or anvil UI yet, so enchants can only be set by code and the
  capture demo until that thread wires the calls.
- Fall Guard and Ward are tested in `health` but no live fall was played.

## Next
- Table/anvil thread: wire the modals to the hooks in `docs/game/ENCHANTING.md`.
- Enchant apply burst once `terrane_core::particles` is on main; sound event for apply (sound thread).
- Enchanted books; Tidecall when a fishing rod exists; balance pass on the numbers.

## Follow-up (pixel badges and /enchant)
- Made: level badge numerals in Micro 5 (`look::number_font`); `roman()` covers any level (CCLV); `/enchant <enchant> [level]`
  and `/enchant clear` on the held gear via `enchant::force` (any level 0-255, off fit, no clash rules); suggestions show
  fit and max. Script `chat_enchant.input`.
- Verified: orvale_core lib tests (865 pass), boundaries, headless captures (badges, suggestions, Keenedge XL tooltip).
- Not verified: real GPU look of the pixel badges.
