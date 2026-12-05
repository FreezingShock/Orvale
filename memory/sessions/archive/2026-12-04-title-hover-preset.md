# 2026-12-04: Title hover capture preset

**Changed**
- `title+hover` (any preset with `hover` in its name): the Options button on the title is held in its hover state, so the hover pose can be captured without a pointer. `Menu::hover_button` is set from the preset in `app/frame.rs`; `menu/title.rs` passes `State::Hover` to that button.

**Verified**
- `cargo test -p terrane_app` (95 passed). Capture `title+hover+glass`: the Options icon sits clear of the hover rules, and the rules start after it.

**Not verified**
- The stone theme's hover pose and the PC GPU look.
