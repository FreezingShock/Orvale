# 2026-12-04: One glass sheet in a morph, and the G switcher's close

**Changed**
- `crates/terrane_app/src/menu/liquid.rs`: a morph draws one glass sheet. While pages morph, the sheet moves from the last settled sheet's rect to the new page's rect, so its blur moves with it. The page that is leaving draws no glass, and the new page's small glass (buttons, bars, tabs) waits until the morph is 60% done. Outside a morph nothing changes.
- `crates/terrane_app/src/menu/pause.rs`: `show` works out the morph progress from the two pages' weights. The leaving page's content fades in the first half of the morph. The new page's content and its tint come in after that.
- `crates/terrane_app/src/app/switcher.rs`: the G switcher's glass drops once its panel is nearly gone (opacity under 0.02), and its tint fades with its content. The HUD keeps asking for frames while the panel is opening or closing, so a close finishes on time. A test checks that a closed switcher is gone within half a second.

**Verified**
- `cargo fmt --check`, `cargo build -p terrane_app`, `cargo test -p terrane_app` (95 passed, including the new switcher close test), and `cargo test -p terrane_core --test boundaries` on the merged main.
- Captures of the pause to Options morph at 0.05, 0.12 and 0.20 seconds (`TERRANE_MORPH_AT`, glass). Each frame shows one sheet. At 0.05 s the pause content is fading and the sheet is still at pause size; at 0.12 s the sheet is near Options size with Options content fading in; at 0.20 s Options is settled.

**Not verified**
- The PC GPU look. The capture frames are from Linux (llvmpipe), so blur and tint on the PC may differ.
- Stone theme: both panels still cross-fade with their own fills, since stone has no blur to double.
- Hub (Hearthbook) and the title-to-pause morph close paths: not captured here.
