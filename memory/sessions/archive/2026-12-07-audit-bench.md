# Session: audit PC benches (7 Dec 2026)

## Made
- Added PC bench numbers to `docs/audits/AUDIT_2026-12-07.md`, section 4: sound prewarm on and off (median 779 vs 781 ms
  to first frame, ranges overlap, no measurable startup change). Ring copy not measured.

## Verified (and how)
- Bench run on DESKTOP-2F4Q150 at origin/main 93cb332, headless capture, frame log startup line, three launches each.
  Logs in /mnt/project-files/audit/.

## Not verified
- Ring frame cost: capture mode wrote no frame-stat lines during a seed switch. Left for the seed-switch thread's
  per-chunk log (TERRANE_CHUNK_LOG).
- Prewarm effect on first play latency: not measured.

## Next
- Ring cost: use TERRANE_CHUNK_LOG when that lands.
- Slot and face painters: no safe change; see the audit doc.
