# 2026-12-12 Lighting and colour audit

## Made
- docs/audits/AUDIT_LIGHTING_2026-12-12.md and its index line. Docs only.

## Verified (and how)
- 52 headless lavapipe captures (4 scenes x times, seasons, weather) and a pixel scan: no pure black, no clipping beyond 0.7%, no banding seen.
- Built main plus the open weather PR #1123 locally (not pushed) to capture rain, storm and snow.

## Not verified
- Real GPU, other seeds and biomes, leaf and grass colour at block level.

## Next
- Nate picks from the five choices in the audit; then small look PRs with before and after.
- Weather PR #1123 conflicts with main in frame.rs (keep both blocks).
