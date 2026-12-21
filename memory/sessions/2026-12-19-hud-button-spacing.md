# HUD bottom-right button spacing (19 Dec)
## Made
- Six plates now 40 wide with a gap of one fifth of a plate (8); glyph well shrink 4 (28 glyph, 2 air all round).
- New `plate::key_cap_max`: long key labels shrink to fit plate + gap - 4, so caps never overlap neighbours.
- `hud/hide.rs` slid only 4 of the 6 buttons; now 6.
## Verified
- Nothing compiled locally (no alsa headers in the cloud box). CI only.
## Not verified
- Look on a real GPU; the row is 28 wider than before (left edge about 976 on 1280), so check it against the XP panel.
## Next
- Screenshot check on PC or Mac.
