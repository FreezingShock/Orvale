# Session: stone button hover label (4 Dec 2026)

## Made

- `crates/terrane_app/src/menu/widgets.rs`: the stone button label now eases from cream to ember with the hover amount.
  Before, both branches of the label colour were the cream word colour, so the label never turned orange, though the
  comment and the 4 Dec hover spec say it should. Primary buttons are unchanged.

## Verified

- Built `orvale_game` and `orvale_launcher` (release, Linux).
- Headless capture of the `gallery` preset (Linux, Xvfb with software Vulkan, `captures/gallery.png`). The "Stone, Hover"
  RESUME label is orange; "Stone, Rest" stays cream and "Stone, Press" is unchanged.
- `cargo fmt --all -- --check`: clean.

## Not verified

- Not seen on the PC's GPU. The PC should run the `gallery` preset after merge and confirm the label.
- Not checked on Windows or macOS.

## Next

- The PC runs `gallery` after merge. If the orange is too strong against the stone face, tune `theme::EMBER` in the
  `_` arm (the one place this rule lives).
