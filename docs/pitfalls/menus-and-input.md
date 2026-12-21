# Pitfalls: menus, egui and scripted input

Read when you touch egui widgets, Hearthbook or HUD layout, or write a `TERRANE_INPUT` script
(`docs/workflow/scripted-input.md`). The always-read rules are in `PITFALLS.md`; menu looks are in
`docs/pitfalls/look-and-rendering.md`. Moved here from `PITFALLS.md` on 11 Dec 2026 (audit phase 5a).

## egui

- **An Area flag also changes its children.** #635 set `interactable(false)` on the Pack's egui Area to stop a gap click,
  and the bag rows under it ignored clicks. Change an Area's flags only with a script that clicks every row under it
  (`docs/workflow/input-scripts/inventory_rows.input`).
- **A plain button can lose its click.** egui paired the press and release on different widgets, so `clicked()` stayed
  false over the creative tabs (9 Dec). For a row whose clicks must not drop, arm on `primary_pressed` and decide on
  `primary_released` (`menu/creative.rs` `tab_click`).
- **A focus request must repeat.** Focus asked for only on the frame a window opened was gone the next frame (creative
  search, 9 Dec). Request focus each frame the window has none.
- **Enter drops focus on a single-line field.** The Options search lost focus on Enter with no hits (#872). Request focus
  again after Enter when there is nothing to act on.
- **A fixed grid that overflows drops items silently.** The attribute subpage broke out of its slot loop past the panel
  bottom, so the ninth stat vanished. Size the grid from the item count and check the capture shows every item.
- **Marcellus draws 1 as I and 0 as O.** "Made 1" read "Made I" on the recipe viewer. Draw numerals in Spectral.

## Scripted input

- **A script with no checks passes silently.** The GPU check read only the exit code; three creative scripts had stale
  coordinates. End every script with `expect` lines; the GPU check now fails a report with no PASS or FAIL line.
- **Clicks need the layout at the run's window size.** A keybind check clicked y 601 at 1280x720, which was the search box
  below the fold, and typed the binds into it. Scroll to the row, measure it in a shot, click the middle of the button.
- **Scripted `click` is lost on a slow frame.** egui ignores a press held over 0.8 s, and a lavapipe frame takes about that.
  Use `mouse move`, `wait 3`, `mouse down left`, `mouse up left`.
- **Lavapipe drops clicks.** Click scripts failed at 1 to 7 fps headless and passed alone and on the PC (10 Dec). A
  headless click FAIL is unproven until it reruns alone; then ask for a PC run.
- **Coordinates go stale.** Scripts standing at fixed spots broke when spawn and trees moved (`farming_till`,
  `pick_block`). Measure the spawn and the aimed block from the log line first.
- **Work out expected counts from the actions.** A script expected 8 items after two placements and a break; 7 was right.
  Write the sum in a comment.
- **A flight may cross no biome.** A 40 s flight stayed in one biome, so the shots proved nothing. Use `stand` to cross,
  and check the log for the biome before trusting a shot.
- **Hover-only states can be reached.** The Hearthbook attribute card shows only on hover; `profile_skill_tip.input`
  reaches it. Look in `docs/workflow/input-scripts/` before saying a state cannot be seen.

- **A scripted run kept the placed block from the last run.** The anvil placed in one input run was still in the world in the next (saves/ lives in the run's folder), so a script that expected to place it opened its menu on the first click (12 Dec). Instead: Delete the saves/ folder next to the run before a placement script, and put an expect aimed after the placement.

- **Creature time is capped per frame in headless runs.** At lavapipe's 1 to 2 fps, creatures get at most 0.25 s (6 ticks) a frame and a held W key moves the player under a block, so wait_ms and walking under-run (#1065, #1070). Instead: In creature scripts, wait in frames (wait 20 is about 5 s of creature time) and /tp instead of walking.

- **Input scripts click hard-coded pixels, and UI work moves them.** On 12 Dec 8 scripts failed on the PC checks with no game bug: the Hearthbook hub gained and lost tiles (Workbench 640,255 to 677,258; Talismans 565 to 603), the Pack's tab row gained a tab (Recipe Book button 866 to 755), the Recipe Book list reordered (Crafting Table before Plank, Iron Ingot to row 2), and a lab script lacked its '# env: TERRANE_*_LAB=1' line so the lab never existed (feet fell to y 144). Instead: A PR that moves a tile, tab or list slot reruns the scripts that click it (grep the old coordinates in docs/workflow/input-scripts). Give every lab script its '# env:' header. Keep a spawn-relative spot (sea column, map click) out of scripts, or rerun waterfind after a spawn change.

- **Merge main before touching footer_slots.** Bags and collections threads both edited book.rs footer code and the second PR conflicted on FootSlot variants. Instead: Merge fresh origin/main right before pushing any Hearthbook footer change and keep every FootSlot variant.

- **Check a 7x7 glyph at tile size.** The first page-swap glyph looked fine in the editor but overflowed or read thin at tile size; Nate called it weak. Instead: Render the glyph in a capture at real size, with the heads 5 tall, before committing.

- **Time an animation script in frames, on the fixed clock.** Shots of a 0.5 s flight missed it on a software GPU: at 1 fps a thrown item was picked up before the next check (#1830). Instead: Run with TERRANE_FIXED_CLOCK=1, wait in frames, and read times through clock_at, not started.elapsed().

- **A plain bind is dead while Ctrl is held.** Ctrl+Q read Ctrl inside the Drop action, but a bind with no modifier never fires with Ctrl down, so it did nothing (#1836). Instead: Give a modifier variant its own Map method (see drop_press) and test it through the Map.

- **Scripted gateway walk-ins can miss on a slow renderer.** thinway_garden.input conjured before the player landed, and at about 1 fps walking stepped over the 1-block gate (seen on lavapipe, 21 Dec). Instead: Wait in frames before conjure and `stand` inside the gate instead of walking.

- **Timed shots drift.** On the PC GPU each script shot stalls the game about 210 ms, so later timed shots of a popup miss its closing (21 Dec). Instead: One shot per popup, or raise a fresh popup for each closing shot.

- **A covered toast waits.** Toasts raised under a menu, the Pack or an unlock card used to expire unseen; a sample player's Hearth Level card can still hide them in scripts. Instead: The stack's wait() holds them; in scripts, wait about 20 s after start before raising popups.

- **Captures freeze the animation clock.** A preset put a card up and expected it to fold away; with the clock frozen the 0.2 s never passed, so the shot showed the old overlap (#1849). Instead: Pose the end state in the preset (queue it, or back-date its start), and test transitions in a core test.

- **Glass is not clipped by a scroll area.** Milestones drawn with panel_frame in the Updates list ran out under the panel and Back, because a glass sheet ignores the ui clip rect (21 Dec). Instead: Inside a scroll area draw flat fills, or intersect the sheet with ui.clip_rect().

- **Store a CollapsingState after toggle.** egui 0.38 show_body_unindented only stores a state that is part way, so toggle() on an open one was lost and the header did nothing. Instead: Call state.store(ctx) right after state.toggle(ui).
