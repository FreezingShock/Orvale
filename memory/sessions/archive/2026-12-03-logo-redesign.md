# Logo redesign: mark, wordmark, lockups and app icon

## What changed
- `brand/logo/`: SVG sources for the mark (16 and 8 grid), wordmark, stacked and horizontal lockups; PNG exports;
  `logo-options.png` review sheet; `README.md`; `build_logo.py`.
- `brand/icon/`: `orvale-icon.svg`, PNGs from 16 to 1024 px, `orvale.ico`, `orvale.icns`.
- No Rust code changed. The menus still draw their own mark; the menu thread drops these files in.

## Verified
- `python3 brand/logo/build_logo.py` runs and writes every file (cairosvg, fonttools, Pillow).
- The ICO opens in Pillow (largest 256 px). The ICNS opens (1024 px).
- The review sheet and the 1024 icon were viewed as rendered PNGs. Nothing was seen in the game or launcher.

## Not verified
- Not seen on Windows or macOS at real size, and not in the game or launcher.
- The Windows executable icon is not wired (needs a `build.rs` resource step).
- The ICNS was checked only for loading, not on a Mac.
