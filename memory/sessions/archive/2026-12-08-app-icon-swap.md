# App icon swap to Glow Steel (8 Dec 2026)

## Made
- Ran an icon round for Nate: five concepts (bevelled O with a sword threaded through it), three refinements, then the Glow Steel pick.
- Concept 5 (Glow Steel) is now the app icon: plum O, cream blade, sunset gradient. Replaces the cairn icon in the game, launcher and taskbar.
- `brand/logo/build_logo.py` rebuilds the icon from the committed 1024 px master instead of drawing the old cairn SVG. The stale `orvale-icon.svg` is removed.

## Verified (and how)
- Rebuilt output matches the committed icon files byte for byte (`python3 brand/logo/build_logo.py`, then `git status`).
- Contact sheet and blade/O separation checked by eye on the 1024 master and the 256 px preview.

## Not verified
- Not seen on the Windows PC (exe icon, taskbar, shortcut from `tools/make_shortcut.ps1`) or on the Mac dock.
- The in-game 256 px RGBA was regenerated; not seen running.
- The 16 and 24 px sizes are smooth downscales, not hand-tuned, so they may look soft.

## Next
- Nate to check the icon on both machines after merge.
- Hand-tune 16 and 24 px if the soft downscale reads poorly.
