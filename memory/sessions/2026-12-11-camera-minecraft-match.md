# 2026-12-11 Camera matched to Minecraft (first pass)

## Made
- Third and front view: distance 4.0 (was 4.2, 5.0 at speed), camera on the centre line (shoulder 0.55 to 0), pivot at eye height 1.62 (was 1.55), pitch limit 89 degrees (was 86).
## Verified
- `cargo test -p terrane_core camera` passes (6 tests).
## Not verified
- terrane_app not compiled here (alsa-sys needs system libs); constants only. Nothing seen running; no captures.
## Next
- Look up exact Minecraft values, captures per view, scripted view switching, held-item and aim checks per view, audit transitions.
