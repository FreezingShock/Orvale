# 2026-12-15 Collection level-up card redesign

## Made
- Mocked three animated options, then a merged one on Nate's picks (artifact, `/mnt/project-files/collection-toast/`).
- `orvale_core::tier_card`: `Buff` gains `before`, `code` (attribute glyph), `xp`; collection rows carry totals before and after; a Hearth XP row is appended; accent is gold; `STAGGER` 0.30.
- Follow-up (15 Dec, Nate): the bobbing up arrow is green (`Chat::Green`) instead of the attribute colour.
- `orvale_game::tier_card`: centred layout, serif words with pixel values, shared divider (`hud_tip_bar::divider` now `pub(crate)`), bobbing arrow, centred recipe row. New preset `tier_card_first`. Test for totals.
- Docs: `docs/game/TOASTS.md`; decision file in this PR.

## Verified
- `cargo test -p terrane_core` and `-p orvale_core tier_card` pass; game builds in release.
- Headless captures (lavapipe) of every stage in `/mnt/project-files/collection-toast/after/`: wind, open, rows, settled, exit, iron, first, beast.

## Not verified
- Real GPU look, timing and the Mac. Breaking Power's dark green is low contrast on the plate (attribute colour, left as is). The Bestiary card uses the same layout (its rows show gains only); Nate has not seen it. Window-less capture shows no sound.

## Next
- PC GPU look pass on `tier_card*` presets. Ask Nate about a per-row tick sound and hold time.
