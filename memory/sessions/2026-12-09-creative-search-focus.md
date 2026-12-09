# Creative search: focus on open, bevel style, tab clicks (9 Dec 2026)

## Made
- The creative window's search box takes the keyboard while the window is open, so typing goes straight in (`menu/creative.rs` `show`). It asks for focus each frame the window has none. One request on the opening frame did not stick in the headless run.
- Opening the window clears the search (`hud/mod.rs` `open_creative`), so an empty search and the Pack key close it.
- The search box is a chamfered plate with a 1px outline, using `plate::fill_bevel` and `plate::stroke_bevel` with the tabs' cut (`TAB_CUT`). No new painter.
- Category tab clicks: the press is armed on the tab under the pointer and the release decides (`tab_click`). The old path used egui's own click, which sometimes dropped a click on a tab. Hover and the tooltip are unchanged.
- Scripted-input additions: `expect creative tab <n>`, `expect creative search [text]`, `menu type <text>` (egui text into the focused field, via `inject_text` on the UI bridge).
- Scripts: `creative_tabs_all.input` (clicks all 8 tabs, checks each), `creative_search_focus.input` (typing without a click, Escape and the empty-search Pack key still close).

## Verified (and how)
- Headless Linux (xvfb-run, lavapipe), 1280x800 screen, 1280x720 window:
  - `creative_tabs_all.input`: 11 of 11 PASS after the fix. Before the fix, clicks on Blocks, Decor or Tools were lost in most runs (report shows FAIL on tabs 1 to 7).
  - `creative_search_focus.input`: all checks PASS after the fix.
  - `creative_tabs.input`, `creative_first_open.input`: PASS.
- `cargo test --release -p terrane_core`: 260 passed. `-p terrane_app -p orvale_game`: all passed.
- `cargo fmt --all -- --check`: clean.
- Before/after search box shots: /mnt/project-files/creative-search/.

## Not verified
- `creative_menu.input` fails on unmodified origin/main in this headless run too (acacia_log counts 0 where 99 and 198 are expected). It is not caused by this change. Cause not found.
- `keybinds_rebind_check.input` failed 3 of 11 on this branch (Walk forward clicks at y 244). A clean origin/main run was started to compare; see the PR notes.
- GPU-only behaviour: not checked on the PC. The search and tab changes are UI only, so a PC run is still pending.
- Root cause of the lost tab click is not fully proven. The fix removes egui's press-and-release pairing from the tab click. The debug trace showed a press with the pointer over a tab, and a release over the same tab, that egui did not turn into a click.

## Next
- PC check of the tabs and the search box after merge (GPU check pending).
- If the lost-click pattern shows on other egui buttons, use the same press-armed pattern, or find the widget that takes the press.
- `creative_menu.input` needs its own look: the hotbar place click does not take in headless.
