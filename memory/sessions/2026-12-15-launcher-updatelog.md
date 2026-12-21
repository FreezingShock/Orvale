# 2026-12-15 Launcher update log overhaul

## Made
- Update log list now fills the panel to its bottom edge (scroll height = panel height minus caption) and follows window size.
- Release header rebuilt: whole row is the click target, row height fixed (68), glyph and text centred on it. Arrow rests at the row's middle when closed, then turns and slides up to the title line as it opens.
- Icons replaced by Orvale glyphs (new `orvale_shell::glyph_set`, data moved out of `orvale_core::glyphs`, re-exported), drawn in palette colours with the hard shadow. Release names are game materials (12, picked by a fixed scramble of the minor version; v0.28 stays Lantern). Same glyphs on the game's Versions screen.
- Capture hook ORVALE_LAUNCHER_OPEN=updates.

## Verified (and how)
- orvale_shell tests, boundary guard; launcher built and captured under Xvfb (1100x760, 1500x1000): /mnt/project-files/launcher-updatelog/.

## Not verified
- orvale_game compile (no ALSA in cloud; CI), a real GPU look, the closed-row arrow animation on screen, Windows window start.

## Next
- Nate to look at the glyph choices per material on the PC.
