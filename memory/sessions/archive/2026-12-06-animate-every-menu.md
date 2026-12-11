# 6 Dec 2026: Animate every menu tile and text

## Made
- `crates/terrane_ui/src/reveal.rs` (new, no game names): `Beat`, `beat`, `Cascade` (clamps past its count),
  `element` (visual rise plus painter fade, layout unchanged), `words` (one word at a time). Decision:
  `memory/decisions/2026/2026-12-06-menu-reveals.md`.
- Hearthbook main: the profile slot, the 14 tiles and the Hearth ring each come in on the cascade; the header title by
  word; the icon, chips and rule draw in. Opening sets the page slide to 0 with no sideways shift, so the tiles rise in.
- Hearthbook subpages: banner, every slot, note, header, the Storage bag body as one element. Skill track: each level
  tile and its caption.
- Pause, seed, time and season pages: header, each chip, each button, labels, captions on their own beats (keyed to the
  morph layer through `Menu::page_reveal`).
- Options: the header, each rail tab and Back, every row of each tab (`Rows` helper). Choosing a tab rewinds
  `Menu::tab_reveal` (`set_tab`), so its rows come in again. Frames are requested only while it moves.
- Title: the three buttons come in after the subtitle, on the intro clock (`BUTTONS_START`, `BUTTONS_TIME`).
- Versions card: heading, version block, each note, count, the steps and Back.
- Pack: the title and the Gear and Crafting labels reveal by word as the Pack opens.

## Verified
- `cargo fmt --all -- --check` clean.
- `cargo test -p terrane_ui -p orvale_game -p terrane_app` pass (terrane_app 163, 3 ignored; new reveal tests).
- `cargo test -p terrane_core --test boundaries` passes (reveal.rs names no game word).
- Headless capture on Linux (Xvfb with Mesa lavapipe), debug build: `hub` at rest, `hub+open40` and `hub+open70`
  (tiles cascade in, later ones still faded), `hub_recipes+slide30` (page cascade), `pause`, `options`,
  `options_sound`, `seed`, `title`, and `pause` mid-morph at 0.12 s (matches the baseline frame's gating).
- Baseline comparison: built `origin/main` in a worktree and captured the same mid-morph pause frame.

## Not verified
- Motion as a person sees it: captures are stills. I did not watch the cascades play, and the feel (durations, rise
  size, stagger gap) is untested by eye.
- Windows and macOS builds: built and tested on Linux only. CI runs both.
- GPU-only behaviour: glass and blur were in the captures only through lavapipe. The PC run after merge should look at
  glass menus mid-open.
- The options tab reveal cannot be captured (captures pose it at rest).

## Next
- Nate to watch the Hearthbook open, a page change and an options tab change on the PC, and say if the rise is too
  much or the stagger too slow.
- Hover and press states of the reveal are not tuned: a tile hovered mid-rise moves its hit area with the rise.
