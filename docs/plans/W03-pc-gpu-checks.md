# W03: GPU and PC checks for landed work

Wave 1. No code. Goal: see today's visual and start-up work running on a real GPU, so the other plans start from what
the game really does.

Why: CI and this container's headless Linux captures cannot see GPU-only bugs. Nothing from today has been looked at on a GPU.

## Owns
Nothing. Write a session log only: `memory/sessions/2026-12-DD-gpu-checks.md`.

## Read first
`docs/REFERENCE.md` (capture section and the preset table), `docs/WORKFLOW.md` (the PC checkout rule), and
`docs/STABILITY_LEDGER.md`.

## Rules
- The PC checkout `C:\dev\Orvale` stays on `main`. Run the checks from there. Do not commit from it.
- Never send keystrokes to the PC. Use headless capture: `TERRANE_CAPTURE=preset:<names>`.
- Take the screenshots at deviceScaleFactor 2 where the shot is for Nate. Post them in the project chat, six at most per post.

## Checks, in this order
1. **Start failure (#308, #312).** Force a start failure and check the launcher shows the reason and hint, and that
   `last_error.txt` is written. This is the one item from `docs/plans/stability-next.md` that is code-complete but unseen.
2. **Button line (#285):** presets `plaza`, `stand_plaza`. Check the six buttons, their look and the pad's alignment.
3. **Dwarf turns to the cursor (#279):** `hud_pack` with a cursor offset. Check the head turns.
4. **F3 readout (#306, #310, #313):** `fps_counter`, `fps_debug`, `fps_aim`. Check the Target row names the block and the
   ping line reads "none".
5. **Item title hidden in the Pack (#315):** `hud_title` and `hud_pack`.
6. **Oak Axe icon (#318):** `hud_hotbar`, `hud_pack`. The icon must look like an axe.
7. **Crafting real counts (#299):** `hud_grid` and `hud_craft`. Needs 8 logs and 2 sap. The preset must now show the grid
   with `orvale:oak_log` (fixed on this branch).
8. **Pack storage rows (#254):** `hud_storage`. Storage rows are their own slots.
9. **Open GPU questions** (from the ledger): plant stall near crops (`plants_meadow`, `plants_forest` with the frame log,
   `TERRANE_FRAME_LOG_SETTLED`, `TERRANE_CAPTURE_HOLD`), centre-screen shading seam in plaza close-ups (`plaza`), and the
   overdraw A/B (world-immersion R2).
10. **TRN5 save (#322):** load a save made before #322, play, quit, relaunch, check the edits are there. Check
    `*.trn.damaged` copies appear only for damaged files.

## Output
For each check: pass, fail, or not run, with the preset name. A fail gets a one-line description and a screenshot. Put
the list in the session log. The coordinator posts the screenshots.

## Done when
Every check above has a result. Failures are filed as new plans, not fixed in this thread.
