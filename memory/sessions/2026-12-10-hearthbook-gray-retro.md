# Session: Hearthbook gray overlay retro (10 Dec 2026)

## Made
- Retro for #551 (glass fade, merged as 610d73f). Two lessons added with `tools/lesson.sh`: one to `docs/pitfalls/look-and-rendering.md` (layer opacity fades only the tint), one to `PITFALLS.md` (local branch name differs from the push target; stray branch `hearthbook-gray-overlay` left on origin).
- Checked the coordinator's sweep: #625 (Escape clears the book flag) and #635 (Pack area stealing clicks) are merged and cover other triggers. #889 (Pack rewrite) is open and blocked on checks; it touches the Pack, not a confirmed gray fix.

## Verified (and how)
- `sh tools/lesson.sh` added both lines (output shown in the run). `tools/check_drift.sh` reports one problem, `painter crates/orvale_game/src/menu/book.rs:tooltip`, in a file this thread did not change; not fixed here.

## Not verified
- The gray on Nate's PC. The coordinator queued a timed open-from-play GPU capture; the result has not come back to this thread.
- Whether #889 already changes the blur path in glass.rs.

## Next
- When the GPU capture reports: resolve if clean, or reopen the fade if the gray lingers.
- Nathan to delete the stray remote branch `hearthbook-gray-overlay` by hand (the proxy refuses Claude's delete).
