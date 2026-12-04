# 2026-12-04: Title tagline and Versions text size

**Changed**
- `crates/terrane_app/src/menu/title.rs`: the tagline is 22 points (was 18, the body size). Its dark halo is now eight points round the text at full opacity (was five points at 90%).
- `crates/terrane_app/src/menu/versions.rs`: headline and note text use `SIZE_BUTTON` (20 points, was `SIZE_BODY`, 18).

**Why**
- The PC GPU capture of main (f65aa6c) showed the tagline small and low-contrast, and the Versions body text too small at 1280x720.

**Verified**
- `cargo fmt --check`, `cargo build -p terrane_app`, `cargo test -p terrane_app` (79 passed).
- Captures `title` and `versions` at 1280x720, checked by eye: the tagline reads clearly against the sky, and the Versions notes are larger and still scroll ("1 of 5", Older/Newer and Back stay on screen).

**Not verified**
- Windows and macOS builds (CI checks them). The PC GPU look of these two frames.
