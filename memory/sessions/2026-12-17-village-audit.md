# 2026-12-17 Village audit (read-only)

## Made
- `crates/orvale_core/tests/village_audit.rs` (ignored test, run with `--ignored --nocapture`): generates the real chunks round the plaza for one seed per spawn biome plus seed 482 and lists panes beside doors, blocks on functional blocks, unsupported furniture, floating blocks, and the ground and leaf mix inside the village against the ring round it.
- Findings sent to the houses and layout threads (see the thread).

## Verified (and how)
- Ran on main 09319db: 9 seeds, same findings for every seed unless noted.

## Not verified
- Nothing seen in game; findings are block-level, some may be deliberate decor.

## Next
- Owners fix; re-run the audit after their PRs.
