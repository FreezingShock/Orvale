# 2026-12-13 Long-play run 3
## Made
Fringe log quiet (TERRANE_FRINGE_LOG=1), old collision table freed on another thread at a seed switch, more switch marks, audit page.
## Verified (and how)
Read run-3 logs; cloud seed-switch run prints the new marks; builds.
## Not verified
That the collision drop was the 60 to 280 ms; reserve slack fix; fringe size.
## Next
PC: long script with chunk log (marks), then TERRANE_AB_MEMORY=usage A/B on gpu_reserved_mb.
