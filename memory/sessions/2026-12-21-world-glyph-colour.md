# World glyph colour (21 Dec)
## Made
- `worlds.txt` gets a 10th column `hue` (index into `worlds::HUES`, the seven skill accents). Old lines default to a fixed hash of the id.
- New World screen: seven swatches, one auto-picked at random. World list: click a world's glyph tile to cycle its colour (saved at once). Launcher card shows the same colour.
## Verified
- `cargo test -p orvale_core save::worlds` passes (7 tests incl. new hue test); `cargo check -p orvale_launcher` passes.
## Not verified
- `orvale_game` was NOT compiled (no ALSA dev libs in this container) and nothing was seen running. CI and a real look needed.
## Next
- A proper picker popup on the list row if cycling feels too hidden.

## Follow-up (same day, Nate)
- Palette switched from the seven skill accents to the 16-colour chat palette (`orvale_shell::chat_palette`), minus Black (invisible on the dark tile): 15 hues. Same in launcher and game. Old saved indexes now map to different colours (saves don't matter).
- `orvale_game` still not compiled here; fifteen swatches at 22 px in a 540 panel not seen.
