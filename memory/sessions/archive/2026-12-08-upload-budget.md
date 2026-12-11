# 2026-12-08 Time-budgeted mesh uploads

## Made
- Receive loop in `app/frame.rs`: 48 messages minimum per frame, then more while under 4 ms is spent, up to 1024.
- Audit page updated (item 2 not reproduced: `ring_keep` already resolves overlap; item 3 fixed).

## Verified (and how)
- `cargo check` and `cargo test -p terrane_app`. Teleport script on seed 7 under lavapipe: sea loaded by the 2 s shot (`/mnt/project-files/render-audit/budget_check.png`).

## Not verified
- Frame pacing on the PC GPU: a 4 ms budget could cost a visible hitch. Needs `stream_teleport`, `stream_fly_up` and a frame log.

## Next
- If the PC shows hitches, lower `UPLOAD_BUDGET_SECS`. Then crossfade check on a walked-in view.
