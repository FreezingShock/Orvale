# 2026-12-04: Pause chips, white text and gap

**Changed**
- `crates/terrane_app/src/menu/pause.rs`: every chip's text is white (`CHIP_INK`, `[0xFF, 0xFF, 0xFF]`) in all colour families, including the Seed chip. The plates keep their families. The hard text shadow is unchanged.
- Gap between the chip row and Resume: `SPACE_SECTION` (40) to `SPACE_L` (24), one step larger than the 16 gap between buttons.

**Verified**
- `cargo build -p terrane_app`, `cargo fmt --all -- --check`, `cargo test -p terrane_app` (76 passed).
- Capture `pause_menu` in glass and stone, and `time` in glass. Checked the glass and time frames by eye: white text, gap reads even with the buttons.

**Not verified**
- Windows and macOS builds (CI checks them). The PC GPU look is not checked.
- The stone capture was taken before the gap change; the stone gap has not been recaptured.
