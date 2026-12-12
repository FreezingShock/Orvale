# 2026-12-12 Chakra Petch tooltip body font

## Made
- Nate picked Chakra Petch (option 5 of 7 in the mockup) for tooltip body text. Name stays Marcellus, numerals stay Micro 5.
- Added ChakraPetch-Regular/SemiBold (OFL 1.1, from google/fonts) and OFL-ChakraPetch.txt to `orvale_core/assets/fonts`.
- New font families "tip" and "tip-bold" (Spectral as glyph fallback) in `menu/look.rs`; `hud::tip_body` / `hud::tip_bold`.
- Item tooltip files (`hud_tip*.rs`) import those instead of `body` / `body_bold`. Nothing else in the UI changes.

## Verified (and how)
- `cargo build --release -p orvale_game` passes on Linux.
- Headless lavapipe captures (`hud_tip_sword` with TERRANE_TIP_DEMO=3, `hud_tip_gear`): body text, ability text and lore render in Chakra Petch.

## Not verified
- Not seen on a real GPU or on Mac/Windows. No tests run (`cargo test` not run). No before/after pixel diff.
- Stat row names (for example "Strength") still look like Marcellus; they come from the shared stat row helper, not changed here.
- Credits screen text still names only Marcellus and Spectral.

## Next
- Decide whether stat row names and Hearthbook/label tips also move to Chakra Petch.
- Add Chakra Petch to the credits line.
