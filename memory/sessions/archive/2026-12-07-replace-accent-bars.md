# Session 2026-12-07: replace the one-sided left accent bars

Thread: "Replace the left accent bars in menus" (Nate's "get rid of these ai eyebrows").

## Made
- Options side-rail tab (`widgets::tab`): the gold left stripe is gone. The selected tab now has a gold diamond
  by its label and a gold foot rule that fades to the right.
- Hearthbook tooltip (`book::tooltip`): the orange left bar is removed. The tooltip's bevelled border in its hue carries the accent.
- Stats sidebar active row (`character.rs`): the 3 px left bar is now a 1 px gold foot rule across the row.
- New shared ornament `plate::diamond`. `look::clip_left` was only used by the old tab stripe, so it is removed.
- Slot edge (Hearthbook slot, `book.rs` slot face): checked, not changed. It is a uniform bevel with a lit top line and a
  shaded foot, not a one-sided stripe.
- Scripted run `docs/workflow/input-scripts/hub_tooltip_skills.input`: presses Play, opens M and hovers the Skills slot.

## Verified (and how)
- `cargo check --release -p orvale_game -p terrane_app --locked` passes on Linux with ALSA installed (warnings unchanged from main).
- `cargo fmt --all -- --check` passes. `cargo test --release -p terrane_core --locked`: 282 passed, 0 failed.
- Headless captures under Xvfb with software Vulkan (`TERRANE_CAPTURE=preset:options_sound,options,button_tooltip,button_sidebar,hud_pack,hud_book`),
  before and after. Scripted hover (`TERRANE_INPUT`) before and after. Shots are in /mnt/project-files/no-eyebrows/{before,after}/.
  Looked at: the Options SOUND tab, the Hearthbook Skills tooltip, the stats sidebar and the Pack.

## Not verified
- Not seen on a real GPU or on Windows and macOS. CI checks the build only. The GPU check runs the presets on the PC after merge.
- Clippy not run.
- Pack: no one-sided bar was found in `hud/pack.rs`. Its top-left ember tick is a corner mark, left in place.

## Next
- Nate to judge the diamond size on the Options tab on the PC. It is 3.5 px from centre.
- If he wants the Hearthbook tooltip to carry a mark too, a short underline under the title is the next option. It is not done here.
