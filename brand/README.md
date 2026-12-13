# Orvale brand

Brand assets for the game Orvale. Engine code and engine docs do not use this folder (see `docs/engine/BOUNDARY.md`).

## Folders

| Folder | What is in it |
| --- | --- |
| `logo/` | The cairn mark, wordmark and the two lockups, as SVG sources and PNG exports. `build_logo.py` makes them all. Rules: `logo/README.md`. |
| `icon/` | The app icon (Glow Steel, picked 8 Dec 2026), its PNG sizes, the Windows `.ico` and the macOS `.icns`. |
| `boards/` | The brand boards: `Orvale-look.dc.html` (the look), `Terrane.dc.html` (the engine's own board, kept here for reference only), and the before and after and rustic PNGs. |
| `ui-mockups/` | Four UI mockups (title, HUD, map and journal, settings) on a canvas. Open the `.dc.html` files through that canvas. |

## Where each logo goes

- Title screen: the stacked lockup.
- Pause menu and launcher: the horizontal lockup.
- The app icon goes on the Windows executable, the shortcut, the taskbar and the Mac dock.

These placements are Nate's (3 Dec 2026). Change them only on his word.

## The look

The look is the "Orvale look" (it was called Farcairn until 30 Nov 2026; do not use the old name in new text). The
colours, type sizes, control rules and motion values are in `docs/game/ORVALE_LOOK.md`, and the values live in
`crates/orvale_shell/src/theme.rs`. If the two disagree, fix both.

- Sunset palette. Blue-purple shade, never black.
- Type: Marcellus for titles, buttons and labels; Spectral for body text. Both are bundled under the SIL OFL.
- Flat colour. No image textures. Block faces in the world are pixel art made in code.
- Reference clips from other games are for mood and technique only. Never copy their assets, and never commit them.

## Rebuild

    python3 brand/logo/build_logo.py

This rewrites the logo and icon files, the in-game icon bytes and the review sheet. Run it, then check `git status`.

## Used by code

- `crates/orvale_shell/src/theme.rs` and `crates/terrane_app/src/menu/look.rs`: the cairn drawn in code (the in-game mark).
- `crates/orvale_shell/src/icon.rs` and `crates/orvale_shell/assets/icon/`: the in-game window icon.
- `crates/orvale_game/build.rs` and `crates/orvale_launcher/build.rs`: embed `brand/icon/orvale.ico` in the Windows executables.
- `tools/make_shortcut.ps1`: the shortcut icon, `brand/icon/orvale.ico`.

If you move or rename a file in this folder, update every path above in the same PR.
