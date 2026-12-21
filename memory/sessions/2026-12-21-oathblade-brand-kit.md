# Oathblade brand kit

## Made
- `brand/`: new titles, emblem, app icon (with small drawing), cairn, banner, `STYLE.md`, generator rewritten.
- The underline is the R's tail joined with `skia-pathops`; other letters are the font's plain capitals.
- App icons (`.ico`, `.icns`, in-game RGBA) are already the new art.

## Verified
- Rendered with cairosvg and looked at: wide and stacked titles, small widths, icon sizes, cairn.

## Not verified
- Icons on a real Windows taskbar or Mac dock. No Rust build: only the icon bytes changed under `crates/`.

## Next
- Launcher, title, pause and loading screens (branding thread). In-game menus, website and installer pictures
  belong to their own threads and build from `brand/STYLE.md`.
