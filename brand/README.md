# Orvale brand

Brand assets for the game Orvale. Engine code and engine docs do not use this folder (see `docs/engine/BOUNDARY.md`).

The look of the brand is **Oathblade** (Nate, 21 December 2026). Read `STYLE.md` before drawing anything with it.

## Folders

| Folder | What is in it |
| --- | --- |
| `STYLE.md` | Colours, metal, strokes, corners, ornament, and which file goes where. |
| `logo/` | Titles, emblem, icon and cairn as SVG, with PNG exports. `build_logo.py` and `art.py` draw them all. |
| `icon/` | The app icon (O and sword), its PNG sizes, the Windows `.ico` and the macOS `.icns`. |
| `banner/` | The mountain banner without lettering. |
| `fonts/` | Cinzel Decorative Black (SIL OFL), used only to build the titles. |
| `boards/` | Earlier brand boards: `Orvale-look.dc.html` (the in-game look), `Terrane.dc.html` (the engine's board) and the older PNGs. |
| `ui-mockups/` | Four UI mockups on a canvas. |

## Where each logo goes

- Title screen: the stacked title.
- Pause menu and launcher: the wide title.
- The app icon goes on the Windows executable, the shortcut, the taskbar and the Mac dock.

These placements are Nate's (3 December 2026). Change them only on his word.

## Rebuild

    python3 brand/logo/build_logo.py

Needs `fonttools`, `skia-pathops`, `cairosvg` and `Pillow`. It rewrites the logo and icon files and the in-game
icon bytes. A rebuild with no script change leaves `git status` clean. Run it, then check `git status`.

## Used by code

- `crates/orvale_shell/src/theme.rs` and `crates/terrane_app/src/menu/look.rs`: the old cairn drawn in code, until the title and pause screens move to the new titles.
- `crates/orvale_shell/src/icon.rs` and `crates/orvale_shell/assets/icon/`: the in-game window icon.
- `crates/orvale_game/build.rs` and `crates/orvale_launcher/build.rs`: embed `brand/icon/orvale.ico` in the Windows executables.
- `tools/make_shortcut.ps1`: the shortcut icon, `brand/icon/orvale.ico`.

If you move or rename a file in this folder, update every path above in the same PR.
