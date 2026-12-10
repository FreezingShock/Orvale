# Tooltip progress bar helper (10 Dec 2026)

## Made
- `orvale_game/src/hud_tip_bar.rs`: `tip_progress(p, ctx, id, at, width, &TipBar) -> height`, `tip_progress_height(&TipBar)`, `commas`, `compact`. Beveled trapezoid track, label plate, chain-link divider, optional `Progress: N%` line, Micro 5 numbers, eased fill and count-up when the tip opens (restarts when `id` is drawn after a 0.25 s gap).
- `terrane_app::hud::TipBar` (plain data) and `LabelTip.bar`; preset `hud_tip_bar` (Demo::TipBar).

## Verified
- Builds on Linux; unit test for number formats; headless lavapipe capture of the settled bar (captures show k=1 on purpose).

## Not verified
- The hover animation running live (no pointer in a capture); real GPU look.

## Next
- Collections thread calls `tip_progress` from its slot tooltip. Item tooltips (`Content`) have no bar field yet.
