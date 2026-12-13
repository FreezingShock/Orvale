# Block info panel (11 Dec 2026)

## Made
- Top-middle block info panel (WAILA-style): block icon (world art via `hud::model`), name (Marcellus), lowest
  suitable tool icon in a well, and Nate's check/cross glyph (2714/2716), lock (E066) for unbreakable. No second
  line: Nate asked for the name only (15:36 UTC).
- Rules and timeline in `orvale_core/src/block_info.rs` (need, suits, tool_key, Track with open/change/mark/close
  and a 0.22 s grace); drawing in `orvale_game/src/block_info.rs`. Engine hooks `Game::block_aimed`,
  `block_info_preset`, `block_info_ui`; aim is sent only when no menu, Pack, chat or F1.
- Steps below the biome card while it shows, hides while an unlock card is up.
- Presets `block_info`, `_ok`, `_open`, `_change`, `_mark`, `_close`, `_hand`, `_biome`; script
  `docs/workflow/input-scripts/block_info.input`.

## Verified (and how)
- `cargo test -p orvale_core block_info` (3 tests). Headless lavapipe captures of all presets and the script run
  (frames in /mnt/project-files/block-info-hud/). Nate approved the look.

## Not verified
- Real GPU, and the motion feel at full frame rate (software frames were too slow to catch mid-animation live).

## Next
- PC GPU check of presets and script. Swap the tool item icon for a pickaxe glyph if Nate's glyph set gets one.
