# 2026-12-03: chat line baseline

## Made
- `crates/terrane_app/src/chat.rs`: the tag (SYSTEM, COMMAND, ERROR, YOU) and the message are now separate
  galleys, each with its own font size, placed by their first glyph baseline so they share one line.
- The plate is centred on the cap band of the message (CAP_RATIO 0.66 of 16 pt), with the same padding above
  and below the letters (PAD_Y 5 pt). Descenders hang into the bottom padding.
- Imports: `Galley` added, unused `LayoutJob`/`TextFormat` removed.

## Why
Nate's screenshot showed the tag higher than the message text and the text off-centre in its plate. egui lays
a mixed-size block out top-aligned in one row, so the smaller tag rose. Measuring each galley's first baseline
(`Glyph.pos.y`) fixes it.

## Verified
- `cargo fmt`, `cargo check -p terrane_app`, `cargo build --release -p terrane_app`: clean, apart from the
  existing `blade` dead-code warning in `orvale/src/sprites.rs`.
- `cargo test --release -p terrane_core --lib` 86 passed; `-p orvale --lib` 96 passed.
- Capture presets `chat_lines` and `chat_box` under `xvfb-run` on Linux. `chat_lines` checked by eye at 2x zoom:
  tag and message share a baseline, plate padding looks even.
- Captures copied to `/mnt/project-files/chat-command-box/`.

## Not verified
- Not seen on Nate's Windows PC (DPI and glyph rounding may differ) or on the Mac.

## Next
- PC capture of `chat_lines` and `chat_box` on Windows and Mac, and a play-test of the box keys.
