# Brand folder overhaul (9 Dec 2026)

## Made
- `brand/boards/` now holds the two `.dc.html` boards and the two look PNGs. They were loose in `brand/`.
- New `brand/README.md`: the brand guide. Folders, logo placements (Nate's, 3 Dec), the look pointer, code paths, rebuild.
- `brand/logo/README.md` rewritten. Its "Not yet wired in" section was stale: the Windows icon is embedded by both `build.rs` files.
- `brand/logo/build_logo.py`: removed dead code for the old cairn icon (`icon_svg`, `_octagon`, `icon_svg_for`, `write_ico`) and the unused `struct` import. The review sheet's app icon label now says Glow Steel (picked 8 Dec), not "one family with the mark".
- Doc paths updated to `brand/boards/` in `docs/game/ORVALE_LOOK.md`, `docs/game/GAME.md`, `docs/REFERENCE.md`, `docs/kb/tooling/ci-tools-and-env.md`, `README.md`.

## Verified (and how)
- `python3 brand/logo/build_logo.py` rebuilt every file. Before the label change, a rebuild left `git status` clean, so the script still matches the committed outputs.
- The icon master `brand/icon/png/orvale-icon-1024.png` is byte-identical before and after.
- Before/after previews are in /mnt/project-files/brand-overhaul/ (CHANGES.txt lists each move).

## Not verified
- No Rust build run: no Rust source changed. The `include` and `build.rs` paths point at files that did not move.
- The app icon has not been seen on the Windows taskbar, shortcut or the Mac dock.
- 16 and 24 px icon sizes are not hand-tuned.

## Decisions
- Kept Glow Steel as the app icon (Nate's 8 Dec pick). The cairn stays the in-game mark.
- `boards/Terrane.dc.html` stays under `brand/` as a reference board. Engine docs do not link it.
- No image assets were deleted: each one is referenced by docs or the build script.

## Next
- Nate to decide whether the Terrane board belongs in `docs/engine/` instead.
- Hand-tune the 16 and 24 px icon if it reads soft on the PC.
