# 2026-12-19 Title stage pitch cap
## Made
- `MAX_DOWN` 0.05 rad (~2.9 deg): the stage look point is raised so the camera never looks further down than that; heights unchanged. Height changes had not moved the look on the PC, so the framing changed.
## Verified (how)
- `cargo test -p orvale_core --lib title_stage` (adds a pitch bound); `cargo check -p terrane_app`.
## Not verified
- PC lap: sky band, sun, horizon; whether the island still sits well in the frame behind the menu.
## Next
- Tune MAX_DOWN (0.05) from the capture.
