# Session: retrospective for move_after_menus (8 Dec 2026)

## Made
- Two lessons in `docs/pitfalls/items-and-recipes.md` (frame-count walks; Escape left the Hearthbook flag set).
- `docs/workflow/scripted-input.md`: walks use `wait_ms`; Linux build packages listed (ALSA, xkb, xvfb).

## Verified (and how)
- Docs only. `sh tools/check_drift.sh` lists findings (farcairn in ORVALE_LOOK, two painter hits) that this PR does not touch.

## Not verified
- The PC GPU check (in the batch, not run here).

## Next
- Consider a drift check that flags `wait N` in scripts with `expect moved`.
